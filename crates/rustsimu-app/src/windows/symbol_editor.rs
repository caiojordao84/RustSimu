//! A janela do editor de símbolos: leva os toques, as teclas e as escolhas a
//! [`rustsimu_core::library::libraries::editor`] e mostra o que ele responde.

mod show;
mod store;
mod touch;
pub mod words;

use std::rc::Rc;
use std::time::Instant;

use show::{covered, refresh, sized, view_changed, FILLS, MOST_ZOOM};
use slint::language::KeyboardModifiers;
use slint::{ComponentHandle, VecModel};
use store::{begin, close, save, say};
use touch::{
    cancelled, down, escape, held, hovered, moved, up, zoomed, Gesture, DOUBLE_TAP, FINGER_REACH,
    FINGER_SLOP, HOLD, MOUSE_REACH,
};

use crate::app::link::{on, Link};
use crate::app::state::State;
use crate::sheet::Pinch;
use crate::{AppWindow, DrawHandle, DrawLayer, DrawMark, DrawOp, DrawStyle, Drawing};
use rustsimu_core::files::recovery::SymbolCopy;
use rustsimu_core::library::libraries::editor::{
    Figure, How, SymbolEditor, Tool, STEPS, TEXT_SIZES, WIDTHS,
};
use rustsimu_core::model::symbol::Symbol;
use rustsimu_core::sheet::viewport::View;

pub use store::{can_draw, may_leave, notice, open_blank, open_selected, resume, start, store};

/// Onde se guarda um símbolo; vazio, ainda não está em lado nenhum.
#[derive(Debug, Clone, Default)]
pub struct Place {
    /// A pasta da biblioteca; vazia: a do utilizador, ou uma nova.
    pub library: String,
    pub id: String,
    /// A folha e a peça dela que passa a ter este desenho.
    pub part: Option<(usize, i32)>,
}

struct Open {
    editor: SymbolEditor,
    place: Place,
    view: View,
    size: (f32, f32),
    /// O utilizador já mexeu na vista.
    moved: bool,
    /// O que a vista mostrava ao ajustar-se.
    fitted: (f32, f32, f32, f32),
    gesture: Gesture,
    how: How,
    pinch: Option<Pinch>,
    last_tap: Option<(Instant, f32, f32)>,
    /// O que acabou de acontecer, até ao gesto seguinte.
    message: String,
    /// Os nomes dos bornes que os campos mostram.
    names: Vec<String>,
}

/// O editor: o símbolo aberto, se há algum, e o que passa de um para o outro.
#[derive(Default)]
pub struct Board {
    open: Option<Open>,
    /// Formas copiadas.
    clipboard: Vec<Figure>,
    /// Ao fechar o editor, sai-se do programa.
    leaving: bool,
    /// A cópia do que está por salvar, e a que ficou da última vez.
    copy: Option<SymbolCopy>,
    left: Option<String>,
    layers: Rc<VecModel<DrawLayer>>,
    marks: Rc<VecModel<DrawMark>>,
    handles: Rc<VecModel<DrawHandle>>,
}

impl Board {
    /// Há um símbolo aberto com alterações por salvar.
    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }

    pub fn is_modified(&self) -> bool {
        self.open.as_ref().is_some_and(|o| o.editor.is_modified())
    }

    /// O projeto é outro: o símbolo já não é de nenhuma peça da folha.
    pub fn forget_part(&mut self) {
        if let Some(open) = &mut self.open {
            open.place.part = None;
        }
    }
}

impl Open {
    fn new(editor: SymbolEditor, place: Place) -> Self {
        Self {
            editor,
            place,
            view: View::default(),
            size: (0.0, 0.0),
            moved: false,
            fitted: Default::default(),
            gesture: Gesture::Idle,
            how: How::default(),
            pinch: None,
            last_tap: None,
            message: String::new(),
            names: Vec::new(),
        }
    }

    fn fit(&mut self) {
        let (w, h) = self.size;
        let area = self.editor.area();
        self.view = View::fit_area(area, w, h);
        if self.view.zoom > MOST_ZOOM {
            self.view.zoom = MOST_ZOOM;
            let middle = (area.0 + area.2 / 2.0, area.1 + area.3 / 2.0);
            self.view.center_on(middle.0, middle.1, w, h);
        }
        self.fitted = area;
        self.moved = false;
    }

    fn pointer(&mut self, mouse: bool, keys: &KeyboardModifiers) {
        let reach = if mouse { MOUSE_REACH } else { FINGER_REACH };
        let control = keys.control || keys.meta;
        self.how = How {
            reach: reach / self.view.zoom,
            mouse,
            add: control || keys.shift,
            copy: control,
            straight: keys.shift,
            under: keys.alt,
        };
    }

    fn is_double_tap(&mut self, x: f32, y: f32) -> bool {
        let now = Instant::now();
        let last = self.last_tap.replace((now, x, y));
        let double = last.is_some_and(|(when, x0, y0)| {
            now.duration_since(when) < DOUBLE_TAP && (x - x0).hypot(y - y0) < 3.0 * FINGER_SLOP
        });
        if double {
            self.last_tap = None;
        }
        double
    }
}

