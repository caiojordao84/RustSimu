//! Disparos: curto-circuito, sobrecarga, fuga à terra e sobretensão.

use crate::base::tables::{HashMap, HashSet};

use super::kinds::{is_circuit_breaker, is_contactor_breaker, is_fuse};
use super::set_contactor_trip;
use crate::model::{Potential, SchematicDocument, SchematicItem, SimState};
use crate::sim::solver::mains::earth_pin;
use crate::symbols::config::{blown_poles, fused_poles, is_fuse_switch};
use crate::symbols::params::{has_fault, lamps::LEAK};

/// Retorna os pares de índices de pinos correspondentes aos polos de condução de disjuntores e fusíveis.
pub fn protective_device_poles(tipo: i32) -> &'static [(usize, usize)] {
    match tipo {
        // Unipolar 1P: pino 0 (entrada) - pino 1 (saída)
        5000 | 5005 | 6000 | 6010 => &[(0, 1)],
        // Bipolar 2P / I+N: polos 1-2 e 3-4 / N-N (pinos 0-2 e 1-3)
        5001 | 5002 | 5006 | 5007 | 6001 | 6002 | 6005 | 6008 | 6011 | 9044 => &[(0, 2), (1, 3)],
        // Tripolar 3P: polos 1-2, 3-4, 5-6 (pinos 0-3, 1-4, 2-5)
        2008 | 5003 | 5008 | 6003 | 6009 => &[(0, 3), (1, 4), (2, 5)],
        // Tetrapolar 4P / IIIN: N-N e 1-2, 3-4, 5-6 (pinos 0-4, 1-5, 2-6, 3-7)
        5004 | 5009 | 6004 | 6006 | 6012 | 9045 => &[(0, 4), (1, 5), (2, 6), (3, 7)],
        _ => &[],
    }
}

/// Dispara proteção contra sobretensão `IGA + POP` (`9044`/`9045`), abrindo polos e sinalizando falha.
pub fn trigger_pop_overvoltage_state(
    items: &[SchematicItem],
    sim: &mut SimState,
    item_id: i32,
) -> bool {
    let Some(item) = items.iter().find(|i| i.id == item_id) else {
        return false;
    };
    if !matches!(item.tipo, 9044 | 9045) {
        return false;
    }
    let st = sim.get(item.id);
    if !st.manual_latched {
        return false;
    }
    let tag = item.tag.trim().to_uppercase();
    {
        let s = sim.get_mut(item.id);
        s.manual_latched = false;
        s.fault = true;
        s.active = false;
    }
    if !tag.is_empty() {
        for other in items {
            if matches!(other.tipo, 9044 | 9045) && other.tag.trim().eq_ignore_ascii_case(&tag) {
                let s = sim.get_mut(other.id);
                s.manual_latched = false;
                s.fault = true;
                s.active = false;
            }
        }
    }
    true
}

pub fn trigger_pop_overvoltage(doc: &mut SchematicDocument, item_id: i32) -> bool {
    trigger_pop_overvoltage_state(&doc.items, &mut doc.sim, item_id)
}

/// Aciona o botão físico de teste `T` de um Diferencial Residual (DR `6005`/`6006`),
/// provocando o desarme imediato por falha se o dispositivo estiver fechado.
pub fn trigger_rcd_test_state(items: &[SchematicItem], sim: &mut SimState, rcd_id: i32) -> bool {
    let Some(item) = items.iter().find(|i| i.id == rcd_id) else {
        return false;
    };
    if !matches!(item.tipo, 6005 | 6006) {
        return false;
    }
    let st = sim.get(item.id);
    if !st.manual_latched {
        return false;
    }
    let tag = item.tag.trim().to_uppercase();
    {
        let s = sim.get_mut(item.id);
        s.manual_latched = false;
        s.fault = true;
        s.active = false;
    }
    if !tag.is_empty() {
        for other in items {
            if matches!(other.tipo, 6005 | 6006) && other.tag.trim().eq_ignore_ascii_case(&tag) {
                let s = sim.get_mut(other.id);
                s.manual_latched = false;
                s.fault = true;
                s.active = false;
            }
        }
    }
    true
}

pub fn trigger_rcd_test(doc: &mut SchematicDocument, rcd_id: i32) -> bool {
    trigger_rcd_test_state(&doc.items, &mut doc.sim, rcd_id)
}

