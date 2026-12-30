//! Abrir, salvar e trocar de projeto.

use std::path::Path;
use std::path::PathBuf;
use std::time::Duration;

use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

use crate::app::link::{on, Link};
use crate::app::state::{Pending, State};
use crate::app::{open, projects};
use crate::sheet::draw::redraw;
use crate::sheet::screens;
use crate::windows::{articles, circuits, report, symbol_editor, symbols, title_blocks};
use crate::AppWindow;
use rustsimu_core::model::ProjectDocument;
use rustsimu_core::text::i18n::AppLanguage;

/// A partida direta que vem com a aplicação.
pub(crate) fn example(lang: AppLanguage) -> ProjectDocument {
    ProjectDocument::from_single_document(
        lang.tr("Partida direta"),
        rustsimu_core::files::starter::build_dol_starter_preset(),
    )
}

pub(crate) fn show_example(ui: &AppWindow, state: &mut State) {
    let lang = state.lang;
    open::add(ui, state, lang.tr("Partida direta"), None, example(lang));
}

pub(crate) fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// Abre um ficheiro num separador, ou vai para o separador onde já está aberto.
pub(crate) fn open_file(ui: &AppWindow, state: &mut State, path: &Path) -> bool {
    if let Some(index) = open::find(state, path) {
        open::show(ui, state, index);
        state.remember(path);
        refresh_projects(ui, state);
        return true;
    }
    match rustsimu_core::files::io::load_project(path) {
        Ok(project) => {
            open::add(ui, state, &file_name(path), Some(path.into()), project);
            report::opened(ui, state, path, path.to_path_buf());
            state.remember(path);
            refresh_projects(ui, state);
            true
        }
        Err(e) => {
            not_opened(ui, state, path, &e);
            false
        }
    }
}

fn not_opened(
    ui: &AppWindow,
    state: &State,
    path: &Path,
    error: &rustsimu_core::text::failure::Failure,
) {
    let reason = error.text_in(state.lang);
    let text = (state.lang).format("Não abriu {}: {}", &[&file_name(path), &reason]);
    ui.app().set_status(text.into());
}

