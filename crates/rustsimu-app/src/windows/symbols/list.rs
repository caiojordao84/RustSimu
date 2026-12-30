//! A lista: as bibliotecas do utilizador, as do programa e as peças do projeto.

use slint::{ComponentHandle, Image};

use super::change::Draft;
use super::failed;
use super::project::shown_library;
use crate::app::state::State;
use crate::windows::articles::model;
use crate::{AppWindow, SymbolRow, Symbols};
use rustsimu_core::library::libraries::{self, Library};
use rustsimu_core::library::{self, LibraryPart};
use rustsimu_core::model::symbol::Symbol;
use rustsimu_core::text::failure::Failure;
use rustsimu_core::text::i18n::AppLanguage;

/// O que está numa linha da lista ou à vista ao lado dela.
#[derive(Debug, Clone, Default, PartialEq)]
pub(super) enum Item {
    #[default]
    Nothing,
    /// Os símbolos do programa, e um deles.
    Ours,
    OurPart(i32),
    /// Os que o programa tem além das nossas peças, e um deles.
    Extra,
    ExtraSymbol(String),
    Library(String),
    Symbol(String, String),
    /// Um símbolo que não se conseguiu ler: mostra a biblioteca dele.
    Problem(String),
}

impl Item {
    /// O grupo da lista em que está.
    pub(super) fn group(&self) -> Option<&str> {
        match self {
            Self::Nothing => None,
            Self::Ours | Self::OurPart(_) => Some(OURS),
            Self::Extra | Self::ExtraSymbol(_) => Some(EXTRA),
            Self::Library(key) | Self::Symbol(key, _) | Self::Problem(key) => Some(key),
        }
    }
}

/// Os grupos dos símbolos do programa: nenhuma pasta tem estes nomes.
const OURS: &str = "";
const EXTRA: &str = "/";
/// Quantos dos outros símbolos se mostram de cada vez.
const MOST_EXTRA: usize = 40;

impl Item {
    /// O que se põe na folha com este símbolo.
    pub(super) fn part(&self) -> Option<LibraryPart> {
        match self {
            Self::OurPart(tipo) => Some(LibraryPart::Native(*tipo)),
            Self::ExtraSymbol(id) => Some(LibraryPart::Qet(id.clone())),
            Self::Symbol(key, id) => Some(LibraryPart::User(format!("{key}/{id}"))),
            _ => None,
        }
    }

    /// Uma cópia deste símbolo do programa, para uma biblioteca do utilizador.
    pub(super) fn copied(&self, lang: AppLanguage) -> Option<Result<Symbol, Failure>> {
        match self {
            Self::OurPart(tipo) => {
                let def = rustsimu_core::symbols::find_symbol_ref(*tipo)?;
                Symbol::from_ours(def, lang).map(Ok)
            }
            Self::ExtraSymbol(id) => {
                let element =
                    rustsimu_core::symbols::canonical::global_dictionary()?.get_by_id(id)?;
                Some(Symbol::from_extra(element, lang))
            }
            _ => None,
        }
    }

    /// O título de um grupo, e não um símbolo.
    pub(super) fn is_heading(&self) -> bool {
        matches!(self, Self::Library(_) | Self::Ours | Self::Extra)
    }
}

/// Quantos símbolos do programa se podem redesenhar.
fn ours_count() -> usize {
    libraries::bases().count()
}

fn row_of(s: &mut State, item: &Item) -> SymbolRow {
    let lang = s.lang;
    let dark = s.look.dark;
    let open = item.group().is_some() && s.symbols.open.as_deref() == item.group();
    match item {
        Item::Nothing | Item::Problem(_) => Default::default(),
        Item::Ours => SymbolRow {
            name: ours_name(lang).into(),
            count: ours_count() as i32,
            open,
            ..Default::default()
        },
        Item::Extra => SymbolRow {
            name: lang.tr(EXTRA_NAME).into(),
            count: library::extra_symbols(lang, "").count() as i32,
            open,
            ..Default::default()
        },
        Item::OurPart(_) | Item::ExtraSymbol(_) => {
            let part = item.part().unwrap_or(LibraryPart::Native(0));
            SymbolRow {
                kind: 1,
                name: part.name(lang).into(),
                icon: s.catalog.icon(&part, dark),
                ..Default::default()
            }
        }
        Item::Library(key) => {
            let library = s.symbols.libraries.get(key);
            SymbolRow {
                name: library.map_or("", Library::title).into(),
                count: library.map_or(0, |l| l.symbols.len()) as i32,
                open,
                ..Default::default()
            }
        }
        Item::Symbol(key, id) => {
            let symbol = s.symbols.libraries.get(key).and_then(|l| l.get(id));
            let (name, like) = symbol.map_or(("", ""), |y| (y.title(), &y.like));
            let mut row = SymbolRow {
                kind: 1,
                name: name.into(),
                detail: part_name(lang, like).into(),
                ..Default::default()
            };
            let part = LibraryPart::User(format!("{key}/{id}"));
            row.icon = s.catalog.icon(&part, dark);
            row
        }
    }
}

