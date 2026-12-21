//! Regressões da Fase 1 do plano de reconstrução: edição que não estraga o trabalho do usuário.

use std::path::PathBuf;

use cade_simu_rs::canvas_view::{CanvasInteraction, CanvasMessage, SchematicCanvas};
use cade_simu_rs::model::{SchematicDocument, SchematicItem};
use cade_simu_rs::{CadeSimuApp, EditorTool, Message};
use iced::mouse::{Button, Cursor, Event};
use iced::widget::canvas::{Event as CanvasEvent, Program};
use iced::{Point, Rectangle, Size, Vector};

const CONTACTOR_3P: i32 = 2001;
const ZOOM: f32 = 3.0;

fn blank_app() -> CadeSimuApp {
    let (mut app, _) = CadeSimuApp::new();
    let _ = app.update(Message::NewDocument);
    app
}

fn send(app: &mut CadeSimuApp, message: CanvasMessage) {
    let _ = app.update(Message::Canvas(message));
}

fn place(app: &mut CadeSimuApp, tipo: i32, x: i32, y: i32) -> i32 {
    send(app, CanvasMessage::PlaceComponent { tipo, x, y });
    app.doc.items.last().unwrap().id
}

fn wire(app: &mut CadeSimuApp, from: (i32, i32), to: (i32, i32)) -> i32 {
    let id = app.doc.next_id();
    let w = SchematicItem::new_wire(id, 4000, from.0, from.1, to.0, to.1);
    app.doc.items.push(w);
    id
}

fn ends(app: &CadeSimuApp, id: i32) -> ((i32, i32), (i32, i32)) {
    let i = app.doc.items.iter().find(|i| i.id == id).unwrap();
    ((i.x1, i.y1), (i.x2, i.y2))
}

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("rustsimu_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn cabos_acompanham_todos_os_bornes() {
    let mut app = blank_app();
    let km = place(&mut app, CONTACTOR_3P, 60, 60);
    let pins = cade_simu_rs::sim::graph::item_pin_points(&app.doc.items[0]);
    assert_eq!(pins.len(), 6);
    let wires: Vec<i32> = pins
        .iter()
        .map(|&(x, y)| wire(&mut app, (x, y), (x, y + if y == 60 { -30 } else { 30 })))
        .collect();

    send(
        &mut app,
        CanvasMessage::MoveItem {
            id: km,
            x1: 90,
            y1: 66,
        },
    );
    send(&mut app, CanvasMessage::EndMoveItem { id: km });

    for (&(x, y), &w) in pins.iter().zip(&wires) {
        assert_eq!(ends(&app, w).0, (x + 30, y + 6), "borne em ({x}, {y})");
        // A outra ponta fica no lugar; o fio ganhou um canto para ficar a 90°.
        let far = (x, y + if y == 60 { -30 } else { 30 });
        assert!(
            app.doc
                .items
                .iter()
                .any(|i| i.is_wire() && ((i.x1, i.y1) == far || (i.x2, i.y2) == far)),
            "a outra ponta fica no lugar"
        );
    }
    assert!(app
        .doc
        .items
        .iter()
        .filter(|i| i.is_wire())
        .all(|i| i.x1 == i.x2 || i.y1 == i.y2));

    let _ = app.update(Message::Undo);
    for (&p, &w) in pins.iter().zip(&wires) {
        assert_eq!(ends(&app, w).0, p, "um único desfazer repõe tudo");
    }
}

#[test]
fn cabos_acompanham_selecao_multipla() {
    let mut app = blank_app();
    let a = place(&mut app, CONTACTOR_3P, 60, 60);
    let b = place(&mut app, CONTACTOR_3P, 120, 60);
    let w = wire(&mut app, (66, 60), (66, 30));
    let between = wire(&mut app, (72, 60), (120, 60));
    let ids = vec![a, b];
    send(
        &mut app,
        CanvasMessage::SelectItems {
            ids,
            additive: false,
        },
    );
    send(
        &mut app,
        CanvasMessage::MoveItem {
            id: a,
            x1: 90,
            y1: 60,
        },
    );

    assert_eq!(ends(&app, w), ((96, 60), (66, 30)));
    assert_eq!(ends(&app, between), ((102, 60), (150, 60)));
}

