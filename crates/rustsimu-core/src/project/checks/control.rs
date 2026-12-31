//! Os blocos de controlo: uma malha sem atraso, um limitador sem faixa e a falta do zero da folha.

use std::collections::BTreeSet;

use super::sheet::Joined;
use super::{Kind, Report, Sheet};
use crate::model::SchematicItem;
use crate::sim::solver::has_zero;
use crate::symbols::control::{element, is_one, Element, Pins, Supply, COMPARATOR, PID, STATE};
use crate::symbols::params::control::{
    INPUT, MANUAL, MODE, PID as PID_GAINS, STATE as STATE_GAINS,
};
use crate::symbols::params::{choice, number};

/// Se a saída muda no mesmo instante em que a entrada muda.
fn is_immediate(item: &SchematicItem) -> bool {
    let any = |keys: &[&str]| {
        keys.iter()
            .any(|key| number(item, key).unwrap_or(0.0) != 0.0)
    };
    match item.tipo {
        PID => any(&[PID_GAINS[0], PID_GAINS[2]]),
        STATE => any(&STATE_GAINS),
        COMPARATOR => false,
        _ => !matches!(
            element(item.tipo),
            Some(Element::Integral | Element::Lag | Element::SecondOrder)
        ),
    }
}

/// Um bloco imediato: a folha, a peça e as redes das entradas e da saída.
struct Link<'a> {
    page: usize,
    item: &'a SchematicItem,
    inputs: Vec<usize>,
    out: usize,
}

pub(super) fn inspect(sheets: &[Sheet], mut nets: Joined, out: &mut Report) {
    let mut links = Vec::new();
    let mut grounded = Vec::new();
    for (page, sheet) in sheets.iter().enumerate() {
        for (index, item) in sheet.items.iter().enumerate() {
            let nodes = sheet.list.graph.item_pin_nodes.get(&index);
            let (Some(pins), Some(nodes)) = (Pins::of(item.tipo), nodes) else {
                continue;
            };
            if !is_one(item.tipo) || nodes.len() <= pins.out() {
                continue;
            }
            if pins.supply != Supply::Card {
                grounded.push((page, item));
            }
            if choice(item, MODE) == Some(MANUAL) && {
                let [low, high] = INPUT.map(|key| number(item, key));
                low == high
            } {
                let detail = out.lang.tr("As duas tensões de entrada são iguais");
                out.add(Kind::NoRange, page, item, detail.to_string());
            }
            if is_immediate(item) {
                let mut net = |pin: usize| nets.root(sheets, (page, nodes[pin]));
                links.push(Link {
                    page,
                    item,
                    inputs: (pins.first..pins.out()).map(&mut net).collect(),
                    out: net(pins.out()),
                });
            }
        }
    }
    loops(&links, out);
    let pages = out.pages;
    if !grounded.is_empty() && !pages.iter().any(|page| has_zero(&page.doc.items)) {
        let detail = out
            .lang
            .tr("Ligue o negativo da fonte a uma massa de referência");
        let detail = detail.to_string();
        // Um aviso chega: o que falta é o mesmo para todos.
        let (page, item) = grounded[0];
        out.add(Kind::NoZero, page, item, detail);
    }
}

/// Um aviso por malha, na primeira peça dela, com as outras.
fn loops(links: &[Link], out: &mut Report) {
    let next =
        |k: usize| (0..links.len()).filter(move |&j| links[j].inputs.contains(&links[k].out));
    // Onde se chega a partir de cada um.
    let reach = |from: usize| {
        let mut seen = BTreeSet::new();
        let mut queue: Vec<usize> = next(from).collect();
        while let Some(k) = queue.pop() {
            if seen.insert(k) {
                queue.extend(next(k));
            }
        }
        seen
    };
    let all: Vec<BTreeSet<usize>> = (0..links.len()).map(reach).collect();
    let mut told: BTreeSet<usize> = BTreeSet::new();
    for k in 0..links.len() {
        if !all[k].contains(&k) || told.contains(&k) {
            continue;
        }
        let mates: Vec<usize> = (all[k].iter().copied())
            .filter(|&j| all[j].contains(&k))
            .collect();
        told.extend(&mates);
        let tags: Vec<&str> = mates.iter().map(|&j| links[j].item.tag.trim()).collect();
        let detail = out
            .lang
            .format("Junte um atraso à malha: {}", &[&tags.join(", ")]);
        out.add(Kind::NoDelay, links[k].page, links[k].item, detail);
    }
}
