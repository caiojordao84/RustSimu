//! Ligar e parar a simulação, e o painel dos comandos e das leituras.

use crate::app::link::{on, Link};
use std::cell::RefCell;
use std::rc::Rc;

use slint::{ModelRc, VecModel};

use crate::app::models::sync_model;
use crate::app::pace;
use crate::app::state::State;
use crate::sheet::draw::redraw;
use crate::sheet::edit::refresh_edit;
use crate::sheet::editor::Tool;
use crate::windows::{drive, meters};
use crate::{AppWindow, Command, Reading};
use rustsimu_core::sim::commands;

/// Os comandos de todas as folhas: carrega-se no botão de uma e vê-se o efeito noutra.
fn command_rows(state: &State) -> Vec<Command> {
    let lang = state.lang;
    let e = &state.editor;
    let simulated =
        rustsimu_core::sim::simulated_pages(e.pages.len(), e.active, state.sim_all_pages);
    let several = simulated.len() > 1;
    let mut rows = Vec::new();
    for (page, sheet) in e
        .pages
        .iter()
        .enumerate()
        .skip(simulated.start)
        .take(simulated.len())
    {
        let (controls, protections) = commands::sheet_commands(&sheet.doc);
        let title = match sheet.name.trim() {
            "" => state.lang.format("Folha {}", &[&(page + 1)]),
            name => format!("{} · {name}", page + 1),
        };
        let mut sheet_title = several.then(|| title.to_uppercase());
        let drives = commands::sheet_drives(&sheet.doc);
        let meters = commands::sheet_meters(&sheet.doc);
        for (items, group) in [(controls, 0), (protections, 1), (drives, 2), (meters, 3)] {
            for (i, item) in items.into_iter().enumerate() {
                let name = ["Comandos", "Proteções", "Regulação", "Medição"][group];
                let heading = match (i, group) {
                    (0, 0) => sheet_title.take().unwrap_or(lang.tr(name).to_uppercase()),
                    (0, _) => match sheet_title.take() {
                        Some(title) => format!("{title} · {}", lang.tr(name).to_uppercase()),
                        None => lang.tr(name).to_uppercase(),
                    },
                    _ => String::new(),
                };
                let on = sheet.doc.sim.get(item.id).manual_latched;
                let key = match group {
                    0 => commands::control_label(item, on),
                    1 => commands::protection_label(item, on),
                    _ => "Abrir",
                };
                let test = commands::SimTest::of(item).map_or("", |t| lang.tr(t.label()));
                rows.push(Command {
                    page: page as i32,
                    id: item.id,
                    heading: heading.into(),
                    tag: item.tag.trim().into(),
                    name: state.lang.part_name(item).into(),
                    label: state.lang.tr(key).into(),
                    on: on && group < 2,
                    test: test.into(),
                    drive: group >= 2,
                    alert: on && group == 1,
                });
            }
        }
    }
    rows
}

/// Os modelos do painel, criados uma vez e atualizados no lugar.
pub(crate) struct PanelModels {
    commands: Rc<VecModel<Command>>,
    readings: Rc<VecModel<Reading>>,
}

impl PanelModels {
    pub(crate) fn attach(ui: &AppWindow) -> Self {
        let models = Self {
            commands: Rc::new(VecModel::default()),
            readings: Rc::new(VecModel::default()),
        };
        ui.app()
            .set_commands(ModelRc::from(models.commands.clone()));
        ui.app()
            .set_readings(ModelRc::from(models.readings.clone()));
        models
    }
}

/// O número e a unidade dele ficam na mesma linha.
fn together(reading: &str) -> String {
    let mut before = ' ';
    let mut chars = reading.chars().peekable();
    let mut text = String::with_capacity(reading.len());
    while let Some(c) = chars.next() {
        let unit = chars.peek().is_some_and(|next| *next != '·');
        text.push(match c {
            ' ' if before.is_ascii_digit() && unit => '\u{a0}',
            c => c,
        });
        before = c;
    }
    text
}

/// Atualiza o painel dos comandos e o estado dos aparelhos da folha à vista.
pub(crate) fn refresh_panel(ui: &AppWindow, state: &State) {
    ui.app().set_running(state.running);
    ui.app().set_paused(state.paused);
    if !state.running {
        return;
    }
    sync_model(&state.panel.commands, command_rows(state));
    drive::show(ui, state);
    meters::show(ui, state);
    let readings: Vec<Reading> = commands::readings(state.lang, state.doc(), 30)
        .into_iter()
        .map(|r| Reading {
            id: r.id,
            tag: r.tag.into(),
            value: together(&r.value).into(),
            timer: r.timer,
            active: r.active,
        })
        .collect();
    sync_model(&state.panel.readings, readings);
}

