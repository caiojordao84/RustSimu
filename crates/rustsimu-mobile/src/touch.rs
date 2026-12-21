//! Os dedos na folha: premir um comando, tocar, arrastar uma peça ou a folha, traçar um
//! fio e ampliar com dois dedos.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use rustsimu_core::sim::commands;
use slint::ComponentHandle;

use crate::editor::{Tapped, Tool};
use crate::state::State;
use crate::{
    after_sim_change, edited, panel, redraw, refresh_edit, screens, show_wire, view_moved,
};
use crate::{AppWindow, Pinch};

/// Quanto o dedo pode tremer antes de um toque passar a arrasto, em píxeis lógicos.
const SLOP: f32 = 7.0;
/// Folga à volta do dedo para acertar num borne ou numa peça.
const FINGER: f32 = 16.0;

/// Tempo do dedo parado para abrir as propriedades, e entre dois toques seguidos.
const HOLD: Duration = Duration::from_millis(500);
const DOUBLE_TAP: Duration = Duration::from_millis(350);

/// O que o dedo está a fazer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Gesture {
    Idle,
    /// Comando premido na folha, para o soltar com o dedo.
    Command(i32),
    /// Pousado em `(x, y)`: ainda pode ser um toque ou um arrasto.
    Down(f32, f32),
    Pan(f32, f32),
    Item,
    Wire,
}

impl State {
    /// Folga do dedo em unidades da folha, sem chegar ao borne seguinte.
    fn reach(&self) -> f32 {
        (FINGER / self.view.zoom).clamp(2.2, 5.0)
    }
}

fn down(ui: &AppWindow, s: &mut State, x: f32, y: f32) {
    s.gesture = Gesture::Down(x, y);
    if s.running {
        let (wx, wy) = s.view.to_world(x, y);
        if let Some(id) = commands::command_at(s.doc(), wx, wy) {
            s.gesture = Gesture::Command(id);
            s.press(s.editor.active, id);
            after_sim_change(ui, s);
        }
    }
}

/// O dedo ficou parado: abre as propriedades do que está debaixo dele.
fn held(ui: &AppWindow, s: &mut State) {
    if let Gesture::Down(x, y) = s.gesture {
        if open_properties(ui, s, x, y) {
            // Levantar o dedo já não é um toque.
            s.gesture = Gesture::Idle;
        }
    }
}

fn open_properties(ui: &AppWindow, s: &mut State, x: f32, y: f32) -> bool {
    if s.running || s.editor.tool != Tool::Select {
        return false;
    }
    let (wx, wy) = s.view.to_world(x, y);
    if !s.editor.select_at(wx, wy, s.reach()) {
        return false;
    }
    refresh_edit(ui, s);
    panel::open(ui, s);
    true
}

/// O segundo de dois toques seguidos no mesmo sítio?
fn is_double_tap(s: &mut State, x: f32, y: f32) -> bool {
    let now = Instant::now();
    let last = s.last_tap.replace((now, x, y));
    let double = last.is_some_and(|(when, x0, y0)| {
        now.duration_since(when) < DOUBLE_TAP && (x - x0).hypot(y - y0) < 3.0 * SLOP
    });
    if double {
        s.last_tap = None;
    }
    double
}

/// Diz se a vista andou.
fn moved(ui: &AppWindow, s: &mut State, x: f32, y: f32) -> bool {
    if let Gesture::Down(x0, y0) = s.gesture {
        if (x - x0).hypot(y - y0) < SLOP {
            return false;
        }
        let (wx, wy) = s.view.to_world(x0, y0);
        let reach = s.reach();
        s.gesture = if s.running {
            Gesture::Pan(x0, y0)
        } else if s.editor.start_drag(wx, wy, reach) {
            Gesture::Item
        } else if s.editor.start_wire_drag(wx, wy, reach) {
            Gesture::Wire
        } else {
            Gesture::Pan(x0, y0)
        };
    }
    let (wx, wy) = s.view.to_world(x, y);
    match s.gesture {
        Gesture::Pan(x0, y0) => {
            s.view.pan_by(x - x0, y - y0);
            s.gesture = Gesture::Pan(x, y);
            return true;
        }
        Gesture::Item => {
            if s.editor.drag_to(wx, wy) {
                refresh_edit(ui, s);
                redraw(ui, s, true);
            }
        }
        Gesture::Wire => {
            let route = s.editor.wire_preview(wx, wy, s.reach());
            show_wire(ui, s, route);
        }
        _ => {}
    }
    false
}

