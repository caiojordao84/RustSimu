//! Montar o cálculo de ar e óleo a partir da folha.

use crate::base::tables::HashMap;

use fluidos::contrato::NoFluido;
use fluidos::motor::MotorFluidos;

use super::air::AirPart;
use super::meters::only_reads;
use super::native;
use super::oil::oil_part;
use super::oil_meters;
use super::oil_supply::OilPart;
use crate::model::network::NetworkGraph;
use crate::model::SchematicItem;
use crate::sim::graph::build_network_graph;
use crate::symbols::dictionary::{global_concept_dictionary, SimulationDomain};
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
    let mut map = HashMap::default();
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
    // Chega para distinguir os nomes que as vias têm, de `1` a `12.2`.
    let via = via
        .bytes()
        .fold(0u32, |n, b| (n * 31 + u32::from(b)) % 4096);
    u32::MAX.wrapping_sub(id.wrapping_mul(4096).wrapping_add(via))
}

/// (Re)constrói o `MotorFluidos` a partir das peças de ar e de óleo da folha.
pub fn rebuild_motor(
    items: &[SchematicItem],
    network: &NetworkGraph,
    previous: &MotorFluidos,
) -> MotorFluidos {
    let mut m = MotorFluidos::novo();
    for (idx, item) in items.iter().enumerate() {
        if native::is_native(item) {
            native::add((idx, item), items, network, previous, &mut m);
            continue;
        }
        let Some(class) = fluidsim_class_of(item) else {
            continue;
        };
        let own_class = qet_hidraulico::classe_propria(&class) || valvula::e_configuravel(&class);
        let simulated = global_concept_dictionary()
            .get_by_fluidsim_class(&class)
            .is_some_and(|c| c.simular);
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
        let supply = OilPart {
            item,
            class: &class,
            ports: &ports,
            previous,
        };
        if supply.add(&mut m) {
            continue;
        }
        if let Some(part) = oil_part(item, &class, &ports) {
            m.oleo.push(part);
            continue;
        }
        let part = AirPart {
            item,
            class: &class,
            ports: &ports,
            previous,
        };
        part.add(&mut m);
    }
    connect_tubes(items, network, &mut m);

    // Os temporizadores leem a pressão do passo anterior.
    let before: Vec<(u32, NoFluido)> = m.nos.keys().map(|&n| (n, previous.no(n))).collect();
    m.nos.extend(before);
    m.pressoes_oleo.clone_from(&previous.pressoes_oleo);
    m.temperaturas_oleo.clone_from(&previous.temperaturas_oleo);
    m.pressoes.clone_from(&previous.pressoes);
    m.posicoes.clone_from(&previous.posicoes);
    m.velocidades.clone_from(&previous.velocidades);
    m.voltas_dadas.clone_from(&previous.voltas_dadas);
    m.a_trabalhar.clone_from(&previous.a_trabalhar);
    m.condensado.clone_from(&previous.condensado);
    m.ar.clone_from(&previous.ar);

    m
}

/// Se a peça faz alguma coisa na simulação: entra no cálculo ou mostra o que nele acontece.
/// Pergunta-se ao próprio cálculo, para uma peça por fazer nunca passar por feita.
pub fn takes_part(item: &SchematicItem) -> bool {
    use crate::symbols::pneu::hidraulica;
    let Some(class) = fluidsim_class_of(item) else {
        return false;
    };
    // Só leem. A régua dos contactos fica nos vínculos do cilindro a que pertence.
    let reads = |class: &str| {
        matches!(class, "R_SCHALT" | hidraulica::MANOMETRO)
            || only_reads(class)
            || oil_meters::only_reads(class)
    };
    let concept = global_concept_dictionary().get_by_fluidsim_class(&class);
    if concept.is_some_and(|c| c.domain == SimulationDomain::ElectricCommand) {
        return concept.is_some_and(|c| c.cade_tipo.is_some());
    }
    let items = std::slice::from_ref(item);
    reads(&class)
        || !rebuild_motor(items, &build_network_graph(items, 0), &MotorFluidos::novo()).sem_pecas()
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
