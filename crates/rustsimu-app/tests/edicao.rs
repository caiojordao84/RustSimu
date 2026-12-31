//! Regras de edição do ponto de vista de quem desenha: os fios que seguem as peças, a seleção,
//! os grupos, as TAG e os números das peças novas, e desfazer num só passo.

use std::collections::HashSet;

use rustsimu_app::sheet::editor::{Editor, Tapped, Tool};
use rustsimu_core::editing::properties::{apply, Change};
use rustsimu_core::editing::selection::Paste;
use rustsimu_core::editing::transform::Op;
use rustsimu_core::library::LibraryPart;
use rustsimu_core::model::parts_list::PartsList;
use rustsimu_core::model::{SchematicItem, TUBO};
use rustsimu_core::sim::graph::item_pin_points;
use rustsimu_core::symbols::identity::item_bounds;
use rustsimu_core::text::i18n::AppLanguage;

const CONTACTOR_3P: i32 = 2001;
const COIL: i32 = 9000;

type Point = (i32, i32);

fn editor() -> Editor {
    let mut e = Editor::new(Vec::new(), 0, PartsList::default());
    // Cada teste traça os seus fios: as peças não se ligam sozinhas umas às outras.
    e.wiring.connect = false;
    e
}

fn add(e: &mut Editor, item: SchematicItem) -> i32 {
    let id = item.id;
    e.doc_mut().items.push(item);
    id
}

fn put(e: &mut Editor, tipo: i32, at: Point) -> i32 {
    let id = e.doc().next_id();
    let part = rustsimu_core::symbols::find_symbol(tipo).expect("peça");
    add(e, part.instantiate(id, at.0, at.1, 0))
}

fn wire(e: &mut Editor, a: Point, b: Point) -> i32 {
    let id = e.doc().next_id();
    add(e, SchematicItem::new_wire(id, 4000, a.0, a.1, b.0, b.1))
}

fn ends(e: &Editor, id: i32) -> (Point, Point) {
    let i = e.item(id).expect("está na folha");
    ((i.x1, i.y1), (i.x2, i.y2))
}

fn right_angles(e: &Editor) -> bool {
    let mut wires = e.doc().items.iter().filter(|i| i.is_wire());
    wires.all(|w| w.x1 == w.x2 || w.y1 == w.y2)
}

/// Pega na peça `id` pelo meio e leva-a, aos poucos, `(dx, dy)` para o lado.
fn pull(e: &mut Editor, id: i32, dx: i32, dy: i32) {
    let (x1, y1, x2, y2) = item_bounds(e.item(id).unwrap());
    let from = ((x1 + x2) as f32 / 2.0, (y1 + y2) as f32 / 2.0);
    if !e.chosen.contains(&id) {
        e.select(Some(id));
    }
    assert!(e.start_drag(from.0, from.1, 2.0, true));
    for step in 1..=5 {
        let part = step as f32 / 5.0;
        e.drag_to(from.0 + dx as f32 * part, from.1 + dy as f32 * part);
    }
    e.end_drag();
}

fn place(e: &mut Editor, part: LibraryPart, at: (f32, f32)) -> SchematicItem {
    e.set_tool(Tool::Place(part));
    assert_eq!(e.tap(at.0, at.1, 2.0), Tapped::Changed);
    e.selected_item().expect("fica selecionada").clone()
}

// --- Mover e os fios --------------------------------------------------------------------------

