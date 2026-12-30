use super::*;
use crate::model::SchematicItem;
use crate::symbols::svg_symbol::parse_svg_content;

#[test]
fn os_bornes_sao_os_mesmos_em_todos_os_estados() {
    for &classe in CLASSES {
        let (_, repouso) = svg(classe, 0.0).expect(classe);
        for b in &repouso {
            assert_eq!((b.x % 3, b.y % 3), (0, 0), "{classe} {}", b.nome);
        }
        for pos in [0.0, 0.5, 1.0] {
            assert_eq!(svg(classe, pos).unwrap().1, repouso, "{classe} {pos}");
        }
        for n in 0..4 {
            let (chave, desenho) = estado(classe, n).unwrap();
            parse_svg_content(&desenho()).expect(&chave);
        }
    }
    for (classe, _, vias, _) in PECAS {
        let (_, bornes) = svg(classe, 0.0).unwrap();
        let nomes: Vec<&str> = bornes.iter().map(|b| b.nome.as_str()).collect();
        assert_eq!(nomes, *vias, "{classe}");
    }
}

#[test]
fn cada_estado_tem_o_seu_desenho() {
    for (classe, quantos) in [
        (GERADOR, 2),
        (GERADOR_DE_ALTA_VAZAO, 2),
        (GERADOR_COM_SOPRO, 3),
        (VENTOSA, 3),
        (ECONOMIZADORA, 2),
    ] {
        let desenhos: std::collections::HashSet<String> =
            (0..5).map(|n| estado(classe, n).unwrap().1()).collect();
        assert_eq!(desenhos.len(), quantos, "{classe}");
    }
}

#[test]
fn parada_a_ventosa_mostra_se_esta_encostada() {
    let mut item = SchematicItem::new_wire(1, 20000, 0, 0, 0, 0);
    item.symbol_id = Some(VENTOSA.into());
    assert_eq!(estado_parado(&item, VENTOSA), Some(1));
    params::set(&mut item, vacuum::AWAY, "1");
    assert_eq!(estado_parado(&item, VENTOSA), None);
    assert_eq!(estado_parado(&item, GERADOR), None);
}
