//! O índice do projeto: cada aparelho com os contactos dele e as réguas de bornes.

use std::cmp::Ordering;
use std::collections::{BTreeMap, HashSet, VecDeque};

use super::grid::format_grid_ref_doc;
use super::{
    ApparatusXrefGroup, ProjectXrefDirectory, TerminalEntry, TerminalStrip, TerminalStripKind,
    XrefItemSummary,
};
use crate::model::{ProjectPage, SchematicDocument, SchematicItem};
use crate::sim::graph::build_network_graph;
use crate::symbols::{classify_item_role, ApparatusRole};

/// Obtém o nome amigável do símbolo a partir de seu tipo CADe ou slug canônico QET.
pub fn resolve_symbol_name(item: &SchematicItem) -> String {
    if let Some(sym) = crate::symbols::symbol_of(item) {
        sym.name.to_string()
    } else if let Some(qet_id) = item.symbol_id_or_slug() {
        if let Some(dict) = crate::symbols::canonical::global_dictionary() {
            if let Some(el) = dict.get(qet_id) {
                return el.name_pt.clone();
            }
        }
        "Símbolo externo".to_string()
    } else if item.is_wire() {
        "Cabo Condutor".to_string()
    } else if item.is_junction() {
        "Junção".to_string()
    } else {
        "Dispositivo".to_string()
    }
}

/// Calcula os componentes conexos (redes equipotenciais) do grafo base de condutores.
pub fn compute_connected_components(graph: &crate::model::network::NetworkGraph) -> Vec<usize> {
    let num_nodes = graph.num_nodes();
    let mut comp_ids = vec![usize::MAX; num_nodes];
    let mut current_comp = 0;

    for i in 0..num_nodes {
        if comp_ids[i] == usize::MAX {
            let mut queue = VecDeque::new();
            queue.push_back(i);
            comp_ids[i] = current_comp;
            while let Some(u) = queue.pop_front() {
                for &v in &graph.base_adj[u] {
                    if comp_ids[v] == usize::MAX {
                        comp_ids[v] = current_comp;
                        queue.push_back(v);
                    }
                }
            }
            current_comp += 1;
        }
    }
    comp_ids
}

/// Identifica conexões imediatas ligadas a um elemento de borne em uma folha.
pub fn find_immediate_terminal_connections(
    item: &SchematicItem,
    doc: &SchematicDocument,
) -> Vec<String> {
    let graph = build_network_graph(&doc.items, 0);
    let item_idx = match doc.items.iter().position(|i| i.id == item.id) {
        Some(idx) => idx,
        None => return Vec::new(),
    };
    let pin_nodes = match graph.item_pin_nodes.get(&item_idx) {
        Some(pn) if !pn.is_empty() => pn,
        _ => return Vec::new(),
    };

    let comp_ids = compute_connected_components(&graph);
    let mut targets = Vec::new();

    for &node_u in pin_nodes {
        if node_u >= comp_ids.len() {
            continue;
        }
        let net_id = comp_ids[node_u];

        for (other_idx, other_pins) in &graph.item_pin_nodes {
            if *other_idx == item_idx {
                continue;
            }
            let other_item = &doc.items[*other_idx];
            if other_item.is_wire() || other_item.is_junction() {
                continue;
            }

            for (p_sub_idx, &other_node) in other_pins.iter().enumerate() {
                if other_node < comp_ids.len() && comp_ids[other_node] == net_id {
                    let pin_lbl = other_item
                        .pins
                        .get(p_sub_idx)
                        .filter(|s| !s.is_empty())
                        .cloned()
                        .unwrap_or_else(|| format!("{}", p_sub_idx + 1));
                    let sym_name = resolve_symbol_name(other_item);
                    targets.push(format!("{} : {} ({})", other_item.tag, pin_lbl, sym_name));
                }
            }
        }
    }
    targets.sort();
    targets.dedup();
    targets
}

/// Uma peça do projeto e a folha em que está.
struct Found<'a> {
    page: usize,
    page_name: &'a str,
    item: &'a SchematicItem,
    doc: &'a SchematicDocument,
}

