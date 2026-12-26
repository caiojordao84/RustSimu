//! O que está debaixo do cursor, e por que ordem.

use crate::comum::sem_moldura;
use rustsimu_core::editing::{cycle_hit, hit_test, hit_test_all};
use rustsimu_core::model::{SchematicDocument, SchematicItem};
use rustsimu_core::symbols::find_symbol;

/// Uma peça ganha aos fios que lhe chegam, também em cima dos bornes.
#[test]
fn debaixo_do_cursor_a_peca_ganha_aos_fios() {
    let symbol = find_symbol(8008).unwrap();
    let part = symbol.instantiate(100, 50, 50, 0);
    let pins = symbol.world_pins(&part);
    let ((x1, y1), (x2, y2)) = (pins[0].2, pins[1].2);
    let items = [
        SchematicItem::new_wire(201, 4000, x1, y1 - 20, x1, y1),
        SchematicItem::new_wire(202, 4000, x2, y2, x2, y2 + 20),
        SchematicItem::new_wire(203, 4000, 30, 55, 70, 55),
        part,
    ];
    assert_eq!(hit_test(&items, 50, 55), Some(100));
    assert_eq!(hit_test(&items, x1, y1), Some(100));
    assert_eq!(hit_test(&items, x1, y1 - 15), Some(201));
}

/// As formas ficam por baixo do circuito, mesmo desenhadas no fim; `Alt` percorre a pilha.
#[test]
fn a_ordem_do_que_esta_no_mesmo_sitio() {
    let mut text = SchematicItem::new_graphic(3, 8, 92, 95, 118, 105);
    text.trailing_str = "K1".into();
    text.sync_text_bounds();
    let mut frame = SchematicItem::new_graphic(4, 2, 50, 70, 160, 130);
    frame.show_value = 1;
    let mut doc = SchematicDocument::default();
    doc.items.extend([
        SchematicItem::new_symbol(1, 3000, 100, 100, "-K1"),
        SchematicItem::new_wire(2, 4000, 60, 100, 140, 100),
        text,
        frame,
    ]);
    let items = &doc.items;
    assert_eq!(hit_test_all(items, 100, 100), [3, 1, 2, 4]);
    assert_eq!(hit_test(items, 70, 100), Some(2));
    assert_eq!(hit_test(items, 58, 78), Some(4));
    for (selected, next) in [
        (None, 1),
        (Some(3), 1),
        (Some(1), 2),
        (Some(2), 4),
        (Some(4), 3),
    ] {
        assert_eq!(cycle_hit(items, selected, 100, 100), Some(next));
    }
    assert_eq!(cycle_hit(items, None, 58, 78), Some(4), "só há um");

    // E no desenho: a forma, o fio, o texto.
    let svg = rustsimu_core::export::export_to_svg(&doc, None, sem_moldura());
    let body = &svg[svg.find("<g stroke-linecap=\"round\"").expect("desenho")..];
    let at = |what: &str| body.find(what).unwrap_or_else(|| panic!("{what}"));
    assert!(at("fill-opacity=\"0.12\"") < at("<line x1="));
    assert!(at("<line x1=") < at(">K1<"));
}