#[test]
fn os_fios_acompanham_todos_os_bornes() {
    let mut e = editor();
    let km = put(&mut e, CONTACTOR_3P, (60, 60));
    let pins = item_pin_points(e.item(km).unwrap());
    assert_eq!(pins.len(), 6);
    let out = |y: i32| if y == 60 { y - 30 } else { y + 30 };
    let wires: Vec<i32> = pins
        .iter()
        .map(|&(x, y)| wire(&mut e, (x, y), (x, out(y))))
        .collect();
    pull(&mut e, km, 30, 6);
    for (&(x, y), &w) in pins.iter().zip(&wires) {
        assert_eq!(ends(&e, w).0, (x + 30, y + 6), "borne em ({x}, {y})");
        let far = (x, out(y));
        let mut wires = e.doc().items.iter().filter(|i| i.is_wire());
        let stays = wires.any(|i| (i.x1, i.y1) == far || (i.x2, i.y2) == far);
        assert!(stays, "a outra ponta fica no lugar");
    }
    assert!(right_angles(&e), "ganharam um canto");
    assert!(e.undo());
    for (&p, &w) in pins.iter().zip(&wires) {
        assert_eq!(ends(&e, w).0, p, "um único desfazer repõe tudo");
    }
}

#[test]
fn os_fios_acompanham_varias_pecas() {
    let mut e = editor();
    let a = put(&mut e, CONTACTOR_3P, (60, 60));
    let b = put(&mut e, CONTACTOR_3P, (120, 60));
    let out = wire(&mut e, (66, 60), (66, 30));
    let between = wire(&mut e, (72, 60), (120, 60));
    e.select_many([a, b], false);
    pull(&mut e, a, 0, 12);
    assert_eq!(ends(&e, between), ((72, 72), (120, 72)));
    assert_eq!(ends(&e, out), ((66, 72), (66, 30)));
}

#[test]
fn arrastar_nao_apanha_os_fios_do_caminho() {
    let mut e = editor();
    let km = put(&mut e, CONTACTOR_3P, (60, 60));
    let foreign = wire(&mut e, (90, 60), (90, 30));
    pull(&mut e, km, 60, 0);
    assert_eq!(ends(&e, foreign), ((90, 60), (90, 30)));
}

#[test]
fn puxar_um_fio_nao_solta_os_outros_do_aparelho() {
    let mut e = editor();
    put(&mut e, CONTACTOR_3P, (60, 60));
    let pulled = wire(&mut e, (60, 60), (60, 30));
    let other = wire(&mut e, (60, 60), (30, 60));
    pull(&mut e, pulled, -12, 0);
    assert_eq!(ends(&e, other), ((60, 60), (30, 60)));
}

#[test]
fn o_no_acompanha_o_borne_mas_fica_numa_derivacao() {
    for (through, expected) in [(false, 90), (true, 60)] {
        let mut e = editor();
        let km = put(&mut e, CONTACTOR_3P, (60, 60));
        if through {
            wire(&mut e, (30, 60), (63, 60));
        }
        let id = e.doc().next_id();
        let node = add(&mut e, SchematicItem::new_junction(id, 60, 60));
        pull(&mut e, km, 30, 0);
        assert_eq!(ends(&e, node).0 .0, expected, "fio a passar: {through}");
    }
}

#[test]
fn desligar_ao_mover_abrange_todos_os_bornes() {
    let mut e = editor();
    e.wiring.disconnect = true;
    let km = put(&mut e, CONTACTOR_3P, (60, 60));
    wire(&mut e, (66, 60), (66, 30));
    let foreign = wire(&mut e, (90, 60), (90, 30));
    pull(&mut e, km, 60, 0);
    let left: Vec<i32> = (e.doc().items.iter().filter(|i| i.is_wire()))
        .map(|i| i.id)
        .collect();
    assert_eq!(left, [foreign], "o que estava no caminho fica");
}

#[test]
fn uma_peca_fora_da_grade_volta_a_ela_ao_mover() {
    let mut e = editor();
    let id = put(&mut e, 7000, (61, 62));
    let w = wire(&mut e, (61, 62), (61, 30));
    pull(&mut e, id, 0, 0);
    assert_eq!(ends(&e, id).0, (61, 62), "um clique não desloca a peça");
    let before = e.can_undo();
    pull(&mut e, id, 30, 0);
    let (x, y) = ends(&e, id).0;
    assert_eq!((x % 3, y % 3), (0, 0), "ficou em ({x}, {y})");
    assert!(x > 80);
    assert_eq!(ends(&e, w).0, (x, y), "o fio continua no borne");
    assert!(
        !before && e.can_undo(),
        "só o que andou conta para desfazer"
    );
}

