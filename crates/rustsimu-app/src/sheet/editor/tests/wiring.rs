//! Traçar, esticar, ligar e desligar fios e cabos.

use super::*;

/// Três fios na vertical, de y = 30 a y = 150.
fn three_wires() -> Editor {
    let mut e = editor();
    e.edit(|doc| {
        for x in [60, 66, 72] {
            editing::draw_wire(doc, 4000, (x, 30), (x, 150), true);
        }
    });
    e
}

#[test]
fn um_cabo_traca_se_estica_se_e_copia_se() {
    let mut e = three_wires();
    let cores = |e: &Editor| -> Vec<(String, usize)> {
        let all = cables::collect(&e.pages).into_iter();
        all.map(|c| (c.name, c.cores.len())).collect()
    };
    e.set_tool(Tool::Shape(Shape::Cable));
    assert!(e.start_wire_drag(51.0, 90.0, 2.0));
    assert_eq!(e.wire_preview(69.0, 90.0, 2.0), [((51, 90), (69, 90))]);
    assert_eq!(e.tap(69.0, 90.0, 2.0), Tapped::NewCable);
    assert_eq!(e.tool, Tool::Select);
    assert_eq!(cores(&e), [("-W1".to_string(), 2)]);
    let id = e.selected.unwrap();
    assert!(e.refresh_tables(), "o desenho mostra os condutores");

    // Pegar na ponta estica-o até ao terceiro fio; pelo meio, anda inteiro.
    assert!(e.start_drag(69.0, 90.0, 3.0, true));
    assert!(e.drag_to(81.0, 90.0));
    assert!(!e.drag_to(81.0, 90.0));
    assert!(!e.drag_to(51.0, 90.0), "não fica sem comprimento");
    e.end_drag();
    let ends = |e: &Editor| {
        let i = e.item(id).unwrap();
        ((i.x1, i.y1), (i.x2, i.y2))
    };
    assert_eq!(ends(&e), ((51, 90), (81, 90)));
    assert_eq!(cores(&e), [("-W1".to_string(), 3)]);
    assert!(e.start_drag(66.0, 90.0, 3.0, true));
    assert!(e.drag_to(66.0, 102.0));
    e.end_drag();
    assert_eq!(ends(&e), ((51, 102), (81, 102)));
    assert!(e.undo() && e.undo());
    assert_eq!(cores(&e), [("-W1".to_string(), 2)]);

    // Uma cópia é outro cabo, mesmo noutra folha, e desfaz-se de uma vez.
    e.select(Some(id));
    let pieces = e.copy();
    assert_eq!(e.paste(pieces, Paste::Shifted(12)), 1);
    let names: Vec<_> = cores(&e).into_iter().map(|c| c.0).collect();
    assert_eq!(names, ["-W1", "-W2"]);
    assert!(e.undo());
    assert_eq!(cores(&e).len(), 1);
}

#[test]
fn mudar_um_cabo_e_um_so_passo() {
    let mut e = three_wires();
    e.set_tool(Tool::Shape(editing::Shape::Cable));
    e.tap(51.0, 90.0, 2.0);
    e.tap(81.0, 90.0, 2.0);
    let id = e.selected.unwrap();
    for text in ["L", "Li", "LiYY"] {
        e.change_cable(id, &CableChange::Kind(text.into()), Some("tipo"));
    }
    assert_eq!(e.item(id).unwrap().value, "LiYY");
    let control = CableChange::Marking(cables::Marking::Control);
    e.change_cable(id, &control, None);
    assert_eq!(cables::collect(&e.pages)[0].cores[0].mark, "WH");
    assert!(e.undo() && e.undo());
    assert_eq!(e.item(id).unwrap().value, "");
}

