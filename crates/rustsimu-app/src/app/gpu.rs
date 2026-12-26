//! A folha na placa gráfica: as formas do núcleo (`rustsimu_core::base::scene`) desenhadas
//! pelo femtovg numa textura OpenGL, que o Slint mostra como imagem.
//!
//! Corre no aviso de desenho do Slint, com o contexto OpenGL dele. Sem OpenGL (o
//! desenho por software dos testes), a folha continua a vir de `sheet.rs`.

use std::collections::HashMap;
use std::ffi::{c_void, CStr};

use femtovg::renderer::OpenGl;
use femtovg::{
    Align, Baseline, Canvas, Color, FontId, ImageFlags, ImageId, LineCap, LineJoin, Paint, Path,
    PixelFormat, RenderTarget, Solidity,
};
use glow::HasContext;

use rustsimu_core::base::scene::{self, Horizontal, PathStep, Shape, Vertical};

const INTER: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../assets/fonts/Inter-Regular.ttf"
));
pub(crate) static INTER_BOLD: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../assets/fonts/Inter-SemiBold.ttf"
));
const MONO: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../assets/fonts/JetBrainsMono-Regular.ttf"
));

pub struct GpuSheet {
    canvas: Canvas<OpenGl>,
    gl: glow::Context,
    font: FontId,
    bold: FontId,
    mono: FontId,
    max_texture: u32,
    /// Os logótipos já carregados, pelo `id` da imagem.
    pictures: HashMap<u64, ImageId>,
    /// Textura onde a folha é desenhada, com o tamanho em píxeis físicos.
    target: Option<(ImageId, u32, u32)>,
}

impl GpuSheet {
    /// # Safety
    /// `get_proc_address` tem de vir do contexto OpenGL atual (o do Slint).
    pub unsafe fn new(get_proc_address: &dyn Fn(&CStr) -> *const c_void) -> Option<Self> {
        let renderer = OpenGl::new_from_function_cstr(get_proc_address).ok()?;
        let gl = glow::Context::from_loader_function_cstr(get_proc_address);
        let mut canvas = Canvas::new(renderer).ok()?;
        let font = canvas.add_font_mem(INTER).ok()?;
        let bold = canvas.add_font_mem(INTER_BOLD).ok()?;
        let mono = canvas.add_font_mem(MONO).ok()?;
        let max_texture = gl.get_parameter_i32(glow::MAX_TEXTURE_SIZE).max(1024) as u32;
        Some(Self {
            canvas,
            gl,
            font,
            bold,
            mono,
            max_texture,
            pictures: HashMap::new(),
            target: None,
        })
    }

    /// Maior lado de uma textura neste aparelho, em píxeis.
    pub fn max_texture_size(&self) -> u32 {
        self.max_texture
    }

    /// Desenha as formas, em píxeis lógicos, numa textura `width` × `height` físicos.
    /// Devolve a imagem para o Slint quando a textura é nova.
    pub fn render(
        &mut self,
        shapes: &[Shape],
        width: u32,
        height: u32,
        dpr: f32,
    ) -> Option<slint::Image> {
        let (width, height) = (width.max(1), height.max(1));
        let mut fresh = None;
        let id = match self.target {
            Some((id, w, h)) if (w, h) == (width, height) => id,
            old => {
                if let Some((id, ..)) = old {
                    self.canvas.delete_image(id);
                }
                let id = self
                    .canvas
                    .create_image_empty(
                        width as usize,
                        height as usize,
                        PixelFormat::Rgba8,
                        ImageFlags::empty(),
                    )
                    .ok()?;
                self.target = Some((id, width, height));
                let texture = self.canvas.get_native_texture(id).ok()?;
                let size = [width, height].into();
                // O femtovg desenha numa textura com a origem em baixo, como o OpenGL.
                // SAFETY: a textura é desta `Canvas` e vive até mudar de tamanho; nessa
                // altura a imagem nova substitui a antiga na interface.
                fresh = Some(unsafe {
                    slint::BorrowedOpenGLTextureBuilder::new_gl_2d_rgba_texture(texture.0, size)
                        .origin(slint::BorrowedOpenGLTextureOrigin::BottomLeft)
                        .build()
                });
                id
            }
        };
        // O Skia (o desenho do Slint no Android) guarda o estado do OpenGL e não sabe
        // que outro desenhou: repõe-se tudo o que o femtovg muda.
        // SAFETY: o contexto é o atual, dado pelo aviso de desenho do Slint.
        let saved = unsafe { GlState::save(&self.gl) };
        self.canvas.set_size(width, height, 1.0);
        self.canvas.set_render_target(RenderTarget::Image(id));
        self.canvas
            .clear_rect(0, 0, width, height, Color::rgba(0, 0, 0, 0));
        self.canvas.reset_transform();
        self.canvas.scale(dpr, dpr);
        self.draw(shapes);
        self.canvas.flush();
        // SAFETY: o mesmo contexto de `save`.
        unsafe { saved.restore(&self.gl) };
        fresh
    }

