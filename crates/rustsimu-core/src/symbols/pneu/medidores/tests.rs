use super::*;
use crate::symbols::svg_symbol::parse_svg_content;

#[test]
fn os_bornes_sao_os_mesmos_em_todos_os_estados() {
    for (classe, _, vias, _) in PECAS {
        let (_, repouso) = svg(classe, 0.0).unwrap();
        let nomes: Vec<&str> = repouso.iter().map(|b| b.nome.as_str()).collect();
        assert_eq!(nomes, *vias, "{classe}");
        for b in &repouso {
            assert_eq!((b.x % 3, b.y % 3), (0, 0), "{classe} {}", b.nome);
        }
        for pos in [0.5, 1.0] {
            let (desenho, bornes) = svg(classe, pos).unwrap();
            assert_eq!(bornes, repouso, "{classe} {pos}");
            parse_svg_content(&desenho).expect(classe);
        }
    }
}

/// O que se lê passa num só número e volta a sair igual, também com o ar ao contrário.
#[test]
fn a_leitura_vai_e_volta() {
    for (valor, total, texto) in [
        (0.0, false, "0.0"),
        (3.26, false, "3.3"),
        (-3.26, false, "-3.3"),
        (412.4, false, "412"),
        (0.04, true, "0.0"),
        (127.35, true, "127.4"),
    ] {
        let n = leitura_de_vazao(valor, total);
        assert_eq!(vazao_lida(n), (texto.to_string(), total), "{valor} {total}");
    }
}

/// A unidade está no desenho: um para l/min, outro para litros.
#[test]
fn o_total_tem_outro_desenho() {
    for classe in [DE_VAZAO, DE_VAZAO_COM_VISOR] {
        let [agora, total] =
            [false, true].map(|total| estado(classe, leitura_de_vazao(5.0, total)).expect(classe));
        assert_ne!(agora.0, total.0);
        let [agora, total] = [agora.1(), total.1()];
        assert!(agora.contains(">l/min<"), "{classe}");
        assert!(total.contains(">l<"), "{classe}");
    }
    assert!(estado(INDICADOR, 1).is_none());
}
