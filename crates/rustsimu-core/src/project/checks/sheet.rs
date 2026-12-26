//! Uma folha vista pela verificação: as peças, os bornes e o que se liga a cada um.

use std::collections::{BTreeSet, HashMap};

use super::layout::{layout, Layout};
use super::{is_part, is_reference};
use crate::model::SchematicItem;
use crate::project::wires::{self, pin_name, Conductor, Netlist};
use crate::symbols::{classify_item_role, ApparatusRole};

/// Uma folha com as suas redes.
pub(super) struct Sheet<'a> {
    pub(super) items: &'a [SchematicItem],
    pub(super) list: Netlist,
    /// Quantas peças têm um borne em cada nó.
    pub(super) pins: Vec<usize>,
    /// Nós com uma referência a outra folha ou uma mangueira.
    pub(super) leaves: BTreeSet<usize>,
    pub(super) parts: Vec<Part>,
}

/// Uma peça com bornes.
pub(super) struct Part {
    /// Índice em `items`.
    pub(super) index: usize,
    pub(super) nodes: Vec<usize>,
    pub(super) names: Vec<String>,
    /// Que bornes estão ligados a alguma coisa.
    pub(super) linked: Vec<bool>,
    pub(super) role: ApparatusRole,
    pub(super) layout: Layout,
}

impl<'a> Sheet<'a> {
    pub(super) fn of(items: &'a [SchematicItem]) -> Self {
        let list = wires::netlist(items);
        let mut pins = vec![0; list.graph.num_nodes()];
        for nodes in list.graph.item_pin_nodes.values() {
            for node in nodes.iter().collect::<BTreeSet<_>>() {
                pins[*node] += 1;
            }
        }
        let leaves = (items.iter())
            .filter(|i| is_reference(i) || i.is_hose_port())
            .filter_map(|i| list.graph.node_at(i.x1, i.y1))
            .collect();
        let mut sheet = Self {
            items,
            list,
            pins,
            leaves,
            parts: Vec::new(),
        };
        sheet.parts = (0..items.len()).filter_map(|i| sheet.part(i)).collect();
        sheet
    }

    pub(super) fn part(&self, index: usize) -> Option<Part> {
        let item = &self.items[index];
        let nodes = self.list.graph.item_pin_nodes.get(&index)?;
        if !is_part(item) || nodes.is_empty() {
            return None;
        }
        let role = classify_item_role(item);
        let names: Vec<String> = (0..nodes.len()).map(|p| pin_name(item, p)).collect();
        Some(Part {
            index,
            nodes: nodes.clone(),
            linked: nodes.iter().map(|&n| self.is_linked(n)).collect(),
            layout: layout(item, role, &names),
            role,
            names,
        })
    }

    /// Os nós vizinhos, sem repetir os de fios sobrepostos.
    pub(super) fn around(&self, node: usize) -> BTreeSet<usize> {
        self.list.graph.base_adj[node].iter().copied().collect()
    }

    /// Um borne neste nó está ligado a um fio, a outra peça ou a uma referência.
    fn is_linked(&self, node: usize) -> bool {
        self.pins[node] > 1
            || self.leaves.contains(&node)
            || !self.list.graph.base_adj[node].is_empty()
    }
}

/// As linhas que uma alimentação dá: o nó e a linha. Uma fonte só dá as da saída.
pub(super) fn supplied(sheet: &Sheet, index: usize) -> Vec<(usize, Conductor)> {
    let item = &sheet.items[index];
    if !wires::is_supply(item.tipo) {
        return Vec::new();
    }
    let nodes = sheet.list.graph.item_pin_nodes.get(&index);
    (nodes.into_iter().flatten().enumerate())
        .filter_map(|(pin, &node)| Some((node, Conductor::from_supply_pin(&pin_name(item, pin))?)))
        .filter(|(_, line)| {
            item.tipo != 3014 || matches!(line, Conductor::DcPos | Conductor::DcNeg)
        })
        .collect()
}

/// As redes de todas as folhas, unidas pelas referências com o mesmo nome.
#[derive(Clone)]
pub(super) struct Joined {
    pub(super) start: Vec<usize>,
    pub(super) parent: Vec<usize>,
}

impl Joined {
    pub(super) fn of(sheets: &[Sheet]) -> Self {
        let mut start = Vec::with_capacity(sheets.len());
        let mut count = 0;
        for sheet in sheets {
            start.push(count);
            count += sheet.list.net.len();
        }
        let mut out = Self {
            start,
            parent: (0..count).collect(),
        };
        let mut names: HashMap<String, (usize, usize)> = HashMap::new();
        for (s, sheet) in sheets.iter().enumerate() {
            for item in sheet.items.iter().filter(|i| is_reference(i)) {
                let tag = item.tag.trim().to_uppercase();
                let node = sheet.list.graph.node_at(item.x1, item.y1);
                if let (false, Some(node)) = (tag.is_empty(), node) {
                    let first = *names.entry(tag).or_insert((s, node));
                    out.join(sheets, first, (s, node));
                }
            }
        }
        out
    }

    /// A rede de um nó de uma folha.
    pub(super) fn root(&mut self, sheets: &[Sheet], (s, node): (usize, usize)) -> usize {
        wires::find(&mut self.parent, self.start[s] + sheets[s].list.net[node])
    }

    pub(super) fn join(&mut self, sheets: &[Sheet], a: (usize, usize), b: (usize, usize)) {
        let (a, b) = (self.root(sheets, a), self.root(sheets, b));
        wires::union(&mut self.parent, a, b);
    }
}