#[test]
fn arraste_nao_captura_cabos_pelo_caminho() {
    let mut app = blank_app();
    let km = place(&mut app, CONTACTOR_3P, 60, 60);
    let foreign = wire(&mut app, (90, 60), (90, 30));
    for x1 in [78, 84, 90, 120] {
        send(&mut app, CanvasMessage::MoveItem { id: km, x1, y1: 60 });
    }
    assert_eq!(ends(&app, foreign), ((90, 60), (90, 30)));
}

#[test]
fn puxar_um_cabo_nao_solta_os_outros_do_aparelho() {
    let mut app = blank_app();
    place(&mut app, CONTACTOR_3P, 60, 60);
    let pulled = wire(&mut app, (60, 60), (60, 30));
    let other = wire(&mut app, (60, 60), (30, 60));
    send(
        &mut app,
        CanvasMessage::MoveItem {
            id: pulled,
            x1: 48,
            y1: 60,
        },
    );
    assert_eq!(ends(&app, other), ((60, 60), (30, 60)));
}

#[test]
fn no_acompanha_o_borne_mas_fica_se_marcar_derivacao() {
    for (through_wire, expected) in [(false, 90), (true, 60)] {
        let mut app = blank_app();
        let km = place(&mut app, CONTACTOR_3P, 60, 60);
        if through_wire {
            wire(&mut app, (30, 60), (60 + 3, 60));
        }
        let id = app.doc.next_id();
        app.doc.items.push(SchematicItem::new_junction(id, 60, 60));
        send(
            &mut app,
            CanvasMessage::MoveItem {
                id: km,
                x1: 90,
                y1: 60,
            },
        );
        assert_eq!(
            ends(&app, id).0 .0,
            expected,
            "cabo passante: {through_wire}"
        );
    }
}

#[test]
fn desconectar_ao_mover_abrange_todos_os_bornes() {
    let mut app = blank_app();
    app.auto_disconnect = true;
    let km = place(&mut app, CONTACTOR_3P, 60, 60);
    wire(&mut app, (66, 60), (66, 30));
    let foreign = wire(&mut app, (90, 60), (90, 30));
    for x1 in [90, 120] {
        send(&mut app, CanvasMessage::MoveItem { id: km, x1, y1: 60 });
    }
    let left: Vec<i32> = app
        .doc
        .items
        .iter()
        .filter(|i| i.is_wire())
        .map(|i| i.id)
        .collect();
    assert_eq!(left, vec![foreign]);
}

fn mouse(app: &mut CadeSimuApp, st: &mut CanvasInteraction, event: Event, wx: i32, wy: i32) {
    let message = {
        let canvas = SchematicCanvas {
            language: Default::default(),
            doc: &app.doc,
            tool: app.tool.clone(),
            selected_id: app.selected_id,
            selected_ids: &app.selected_ids,
            is_shift_pressed: false,
            is_ctrl_pressed: false,
            is_alt_pressed: false,
            sim_running: false,
            show_grid: true,
            snap_to_grid: app.snap_to_grid,
            grid_density: app.grid_density,
            show_texts: true,
            show_terminals: true,
            show_cajetin: true,
            show_full_crosshair: false,
            show_text_grid: false,
            show_alignment_guides: false,
            keep_headers_visible: false,
            show_cell_bounds: false,
            is_dark: false,
            auto_connect: true,
            auto_disconnect: false,
            zoom: ZOOM,
            pan: Vector::new(0.0, 0.0),
            placement_orientation: 0,
            dragging_symbol: None,
            dragging_canonical_symbol: None,
            is_blocked: false,
            wire_colors: &cade_simu_rs::wires::DEFAULT_WIRE_COLORS,
            plain_wires: false,
            wire_anchor: None,
        };
        let at = Point::new(wx as f32 * ZOOM, wy as f32 * ZOOM);
        let bounds = Rectangle::new(Point::ORIGIN, Size::new(900.0, 700.0));
        canvas
            .update(st, CanvasEvent::Mouse(event), bounds, Cursor::Available(at))
            .1
    };
    if let Some(m) = message {
        send(app, m);
    }
}

