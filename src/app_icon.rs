//! Ícone da janela, desenhado a partir do SVG que os pacotes também usam.

/// SVG do ícone (`packaging/icons/rustsimu.svg`, gerado de `logos/icon.svg`).
pub const SVG: &[u8] = include_bytes!("../packaging/icons/rustsimu.svg");

/// Lado, em px, do ícone entregue ao sistema de janelas.
const LADO: u32 = 128;

/// Píxeis RGBA (não pré-multiplicados) do ícone, com `LADO` × `LADO` px.
pub fn rgba() -> Option<Vec<u8>> {
    let tree = resvg::usvg::Tree::from_data(SVG, &resvg::usvg::Options::default()).ok()?;
    let mut pixmap = tiny_skia::Pixmap::new(LADO, LADO)?;
    let size = tree.size();
    let escala = LADO as f32 / size.width().max(size.height());
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(escala, escala),
        &mut pixmap.as_mut(),
    );
    Some(
        pixmap
            .pixels()
            .iter()
            .flat_map(|p| {
                let c = p.demultiply();
                [c.red(), c.green(), c.blue(), c.alpha()]
            })
            .collect(),
    )
}

/// Ícone da janela; `None` se o SVG não se ler (a janela abre na mesma, sem ícone).
pub fn window_icon() -> Option<iced::window::Icon> {
    iced::window::icon::from_rgba(rgba()?, LADO, LADO).ok()
}

#[cfg(test)]
mod tests {
    #[test]
    fn o_icone_desenha_se_e_nao_esta_vazio() {
        let px = super::rgba().expect("SVG do ícone ilegível");
        assert_eq!(px.len(), (super::LADO * super::LADO * 4) as usize);
        let opacos = px.chunks(4).filter(|p| p[3] > 0).count();
        assert!(opacos > px.len() / 4 / 5, "ícone quase vazio: {opacos} px");
        assert!(super::window_icon().is_some());
    }
}
