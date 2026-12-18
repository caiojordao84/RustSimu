//! Fase 8: cores dos condutores, fios a 90°, gestos do fio, rodar e espelhar pelo centro.

use std::collections::HashSet;

use cade_simu_rs::canvas_view::CanvasMessage;
use cade_simu_rs::model::{SchematicDocument, SchematicItem};
use cade_simu_rs::sim::graph::item_pin_points;
use cade_simu_rs::symbols::find_symbol;
use cade_simu_rs::transform::{transform_selection, Op};
use cade_simu_rs::wires::{compute_roles, Conductor};
use cade_simu_rs::{CadeSimuApp, EditorTool, Message};

const SUPPLY_3F: i32 = 3004;
const CONTACTOR_3P: i32 = 2001;
const COIL: i32 = 9000;

fn blank_app() -> CadeSimuApp {
    let (mut app, _) = CadeSimuApp::new();
    let _ = app.update(Message::NewDocument);
    app
}

fn place(doc: &mut SchematicDocument, tipo: i32, x: i32, y: i32) -> SchematicItem {
    let id = doc.next_id();
    let item = find_symbol(tipo).unwrap().instantiate(id, x, y, 0);
    doc.items.push(item.clone());
    item
}

fn wire(doc: &mut SchematicDocument, a: (i32, i32), b: (i32, i32)) -> i32 {
    let id = doc.next_id();
    doc.items
        .push(SchematicItem::new_wire(id, 4000, a.0, a.1, b.0, b.1));
    id
}

fn is_orthogonal(i: &SchematicItem) -> bool {
    i.x1 == i.x2 || i.y1 == i.y2
}

#[test]
fn papel_dos_fios_atravessa_contactos_mas_nao_cargas() {
    let mut doc = SchematicDocument::default();
    let supply = place(&mut doc, SUPPLY_3F, 0, 0);
    let km = place(&mut doc, CONTACTOR_3P, 0, 60);
    let coil = place(&mut doc, COIL, 150, 150);
    let s = item_pin_points(&supply);
    let k = item_pin_points(&km);
    let c = item_pin_points(&coil);

    // Alimentação -> polos de cima do contactor (1, 3, 5), e polos de baixo (2, 4, 6) para fora.
    let top: Vec<i32> = (0..3).map(|i| wire(&mut doc, s[i], k[i])).collect();
    let out: Vec<i32> = (0..3)
        .map(|i| wire(&mut doc, k[3 + i], (k[3 + i].0, k[3 + i].1 + 30)))
        .collect();
    // L1 (depois do contactor) alimenta A1 da bobina; o fio de A2 fica sem papel.
    let l1_end = (k[3].0, k[3].1 + 30);
    wire(&mut doc, l1_end, (l1_end.0, 120));
    wire(&mut doc, (l1_end.0, 120), (c[0].0, 120));
    let a1 = wire(&mut doc, (c[0].0, 120), c[0]);
    let a2 = wire(&mut doc, c[1], (c[1].0, c[1].1 + 30));

    let roles = compute_roles(&doc.items);
    let expect = [Conductor::L1, Conductor::L2, Conductor::L3];
    for i in 0..3 {
        assert_eq!(roles.get(&top[i]), Some(&expect[i]), "entrada {i}");
        assert_eq!(roles.get(&out[i]), Some(&expect[i]), "saída {i}");
    }
    assert_eq!(roles.get(&a1), Some(&Conductor::L1));
    assert_eq!(roles.get(&a2), None);
}

#[test]
fn fio_faz_cantos_a_noventa_graus_e_backspace_desfaz() {
    let mut app = blank_app();
    let _ = app.update(Message::SelectTool(EditorTool::DrawWire(4000)));
    let click = |app: &mut CadeSimuApp, x, y| {
        let _ = app.update(Message::Canvas(CanvasMessage::WireClick {
            tipo: 4000,
            x,
            y,
        }));
    };
    click(&mut app, 30, 30);
    assert_eq!(app.wire_anchor, Some((30, 30)));
    // Clique na diagonal: dois troços com um canto.
    click(&mut app, 90, 51);
    let wires: Vec<_> = app.doc.items.iter().filter(|i| i.is_wire()).collect();
    assert_eq!(wires.len(), 2);
    assert!(wires.iter().all(|w| is_orthogonal(w)));
    assert_eq!(app.wire_anchor, Some((90, 51)));
    click(&mut app, 90, 99);
    assert_eq!(app.doc.items.iter().filter(|i| i.is_wire()).count(), 3);

    // Backspace tira o último canto e volta ao ponto anterior.
    let _ = app.update(Message::BackspacePressed);
    assert_eq!(app.doc.items.iter().filter(|i| i.is_wire()).count(), 2);
    assert_eq!(app.wire_anchor, Some((90, 51)));

    // Esc larga o fio mas fica na ferramenta; um segundo Esc volta a Selecionar.
    let _ = app.update(Message::CancelAction);
    assert_eq!(app.wire_anchor, None);
    assert_eq!(app.tool, EditorTool::DrawWire(4000));
    assert_eq!(app.doc.items.iter().filter(|i| i.is_wire()).count(), 2);
    let _ = app.update(Message::CancelAction);
    assert_eq!(app.tool, EditorTool::Select);
}