#[test]
fn alinhar_a_grade_preserva_o_comprimento_do_fio() {
    let mut e = editor();
    let w = wire(&mut e, (61, 60), (121, 60));
    e.select(Some(w));
    assert!(e.align_to_grid());
    assert_eq!(ends(&e, w), ((60, 60), (120, 60)));
}

// --- Fios -------------------------------------------------------------------------------------

#[test]
fn o_fio_agarra_se_a_um_borne_fora_da_grade() {
    let mut e = editor();
    // Borne em (61, 62): nenhum ponto da grade lhe acerta.
    put(&mut e, 7000, (61, 62));
    e.set_tool(Tool::Wire(4000));
    e.tap(62.0, 61.0, 3.0);
    e.tap(92.0, 20.0, 3.0);
    let wires: Vec<_> = e.doc().items.iter().filter(|i| i.is_wire()).collect();
    assert_eq!((wires[0].x1, wires[0].y1), (61, 62), "começa no borne");
    let last = wires.last().unwrap();
    assert_eq!((last.x2 % 3, last.y2 % 3), (0, 0), "no vazio segue a grade");
    // Já traçado, a ponta puxada para o borne também se agarra a ele.
    let id = last.id;
    e.set_tool(Tool::Select);
    e.select(Some(id));
    let (_, end) = ends(&e, id);
    assert!(e.start_drag(end.0 as f32, end.1 as f32, 2.0, true));
    assert!(e.drag_to(62.0, 64.0));
    assert_eq!(ends(&e, id).1, (61, 62));
    e.cancel_drag();
}

#[test]
fn o_fio_que_acaba_noutro_fio_liga_e_termina() {
    let mut e = editor();
    wire(&mut e, (0, 60), (120, 60));
    e.set_tool(Tool::Wire(4000));
    e.tap(60.0, 0.0, 2.0);
    e.tap(60.0, 60.0, 2.0);
    assert_eq!(e.wire_from(), None);
    let mut nodes = e.doc().items.iter().filter(|i| i.is_junction());
    assert!(nodes.any(|i| (i.x1, i.y1) == (60, 60)));
}

#[test]
fn a_cor_propria_de_um_fio_muda_e_desfaz_se() {
    let mut e = editor();
    let id = wire(&mut e, (0, 0), (30, 0));
    let paint = |e: &mut Editor, color| {
        e.edit(|doc| apply(&mut doc.items[0], Change::WireColor(color)));
    };
    paint(&mut e, 0xC62828);
    assert_eq!(e.item(id).unwrap().color, 0xC62828);
    paint(&mut e, 0);
    assert_eq!(e.item(id).unwrap().color, 0);
    assert!(e.undo());
    assert_eq!(e.item(id).unwrap().color, 0xC62828);
}

// --- Selecionar -------------------------------------------------------------------------------

