//! O WebGL do navegador: a textura da folha e o estado que o femtovg altera.
//!
//! As mesmas funções de `native.rs`. O estado lê-se da própria API: o `glow` só reconhece o que ele mesmo
//! criou.

use femtovg::renderer::OpenGl;
use js_sys::{Array, Int32Array};
use wasm_bindgen::{JsCast, JsValue};
pub use web_sys::WebGl2RenderingContext as Gl;

type Texture = <OpenGl as femtovg::Renderer>::NativeTexture;

const CAPS: [u32; 5] = [
    Gl::BLEND,
    Gl::CULL_FACE,
    Gl::DEPTH_TEST,
    Gl::SCISSOR_TEST,
    Gl::STENCIL_TEST,
];
const UNPACK: [u32; 4] = [
    Gl::UNPACK_ALIGNMENT,
    Gl::UNPACK_ROW_LENGTH,
    Gl::UNPACK_SKIP_PIXELS,
    Gl::UNPACK_SKIP_ROWS,
];
const TEXTURE_UNITS: u32 = 4;

/// A textura do femtovg como imagem do Slint.
///
/// # Safety
/// Nenhuma condição: é `unsafe` para se chamar como a do sistema.
pub unsafe fn image(texture: Texture, size: [u32; 2]) -> slint::Image {
    slint::BorrowedOpenGLTextureBuilder::new_webgl_2d_rgba_texture(texture, size.into())
        .origin(slint::BorrowedOpenGLTextureOrigin::BottomLeft)
        .build()
}

/// O estado do WebGL que o femtovg altera, para o deixar como o Slint o tinha.
pub struct Saved {
    framebuffer: JsValue,
    renderbuffer: JsValue,
    program: JsValue,
    vertex_array: JsValue,
    array_buffer: JsValue,
    active_texture: u32,
    textures: [JsValue; TEXTURE_UNITS as usize],
    viewport: Int32Array,
    scissor: Int32Array,
    enabled: [bool; 5],
    blend: [u32; 6],
    color_mask: Array,
    stencil: [f64; 7],
    cull_face: u32,
    front_face: u32,
    unpack: [i32; 4],
}

fn get(gl: &Gl, name: u32) -> JsValue {
    gl.get_parameter(name).unwrap_or(JsValue::NULL)
}

fn number(gl: &Gl, name: u32) -> f64 {
    let value = get(gl, name);
    value
        .as_f64()
        .unwrap_or_else(|| f64::from(u8::from(value.is_truthy())))
}

impl Saved {
    /// # Safety
    /// Nenhuma condição: é `unsafe` para se chamar como a do sistema.
    pub unsafe fn save(gl: &Gl) -> Self {
        let active_texture = number(gl, Gl::ACTIVE_TEXTURE) as u32;
        let textures = std::array::from_fn(|i| {
            gl.active_texture(Gl::TEXTURE0 + i as u32);
            get(gl, Gl::TEXTURE_BINDING_2D)
        });
        gl.active_texture(active_texture);
        Self {
            framebuffer: get(gl, Gl::FRAMEBUFFER_BINDING),
            renderbuffer: get(gl, Gl::RENDERBUFFER_BINDING),
            program: get(gl, Gl::CURRENT_PROGRAM),
            vertex_array: get(gl, Gl::VERTEX_ARRAY_BINDING),
            array_buffer: get(gl, Gl::ARRAY_BUFFER_BINDING),
            active_texture,
            textures,
            viewport: get(gl, Gl::VIEWPORT).unchecked_into(),
            scissor: get(gl, Gl::SCISSOR_BOX).unchecked_into(),
            enabled: CAPS.map(|cap| gl.is_enabled(cap)),
            blend: [
                Gl::BLEND_SRC_RGB,
                Gl::BLEND_DST_RGB,
                Gl::BLEND_SRC_ALPHA,
                Gl::BLEND_DST_ALPHA,
                Gl::BLEND_EQUATION_RGB,
                Gl::BLEND_EQUATION_ALPHA,
            ]
            .map(|p| number(gl, p) as u32),
            color_mask: get(gl, Gl::COLOR_WRITEMASK).unchecked_into(),
            stencil: [
                Gl::STENCIL_FUNC,
                Gl::STENCIL_REF,
                Gl::STENCIL_VALUE_MASK,
                Gl::STENCIL_FAIL,
                Gl::STENCIL_PASS_DEPTH_FAIL,
                Gl::STENCIL_PASS_DEPTH_PASS,
                Gl::STENCIL_WRITEMASK,
            ]
            .map(|p| number(gl, p)),
            cull_face: number(gl, Gl::CULL_FACE_MODE) as u32,
            front_face: number(gl, Gl::FRONT_FACE) as u32,
            unpack: UNPACK.map(|p| number(gl, p) as i32),
        }
    }

    /// # Safety
    /// Nenhuma condição, como em [`Saved::save`].
    pub unsafe fn restore(&self, gl: &Gl) {
        gl.bind_framebuffer(Gl::FRAMEBUFFER, self.framebuffer.dyn_ref());
        gl.bind_renderbuffer(Gl::RENDERBUFFER, self.renderbuffer.dyn_ref());
        gl.use_program(self.program.dyn_ref());
        gl.bind_vertex_array(self.vertex_array.dyn_ref());
        gl.bind_buffer(Gl::ARRAY_BUFFER, self.array_buffer.dyn_ref());
        for (i, texture) in self.textures.iter().enumerate() {
            gl.active_texture(Gl::TEXTURE0 + i as u32);
            gl.bind_texture(Gl::TEXTURE_2D, texture.dyn_ref());
        }
        gl.active_texture(self.active_texture);
        let at = |list: &Int32Array, i| list.get_index(i);
        let v = &self.viewport;
        gl.viewport(at(v, 0), at(v, 1), at(v, 2), at(v, 3));
        let v = &self.scissor;
        gl.scissor(at(v, 0), at(v, 1), at(v, 2), at(v, 3));
        for (cap, on) in CAPS.into_iter().zip(self.enabled) {
            match on {
                true => gl.enable(cap),
                false => gl.disable(cap),
            }
        }
        let [src_rgb, dst_rgb, src_a, dst_a, eq_rgb, eq_a] = self.blend;
        gl.blend_func_separate(src_rgb, dst_rgb, src_a, dst_a);
        gl.blend_equation_separate(eq_rgb, eq_a);
        let on = |i| self.color_mask.get(i).is_truthy();
        gl.color_mask(on(0), on(1), on(2), on(3));
        let [func, reference, mask, fail, zfail, zpass, write] = self.stencil;
        gl.stencil_func(func as u32, reference as i32, mask as u32);
        gl.stencil_op(fail as u32, zfail as u32, zpass as u32);
        gl.stencil_mask(write as u32);
        gl.cull_face(self.cull_face);
        gl.front_face(self.front_face);
        for (p, v) in UNPACK.into_iter().zip(self.unpack) {
            gl.pixel_storei(p, v);
        }
    }
}