const EXTRA_NAME: &str = "Mais símbolos, do programa";

fn ours_name(lang: AppLanguage) -> &'static str {
    lang.tr("IEC, do programa")
}

/// O nome da peça nossa com este código, ou nada.
fn part_name(lang: AppLanguage, like: &str) -> &'static str {
    libraries::base(like).map_or("", |def| lang.tr(def.name))
}

/// Volta a encher a lista e o que está à vista.
pub(super) fn refresh(ui: &AppWindow, s: &mut State) {
    let g = ui.global::<Symbols>();
    let lang = s.lang;
    let query = g.get_query().trim().to_lowercase();
    let open = |group: &str| !query.is_empty() || s.symbols.open.as_deref() == Some(group);
    let mut shown: Vec<(Item, Option<SymbolRow>)> = Vec::new();
    for library in &s.symbols.libraries.list {
        let key = &library.key;
        shown.push((Item::Library(key.clone()), None));
        if !open(key) {
            continue;
        }
        let found = (library.symbols.iter())
            .filter(|y| libraries::matches_symbol(library, y, &query))
            .map(|y| (Item::Symbol(key.clone(), y.id.clone()), None));
        shown.extend(found);
        let problems = library.problems.iter().map(|p| {
            let row = SymbolRow {
                kind: 2,
                name: p.name.as_str().into(),
                detail: p.reason.text_in(lang).into(),
                ..Default::default()
            };
            (Item::Problem(key.clone()), Some(row))
        });
        shown.extend(problems.filter(|_| query.is_empty()));
    }
    shown.push((Item::Ours, None));
    if open(OURS) {
        let found = libraries::bases().filter(|d| library::matches_symbol(d, &query));
        shown.extend(found.map(|d| (Item::OurPart(d.tipo), None)));
    }
    shown.push((Item::Extra, None));
    let mut left_out = 0;
    if open(EXTRA) {
        let found: Vec<_> = library::extra_symbols(lang, &query).collect();
        left_out = found.len().saturating_sub(MOST_EXTRA);
        let some = found.into_iter().take(MOST_EXTRA);
        shown.extend(some.map(|el| (Item::ExtraSymbol(el.id.clone()), None)));
    }
    if !query.is_empty() {
        // Só ficam as bibliotecas onde se encontrou alguma coisa.
        let keep: Vec<bool> = (0..shown.len())
            .map(|i| {
                let next = shown.get(i + 1).map(|(item, _)| item);
                !shown[i].0.is_heading() || next.is_some_and(|item| !item.is_heading())
            })
            .collect();
        let mut keep = keep.into_iter();
        shown.retain(|_| keep.next().unwrap_or(true));
    }
    let note = match (shown.is_empty(), left_out) {
        (true, _) => lang.tr("Nenhum símbolo encontrado.").to_string(),
        (_, 0) => String::new(),
        (_, more) => lang.format("Mais {} · Digite mais para filtrar", &[&more]),
    };
    let rows = (shown.iter())
        .map(|(item, row)| match row {
            Some(row) => row.clone(),
            None => {
                let mut row = row_of(s, item);
                row.open |= !query.is_empty() && row.kind == 0;
                row
            }
        })
        .collect();
    s.symbols.shown = shown.into_iter().map(|(item, _)| item).collect();
    g.set_rows(model(rows));
    g.set_note(note.into());
    fill(ui, s);
}

/// O símbolo à vista, com o que se escreveu.
pub(super) fn current_symbol(s: &State) -> Option<(String, Symbol)> {
    let Item::Symbol(key, id) = &s.symbols.current else {
        return None;
    };
    if let Some(Draft::Symbol { symbol, .. }) = &s.symbols.draft {
        return Some((key.clone(), symbol.clone()));
    }
    let symbol = s.symbols.libraries.get(key)?.get(id)?;
    Some((key.clone(), symbol.clone()))
}

fn image(svg: Option<String>) -> Image {
    svg.and_then(|svg| Image::load_from_svg_data(svg.as_bytes()).ok())
        .unwrap_or_default()
}