/// Detecta fuga elétrica para terra (`PE`) a jusante de dispositivos DR (`6005`/`6006`) fechados
/// e realiza o disparo diferencial automático (`fault = true`, `manual_latched = false`).
pub fn detect_and_trip_rcd_earth_leakage(
    items: &[SchematicItem],
    sim: &mut SimState,
    network: &crate::model::network::NetworkGraph,
    adj: &[Vec<usize>],
    node_potentials: &[Potential],
) -> bool {
    let num_nodes = adj.len();
    if num_nodes == 0 {
        return false;
    }

    let mut pe_reachable = vec![false; num_nodes];
    let mut queue = std::collections::VecDeque::new();
    let mut leaks = Vec::new();
    for (idx, item) in items.iter().enumerate() {
        let Some(p) = network.item_pin_nodes.get(&idx) else {
            continue;
        };
        let pe_pin = match item.tipo {
            3000..=3015 => earth_pin(item).and_then(|pin| p.get(pin).copied()),
            _ => None,
        };
        // Uma lâmpada com fuga leva a terra até ao borne da fase.
        if item.tipo == 1122 && has_fault(item, LEAK) && p.len() >= 3 {
            leaks.push((p[0], p[2]));
        }
        if let Some(node) = pe_pin {
            if !pe_reachable[node] {
                pe_reachable[node] = true;
                queue.push_back(node);
            }
        }
    }
    for (node, &pot) in node_potentials.iter().enumerate() {
        if pot == Potential::PE && !pe_reachable[node] {
            pe_reachable[node] = true;
            queue.push_back(node);
        }
    }
    if queue.is_empty() {
        return false;
    }

    while let Some(u) = queue.pop_front() {
        for &v in &adj[u] {
            if !pe_reachable[v] {
                pe_reachable[v] = true;
                queue.push_back(v);
            }
        }
        for &(phase, _) in leaks.iter().filter(|(_, earth)| *earth == u) {
            if !pe_reachable[phase] {
                pe_reachable[phase] = true;
                queue.push_back(phase);
            }
        }
    }

    let is_live_pot = |pot: Potential| {
        matches!(
            pot,
            Potential::L1
                | Potential::L2
                | Potential::L3
                | Potential::DcPos
                | Potential::ShortCircuit
        )
    };
    let mut live_reachable = vec![false; num_nodes];
    let mut live_queue = std::collections::VecDeque::new();
    for (node, &pot) in node_potentials.iter().enumerate() {
        if is_live_pot(pot) {
            live_reachable[node] = true;
            live_queue.push_back(node);
        }
    }
    while let Some(u) = live_queue.pop_front() {
        for &v in &adj[u] {
            if !live_reachable[v] {
                live_reachable[v] = true;
                live_queue.push_back(v);
            }
        }
    }

    let mut tripped_ids = Vec::new();
    for (idx, item) in items.iter().enumerate() {
        if !matches!(item.tipo, 6005 | 6006) {
            continue;
        }
        if !sim.get(item.id).manual_latched {
            continue;
        }
        let Some(p) = network.item_pin_nodes.get(&idx) else {
            continue;
        };
        let out_phase_pins: &[usize] = match item.tipo {
            6005 => &[2],
            6006 => &[4, 5, 6],
            _ => &[],
        };
        let has_leakage = out_phase_pins.iter().any(|&pin_idx| {
            pin_idx < p.len() && pe_reachable[p[pin_idx]] && live_reachable[p[pin_idx]]
        });
        if has_leakage {
            tripped_ids.push(item.id);
        }
    }

    if tripped_ids.is_empty() {
        return false;
    }
    for id in tripped_ids {
        let _ = trigger_rcd_test_state(items, sim, id);
    }
    true
}

