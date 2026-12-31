//! A folha na placa gráfica: as formas do núcleo (`rustsimu_core::base::scene`) desenhadas
//! pelo femtovg numa textura OpenGL, que o Slint mostra como imagem.
//!
//! Corre no aviso de desenho do Slint, com o contexto OpenGL dele. Sem OpenGL (o
//! desenho por software dos testes), a folha continua a vir de `sheet.rs`.

use std::collections::HashMap;

use femtovg::renderer::OpenGl;
use femtovg::{
    Align, Baseline, Canvas, Color, FontId, ImageFlags, ImageId, LineCap, LineJoin, Paint, Path,
    PixelFormat, RenderTarget, Solidity,
};
#[cfg(not(target_arch = "wasm32"))]
use glow::HasContext;

#[cfg(not(target_arch = "wasm32"))]
mod native;
#[cfg(target_arch = "wasm32")]
mod web;

#[cfg(not(target_arch = "wasm32"))]
use native::{image, Gl, Saved};
#[cfg(target_arch = "wasm32")]
use web::{image, Gl, Saved};

use rustsimu_core::base::scene::changes::{Area, Drawing};
use rustsimu_core::base::scene::{self, Horizontal, PathStep, Shape, Vertical};

/// Em quantos retângulos se refaz o que mudou, no máximo: cada um é uma volta pela lista de formas.
const PATCHES: usize = 6;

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
    gl: Gl,
    font: FontId,
    bold: FontId,
    mono: FontId,
    max_texture: u32,
    /// Os logótipos já carregados, pelo `id` da imagem.
    pictures: HashMap<u64, ImageId>,
    /// Textura onde a folha é desenhada, com o tamanho em píxeis físicos.
    target: Option<(ImageId, u32, u32)>,
    /// O que está na textura, para só se refazer o que mudar.
    drawn: Option<Drawing>,
}