#[test]
fn juntar_tirar_inverter_e_apagar_varias_pecas() {
    let mut e = editor();
    let ids: Vec<i32> = [30, 90, 150]
        .map(|x| put(&mut e, COIL, (x, 30)))
        .into_iter()
        .collect();
    let middle = |e: &Editor, id| {
        let (x1, y1, x2, y2) = item_bounds(e.item(id).unwrap());
        ((x1 + x2) as f32 / 2.0, (y1 + y2) as f32 / 2.0)
    };
    let chosen = |e: &Editor| {
        let mut ids: Vec<i32> = e.chosen.iter().copied().collect();
        ids.sort_unstable();
        ids
    };
    e.select(Some(ids[0]));
    let (x, y) = middle(&e, ids[1]);
    assert!(e.toggle_at(x, y, 2.0));
    assert_eq!(chosen(&e), ids[..2]);
    let (x, y) = middle(&e, ids[0]);
    assert!(e.toggle_at(x, y, 2.0));
    assert_eq!((chosen(&e), e.selected), (vec![ids[1]], Some(ids[1])));
    e.select_all();
    assert_eq!(chosen(&e), ids);
    e.invert_selection();
    assert_eq!((chosen(&e), e.selected), (vec![], None));
    e.select_many([ids[0], ids[2]], false);
    e.invert_selection();
    assert_eq!(chosen(&e), [ids[1]]);
    // A caixa junta ao que está escolhido só quando se pede.
    e.select_rect((20.0, 20.0), (40.0, 60.0), true);
    assert_eq!(chosen(&e), ids[..2]);
    e.select_rect((140.0, 20.0), (170.0, 60.0), false);
    assert_eq!(chosen(&e), [ids[2]]);

    e.select_many([ids[0], ids[1]], false);
    assert_eq!(e.delete_selected(), 2);
    assert!(e.chosen.is_empty() && e.selected.is_none());
    assert_eq!(e.doc().items.len(), 1);
    assert_eq!(e.doc().items[0].id, ids[2]);
}

// --- Grupos -----------------------------------------------------------------------------------

/// Duas bobinas agrupadas e outra solta.
fn grouped() -> (Editor, [i32; 3]) {
    let mut e = editor();
    let ids = [(99, 99), (120, 99), (180, 99)].map(|at| put(&mut e, COIL, at));
    e.select_many([ids[0], ids[1]], false);
    assert!(e.group().is_some());
    (e, ids)
}

fn group_of(e: &Editor, id: i32) -> Option<u32> {
    e.item(id).unwrap().group_id
}

#[test]
fn agrupar_e_desagrupar_desfazem_se() {
    let (mut e, [a, b, c]) = grouped();
    let made = group_of(&e, a);
    assert!(made.is_some() && made == group_of(&e, b) && group_of(&e, c).is_none());
    assert!(e.undo());
    assert_eq!((group_of(&e, a), group_of(&e, b)), (None, None));
    assert!(e.redo());
    assert_eq!((group_of(&e, a), group_of(&e, b)), (made, made));
    e.select(Some(a));
    assert!(e.ungroup() > 0);
    assert_eq!((group_of(&e, a), group_of(&e, b)), (None, None));
    assert!(e.undo());
    assert_eq!(group_of(&e, b), made);

    // Uma peça só não faz um grupo, nem se desagrupa o que não o é.
    e.select(Some(c));
    assert_eq!((e.group(), e.ungroup()), (None, 0));
    e.select(None);
    assert_eq!(e.group(), None);
}

#[test]
fn tocar_numa_peca_escolhe_o_grupo_inteiro() {
    let (mut e, [a, b, c]) = grouped();
    let set = |ids: &[i32]| -> HashSet<i32> { ids.iter().copied().collect() };
    e.select(Some(c));
    assert_eq!(e.chosen, set(&[c]));
    e.select(Some(a));
    assert_eq!((e.chosen.clone(), e.selected), (set(&[a, b]), Some(a)));
    e.select_many([b], false);
    assert_eq!(e.chosen, set(&[a, b]));
    e.select_many([c], true);
    assert_eq!(e.chosen, set(&[a, b, c]));
}

