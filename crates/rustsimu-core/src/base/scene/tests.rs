use super::*;

#[test]
fn a_lista_guarda_a_ordem_e_as_transformacoes() {
    let mut f = Frame::new(Size::new(100.0, 50.0));
    f.fill_rectangle(Point::ORIGIN, f.size(), Color::WHITE);
    f.with_save(|f| {
        f.translate(Vector::new(10.0, 5.0));
        f.rotate(1.0);
        f.stroke(
            &Path::line(Point::ORIGIN, Point::new(1.0, 1.0)),
            Stroke {
                line_dash: LineDash {
                    segments: &[2.0, 3.0],
                    offset: 0,
                },
                ..Stroke::default()
            },
        );
    });
    assert_eq!(f.shapes.len(), 6);
    assert!(matches!(f.shapes[1], Shape::Save));
    assert!(matches!(&f.shapes[4], Shape::Stroke(_, s) if s.dash == [2.0, 3.0]));
    assert!(matches!(f.shapes[5], Shape::Restore));
}

#[test]
fn cores_em_hexadecimal() {
    assert_eq!(Color::from_hex(0x1D5FD1).hex(), 0x1D5FD1);
}
