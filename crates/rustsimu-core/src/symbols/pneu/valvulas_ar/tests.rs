use super::*;

#[test]
fn bornes_na_grelha() {
    let (svg, bornes) = svg_valvula_ar("PPE1").unwrap();
    for b in &bornes {
        assert_eq!((b.x % 3, b.y % 3), (0, 0), "borne {}", b.nome);
    }
    crate::symbols::svg_symbol::parse_svg_content(&svg).unwrap();
}
