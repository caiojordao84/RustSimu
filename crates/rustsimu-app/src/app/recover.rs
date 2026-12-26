//! O que a sessão anterior deixou por salvar: recuperar, decidir depois ou descartar.

use crate::app::link::{on, Link};
use crate::app::open;
use crate::app::state::State;
use crate::sheet::edit::refresh_edit;
use crate::windows::symbol_editor;
use crate::AppWindow;

/// Mostra a cópia mais recente que ficou por decidir; sem nenhuma, fecha a janela e segue-se o
/// símbolo que ficou por salvar no editor, se há um.
pub fn ask(ui: &AppWindow, s: &mut State) {
    let Some(pending) = s.left.first() else {
        ui.app().set_recovery_open(false);
        symbol_editor::resume(ui, s);
        return;
    };
    let copy = &pending.copy;
    let items: usize = copy.project.pages.iter().map(|p| p.doc.items.len()).sum();
    let details = s.lang.format(
        "Folhas: {} · Elementos: {} · Salvo: {}",
        &[
            &copy.project.pages.len(),
            &items,
            &copy.age_label_in(s.lang),
        ],
    );
    ui.app()
        .set_recovery_name(copy.display_name_in(s.lang).into());
    ui.app().set_recovery_details(details.into());
    ui.app().set_recovery_open(true);
}

/// 0: recuperar; 1: decidir depois (as cópias ficam para a próxima vez); 2: descartar.
pub fn chosen(ui: &AppWindow, s: &mut State, choice: i32) {
    match choice {
        0 => restore(ui, s),
        2 => {
            if !s.left.is_empty() {
                s.left.remove(0).discard();
                ui.app()
                    .set_status(s.lang.tr("Cópia de recuperação descartada.").into());
            }
        }
        // Largar as cópias solta-as: a próxima sessão volta a perguntar por elas.
        _ => s.left.clear(),
    }
    ask(ui, s);
}

fn restore(ui: &AppWindow, s: &mut State) {
    if s.left.is_empty() {
        return;
    }
    let pending = s.left.remove(0);
    let name = pending.copy.display_name_in(s.lang);
    let project = pending.copy.project.clone();
    // Sem ficheiro: salvar pede um destino e não substitui o original.
    let title = s.lang.format("{} (recuperado)", &[&name]);
    open::add(ui, s, &title, None, project);
    s.editor.modified = true;
    refresh_edit(ui, s);
    s.store_recovery();
    // A cópia antiga só sai depois de a nova existir em disco.
    if s.has_recovery_copy() {
        pending.discard();
    }
    let text = s.lang.format(
        "“{}” recuperado. Salve o projeto para manter as alterações.",
        &[&name],
    );
    ui.app().set_status(text.into());
}

/// Liga a pergunta da recuperação.
pub(crate) fn connect(ui: &AppWindow, link: &Link) {
    on!(ui.app(), link, on_recovery_chosen, |ui, s, choice| chosen(
        ui, s, choice
    ));
}
