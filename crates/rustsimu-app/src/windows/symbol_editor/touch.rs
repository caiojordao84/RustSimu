//! O rato e os dedos no desenho.

use std::time::Duration;

use slint::language::KeyboardModifiers;
use slint::ComponentHandle;

use super::op;
use super::show::{paint, refresh, view_changed};
use crate::app::state::State;
use crate::{AppWindow, DrawOp, Drawing};
use rustsimu_core::library::libraries::editor::{Done, Tool};

/// Quanto se pode tremer antes de um toque passar a arrasto, e a folga à volta do ponto para acertar
/// numa linha ou numa pega, em píxeis lógicos.
const MOUSE_SLOP: f32 = 3.0;
pub(super) const FINGER_SLOP: f32 = 7.0;
pub(super) const MOUSE_REACH: f32 = 7.0;
pub(super) const FINGER_REACH: f32 = 18.0;
/// Tempo do dedo parado para juntar à seleção, e entre dois toques seguidos.
pub(super) const HOLD: Duration = Duration::from_millis(500);
pub(super) const DOUBLE_TAP: Duration = Duration::from_millis(350);

/// O que se está a fazer na tela.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Gesture {
    Idle,
    /// Pousado em `(x, y)`: ainda pode ser um toque ou um arrasto.
    Down(f32, f32),
    Pan(f32, f32),
    Drag,
    /// O dedo parado já fez o que tinha a fazer: levantá-lo não é um toque.
    Held,
}

pub(super) fn down(
    ui: &AppWindow,
    s: &mut State,
    (x, y): (f32, f32),
    mouse: bool,
    keys: &KeyboardModifiers,
) {
    ui.global::<Drawing>().set_writing(0);
    let Some(open) = &mut s.drawing.open else {
        return;
    };
    open.message.clear();
    open.pointer(mouse, keys);
    open.gesture = Gesture::Down(x, y);
}

/// O dedo ficou parado: junta à seleção o que está debaixo dele, ou abre uma caixa no vazio.
pub(super) fn held(ui: &AppWindow, s: &mut State) {
    let Some(open) = &mut s.drawing.open else {
        return;
    };
    if let Gesture::Down(x, y) = open.gesture {
        let (at, how) = (open.view.to_world(x, y), open.how);
        if open.editor.hold(at, how) {
            open.gesture = match open.editor.is_boxing() {
                true => Gesture::Drag,
                false => Gesture::Held,
            };
            refresh(ui, s);
        }
    }
}

pub(super) fn moved(ui: &AppWindow, s: &mut State, x: f32, y: f32, keys: &KeyboardModifiers) {
    let Some(open) = &mut s.drawing.open else {
        return;
    };
    open.pointer(open.how.mouse, keys);
    let how = open.how;
    match open.gesture {
        Gesture::Down(x0, y0) => {
            let slop = if how.mouse { MOUSE_SLOP } else { FINGER_SLOP };
            if (x - x0).hypot(y - y0) < slop {
                return;
            }
            s.hold.stop();
            // Parte do ponto onde se pousou, e não de onde se deixou de tremer.
            if open.editor.start_drag(open.view.to_world(x0, y0), how) {
                open.gesture = Gesture::Drag;
                open.editor.drag(open.view.to_world(x, y), how);
                refresh(ui, s);
            } else {
                open.gesture = Gesture::Pan(x0, y0);
                moved(ui, s, x, y, keys);
            }
        }
        Gesture::Drag => {
            open.editor.drag(open.view.to_world(x, y), how);
            paint(ui, s);
        }
        Gesture::Pan(px, py) => {
            open.view.pan_by(x - px, y - py);
            open.gesture = Gesture::Pan(x, y);
            open.moved = true;
            view_changed(ui, s);
        }
        Gesture::Idle | Gesture::Held => {}
    }
}

pub(super) fn up(ui: &AppWindow, s: &mut State, x: f32, y: f32, keys: &KeyboardModifiers) {
    s.hold.stop();
    let Some(open) = &mut s.drawing.open else {
        return;
    };
    open.pointer(open.how.mouse, keys);
    let mut how = open.how;
    let at = open.view.to_world(x, y);
    let done = match std::mem::replace(&mut open.gesture, Gesture::Idle) {
        Gesture::Down(..) => {
            let double = open.is_double_tap(x, y);
            let look = open.editor.look();
            if double && open.editor.tool() == Tool::Select && look.text.is_some() {
                // Dois toques num texto: escreve-se por cima dele.
                Done::Text
            } else {
                how.under |= double;
                open.editor.tap(at, how)
            }
        }
        Gesture::Drag => open.editor.end_drag(at, how),
        _ => return,
    };
    if how.mouse {
        // O próximo ponto mostra-se logo, sem esperar que o rato se mexa.
        open.editor.hover(Some(at), how);
    }
    refresh(ui, s);
    if done == Done::Text {
        write(ui, s);
    }
}

/// Leva o teclado ao texto escolhido.
fn write(ui: &AppWindow, s: &State) {
    if s.drawing.open.is_some() {
        let g = ui.global::<Drawing>();
        g.set_props_open(true);
        g.set_writing(g.get_writing() + 1);
    }
}

pub(super) fn hovered(
    ui: &AppWindow,
    s: &mut State,
    at: Option<(f32, f32)>,
    keys: &KeyboardModifiers,
) {
    let Some(open) = &mut s.drawing.open else {
        return;
    };
    open.pointer(true, keys);
    let at = at.map(|(x, y)| open.view.to_world(x, y));
    let how = open.how;
    if open.editor.hover(at, how) {
        paint(ui, s);
    }
}

/// O sistema ficou com o gesto, ou começou outro com dois dedos: nada fica a meio.
pub(super) fn cancelled(ui: &AppWindow, s: &mut State) {
    s.hold.stop();
    if let Some(open) = &mut s.drawing.open {
        let dragging = std::mem::replace(&mut open.gesture, Gesture::Idle) == Gesture::Drag;
        // Uma linha de vários cantos não se perde por se ampliar a meio dela.
        if dragging && open.editor.points_marked() < 2 {
            open.editor.cancel();
        }
        refresh(ui, s);
    }
}

pub(super) fn zoomed(ui: &AppWindow, s: &mut State, factor: f32, at: Option<(f32, f32)>) {
    if let Some(open) = &mut s.drawing.open {
        let (x, y) = at.unwrap_or((open.size.0 / 2.0, open.size.1 / 2.0));
        open.view.zoom_around(open.view.zoom * factor, x, y);
        open.moved = true;
        view_changed(ui, s);
    }
}

pub(super) fn escape(ui: &AppWindow, s: &mut State) {
    let g = ui.global::<Drawing>();
    let Some(open) = &mut s.drawing.open else {
        return;
    };
    if g.get_asking() {
        s.drawing.leaving = false;
        g.set_asking(false);
    } else if g.get_picking_part() {
        g.set_picking_part(false);
    } else if g.get_props_open() && !ui.app().get_desktop() {
        g.set_props_open(false);
    } else if open.editor.escape() {
        open.gesture = Gesture::Idle;
        refresh(ui, s);
    } else {
        op(ui, s, DrawOp::Close);
    }
}
