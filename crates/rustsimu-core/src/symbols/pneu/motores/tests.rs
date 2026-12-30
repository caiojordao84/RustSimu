use crate::symbols::pneu::{hidraulica::MOTOR, palette, symbols::chave_ativa};
use crate::symbols::svg_symbol::{get_parsed_svg, SvgFill, SvgShape};

#[test]
fn giro_fica_fora_da_carcaca_e_preserva_os_bornes() {
    palette::ensure_svg_registrados();
    let repouso = get_parsed_svg(MOTOR).unwrap();
    for sentido in [0, 1, -1] {
        let chave = match sentido {
            0 => MOTOR.to_owned(),
            _ => chave_ativa(MOTOR, sentido),
        };
        let svg = get_parsed_svg(&chave).unwrap();
        assert_eq!(svg.view_box, repouso.view_box);
        assert_eq!(svg.terminals(), [(0.0, 0.0), (0.0, 9.0)]);
        let mut nomes = Vec::new();
        let (mut arcos, mut triangulos) = (0, 0);
        let mut ponta = None;
        for forma in &svg.shapes {
            match forma {
                SvgShape::Text { text, .. } => nomes.push(text.as_str()),
                SvgShape::Polyline { points } => {
                    let fora = |&(x, y): &(f32, f32)| x < 0.0 && x.hypot(y - 36.0) > 24.0;
                    assert!(points.iter().all(fora));
                    arcos += 1;
                }
                SvgShape::Polygon { points, fill } => {
                    assert_eq!(*fill, SvgFill::Solid);
                    if points[0].0 < -10.0 {
                        ponta = Some(if points[0].1 < 36.0 { 1 } else { -1 });
                    } else {
                        triangulos += 1;
                    }
                }
                _ => {}
            }
        }
        assert_eq!((nomes, triangulos), (vec!["A", "B"], 2));
        let gira = sentido != 0;
        assert_eq!((arcos, ponta), (usize::from(gira), gira.then_some(sentido)));
    }
}
