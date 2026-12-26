use super::*;
use crate::symbols::pneu::{palette, symbols::chave_ativa};
use crate::symbols::svg_symbol::{get_parsed_svg, SvgFill, SvgShape};

#[test]
fn giro_fica_fora_da_carcaca_e_preserva_os_bornes() {
    palette::ensure_svg_registrados();
    for (classe, vias, tinta) in [
        ("PAR2", ["1", "2"], SvgFill::None),
        (hidraulica::MOTOR, ["A", "B"], SvgFill::Solid),
    ] {
        let repouso = get_parsed_svg(classe).unwrap();
        for sentido in [0, 1, -1] {
            let chave = if sentido == 0 {
                classe.to_owned()
            } else {
                chave_ativa(classe, sentido)
            };
            let svg = get_parsed_svg(&chave).unwrap();
            assert_eq!(svg.view_box, repouso.view_box);
            assert_eq!(svg.terminals(), [(0.0, 0.0), (0.0, 9.0)]);
            let mut nomes = Vec::new();
            let mut arcos = 0;
            let mut triangulos = 0;
            let mut ponta = None;
            for forma in &svg.shapes {
                match forma {
                    SvgShape::Text { text, .. } => nomes.push(text.as_str()),
                    SvgShape::Polyline { points } => {
                        assert!(points
                            .iter()
                            .all(|&(x, y)| x < 0.0 && x.hypot(y - 36.0) > 24.0));
                        arcos += 1;
                    }
                    SvgShape::Polygon { points, fill } if points[0].0 < -10.0 => {
                        assert_eq!(*fill, SvgFill::Solid);
                        ponta = Some(if points[0].1 < 36.0 { 1 } else { -1 });
                    }
                    SvgShape::Polygon { fill, .. } => {
                        assert_eq!(*fill, tinta);
                        triangulos += 1;
                    }
                    _ => {}
                }
            }
            assert_eq!(nomes, vias);
            assert_eq!(triangulos, 2);
            let oleo = classe == hidraulica::MOTOR;
            assert_eq!(
                arcos,
                if sentido == 0 {
                    0
                } else if oleo {
                    1
                } else {
                    2
                }
            );
            assert_eq!(ponta, (oleo && sentido != 0).then_some(sentido));
        }
    }
}
