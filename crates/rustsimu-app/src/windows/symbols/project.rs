//! Usar um símbolo nas peças do projeto.

use super::list::{refresh, Item};
use super::{close, flush, say};
use crate::app::state::State;
use crate::sheet::edit::edited;
use crate::sheet::{panel, screens};
use crate::AppWindow;
use rustsimu_core::library::articles::OnSheet;
use rustsimu_core::library::libraries::{self, Library};

/// O resultado de mudar as peças do projeto.
fn redrawn(ui: &AppWindow, s: &mut State, count: usize) {
    let text = match count {
        0 => {
            let text = "Nenhuma peça deste projeto mudou de desenho.";
            s.lang.tr(text).to_string()
        }
        n => s.lang.format("Peças com outro desenho: {}", &[&n]),
    };
    if count > 0 {
        s.editor.modified = true;
        edited(ui, s);
        panel::rebuild(ui, s);
    }
    refresh(ui, s);
    say(ui, text.as_str());
    ui.app().set_status(text.into());
}

/// Desenha o projeto com a biblioteca à vista: a do utilizador ou a do programa.
pub fn apply(ui: &AppWindow, s: &mut State) {
    flush(ui, s);
    let library = match &s.symbols.current {
        Item::Library(key) => s.symbols.libraries.get(key).cloned(),
        _ => None,
    };
    let mut count = 0;
    s.editor.edit_pages(|pages| {
        count = match &library {
            Some(library) => libraries::apply(pages, library),
            None => libraries::restore(pages),
        };
        count > 0
    });
    redrawn(ui, s, count);
}

/// A biblioteca à vista ou, com um símbolo à vista, só com ele.
pub(super) fn shown_library(s: &State) -> Option<Library> {
    let mut library = s.symbols.libraries.get(s.symbols.current.group()?)?.clone();
    if let Item::Symbol(_, id) = &s.symbols.current {
        library.symbols.retain(|y| y.id == *id);
    }
    Some(library)
}

/// Passa as peças do projeto à versão atual do símbolo à vista, ou de todos os da biblioteca.
pub fn update_project(ui: &AppWindow, s: &mut State) {
    flush(ui, s);
    let Some(library) = shown_library(s) else {
        return;
    };
    let mut count = 0;
    s.editor.edit_pages(|pages| {
        count = libraries::refresh(pages, &library);
        count > 0
    });
    redrawn(ui, s, count);
}

/// Pega no símbolo à vista para o pôr na folha.
pub fn place(ui: &AppWindow, s: &mut State) {
    flush(ui, s);
    let Some(part) = s.symbols.current.part() else {
        return;
    };
    close(ui, s);
    let name = part.name(s.lang);
    screens::hold(ui, s, &name, OnSheet::Part(part), None);
}
