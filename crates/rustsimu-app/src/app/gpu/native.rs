//! O OpenGL do sistema: a textura da folha e o estado que o femtovg altera.
//!
//! No navegador é `web.rs`, com as mesmas funções.

use femtovg::renderer::OpenGl;
use glow::HasContext;

pub type Gl = glow::Context;
type Texture = <OpenGl as femtovg::Renderer>::NativeTexture;

/// A textura do femtovg como imagem do Slint.
///
/// # Safety
/// A textura tem de ser do contexto atual e viver enquanto a imagem se mostrar.
pub unsafe fn image(texture: Texture, size: [u32; 2]) -> slint::Image {
    slint::BorrowedOpenGLTextureBuilder::new_gl_2d_rgba_texture(texture.0, size.into())
        .origin(slint::BorrowedOpenGLTextureOrigin::BottomLeft)
        .build()
}

/// Unidades de textura que se repõem (o femtovg usa as três primeiras).
const TEXTURE_UNITS: u32 = 4;

/// O estado do OpenGL que o femtovg altera, para o deixar como o Slint o tinha.
pub struct Saved {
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

impl Saved {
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

    /// # Safety
    /// O contexto tem de ser o atual.
    pub unsafe fn save(gl: &Gl) -> Self {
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

    /// # Safety
    /// O mesmo contexto de [`Saved::save`].
    pub unsafe fn restore(&self, gl: &Gl) {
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
