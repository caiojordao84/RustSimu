//! Que parte elétrica é de que peça que mede, no projeto todo e sem simular.

use super::link::{body_at, scope_of};
use super::{is_one, CONVERTER};
use crate::model::sensors::Measured;
use crate::model::{ProjectPage, SchematicItem, SimState};
use crate::sim::fluids::measured;
use crate::sim::solver::signals::{named, LinkFault};

/// Uma peça: a folha e o número dela.
pub type At = (usize, i32);

/// Porque é que uma parte elétrica não tem de quem ler.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unpaired {
    Missing,
    /// As peças que têm todas a mesma TAG.
    Ambiguous(Vec<At>),
    /// A que tem a TAG mede outra coisa.
    Unlike(At),
}

/// Uma parte elétrica e a peça de que ela lê.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pair {
    pub unit: At,
    pub body: Result<At, Unpaired>,
}

fn electric(item: &SchematicItem) -> bool {
    is_one(item) && item.tipo != CONVERTER
}

/// As partes elétricas do projeto, cada uma com a peça de que lê.
pub fn sensor_pairs(pages: &[ProjectPage]) -> Vec<Pair> {
    if !(pages.iter().flat_map(|p| &p.doc.items)).any(electric) {
        return Vec::new();
    }
    let still = SimState::default();
    let mut bodies: Vec<Measured> = Vec::new();
    let mut places: Vec<At> = Vec::new();
    for (page, sheet) in pages.iter().enumerate() {
        let found = measured(&sheet.doc.items, &still, &scope_of(&sheet.doc));
        places.extend(found.iter().map(|m| (page, m.item)));
        bodies.extend(found);
    }
    let mut out = Vec::new();
    for (page, sheet) in pages.iter().enumerate() {
        let scope = scope_of(&sheet.doc);
        for item in sheet.doc.items.iter().filter(|item| electric(item)) {
            let body = body_at(item, &scope, &bodies);
            out.push(Pair {
                unit: (page, item.id),
                body: body.map(|k| places[k]).map_err(|fault| match fault {
                    LinkFault::Missing(_) => Unpaired::Missing,
                    LinkFault::Ambiguous(all) => {
                        Unpaired::Ambiguous(all.into_iter().map(|k| places[k]).collect())
                    }
                    LinkFault::Unlike(k) | LinkFault::Taken(k) => Unpaired::Unlike(places[k]),
                }),
            });
        }
    }
    out
}

/// As partes elétricas que leem da peça `id` da folha `page`, com a TAG que têm. É a peça que mede
/// que dá o nome ao sensor: mudá-lo nela muda-o nestas.
pub fn followers(pages: &[ProjectPage], page: usize, id: i32) -> Vec<(At, String)> {
    let mine = |pair: &Pair| pair.body == Ok((page, id));
    let tag = |(page, id): At| {
        let item = pages[page].doc.items.iter().find(|item| item.id == id)?;
        Some(((page, id), item.tag.clone()))
    };
    let pairs = sensor_pairs(pages).into_iter().filter(mine);
    pairs.filter_map(|pair| tag(pair.unit)).collect()
}

/// Dá o nome `to` às partes elétricas de `units`, que têm lá a TAG de antes. Uma TAG escrita com o
/// âmbito continua a tê-lo.
pub fn follow(pages: &mut [ProjectPage], units: &[(At, String)], to: &str) {
    for ((page, id), before) in units {
        let items = pages.get_mut(*page).map(|page| &mut page.doc.items);
        if let Some(item) = items.and_then(|items| items.iter_mut().find(|item| item.id == *id)) {
            item.tag = named(before, to);
        }
    }
}
