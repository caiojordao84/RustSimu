use super::*;

#[test]
fn as_cores_ficam_com_o_nome_mais_parecido() {
    let name = |rgb| color_name(Color::from_hex(rgb));
    assert_eq!(name(0x262B31), "black");
    assert_eq!(name(0xFFFFFF), "white");
    assert_eq!(name(0x126285), "blue");
    assert_eq!(name(0xC62828), "red");
    assert_eq!(name(0x2E9E44), "green");
    assert_eq!(name(0x8B5A2B), "brun");
}

#[test]
fn um_circulo_e_um_canto_arredondado() {
    let mut out = Writer::default();
    let line = |path: &Path| {
        Shape::Stroke(
            path.clone(),
            crate::base::scene::Stroke::default().with_width(1.0).into(),
        )
    };
    out.shape(&line(&Path::circle(Point::new(10.0, 10.0), 4.0)));
    assert!(out.xml.contains("<circle x=\"6\" y=\"6\" diameter=\"8\""));
    let mut out = Writer::default();
    let size = Size::new(20.0, 10.0);
    out.shape(&line(&Path::rounded_rectangle(Point::ORIGIN, size, 2.0)));
    assert_eq!(out.xml.matches("<polygon").count(), 1);
    assert!(out.xml.contains("closed=\"true\""));
    assert!((out.area.x1 - 20.0).abs() < 0.1 && (out.area.y1 - 10.0).abs() < 0.1);
}

#[test]
fn o_texto_rodado_leva_a_rotacao() {
    let mut out = Writer::default();
    out.shape(&Shape::Save);
    out.shape(&Shape::Translate(crate::base::scene::Vector::new(
        50.0, 40.0,
    )));
    out.shape(&Shape::Rotate(-std::f32::consts::FRAC_PI_2));
    out.shape(&Shape::Text(Text {
        content: "A&1".into(),
        size: 12.0,
        ..Default::default()
    }));
    out.shape(&Shape::Restore);
    assert!(out.xml.contains("rotation=\"270\""), "{}", out.xml);
    assert!(out.xml.contains("A&amp;1") && out.xml.contains("Sans Serif,9,"));
    assert_eq!(out.turn.angle, 0.0);
}