    fn draw(&mut self, shapes: &[Shape]) {
        // Traços seguidos com o mesmo traço vão num só caminho: a grelha e os fios
        // são centenas de linhas, e cada caminho é um desenho à parte no OpenGL.
        let mut pending: Option<(Path, &scene::OwnedStroke)> = None;
        for shape in shapes {
            if let Shape::Stroke(path, s) = shape {
                match &mut pending {
                    Some((joined, same)) if *same == s => add_steps(joined, path),
                    _ => {
                        self.stroke_pending(pending.take());
                        pending = Some((path_of(path), s));
                    }
                }
                continue;
            }
            self.stroke_pending(pending.take());
            match shape {
                Shape::Fill(path, color) => {
                    let paint = Paint::color(color_of(*color));
                    self.canvas.fill_path(&path_of(path), &paint);
                }
                Shape::Stroke(..) => unreachable!(),
                Shape::Text(t) => self.text(t),
                Shape::Image(picture, p, s) => self.image(picture, *p, *s),
                Shape::Save => self.canvas.save(),
                Shape::Restore => self.canvas.restore(),
                Shape::Translate(v) => self.canvas.translate(v.x, v.y),
                Shape::Rotate(r) => self.canvas.rotate(*r),
            }
        }
        self.stroke_pending(pending);
    }

    fn stroke_pending(&mut self, pending: Option<(Path, &scene::OwnedStroke)>) {
        let Some((path, s)) = pending else { return };
        let mut paint = Paint::color(color_of(s.color))
            .with_line_width(s.width)
            .with_line_cap(match s.line_cap {
                scene::LineCap::Butt => LineCap::Butt,
                scene::LineCap::Round => LineCap::Round,
                scene::LineCap::Square => LineCap::Square,
            })
            .with_line_join(match s.line_join {
                scene::LineJoin::Miter => LineJoin::Miter,
                scene::LineJoin::Round => LineJoin::Round,
                scene::LineJoin::Bevel => LineJoin::Bevel,
            });
        if !s.dash.is_empty() {
            paint = paint
                .with_line_dash(&s.dash)
                .with_line_dash_offset(s.dash_offset as f32);
        }
        self.canvas.stroke_path(&path, &paint);
    }

    /// A letra: Inter, a mesma em negrito (SemiBold), e JetBrains Mono.
    fn font_of(&self, font: scene::Font) -> FontId {
        match (font.family, font.weight) {
            (scene::Family::Mono, _) => self.mono,
            (_, scene::Weight::Bold) => self.bold,
            _ => self.font,
        }
    }

    fn image(&mut self, picture: &scene::Picture, p: scene::Point, s: scene::Size) {
        let known = self.pictures.get(&picture.id).copied();
        let id = known.or_else(|| {
            use femtovg::{imgref::Img, rgb::FromSlice};
            let (w, h) = (picture.width as usize, picture.height as usize);
            let pixels = Img::new(picture.rgba.as_rgba(), w, h);
            let flags = ImageFlags::GENERATE_MIPMAPS;
            let id = self.canvas.create_image(pixels, flags).ok()?;
            self.pictures.insert(picture.id, id);
            Some(id)
        });
        if let Some(id) = id {
            let mut area = Path::new();
            area.rect(p.x, p.y, s.width, s.height);
            let paint = Paint::image(id, p.x, p.y, s.width, s.height, 0.0, 1.0);
            self.canvas.fill_path(&area, &paint);
        }
    }