/// O nome de um exemplo: o do ficheiro, sem a extensão.
pub(crate) fn example_name(path: &Path) -> String {
    path.file_stem()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// Abre uma cópia de um exemplo. Fica sem ficheiro: os exemplos podem estar numa pasta do
/// sistema, e o Salvar pergunta onde guardar.
pub(crate) fn open_sample(ui: &AppWindow, state: &mut State, path: &Path) {
    match rustsimu_core::files::io::load_project(path) {
        Ok(project) => {
            open::add(ui, state, &example_name(path), None, project);
            report::opened(ui, state, path, path.to_path_buf());
        }
        Err(e) => not_opened(ui, state, path, &e),
    }
}

/// Abre o ficheiro que o seletor do aparelho devolveu; só fica na lista o que abriu.
pub(crate) fn open_received(ui: &AppWindow, state: &mut State, path: &Path) {
    // Já cá está, igual: abre-se esse, que pode até estar noutro separador.
    if let Some(same) = projects::same(path, &state.folders.projects) {
        let _ = rustsimu_core::base::disk::remove_file(path);
        open_file(ui, state, &same);
        return;
    }
    if !open_file(ui, state, path) {
        let _ = rustsimu_core::base::disk::remove_file(path);
        return;
    }
    match projects::keep(path, &state.folders.projects, state.folders.device) {
        Ok(kept) => {
            // O ficheiro original do relatório mudou de pasta.
            if let Some((_, original)) = state.report.as_mut().and_then(|r| r.original.as_mut()) {
                if original == path {
                    *original = kept.clone();
                }
            }
            // Ao lado de outro com o mesmo nome, ganhou um número.
            state.name = file_name(&kept);
            state.editor.file_name.clone_from(&state.name);
            ui.app().set_file_name(state.name.as_str().into());
            state.file = Some(kept);
            open::refresh(ui, state);
        }
        Err(e) => {
            state.file = None;
            ui.app().set_status(
                state
                    .lang
                    .format("Abriu, mas não ficou na lista: {}", &[&e])
                    .into(),
            );
        }
    }
    refresh_projects(ui, state);
}

/// Já se tratou das alterações do projeto à vista: segue-se o que se ia fazer.
pub(crate) fn proceed(ui: &AppWindow, state: &mut State, next: Pending) {
    match next {
        Pending::Close(keep) => open::close_current(ui, state, keep),
        Pending::Quit => open::quit(ui, state),
    }
}

/// Salva o projeto. Sem ficheiro próprio pede um nome e devolve `false`.
pub(crate) fn save(ui: &AppWindow, state: &mut State) -> bool {
    match state.own_file() {
        Some(path) => save_to(ui, state, &path),
        None if state.folders.inside() => {
            screens::ask_name(ui, state);
            false
        }
        None => {
            // No computador, a janela do sistema; chama-se depois, fora deste empréstimo.
            let weak = ui.as_weak();
            slint::Timer::single_shot(Duration::ZERO, move || {
                if let Some(ui) = weak.upgrade() {
                    ui.app().invoke_save_outside();
                }
            });
            false
        }
    }
}

pub(crate) fn save_to(ui: &AppWindow, state: &mut State, path: &Path) -> bool {
    // Dois separadores a escrever no mesmo ficheiro apagavam-se um ao outro.
    if open::find(state, path).is_some_and(|i| i != state.desk.active()) {
        let text = "Esse arquivo está aberto em outra aba. Escolha outro nome.";
        ui.app().set_status(state.lang.tr(text).into());
        return false;
    }
    if let Err(e) = state.write(path) {
        let e = e.text_in(state.lang);
        ui.app()
            .set_status(state.lang.format("Não salvou: {}", &[&e]).into());
        return false;
    }
    state.file = Some(path.into());
    state.name = file_name(path);
    state.editor.file_name.clone_from(&state.name);
    if state.editor.refresh_tables() {
        redraw(ui, state, true);
    }
    state.saved();
    state.remember(path);
    state.spare = false;
    ui.app().set_file_name(state.name.as_str().into());
    ui.app().set_modified(false);
    open::refresh(ui, state);
    ui.app()
        .set_status(state.lang.format("Salvo: {}", &[&state.name]).into());
    refresh_projects(ui, state);
    true
}

/// Atualiza a lista de projetos do menu: no computador, primeiro os recentes.
pub(crate) fn refresh_projects(ui: &AppWindow, state: &mut State) {
    let mut listed = state.recents();
    let recents: Vec<SharedString> = listed.iter().map(|p| file_name(p).into()).collect();
    ui.app().set_recents(ModelRc::new(VecModel::from(recents)));
    let in_folder = if state.folders.inside() || state.folders.listed {
        projects::list(&state.folders.projects)
    } else {
        Vec::new()
    };
    for path in in_folder {
        let same = rustsimu_core::base::disk::canonicalize(&path).unwrap_or_else(|_| path.clone());
        if !listed.contains(&same) {
            listed.push(path);
        }
    }
    state.listed = listed;
    let names: Vec<SharedString> = state.listed.iter().map(|p| file_name(p).into()).collect();
    ui.app().set_projects(ModelRc::new(VecModel::from(names)));
}

/// Pergunta se é para apagar o projeto `index` da lista, que está guardado dentro da aplicação.
fn ask_delete(ui: &AppWindow, state: &mut State, index: i32) {
    let index = usize::try_from(index).ok();
    let Some(path) = index.and_then(|i| state.listed.get(i).cloned()) else {
        return;
    };
    if open::find(state, &path).is_some() {
        let text = "Esse projeto está aberto. Feche-o antes de o apagar.";
        ui.app().set_status(state.lang.tr(text).into());
        return;
    }
    screens::ask_delete(ui, state, path);
}

/// Apaga um projeto guardado dentro da aplicação.
pub(crate) fn delete_project(ui: &AppWindow, state: &mut State, path: &Path) {
    let name = file_name(path);
    let text = match rustsimu_core::base::disk::remove_file(path) {
        Ok(()) => state.lang.format("Projeto apagado: {}", &[&name]),
        Err(e) => state.lang.format("Não apagou {}: {}", &[&name, &e]),
    };
    ui.app().set_status(text.into());
    refresh_projects(ui, state);
}

/// Gravação automática: um projeto com ficheiro próprio e alterações salva-se sozinho,
/// fora da simulação. Um projeto sem ficheiro fica na cópia de recuperação.
pub(crate) fn auto_save(ui: &AppWindow, s: &mut State) {
    if !s.auto_save {
        return;
    }
    open::auto_save(ui, s);
    if !s.editor.modified || s.running {
        return;
    }
    let Some(path) = s.own_file() else {
        return;
    };
    if save_to(ui, s, &path) {
        let text = s.lang.format("Salvo automaticamente em {}.", &[&s.name]);
        ui.app().set_status(text.into());
    }
}

/// Liga o que abre, salva e fecha projetos.
pub(crate) fn connect(ui: &AppWindow, link: &Link) {
    // Projetos
    on!(ui.app(), link, on_save, |ui, s| {
        s.pending = None;
        save(ui, s)
    });
    on!(ui.app(), link, on_new_project, |ui, s| open::add_blank(
        ui, s
    ));
    on!(ui.app(), link, on_quit_requested, |ui, s| {
        if symbol_editor::may_leave(ui, s) && title_blocks::may_leave(ui, s) {
            open::start_quit(ui, s)
        }
    });
    on!(ui.app(), link, on_forget_recent, |ui, s, index| {
        let path = usize::try_from(index)
            .ok()
            .and_then(|i| s.listed.get(i).cloned());
        if path.is_some_and(|p| s.forget(&p)) {
            refresh_projects(ui, s);
            ui.app()
                .set_status(s.lang.tr("Projeto removido da lista recente.").into());
        }
    });
    on!(ui.app(), link, on_clear_recents, |ui, s| {
        s.clear_recents();
        refresh_projects(ui, s);
        ui.app()
            .set_status(s.lang.tr("Lista de últimos arquivos limpa.").into());
    });
    on!(ui.app(), link, on_delete_project, |ui, s, index| {
        ask_delete(ui, s, index)
    });
    on!(ui.app(), link, on_open_project, |ui, s, index| {
        // Índice negativo: o exemplo.
        match usize::try_from(index) {
            Ok(i) => {
                if let Some(path) = s.listed.get(i).cloned() {
                    open_file(ui, s, &path);
                }
            }
            Err(_) => show_example(ui, s),
        }
    });
    on!(ui.app(), link, on_open_example, |ui, s, index| {
        let path = usize::try_from(index)
            .ok()
            .and_then(|i| s.folders.examples.get(i).cloned());
        if let Some(path) = path {
            open_sample(ui, s, &path);
        }
    });
    on!(ui.app(), link, on_received, |ui, s, path, error| {
        let path = PathBuf::from(path.as_str());
        let picked = error.is_empty().then_some(path.as_path());
        if title_blocks::received(ui, s, picked)
            || circuits::received(ui, s, picked)
            || articles::received(ui, s, picked)
            || symbols::received(ui, s, picked)
        {
            if !error.is_empty() {
                let error = s.lang.tr(&error).to_string();
                articles::report(ui, s.lang.format("Não abriu o arquivo: {}", &[&error]));
            }
        } else if screens::wants_sheet_image(s, &path) {
            if error.is_empty() {
                screens::sheet_image(ui, s, path);
            }
        } else if report::wants_image(ui, s) {
            if error.is_empty() {
                report::add_image(ui, s, path);
            }
        } else if error.is_empty() && !s.folders.inside() {
            // No computador abre-se o próprio ficheiro, sem cópia.
            open_file(ui, s, &path);
        } else if error.is_empty() {
            open_received(ui, s, &path);
        } else {
            ui.app().set_status(
                (s.lang)
                    .format("Não abriu o arquivo: {}", &[&s.lang.tr(&error)])
                    .into(),
            );
        }
    });
    on!(ui.app(), link, on_exported, |ui, s, error| {
        // O .zip do relatório foi salvo: segue-se a issue.
        let then = s.open_after.borrow_mut().take();
        if let Some(url) = then.filter(|_| error.is_empty()) {
            report::open_url(ui, s, url);
        }
        let status = if error.is_empty() {
            s.lang.tr("Salvo no aparelho.").to_string()
        } else {
            s.lang.format("Não salvou: {}", &[&s.lang.tr(&error)])
        };
        articles::report(ui, status);
    });
    on!(ui.app(), link, on_unsaved_save, |ui, s| {
        ui.app().set_unsaved_open(false);
        if save(ui, s) {
            if let Some(next) = s.pending.take() {
                proceed(ui, s, next);
            }
        }
    });
    on!(ui.app(), link, on_unsaved_discard, |ui, s| {
        ui.app().set_unsaved_open(false);
        if let Some(next) = s.pending.take() {
            if matches!(next, Pending::Quit) {
                open::give_up(s);
            }
            proceed(ui, s, next);
        }
    });
    on!(ui.app(), link, on_unsaved_cancel, |ui, s| {
        ui.app().set_unsaved_open(false);
        s.pending = None;
    });
    let (weak, st) = (ui.as_weak(), link.state.clone());
    ui.app().on_save_outside(move || {
        let Some(ui) = weak.upgrade() else { return };
        if st.borrow().folders.device {
            screens::save_outside(&ui, &mut st.borrow_mut());
        } else {
            #[cfg(not(target_os = "android"))]
            crate::app::desktop::save_as(&ui, &st, false);
        }
    });
}
