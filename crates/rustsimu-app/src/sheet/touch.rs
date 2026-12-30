//! Os dedos na folha: premir um comando, tocar, arrastar uma peça ou a folha, traçar um
//! fio e ampliar com dois dedos.

use std::cell::RefCell;
use std::rc::Rc;
use web_time::{Duration, Instant};

use slint::ComponentHandle;

use crate::app::pace;
use crate::app::state::State;
use crate::sheet::draw::{redraw, view_moved};
use crate::sheet::edit::{edited, refresh_edit, show_wire};
use crate::sheet::editor::{Tapped, Tool};
use crate::sheet::simulation::after_sim_change;
use crate::sheet::Pinch;
use crate::sheet::{panel, screens};
use crate::AppWindow;
use rustsimu_core::sim::commands;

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
    /// Retângulo de seleção com o rato, desde `(x, y)`.
    Marquee(f32, f32),
    /// Retângulo da área a ampliar, desde `(x, y)`, com o rato ou o dedo.
    ZoomArea(f32, f32),
    /// O dedo ficou parado em `(x, y)`: o menu da folha abre ao levantá-lo (aberto
    /// antes, o Android fechá-lo-ia logo).
    Held(f32, f32),
}

/// Com que se toca na folha.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Pointer {
    /// Rato (ou caneta), não dedo: arrastar no vazio seleciona em vez de mover a folha.
    pub mouse: bool,
    /// Ctrl ou Shift: junta à seleção.
    pub add: bool,
    /// Ctrl (ou Cmd): arrastar uma peça leva uma cópia dela.
    pub copy: bool,
    /// Alt: o clique escolhe a peça de baixo.
    pub alt: bool,
    /// Shift: endireita a forma que se desenha.
    pub shift: bool,
}

impl State {
    /// Folga do dedo em unidades da folha, sem chegar ao borne seguinte.
    pub(crate) fn reach(&self) -> f32 {
        (FINGER / self.view.zoom).clamp(2.2, 5.0)
    }
}

fn down(ui: &AppWindow, s: &mut State, x: f32, y: f32, pointer: Pointer, middle: bool) {
    s.pointer = pointer;
    s.editor.constrain = pointer.shift;
    s.gesture = if middle {
        // O botão do meio move a folha.
        Gesture::Pan(x, y)
    } else {
        Gesture::Down(x, y)
    };
    if s.running && !middle {
        let (wx, wy) = s.view.to_world(x, y);
        if let Some(id) = commands::command_at(s.doc(), wx, wy) {
            s.gesture = Gesture::Command(id);
            pace::timed("comando", || {
                s.press(s.editor.active, id);
                after_sim_change(ui, s);
            });
        } else if let Some(id) = commands::drive_at(s.doc(), wx, wy) {
            crate::windows::drive::open(ui, s, s.editor.active, id);
        } else if let Some(id) = commands::meter_at(s.doc(), wx, wy) {
            crate::windows::meters::open(ui, s, s.editor.active, id);
        }
    }
}

/// O dedo ficou parado: escolhe o que está debaixo dele, e o menu abre ao levantá-lo.
fn held(ui: &AppWindow, s: &mut State) {
    if let Gesture::Down(x, y) = s.gesture {
        if prepare_menu(ui, s, x, y) {
            s.gesture = Gesture::Held(x, y);
        }
    }
}

/// Seleciona o que está em `(x, y)` (fica a seleção, se for dela) e prepara o menu da
/// folha. Não há menu a simular nem com outra ferramenta.
fn prepare_menu(ui: &AppWindow, s: &mut State, x: f32, y: f32) -> bool {
    if s.running || s.editor.tool != Tool::Select {
        return false;
    }
    panel::close(ui, s);
    let (wx, wy) = s.view.to_world(x, y);
    let hit = s.editor.hit(wx, wy, s.reach());
    if hit.is_none_or(|id| !s.editor.chosen.contains(&id)) {
        s.editor.select(hit);
    }
    refresh_edit(ui, s);
    let item = hit.and_then(|id| s.editor.item(id));
    let part = item.is_some_and(|i| !i.is_wire() && !i.is_junction());
    let links = match item.map(|i| i.tag.trim()) {
        Some(tag) if !tag.is_empty() && part => s.lang.format("Contatos e peças de {}", &[&tag]),
        _ => String::new(),
    };
    ui.app().set_menu_item(item.is_some());
    ui.app().set_menu_part(part);
    ui.app()
        .set_menu_symbol(item.is_some_and(crate::windows::symbol_editor::can_draw));
    ui.app().set_menu_links(links.into());
    true
}