impl Found<'_> {
    fn grid_ref(&self) -> String {
        let (x, y) = (self.item.x1 as f32, self.item.y1 as f32);
        format_grid_ref_doc(self.page, x, y, self.doc)
    }

    fn is_terminal(&self) -> bool {
        let tag = self.item.tag.trim().to_uppercase();
        classify_item_role(self.item) == ApparatusRole::Terminal
            || ((tag.starts_with("-X") || tag.starts_with('X'))
                && !(3000..=3009).contains(&self.item.tipo))
    }

    fn summary(&self) -> XrefItemSummary {
        let item = self.item;
        XrefItemSummary {
            id: item.id,
            page_index: self.page,
            page_name: self.page_name.to_string(),
            grid_ref: self.grid_ref(),
            pos: (item.x1, item.y1),
            tipo: item.tipo,
            symbol_name: resolve_symbol_name(item),
            tag: item.tag.trim().to_string(),
            role: classify_item_role(item),
            pins: (item.pins.iter())
                .filter(|p| !p.trim().is_empty())
                .cloned()
                .collect(),
            is_active: self.doc.sim_active(item.id),
        }
    }

    fn terminal(&self) -> TerminalEntry {
        let item = self.item;
        let first_pin = item.pins.first().filter(|s| !s.trim().is_empty());
        let terminal_number = first_pin.map_or_else(|| item.value.trim(), |pin| pin.as_str());
        TerminalEntry {
            item_id: item.id,
            page_index: self.page,
            page_name: self.page_name.to_string(),
            grid_ref: self.grid_ref(),
            pos: (item.x1, item.y1),
            terminal_number: terminal_number.to_string(),
            numeric_seq: terminal_number.parse().ok(),
            is_duplicate: false,
            connected_targets: find_immediate_terminal_connections(item, self.doc),
        }
    }
}

/// Coleta o diretório completo de referências cruzadas e réguas de bornes do projeto inter-folhas.
pub fn collect_project_xrefs(
    pages: &[ProjectPage],
    active_page_index: usize,
    active_doc: &SchematicDocument,
) -> ProjectXrefDirectory {
    // A folha à vista pode ter alterações que ainda não estão em `pages`.
    let mut sheets: Vec<(&str, &SchematicDocument)> = (pages.iter().enumerate())
        .map(|(i, page)| {
            let shown = i == active_page_index;
            (&*page.name, if shown { active_doc } else { &page.doc })
        })
        .collect();
    if sheets.is_empty() {
        sheets.push(("Folha 1", active_doc));
    }
    let mut by_tag: BTreeMap<&str, Vec<XrefItemSummary>> = BTreeMap::new();
    let mut strips: BTreeMap<&str, Vec<TerminalEntry>> = BTreeMap::new();
    for (page, &(page_name, doc)) in sheets.iter().enumerate() {
        for item in &doc.items {
            if item.is_wire() || item.is_junction() {
                continue;
            }
            let found = Found {
                page,
                page_name,
                item,
                doc,
            };
            let tag = item.tag.trim();
            if !tag.is_empty() {
                by_tag.entry(tag).or_default().push(found.summary());
            }
            if found.is_terminal() {
                let strip = if tag.is_empty() { "-X1" } else { tag };
                strips.entry(strip).or_default().push(found.terminal());
            }
        }
    }
    ProjectXrefDirectory {
        total_pages: sheets.len(),
        total_tags: by_tag.len(),
        total_terminals: strips.values().map(Vec::len).sum(),
        groups: (by_tag.into_iter())
            .map(|(tag, items)| apparatus(tag, items))
            .collect(),
        terminal_strips: (strips.into_iter())
            .map(|(tag, terminals)| terminal_strip(tag, terminals))
            .collect(),
    }
}

/// Um aparelho: a peça principal, os contactos dela e o que mais tenha a mesma TAG.
fn apparatus(tag: &str, items: Vec<XrefItemSummary>) -> ApparatusXrefGroup {
    let mut primaries = Vec::new();
    let mut contacts = Vec::new();
    let mut other_instances = Vec::new();
    for item in items {
        if item.role.is_independent_apparatus() && item.role != ApparatusRole::Terminal {
            primaries.push(item);
        } else if item.role.is_subordinate_contact() {
            contacts.push(item);
        } else {
            other_instances.push(item);
        }
    }
    ApparatusXrefGroup {
        tag: tag.to_string(),
        has_duplicate_primary: primaries.len() > 1,
        is_orphan_contact: primaries.is_empty() && !contacts.is_empty(),
        primary: primaries.into_iter().next(),
        contacts,
        other_instances,
    }
}

/// Uma régua de bornes (IEC 81346)
fn terminal_strip(tag: &str, mut terminals: Vec<TerminalEntry>) -> TerminalStrip {
    // Ordena por número sequencial ou folha/posição espacial
    terminals.sort_by(|a, b| match (a.numeric_seq, b.numeric_seq) {
        (Some(n1), Some(n2)) => n1.cmp(&n2),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => (a.page_index, a.pos.1, a.pos.0).cmp(&(b.page_index, b.pos.1, b.pos.0)),
    });
    // Detecção de duplicatas de número de borne na mesma régua
    let mut seen: HashSet<String> = HashSet::new();
    for t in &mut terminals {
        t.is_duplicate = !t.terminal_number.is_empty() && !seen.insert(t.terminal_number.clone());
    }
    TerminalStrip {
        strip_tag: tag.to_string(),
        kind: TerminalStripKind::from_tag(tag),
        has_duplicates: terminals.iter().any(|t| t.is_duplicate),
        terminals,
    }
}
