use super::*;

#[test]
fn os_bornes_tem_os_nomes_de_sempre_e_nao_andam() {
    let mut vistas = 0;
    for c in ct_parser::dicionario::catalogo() {
        let Some((_, vias)) = configuracao(c.classe) else {
            continue;
        };
        vistas += 1;
        let (_, base) = svg_valvula_fixa(c.classe, 0.0).unwrap();
        let nomes: Vec<&str> = base.iter().map(|b| b.nome.as_str()).collect();
        // Os projetos guardam os bornes pela ordem: os que vieram depois ficam no fim.
        let antigos = crate::symbols::pneu::bornes_v3::valvula_fixa(c.classe);
        let antigos = antigos.unwrap_or_default().iter().map(|b| b.0);
        for (nome, antigo) in nomes.iter().zip(antigos) {
            assert_eq!(*nome, antigo, "{}", c.classe);
        }
        assert_eq!(nomes.len(), vias.len(), "{}", c.classe);
        for (b, v) in base.iter().zip(vias.iter()) {
            assert_eq!((b.x, b.y), (v.1, v.2), "{} via {}", c.classe, v.0);
        }
        for b in &base {
            assert_eq!((b.x % 3, b.y % 3), (0, 0), "{} borne {}", c.classe, b.nome);
        }
        for pos in [0.25, 0.5, 0.75, 1.0] {
            let (svg, bornes) = svg_valvula_fixa(c.classe, pos).unwrap();
            assert_eq!(bornes, base, "{} em {pos}", c.classe);
            crate::symbols::svg_symbol::parse_svg_content(&svg).expect(c.classe);
        }
    }
    assert!(vistas >= 15, "só {vistas} válvulas do catálogo");
}