/// Botão direito do rato: o menu abre logo; com uma ferramenta na mão, larga-a.
fn context(ui: &AppWindow, s: &mut State, x: f32, y: f32) {
    cancelled(ui, s);
    if !s.running && s.editor.tool != Tool::Select {
        return crate::sheet::edit::cancel_action(ui, s);
    }
    if prepare_menu(ui, s, x, y) {
        ui.invoke_show_sheet_menu(x, y);
    }
}

/// Uma entrada do menu da folha que não é uma operação de Editar.
pub fn menu_op(ui: &AppWindow, s: &mut State, op: i32) {
    panel::open(ui, s);
    if op == 1 {
        panel::pick_tab(ui, s, true);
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

/// Dois toques na legenda abrem as propriedades da folha: é lá que se escreve o que ela mostra.
fn open_sheet(ui: &AppWindow, s: &mut State, x: f32, y: f32) -> bool {
    let (wx, wy) = s.view.to_world(x, y);
    if s.running
        || s.editor.tool != Tool::Select
        || !rustsimu_core::sheet::title_block::is_at(s.doc(), wx, wy)
    {
        return false;
    }
    panel::close(ui, s);
    screens::ask_page_properties(ui, s);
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
        let mouse = s.pointer.mouse;
        s.gesture = if s.zoom_area {
            Gesture::ZoomArea(x0, y0)
        } else if s.running {
            Gesture::Pan(x0, y0)
        } else if mouse && s.pointer.copy && s.editor.start_copy_drag(wx, wy, reach) {
            let text = s.lang.tr("Solte a cópia no local desejado.");
            ui.app().set_status(text.into());
            Gesture::Item
        } else if s.editor.start_drag(wx, wy, reach, mouse && !s.pointer.add) {
            Gesture::Item
        } else if s.editor.start_wire_drag(wx, wy, reach) {
            Gesture::Wire
        } else if mouse && s.editor.tool == Tool::Select {
            Gesture::Marquee(x0, y0)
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
                show_wire(ui, s, s.editor.drag_preview());
                // Guias a partir da peça arrastada, sem ela nem o resto da seleção.
                if let Some((id, at)) = s.editor.dragged_anchor() {
                    let mut skip = s.editor.chosen.clone();
                    skip.insert(id);
                    crate::sheet::view::show_guides(ui, s, Some(at), &skip);
                }
            }
        }
        Gesture::Wire => {
            let route = s.editor.wire_preview(wx, wy, s.reach());
            show_wire(ui, s, route);
        }
        Gesture::Marquee(x0, y0) | Gesture::ZoomArea(x0, y0) => {
            ui.app().set_marquee_shown(true);
            ui.app().set_marquee_x(x0.min(x));
            ui.app().set_marquee_y(y0.min(y));
            ui.app().set_marquee_width((x - x0).abs());
            ui.app().set_marquee_height((y - y0).abs());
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
            crate::sheet::view::show_guides(ui, s, None, &Default::default());
            edited(ui, s);
        }
        Gesture::Held(x0, y0) => ui.invoke_show_sheet_menu(x0, y0),
        Gesture::ZoomArea(x0, y0) => {
            ui.app().set_marquee_shown(false);
            crate::sheet::view::zoom_to_area(ui, s, (x0, y0), (x, y));
        }
        Gesture::Marquee(x0, y0) => {
            ui.app().set_marquee_shown(false);
            let a = s.view.to_world(x0, y0);
            s.editor.select_rect(a, (wx, wy), s.pointer.add);
            refresh_edit(ui, s);
        }
        Gesture::Down(..) if !s.running && s.pointer.alt && s.editor.tool == Tool::Select => {
            panel::close(ui, s);
            if s.editor.cycle_at(wx, wy) {
                refresh_edit(ui, s);
            }
        }
        Gesture::Down(..) if !s.running && s.pointer.add && s.editor.tool == Tool::Select => {
            panel::close(ui, s);
            if s.editor.toggle_at(wx, wy, s.reach()) {
                refresh_edit(ui, s);
            }
        }
        Gesture::Down(..) | Gesture::Wire if !s.running => {
            let double = is_double_tap(s, x, y);
            if double && (open_properties(ui, s, x, y) || open_sheet(ui, s, x, y)) {
                return;
            }
            // Tocar na folha, fora do painel, fecha-o.
            panel::close(ui, s);
            let circuit = screens::held_circuit(s);
            match s.editor.tap(wx, wy, s.reach()) {
                Tapped::Nothing => {}
                Tapped::Selection => refresh_edit(ui, s),
                Tapped::Changed => {
                    // Uma folha a ser desenhada não volta a ajustar-se sozinha.
                    s.moved = true;
                    edited(ui, s);
                    if let Some(name) = circuit {
                        crate::windows::circuits::placed(ui, s, &name);
                    }
                }
                Tapped::NewCable => {
                    s.moved = true;
                    edited(ui, s);
                    panel::open(ui, s);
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
        Gesture::Marquee(..) => ui.app().set_marquee_shown(false),
        _ => {}
    }
}

pub fn connect(ui: &AppWindow, state: &Rc<RefCell<State>>) {
    let (weak, st) = (ui.as_weak(), state.clone());
    ui.app().on_sheet_down(move |x, y, mouse, keys, middle| {
        let Some(ui) = weak.upgrade() else {
            return;
        };
        let mut s = st.borrow_mut();
        let pointer = Pointer {
            mouse,
            add: keys.control || keys.shift,
            copy: keys.control || keys.meta,
            alt: keys.alt,
            shift: keys.shift,
        };
        down(&ui, &mut s, x, y, pointer, middle);
        if mouse {
            // Com o rato, as propriedades abrem-se com um clique duplo, não a segurar.
            return;
        }
        let (weak, st) = (ui.as_weak(), Rc::downgrade(&st));
        s.hold.start(slint::TimerMode::SingleShot, HOLD, move || {
            if let (Some(ui), Some(st)) = (weak.upgrade(), st.upgrade()) {
                held(&ui, &mut st.borrow_mut());
            }
        });
    });

    let (weak, st) = (ui.as_weak(), state.clone());
    ui.app().on_sheet_moved(move |x, y| {
        if let Some(ui) = weak.upgrade() {
            if st.borrow().pointer.mouse {
                crate::sheet::view::pointer_at(&ui, &mut st.borrow_mut(), x, y);
            }
            let panned = moved(&ui, &mut st.borrow_mut(), x, y);
            if panned {
                view_moved(&ui, &st);
            }
        }
    });

    let (weak, st) = (ui.as_weak(), state.clone());
    ui.app().on_sheet_up(move |x, y| {
        if let Some(ui) = weak.upgrade() {
            up(&ui, &mut st.borrow_mut(), x, y);
        }
    });

    let (weak, st) = (ui.as_weak(), state.clone());
    ui.app().on_sheet_context(move |x, y| {
        if let Some(ui) = weak.upgrade() {
            context(&ui, &mut st.borrow_mut(), x, y);
        }
    });

    let (weak, st) = (ui.as_weak(), state.clone());
    ui.app().on_sheet_menu_op(move |op| {
        if let Some(ui) = weak.upgrade() {
            menu_op(&ui, &mut st.borrow_mut(), op);
        }
    });

    let (weak, st) = (ui.as_weak(), state.clone());
    ui.app().on_sheet_cancelled(move || {
        if let Some(ui) = weak.upgrade() {
            cancelled(&ui, &mut st.borrow_mut());
        }
    });

    let (weak, st) = (ui.as_weak(), state.clone());
    ui.app().on_zoom_at(move |delta, x, y| {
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

    // Shift + roda: desloca a folha na horizontal.
    let (weak, st) = (ui.as_weak(), state.clone());
    ui.app().on_sheet_pan(move |dx, dy| {
        if let Some(ui) = weak.upgrade() {
            st.borrow_mut().view.pan_by(dx, dy);
            view_moved(&ui, &st);
        }
    });

    let (weak, st) = (ui.as_weak(), state.clone());
    ui.app().on_pinch_started(move || {
        if let Some(ui) = weak.upgrade() {
            let mut s = st.borrow_mut();
            cancelled(&ui, &mut s);
            s.pinch = Some(Pinch::new(s.view));
        }
    });

    let (weak, st) = (ui.as_weak(), state.clone());
    ui.app().on_pinch_updated(move |scale, cx, cy| {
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