    fn text(&mut self, t: &scene::Text) {
        // Mais pequenas do que isto, as letras já não deixam marca.
        if t.size < 0.6 {
            return;
        }
        // Meio píxel de passo: o femtovg prepara as letras para cada tamanho, e com o zoom
        // contínuo os tamanhos nunca se repetiriam. Nas mais pequenas o passo tem de ser menor,
        // para um texto não crescer mais do que a caixa dele.
        let step = if t.size < 10.0 { 4.0 } else { 2.0 };
        let (baseline, dy) = match t.vertical_alignment {
            Vertical::Top => (Baseline::Middle, 0.6 * t.size),
            Vertical::Center => (Baseline::Middle, 0.0),
            Vertical::Bottom => (Baseline::Middle, -0.6 * t.size),
        };
        let align = match t.horizontal_alignment {
            Horizontal::Left => Align::Left,
            Horizontal::Center => Align::Center,
            Horizontal::Right => Align::Right,
        };
        let paint = Paint::color(color_of(t.color))
            .with_font(&[self.font_of(t.font)])
            .with_font_size((t.size * step).round() / step)
            .with_text_baseline(baseline)
            .with_text_align(align);
        let _ = self
            .canvas
            .fill_text(t.position.x, t.position.y + dy, &t.content, &paint);
    }
}

fn color_of(c: scene::Color) -> Color {
    Color::rgbaf(c.r, c.g, c.b, c.a)
}

fn path_of(path: &scene::Path) -> Path {
    let mut p = Path::new();
    add_steps(&mut p, path);
    p
}

fn add_steps(p: &mut Path, path: &scene::Path) {
    for step in &path.steps {
        match *step {
            PathStep::MoveTo(a) => p.move_to(a.x, a.y),
            PathStep::LineTo(a) => p.line_to(a.x, a.y),
            // Ângulos a crescer: no ecrã (y para baixo) é o sentido dos ponteiros.
            PathStep::Arc {
                center,
                radius,
                start,
                end,
            } => p.arc(center.x, center.y, radius, start, end, Solidity::Hole),
            PathStep::Close => p.close(),
        }
    }
}

/// Unidades de textura que se repõem (o femtovg usa as três primeiras).
const TEXTURE_UNITS: u32 = 4;

/// O estado do OpenGL que o femtovg altera, para o deixar como o Slint o tinha.
struct GlState {
    framebuffer: Option<glow::Framebuffer>,
    renderbuffer: Option<glow::Renderbuffer>,
    program: Option<glow::Program>,
    vertex_array: Option<glow::VertexArray>,
    array_buffer: Option<glow::Buffer>,
    active_texture: u32,
    textures: [Option<glow::Texture>; TEXTURE_UNITS as usize],
    viewport: [i32; 4],
    scissor: [i32; 4],
    enabled: [(u32, bool); 5],
    blend: [u32; 6],
    color_mask: [bool; 4],
    stencil: [i32; 7],
    cull_face: u32,
    front_face: u32,
    unpack: [(u32, i32); 4],
}

impl GlState {
    const CAPS: [u32; 5] = [
        glow::BLEND,
        glow::CULL_FACE,
        glow::DEPTH_TEST,
        glow::SCISSOR_TEST,
        glow::STENCIL_TEST,
    ];
    const BLEND: [u32; 6] = [
        glow::BLEND_SRC_RGB,
        glow::BLEND_DST_RGB,
        glow::BLEND_SRC_ALPHA,
        glow::BLEND_DST_ALPHA,
        glow::BLEND_EQUATION_RGB,
        glow::BLEND_EQUATION_ALPHA,
    ];
    const STENCIL: [u32; 7] = [
        glow::STENCIL_FUNC,
        glow::STENCIL_REF,
        glow::STENCIL_VALUE_MASK,
        glow::STENCIL_FAIL,
        glow::STENCIL_PASS_DEPTH_FAIL,
        glow::STENCIL_PASS_DEPTH_PASS,
        glow::STENCIL_WRITEMASK,
    ];
    const UNPACK: [u32; 4] = [
        glow::UNPACK_ALIGNMENT,
        glow::UNPACK_ROW_LENGTH,
        glow::UNPACK_SKIP_PIXELS,
        glow::UNPACK_SKIP_ROWS,
    ];

