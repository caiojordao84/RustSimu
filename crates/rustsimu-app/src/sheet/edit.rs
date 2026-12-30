//! As ordens de edição que vêm dos menus, dos botões e do teclado.

use crate::app::link::{on, Link};
use slint::{ComponentHandle, Model, ModelRc, VecModel};

use crate::app::state::{self, State};
use crate::sheet::draw::redraw;
use crate::sheet::editor::{Editor, Tool};
use crate::sheet::pages::{page_changed, page_frame};
use crate::sheet::{panel, screens, view};
use crate::{AppWindow, EditOp, WirePiece};
use rustsimu_core::editing::selection::Paste;
use rustsimu_core::editing::transform::Op;
use rustsimu_core::editing::Shape;

/// Mostra a ferramenta, a seleção e o que se pode fazer a seguir.
pub(crate) fn refresh_edit(ui: &AppWindow, state: &mut State) {
    if state.editor.refresh_tables() {
        redraw(ui, state, true);
    }
    panel::follow_selection(ui, state);
    let e = &state.editor;
    ui.app().set_modified(e.modified);
    ui.app().set_can_undo(e.can_undo());
    ui.app().set_can_redo(e.can_redo());
    ui.app().set_tool(match e.tool {
        Tool::Select => 0,
        Tool::Wire(tipo) if state::is_tube(tipo) => 2,
        Tool::Wire(_) => 1,
        Tool::Text => 3,
        Tool::Place(_) | Tool::Circuit(_) => 4,
        Tool::Junction => 5,
        Tool::Shape(Shape::Cable) => 12,
        Tool::Shape(shape) => 6 + shape_index(shape),
        Tool::Fill => 11,
    });
    // Entre várias peças, os fios e os nós já se veem pela cor: com uma caixa cada um, um bloco
    // inteiro escolhido não se lia.
    let boxed = |i: &rustsimu_core::model::SchematicItem| {
        !(state.gpu && e.chosen.len() > 1 && (i.is_wire() || i.is_junction()))
    };
    let boxes: Vec<WirePiece> = (e.doc().items.iter())
        .filter(|i| e.chosen.contains(&i.id) && boxed(i))
        .map(|i| {
            let (x1, y1, x2, y2) = rustsimu_core::symbols::identity::item_bounds(i);
            let [x1, y1, x2, y2] = [x1, y1, x2, y2].map(|v| v as f32);
            WirePiece { x1, y1, x2, y2 }
        })
        .collect();
    ui.app().set_has_selection(!e.chosen.is_empty());
    ui.app().set_can_paste(!state.clipboard.is_empty());
    ui.app().set_can_paste_info(state.copied_info.is_some());
    if state.gpu && state.drawn_choice != e.chosen {
        // As peças selecionadas mudam de cor na folha.
        state.drawn_choice.clone_from(&e.chosen);
        state.gpu_dirty = true;
        ui.window().request_redraw();
    }
    ui.app()
        .set_selection(std::rc::Rc::new(slint::VecModel::from(boxes)).into());
    show_wire(ui, state, Vec::new());
    screens::hide_landing(ui, state);
    screens::refresh_chips(ui, state);
    ui.app().set_status(state.status().into());
}

/// O fio a meio: a ponta de onde sai e o caminho até ao dedo.
pub(crate) fn show_wire(
    ui: &AppWindow,
    state: &State,
    route: Vec<rustsimu_core::project::wires::Segment>,
) {
    let start = state.editor.wire_from().map(|p| (p, p));
    let pieces: Vec<WirePiece> = start
        .into_iter()
        .chain(route)
        .map(|(a, b)| WirePiece {
            x1: a.0 as f32,
            y1: a.1 as f32,
            x2: b.0 as f32,
            y2: b.1 as f32,
        })
        .collect();
    if pieces.is_empty() && ui.app().get_wire_preview().row_count() == 0 {
        return;
    }
    ui.app()
        .set_wire_preview(ModelRc::new(VecModel::from(pieces)));
}

/// Depois de alterar o projeto: folha, peças usadas e lista.
pub(crate) fn edited(ui: &AppWindow, state: &mut State) {
    refresh_edit(ui, state);
    ui.app()
        .set_sheet_background(view::background_index(state) as i32);
    ui.app()
        .set_wire_thickness(state.doc().settings.line_thickness);
    view::show_headers(ui, state);
    redraw(ui, state, true);
    screens::refresh_used(ui, state);
    screens::refresh_list(ui, state);
}

