//! Abrir, salvar e recuperar um desenho.

use slint::ComponentHandle;

use super::show::refresh;
use super::{open, Open, Place};
use crate::app::state::State;
use crate::sheet::edit::edited;
use crate::sheet::panel;
use crate::{AppWindow, Drawing};
use rustsimu_core::files::recovery::SymbolCopy;
use rustsimu_core::library::libraries;
use rustsimu_core::library::libraries::editor::{SymbolEditor, Unsaved};
use rustsimu_core::model::symbol::Symbol;
use rustsimu_core::model::SchematicItem;
use rustsimu_core::text::failure::Failure;

pub(super) fn begin(ui: &AppWindow, s: &mut State, editor: SymbolEditor, place: Place) {
    s.drawing.open = Some(Open::new(editor, place));
    let g = ui.global::<Drawing>();
    g.set_asking(false);
    g.set_props_open(false);
    g.set_writing(0);
    g.set_open(true);
    refresh(ui, s);
}

/// Escreve um aviso na barra de baixo. Diz se o editor está aberto.
pub fn notice(ui: &AppWindow, s: &mut State, text: &str) -> bool {
    let Some(open) = &mut s.drawing.open else {
        return false;
    };
    open.message = text.to_string();
    refresh(ui, s);
    true
}

/// Um símbolo novo, em branco e sem peça, para a biblioteca do utilizador.
pub fn open_blank(ui: &AppWindow, s: &mut State) {
    let symbol = Symbol {
        name: s.lang.tr("Símbolo novo").to_string(),
        ..Default::default()
    };
    let library = s.symbols.target().map(|l| l.key.clone());
    let place = Place {
        library: library.unwrap_or_default(),
        ..Default::default()
    };
    open(ui, s, symbol, place, false);
}

/// Uma peça da folha que pode ter outro desenho: as elétricas e os símbolos das bibliotecas.
pub fn can_draw(item: &SchematicItem) -> bool {
    let ours = || libraries::base(&format!("t{}", item.tipo)).is_some();
    item.library.is_some() || (item.symbol_id_or_slug().is_none() && ours())
}

/// Do menu: o símbolo da peça escolhida na folha, que fica com o desenho novo ao salvar, ou um em
/// branco se não há uma escolhida.
pub fn open_selected(ui: &AppWindow, s: &mut State) {
    if s.running {
        return;
    }
    let lang = s.lang;
    let part = Some(s.editor.active).zip(s.editor.selected_item().map(|i| i.id));
    let made = s.editor.selected_item().and_then(|item| {
        let place = Place {
            part,
            ..Default::default()
        };
        if let Some(link) = &item.library {
            let (library, id) = link.key().split_once('/')?;
            // O da biblioteca, se ainda lá está, ou uma cópia do que o projeto traz.
            let own = s.symbols.libraries.get(library).and_then(|l| l.get(id));
            return Some(match own {
                Some(symbol) => {
                    let (library, id) = (library.to_string(), id.to_string());
                    let place = Place {
                        library,
                        id,
                        ..place
                    };
                    Ok((symbol.clone(), place))
                }
                None => {
                    let symbol = link.definition()?.symbol.clone();
                    Ok((symbol, place))
                }
            });
        }
        if let Some(id) = item.symbol_id_or_slug() {
            // Os outros símbolos do programa são só desenho: a peça da folha fica como está.
            let element = rustsimu_core::symbols::canonical::global_dictionary()?.get(id)?;
            let made = Symbol::from_extra(element, lang);
            return Some(made.map(|symbol| (symbol, Place::default())));
        }
        let def = libraries::base(&format!("t{}", item.tipo))?;
        Symbol::from_ours(def, lang).map(|symbol| Ok((symbol, place)))
    });
    match made {
        Some(Ok((symbol, place))) => open(ui, s, symbol, place, false),
        Some(Err(e)) => ui.app().set_status(e.text_in(lang).into()),
        None => open_blank(ui, s),
    }
}

/// Prepara a cópia do que ficar por salvar e vê se ficou alguma da última vez.
pub fn start(s: &mut State) {
    let Some(dir) = s.folders.private.as_ref().map(|p| p.join("simbolos")) else {
        return;
    };
    match SymbolCopy::start(&dir) {
        Ok((copy, left)) => {
            s.drawing.copy = Some(copy);
            s.drawing.left = left;
        }
        Err(e) => eprintln!("Sem cópias dos símbolos por salvar: {e}"),
    }
}

