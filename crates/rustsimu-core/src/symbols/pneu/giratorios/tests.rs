use super::*;
use crate::symbols::pneu::{palette, symbols::chave_ativa};
use crate::symbols::svg_symbol::{get_parsed_svg, parse_svg_content, SvgFill, SvgShape};

fn vias(classe: &str) -> &'static [&'static str] {
    PECAS
        .iter()
        .find(|p| p.0 == classe)
        .map_or(&["1", "2"], |p| p.2)
}

#[test]
fn os_bornes_sao_os_mesmos_em_todos_os_estados() {
    for &classe in CLASSES {
        let (_, repouso) = svg(classe, 0.0).unwrap();
        let nomes: Vec<&str> = repouso.iter().map(|b| b.nome.as_str()).collect();
        assert_eq!(nomes, vias(classe), "{classe}");
        for b in &repouso {
            assert_eq!((b.x % 3, b.y % 3), (0, 0), "{classe} {}", b.nome);
        }
        for pos in [0.0, 0.37, 1.0] {
            let (desenho, bornes) = svg(classe, pos).unwrap();
            assert_eq!(bornes, repouso, "{classe} {pos}");
            parse_svg_content(&desenho).expect(classe);
        }
    }
}

/// A folha e a exportação pedem os três desenhos de cada motor.
#[test]
fn cada_sentido_do_motor_tem_o_seu_desenho() {
    palette::ensure_svg_registrados();
    for classe in [MOTOR, MOTOR_COM_ESCAPE] {
        let parado = get_parsed_svg(classe).unwrap();
        let formas = |chave: &str| {
            let svg = get_parsed_svg(chave).expect(chave);
            assert_eq!(svg.view_box, parado.view_box, "{chave}");
            assert_eq!(svg.terminals(), parado.terminals(), "{chave}");
            format!("{:?}", svg.shapes)
        };
        let [direto, inverso] = [1, -1].map(|s| formas(&chave_ativa(classe, s)));
        assert_ne!(direto, inverso, "{classe}");
        assert_ne!(direto, formas(classe), "{classe}");
    }
}

/// O eixo está em (24, −40); o ponteiro sai da esquerda e passa por cima.
#[test]
fn o_ponteiro_roda_da_esquerda_para_a_direita() {
    let massa = |pos| {
        let (desenho, _) = svg(ROTATIVO_COM_CARGA, pos).unwrap();
        let formas = parse_svg_content(&desenho).unwrap().shapes;
        let bolas = formas.into_iter().filter_map(|s| match s {
            SvgShape::Circle {
                cx, cy, r, fill, ..
            } if fill == SvgFill::Solid && r > 5.0 => Some((cx.round() as i32, cy.round() as i32)),
            _ => None,
        });
        bolas.max_by_key(|_| 0).expect("massa")
    };
    // 59 px do eixo ao centro da massa.
    assert_eq!(massa(0.0), (24 - 59, -40));
    assert_eq!(massa(0.5), (24, -40 - 59));
    assert_eq!(massa(1.0), (24 + 59, -40));
}