/// Copiar, colar, selecionar, agrupar e mover a seleção, pelos menus e pelas teclas.
pub(crate) fn edit_op(ui: &AppWindow, state: &mut State, op: EditOp) {
    if state.running {
        return;
    }
    let lang = state.lang;
    let e = &mut state.editor;
    let count = e.chosen.len();
    let say: Option<String> = match op {
        EditOp::Copy | EditOp::Cut if count > 0 => {
            state.clipboard = e.copy();
            if op == EditOp::Cut {
                e.delete_selected();
                Some(lang.format("{} elemento(s) recortado(s).", &[&count]))
            } else {
                Some(lang.format("{} elemento(s) copiado(s).", &[&count]))
            }
        }
        EditOp::Paste | EditOp::PasteInPlace => {
            let pieces = state.clipboard.clone();
            let mut brought = |e: &mut Editor| {
                state.shelf.catalog.reload();
                let catalog = &state.shelf.catalog;
                rustsimu_core::library::articles::adopt_missing(&mut e.parts, &e.pages, catalog);
            };
            if op == EditOp::Paste {
                let n = e.paste(pieces, Paste::Shifted(10));
                brought(e);
                (n > 0).then(|| lang.format("{} elemento(s) colado(s).", &[&n]))
            } else {
                let n = e.paste(pieces, Paste::InPlace);
                brought(e);
                (n > 0).then(|| lang.format("{} elemento(s) colado(s) na posição original.", &[&n]))
            }
        }
        EditOp::Duplicate => {
            let n = e.duplicate();
            (n > 0).then(|| lang.format("{} elemento(s) duplicado(s).", &[&n]))
        }
        EditOp::SelectAll => {
            e.select_all();
            let n = e.chosen.len();
            Some(lang.format("Todos os elementos selecionados (total: {}).", &[&n]))
        }
        EditOp::Deselect => {
            e.select(None);
            Some(lang.tr("Seleção anulada.").to_string())
        }
        EditOp::Invert => {
            e.invert_selection();
            let n = e.chosen.len();
            Some(lang.format("Seleção invertida ({} elementos).", &[&n]))
        }
        EditOp::Group => Some(match e.group() {
            Some(gid) => lang.format("{} elementos agrupados no Grupo #{}.", &[&count, &gid]),
            None => lang
                .tr("Selecione ao menos 2 elementos para agrupar (Ctrl+G).")
                .to_string(),
        }),
        EditOp::Ungroup => Some(match e.ungroup() {
            0 => lang
                .tr("Nenhum grupo encontrado na seleção atual (Ctrl+Shift+G).")
                .to_string(),
            n => lang.format(
                "Grupo(s) desagrupado(s) ({} elementos tornaram-se independentes).",
                &[&n],
            ),
        }),
        EditOp::RotateCcw => {
            e.transform(Op::RotateCcw);
            None
        }
        EditOp::MirrorV => {
            e.transform(Op::MirrorV);
            None
        }
        EditOp::Align if count > 0 => Some(if e.align_to_grid() {
            lang.tr("Elemento alinhado à grade.").to_string()
        } else {
            lang.tr("A seleção já está alinhada à grade.").to_string()
        }),
        EditOp::Left | EditOp::Right | EditOp::Up | EditOp::Down => {
            nudge(e, op, 1);
            None
        }
        EditOp::LeftFar | EditOp::RightFar | EditOp::UpFar | EditOp::DownFar => {
            nudge(e, op, 5);
            None
        }
        EditOp::CopyInfo => e.copy_info().map(|info| {
            state.copied_info = Some(info);
            let id = e.selected.unwrap_or_default();
            lang.format("Informações do elemento #{} copiadas.", &[&id])
        }),
        EditOp::PasteInfo => match &state.copied_info {
            Some(info) if e.paste_info(info) => {
                let id = e.selected.unwrap_or_default();
                Some(lang.format("Informações coladas no elemento #{}.", &[&id]))
            }
            _ => None,
        },
        _ => None,
    };
    edited(ui, state);
    if let Some(text) = say {
        ui.app().set_status(text.into());
    }
}

pub(crate) fn nudge(e: &mut Editor, op: EditOp, step: i32) {
    let (dx, dy) = match op {
        EditOp::Left | EditOp::LeftFar => (-step, 0),
        EditOp::Right | EditOp::RightFar => (step, 0),
        EditOp::Up | EditOp::UpFar => (0, -step),
        _ => (0, step),
    };
    e.nudge(dx, dy);
}

