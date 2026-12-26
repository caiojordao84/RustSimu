//! A janela das bibliotecas de símbolos: a lista, a biblioteca ou o símbolo à vista e o que se faz
//! com eles no projeto. As regras estão em [`rustsimu_core::library::libraries`].

mod change;
mod files;
mod list;
mod project;

use std::path::PathBuf;

use change::Draft;
use files::Picking;
use list::{refresh, Item};
use slint::{ComponentHandle, Model};

use crate::app::link::{on, Link};
use crate::app::state::State;
use crate::sheet::{panel, screens};
use crate::{AppWindow, Symbols};
use rustsimu_core::library::libraries::{Incoming, Libraries, Library};
use rustsimu_core::text::failure::Failure;
use rustsimu_core::text::i18n::AppLanguage;

pub use change::{
    add, copy, draw, drawn, keep, list_parts, part_picked, pick_part, remove, remove_active,
    search_parts, terminal_typed, typed,
};
pub use files::{
    export, files_picked, import, import_decided, import_svg, open_folder, pick_drawing, received,
};
pub use project::{apply, place, update_project};

/// As bibliotecas e o que a janela mostra delas.
#[derive(Default)]
pub struct Shelf {
    pub libraries: Libraries,
    current: Item,
    /// O grupo aberto na lista.
    open: Option<String>,
    shown: Vec<Item>,
    draft: Option<Draft>,
    /// A última biblioteca do utilizador que se viu: para lá vão as cópias.
    last: Option<String>,
    /// As peças à escolha (`None`: nenhuma) e se é para um símbolo novo.
    parts: Vec<Option<i32>>,
    for_new: bool,
    picking: Option<Picking>,
    incoming: Option<Incoming>,
}

impl Shelf {
    /// A biblioteca para onde vai um símbolo novo ou a cópia de um do programa.
    pub fn target(&self) -> Option<&Library> {
        let last = self.last.as_deref().and_then(|k| self.libraries.get(k));
        last.or(self.libraries.list.first())
    }
}

/// Lê as bibliotecas da pasta da aplicação.
pub fn start(s: &mut State) {
    if let Some(dir) = s.folders.private.as_ref().map(|p| p.join("bibliotecas")) {
        s.symbols.libraries = Libraries::open(dir);
    }
}

fn say(ui: &AppWindow, text: impl Into<slint::SharedString>) {
    ui.global::<Symbols>().set_message(text.into());
}

/// O resultado de entregar um ficheiro, se a janela está aberta: a barra de estado está tapada.
pub fn report(ui: &AppWindow, text: &str) {
    if ui.global::<Symbols>().get_open() {
        say(ui, text);
    }
}

pub fn show(ui: &AppWindow, s: &mut State) {
    if s.running {
        return;
    }
    s.symbols.libraries.reload();
    s.symbols.incoming = None;
    if s.symbols.libraries.list.is_empty() {
        s.symbols.current = Item::Nothing;
    }
    let g = ui.global::<Symbols>();
    g.set_picking_part(false);
    g.set_query("".into());
    g.set_import_question("".into());
    say(ui, "");
    // Num telemóvel começa pela lista.
    if !ui.app().get_two_panes() {
        s.symbols.current = Item::Nothing;
    }
    refresh(ui, s);
    g.set_open(true);
}

pub fn close(ui: &AppWindow, s: &mut State) {
    flush(ui, s);
    s.symbols.incoming = None;
    ui.global::<Symbols>().set_open(false);
    changed(ui, s);
}

/// As bibliotecas mudaram: as peças do painel e as da folha escolhida também.
fn changed(ui: &AppWindow, s: &mut State) {
    s.catalog.forget_user_icons();
    screens::refresh_library(ui, s);
    screens::refresh_used(ui, s);
    panel::rebuild(ui, s);
}

/// De vez em quando: guarda o que se escreveu e vê se alguém mudou os ficheiros por fora.
pub fn tick(ui: &AppWindow, s: &mut State) {
    let open = ui.global::<Symbols>().get_open();
    if open {
        flush(ui, s);
    }
    if !s.running && s.symbols.libraries.reload() {
        changed(ui, s);
        if open && !ui.global::<Symbols>().get_picking_part() {
            refresh(ui, s);
        }
    }
}

/// Põe no ficheiro o que se escreveu.
fn flush(ui: &AppWindow, s: &mut State) {
    let Some(draft) = s.symbols.draft.take() else {
        return;
    };
    let libraries = &mut s.symbols.libraries;
    let done = match draft {
        Draft::Library {
            key,
            name,
            description,
        } => libraries.rename(&key, &name, &description),
        Draft::Symbol { key, symbol } => {
            let id = symbol.id.clone();
            libraries.put(&key, Some(&id), symbol).map(|_| ())
        }
    };
    if let Err(e) = done {
        failed(ui, s.lang, &e);
    }
}