#[test]
fn as_tres_fases_ligam_duas_pecas_em_dois_toques() {
    use rustsimu_core::model::{FERRAMENTA_3F, FERRAMENTA_3F_N};
    let mut e = editor();
    e.wiring.connect = false;
    let breaker = place(&mut e, 6003, 60.0, 60.0);
    let contactor = place(&mut e, 2001, 60.0, 150.0);
    let pins = |e: &Editor, id| rustsimu_core::sim::graph::item_pin_points(e.item(id).unwrap());
    let (from, to) = (pins(&e, breaker), pins(&e, contactor));
    let at = |p: (i32, i32)| (p.0 as f32, p.1 as f32);
    e.set_tool(Tool::Wire(FERRAMENTA_3F));
    let (x, y) = at(from[3]);
    assert_eq!(e.tap(x, y, 2.0), Tapped::Selection);
    let (x, y) = at(to[0]);
    assert_eq!(e.wire_preview(x, y, 2.0).len(), 3);
    assert_eq!(e.tap(x, y, 2.0), Tapped::Changed);
    assert!(e.wire_from().is_none(), "acabou no segundo toque");
    let ends: Vec<_> = (e.doc().items.iter().filter(|i| i.is_wire()))
        .map(|w| ((w.x1, w.y1), (w.x2, w.y2)))
        .collect();
    assert_eq!(ends, [(from[3], to[0]), (from[4], to[1]), (from[5], to[2])]);
    assert!(e.undo());
    assert_eq!(e.doc().items.len(), 2, "um só passo");

    // No vazio também acaba, e o neutro vai ao lado.
    e.set_tool(Tool::Wire(FERRAMENTA_3F_N));
    e.tap(210.0, 60.0, 2.0);
    e.tap(210.0, 120.0, 2.0);
    assert!(e.wire_from().is_none());
    assert_eq!(e.doc().items.last().unwrap().tipo, 4009);
    assert_eq!(e.doc().items.len(), 6);
}

#[test]
fn puxar_a_ponta_de_um_fio_ja_tracado() {
    let mut e = editor();
    e.set_tool(Tool::Wire(4000));
    e.tap(30.0, 30.0, 2.0);
    e.tap(90.0, 30.0, 2.0);
    e.tap(90.0, 90.0, 2.0);
    e.set_tool(Tool::Select);
    let (first, second) = (e.doc().items[0].id, e.doc().items[1].id);
    let ends = |e: &Editor, id| {
        let i = e.item(id).unwrap();
        ((i.x1, i.y1), (i.x2, i.y2))
    };
    // Por selecionar, o fio anda inteiro.
    assert!(e.start_drag(32.0, 30.0, 2.0, true));
    assert!(e.drag_to(32.0, 42.0));
    assert_eq!(ends(&e, first).0, (30, 42));
    e.cancel_drag();
    // Selecionado, a ponta vem atrás do rato e o resto fica.
    e.select(Some(first));
    assert!(e.start_drag(30.0, 30.0, 2.0, true));
    assert!(e.drag_to(12.0, 30.0));
    e.end_drag();
    assert_eq!(ends(&e, first), ((12, 30), (90, 30)));
    assert_eq!(ends(&e, second), ((90, 30), (90, 90)));
    // No canto, o fio seguinte vai com ela.
    assert!(e.start_drag(90.0, 30.0, 2.0, true));
    assert!(e.drag_to(120.0, 30.0));
    assert_eq!(ends(&e, second).0, (120, 30));
    e.end_drag();
    let straight = |i: &SchematicItem| i.x1 == i.x2 || i.y1 == i.y2;
    assert!(e.doc().items.iter().all(straight), "sem diagonais");
    assert!(e.undo() && e.undo());
    assert_eq!(ends(&e, first), ((30, 30), (90, 30)));
}

