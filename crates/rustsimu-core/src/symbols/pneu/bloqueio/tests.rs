use super::*;
use crate::model::SchematicItem;
use crate::symbols::params::{self, flow};
use crate::symbols::svg_symbol::parse_svg_content;

/// As desta família que se desenham com estes ficheiros.
fn todas() -> impl Iterator<Item = &'static str> {
    let antigas = [
        ALTERNANCIA,
        ESCAPE_RAPIDO,
        DUAS_PRESSOES,
        REGULADORA,
        TRES_VIAS,
    ];
    let nossas = CLASSES.iter().copied().filter(|c| *c != VACUOSTATO);
    antigas.into_iter().chain(nossas)
}

#[test]
fn os_bornes_sao_os_mesmos_em_todos_os_estados() {
    for classe in todas() {
        let (_, repouso) = svg(classe, 0.0).expect(classe);
        for pos in [0.0, 0.3, 0.5, 1.0] {
            let (desenho, bornes) = svg(classe, pos).unwrap();
            assert_eq!(bornes, repouso, "{classe} {pos}");
            parse_svg_content(&desenho).expect(classe);
        }
        for b in &repouso {
            assert_eq!((b.x % 3, b.y % 3), (0, 0), "{classe} {}", b.nome);
        }
        for n in [0, 1, 2, 3, 500, 1000, permil_do_contador(12, 1000)] {
            if let Some((chave, desenho)) = estado(classe, n) {
                parse_svg_content(&desenho()).expect(&chave);
            }
        }
    }
    for (classe, _, vias, _) in PECAS.iter().filter(|p| p.0 != VACUOSTATO) {
        let (_, bornes) = svg(classe, 0.0).unwrap();
        let nomes: Vec<&str> = bornes.iter().map(|b| b.nome.as_str()).collect();
        assert_eq!(nomes, *vias, "{classe}");
    }
}

#[test]
fn a_gaveta_do_contador_desliza_uma_casa_e_o_numero_acompanha() {
    let casa = |permil| {
        let (_, desenho) = estado(CONTADOR, permil_do_contador(12, permil)).unwrap();
        desenho()
    };
    assert!(casa(0).contains(r#"<rect x="-60" y="12" width="48" height="48"/>"#));
    assert!(casa(500).contains(r#"<rect x="-36" y="12" width="48" height="48"/>"#));
    assert!(casa(1000).contains(r#"<rect x="-12" y="12" width="48" height="48"/>"#));
    // Os bornes ficam onde estão.
    assert!(casa(500).contains(r#"cx="-168" cy="24""#));
    for permil in [0, 500, 1000] {
        assert!(casa(permil).contains(">12</text>"), "{permil}");
    }
}

#[test]
fn cada_metade_da_reguladora_dupla_mostra_o_seu_estado() {
    let livre = r#"<circle cx="30" cy="22" r="5"/>"#;
    let segunda_livre = r#"<circle cx="30" cy="94" r="5"/>"#;
    for (n, esperado) in [(0, [false, false]), (1, [true, false]), (2, [false, true])] {
        let desenho = estado(REGULADORA_DUPLA, n).unwrap().1();
        assert_eq!(
            [livre, segunda_livre].map(|e| desenho.contains(e)),
            esperado
        );
    }
}

#[test]
fn parada_mostra_a_contagem_e_o_objeto_da_peca() {
    let mut item = SchematicItem::new_wire(1, 20000, 0, 0, 0, 0);
    item.symbol_id = Some(CONTADOR.into());
    params::set(&mut item, flow::COUNT, "25");
    assert_eq!(
        estado_parado(&item, CONTADOR),
        Some(permil_do_contador(25, 0))
    );
    item.symbol_id = Some(SENSOR_DE_ANEL.into());
    assert_eq!(estado_parado(&item, SENSOR_DE_ANEL), None);
    params::set(&mut item, flow::OCCUPIED, "1");
    assert_eq!(estado_parado(&item, SENSOR_DE_ANEL), Some(1));
}