#[test]
fn fio_que_termina_noutro_fio_liga_com_no() {
    let mut app = blank_app();
    let base = app.doc.next_id();
    app.doc
        .items
        .push(SchematicItem::new_wire(base, 4000, 0, 60, 120, 60));
    let _ = app.update(Message::SelectTool(EditorTool::DrawWire(4000)));
    let _ = app.update(Message::Canvas(CanvasMessage::WireClick {
        tipo: 4000,
        x: 60,
        y: 0,
    }));
    let _ = app.update(Message::Canvas(CanvasMessage::WireClick {
        tipo: 4000,
        x: 60,
        y: 60,
    }));
    // Terminou no fio: o traçado acaba e aparece o nó.
    assert_eq!(app.wire_anchor, None);
    assert!(app
        .doc
        .items
        .iter()
        .any(|i| i.is_junction() && (i.x1, i.y1) == (60, 60)));
}

#[test]
fn rodar_uma_peca_mantem_o_centro_e_os_fios_seguem() {
    let mut doc = SchematicDocument::default();
    let km = place(&mut doc, CONTACTOR_3P, 99, 99);
    let pins = item_pin_points(&km);
    let w = wire(&mut doc, pins[0], (pins[0].0, pins[0].1 - 30));
    let center = |d: &SchematicDocument| {
        let it = d.items.iter().find(|i| i.id == km.id).unwrap();
        let (a, b, c, e) = cade_simu_rs::canvas_view::SchematicCanvas::item_bounds(it);
        ((a + c) as f32 / 2.0, (b + e) as f32 / 2.0)
    };
    let before = center(&doc);
    let targets = HashSet::from([km.id]);
    assert!(transform_selection(&mut doc, &targets, Op::RotateCw, 3));
    let after = center(&doc);
    assert!((before.0 - after.0).abs() <= 3.0 && (before.1 - after.1).abs() <= 3.0);

    // O fio continua preso ao borne 1, a 90°.
    let it = doc.items.iter().find(|i| i.id == km.id).unwrap().clone();
    let new_pin = item_pin_points(&it)[0];
    let attached: Vec<_> = doc
        .items
        .iter()
        .filter(|i| i.is_wire())
        .filter(|i| (i.x1, i.y1) == new_pin || (i.x2, i.y2) == new_pin)
        .collect();
    assert!(!attached.is_empty(), "o fio {w} soltou-se do borne");
    assert!(doc.items.iter().filter(|i| i.is_wire()).all(is_orthogonal));

    // Quatro rotações devolvem a peça ao sítio.
    for _ in 0..3 {
        transform_selection(&mut doc, &targets, Op::RotateCw, 3);
    }
    let back = doc.items.iter().find(|i| i.id == km.id).unwrap();
    assert_eq!(back.orientation, 0);
    assert_eq!((back.x1, back.y1), (km.x1, km.y1));

    // Em cada passo os bornes ficam na grelha.
    for op in [Op::RotateCw, Op::MirrorH, Op::RotateCcw, Op::MirrorV] {
        transform_selection(&mut doc, &targets, op, 3);
        let it = doc.items.iter().find(|i| i.id == km.id).unwrap();
        for (x, y) in item_pin_points(it) {
            assert_eq!((x % 3, y % 3), (0, 0), "{op:?}");
        }
    }
}

#[test]
fn espelho_vertical_e_espelho_e_nao_meia_volta() {
    let mut app = blank_app();
    let id = place(&mut app.doc, CONTACTOR_3P, 99, 99).id;
    let _ = app.update(Message::Canvas(CanvasMessage::SelectItem(Some(id))));
    let _ = app.update(Message::MirrorVertical);
    let item = app.doc.items.iter().find(|i| i.id == id).unwrap();
    assert_eq!(item.orientation, 5);
    let _ = app.update(Message::MirrorVertical);
    let item = app.doc.items.iter().find(|i| i.id == id).unwrap();
    assert_eq!(item.orientation, 0);
}

#[test]
fn arrastar_a_ponta_estica_o_fio_e_leva_o_vizinho() {
    let mut app = blank_app();
    let a = app.doc.next_id();
    app.doc
        .items
        .push(SchematicItem::new_wire(a, 4000, 0, 0, 30, 0));
    let b = app.doc.next_id();
    app.doc
        .items
        .push(SchematicItem::new_wire(b, 4000, 30, 0, 30, 30));
    let _ = app.update(Message::Canvas(CanvasMessage::ResizeGraphicHandle {
        id: a,
        handle: 1,
        x: 45,
        y: 0,
    }));
    let _ = app.update(Message::Canvas(CanvasMessage::EndResizeGraphicHandle));
    let wa = app.doc.items.iter().find(|i| i.id == a).unwrap();
    assert_eq!((wa.x2, wa.y2), (45, 0));
    // O vizinho continua ligado à ponta e a 90°.
    assert!(app
        .doc
        .items
        .iter()
        .filter(|i| i.is_wire())
        .all(is_orthogonal));
    assert!(app
        .doc
        .items
        .iter()
        .any(|i| i.id != a && i.is_wire() && ((i.x1, i.y1) == (45, 0) || (i.x2, i.y2) == (45, 0))));
}

#[test]
fn cor_propria_do_fio_pelas_propriedades() {
    let mut app = blank_app();
    let id = app.doc.next_id();
    app.doc
        .items
        .push(SchematicItem::new_wire(id, 4000, 0, 0, 30, 0));
    let _ = app.update(Message::Canvas(CanvasMessage::SelectItem(Some(id))));
    let color = |app: &CadeSimuApp| app.doc.items.iter().find(|i| i.id == id).unwrap().color;

    let _ = app.update(Message::SetWireCustomColor(0xC62828));
    assert_eq!(color(&app), 0xC62828);
    let _ = app.update(Message::SetWireCustomColor(0));
    assert_eq!(color(&app), 0);
    let _ = app.update(Message::Undo);
    assert_eq!(color(&app), 0xC62828);
}