#[test]
fn ctrl_arrastar_leva_uma_copia() {
    let mut e = editor();
    let a = place(&mut e, 8000, 60.0, 60.0);
    let x0 = e.item(a).unwrap().x1;
    // Um fio ligado ao original não vai com a cópia.
    let (px, py) = rustsimu_core::sim::graph::item_pin_points(e.item(a).unwrap())[0];
    e.set_tool(Tool::Wire(4000));
    assert!(e.start_wire_drag(px as f32 + 1.0, py as f32, 3.0));
    e.tap(px as f32 + 30.0, py as f32 - 30.0, 3.0);
    e.set_tool(Tool::Select);
    let wires = |e: &Editor| -> Vec<SchematicItem> {
        e.doc()
            .items
            .iter()
            .filter(|i| i.is_wire())
            .cloned()
            .collect()
    };
    let drawn = wires(&e);
    let parts = e.doc().items.len();
    let grip = e
        .item(a)
        .map(|i| (i.x1 as f32 + 1.0, i.y1 as f32 + 1.0))
        .unwrap();
    e.select(None);
    assert!(e.start_copy_drag(grip.0, grip.1, 2.0));
    assert!(e.drag_to(grip.0 + 60.0, grip.1));
    e.end_drag();
    assert_eq!(e.doc().items.len(), parts + 1);
    assert_eq!(e.item(a).unwrap().x1, x0, "o original fica");
    assert_eq!(wires(&e), drawn, "os fios do original ficam");
    let copy = e.selected.unwrap();
    assert_ne!(copy, a);
    assert_eq!(e.item(copy).unwrap().x1, x0 + 60);
    assert_ne!(e.item(copy).unwrap().tag, e.item(a).unwrap().tag);
    assert!(e.undo());
    assert_eq!(e.doc().items.len(), parts, "um só passo");

    // Cancelado, não fica cópia nem seleção dela.
    assert!(e.start_copy_drag(grip.0, grip.1, 2.0));
    e.cancel_drag();
    assert_eq!(e.doc().items.len(), parts);
    assert!(e.chosen.iter().all(|id| e.item(*id).is_some()));
}

#[test]
fn largar_mover_ou_rodar_para_cima_de_um_fio_intercala() {
    let wires = |e: &Editor| e.doc().items.iter().filter(|i| i.is_wire()).count();
    let line = |from, to| {
        let mut e = editor();
        e.edit(|doc| editing::draw_wire(doc, 4000, from, to, true));
        e
    };
    // Largar da biblioteca, e desfazer num só passo.
    let mut e = line((60, 0), (60, 150));
    place(&mut e, 7000, 60.0, 60.0);
    assert_eq!(wires(&e), 2);
    // Apagar fecha o fio; desfazer traz a peça de volta.
    let placed = e.doc().clone();
    assert_eq!(e.delete_selected(), 1);
    assert_eq!((wires(&e), e.doc().items.len()), (1, 1));
    assert!(e.undo());
    assert_eq!(*e.doc(), placed);
    assert!(e.undo());
    assert_eq!((wires(&e), e.doc().items.len()), (1, 1));

    // Trazer uma peça solta que já estava na folha.
    let id = place(&mut e, 7000, 120.0, 60.0);
    assert_eq!(wires(&e), 1);
    let before = e.doc().clone();
    assert!(e.start_drag(120.0, 66.0, 3.0, true));
    assert!(e.drag_to(60.0, 66.0));
    assert_eq!(wires(&e), 1, "só corta ao largar");
    e.end_drag();
    assert_eq!((e.item(id).unwrap().x1, wires(&e)), (60, 2));
    assert!(e.undo());
    assert_eq!(*e.doc(), before);

    // Rodar uma peça em pé sobre um fio deitado.
    let mut e = line((0, 66), (150, 66));
    let id = place(&mut e, 7000, 60.0, 60.0);
    assert_eq!(wires(&e), 1);
    let (_, y1, _, y2) = rustsimu_core::symbols::identity::item_bounds(e.item(id).unwrap());
    let up = 66 - (y1 + y2) / 2;
    assert_eq!(up % STEP, 0);
    if up != 0 {
        assert!(e.nudge(0, up));
    }
    assert!(e.transform(Op::RotateCw));
    assert_eq!(wires(&e), 2);
}

