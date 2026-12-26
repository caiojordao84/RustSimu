//! Montar o cálculo de ar e óleo a partir da folha.

use std::collections::HashMap;

use fluidos::contrato::NoFluido;
use fluidos::motor::{Dispositivo, MotorFluidos};

use super::air::AirPart;
use super::cylinders::match_cylinder;
use super::links::tag_upper;
use super::oil::oil_part;
use crate::model::network::NetworkGraph;
use crate::model::SchematicItem;
use crate::symbols::dictionary::global_concept_dictionary;
use crate::symbols::pneu::classe::{drawn_ports, fluidsim_class_of};
use crate::symbols::pneu::qet_hidraulico;
use crate::symbols::pneu::valvula;

/// O nó de cada via de um item, pelo nome da via.
pub(super) fn ports_of(
    network: &NetworkGraph,
    idx: usize,
    item: &SchematicItem,
) -> HashMap<String, u32> {
    let nodes = network.item_pin_nodes.get(&idx);
    pin_nodes_named(item, nodes.map_or(&[], Vec::as_slice))
}

fn pin_nodes_named(item: &SchematicItem, pin_nodes: &[usize]) -> HashMap<String, u32> {
    let drawn = drawn_ports(item);
    let mut map = HashMap::new();
    for (i, &n) in pin_nodes.iter().enumerate() {
        let nome = (drawn.get(i).cloned())
            .or_else(|| {
                item.pins
                    .get(i)
                    .map(|s| s.trim())
                    .filter(|s| !s.is_empty())
                    .map(|s| s.to_string())
            })
            .or_else(|| {
                fluidsim_class_of(item).and_then(|fc| {
                    global_concept_dictionary()
                        .get_by_fluidsim_class(&fc)
                        .and_then(|c| c.canonical_pins.get(i).cloned())
                })
            })
            .unwrap_or_else(|| (i + 1).to_string());
        map.insert(nome, n as u32);
    }
    map
}

/// Nó que não existe na folha, próprio de uma peça e de uma via.
pub(super) fn internal_node(id: u32, via: &str) -> u32 {
    let via = via.bytes().next().map_or(0, u32::from);
    u32::MAX.wrapping_sub(id.wrapping_mul(256).wrapping_add(via))
}

/// (Re)constrói o `MotorFluidos` a partir das peças de ar e de óleo da folha.
pub fn rebuild_motor(
    items: &[SchematicItem],
    network: &NetworkGraph,
    previous: &MotorFluidos,
) -> MotorFluidos {
    let mut m = MotorFluidos::novo();
    let mut cylinders: Vec<(i32, String)> = Vec::new();
    for (idx, item) in items.iter().enumerate() {
        let Some(class) = fluidsim_class_of(item) else {
            continue;
        };
        let own_class = qet_hidraulico::classe_propria(&class) || valvula::e_configuravel(&class);
        let simulated = global_concept_dictionary()
            .get_by_fluidsim_class(&class)
            .is_some_and(|c| c.simular || class == "152841");
        if !own_class && !simulated {
            continue;
        }
        let ports = ports_of(network, idx, item);
        for &no in ports.values() {
            m.garante_no(no);
        }
        for (a, b) in qet_hidraulico::unioes(&class) {
            if let (Some(&a), Some(&b)) = (ports.get(*a), ports.get(*b)) {
                m.tubos.push((a, b));
            }
        }
        if let Some(part) = oil_part(item, &class, &ports, previous) {
            m.oleo.push(part);
            continue;
        }
        let part = AirPart {
            item,
            class: &class,
            ports: &ports,
            previous,
        };
        part.add(&mut m, &mut cylinders);
    }
    link_limit_switches(items, &mut m);
    connect_tubes(items, network, &mut m);

    // Os temporizadores leem a pressão do passo anterior.
    let before: Vec<(u32, NoFluido)> = m.nos.keys().map(|&n| (n, previous.no(n))).collect();
    m.nos.extend(before);
    m.retida.clone_from(&previous.retida);

    m
}

/// Segunda passagem: fins de curso criados antes dos cilindros na 1ª ordem.
fn link_limit_switches(items: &[SchematicItem], m: &mut MotorFluidos) {
    let cyl_ids: Vec<(i32, String)> = items
        .iter()
        .filter_map(|it| {
            let c = fluidsim_class_of(it)?;
            if c == "PAL1" || c == "PAL2" {
                Some((it.id, tag_upper(it)))
            } else {
                None
            }
        })
        .collect();
    for d in &mut m.dispositivos {
        if let Dispositivo::FimDeCurso { id, cilindro, .. } = d {
            if *cilindro == 0 {
                if let Some(item) = items.iter().find(|it| it.id as u32 == *id) {
                    *cilindro = match_cylinder(&cyl_ids, &tag_upper(item))
                        .or_else(|| cyl_ids.first().map(|(i, _)| *i as u32))
                        .unwrap_or(0);
                }
            }
        }
    }
}

/// Os tubos: cada troço liga os nós que lhe ficam em cima.
fn connect_tubes(items: &[SchematicItem], network: &NetworkGraph, m: &mut MotorFluidos) {
    for &(widx, n1, n2) in &network.wire_nodes {
        if items.get(widx).map(|i| i.tipo == 4005).unwrap_or(false) {
            let (x1, y1) = network.all_points[n1];
            let (x2, y2) = network.all_points[n2];
            let mut on_seg: Vec<usize> = (0..network.num_nodes())
                .filter(|&u| {
                    let (px, py) = network.all_points[u];
                    crate::sim::graph::point_on_segment(px, py, x1, y1, x2, y2)
                })
                .collect();
            on_seg.sort_by_key(|&u| network.all_points[u]);
            for pair in on_seg.windows(2) {
                let u = pair[0] as u32;
                let v = pair[1] as u32;
                if u != v {
                    m.garante_no(u);
                    m.garante_no(v);
                    m.tubos.push((u, v));
                }
            }
        }
    }
}