fn failed(ui: &AppWindow, lang: AppLanguage, e: &Failure) {
    say(ui, e.text_in(lang));
}

pub fn search(ui: &AppWindow, s: &mut State) {
    ui.global::<Symbols>().set_scroll(0.0);
    refresh(ui, s);
}

/// Tocou-se numa linha. Num ecrã largo, uma biblioteca abre-se e mostra a página dela; num
/// telemóvel (`narrow`) só se abre, e a página está no botão ao lado ([`details`]).
pub fn picked(ui: &AppWindow, s: &mut State, index: i32, narrow: bool) {
    flush(ui, s);
    let g = ui.global::<Symbols>();
    let item = usize::try_from(index).ok();
    let Some(item) = item.and_then(|i| s.symbols.shown.get(i)).cloned() else {
        return;
    };
    g.set_picking_part(false);
    say(ui, "");
    let heading = item.is_heading();
    if heading {
        let group = item.group().map(str::to_string);
        let closing = s.symbols.open == group && (narrow || s.symbols.current == item);
        s.symbols.open = group.filter(|_| !closing);
    }
    if !heading || !narrow {
        s.symbols.current = match item {
            Item::Problem(key) => Item::Library(key),
            item => item,
        };
    }
    refresh(ui, s);
}

/// Num telemóvel, a página de uma biblioteca.
pub fn details(ui: &AppWindow, s: &mut State, index: usize) {
    if let Some(item) = s.symbols.shown.get(index).cloned() {
        s.symbols.current = item;
        say(ui, "");
        refresh(ui, s);
    }
}

/// Num telemóvel, volta à lista.
pub fn back(ui: &AppWindow, s: &mut State) {
    flush(ui, s);
    s.symbols.current = Item::Nothing;
    say(ui, "");
    refresh(ui, s);
}

/// Mostra o que mudou nas bibliotecas, com `current` à vista.
fn go_to(ui: &AppWindow, s: &mut State, current: Item) {
    s.symbols.open = current.group().map(str::to_string);
    s.symbols.current = current;
    s.catalog.forget_user_icons();
    let g = ui.global::<Symbols>();
    g.set_picking_part(false);
    g.set_query("".into());
    refresh(ui, s);
}

/// Liga a janela.
pub(crate) fn connect(ui: &AppWindow, link: &Link) {
    let g = ui.global::<Symbols>();
    on!(g, link, on_show, |ui, s| show(ui, s));
    on!(g, link, on_close, |ui, s| close(ui, s));
    on!(g, link, on_search, |ui, s| search(ui, s));
    on!(g, link, on_picked, |ui, s, i, narrow| picked(
        ui, s, i, narrow
    ));
    on!(g, link, on_details, |ui, s, i| details(ui, s, i as usize));
    on!(g, link, on_back, |ui, s| back(ui, s));
    on!(g, link, on_add, |ui, s| add(ui, s));
    on!(g, link, on_import, |ui, s| import(ui, s));
    on!(g, link, on_import_decided, |ui, s, choice| {
        import_decided(ui, s, choice)
    });
    on!(g, link, on_edited, |ui, s| typed(ui, s));
    on!(g, link, on_terminal_edited, |ui, s, i, text| {
        terminal_typed(ui, s, i as usize, &text)
    });
    on!(g, link, on_remove, |ui, s| remove(ui, s));
    on!(g, link, on_copy, |ui, s| copy(ui, s));
    on!(g, link, on_apply, |ui, s| apply(ui, s));
    on!(g, link, on_refresh, |ui, s| update_project(ui, s));
    on!(g, link, on_export, |ui, s| export(ui, s));
    on!(g, link, on_open_folder, |ui, s| open_folder(ui, s));
    on!(g, link, on_place, |ui, s| place(ui, s));
    on!(g, link, on_add_symbol, |ui, s| pick_part(ui, s, true));
    on!(g, link, on_pick_part, |ui, s| pick_part(ui, s, false));
    on!(g, link, on_part_search, |ui, s, query| search_parts(
        ui, s, &query
    ));
    on!(g, link, on_part_picked, |ui, s, i| part_picked(
        ui, s, i as usize
    ));
    on!(g, link, on_import_svg, |ui, s| import_svg(ui, s));
    on!(g, link, on_pick_drawing, |ui, s, active| pick_drawing(
        ui, s, active
    ));
    on!(g, link, on_remove_active, |ui, s| remove_active(ui, s));
    on!(g, link, on_draw, |ui, s, active| draw(ui, s, active));
    on!(g, link, on_files_picked, |ui, s, paths| {
        let paths: Vec<PathBuf> = paths.iter().map(|p| PathBuf::from(p.as_str())).collect();
        files_picked(ui, s, &paths)
    });
}
