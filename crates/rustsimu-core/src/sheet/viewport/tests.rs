use super::*;

#[test]
fn zoom_numa_area_e_centrar() {
    let v = View::fit(330.0, 231.0, 1000.0, 700.0);
    let z = v
        .zoom_to_rect((100.0, 100.0), (300.0, 200.0), 1000.0, 700.0)
        .unwrap();
    assert!(z.zoom > v.zoom * 3.0);
    // O meio do retângulo fica no meio do ecrã.
    let (cx, cy) = v.to_world(200.0, 150.0);
    let (mx, my) = z.to_world(500.0, 350.0);
    assert!((cx - mx).abs() < 0.01 && (cy - my).abs() < 0.01);
    assert!(v
        .zoom_to_rect((10.0, 10.0), (12.0, 300.0), 1000.0, 700.0)
        .is_none());
    let mut c = v;
    c.center_on(50.0, 40.0, 1000.0, 700.0);
    let (x, y) = c.to_world(500.0, 350.0);
    assert!((x - 50.0).abs() < 0.01 && (y - 40.0).abs() < 0.01);
}

#[test]
fn historico_do_zoom() {
    let mut h = ZoomHistory::default();
    let a = View::default();
    let b = View { zoom: 2.0, ..a };
    h.push(a);
    h.push(a);
    h.push(b);
    assert_eq!(h.pop(), Some(b));
    assert_eq!(h.pop(), Some(a));
    assert_eq!(h.pop(), None);
    for i in 0..30 {
        h.push(View {
            zoom: i as f32 + 1.0,
            ..a
        });
    }
    assert_eq!(h.0.len(), 20);
}

#[test]
fn tamanho_real_e_percentagem() {
    // 1 unidade = 0,9 mm, a 96 píxeis por polegada.
    assert!((real_size_zoom() - 3.4016).abs() < 0.001);
    assert_eq!(zoom_percent(ZOOM_100), 100);
    assert!(drawing_area(&SchematicDocument::default()).is_none());
}
