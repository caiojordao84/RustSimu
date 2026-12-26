use super::*;
use crate::symbols::svg_symbol::SvgFill;

fn fit(pins: &[(f32, f32)], base: f32) -> Vec<(f32, f32)> {
    let mut shapes: Vec<SvgShape> = pins
        .iter()
        .map(|&(cx, cy)| SvgShape::Circle {
            cx,
            cy,
            r: 4.0,
            is_terminal: true,
            fill: SvgFill::Solid,
        })
        .collect();
    let scale = fit_to_grid(&mut shapes, &mut (0.0, 0.0, 10.0, 10.0), base).unwrap_or(base);
    terminal_coords(&shapes)
        .into_iter()
        .map(|p| (p.0 * scale, p.1 * scale))
        .collect()
}

#[test]
fn aligned_symbols_are_left_alone() {
    assert_eq!(
        fit(&[(0.0, 0.0), (24.0, 48.0)], 0.125),
        [(0.0, 0.0), (3.0, 6.0)]
    );
}

#[test]
fn a_constant_offset_only_shifts() {
    let pins = fit(&[(0.0, -16.0), (0.0, 32.0)], 0.125);
    assert!((pins[1].1 - pins[0].1 - 6.0).abs() < 1e-3);
    assert!(on_grid(&pins, 6.0), "{pins:?}");
}

#[test]
fn irregular_pins_land_on_the_grid_without_merging() {
    let pins = fit(&[(0.0, 0.0), (7.0, 0.0), (11.0, 5.0), (60.0, 33.6)], 0.125);
    assert!(on_grid(&pins, 3.0), "{pins:?}");
    for (i, a) in pins.iter().enumerate() {
        assert!(pins[..i]
            .iter()
            .all(|b| (a.0 - b.0).abs() > 1.0 || (a.1 - b.1).abs() > 1.0));
    }
}
