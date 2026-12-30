//! Criar a janela, ligar tudo e pôr os relógios a andar. Serve ao computador e ao Android.

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

use rustsimu_core::text::i18n::AppLanguage;
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

use crate::app::files::{auto_save, open_file, refresh_projects, show_example};
use crate::app::language::{self, language, show_language};
use crate::app::link::Link;
use crate::app::state::{self, Folders, State};
use crate::app::{files, open, pace, recover};
use crate::sheet::draw::{draw_on_gpu, start_worker};
use crate::sheet::edit::{self, wiring_shown};
use crate::sheet::simulation::{self, after_sim_change, PanelModels};
use crate::sheet::{pages, panel, screens, touch, tree, view};
use crate::windows::{
    articles, checks, circuits, conductors, drive, help, meters, prices, report, reports,
};
use crate::windows::{symbol_editor, symbols, title_blocks, xrefs};
use crate::{AppWindow, I18n};

/// A janela pronta a mostrar, com o projeto de `path` ou o exemplo.
pub(crate) fn build(
    path: Option<PathBuf>,
    folders: Folders,
) -> Result<AppWindow, slint::PlatformError> {
    let ui = AppWindow::new()?;
    let state = Rc::new(RefCell::new(State::new(
        folders,
        PanelModels::attach(&ui),
        start_worker(&ui),
    )));
    if std::env::var("RUSTSIMU_GPU").as_deref() != Ok("0") {
        draw_on_gpu(&ui, &state);
    }
    show_texts(&ui);
    show_saved(&ui, &mut state.borrow_mut(), path);
    connect(&ui, &Link::new(&ui, state.clone()));
    start_clocks(&ui, &state);
    Ok(ui)
}

/// Os textos traduzidos e a lista das línguas.
fn show_texts(ui: &AppWindow) {
    let texts = ui.global::<I18n>();
    texts.on_translate(|key, lang| language(lang).tr(&key).into());
    texts.on_fill(|key, value, lang| language(lang).format(&key, &[&value]).into());
    let own = AppLanguage::ALL.iter().map(|l| l.label());
    let names = std::iter::once("").chain(own).map(SharedString::from);
    ui.app()
        .set_languages(ModelRc::new(VecModel::from(names.collect::<Vec<_>>())));
}

/// As preferências, o projeto pedido e o que ficou por recuperar.
fn show_saved(ui: &AppWindow, s: &mut State, path: Option<PathBuf>) {
    s.lang = s.saved_language().unwrap_or_else(AppLanguage::from_system);
    s.editor.lang = s.lang;
    show_language(ui, s);
    ui.app().set_theme_mode(view::saved_mode(s));
    s.look.dark = ui.app().get_dark();
    s.look.plain_wires = s.saved_plain_wires();
    s.look.colors = s.saved_wire_colors();
    s.load_editing();
    ui.app().set_left_width(s.panels.0);
    ui.app().set_right_width(s.panels.1);
    wiring_shown(ui, s);
    view::show(ui, s);
    ui.app().set_wire_colors(!s.look.plain_wires);
    symbols::start(s);
    refresh_projects(ui, s);
    show_example(ui, s);
    s.spare = true;
    if let Some(path) = path {
        open_file(ui, s, &path);
    }
    s.start_recovery();
    symbol_editor::start(s);
    title_blocks::start(ui, s);
    circuits::start(s);
    recover::ask(ui, s);
    articles::start(ui, s);
    screens::refresh_library(ui, s);
}

/// Liga cada parte da janela ao que ela faz.
fn connect(ui: &AppWindow, link: &Link) {
    files::connect(ui, link);
    open::connect(ui, link);
    recover::connect(ui, link);
    #[cfg(not(target_os = "android"))]
    crate::app::desktop::connect(ui, link);
    language::connect(ui, link);

    touch::connect(ui, &link.state);
    view::connect(ui, link);
    pages::connect(ui, link);
    tree::connect(ui, link);
    edit::connect(ui, link);
    panel::connect(ui, link);
    simulation::connect(ui, link);
    screens::connect(ui, link);

    articles::connect(ui, link);
    prices::connect(ui, link);
    circuits::connect(ui, link);
    symbols::connect(ui, link);
    symbol_editor::connect(ui, link);
    title_blocks::connect(ui, link);
    checks::connect(ui, link);
    conductors::connect(ui, link);
    drive::connect(ui, link);
    meters::connect(ui, link);
    help::connect(ui, link);
    report::connect(ui, link);
    reports::connect(ui, link);
    xrefs::connect(ui, link);
}

/// O relógio da simulação, ao ritmo definido na folha, e o que guarda o trabalho por salvar.
fn start_clocks(ui: &AppWindow, state: &Rc<RefCell<State>>) {
    let (weak, st) = (ui.as_weak(), Rc::downgrade(state));
    let period = Duration::from_millis(state.borrow().tick_ms().max(10));
    let rhythm = pace::Rhythm::default();
    let tick = move || {
        if let (Some(ui), Some(st)) = (weak.upgrade(), st.upgrade()) {
            let s = &mut *st.borrow_mut();
            // Com um passo ainda a meio, espera-se pela vez seguinte, e então dão-se dois.
            if s.running && !s.paused && !s.engine.is_busy() {
                let steps = rhythm.steps(Duration::from_millis(s.tick_ms()));
                if s.advance(steps, || simulation::notify(&ui)) {
                    pace::timed("painel", || after_sim_change(&ui, s));
                }
            }
        }
    };
    let (weak, st) = (ui.as_weak(), Rc::downgrade(state));
    let ticks = std::cell::Cell::new(0u32);
    let keep = move || {
        if let Some(st) = st.upgrade() {
            st.borrow_mut().store_recovery();
            if let Some(ui) = weak.upgrade() {
                let s = &mut st.borrow_mut();
                articles::store(&ui, s);
                symbols::tick(&ui, s);
                circuits::tick(&ui, s);
                symbol_editor::store(s);
            }
            ticks.set(ticks.get().wrapping_add(1));
            if ticks.get().is_multiple_of(state::AUTO_SAVE_TICKS) {
                if let Some(ui) = weak.upgrade() {
                    auto_save(&ui, &mut st.borrow_mut());
                }
            }
        }
    };
    let s = state.borrow();
    s.clock.start(slint::TimerMode::Repeated, period, tick);
    s.recovery_clock
        .start(slint::TimerMode::Repeated, state::RECOVERY_PERIOD, keep);
}
