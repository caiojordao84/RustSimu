//! As vias e as leituras das peças que medem.

use super::*;
use crate::symbols::svg_symbol::parse_svg_content;

#[test]
fn os_bornes_sao_os_mesmos_em_todos_os_estados() {
    for (classe, _, vias, _) in PECAS {
        let (_, repouso) = svg(classe, 0.0).unwrap();
        let nomes: Vec<&str> = repouso.iter().map(|b| b.nome.as_str()).collect();
        assert_eq!(nomes, *vias, "{classe}");
        for b in &repouso {
            assert_eq!((b.x % 6, b.y % 6), (0, 0), "{classe} {}", b.nome);
        }
        for pos in [0.5, 1.0] {
            let (desenho, bornes) = svg(classe, pos).unwrap();
            assert_eq!(bornes, repouso, "{classe} {pos}");
            parse_svg_content(&desenho).expect(classe);
        }
    }
}

#[test]
fn o_visor_escreve_a_unidade_e_o_zero_sem_sinal() {
    let mostra = |classe, a, b| {
        let reads = [a, b];
        let n = Shown {
            reads,
            ..Shown::default()
        };
        let lidos = leituras(classe, 0, n.pack()).unwrap();
        lidos.into_iter().map(|(_, t)| t).collect::<Vec<_>>()
    };
    assert_eq!(mostra(DE_PRESSAO, 6.0, 0.0), ["6.0 bar"]);
    assert_eq!(mostra(DE_PRESSAO, -0.04, 0.0), ["0.0 bar"]);
    assert_eq!(mostra(DE_PRESSAO_DE_OLEO, 250.0, 0.0), ["250 bar"]);
    assert_eq!(mostra(DUAS_SAIDAS, 2.0, 8.5), ["2.0 bar", "8.5 bar"]);
    assert_eq!(mostra(DE_VAZAO, -3.26, 0.0), ["-3.3 l/min"]);
    assert_eq!(mostra(VAZAO_E_VOLUME, 412.4, 0.0), ["412 l/min"]);
}
