//! Circuitos pequenos para pôr uma peça a trabalhar, e o que o desenho dela mostra.

use rustsimu_core::model::{SchematicDocument, SchematicItem};
use rustsimu_core::sim::step_simulation;
use rustsimu_core::symbols::find_symbol;

pub fn put(doc: &mut SchematicDocument, id: i32, tipo: i32, x: i32, y: i32, tag: &str) {
    let mut item = find_symbol(tipo).unwrap().instantiate(id, x, y, 0);
    item.tag = tag.to_string();
    doc.items.push(item);
}

/// Liga o borne `a.1` da peça `a.0` ao borne `b.1` da peça `b.0`.
pub fn wire(doc: &mut SchematicDocument, id: i32, a: (i32, usize), b: (i32, usize)) {
    let at = |(item, pin): (i32, usize)| {
        let i = doc.items.iter().find(|i| i.id == item).unwrap();
        find_symbol(i.tipo).unwrap().world_pins(i)[pin].2
    };
    let ((x1, y1), (x2, y2)) = (at(a), at(b));
    doc.items
        .push(SchematicItem::new_wire(id, 4000, x1, y1, x2, y2));
}

pub fn new_doc() -> SchematicDocument {
    let mut doc = SchematicDocument::default();
    doc.items.clear();
    doc
}

/// Lâmpada (9008) entre dois bornes de uma peça.
pub fn lamp(doc: &mut SchematicDocument, id: i32, x: i32, item: i32, pins: (usize, usize)) {
    put(doc, id, 9008, x, 80, &format!("-H{id}"));
    wire(doc, id * 10, (item, pins.0), (id, 0));
    wire(doc, id * 10 + 1, (item, pins.1), (id, 1));
}

/// O desenho que a peça `id` tem agora na folha.
pub fn drawing(doc: &SchematicDocument, id: i32) -> String {
    let item = doc.items.iter().find(|i| i.id == id).unwrap();
    let st = doc.sim.get(id);
    find_symbol(item.tipo)
        .unwrap()
        .svg_for_item(item, true, &st, st.active)
        .unwrap()
        .into_owned()
}

/// Liga ou corta um fio da folha, sem o apagar: cortado, fica longe de todos os bornes.
pub fn connect(doc: &mut SchematicDocument, id: i32, on: bool) {
    let w = doc.items.iter_mut().find(|i| i.id == id).unwrap();
    if on != (w.x1 < 1000) {
        let d = if on { -1000 } else { 1000 };
        w.x1 += d;
        w.x2 += d;
    }
    step_simulation(doc, 40);
}
