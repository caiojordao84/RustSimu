//! O que a sessão anterior deixou por salvar: recuperar, decidir depois ou descartar,
//! como na janela do programa Iced.

use crate::state::State;
use crate::{refresh_edit, show_project, AppWindow};

/// Mostra a cópia mais recente que ficou por decidir; sem nenhuma, fecha a janela.
pub fn ask(ui: &AppWindow, s: &State) {
    let Some(pending) = s.left.first() else {
        ui.set_recovery_open(false);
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
    ui.set_recovery_name(copy.display_name_in(s.lang).into());
    ui.set_recovery_details(details.into());
    ui.set_recovery_blocked(s.editor.modified);
    ui.set_recovery_open(true);
}

/// 0: recuperar; 1: decidir depois (as cópias ficam para a próxima vez); 2: descartar.
pub fn chosen(ui: &AppWindow, s: &mut State, choice: i32) {
    match choice {
        0 => restore(ui, s),
        2 => {
            if !s.left.is_empty() {
                s.left.remove(0).discard();
                ui.set_status(s.lang.tr("Cópia de recuperação descartada.").into());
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
    // Não perde o que já tenha sido desenhado nesta sessão.
    if s.editor.modified {
        let text = s
            .lang
            .tr("Salve o projeto atual antes de recuperar a cópia.");
        ui.set_status(text.into());
        return;
    }
    let pending = s.left.remove(0);
    let name = pending.copy.display_name_in(s.lang);
    let project = pending.copy.project.clone();
    // Sem ficheiro: salvar pede um destino e não substitui o original.
    let title = s.lang.format("{} (recuperado)", &[&name]);
    show_project(ui, s, &title, None, project);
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
    ui.set_status(text.into());
    // As outras cópias ficam para a próxima sessão.
    s.left.clear();
}