#[test]
fn um_grupo_move_se_com_os_fios_de_dentro_e_de_fora() {
    let (mut e, [a, b, _]) = grouped();
    let inside = wire(&mut e, (99, 99), (120, 99));
    e.select(Some(a));
    let group = group_of(&e, a);
    let doc = e.doc_mut();
    doc.items.last_mut().unwrap().group_id = group;
    let outside = wire(&mut e, (60, 99), (99, 99));
    pull(&mut e, a, 12, 12);
    assert_eq!(
        (ends(&e, a).0, ends(&e, b).0),
        ((111, 111), (132, 111)),
        "as duas andaram o mesmo"
    );
    assert_eq!(ends(&e, inside), ((111, 111), (132, 111)));
    assert_eq!(ends(&e, outside).0, (60, 99), "a ponta de fora fica");
    let mut wires = e.doc().items.iter().filter(|i| i.is_wire());
    assert!(wires.any(|w| w.id != inside && (w.x2, w.y2) == (111, 111)));
    assert!(right_angles(&e));
}

#[test]
fn um_grupo_roda_e_espelha_a_volta_do_centro() {
    let (mut e, [a, b, _]) = grouped();
    e.select(Some(a));
    let state = |e: &Editor| {
        [a, b].map(|id| {
            let i = e.item(id).unwrap();
            (i.x1, i.y1, i.orientation)
        })
    };
    let before = state(&e);
    let middle = |e: &Editor, id| {
        let (x1, y1, x2, y2) = item_bounds(e.item(id).unwrap());
        ((x1 + x2) / 2, (y1 + y2) / 2)
    };
    // Lado a lado, passam a ficar uma por cima da outra.
    assert!(e.transform(Op::RotateCw));
    let (ma, mb) = (middle(&e, a), middle(&e, b));
    assert!((ma.0 - mb.0).abs() <= 3 && ma.1 < mb.1, "{ma:?} {mb:?}");
    assert_eq!(state(&e).map(|s| s.2), [1, 1]);
    assert!(e.transform(Op::RotateCcw));
    assert_eq!(state(&e), before);
    // Espelhadas, trocam de lugar.
    assert!(e.transform(Op::MirrorH));
    let after = state(&e);
    assert!(after[0].0 > after[1].0);
    assert_eq!(after.map(|s| s.2), [4, 4]);
    assert!(e.transform(Op::MirrorH));
    assert_eq!(state(&e), before);
    // O espelho vertical é um espelho (orientação 5), não meia volta.
    assert!(e.transform(Op::MirrorV));
    assert_eq!(state(&e).map(|s| s.2), [5, 5]);
    assert!(e.transform(Op::MirrorV));
    assert_eq!(state(&e), before);
}

#[test]
fn a_copia_de_um_grupo_e_um_grupo_novo() {
    let (mut e, [a, b, c]) = grouped();
    let made = group_of(&e, a);
    e.select(Some(a));
    assert_eq!(e.duplicate(), 2);
    assert_eq!(e.doc().items.len(), 5);
    let copies: Vec<i32> = e.chosen.iter().copied().collect();
    assert_eq!(copies.len(), 2);
    assert!(![a, b, c].iter().any(|id| copies.contains(id)));
    let groups: HashSet<_> = copies.iter().map(|id| group_of(&e, *id)).collect();
    assert_eq!(groups.len(), 1);
    assert!(!groups.contains(&None) && !groups.contains(&made));
    assert_eq!(group_of(&e, a), made);
    assert!(e.undo());
    assert_eq!(e.doc().items.len(), 3);

    // Cortar o que se colou e desfazer.
    e.select(Some(a));
    let pieces = e.copy();
    assert_eq!(e.paste(pieces, Paste::Shifted(10)), 2);
    assert_eq!(e.copy().len(), 2);
    assert_eq!(e.delete_selected(), 2);
    assert_eq!(e.doc().items.len(), 3);
    assert!(e.undo());
    assert_eq!(e.doc().items.len(), 5);
}

// --- Peças novas ------------------------------------------------------------------------------