/// Abre um símbolo; `active`: no desenho da peça acionada.
pub fn open(ui: &AppWindow, s: &mut State, symbol: Symbol, place: Place, active: bool) {
    match SymbolEditor::open(symbol) {
        Ok(mut editor) => {
            editor.show_active(active);
            begin(ui, s, editor, place);
        }
        Err(e) => {
            let text = e.text_in(s.lang);
            crate::windows::symbols::report(ui, &text);
            ui.app().set_status(text.into());
        }
    }
}

pub fn op(ui: &AppWindow, s: &mut State, op: DrawOp) {
    let g = ui.global::<Drawing>();
    g.set_writing(0);
    let Some(open) = &mut s.drawing.open else {
        return;
    };
    open.message.clear();
    let e = &mut open.editor;
    match op {
        DrawOp::Escape => return escape(ui, s),
        DrawOp::Finish => {
            e.finish();
        }
        DrawOp::CloseLine => {
            e.close_line();
        }
        DrawOp::Undo => e.undo(),
        DrawOp::Redo => e.redo(),
        DrawOp::Copy | DrawOp::Cut => {
            let figures = e.copy();
            if !figures.is_empty() {
                s.drawing.clipboard = figures;
                if op == DrawOp::Cut {
                    let _ = e.delete();
                }
            }
        }
        DrawOp::Paste => {
            e.paste(&s.drawing.clipboard);
        }
        DrawOp::Duplicate => {
            e.duplicate();
        }
        DrawOp::Delete => {
            if let Err(e) = e.delete() {
                say(s, &e);
            }
        }
        DrawOp::SelectAll => e.select_all(),
        DrawOp::Rotate => e.rotate(),
        DrawOp::Mirror => e.mirror(false),
        DrawOp::MirrorV => e.mirror(true),
        DrawOp::Front => e.restack(true),
        DrawOp::Back => e.restack(false),
        DrawOp::Left => e.nudge(-1, 0, false),
        DrawOp::Right => e.nudge(1, 0, false),
        DrawOp::Up => e.nudge(0, -1, false),
        DrawOp::Down => e.nudge(0, 1, false),
        DrawOp::LeftFar => e.nudge(-1, 0, true),
        DrawOp::RightFar => e.nudge(1, 0, true),
        DrawOp::UpFar => e.nudge(0, -1, true),
        DrawOp::DownFar => e.nudge(0, 1, true),
        DrawOp::Fit => {
            open.fit();
            return view_changed(ui, s);
        }
        DrawOp::ZoomIn => return zoomed(ui, s, 1.25, None),
        DrawOp::ZoomOut => return zoomed(ui, s, 0.8, None),
        DrawOp::Step => {
            let at = STEPS.iter().position(|v| *v == e.step()).unwrap_or(0);
            e.set_step(STEPS[(at + 1) % STEPS.len()]);
            view_changed(ui, s);
        }
        DrawOp::Ghost => e.ghost = !e.ghost,
        DrawOp::StartCopy => e.start_active(true),
        DrawOp::StartBlank => e.start_active(false),
        DrawOp::RemoveActive => e.remove_active(),
        DrawOp::Save => {
            save(ui, s);
            return;
        }
        DrawOp::Close if e.is_modified() => return g.set_asking(true),
        DrawOp::Close | DrawOp::Discard => return close(ui, s),
        DrawOp::SaveClose => {
            g.set_asking(false);
            if save(ui, s) {
                close(ui, s);
            } else {
                s.drawing.leaving = false;
            }
            return;
        }
        DrawOp::Stay => {
            s.drawing.leaving = false;
            return g.set_asking(false);
        }
    }
    refresh(ui, s);
}

fn pick_style(ui: &AppWindow, s: &mut State, what: DrawStyle, value: i32) {
    ui.global::<Drawing>().set_writing(0);
    let Some(open) = &mut s.drawing.open else {
        return;
    };
    let e = &mut open.editor;
    let at = value.max(0) as usize;
    match what {
        DrawStyle::Width => e.set_width(WIDTHS[at.min(WIDTHS.len() - 1)]),
        DrawStyle::Dashed => e.set_dashed(value == 1),
        DrawStyle::Fill => e.set_fill(FILLS[at.min(FILLS.len() - 1)]),
        DrawStyle::Alert => e.set_alert(value == 1),
        DrawStyle::Closed => e.set_closed(value == 1),
        DrawStyle::Size => e.set_text_size(TEXT_SIZES[at.min(TEXT_SIZES.len() - 1)]),
    }
    refresh(ui, s);
}

/// Escolheu-se a peça de que ele é o desenho (`like` vazio: nenhuma).
pub fn set_part(ui: &AppWindow, s: &mut State, like: &str) {
    ui.global::<Drawing>().set_picking_part(false);
    if let Some(open) = &mut s.drawing.open {
        open.message.clear();
        open.editor.set_part(like);
        refresh(ui, s);
    }
}

