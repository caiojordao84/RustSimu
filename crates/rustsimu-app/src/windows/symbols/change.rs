//! Criar, copiar, mudar e apagar símbolos.

use slint::{ComponentHandle, Image, Model};

use super::list::{current_symbol, refresh, show_drawings, Item};
use super::{changed, failed, flush, go_to, say};
use crate::app::state::State;
use crate::windows::articles::model;
use crate::windows::symbol_editor;
use crate::{AppWindow, SymbolPart, SymbolRow, Symbols};
use rustsimu_core::library::libraries::{self};
use rustsimu_core::library::{self, LibraryPart};
use rustsimu_core::model::symbol::Symbol;
use rustsimu_core::text::failure::Failure;

/// O que se escreveu e ainda não foi para o ficheiro.
#[derive(Debug, Clone)]
pub(super) enum Draft {
    Library {
        key: String,
        name: String,
        description: String,
    },
    Symbol {
        key: String,
        symbol: Symbol,
    },
}

/// Uma biblioteca nova, vazia.
pub fn add(ui: &AppWindow, s: &mut State) {
    flush(ui, s);
    say(ui, "");
    let name = s.lang.tr("Minha biblioteca").to_string();
    match s.symbols.libraries.create(&name) {
        Ok(key) => go_to(ui, s, Item::Library(key)),
        Err(e) => failed(ui, s.lang, &e),
    }
}

/// Copia os símbolos do programa: todos para uma biblioteca nova, ou o que está à vista para a do
/// utilizador.
pub fn copy(ui: &AppWindow, s: &mut State) {
    say(ui, "");
    let lang = s.lang;
    let done = match s.symbols.current {
        Item::Ours => {
            let name = lang.tr("Cópia de IEC");
            (s.symbols.libraries.copy_ours(name, lang)).map(Item::Library)
        }
        Item::OurPart(_) | Item::ExtraSymbol(_) => match s.symbols.current.copied(lang) {
            Some(made) => made.and_then(|symbol| put_copy(s, symbol)),
            None => return,
        },
        _ => return,
    };
    match done {
        Ok(item) => go_to(ui, s, item),
        Err(e) => failed(ui, lang, &e),
    }
}

/// Põe a cópia de um símbolo do programa na biblioteca do utilizador.
fn put_copy(s: &mut State, symbol: Symbol) -> Result<Item, Failure> {
    let (key, id) = keep(s, "", "", symbol)?;
    Ok(Item::Symbol(key, id))
}

/// Guarda um símbolo na biblioteca `key`: muda o que tem o identificador `id`, ou junta um novo.
/// Sem essa biblioteca, vai para a do utilizador, que se cria se ainda não há nenhuma. Devolve onde
/// ficou.
pub fn keep(
    s: &mut State,
    key: &str,
    id: &str,
    symbol: Symbol,
) -> Result<(String, String), Failure> {
    let lang = s.lang;
    let known = s.symbols.libraries.get(key).or(s.symbols.target());
    let key = match known {
        Some(library) => library.key.clone(),
        None => (s.symbols.libraries).create(lang.tr("Minha biblioteca"))?,
    };
    let old = (!id.is_empty()).then_some(id);
    let id = s.symbols.libraries.put(&key, old, symbol)?;
    s.symbols.last = Some(key.clone());
    Ok((key, id))
}

/// Abre o símbolo à vista no editor; `active`: o desenho da peça acionada.
pub fn draw(ui: &AppWindow, s: &mut State, active: bool) {
    flush(ui, s);
    say(ui, "");
    let Some((library, symbol)) = current_symbol(s) else {
        return;
    };
    let id = symbol.id.clone();
    let place = symbol_editor::Place {
        library,
        id,
        part: None,
    };
    symbol_editor::open(ui, s, symbol, place, active);
}

/// O editor fechou-se: mostra o símbolo que se salvou, se algum (`id` vazio: nenhum).
pub fn drawn(ui: &AppWindow, s: &mut State, key: &str, id: &str) {
    if !ui.global::<Symbols>().get_open() {
        return changed(ui, s);
    }
    let symbol = s.symbols.libraries.get(key).and_then(|l| l.get(id));
    let Some(symbol) = symbol else {
        return refresh(ui, s);
    };
    let next = match symbol.like.is_empty() && !symbol.terminals.is_empty() {
        true => s.lang.tr(CHOOSE_PART),
        false => "",
    };
    go_to(ui, s, Item::Symbol(key.to_string(), id.to_string()));
    say(ui, next);
}

/// O que falta a um símbolo só com desenho.
pub(super) const CHOOSE_PART: &str = "Escolha a peça de que ele é o desenho, para simular.";

