//! A língua da aplicação.

use crate::app::link::{on, Link};
use slint::ComponentHandle;

use crate::app::state::State;
use crate::sheet::edit::refresh_edit;
use crate::sheet::simulation::refresh_panel;
use crate::sheet::{panel, screens, tree};
use crate::{AppWindow, I18n};
use rustsimu_core::text::i18n::AppLanguage;

/// A língua na posição `index` da lista do núcleo.
pub(crate) fn language(index: i32) -> AppLanguage {
    let listed = usize::try_from(index)
        .ok()
        .and_then(|i| AppLanguage::ALL.get(i));
    listed.copied().unwrap_or_default()
}

/// Passa a língua à interface, que refaz os textos dela.
pub(crate) fn show_language(ui: &AppWindow, state: &State) {
    let index = |lang| AppLanguage::ALL.iter().position(|l| *l == lang);
    ui.global::<I18n>()
        .set_lang(index(state.lang).unwrap_or(0) as i32);
    let choice = state.saved_language().and_then(index).map_or(0, |i| i + 1);
    ui.app().set_language_choice(choice as i32);
    ui.app().set_hint(
        state
            .lang
            .tr(if cfg!(target_os = "android") {
                "Também pode tocar nos botões diretamente na folha. Dois dedos ampliam; um dedo arrasta."
            } else {
                "Você também pode manter um botão pressionado na folha."
            })
            .into(),
    );
}

/// Refaz o que vem traduzido deste lado.
pub(crate) fn language_changed(ui: &AppWindow, state: &mut State) {
    state.editor.lang = state.lang;
    show_language(ui, state);
    tree::refresh(ui, state);
    screens::refresh_library(ui, state);
    screens::refresh_used(ui, state);
    screens::refresh_list(ui, state);
    refresh_panel(ui, state);
    refresh_edit(ui, state);
    panel::rebuild(ui, state);
}

/// Liga a escolha da língua.
pub(crate) fn connect(ui: &AppWindow, link: &Link) {
    on!(ui.app(), link, on_language_picked, |ui, s, choice| {
        // A primeira opção segue o sistema.
        let picked = usize::try_from(choice - 1)
            .ok()
            .and_then(|i| AppLanguage::ALL.get(i).copied());
        s.set_language(picked);
        language_changed(ui, s)
    });
}