#[test]
fn arrastar_realinha_peca_fora_da_grade() {
    let mut app = blank_app();
    let id = place(&mut app, 7000, 61, 62);
    let w = wire(&mut app, (61, 62), (61, 30));
    let mut st = CanvasInteraction::default();
    let moved = |p| Event::CursorMoved { position: p };

    mouse(
        &mut app,
        &mut st,
        Event::ButtonPressed(Button::Left),
        61,
        68,
    );
    mouse(&mut app, &mut st, moved(Point::ORIGIN), 61, 68);
    assert_eq!(ends(&app, id).0, (61, 62), "um clique não desloca a peça");

    mouse(&mut app, &mut st, moved(Point::ORIGIN), 91, 68);
    mouse(
        &mut app,
        &mut st,
        Event::ButtonReleased(Button::Left),
        91,
        68,
    );
    let (x, y) = ends(&app, id).0;
    assert_eq!((x % 3, y % 3), (0, 0), "posição final ({x}, {y})");
    assert!(x > 80);
    assert_eq!(ends(&app, w).0, (x, y), "o cabo continua no borne");
}

#[test]
fn alinhar_a_grade_preserva_o_comprimento_do_cabo() {
    let mut app = blank_app();
    let w = wire(&mut app, (61, 60), (121, 60));
    app.select_single(Some(w));
    let _ = app.update(Message::AlignToGrid);
    assert_eq!(ends(&app, w), ((60, 60), (120, 60)));
}

#[test]
fn desfazer_nao_mistura_folhas() {
    let mut app = blank_app();
    place(&mut app, CONTACTOR_3P, 60, 60);
    place(&mut app, CONTACTOR_3P, 120, 60);
    let _ = app.update(Message::AddPageAfter(usize::MAX));
    assert!(app.doc.items.is_empty());
    let _ = app.update(Message::Undo);
    assert!(app.doc.items.is_empty(), "a folha 2 não recebe a folha 1");
    let _ = app.update(Message::SelectPage(0));
    assert_eq!(app.doc.items.len(), 2);
}

