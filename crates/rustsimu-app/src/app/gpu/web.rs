//! O WebGL do navegador: a textura da folha e o que o femtovg deixa mudado.
//!
//! As mesmas funções de `native.rs`, mas sem ler o estado. No navegador cada pergunta ao WebGL espera pela
//! placa gráfica, e num tablet lê-lo todo levava 10 a 24 ms por imagem. Também não é preciso: aqui quem
//! desenha a interface é outro femtovg, e cada um acerta o estado todo antes de desenhar.

use femtovg::renderer::OpenGl;
pub use web_sys::WebGl2RenderingContext as Gl;

type Texture = <OpenGl as femtovg::Renderer>::NativeTexture;

/// A textura do femtovg como imagem do Slint.
///
/// # Safety
/// Nenhuma condição: é `unsafe` para se chamar como a do sistema.
pub unsafe fn image(texture: Texture, size: [u32; 2]) -> slint::Image {
    slint::BorrowedOpenGLTextureBuilder::new_webgl_2d_rgba_texture(texture, size.into())
        .origin(slint::BorrowedOpenGLTextureOrigin::BottomLeft)
        .build()
}

/// O que se repõe depois de desenhar a folha: só onde se desenha, que volta a ser o ecrã.
pub struct Saved;

impl Saved {
    /// # Safety
    /// Nenhuma condição: é `unsafe` para se chamar como a do sistema.
    pub unsafe fn save(_: &Gl) -> Self {
        Self
    }

    /// # Safety
    /// Nenhuma condição, como em [`Saved::save`].
    pub unsafe fn restore(&self, gl: &Gl) {
        gl.bind_framebuffer(Gl::FRAMEBUFFER, None);
    }
}