#[test]
fn cada_bobina_nova_recebe_a_tag_seguinte_e_a1_a2() {
    let mut e = editor();
    for (n, x) in [(1, 60.0), (2, 120.0)] {
        let coil = place(&mut e, LibraryPart::Native(COIL), (x, 60.0));
        assert_eq!(coil.tag, format!("-KM{n}"));
        assert_eq!(coil.pins[..2], ["A1", "A2"]);
    }
    assert_eq!(e.duplicate(), 1);
    let copy = e.selected_item().unwrap();
    assert_eq!(copy.tag, "-KM3");
    assert_eq!(copy.pins[..2], ["A1", "A2"]);
    let button = place(&mut e, LibraryPart::Native(8000), (240.0, 60.0));
    assert!(button.tag.starts_with("-S"), "{}", button.tag);
}

/// Copiada, colada noutra folha ou arrastada com Ctrl, uma bobina leva os contactos que vieram com
/// ela; e desfaz-se de uma vez.
#[test]
fn a_bobina_colada_leva_os_contactos_dela() {
    let mut e = editor();
    let coil = put(&mut e, COIL, (60, 60));
    let contact = put(&mut e, 7000, (120, 60));
    for id in [coil, contact] {
        e.edit(|doc| doc.items.iter_mut().find(|i| i.id == id).unwrap().tag = "-KM1".into());
    }
    let tags = |e: &Editor| -> Vec<String> {
        let items = e.doc().items.iter();
        items.map(|i| i.tag.clone()).collect()
    };
    e.select_many([coil, contact], false);
    let pieces = e.copy();

    let grip = (
        ends(&e, coil).0 .0 as f32 + 1.0,
        ends(&e, coil).0 .1 as f32 + 6.0,
    );
    assert!(e.start_copy_drag(grip.0, grip.1, 3.0));
    e.drag_to(grip.0, grip.1 + 60.0);
    e.end_drag();
    assert_eq!(tags(&e), ["-KM1", "-KM1", "-KM2", "-KM2"]);
    assert!(e.undo());
    assert_eq!(tags(&e), ["-KM1"; 2]);

    e.add_page(AppLanguage::Pt);
    assert_eq!(e.paste(pieces, Paste::InPlace), 2);
    assert_eq!(tags(&e), ["-KM2"; 2]);
    assert!(e.undo());
    assert!(e.doc().items.is_empty());
    e.show_page(0);
    assert_eq!(tags(&e), ["-KM1"; 2]);
}

/// Um símbolo do catálogo externo entra com os nomes dos bornes, uma TAG e um valor úteis.
#[test]
fn um_simbolo_externo_entra_com_bornes_tag_e_valor() {
    let dict = rustsimu_core::symbols::canonical::global_dictionary().expect("dicionário");
    let mut e = editor();
    let motor = place(&mut e, LibraryPart::Qet("00001".into()), (60.0, 90.0));
    assert_eq!(motor.symbol_id.as_deref(), Some("00001"));
    assert_eq!((motor.x1, motor.y1), (60, 90));
    assert!(motor.tag.starts_with("-M"), "{}", motor.tag);
    assert_eq!(motor.pins[..4], ["U1", "V1", "W1", "PE"]);
    assert!(e.undo());
    assert!(e.doc().items.is_empty());
    assert!(e.redo());
    assert_eq!(e.doc().items.len(), 1);

    let coil = (dict.elements.iter())
        .find(|el| el.kind.as_str() == "relay_coil" && el.terminals.len() == 2)
        .expect("uma bobina com dois bornes");
    let coil = place(&mut e, LibraryPart::Qet(coil.id.clone()), (150.0, 90.0));
    assert_eq!(coil.pins[..2], ["A1", "A2"]);

    for (slug, tag, value) in [
        ("hydraulic_pump_2", "-P1", ""),
        ("hydraulic_accumulator", "-Z1", ""),
        ("control_valve_4-2", "-V1", ""),
    ] {
        let id = dict.get(slug).unwrap().id.clone();
        let item = place(&mut e, LibraryPart::Qet(id), (300.0, 90.0));
        assert_eq!((item.tag.as_str(), item.value.as_str()), (tag, value));
    }
}