/// Desfazer ou refazer; a alteração pode ser noutra folha.
pub(crate) fn travel(ui: &AppWindow, state: &mut State, back: bool) {
    state.settle();
    let page = state.editor.active;
    let count = state.editor.pages.len();
    let open = state.props.as_ref().map(|p| p.id);
    if back {
        state.editor.undo();
    } else {
        state.editor.redo();
    }
    if state.editor.active != page || state.editor.pages.len() != count {
        page_changed(ui, state);
    } else {
        page_frame(ui, state);
        if let Some(id) = open.filter(|id| state.editor.item(*id).is_some()) {
            // Com o painel aberto vê-se nele o que se desfez.
            state.editor.select(Some(id));
        }
    }
    edited(ui, state);
    panel::rebuild(ui, state);
}

/// As formas pela ordem do menu Inserir: ferramentas 6 a 10.
const SHAPES: [Shape; 5] = [
    Shape::TextField,
    Shape::Line,
    Shape::Rect,
    Shape::Circle,
    Shape::Arc,
];

fn shape_index(shape: Shape) -> i32 {
    SHAPES.iter().position(|s| *s == shape).unwrap_or(0) as i32
}

/// 0 selecionar, 1 fio, 2 tubo, 3 texto, 5 nó, 6 campo de texto, 7 linha, 8 retângulo,
/// 9 círculo, 10 arco, 11 balde, 12 cabo (4 é colocar uma peça, que se escolhe na biblioteca).
pub(crate) fn pick_tool(ui: &AppWindow, state: &mut State, index: i32) {
    let tool = match index {
        1 => Tool::Wire(state.wire_kind),
        2 => Tool::Wire(state.tube_kind),
        3 => Tool::Text,
        5 => Tool::Junction,
        6..=10 => Tool::Shape(SHAPES[(index - 6) as usize]),
        11 => Tool::Fill,
        12 => Tool::Shape(Shape::Cable),
        _ => Tool::Select,
    };
    state.editor.set_tool(tool);
    refresh_edit(ui, state);
}

/// Esc ou botão direito a desenhar: larga o fio ou a forma a meio e fica na ferramenta; sem
/// nada a meio, volta a Selecionar.
pub(crate) fn cancel_action(ui: &AppWindow, state: &mut State) {
    state.zoom_area = false;
    if state.editor.wire_from().is_some() {
        state.editor.end_wire();
        refresh_edit(ui, state);
    } else {
        pick_tool(ui, state, 0);
    }
}

/// Mostra nos menus como os fios reagem a colocar e mover peças.
pub(crate) fn wiring_shown(ui: &AppWindow, s: &State) {
    ui.app().set_wire_connect(s.editor.wiring.connect);
    ui.app().set_wire_disconnect(s.editor.wiring.disconnect);
}

/// Editar › Conectar fios ao inserir (0) ou Desconectar fios ao mover (1), com
/// a mensagem na barra de estado.
pub(crate) fn toggle_wiring(ui: &AppWindow, s: &mut State, which: i32) {
    let lang = s.lang;
    let w = &mut s.editor.wiring;
    let text = if which == 0 {
        w.connect = !w.connect;
        let on = if w.connect { "Ativada" } else { "Desativada" };
        lang.format("Autoconexão de terminais: {}", &[&lang.tr(on)])
    } else {
        w.disconnect = !w.disconnect;
        let on = if w.disconnect {
            "Ativado"
        } else {
            "Desativado"
        };
        lang.format("Desconectar ao mover: {}", &[&lang.tr(on)])
    };
    s.save_editing();
    wiring_shown(ui, s);
    ui.app().set_status(text.into());
}

/// Liga as ordens de edição.
pub(crate) fn connect(ui: &AppWindow, link: &Link) {
    // Edição
    on!(ui.app(), link, on_pick_tool, |ui, s, index| {
        // Esc, ou outra ferramenta, desiste do zoom numa área.
        s.zoom_area = false;
        pick_tool(ui, s, index)
    });
    on!(ui.app(), link, on_cancel_action, |ui, s| cancel_action(
        ui, s
    ));
    on!(ui.app(), link, on_undo, |ui, s| travel(ui, s, true));
    on!(ui.app(), link, on_redo, |ui, s| travel(ui, s, false));
    on!(ui.app(), link, on_rotate, |ui, s| {
        s.editor.transform(Op::RotateCw);
        edited(ui, s)
    });
    on!(ui.app(), link, on_mirror, |ui, s| {
        s.editor.transform(Op::MirrorH);
        edited(ui, s)
    });
    on!(ui.app(), link, on_delete_selected, |ui, s| {
        s.editor.delete_selected();
        edited(ui, s)
    });
    on!(ui.app(), link, on_edit_op, |ui, s, op| edit_op(ui, s, op));
    on!(ui.app(), link, on_wiring_toggled, |ui, s, which| {
        toggle_wiring(ui, s, which)
    });
}