impl GpuSheet {
    /// Sobre o contexto OpenGL em que o Slint desenha; `None` se ele usa outra coisa.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn on(api: &slint::GraphicsAPI) -> Option<Self> {
        let slint::GraphicsAPI::NativeOpenGL { get_proc_address } = api else {
            return None;
        };
        // SAFETY: a função vem do contexto OpenGL do Slint, atual no aviso que traz `api`.
        unsafe {
            let renderer = OpenGl::new_from_function_cstr(get_proc_address).ok()?;
            let gl = Gl::from_loader_function_cstr(get_proc_address);
            let max = gl.get_parameter_i32(glow::MAX_TEXTURE_SIZE);
            Self::with(renderer, gl, max)
        }
    }

    /// Sobre o contexto WebGL em que o Slint desenha; `None` se ele usa outra coisa.
    #[cfg(target_arch = "wasm32")]
    pub fn on(api: &slint::GraphicsAPI) -> Option<Self> {
        use wasm_bindgen::JsCast;
        let slint::GraphicsAPI::WebGL {
            canvas_element_id, ..
        } = api
        else {
            return None;
        };
        let element = (web_sys::window()?.document()?).get_element_by_id(canvas_element_id)?;
        let element: web_sys::HtmlCanvasElement = element.dyn_into().ok()?;
        let renderer = OpenGl::new_from_html_canvas(&element).ok()?;
        let gl: Gl = element.get_context("webgl2").ok()??.dyn_into().ok()?;
        let max = gl.get_parameter(glow::MAX_TEXTURE_SIZE).ok()?.as_f64()?;
        Self::with(renderer, gl, max as i32)
    }

    fn with(renderer: OpenGl, gl: Gl, max_texture: i32) -> Option<Self> {
        let mut canvas = Canvas::new(renderer).ok()?;
        let font = canvas.add_font_mem(INTER).ok()?;
        let bold = canvas.add_font_mem(INTER_BOLD).ok()?;
        let mono = canvas.add_font_mem(MONO).ok()?;
        let max_texture = max_texture.max(1024) as u32;
        Some(Self {
            canvas,
            gl,
            font,
            bold,
            mono,
            max_texture,
            pictures: HashMap::new(),
            target: None,
            drawn: None,
        })
    }

    /// Maior lado de uma textura neste aparelho, em píxeis.
    pub fn max_texture_size(&self) -> u32 {
        self.max_texture
    }

    /// Desenha as formas, em píxeis lógicos, numa textura `width` × `height` físicos.
    /// Devolve a imagem para o Slint quando a textura é nova. Com `same_place`, a vista é a do
    /// desenho anterior e só se refaz o que mudou nela.
    pub fn render(
        &mut self,
        shapes: Vec<Shape>,
        same_place: bool,
        width: u32,
        height: u32,
        dpr: f32,
    ) -> Option<slint::Image> {
        let (width, height) = (width.max(1), height.max(1));
        let drawing = Drawing::new(shapes);
        let before = self.drawn.take().filter(|_| same_place);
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
                // O femtovg desenha numa textura com a origem em baixo, como o OpenGL.
                // SAFETY: a textura é desta `Canvas` e vive até mudar de tamanho; nessa
                // altura a imagem nova substitui a antiga na interface.
                fresh = Some(unsafe { image(texture, [width, height]) });
                id
            }
        };
        let whole = [0, 0, width, height];
        let patches = match before.filter(|_| fresh.is_none()) {
            Some(before) => patches(&drawing.changes(&before, PATCHES), whole, dpr),
            None => vec![whole],
        };
        if patches.is_empty() {
            self.drawn = Some(drawing);
            return None;
        }
        // O Skia (o desenho do Slint no Android) guarda o estado do OpenGL e não sabe
        // que outro desenhou: repõe-se tudo o que o femtovg muda.
        // SAFETY: o contexto é o atual, dado pelo aviso de desenho do Slint.
        let saved = unsafe { Saved::save(&self.gl) };
        self.canvas.set_size(width, height, 1.0);
        self.canvas.set_render_target(RenderTarget::Image(id));
        for patch in patches {
            let [x, y, w, h] = patch;
            self.canvas.clear_rect(x, y, w, h, Color::rgba(0, 0, 0, 0));
            self.canvas.reset_transform();
            let [left, top, across, down] = patch.map(|v| v as f32);
            match patch == whole {
                true => self.canvas.reset_scissor(),
                false => self.canvas.scissor(left, top, across, down),
            }
            self.canvas.scale(dpr, dpr);
            let shown = Area {
                x0: left / dpr,
                y0: top / dpr,
                x1: (left + across) / dpr,
                y1: (top + down) / dpr,
            };
            self.draw(&drawing, shown);
        }
        self.drawn = Some(drawing);
        self.canvas.flush();
        // SAFETY: o mesmo contexto de `save`.
        unsafe { saved.restore(&self.gl) };
        fresh
    }

    /// Desenha as formas que tocam em `shown`; as outras não se veriam.
    fn draw(&mut self, drawing: &Drawing, shown: Area) {
        // Traços seguidos com o mesmo traço vão num só caminho: a grelha e os fios
        // são centenas de linhas, e cada caminho é um desenho à parte no OpenGL.
        let mut pending: Option<(Path, &scene::OwnedStroke)> = None;
        for (shape, placed) in drawing.shapes.iter().zip(&drawing.placed) {
            let hidden = placed.area.is_some_and(|area| !area.meets(shown));
            if let Shape::Stroke(path, s) = shape {
                // Uma forma escondida também separa os caminhos: assim um bocado sai igual ao todo.
                if !pending.as_ref().is_some_and(|(_, same)| *same == s) {
                    self.stroke_pending(pending.take());
                    pending = Some((Path::new(), s));
                }
                if let (Some((joined, _)), false) = (&mut pending, hidden) {
                    add_steps(joined, path);
                }
                continue;
            }
            self.stroke_pending(pending.take());
            if hidden {
                continue;
            }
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
        let Some((path, s)) = pending.filter(|(path, _)| !path.is_empty()) else {
            return;
        };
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

/// Os retângulos em píxeis físicos inteiros, dentro da textura `whole`. Se já são mais de metade dela,
/// sai mais barato refazê-la toda.
fn patches(areas: &[Area], whole: [u32; 4], dpr: f32) -> Vec<[u32; 4]> {
    let [_, _, width, height] = whole;
    let inside = |v: f32, most: u32| (v.max(0.0) as u32).min(most);
    let patches: Vec<_> = (areas.iter())
        .map(|a| {
            let (x, y) = (inside(a.x0 * dpr, width), inside(a.y0 * dpr, height));
            let (right, bottom) = ((a.x1 * dpr).ceil(), (a.y1 * dpr).ceil());
            [x, y, inside(right, width) - x, inside(bottom, height) - y]
        })
        .filter(|[_, _, w, h]| *w > 0 && *h > 0)
        .collect();
    let surface: u64 = (patches.iter())
        .map(|[_, _, w, h]| u64::from(*w) * u64::from(*h))
        .sum();
    if surface * 2 > u64::from(width) * u64::from(height) {
        return vec![whole];
    }
    patches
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