/// Mostra a biblioteca ou o símbolo escolhido.
fn fill(ui: &AppWindow, s: &mut State) {
    let g = ui.global::<Symbols>();
    let lang = s.lang;
    // O que se via pode ter sido apagado por fora.
    let gone = match &s.symbols.current {
        Item::Library(key) => s.symbols.libraries.get(key).is_none(),
        Item::Symbol(key, id) => {
            let library = s.symbols.libraries.get(key);
            library.and_then(|l| l.get(id)).is_none()
        }
        _ => false,
    };
    if gone {
        s.symbols.current = Item::Nothing;
    }
    let current = s.symbols.current.clone();
    let at = s.symbols.shown.iter().position(|i| *i == current);
    g.set_current(at.map_or(-1, |i| i as i32));
    g.set_own(matches!(current, Item::Library(_) | Item::Symbol(..)));
    match current.clone() {
        Item::Nothing | Item::Problem(_) => g.set_page(0),
        Item::Ours => {
            g.set_name(ours_name(lang).into());
            let text = "Os símbolos com que o programa vem. Para os mudar, comece por uma cópia.";
            g.set_description(lang.tr(text).into());
            g.set_summary(count_text(lang, ours_count()).into());
            g.set_problems("".into());
            g.set_outdated(0);
            g.set_copy_text(lang.tr("Copiar todos").into());
            g.set_page(1);
        }
        Item::Extra => {
            g.set_name(lang.tr(EXTRA_NAME).into());
            let text =
                "Símbolos de aparelhos que os nossos não têm. Para mudar um, comece por uma cópia.";
            g.set_description(lang.tr(text).into());
            let count = library::extra_symbols(lang, "").count();
            g.set_summary(count_text(lang, count).into());
            g.set_problems("".into());
            g.set_outdated(0);
            // São desenhos soltos: nem se copiam todos nem redesenham o projeto.
            g.set_copy_text("".into());
            g.set_page(1);
        }
        Item::Library(key) => {
            let Some(library) = s.symbols.libraries.get(&key) else {
                return;
            };
            g.set_name(library.name.as_str().into());
            g.set_description(library.description.as_str().into());
            g.set_summary(count_text(lang, library.symbols.len()).into());
            let problems = library.problems.iter();
            let problems = problems.map(|p| format!("{}: {}", p.name, p.reason.text_in(lang)));
            g.set_problems(problems.collect::<Vec<_>>().join("\n").into());
            let outdated = libraries::outdated(&s.editor.pages, library);
            g.set_outdated(outdated as i32);
            g.set_has_folder(!s.folders.inside());
            g.set_page(1);
            s.symbols.last = Some(key);
        }
        Item::OurPart(_) | Item::ExtraSymbol(_) => {
            let symbol = match current.copied(lang) {
                Some(Ok(symbol)) => symbol,
                Some(Err(e)) => return failed(ui, lang, &e),
                None => return,
            };
            g.set_name(symbol.name.as_str().into());
            show_drawings(ui, s, &symbol);
            let text = match s.symbols.target() {
                Some(library) => lang.format("Copiar para {}", &[&library.title()]),
                None => lang.tr("Copiar para uma biblioteca nova").to_string(),
            };
            g.set_copy_text(text.into());
            g.set_page(2);
        }
        Item::Symbol(key, _) => {
            let Some((_, symbol)) = current_symbol(s) else {
                return;
            };
            g.set_name(symbol.name.as_str().into());
            g.set_group(symbol.group.as_str().into());
            g.set_tag(symbol.tag.as_str().into());
            g.set_part_name(part_name(lang, &symbol.like).into());
            let base = libraries::base(&symbol.like);
            g.set_tag_hint(base.map_or("", |d| d.default_tag).into());
            let part = base.map(|d| LibraryPart::Native(d.tipo));
            let icon = part.map(|p| s.catalog.icon(&p, s.look.dark));
            g.set_part_icon(icon.unwrap_or_default());
            let names = symbol.terminals.iter().map(|t| t.name.as_str().into());
            g.set_terminals(model(names.collect()));
            let shown = shown_library(s);
            let outdated = shown.map_or(0, |l| libraries::outdated(&s.editor.pages, &l));
            g.set_outdated(outdated as i32);
            show_drawings(ui, s, &symbol);
            g.set_page(2);
            s.symbols.last = Some(key);
        }
    }
}

pub(super) fn show_drawings(ui: &AppWindow, s: &State, symbol: &Symbol) {
    let g = ui.global::<Symbols>();
    let dark = s.look.dark;
    g.set_drawing(image(symbol.preview(false, dark)));
    let active = (!symbol.active.is_empty()).then(|| symbol.preview(true, dark));
    g.set_active(image(active.flatten()));
}

fn count_text(lang: AppLanguage, count: usize) -> String {
    lang.format("Símbolos: {}", &[&count])
}
