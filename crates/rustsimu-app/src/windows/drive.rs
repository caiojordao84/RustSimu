//! Durante a simulação: a janela de um variador (referência e comando) e
//! os testes das proteções (botão T do diferencial, sobretensão da IGA + POP). O que a
//! janela mostra e o que cada teste faz são do núcleo (`sim::commands`).

use crate::app::link::{on, Link};
use crate::app::state::State;
use crate::sheet::simulation::after_sim_change;
use crate::AppWindow;
use rustsimu_core::sim::{self, commands};

/// Abre a janela se `id` é peça de um variador da folha `page`; diz se abriu.
pub fn open(ui: &AppWindow, s: &mut State, page: usize, id: i32) -> bool {
    let Some(drive) = s
        .editor
        .pages
        .get(page)
        .and_then(|p| commands::drive_for(&p.doc, id))
    else {
        return false;
    };
    s.drive = Some((page, drive));
    show(ui, s);
    ui.app().set_drive_open(true);
    true
}

/// Atualiza a janela aberta (a cada passo da simulação) ou fecha-a se a peça já não existe.
pub fn show(ui: &AppWindow, s: &State) {
    let Some((page, id)) = s.drive else {
        return;
    };
    let doc = s.editor.pages.get(page).map(|p| &p.doc);
    let Some((doc, item)) = doc.and_then(|d| d.items.iter().find(|i| i.id == id).map(|i| (d, i)))
    else {
        ui.app().set_drive_open(false);
        return;
    };
    let view = commands::DriveView::of(item, &doc.sim.get(id));
    let lang = s.lang;
    ui.app()
        .set_drive_title(format!("{} — {}", lang.tr(view.title), item.tag.trim()).into());
    ui.app()
        .set_drive_output(format!("{:.1} {}", view.output, view.unit).into());
    ui.app().set_drive_on(view.on);
    let reference = lang.format(
        "Referência: {} {}",
        &[&format_args!("{:.1}", view.setpoint), &view.unit],
    );
    ui.app().set_drive_reference(reference.into());
    ui.app().set_drive_min(view.min);
    ui.app().set_drive_max(view.max);
    ui.app().set_drive_setpoint(view.setpoint);
    ui.app().set_drive_mode(i32::from(view.mode));
}

fn with_drive(ui: &AppWindow, s: &mut State, change: impl FnOnce(&mut State, usize, i32)) {
    let Some((page, id)) = s.drive else {
        return;
    };
    change(s, page, id);
    if s.running {
        s.step(0);
    }
    after_sim_change(ui, s);
}

/// A referência escolhida no deslizador, em Hz ou em V.
pub fn set_point(ui: &AppWindow, s: &mut State, value: f32) {
    with_drive(ui, s, |s, page, id| {
        let doc = &mut s.editor.pages[page].doc;
        let Some(item) = doc.items.iter().find(|i| i.id == id) else {
            return;
        };
        let tenths = commands::DriveView::of(item, &doc.sim.get(id)).tenths(value);
        sim::set_drive_setpoint(doc, id, tenths);
    });
}

/// Avanço, parar, reverso ou automático (pelos bornes): ver `commands::DriveView::mode`.
pub fn set_mode(ui: &AppWindow, s: &mut State, mode: i32) {
    with_drive(ui, s, |s, page, id| {
        let mode = u8::try_from(mode).unwrap_or(0);
        sim::set_drive_direction(&mut s.editor.pages[page].doc, id, mode);
    });
}

/// O botão de teste de uma proteção, no painel da simulação.
pub fn test(ui: &AppWindow, s: &mut State, page: usize, id: i32) {
    if !s.running {
        return;
    }
    let Some(doc) = s.editor.pages.get_mut(page).map(|p| &mut p.doc) else {
        return;
    };
    let Some(test) = doc
        .items
        .iter()
        .find(|i| i.id == id)
        .and_then(commands::SimTest::of)
    else {
        return;
    };
    let text = if test.run(doc, id) {
        s.step(0);
        test.done()
    } else {
        "A proteção já está aberta."
    };
    ui.app().set_status(s.lang.tr(text).into());
    after_sim_change(ui, s);
}

/// Liga a janela.
pub(crate) fn connect(ui: &AppWindow, link: &Link) {
    on!(ui.app(), link, on_command_test, |ui, s, page, id| test(
        ui,
        s,
        page as usize,
        id
    ));
    on!(ui.app(), link, on_drive_setpoint_changed, |ui, s, value| {
        set_point(ui, s, value)
    });
    on!(
        ui.app(),
        link,
        on_drive_mode_chosen,
        |ui, s, mode| set_mode(ui, s, mode)
    );
}
