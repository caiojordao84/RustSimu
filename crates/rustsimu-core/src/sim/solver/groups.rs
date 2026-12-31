//! Que folhas de um projeto têm de dar o passo juntas: as que se nomeiam umas às outras.
//!
//! Uma bobina, um conector ou uma peça que mede chegam às outras folhas pela TAG. Duas folhas sem um
//! nome em comum não trocam nada, e cada uma pode dar o passo inteiro sem esperar pela outra.

use crate::base::tables::{HashMap, HashSet};

use crate::model::{ProjectPage, SchematicItem};

/// Uma TAG pode trazer o âmbito e um sinal: contam as palavras.
fn words(text: &str) -> impl Iterator<Item = String> + '_ {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_uppercase)
}

/// Tudo o que se escreveu numa peça, incluindo as TAGs a que uma válvula obedece.
fn written(item: &SchematicItem) -> impl Iterator<Item = &str> {
    let own = [&item.tag, &item.value, &item.trailing_str];
    let all = own
        .into_iter()
        .chain(&item.pins)
        .chain(item.params.values());
    all.map(String::as_str)
}

/// Os números dos fios não ligam nada.
fn parts(page: &ProjectPage) -> impl Iterator<Item = &SchematicItem> {
    page.doc.items.iter().filter(|item| !item.is_wire())
}

/// Os números das folhas de cada grupo, por ordem. Na dúvida, duas folhas ficam juntas.
pub(super) fn of(pages: &[ProjectPage]) -> Vec<Vec<usize>> {
    // As palavras das TAGs, e as folhas que as têm em qualquer lado.
    let tags = pages.iter().flat_map(parts).map(|item| &item.tag);
    let names: HashSet<String> = tags.flat_map(|tag| words(tag)).collect();
    let mut first: HashMap<String, usize> = HashMap::default();
    let mut group: Vec<usize> = (0..pages.len()).collect();
    for (n, page) in pages.iter().enumerate() {
        let all = parts(page).flat_map(written).flat_map(words);
        for word in all.filter(|word| names.contains(word)) {
            let other = *first.entry(word).or_insert(n);
            let (keep, gone) = (group[other], group[n]);
            for g in group.iter_mut().filter(|g| **g == gone) {
                *g = keep;
            }
        }
    }
    let mut all: Vec<Vec<usize>> = Vec::new();
    let mut place: HashMap<usize, usize> = HashMap::default();
    for (n, g) in group.into_iter().enumerate() {
        let k = *place.entry(g).or_insert_with(|| {
            all.push(Vec::new());
            all.len() - 1
        });
        all[k].push(n);
    }
    all
}

#[cfg(test)]
mod tests;