/// Depois de premir, soltar ou avançar a simulação: painel e folha.
pub(crate) fn after_sim_change(ui: &AppWindow, state: &mut State) {
    refresh_panel(ui, state);
    redraw(ui, state, true);
}

pub(crate) fn toggle_sim(ui: &AppWindow, state: &mut State) {
    if state.running {
        state.stop();
        state.drive = None;
        ui.app().set_drive_open(false);
        meters::close(ui, state);
    } else {
        state.editor.set_tool(Tool::Select);
        ui.app().set_screen(0);
        state.start();
    }
    if ui.app().get_compact() {
        // A área da folha muda de tamanho.
        state.fitted = false;
        state.moved = false;
    }
    state.look.simulation = state.running;
    after_sim_change(ui, state);
    refresh_edit(ui, state);
    if state.fitted {
        return;
    }
    redraw(ui, state, false);
}

/// O que a thread da simulação chama quando acaba um passo.
pub(crate) fn notify(ui: &AppWindow) -> Box<dyn Fn() + Send> {
    let weak = slint::ComponentHandle::as_weak(ui);
    Box::new(move || drop(weak.upgrade_in_event_loop(|ui| ui.app().invoke_sim_arrived())))
}

/// Dá os passos que o tempo pede. Com um ainda a meio, são pedidos quando ele chegar.
pub(crate) fn go_on(ui: &AppWindow, s: &mut State) {
    let waits = s.engine.is_busy() || s.engine.is_breathing() || s.engine.is_unseen();
    if !s.running || s.paused || waits {
        return;
    }
    let tick = std::time::Duration::from_millis(s.tick_ms());
    let steps = s.engine.rhythm.steps(tick, s.engine.most());
    if s.advance(steps, || notify(ui)) {
        pace::timed("painel", || after_sim_change(ui, s));
    }
}

/// Saiu uma imagem: se a simulação já vai atrasada, segue sem esperar pelo relógio.
pub(crate) fn seen(ui: &AppWindow, state: &Rc<RefCell<State>>) {
    let late =
        (state.try_borrow_mut()).is_ok_and(|mut s| s.engine.seen() && s.engine.rhythm.is_late());
    if !late {
        return;
    }
    let (weak, st) = (slint::ComponentHandle::as_weak(ui), Rc::downgrade(state));
    slint::Timer::single_shot(std::time::Duration::ZERO, move || {
        if let (Some(ui), Some(st)) = (weak.upgrade(), st.upgrade()) {
            go_on(&ui, &mut st.borrow_mut());
        }
    });
}

/// Liga os botões da simulação e os comandos do painel.
pub(crate) fn connect(ui: &AppWindow, link: &Link) {
    on!(ui.app(), link, on_sim_arrived, |ui, s| {
        if s.arrived() {
            pace::timed("painel", || after_sim_change(ui, s));
            // O relógio tocou com este passo a meio: esperar por outro toque era perder tempo.
            if s.engine.rhythm.is_late() {
                go_on(ui, s);
            }
        }
    });
    // Simulação
    on!(ui.app(), link, on_toggle_sim, |ui, s| toggle_sim(ui, s));
    on!(ui.app(), link, on_pause_sim, |ui, s| {
        s.paused = !s.paused;
        ui.app().set_status(s.status().into());
        refresh_panel(ui, s)
    });
    on!(ui.app(), link, on_step_sim, |ui, s| {
        s.paused = true;
        s.step(s.tick_ms());
        ui.app().set_status(s.status().into());
        after_sim_change(ui, s)
    });
    on!(ui.app(), link, on_command_pressed, |ui, s, page, id| {
        if drive::open(ui, s, page as usize, id) || meters::open(ui, s, page as usize, id) {
            return;
        }
        pace::timed("comando", || {
            s.press(page as usize, id);
            after_sim_change(ui, s)
        })
    });
    on!(ui.app(), link, on_sim_all_pages_toggled, |ui, s| {
        s.sim_all_pages = !s.sim_all_pages;
        ui.app().set_sim_all_pages(s.sim_all_pages);
        let key = if s.sim_all_pages {
            "Simulação multipágina ativada."
        } else {
            "Simulação restrita à folha atual."
        };
        ui.app().set_status(s.lang.tr(key).into());
        after_sim_change(ui, s)
    });
    on!(ui.app(), link, on_command_released, |ui, s, page, id| {
        s.release(page as usize, id);
        after_sim_change(ui, s)
    });
    on!(ui.app(), link, on_reading_reset, |ui, s, id| {
        s.reset_timer(id);
        let text = s
            .lang
            .tr("Temporizador reiniciado para o início da contagem.");
        ui.app().set_status(text.into());
        after_sim_change(ui, s)
    });
}