/// Detecta se algum disjuntor fechado ou fusível intacto está conduzindo corrente de curto-circuito
/// (`Potential::ShortCircuit`). Se houver, desarma (trip) os dispositivos e comuta os contatos para aberto.
pub fn detect_and_trip_protective_devices(
    items: &[SchematicItem],
    sim: &mut SimState,
    item_pin_nodes: &HashMap<usize, Vec<usize>>,
    node_potentials: &[Potential],
) -> bool {
    let mut tripped_tags = HashSet::default();
    let mut blown_by_tag: HashMap<String, u8> = HashMap::default();
    let mut tripped_indices = HashSet::default();
    let mut tripped_contactors = Vec::new();

    for (idx, item) in items.iter().enumerate() {
        let Some(p) = item_pin_nodes.get(&idx) else {
            continue;
        };

        let is_cb = is_circuit_breaker(item);
        let is_fu = is_fuse(item);
        let s = sim.get(item.id);

        if is_contactor_breaker(item) {
            let shorted = protective_device_poles(item.tipo).iter().any(|&(a, b)| {
                [a, b].iter().any(|&pin| {
                    p.get(pin)
                        .is_some_and(|&n| node_potentials[n] == Potential::ShortCircuit)
                })
            });
            if s.active && shorted {
                tripped_contactors.push(item.id);
            }
        } else if fused_poles(item.tipo) > 0 && is_fuse_switch(item.tipo) && !s.manual_latched {
            // Aberto, não passa corrente nenhuma.
        } else if is_cb && s.manual_latched && !is_fuse_switch(item.tipo) {
            let poles = protective_device_poles(item.tipo);
            let has_sc = if !poles.is_empty() {
                poles.iter().any(|&(a, b)| {
                    (a < p.len() && node_potentials[p[a]] == Potential::ShortCircuit)
                        || (b < p.len() && node_potentials[p[b]] == Potential::ShortCircuit)
                })
            } else {
                p.iter()
                    .any(|&node| node_potentials[node] == Potential::ShortCircuit)
            };

            if has_sc {
                tripped_indices.insert(idx);
                let tag = item.tag.trim().to_uppercase();
                if !tag.is_empty() {
                    tripped_tags.insert(tag);
                }
            }
        } else if fused_poles(item.tipo) > 0 {
            let blown = blown_poles(item.tipo, &s);
            let shorted = protective_device_poles(item.tipo)[..fused_poles(item.tipo)]
                .iter()
                .enumerate()
                .filter(|&(pole, _)| blown & (1 << pole) == 0)
                .filter(|(_, &(a, b))| {
                    [a, b].iter().any(|&pin| {
                        p.get(pin)
                            .is_some_and(|&n| node_potentials[n] == Potential::ShortCircuit)
                    })
                })
                .fold(0u8, |mask, (pole, _)| mask | 1 << pole)
                | super::fuses::melted(item, sim) & !blown;
            if shorted != 0 {
                sim.get_mut(item.id).blown_poles = blown | shorted;
                tripped_indices.insert(idx);
                let tag = item.tag.trim().to_uppercase();
                if !tag.is_empty() {
                    *blown_by_tag.entry(tag.clone()).or_insert(0) |= shorted;
                    tripped_tags.insert(tag);
                }
            }
        } else if is_fu && !s.manual_latched {
            let poles = protective_device_poles(item.tipo);
            let has_sc = if !poles.is_empty() {
                poles.iter().any(|&(a, b)| {
                    (a < p.len() && node_potentials[p[a]] == Potential::ShortCircuit)
                        || (b < p.len() && node_potentials[p[b]] == Potential::ShortCircuit)
                })
            } else {
                p.iter()
                    .any(|&node| node_potentials[node] == Potential::ShortCircuit)
            };

            if has_sc {
                tripped_indices.insert(idx);
                let tag = item.tag.trim().to_uppercase();
                if !tag.is_empty() {
                    tripped_tags.insert(tag);
                }
            }
        }
    }

    for &id in &tripped_contactors {
        set_contactor_trip(items, sim, id, true);
    }
    if tripped_indices.is_empty() {
        return !tripped_contactors.is_empty();
    }

    for (idx, item) in items.iter().enumerate() {
        if is_contactor_breaker(item) {
            continue;
        }
        let tag = item.tag.trim().to_uppercase();
        let is_match =
            tripped_indices.contains(&idx) || (!tag.is_empty() && tripped_tags.contains(&tag));

        if is_match {
            let s = sim.get_mut(item.id);
            if is_fuse_switch(item.tipo) {
                // Fundem os cartuchos; o seccionador continua fechado.
                s.blown_poles |= blown_by_tag.get(&tag).copied().unwrap_or(0);
                s.fault = s.blown_poles != 0;
            } else if is_circuit_breaker(item) {
                s.manual_latched = false; // Desarma o disjuntor (abre os contatos principais)
                s.fault = true; // Sinaliza visualmente TRIP / FALHA
                s.active = false;
            } else if is_fuse(item) {
                s.manual_latched = true; // Fusível queima (abre circuito)
                s.blown_poles |= blown_by_tag.get(&tag).copied().unwrap_or(0);
                s.fault = true;
                s.active = false;
            } else {
                s.fault = true;
                s.active = false;
            }
        }
    }

    true
}
