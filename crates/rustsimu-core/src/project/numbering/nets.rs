//! Os fios que são o mesmo ponto elétrico.

use std::collections::{HashMap, HashSet};

use super::names::pick;
use crate::model::{ProjectPage, SchematicItem};
use crate::project::wires::{self, Conductor, Netlist};

/// Um troço com menos do que isto (três quadrados da folha) não leva o número escrito, se
/// outro do mesmo potencial o levar.
pub(super) const LONG: i32 = 18;
pub(super) type Items<'a> = &'a [SchematicItem];

/// Os potenciais de um projeto, pela ordem em que se numeram: folha a folha, da esquerda para
/// a direita e de cima para baixo, com os polos de um aparelho seguidos (1, 2, 3 à saída do
/// disjuntor e 4, 5, 6 à saída do contactor).
pub struct Nets {
    pub(super) nets: Vec<Net>,
    pub(super) of: HashMap<(usize, i32), usize>,
}

pub(super) struct Net {
    /// Folha e índice de cada troço.
    pub(super) wires: Vec<(usize, usize)>,
    /// A linha da alimentação a que está ligado sem passar por nenhum aparelho.
    pub(super) line: Option<Conductor>,
}

impl Nets {
    pub fn of(pages: &[ProjectPage]) -> Self {
        Self::find(&slices(pages))
    }

    pub(super) fn find(pages: &[Items]) -> Self {
        let lists: Vec<Netlist> = pages.iter().map(|items| wires::netlist(items)).collect();
        let mut start = Vec::with_capacity(lists.len());
        let mut count = 0;
        for list in &lists {
            start.push(count);
            count += list.net.len();
        }
        let mut parent: Vec<usize> = (0..count).collect();

        // O que liga as folhas: referências com a mesma TAG e as linhas da alimentação.
        let mut references: HashMap<String, usize> = HashMap::new();
        let mut supplies: HashMap<Conductor, usize> = HashMap::new();
        for (p, list) in lists.iter().enumerate() {
            for item in pages[p].iter().filter(|i| matches!(i.tipo, 4013 | 4014)) {
                let tag = item.tag.trim().to_uppercase();
                if let (false, Some(node)) = (tag.is_empty(), list.graph.node_at(item.x1, item.y1))
                {
                    let node = start[p] + list.net[node];
                    let first = *references.entry(tag).or_insert(node);
                    wires::union(&mut parent, first, node);
                }
            }
            for &(node, line) in &list.seeds {
                let node = start[p] + list.net[node];
                let first = *supplies.entry(line).or_insert(node);
                wires::union(&mut parent, first, node);
            }
        }

        let mut lines: HashMap<usize, Option<Conductor>> = HashMap::new();
        for (line, node) in supplies {
            let root = wires::find(&mut parent, node);
            // Duas linhas juntas são um curto: não é nenhuma delas.
            lines
                .entry(root)
                .and_modify(|l| *l = None)
                .or_insert(Some(line));
        }
        let mut found: HashMap<usize, Vec<(usize, usize)>> = HashMap::new();
        let mut first: HashMap<usize, (usize, i32, i32)> = HashMap::new();
        // De cada lado de um aparelho com vários polos, os potenciais que lá chegam.
        let mut sides: Vec<Vec<usize>> = Vec::new();
        for (p, list) in lists.iter().enumerate() {
            let mut root = |node: usize| wires::find(&mut parent, start[p] + list.net[node]);
            for &(k, node, _) in &list.graph.wire_nodes {
                let w = &pages[p][k];
                if !w.is_conductor() {
                    continue;
                }
                let root = root(node);
                found.entry(root).or_default().push((p, k));
                let at = (p, w.x1, w.y1).min((p, w.x2, w.y2));
                let seen = first.entry(root).or_insert(at);
                *seen = at.min(*seen);
            }
            for poles in list.passes.chunk_by(|a, b| a.0 == b.0) {
                if poles.len() > 1 {
                    sides.push(poles.iter().map(|p| root(p.1)).collect());
                    sides.push(poles.iter().map(|p| root(p.2)).collect());
                }
            }
        }
        let mut beside: HashMap<usize, Vec<usize>> = HashMap::new();
        for (s, side) in sides.iter().enumerate() {
            for &root in side {
                beside.entry(root).or_default().push(s);
            }
        }

        let mut roots: Vec<usize> = first.keys().copied().collect();
        roots.sort_by_key(|r| first[r]);
        let mut done = HashSet::new();
        let mut order = Vec::with_capacity(roots.len());
        for root in roots {
            if done.contains(&root) {
                continue;
            }
            let near = beside.get(&root).into_iter().flatten();
            let mut together: Vec<usize> = near.flat_map(|&s| sides[s].iter().copied()).collect();
            together.push(root);
            together.retain(|r| first.contains_key(r));
            together.sort_by_key(|r| first[r]);
            order.extend(together.into_iter().filter(|r| done.insert(*r)));
        }

        let mut out = Self {
            nets: Vec::with_capacity(order.len()),
            of: HashMap::new(),
        };
        for root in order {
            let wires = found.remove(&root).unwrap_or_default();
            for &(p, k) in &wires {
                out.of.insert((p, pages[p][k].id), out.nets.len());
            }
            let line = lines.get(&root).copied().flatten();
            out.nets.push(Net { wires, line });
        }
        out
    }

    /// Quantos potenciais têm fios.
    pub fn len(&self) -> usize {
        self.nets.len()
    }

    pub fn is_empty(&self) -> bool {
        self.nets.is_empty()
    }

    /// O número do potencial do fio `id` da folha `page`; vazio se não tem.
    pub fn number(&self, pages: &[ProjectPage], page: usize, id: i32) -> String {
        let net = self.of.get(&(page, id)).map(|&n| &self.nets[n]);
        net.and_then(|net| pick(&tags(&slices(pages), net)))
            .unwrap_or_default()
    }
}

pub(super) fn slices(pages: &[ProjectPage]) -> Vec<Items<'_>> {
    pages.iter().map(|p| &p.doc.items[..]).collect()
}

/// Os números diferentes escritos nos troços de um potencial.
pub(super) fn tags(pages: &[Items], net: &Net) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for &(p, k) in &net.wires {
        let tag = pages[p][k].tag.trim();
        if !tag.is_empty() && !out.iter().any(|t| t.eq_ignore_ascii_case(tag)) {
            out.push(tag.to_string());
        }
    }
    out
}

impl Net {
    /// Os seus troços na folha `page`.
    pub(super) fn on(&self, page: usize) -> HashSet<usize> {
        (self.wires.iter())
            .filter(|w| w.0 == page)
            .map(|w| w.1)
            .collect()
    }
}
