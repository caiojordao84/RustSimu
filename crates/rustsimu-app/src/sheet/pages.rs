//! Mudar, mover, criar e apagar folhas.

use crate::app::link::{on, Link};

use crate::app::open;
use crate::app::state::State;
use crate::sheet::edit::{edited, refresh_edit};
use crate::sheet::simulation::after_sim_change;
use crate::sheet::{self, screens, tree, view};
use crate::{AppWindow, PageOp};
use rustsimu_core::sheet::sheet_tree::Group;

/// Passa para outra folha do projeto; a simulação continua.
pub(crate) fn show_page(ui: &AppWindow, state: &mut State, index: usize) {
    state.release_held();
    state.editor.show_page(index);
    page_changed(ui, state);
    after_sim_change(ui, state);
    refresh_edit(ui, state);
}

/// Prepara a vista para a folha que passou a ser a atual.
pub(crate) fn page_changed(ui: &AppWindow, state: &mut State) {
    ui.app()
        .set_sheet_background(view::background_index(state) as i32);
    ui.app()
        .set_wire_thickness(state.doc().settings.line_thickness);
    view::show_headers(ui, state);
    state.fitted = false;
    state.whole_sheet = false;
    state.svg.clear();
    tree::reveal(state);
    tree::refresh(ui, state);
    let (w, h) = sheet::sheet_size(state.doc());
    ui.app().set_page_width(w);
    ui.app().set_page_height(h);
    ui.app().set_active_page(state.editor.active as i32);
    // A imagem da folha anterior não serve a esta.
    ui.app().set_overview(slint::Image::default());
    ui.app().set_sheet(slint::Image::default());
}

/// O separador da folha `index` foi arrastado `steps` posições.
pub(crate) fn page_moved(ui: &AppWindow, state: &mut State, index: usize, steps: i32) {
    if state.running || steps == 0 {
        return;
    }
    let last = state.editor.pages.len().saturating_sub(1) as i64;
    let to = (index as i64 + i64::from(steps)).clamp(0, last) as usize;
    let group = state.editor.pages.get(index).map(Group::of);
    if state.editor.move_page(index, to) {
        let text = (state.lang).format("Folha movida para a posição {}.", &[&(to + 1)]);
        let text = tree::moved_text(state, text, group, to);
        tree::regrouped(ui, state, text);
    }
}

/// Uma operação do menu do separador ou do menu Folha sobre a folha `index`.
pub(crate) fn page_op(ui: &AppWindow, state: &mut State, op: PageOp, index: usize) {
    use rustsimu_core::sheet::pages::{change_grid, grid_text, Grid, GridChange};
    if state.running || index >= state.editor.pages.len() {
        return;
    }
    let lang = state.lang;
    let before = (state.editor.active, state.editor.pages.len());
    let say = match op {
        PageOp::Rename => return screens::ask_page_name(ui, state, index),
        PageOp::Group => return screens::ask_group(ui, state, index),
        PageOp::Renumber => return screens::ask_page_number(ui, state, index),
        PageOp::Properties => {
            if index != state.editor.active {
                show_page(ui, state, index);
            }
            return screens::ask_page_properties(ui, state);
        }
        PageOp::InsertBefore | PageOp::InsertAfter => {
            let at = index + usize::from(op == PageOp::InsertAfter);
            state.editor.insert_page(at, index, lang);
            let at = state.editor.active + 1;
            if op == PageOp::InsertAfter {
                lang.format("Nova folha inserida na posição {}.", &[&at])
            } else {
                lang.format("Nova folha inserida antes da posição {}.", &[&at])
            }
        }
        PageOp::Delete if state.editor.pages.len() == 1 => {
            // Apagar a única folha é fechar o projeto, como no programa do computador.
            return open::close(ui, state, state.desk.active());
        }
        PageOp::Delete => {
            if !state.editor.delete_page(index) {
                return;
            }
            lang.format("Folha {} excluída.", &[&(index + 1)])
        }
        PageOp::AddRow | PageOp::RemoveRow | PageOp::AddColumn | PageOp::RemoveColumn => {
            let change = match op {
                PageOp::AddRow => Grid::AddRow,
                PageOp::RemoveRow => Grid::RemoveRow,
                PageOp::AddColumn => Grid::AddColumn,
                _ => Grid::RemoveColumn,
            };
            let mut result = GridChange::Limit;
            state
                .editor
                .edit(|doc| result = change_grid(&mut doc.settings, change));
            grid_text(change, result, lang)
        }
    };
    pages_edited(ui, state, before);
    ui.app().set_status(say.into());
}

/// Depois de mudar as folhas: os separadores, a folha à vista e o desenho.
pub(crate) fn pages_edited(ui: &AppWindow, state: &mut State, before: (usize, usize)) {
    if before != (state.editor.active, state.editor.pages.len()) {
        page_changed(ui, state);
    } else {
        page_frame(ui, state);
    }
    edited(ui, state);
}

/// Nomes das folhas e tamanho da que está à vista, que mudam com as propriedades.
pub(crate) fn page_frame(ui: &AppWindow, state: &mut State) {
    tree::refresh(ui, state);
    let (w, h) = sheet::sheet_size(state.doc());
    ui.app().set_page_width(w);
    ui.app().set_page_height(h);
}

/// O mesmo quando a folha à vista mudou de número.
pub(crate) fn set_page_frame(ui: &AppWindow, state: &mut State) {
    page_frame(ui, state);
    ui.app().set_active_page(state.editor.active as i32);
}

/// Liga o que muda de folha.
pub(crate) fn connect(ui: &AppWindow, link: &Link) {
    on!(ui.app(), link, on_show_page, |ui, s, index| show_page(
        ui,
        s,
        index.max(0) as usize
    ));
    on!(ui.app(), link, on_add_page, |ui, s| {
        s.editor.add_page(s.lang);
        page_changed(ui, s);
        edited(ui, s)
    });
    on!(ui.app(), link, on_page_moved, |ui, s, index, steps| {
        page_moved(ui, s, index as usize, steps)
    });
    on!(ui.app(), link, on_page_op, |ui, s, op, index| page_op(
        ui,
        s,
        op,
        index as usize
    ));
}