/// De vez em quando: uma cópia do que está por salvar, ou nenhuma se já não há nada.
pub fn store(s: &mut State) {
    let Some(copy) = &mut s.drawing.copy else {
        return;
    };
    let open = s.drawing.open.as_ref();
    let text = open.filter(|o| o.editor.is_modified()).map(|open| {
        Unsaved {
            library: open.place.library.clone(),
            id: open.place.id.clone(),
            symbol: open.editor.draft(),
        }
        .write()
    });
    if let Err(e) = copy.store(text) {
        eprintln!("Cópia do símbolo por salvar falhou: {e}");
    }
}

/// Volta a abrir o símbolo que ficou por salvar quando o programa se fechou.
pub fn resume(ui: &AppWindow, s: &mut State) {
    let left = s.drawing.left.take();
    let Some(kept) = left.as_deref().and_then(Unsaved::read) else {
        return;
    };
    let Ok(editor) = SymbolEditor::recover(kept.symbol) else {
        return;
    };
    let place = Place {
        library: kept.library,
        id: kept.id,
        part: None,
    };
    begin(ui, s, editor, place);
    if let Some(open) = &mut s.drawing.open {
        open.message = s.lang.tr("Este símbolo não tinha sido salvo.").into();
    }
    refresh(ui, s);
    store(s);
}

/// Salva na biblioteca e, se veio da folha, na peça dela. Diz se conseguiu.
pub(super) fn save(ui: &AppWindow, s: &mut State) -> bool {
    let Some(open) = &mut s.drawing.open else {
        return false;
    };
    if open.editor.name().trim().is_empty() {
        open.editor.set_name(s.lang.tr("Símbolo novo"));
    }
    let place = open.place.clone();
    let made = open.editor.symbol().and_then(|symbol| {
        let symbol = Symbol {
            id: place.id.clone(),
            ..symbol
        };
        crate::windows::symbols::keep(s, &place.library, &place.id, symbol)
    });
    let lang = s.lang;
    let done = match made {
        Ok((library, id)) => {
            let title = s.symbols.libraries.get(&library).map_or("", |l| l.title());
            let text = lang.format("Salvo em {}.", &[&title]);
            if let Some(open) = &mut s.drawing.open {
                open.editor.mark_saved();
                open.message = text;
                (open.place.library, open.place.id) = (library, id);
            }
            redraw_part(ui, s);
            true
        }
        Err(e) => {
            say(s, &e);
            false
        }
    };
    store(s);
    refresh(ui, s);
    done
}

pub(super) fn say(s: &mut State, e: &Failure) {
    let text = e.text_in(s.lang);
    if let Some(open) = &mut s.drawing.open {
        open.message = text;
    }
}

/// A peça da folha de onde se abriu o editor passa a ter o desenho salvo, e as outras do projeto com
/// este símbolo também.
fn redraw_part(ui: &AppWindow, s: &mut State) {
    let Some(place) = s.drawing.open.as_ref().map(|o| o.place.clone()) else {
        return;
    };
    let to = libraries::known(&format!("{}/{}", place.library, place.id));
    let (Some((page, id)), Some(to)) = (place.part, to) else {
        return;
    };
    let library = s.symbols.libraries.get(&place.library).cloned();
    let library = library.map(|mut l| {
        l.symbols.retain(|y| y.id == place.id);
        l
    });
    let changed = s.editor.edit_pages(|pages| {
        let page = pages.get_mut(page);
        let one = page.is_some_and(|p| libraries::redraw(&mut p.doc, id, Some(to)));
        let others = library.map_or(0, |l| libraries::refresh(pages, &l));
        one || others > 0
    });
    if changed {
        s.editor.modified = true;
        edited(ui, s);
        panel::rebuild(ui, s);
    }
}

/// Fecha o editor e volta ao que estava por baixo.
pub(super) fn close(ui: &AppWindow, s: &mut State) {
    let place = s.drawing.open.take().map(|o| o.place).unwrap_or_default();
    store(s);
    let g = ui.global::<Drawing>();
    g.set_asking(false);
    g.set_picking_part(false);
    g.set_open(false);
    crate::windows::symbols::drawn(ui, s, &place.library, &place.id);
    if std::mem::take(&mut s.drawing.leaving) {
        crate::app::open::start_quit(ui, s);
    }
}

/// Vai-se sair do programa: com um símbolo por salvar, pergunta-se primeiro. Diz se se pode sair já.
pub fn may_leave(ui: &AppWindow, s: &mut State) -> bool {
    if !s.drawing.is_modified() {
        return true;
    }
    s.drawing.leaving = true;
    ui.global::<Drawing>().set_asking(true);
    false
}