fn up(ui: &AppWindow, s: &mut State, x: f32, y: f32) {
    let (wx, wy) = s.view.to_world(x, y);
    match std::mem::replace(&mut s.gesture, Gesture::Idle) {
        Gesture::Command(id) => {
            s.release(s.editor.active, id);
            after_sim_change(ui, s);
        }
        Gesture::Item => {
            s.editor.end_drag();
            edited(ui, s);
        }
        Gesture::Down(..) | Gesture::Wire if !s.running => {
            let double = is_double_tap(s, x, y);
            if double && open_properties(ui, s, x, y) {
                return;
            }
            // Tocar na folha, fora do painel, fecha-o.
            panel::close(ui, s);
            match s.editor.tap(wx, wy, s.reach()) {
                Tapped::Nothing => {}
                Tapped::Selection => refresh_edit(ui, s),
                Tapped::Changed => {
                    // Uma folha a ser desenhada não volta a ajustar-se sozinha.
                    s.moved = true;
                    edited(ui, s);
                }
                Tapped::NewText(_) => {
                    s.moved = true;
                    edited(ui, s);
                    screens::ask_text(ui, s);
                }
            }
        }
        _ => {}
    }
}

/// O sistema ficou com o gesto (dois dedos, ou outra aplicação): nada fica a meio.
fn cancelled(ui: &AppWindow, s: &mut State) {
    match std::mem::replace(&mut s.gesture, Gesture::Idle) {
        Gesture::Command(id) => {
            s.release(s.editor.active, id);
            after_sim_change(ui, s);
        }
        Gesture::Item => {
            s.editor.cancel_drag();
            refresh_edit(ui, s);
            redraw(ui, s, true);
        }
        Gesture::Wire => refresh_edit(ui, s),
        _ => {}
    }
}

pub fn connect(ui: &AppWindow, state: &Rc<RefCell<State>>) {
    let (weak, st) = (ui.as_weak(), state.clone());
    ui.on_sheet_down(move |x, y| {
        let Some(ui) = weak.upgrade() else {
            return;
        };
        let mut s = st.borrow_mut();
        down(&ui, &mut s, x, y);
        let (weak, st) = (ui.as_weak(), Rc::downgrade(&st));
        s.hold.start(slint::TimerMode::SingleShot, HOLD, move || {
            if let (Some(ui), Some(st)) = (weak.upgrade(), st.upgrade()) {
                held(&ui, &mut st.borrow_mut());
            }
        });
    });

    let (weak, st) = (ui.as_weak(), state.clone());
    ui.on_sheet_moved(move |x, y| {
        if let Some(ui) = weak.upgrade() {
            let panned = moved(&ui, &mut st.borrow_mut(), x, y);
            if panned {
                view_moved(&ui, &st);
            }
        }
    });

    let (weak, st) = (ui.as_weak(), state.clone());
    ui.on_sheet_up(move |x, y| {
        if let Some(ui) = weak.upgrade() {
            up(&ui, &mut st.borrow_mut(), x, y);
        }
    });

    let (weak, st) = (ui.as_weak(), state.clone());
    ui.on_sheet_cancelled(move || {
        if let Some(ui) = weak.upgrade() {
            cancelled(&ui, &mut st.borrow_mut());
        }
    });

    let (weak, st) = (ui.as_weak(), state.clone());
    ui.on_zoom_at(move |delta, x, y| {
        if let Some(ui) = weak.upgrade() {
            let mut s = st.borrow_mut();
            // Roda para cima amplia; ~12 % por passo da roda.
            let factor = 1.12_f32.powf(delta / 120.0 * 3.0);
            let zoom = s.view.zoom * factor;
            s.view.zoom_around(zoom, x, y);
            drop(s);
            view_moved(&ui, &st);
        }
    });

    let (weak, st) = (ui.as_weak(), state.clone());
    ui.on_pinch_started(move || {
        if let Some(ui) = weak.upgrade() {
            let mut s = st.borrow_mut();
            cancelled(&ui, &mut s);
            s.pinch = Some(Pinch::new(s.view));
        }
    });

    let (weak, st) = (ui.as_weak(), state.clone());
    ui.on_pinch_updated(move |scale, cx, cy| {
        if let Some(ui) = weak.upgrade() {
            let mut s = st.borrow_mut();
            let Some(mut pinch) = s.pinch else {
                return;
            };
            s.view = pinch.update(scale, cx, cy);
            s.pinch = Some(pinch);
            drop(s);
            view_moved(&ui, &st);
        }
    });
}