#[test]
fn as_pecas_de_ar_e_oleo_entram_prontas_a_simular() {
    use rustsimu_core::symbols::pneu::hidraulica as h;
    let mut e = editor();
    let pump = place(&mut e, LibraryPart::Fluid(h::BOMBA.into()), (60.0, 60.0));
    assert_eq!(pump.tipo, 20000);
    // Os números são ajustes, e uma peça nova tem-nos todos no valor inicial.
    assert!(pump.value.is_empty() && pump.params.is_empty());
    let relief = place(
        &mut e,
        LibraryPart::Fluid(h::LIMITADORA.into()),
        (90.0, 60.0),
    );
    assert!(relief.value.is_empty() && relief.params.is_empty());
    let opens = rustsimu_core::symbols::params::flow::CRACKING_PRESSURE;
    assert_eq!(
        rustsimu_core::symbols::params::number(&relief, opens),
        Some(3.0)
    );
}

#[test]
fn mudar_a_configuracao_de_uma_valvula_desfaz_se() {
    use rustsimu_core::symbols::pneu::valvula::ConfigValvula;
    let mut e = editor();
    let preset = ConfigValvula::predefinida_5_2();
    let valve = place(&mut e, LibraryPart::Fluid(preset.codigo()), (120.0, 102.0));
    assert_eq!(valve.tag, "1V1");
    assert_eq!(valve.pins[..5], ["4", "2", "5", "1", "3"]);
    assert!(valve.fluid_links().iter().all(|l| l.is_empty()));
    let code = |e: &Editor| e.item(valve.id).unwrap().qet_type.clone();
    let change = |e: &mut Editor, code: String| {
        e.edit(|doc| {
            let item = doc.items.iter_mut().find(|i| i.id == valve.id).unwrap();
            apply(item, Change::Valve(code));
        })
    };
    let mut three = preset.clone();
    three.casas.push(vec![]);
    three.casas.swap(1, 2);
    three.inicial = 1;
    assert!(change(&mut e, three.codigo()));
    assert_eq!(code(&e), Some(three.codigo()));
    assert!(!change(&mut e, "VALV:V=9".into()), "um código inválido");
    assert_eq!(code(&e), Some(three.codigo()));
    assert!(e.undo());
    assert_eq!(code(&e), Some(preset.codigo()));
}

/// O tubo traça-se como o fio, e nunca fica um fio elétrico.
#[test]
fn o_tubo_traca_se_como_o_fio() {
    let mut e = editor();
    e.set_tool(Tool::Wire(TUBO));
    e.tap(30.0, 30.0, 2.0);
    e.tap(90.0, 51.0, 2.0);
    let tubes: Vec<_> = e.doc().items.iter().filter(|i| i.is_tube()).collect();
    assert_eq!(tubes.len(), 2, "um canto");
    assert!(tubes.iter().all(|t| !t.is_conductor()));
}

// --- Formas -----------------------------------------------------------------------------------

#[test]
fn uma_forma_estica_se_pela_ponta_e_um_arco_roda() {
    let mut e = editor();
    let id = e.doc().next_id();
    let rect = add(&mut e, SchematicItem::new_graphic(id, 2, 99, 99, 180, 159));
    e.select(Some(rect));
    assert!(e.start_drag(180.0, 159.0, 2.0, true));
    assert!(e.drag_to(240.0, 201.0));
    e.end_drag();
    assert_eq!(ends(&e, rect), ((99, 99), (240, 201)));
    assert!(e.undo());
    assert_eq!(ends(&e, rect), ((99, 99), (180, 159)));
    // Mudar de sítio não lhe muda o tamanho.
    pull(&mut e, rect, 12, 12);
    assert_eq!(ends(&e, rect), ((111, 111), (192, 171)));

    let mut arc = SchematicItem::new_graphic(e.doc().next_id(), 10, 300, 99, 360, 159);
    apply(&mut arc, Change::ArcSweepDegrees(180));
    let arc = add(&mut e, arc);
    e.select(Some(arc));
    let angles = |e: &Editor| rustsimu_core::editing::properties::arc_angles(e.item(arc).unwrap());
    assert_eq!(angles(&e), (0, 180));
    assert!(e.transform(Op::RotateCw));
    assert_eq!(angles(&e), (270, 180));
    assert!(e.transform(Op::RotateCcw));
    assert_eq!(angles(&e), (0, 180));
}

