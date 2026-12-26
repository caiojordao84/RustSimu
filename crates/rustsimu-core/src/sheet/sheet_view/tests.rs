use super::*;
use crate::base::scene::{Shape, Size};

#[test]
fn a_vista_esconde_textos_bornes_e_carimbo() {
    let doc = crate::files::starter::build_dol_starter_preset();
    assert!(matches!(
        hide_for_view(&doc, true, true, true),
        std::borrow::Cow::Borrowed(_)
    ));
    let s = &hide_for_view(&doc, true, false, true).settings;
    assert!(s.show_tags_flag() && !s.show_pin_numbers_flag());
    let s = &hide_for_view(&doc, false, true, true).settings;
    assert!(!s.show_tags_flag() && !s.show_values_flag() && !s.show_pin_numbers_flag());
    let s = &hide_for_view(&doc, true, true, false).settings;
    assert_eq!(s.cajetin_style(), crate::model::CajetinStyle::None);
    assert!(s.show_tags_flag());
}

/// De longe e de perto, os textos ocupam sempre a mesma parte da folha.
#[test]
fn os_textos_crescem_e_diminuem_com_a_folha() {
    let doc = crate::files::starter::build_dol_starter_preset();
    let selected = std::collections::HashSet::new();
    let colors = crate::project::wires::WireColors::default();
    let sizes = |zoom: f32| -> Vec<f32> {
        let view = SheetView {
            zoom,
            ..SheetView::new(&doc, &selected, &colors)
        };
        let mut frame = Frame::new(Size::new(1400.0, 900.0));
        view.draw(&mut frame);
        let texts = frame.shapes.iter().filter_map(|s| match s {
            Shape::Text(t) => Some(t.size / zoom),
            _ => None,
        });
        texts.collect()
    };
    for (near, far) in [(0.2, 1.4), (1.4, 3.0), (3.0, 40.0)] {
        let (a, b) = (sizes(near), sizes(far));
        assert!(a.len() > 20 && a.len() == b.len());
        for (a, b) in a.iter().zip(&b) {
            assert!((a - b).abs() < 0.001, "{near}: {a}, {far}: {b}");
        }
    }
}

#[test]
fn a_partida_direta_da_formas_e_textos() {
    let doc = crate::files::starter::build_dol_starter_preset();
    let selected = std::collections::HashSet::new();
    let colors = crate::project::wires::WireColors::default();
    let view = SheetView {
        zoom: 4.0,
        pan: Vector::new(20.0, 20.0),
        ..SheetView::new(&doc, &selected, &colors)
    };
    let mut frame = Frame::new(Size::new(1400.0, 900.0));
    view.draw(&mut frame);
    let count = |f: fn(&Shape) -> bool| frame.shapes.iter().filter(|s| f(s)).count();
    assert!(count(|s| matches!(s, Shape::Stroke(..))) > 100);
    assert!(count(|s| matches!(s, Shape::Text(t) if t.content == "-KM1")) >= 1);
    assert_eq!(
        count(|s| matches!(s, Shape::Save)),
        count(|s| matches!(s, Shape::Restore))
    );
}
