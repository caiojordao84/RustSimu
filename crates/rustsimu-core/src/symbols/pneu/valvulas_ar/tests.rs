use super::*;

#[test]
fn bornes_na_grelha_e_iguais_nas_duas_posicoes() {
    for c in [
        crate::symbols::pneu::ar::REGULADORA,
        "PVS1",
        "PVS3",
        "PVS2",
        "PVP1",
        "PPE1",
        "PRV",
        "PAV1",
        "PAV1S",
    ] {
        let (svg, base) = svg_valvula_ar(c, 0.0).unwrap();
        let (svg2, outro) = svg_valvula_ar(c, 1.0).unwrap();
        assert_eq!(base, outro, "{c}");
        for b in &base {
            assert_eq!((b.x % 3, b.y % 3), (0, 0), "{c} borne {}", b.nome);
        }
        crate::symbols::svg_symbol::parse_svg_content(&svg).expect(c);
        crate::symbols::svg_symbol::parse_svg_content(&svg2).expect(c);
    }
}