fn terminal_edited(ui: &AppWindow, s: &mut State, index: usize, name: &str) {
    if let Some(open) = &mut s.drawing.open {
        open.editor.rename_terminal(index, name);
        if let Some(shown) = open.names.get_mut(index) {
            *shown = name.trim().to_string();
        }
        refresh(ui, s);
    }
}

/// Liga a janela.
pub(crate) fn connect(ui: &AppWindow, link: &Link) {
    let g = ui.global::<Drawing>();
    {
        let board = &link.state.borrow().drawing;
        g.set_layers(board.layers.clone().into());
        g.set_marks(board.marks.clone().into());
        g.set_handles(board.handles.clone().into());
    }
    on!(g, link, on_show, |ui, s| open_selected(ui, s));
    on!(g, link, on_guide, |ui, s| crate::windows::help::open_guide(
        ui, s
    ));
    on!(g, link, on_guide_ready, |ui, s, path, error| {
        crate::windows::help::guide_ready(ui, s, &path, &error)
    });
    on!(g, link, on_op, |ui, s, what| op(ui, s, what));
    on!(g, link, on_pick_tool, |ui, s, i| {
        ui.global::<Drawing>().set_writing(0);
        if let Some(open) = &mut s.drawing.open {
            open.message.clear();
            open.editor.set_tool(Tool::ALL[(i.max(0) as usize).min(7)]);
            refresh(ui, s);
        }
    });
    on!(g, link, on_pick_active, |ui, s, active| {
        ui.global::<Drawing>().set_writing(0);
        if let Some(open) = &mut s.drawing.open {
            open.message.clear();
            open.editor.show_active(active);
            refresh(ui, s);
        }
    });
    on!(g, link, on_pick_style, |ui, s, what, value| pick_style(
        ui, s, what, value
    ));
    on!(g, link, on_choose_part, |ui, s| {
        crate::windows::symbols::list_parts(ui, s, false);
        ui.global::<Drawing>().set_picking_part(true);
    });
    on!(g, link, on_name_edited, |ui, s, name| {
        if let Some(open) = &mut s.drawing.open {
            open.editor.set_name(&name);
            refresh(ui, s);
        }
    });
    on!(g, link, on_text_edited, |ui, s, text| {
        if let Some(open) = &mut s.drawing.open {
            open.editor.set_text(&text);
            refresh(ui, s);
        }
    });
    on!(g, link, on_terminal_edited, |ui, s, i, name| {
        terminal_edited(ui, s, i.max(0) as usize, &name)
    });
    on!(g, link, on_sized, |ui, s, w, h| sized(ui, s, w, h));
    on!(g, link, on_covered, |ui, s, height| covered(ui, s, height));
    on!(g, link, on_moved, |ui, s, x, y, keys| moved(
        ui, s, x, y, &keys
    ));
    on!(g, link, on_up, |ui, s, x, y, keys| up(ui, s, x, y, &keys));
    on!(g, link, on_hovered, |ui, s, x, y, keys| hovered(
        ui,
        s,
        Some((x, y)),
        &keys
    ));
    on!(g, link, on_left_canvas, |ui, s| hovered(
        ui,
        s,
        None,
        &KeyboardModifiers::default()
    ));
    on!(g, link, on_cancelled, |ui, s| cancelled(ui, s));
    on!(g, link, on_zoomed, |ui, s, delta, x, y| {
        // Roda para cima amplia, ao mesmo ritmo da folha.
        zoomed(ui, s, 1.12_f32.powf(delta / 40.0), Some((x, y)))
    });
    on!(g, link, on_panned, |ui, s, dx, dy| {
        if let Some(open) = &mut s.drawing.open {
            open.view.pan_by(dx, dy);
            open.moved = true;
            view_changed(ui, s);
        }
    });
    on!(g, link, on_pinch_started, |ui, s| {
        cancelled(ui, s);
        if let Some(open) = &mut s.drawing.open {
            open.pinch = Some(Pinch::new(open.view));
        }
    });
    on!(g, link, on_pinched, |ui, s, scale, x, y| {
        let open = s.drawing.open.as_mut();
        if let Some((open, mut pinch)) = open.and_then(|o| o.pinch.map(|p| (o, p))) {
            open.view = pinch.update(scale, x, y);
            open.pinch = Some(pinch);
            open.moved = true;
            view_changed(ui, s);
        }
    });

    let (weak, st) = (ui.as_weak(), link.state.clone());
    g.on_down(move |x, y, mouse, keys, middle| {
        let Some(ui) = weak.upgrade() else {
            return;
        };
        let mut s = st.borrow_mut();
        down(&ui, &mut s, (x, y), mouse, &keys);
        if middle {
            if let Some(open) = &mut s.drawing.open {
                open.gesture = Gesture::Pan(x, y);
            }
        }
        if mouse || middle {
            return;
        }
        let (weak, st) = (ui.as_weak(), Rc::downgrade(&st));
        s.hold.start(slint::TimerMode::SingleShot, HOLD, move || {
            if let (Some(ui), Some(st)) = (weak.upgrade(), st.upgrade()) {
                held(&ui, &mut st.borrow_mut());
            }
        });
    });
}