/// Rodar um botão de um aparelho com a simulação a correr: fica na peça, conta como um só passo e,
/// ao desfazer, a folha volta parada e com o valor que tinha.
#[test]
fn ajuste_a_correr_desfaz_se_num_so_passo() {
    let mut e = editor();
    let scope = put(&mut e, 1113, (60, 60));
    let volts = |e: &Editor| {
        let item = e.item(scope).unwrap();
        rustsimu_core::symbols::params::choice(item, "volts_div").map(str::to_string)
    };
    let before = volts(&e);
    e.doc_mut().sim.meters.insert(scope, Default::default());
    for value in ["0.5", "0.1"] {
        e.edit_running(0, "aparelho", |doc| {
            let item = doc.items.iter_mut().find(|i| i.id == scope).unwrap();
            apply(item, Change::Param("volts_div", value.into()));
        });
    }
    assert_eq!(volts(&e).as_deref(), Some("0.1"));
    assert!(e.doc().sim.meters.contains_key(&scope), "continua a medir");
    assert!(e.undo());
    assert_eq!(volts(&e), before);
    assert!(e.doc().sim.meters.is_empty());
    assert!(!e.can_undo());
}

/// A régua larga-se perto do cilindro e encaixa nele; depois anda com ele, e cada gesto desfaz-se
/// de uma vez.
#[test]
fn a_regua_encaixa_no_cilindro_e_anda_com_ele() {
    use rustsimu_core::editing::place_part_wired;
    use rustsimu_core::symbols::pneu::regua;
    let mut e = editor();
    let fluid = |e: &mut Editor, class: &str, tag: &str, at: Point| {
        let part = LibraryPart::Fluid(class.into());
        let id = place_part_wired(e.doc_mut(), &part, at, 0, false).expect("coube");
        let items = &mut e.doc_mut().items;
        items.iter_mut().find(|i| i.id == id).unwrap().tag = tag.into();
        id
    };
    let cylinder = fluid(&mut e, "PAL2", "1A1", (60, 90));
    let ruler = fluid(&mut e, regua::REGUA, "régua", (180, 30));
    e.refresh_tables();
    let place = |e: &Editor, id| e.item(id).map(|i| (i.x1, i.y1)).unwrap();
    let owner = |e: &Editor| {
        let r = e.item(ruler).unwrap().clone();
        regua::cilindro_de(&e.doc().items, &r).map(|c| c.id)
    };
    assert_eq!(owner(&e), None);

    let (from, to) = (place(&e, ruler), place(&e, cylinder));
    pull(&mut e, ruler, to.0 - from.0 + 3, to.1 - from.1 - 21);
    e.refresh_tables();
    assert_eq!(owner(&e), Some(cylinder));
    assert_eq!(e.item(ruler).unwrap().tag, "1A1");
    let seated = (place(&e, cylinder), place(&e, ruler));

    pull(&mut e, cylinder, 30, 30);
    e.refresh_tables();
    let moved = (place(&e, cylinder), place(&e, ruler));
    assert_eq!(moved.0, (seated.0 .0 + 30, seated.0 .1 + 30));
    assert_eq!(moved.1, (seated.1 .0 + 30, seated.1 .1 + 30));
    e.undo();
    e.refresh_tables();
    assert_eq!((place(&e, cylinder), place(&e, ruler)), seated);
    e.undo();
    e.refresh_tables();
    assert_eq!((owner(&e), place(&e, ruler)), (None, from));
}
