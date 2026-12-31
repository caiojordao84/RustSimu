//! Fora dos retângulos, o desenho novo é igual ao anterior.

use super::super::{Color, Path, Stroke, Vector};
use super::*;

fn line(x0: f32, y0: f32, x1: f32, y1: f32, color: Color) -> Shape {
    let path = Path::line(Point::new(x0, y0), Point::new(x1, y1));
    let stroke = Stroke::default().with_width(2.0).with_color(color);
    Shape::Stroke(path, stroke.into())
}

fn row(color: Color, at: f32) -> Shape {
    line(at, 0.0, at, 10.0, color)
}

fn covers(areas: &[Area], x: f32, y: f32) -> bool {
    (areas.iter()).any(|a| a.x0 <= x && x <= a.x1 && a.y0 <= y && y <= a.y1)
}

const RED: Color = Color::from_rgb(1.0, 0.0, 0.0);

#[test]
fn um_desenho_igual_nao_tem_mudancas() {
    let shapes: Vec<Shape> = (0..50)
        .map(|k| row(Color::BLACK, 20.0 * k as f32))
        .collect();
    let (a, b) = (Drawing::new(shapes.clone()), Drawing::new(shapes));
    assert!(b.changes(&a, 6).is_empty());
}

#[test]
fn so_muda_o_sitio_da_forma_que_mudou() {
    let shapes: Vec<Shape> = (0..50)
        .map(|k| row(Color::BLACK, 20.0 * k as f32))
        .collect();
    let mut other = shapes.clone();
    other[30] = row(RED, 600.0);
    let areas = Drawing::new(other).changes(&Drawing::new(shapes), 6);
    assert_eq!(areas.len(), 1);
    assert!(covers(&areas, 600.0, 5.0));
    assert!(!covers(&areas, 580.0, 5.0) && !covers(&areas, 620.0, 5.0));
}

#[test]
fn uma_forma_a_mais_ou_a_menos_nao_estraga_as_seguintes() {
    let shapes: Vec<Shape> = (0..50)
        .map(|k| row(Color::BLACK, 20.0 * k as f32))
        .collect();
    let mut more = shapes.clone();
    more.insert(10, line(200.0, 50.0, 200.0, 60.0, RED));
    let (few, many) = (Drawing::new(shapes), Drawing::new(more));
    for areas in [many.changes(&few, 6), few.changes(&many, 6)] {
        assert_eq!(areas.len(), 1);
        assert!(covers(&areas, 200.0, 55.0) && !covers(&areas, 220.0, 5.0));
    }
}

#[test]
fn trocar_a_ordem_conta_como_mudanca() {
    let (a, b) = (row(Color::BLACK, 0.0), row(RED, 0.0));
    let before = Drawing::new(vec![a.clone(), b.clone()]);
    let areas = Drawing::new(vec![b, a]).changes(&before, 6);
    assert!(covers(&areas, 0.0, 5.0), "o de cima passou para baixo");
}

#[test]
fn uma_forma_conta_onde_o_papel_a_poe() {
    let turned = |color| {
        Drawing::new(vec![
            Shape::Save,
            Shape::Translate(Vector::new(100.0, 100.0)),
            Shape::Rotate(std::f32::consts::FRAC_PI_2),
            line(0.0, 0.0, 40.0, 0.0, color),
            Shape::Restore,
            row(Color::BLACK, 0.0),
        ])
    };
    let areas = turned(RED).changes(&turned(Color::BLACK), 6);
    assert!(covers(&areas, 100.0, 139.0), "rodada, a linha desce");
    assert!(!covers(&areas, 139.0, 100.0) && !covers(&areas, 0.0, 5.0));
}

#[test]
fn os_retangulos_cobrem_tudo_sem_passar_do_limite() {
    let shapes: Vec<Shape> = (0..40)
        .map(|k| row(Color::BLACK, 50.0 * k as f32))
        .collect();
    let mut other = shapes.clone();
    let changed: Vec<usize> = (0..40).step_by(3).collect();
    for &k in &changed {
        other[k] = row(RED, 50.0 * k as f32);
    }
    let (before, after) = (Drawing::new(shapes), Drawing::new(other));
    for most in [1, 3, 6] {
        let areas = after.changes(&before, most);
        assert!(areas.len() <= most);
        assert!(changed
            .iter()
            .all(|&k| covers(&areas, 50.0 * k as f32, 5.0)));
        for (i, a) in areas.iter().enumerate() {
            assert!(areas[..i].iter().all(|b| !a.meets(*b)), "sobrepostos");
        }
    }
}