    unsafe fn save(gl: &glow::Context) -> Self {
        let active_texture = gl.get_parameter_i32(glow::ACTIVE_TEXTURE) as u32;
        let textures = std::array::from_fn(|i| {
            gl.active_texture(glow::TEXTURE0 + i as u32);
            gl.get_parameter_texture(glow::TEXTURE_BINDING_2D)
        });
        gl.active_texture(active_texture);
        let mut viewport = [0; 4];
        gl.get_parameter_i32_slice(glow::VIEWPORT, &mut viewport);
        let mut scissor = [0; 4];
        gl.get_parameter_i32_slice(glow::SCISSOR_BOX, &mut scissor);
        Self {
            framebuffer: gl.get_parameter_framebuffer(glow::FRAMEBUFFER_BINDING),
            renderbuffer: gl.get_parameter_renderbuffer(glow::RENDERBUFFER_BINDING),
            program: gl.get_parameter_program(glow::CURRENT_PROGRAM),
            vertex_array: gl.get_parameter_vertex_array(glow::VERTEX_ARRAY_BINDING),
            array_buffer: gl.get_parameter_buffer(glow::ARRAY_BUFFER_BINDING),
            active_texture,
            textures,
            viewport,
            scissor,
            enabled: Self::CAPS.map(|cap| (cap, gl.is_enabled(cap))),
            blend: Self::BLEND.map(|p| gl.get_parameter_i32(p) as u32),
            color_mask: gl.get_parameter_bool_array(glow::COLOR_WRITEMASK),
            stencil: Self::STENCIL.map(|p| gl.get_parameter_i32(p)),
            cull_face: gl.get_parameter_i32(glow::CULL_FACE_MODE) as u32,
            front_face: gl.get_parameter_i32(glow::FRONT_FACE) as u32,
            unpack: Self::UNPACK.map(|p| (p, gl.get_parameter_i32(p))),
        }
    }

    unsafe fn restore(&self, gl: &glow::Context) {
        gl.bind_framebuffer(glow::FRAMEBUFFER, self.framebuffer);
        gl.bind_renderbuffer(glow::RENDERBUFFER, self.renderbuffer);
        gl.use_program(self.program);
        gl.bind_vertex_array(self.vertex_array);
        gl.bind_buffer(glow::ARRAY_BUFFER, self.array_buffer);
        for (i, texture) in self.textures.iter().enumerate() {
            gl.active_texture(glow::TEXTURE0 + i as u32);
            gl.bind_texture(glow::TEXTURE_2D, *texture);
        }
        gl.active_texture(self.active_texture);
        let [x, y, w, h] = self.viewport;
        gl.viewport(x, y, w, h);
        let [x, y, w, h] = self.scissor;
        gl.scissor(x, y, w, h);
        for (cap, on) in self.enabled {
            if on {
                gl.enable(cap);
            } else {
                gl.disable(cap);
            }
        }
        let [src_rgb, dst_rgb, src_a, dst_a, eq_rgb, eq_a] = self.blend;
        gl.blend_func_separate(src_rgb, dst_rgb, src_a, dst_a);
        gl.blend_equation_separate(eq_rgb, eq_a);
        let [r, g, b, a] = self.color_mask;
        gl.color_mask(r, g, b, a);
        let [func, reference, mask, fail, zfail, zpass, write] = self.stencil;
        gl.stencil_func(func as u32, reference, mask as u32);
        gl.stencil_op(fail as u32, zfail as u32, zpass as u32);
        gl.stencil_mask(write as u32);
        gl.cull_face(self.cull_face);
        gl.front_face(self.front_face);
        for (p, v) in self.unpack {
            gl.pixel_store_i32(p, v);
        }
    }
}