#[test]
fn a_previa_mostra_os_fios_que_aparecem_ao_largar() {
    let wires = |e: &Editor| {
        (e.doc().items.iter().filter(|i| i.is_wire()))
            .map(|w| ((w.x1, w.y1), (w.x2, w.y2)))
            .collect::<Vec<_>>()
    };
    let mut e = editor();
    place(&mut e, 6003, 60.0, 30.0);
    // Ao colocar: um passo ao lado já conta, e a prévia não mexe na folha.
    let part = LibraryPart::Native(2001);
    let landing = e.place_preview(&part, 63.0, 60.0).unwrap();
    assert_eq!((landing.wires.len(), e.doc().items.len()), (3, 1));
    let id = place(&mut e, 2001, 63.0, 60.0);
    assert_eq!(wires(&e), landing.wires);
    assert_eq!(
        rustsimu_core::symbols::identity::item_bounds(e.item(id).unwrap()),
        landing.area
    );
    assert!(e.undo());
    assert_eq!(e.doc().items.len(), 1, "a peça e os fios num só passo");

    // Ao arrastar uma peça solta.
    let id = place(&mut e, 2001, 150.0, 60.0);
    assert_eq!(wires(&e), []);
    let body = |e: &Editor| {
        let (x1, y1, x2, y2) = rustsimu_core::symbols::identity::item_bounds(e.item(id).unwrap());
        ((x1 + x2) as f32 / 2.0, (y1 + y2) as f32 / 2.0)
    };
    let (x, y) = body(&e);
    assert!(e.start_drag(x, y, 2.0, true));
    assert_eq!(e.drag_preview(), []);
    assert!(e.drag_to(x - 90.0, y));
    let preview = e.drag_preview();
    assert_eq!((preview.len(), wires(&e).len()), (3, 0));
    e.end_drag();
    assert_eq!(wires(&e), preview);
    // Voltar a mexer estica os fios que já lá estão, sem juntar outros.
    let (x, y) = body(&e);
    assert!(e.start_drag(x, y, 2.0, true));
    assert!(e.drag_to(x, y + 6.0));
    assert_eq!(e.drag_preview(), []);
    e.end_drag();
    assert_eq!(wires(&e).len(), 3);
    assert!(e.undo() && e.undo());
    assert_eq!(wires(&e), []);

    // Com a opção desligada, nada disto acontece.
    e.wiring.connect = false;
    let (x, y) = body(&e);
    assert!(e.start_drag(x, y, 2.0, true));
    assert!(e.drag_to(x - 90.0, y));
    assert_eq!(e.drag_preview(), []);
    e.end_drag();
    assert_eq!(wires(&e), []);
    assert_eq!(e.place_preview(&part, 60.0, 90.0).unwrap().wires, []);
}

#[test]
fn desligar_ao_mover_deixa_o_fio_para_tras() {
    let mut e = editor();
    e.wiring.disconnect = true;
    let button = place(&mut e, 8000, 60.0, 60.0);
    let pins = rustsimu_core::sim::graph::item_pin_points(e.item(button).unwrap());
    let (px, py) = pins[0];
    e.set_tool(Tool::Wire(4000));
    assert!(e.start_wire_drag(px as f32 + 1.0, py as f32, 3.0));
    e.tap(px as f32 + 30.0, py as f32 - 30.0, 3.0);
    e.set_tool(Tool::Select);
    let wires = |e: &Editor| e.doc().items.iter().filter(|i| i.is_wire()).count();
    let drawn = wires(&e);
    e.tap(px as f32, (py + pins[1].1) as f32 / 2.0, 2.0);
    assert!(e.start_drag(60.0, 66.0, 2.0, false));
    assert!(e.drag_to(72.0, 66.0));
    assert!(e.drag_to(84.0, 66.0));
    e.end_drag();
    // Sai o troço ligado à peça; o outro (depois do canto) fica onde estava.
    assert_eq!(wires(&e), drawn - 1, "o fio ligado sai");
    let pin = rustsimu_core::sim::graph::item_pin_points(e.item(button).unwrap())[0];
    let left: Vec<_> = e
        .doc()
        .items
        .iter()
        .filter(|i| i.is_wire())
        .cloned()
        .collect();
    assert!(!wires::is_connection_point(&left, pin.0, pin.1));
    assert!(e.undo());
    assert_eq!(wires(&e), drawn, "e volta ao desfazer");
}