#[test]
fn salvar_tudo_grava_no_disco() {
    let dir = temp_dir("salvar_tudo");
    let file = dir.join("p.json");
    let mut app = blank_app();
    place(&mut app, CONTACTOR_3P, 60, 60);
    let _ = app.update(Message::FileSaved(Some(file.clone())));
    place(&mut app, CONTACTOR_3P, 120, 60);
    let _ = app.update(Message::SaveAll);
    assert!(!app.is_modified);
    let saved = cade_simu_rs::io::load_project(&file).unwrap();
    assert_eq!(saved.pages[0].doc.items.len(), 2);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn falha_ao_abrir_nao_redireciona_a_gravacao() {
    let dir = temp_dir("abrir_falha");
    let good = dir.join("bom.json");
    let mut app = blank_app();
    place(&mut app, CONTACTOR_3P, 60, 60);
    let _ = app.update(Message::FileSaved(Some(good.clone())));
    for name in ["mau.json", "mau.qet"] {
        let bad = dir.join(name);
        std::fs::write(&bad, "ilegível").unwrap();
        let _ = app.update(Message::FileOpened(Some(bad.clone())));
        assert_eq!(app.current_file.as_ref(), Some(&good));
        let _ = app.update(Message::SaveDocument);
        assert_eq!(std::fs::read_to_string(&bad).unwrap(), "ilegível");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn projeto_nao_salvo_e_recuperado_na_sessao_seguinte() {
    let dir = temp_dir("sessao");
    let mut app = blank_app();
    app.start_recovery(&dir);
    place(&mut app, CONTACTOR_3P, 60, 60);
    let _ = app.update(Message::RecoveryTick);
    drop(app);

    let (mut app, _) = CadeSimuApp::new();
    app.start_recovery(&dir);
    assert_eq!(app.pending_recoveries.len(), 1);
    let _ = app.view();
    let _ = app.update(Message::RestoreRecovery);
    assert_eq!(app.doc.items.len(), 1);
    assert!(app.is_modified);
    assert!(
        app.current_file.is_none(),
        "salvar deve perguntar o destino"
    );

    // Depois de salvo, não volta a ser oferecido.
    let file = dir.join("salvo.json");
    let _ = app.update(Message::FileSaved(Some(file.clone())));
    drop(app);
    std::fs::remove_file(file).unwrap();
    let (mut app, _) = CadeSimuApp::new();
    app.start_recovery(&dir);
    assert!(app.pending_recoveries.is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn exportacao_cad_identifica_o_que_se_perde() {
    let load = |f: &str| -> SchematicDocument {
        let p = PathBuf::from("Projetos").join(f);
        cade_simu_rs::io::load_document(&p).unwrap()
    };
    let doc = load("Partida Direta.json");
    assert!(cade_simu_rs::conversion::for_cad_export(&doc, 1, false).is_clean());

    let mut app = blank_app();
    send(
        &mut app,
        CanvasMessage::PlaceCanonicalComponent {
            symbol_id: "PAL1".into(),
            x: 60,
            y: 60,
        },
    );
    assert_eq!(app.doc.items.len(), 1);
    let report = cade_simu_rs::conversion::for_cad_export(&app.doc, 1, false);
    assert_eq!(report.dropped.len(), 1, "{report:?}");
}

#[test]
fn cabo_agarra_se_ao_borne_fora_da_grade() {
    let mut app = blank_app();
    // Borne em (61, 62): nenhum ponto da grade de 3 u lhe acerta.
    place(&mut app, 7000, 61, 62);
    app.tool = EditorTool::DrawWire(4000);
    let mut st = CanvasInteraction::default();
    let click = || Event::ButtonPressed(Button::Left);
    mouse(&mut app, &mut st, click(), 62, 61);
    mouse(&mut app, &mut st, click(), 62, 20);
    let w = app.doc.items.iter().find(|i| i.is_wire()).expect("cabo");
    assert_eq!((w.x1, w.y1), (61, 62), "começa no borne");
    // O fio faz um canto para ficar a 90°: a ponta final é a do último troço.
    let w = app.doc.items.iter().rev().find(|i| i.is_wire()).unwrap();
    assert_eq!(
        (w.x2 % 3, w.y2 % 3),
        (0, 0),
        "longe dos bornes segue a grade"
    );
}

#[test]
fn projeto_qet_aberto_e_gravado_mantem_as_posicoes() {
    let dir = temp_dir("qet_regravado");
    let file = dir.join("p.qet");
    let mut app = blank_app();
    place(&mut app, CONTACTOR_3P, 60, 60);
    // Peça da biblioteca, sem equivalente nativo: o ficheiro era gravado com outra escala.
    let mut part = SchematicItem::new_symbol(50, 20000, 120, 60, "-X1");
    part.qet_type = Some("corner".to_string());
    app.doc.items.push(part);
    let places = |app: &CadeSimuApp| {
        let mut v: Vec<_> = app.doc.items.iter().map(|i| (i.tipo, i.x1, i.y1)).collect();
        v.sort_unstable();
        v
    };
    let expected = places(&app);
    let _ = app.update(Message::FileSaved(Some(file.clone())));
    for _ in 0..2 {
        let _ = app.update(Message::FileOpened(Some(file.clone())));
        assert_eq!(places(&app), expected);
        let _ = app.update(Message::SaveDocument);
    }
    let _ = std::fs::remove_dir_all(&dir);
}
