//! A que está ligada uma peça, borne a borne.

use super::directory::{collect_project_xrefs, compute_connected_components, resolve_symbol_name};
use super::grid::format_grid_ref_doc;
use super::{
    ConnectedTarget, ElectricalConnectionType, ElementXrefContext, PinConnectionSummary,
    XrefItemSummary,
};
use crate::model::{ProjectPage, SchematicDocument};
use crate::sim::graph::build_network_graph;
use crate::symbols::classify_item_role;

/// Analisa o contexto de referência cruzada e conexões elétricas de um elemento selecionado.
pub fn analyze_element_xref(
    item_id: i32,
    pages: &[ProjectPage],
    active_page_index: usize,
    active_doc: &SchematicDocument,
) -> Option<ElementXrefContext> {
    let directory = collect_project_xrefs(pages, active_page_index, active_doc);
    let sel_item = active_doc.items.iter().find(|i| i.id == item_id)?;

    let grid_ref = format_grid_ref_doc(
        active_page_index,
        sel_item.x1 as f32,
        sel_item.y1 as f32,
        active_doc,
    );
    let symbol_name = resolve_symbol_name(sel_item);
    let role = classify_item_role(sel_item);
    let pins: Vec<String> = sel_item
        .pins
        .iter()
        .filter(|s| !s.trim().is_empty())
        .cloned()
        .collect();

    let page_name = pages
        .get(active_page_index)
        .map(|p| p.name.clone())
        .unwrap_or_else(|| format!("Folha {}", active_page_index + 1));

    let selected_summary = XrefItemSummary {
        id: sel_item.id,
        page_index: active_page_index,
        page_name,
        grid_ref,
        pos: (sel_item.x1, sel_item.y1),
        tipo: sel_item.tipo,
        symbol_name,
        tag: sel_item.tag.trim().to_string(),
        role,
        pins,
        is_active: active_doc.sim_active(sel_item.id),
    };

    // 1. Procura grupo correspondente à tag do item selecionado
    let mut parent_apparatus = None;
    let mut sibling_contacts = Vec::new();

    if let Some(group) = directory
        .groups
        .iter()
        .find(|g| g.tag.eq_ignore_ascii_case(sel_item.tag.trim()))
    {
        if role.is_subordinate_contact() {
            parent_apparatus = group.primary.clone();
            for c in &group.contacts {
                if c.id != item_id || c.page_index != active_page_index {
                    sibling_contacts.push(c.clone());
                }
            }
        } else {
            for c in &group.contacts {
                sibling_contacts.push(c.clone());
            }
        }
    }

    // 2. Analisa ligações elétricas dos bornes (Série e Paralelo) na folha ativa
    let pin_connections = analyze_pin_connections(item_id, active_doc, active_page_index);

    // 3. Se for borne de régua, localiza a régua correspondente
    let terminal_strip = directory
        .terminal_strips
        .iter()
        .find(|s| s.strip_tag.eq_ignore_ascii_case(sel_item.tag.trim()))
        .cloned();

    Some(ElementXrefContext {
        selected_item: selected_summary,
        parent_apparatus,
        sibling_contacts,
        pin_connections,
        terminal_strip,
    })
}

/// Analisa as ligações elétricas (Série e Paralelo) de cada borne do elemento especificado.
pub fn analyze_pin_connections(
    item_id: i32,
    doc: &SchematicDocument,
    page_index: usize,
) -> Vec<PinConnectionSummary> {
    let graph = build_network_graph(&doc.items, 0);
    let sel_idx = match doc.items.iter().position(|i| i.id == item_id) {
        Some(idx) => idx,
        None => return Vec::new(),
    };
    let sel_item = &doc.items[sel_idx];
    let sel_pins = match graph.item_pin_nodes.get(&sel_idx) {
        Some(p) => p.clone(),
        None => return Vec::new(),
    };

    let comp_ids = compute_connected_components(&graph);

    let mut summaries = Vec::new();

    for (p_idx, &node_u) in sel_pins.iter().enumerate() {
        let pin_label = sel_item
            .pins
            .get(p_idx)
            .filter(|s| !s.is_empty())
            .cloned()
            .unwrap_or_else(|| format!("{}", p_idx + 1));
        if node_u >= comp_ids.len() {
            summaries.push(PinConnectionSummary {
                pin_index: p_idx,
                pin_label,
                is_connected: false,
                targets: Vec::new(),
            });
            continue;
        }

        let net_u = comp_ids[node_u];
        let has_wire = !graph.base_adj[node_u].is_empty();
        let mut targets = Vec::new();

        // Encontra outros pinos conectados a net_u, pela ordem da folha: o mapa dos bornes não tem
        // ordem, e a lista mudava de cada vez que se abria.
        for (other_idx, other_item) in doc.items.iter().enumerate() {
            let Some(other_pins) = graph.item_pin_nodes.get(&other_idx) else {
                continue;
            };
            if other_idx == sel_idx {
                continue;
            }
            if other_item.is_wire() || other_item.is_junction() {
                continue;
            }

            for (q_idx, &other_node) in other_pins.iter().enumerate() {
                if other_node < comp_ids.len() && comp_ids[other_node] == net_u {
                    // Verifica se other_item compartilha outro par de pinos com sel_item (Paralelo)
                    let is_parallel = sel_pins.iter().enumerate().any(|(p_alt, &node_alt)| {
                        if p_alt == p_idx || node_alt >= comp_ids.len() {
                            return false;
                        }
                        let net_alt = comp_ids[node_alt];
                        other_pins
                            .iter()
                            .enumerate()
                            .any(|(q_alt, &node_other_alt)| {
                                q_alt != q_idx
                                    && node_other_alt < comp_ids.len()
                                    && comp_ids[node_other_alt] == net_alt
                            })
                    });

                    let conn_type = if is_parallel {
                        ElectricalConnectionType::Parallel
                    } else if (sel_item.tipo >= 1000 || other_item.tipo >= 1000)
                        && (has_wire || node_u == other_node)
                    {
                        ElectricalConnectionType::Series
                    } else {
                        ElectricalConnectionType::Direct
                    };

                    let target_pin_label = other_item
                        .pins
                        .get(q_idx)
                        .filter(|s| !s.is_empty())
                        .cloned()
                        .unwrap_or_else(|| format!("{}", q_idx + 1));
                    let target_grid = format_grid_ref_doc(
                        page_index,
                        other_item.x1 as f32,
                        other_item.y1 as f32,
                        doc,
                    );
                    let sym_name = resolve_symbol_name(other_item);

                    targets.push(ConnectedTarget {
                        item_id: other_item.id,
                        tag: other_item.tag.clone(),
                        pin_label: target_pin_label,
                        symbol_name: sym_name,
                        grid_ref: target_grid,
                        conn_type,
                    });
                }
            }
        }

        let is_connected = has_wire || !targets.is_empty();
        summaries.push(PinConnectionSummary {
            pin_index: p_idx,
            pin_label,
            is_connected,
            targets,
        });
    }

    summaries
}
