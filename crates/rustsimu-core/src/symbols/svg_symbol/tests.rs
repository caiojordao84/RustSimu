use super::terminals::{join_terminals, touches};
use super::*;

/// Uma linha, com um borne na origem.
fn joined(line: [f32; 4]) -> SvgShape {
    let [x1, y1, x2, y2] = line;
    let mut shapes = [
        SvgShape::Line {
            x1,
            y1,
            x2,
            y2,
            dashed: false,
        },
        SvgShape::Circle {
            cx: 0.0,
            cy: 0.0,
            r: 4.0,
            is_terminal: true,
            fill: SvgFill::Solid,
        },
    ];
    join_terminals(&mut shapes, 5.0);
    shapes[0].clone()
}

#[test]
fn a_linha_que_para_a_beira_do_borne_chega_ao_centro() {
    let ends = |shape| match shape {
        SvgShape::Line { x1, y1, x2, y2, .. } => [x1, y1, x2, y2],
        _ => unreachable!(),
    };
    let kept = |line| assert_eq!(ends(joined(line)), line);
    assert_eq!(ends(joined([0.0, 4.0, 0.0, 24.0])), [0.0, 0.0, 0.0, 24.0]);
    assert_eq!(ends(joined([24.0, 0.0, 4.0, 0.0])), [24.0, 0.0, 0.0, 0.0]);
    // Longe demais, ao lado, ou já ligada.
    kept([0.0, 8.0, 0.0, 24.0]);
    kept([-4.0, 4.0, 4.0, 4.0]);
    kept([-24.0, 0.0, 24.0, 0.0]);
}

#[test]
fn um_borne_de_fora_ganha_o_traco_ate_ao_corpo() {
    let body = SvgShape::Rect {
        x: -12.0,
        y: 12.0,
        w: 24.0,
        h: 24.0,
        dashed: false,
        fill: SvgFill::None,
    };
    let terminal = |cy| SvgShape::Circle {
        cx: 0.0,
        cy,
        r: 4.0,
        is_terminal: true,
        fill: SvgFill::Solid,
    };
    // Por cima do corpo, longe dele e já encostado a ele.
    let shapes = [body, terminal(0.0), terminal(-30.0), terminal(12.0)];
    let stubs = terminal_stubs(&shapes, &[inward("n"); 3], 14.4);
    let [SvgShape::Line { x1, y1, x2, y2, .. }] = stubs[..] else {
        panic!("{stubs:?}");
    };
    assert_eq!((x1, y1, x2), (0.0, 0.0, 0.0));
    assert!((y2 - 12.0).abs() < 0.4, "{y2}");
    assert!(terminal_stubs(&shapes, &[inward("s"); 3], 14.4).is_empty());
}

/// Numa folha impressa não há bornes a tapar a falha: o desenho tem de chegar ao centro de
/// cada um, que é onde o fio ou o tubo acaba.
#[test]
fn o_desenho_das_nossas_pecas_chega_a_todos_os_bornes() {
    crate::symbols::pneu::palette::ensure_svg_registrados();
    let mut keys: Vec<String> = Vec::new();
    for def in crate::symbols::symbol_catalog() {
        let (idle, active) = def.svg_paths().expect("tem desenho");
        keys.extend([idle.to_string(), active.to_string()]);
        keys.extend(
            crate::symbols::canonical::drawings_of(def.tipo)
                .iter()
                .cloned(),
        );
    }
    for entry in crate::symbols::pneu::palette::entradas_v1() {
        keys.push(entry.classe.to_string());
        keys.push(format!("{}_active", entry.classe));
    }
    let so_importadas = crate::symbols::pneu::instrumentos::CLASSES;
    assert!(so_importadas.iter().all(|c| get_parsed_svg(c).is_some()));
    keys.extend(so_importadas.map(str::to_string));
    let mut short = Vec::new();
    for key in keys {
        let Some(symbol) = get_parsed_svg(&key) else {
            continue;
        };
        let slack = 0.02 / symbol.scale_factor();
        for at in terminal_coords(&symbol.shapes) {
            if !symbol.shapes.iter().any(|s| touches(s, at, slack)) {
                short.push(format!("{key}: {at:?}"));
            }
        }
    }
    assert!(short.is_empty(), "{short:#?}");
}
