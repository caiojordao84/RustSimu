//! Mudar o símbolo de peças que já estão na folha, com os fios atrás dos bornes.

use std::borrow::Cow;
use std::collections::HashMap;

use super::*;
use crate::model::symbol::{Definition, LibraryLink, DRAWING_ONLY};
use crate::model::{ProjectPage, SchematicDocument, SchematicItem};
use crate::sim::graph::item_pin_points;
use crate::symbols::identity::is_drawing;

/// Os símbolos que podem desenhar uma peça da folha: os das bibliotecas que são a mesma peça.
pub fn choices<'a>(
    libraries: &'a Libraries,
    item: &SchematicItem,
) -> Vec<(&'a Library, &'a Symbol)> {
    let code = match item.symbol_id_or_slug() {
        Some(_) => return Vec::new(),
        None => format!("t{}", item.tipo),
    };
    let all = libraries.list.iter();
    all.flat_map(|l| l.symbols.iter().map(move |s| (l, s)))
        .filter(|(_, s)| s.like == code)
        .collect()
}

/// Passa a peça `id` ao símbolo dado, ou ao nosso com `None`. Os fios ligados seguem os bornes, e
/// os nomes que ninguém mudou passam a ser os do símbolo novo. Diz se mudou.
pub fn redraw(doc: &mut SchematicDocument, id: i32, to: Option<&'static Definition>) -> bool {
    let mut moved = HashMap::new();
    let changed = redraw_one(doc, id, to, &mut moved);
    follow(doc, moved);
    changed
}

type Moved = HashMap<(i32, i32), (i32, i32)>;

fn redraw_one(
    doc: &mut SchematicDocument,
    id: i32,
    to: Option<&'static Definition>,
    moved: &mut Moved,
) -> bool {
    let Some(item) = doc.items.iter_mut().find(|i| i.id == id) else {
        return false;
    };
    let from = item.library.as_ref().and_then(LibraryLink::definition);
    let same = match (from, to) {
        (Some(a), Some(b)) => std::ptr::eq(a, b),
        (None, None) => item.library.is_none(),
        _ => false,
    };
    // Uma peça que veio de outro programa com o desenho dela fica como está.
    let foreign = item.symbol_id_or_slug().is_some();
    let fits = to.map_or(item.tipo != DRAWING_ONLY, |d| d.def.tipo == item.tipo) && !foreign;
    if same || !fits {
        return false;
    }
    let Some(old) = crate::symbols::symbol_of(item) else {
        return false;
    };
    let before = item_pin_points(item);
    item.library = to.map(Definition::link);
    let Some(new) = crate::symbols::symbol_of(item) else {
        return false;
    };
    for ((old, new), name) in old.pins.iter().zip(&new.pins).zip(&mut item.pins) {
        if name.trim() == old.default_label {
            *name = new.default_label.to_string();
        }
    }
    let (x0, y0, x1, y1) = new.bounds;
    item.aux_coords = [x0 / 5, y0 / 5, x1 / 5, y1 / 5];
    let pairs = before.into_iter().zip(item_pin_points(item));
    moved.extend(pairs.filter(|(a, b)| a != b));
    true
}

/// As pontas que estavam num borne vão para onde ele foi.
fn follow(doc: &mut SchematicDocument, moved: Moved) {
    if !moved.is_empty() {
        for item in doc.items.iter_mut() {
            let ends = item.is_wire() || item.is_junction();
            if let Some(&p) = moved.get(&(item.x1, item.y1)).filter(|_| ends) {
                (item.x1, item.y1) = p;
            }
            if let Some(&p) = moved.get(&(item.x2, item.y2)).filter(|_| item.is_wire()) {
                (item.x2, item.y2) = p;
            }
        }
        crate::project::wires::straighten(doc);
    }
    doc.sim.invalidate_cache();
}

/// Troca o símbolo de várias peças, folha a folha. Devolve quantas mudaram.
fn redraw_all<'a>(
    docs: impl IntoIterator<Item = &'a mut SchematicDocument>,
    to: impl Fn(&SchematicItem) -> Option<Option<&'static Definition>>,
) -> usize {
    let mut count = 0;
    for doc in docs {
        let wanted: Vec<_> = (doc.items.iter())
            .filter_map(|i| Some((i.id, to(i)?)))
            .collect();
        let mut moved = Moved::new();
        let mut here = 0;
        for (id, to) in wanted {
            here += usize::from(redraw_one(doc, id, to, &mut moved));
        }
        if here > 0 {
            follow(doc, moved);
        }
        count += here;
    }
    count
}

/// Desenha com os símbolos de uma biblioteca todas as peças de que ela tem um. As outras ficam
/// como estão.
pub fn apply(pages: &mut [ProjectPage], library: &Library) -> usize {
    let mut wanted: HashMap<&str, &'static Definition> = HashMap::new();
    for symbol in library.symbols.iter().filter(|s| !s.like.is_empty()) {
        if let Some(definition) = known(&library.id_of(symbol)) {
            wanted.entry(&symbol.like).or_insert(definition);
        }
    }
    redraw_all(pages.iter_mut().map(|p| &mut p.doc), |item| {
        let now = item.library.as_ref().and_then(LibraryLink::definition);
        // Uma peça que já tem um símbolo desta biblioteca foi escolhida pelo utilizador.
        if now.is_some_and(|d| d.library() == library.key) {
            return None;
        }
        let to = wanted.get(format!("t{}", item.tipo).as_str())?;
        Some(Some(*to))
    })
}

/// Volta aos nossos símbolos. As peças que são só desenho ficam.
pub fn restore(pages: &mut [ProjectPage]) -> usize {
    redraw_all(pages.iter_mut().map(|p| &mut p.doc), |item| {
        (item.library.is_some() && !is_drawing(item)).then_some(None)
    })
}

/// O símbolo da biblioteca, se a peça tem outra versão dele.
fn newer(item: &SchematicItem, library: &Library) -> Option<&'static Definition> {
    let definition = item.library.as_ref()?.definition()?;
    let (key, id) = definition.id.split_once('/')?;
    library.get(id).filter(|_| key == library.key)?;
    known(&definition.id).filter(|k| !std::ptr::eq(*k, definition) && k.def.tipo == item.tipo)
}

/// Quantas peças têm um símbolo que entretanto mudou na biblioteca.
pub fn outdated(pages: &[ProjectPage], library: &Library) -> usize {
    let items = pages.iter().flat_map(|p| &p.doc.items);
    items.filter(|i| newer(i, library).is_some()).count()
}

/// Passa essas peças à versão atual.
pub fn refresh(pages: &mut [ProjectPage], library: &Library) -> usize {
    redraw_all(pages.iter_mut().map(|p| &mut p.doc), |item| {
        newer(item, library).map(Some)
    })
}

/// A folha com os nossos símbolos, para os programas que só conhecem esses. As peças que são só
/// desenho não têm nenhum nosso e ficam de fora.
pub fn with_our_drawings(doc: &SchematicDocument) -> Cow<'_, SchematicDocument> {
    if doc.items.iter().all(|i| i.library.is_none()) {
        return Cow::Borrowed(doc);
    }
    let mut doc = doc.clone();
    doc.items.retain(|i| !is_drawing(i));
    redraw_all([&mut doc], |item| item.library.is_some().then_some(None));
    Cow::Owned(doc)
}