/// Escreveu-se num campo da página à vista.
pub fn typed(ui: &AppWindow, s: &mut State) {
    let g = ui.global::<Symbols>();
    let row = match &s.symbols.current {
        Item::Library(key) => {
            let name = g.get_name();
            s.symbols.draft = Some(Draft::Library {
                key: key.clone(),
                name: name.to_string(),
                description: g.get_description().into(),
            });
            name
        }
        Item::Symbol(..) => {
            let Some((key, mut symbol)) = current_symbol(s) else {
                return;
            };
            symbol.name = g.get_name().into();
            symbol.group = g.get_group().into();
            symbol.tag = g.get_tag().into();
            let name = symbol.title().into();
            s.symbols.draft = Some(Draft::Symbol { key, symbol });
            name
        }
        _ => return,
    };
    // A linha muda, sem mudar de sítio enquanto se escreve.
    if let Ok(at) = usize::try_from(g.get_current()) {
        let rows = g.get_rows();
        if let Some(old) = rows.row_data(at) {
            rows.set_row_data(at, SymbolRow { name: row, ..old });
        }
    }
}

pub fn terminal_typed(ui: &AppWindow, s: &mut State, index: usize, text: &str) {
    let Some((key, mut symbol)) = current_symbol(s) else {
        return;
    };
    if let Some(terminal) = symbol.terminals.get_mut(index) {
        terminal.name = text.trim().to_string();
    }
    show_drawings(ui, s, &symbol);
    s.symbols.draft = Some(Draft::Symbol { key, symbol });
}

pub fn remove(ui: &AppWindow, s: &mut State) {
    s.symbols.draft = None;
    say(ui, "");
    let (done, next) = match s.symbols.current.clone() {
        Item::Library(key) => (s.symbols.libraries.remove(&key), Item::Nothing),
        Item::Symbol(key, id) => (
            s.symbols.libraries.remove_symbol(&key, &id),
            Item::Library(key),
        ),
        _ => return,
    };
    match done {
        Ok(()) => go_to(ui, s, next),
        Err(e) => failed(ui, s.lang, &e),
    }
}

/// Muda o símbolo à vista e guarda-o.
pub(super) fn change_symbol(
    ui: &AppWindow,
    s: &mut State,
    change: impl FnOnce(&Symbol) -> Result<Symbol, Failure>,
) {
    let Some((key, symbol)) = current_symbol(s) else {
        return;
    };
    s.symbols.draft = None;
    let id = symbol.id.clone();
    let done = change(&symbol).and_then(|new| s.symbols.libraries.put(&key, Some(&id), new));
    match done {
        Ok(_) => say(ui, ""),
        Err(e) => {
            // O que se escreveu antes não se perde por o desenho não servir.
            let _ = s.symbols.libraries.put(&key, Some(&id), symbol);
            failed(ui, s.lang, &e);
        }
    }
    s.catalog.forget_user_icons();
    refresh(ui, s);
}

pub fn remove_active(ui: &AppWindow, s: &mut State) {
    change_symbol(ui, s, |symbol| {
        Ok(Symbol {
            active: String::new(),
            ..symbol.clone()
        })
    });
}

/// Escolher uma peça: para um símbolo novo, ou para o que está à vista.
pub fn pick_part(ui: &AppWindow, s: &mut State, for_new: bool) {
    flush(ui, s);
    say(ui, "");
    list_parts(ui, s, for_new);
    ui.global::<Symbols>().set_picking_part(true);
}

/// Todas as peças, sem procura.
pub fn list_parts(ui: &AppWindow, s: &mut State, for_new: bool) {
    s.symbols.for_new = for_new;
    ui.global::<Symbols>().set_part_query("".into());
    search_parts(ui, s, "");
}

pub fn search_parts(ui: &AppWindow, s: &mut State, query: &str) {
    let (lang, dark) = (s.lang, s.look.dark);
    let query = query.trim().to_lowercase();
    let (mut rows, mut parts) = (Vec::new(), Vec::new());
    if query.is_empty() {
        let name = match s.symbols.for_new {
            true => "Em branco",
            false => "Nenhuma peça: é só um desenho",
        };
        rows.push(SymbolPart {
            name: lang.tr(name).into(),
            icon: Image::default(),
        });
        parts.push(None);
    }
    for def in libraries::bases().filter(|d| library::matches_symbol(d, &query)) {
        rows.push(SymbolPart {
            name: lang.tr(def.name).into(),
            icon: s.catalog.icon(&LibraryPart::Native(def.tipo), dark),
        });
        parts.push(Some(def.tipo));
    }
    ui.global::<Symbols>().set_parts(model(rows));
    s.symbols.parts = parts;
}

pub fn part_picked(ui: &AppWindow, s: &mut State, index: usize) {
    let Some(tipo) = s.symbols.parts.get(index).copied() else {
        return;
    };
    let like = tipo.map_or(String::new(), |t| format!("t{t}"));
    if s.drawing.is_open() {
        return symbol_editor::set_part(ui, s, &like);
    }
    ui.global::<Symbols>().set_picking_part(false);
    if s.symbols.for_new {
        let Some(tipo) = tipo else {
            return symbol_editor::open_blank(ui, s);
        };
        match Item::OurPart(tipo).copied(s.lang) {
            Some(Ok(symbol)) => match put_copy(s, symbol) {
                Ok(item) => go_to(ui, s, item),
                Err(e) => failed(ui, s.lang, &e),
            },
            Some(Err(e)) => failed(ui, s.lang, &e),
            None => {}
        }
        return;
    }
    change_symbol(ui, s, |symbol| match symbol.like == like {
        true => Ok(symbol.clone()),
        false => symbol.as_part(&like),
    });
}
