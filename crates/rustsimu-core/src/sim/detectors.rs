//! Os detetores industriais (`7500..=7600`): o que os aciona e a saída deles.

use crate::base::tables::HashSet;

use crate::model::network::NetworkGraph;
use crate::model::{Potential, SchematicItem, SimState};
use crate::sim::solver::has_voltage_diff;
use crate::sim::solver::supply::Supply;
use crate::symbols::config::{is_detector_two_wire, DetectorWiringMode};
use crate::symbols::pneu::vacuo;

/// O pressostato eletrónico de ar: a pressão vem do pressostato com a mesma TAG.
pub const ELECTRONIC_AIR_SWITCH: i32 = 7577;

/// Retorna `true` para detectores com contato de saída Normalmente Fechado (NF / NC).
#[inline]
pub fn is_detector_nc(tipo: i32) -> bool {
    matches!(tipo, 7520 | 7526 | 7532 | 7582 | 7588 | 7600)
}

fn normalize_barrier_tag(raw: &str) -> String {
    let up = raw.trim().to_ascii_uppercase();
    for suffix in ["-TX", "-RX", "_TX", "_RX", "TX", "RX", "E", "R"] {
        if up.len() > suffix.len() + 1 && up.ends_with(suffix) {
            return up[..up.len() - suffix.len()].to_string();
        }
    }
    up
}

/// Peça que um vacuostato pode vigiar: a ventosa com gerador `10507` e a ventosa simples `PAV1S`
/// (`Some(true)`), ou um gerador de vácuo (`Some(false)`).
fn vacuum_part(item: &SchematicItem) -> Option<bool> {
    if item.tipo == 10507 {
        return Some(true);
    }
    match crate::symbols::pneu::classe::fluidsim_class_of(item).as_deref() {
        Some(vacuo::VENTOSA) => Some(true),
        Some(class) if vacuo::e_gerador(class) => Some(false),
        _ => None,
    }
}

/// Verifica se um vacuostato (`7576`/`7588`) vê vácuo: na peça com a mesma TAG (ventosa ou gerador
/// de vácuo) ou, com a TAG de origem (`-P`), na única ventosa da folha (ou no único gerador, se
/// não houver ventosas). Também comuta pela TAG de um pressostato fechado ou de um vínculo.
fn vacuum_coupled_for_detector(
    det_item: &SchematicItem,
    items: &[SchematicItem],
    sim: &SimState,
    auto_triggers: &HashSet<String>,
) -> bool {
    let det_tag = det_item.tag.trim().to_ascii_uppercase();
    if !det_tag.is_empty() && auto_triggers.contains(&det_tag) {
        return true;
    }
    let parts: Vec<(&SchematicItem, bool)> = items
        .iter()
        .filter_map(|i| vacuum_part(i).map(|cup| (i, cup)))
        .collect();
    let vacuum = |i: &SchematicItem| sim.get(i.id).vacuum_active;
    if !det_tag.is_empty()
        && parts
            .iter()
            .any(|(p, _)| p.tag.trim().eq_ignore_ascii_case(&det_tag) && vacuum(p))
    {
        return true;
    }
    if !(det_tag.is_empty() || det_tag == "-P" || det_tag == "P") {
        return false;
    }
    let cups: Vec<_> = parts.iter().filter(|(_, cup)| *cup).collect();
    let only = match cups.as_slice() {
        [one] => Some(one.0),
        [] => match parts.as_slice() {
            [one] => Some(one.0),
            _ => None,
        },
        _ => None,
    };
    only.is_some_and(vacuum)
}

/// Verifica se uma barreira fotoelétrica receptora (`7553`) recebe feixe de um emissor `7551` energizado.
fn barrier_beam_received(
    rx_item: &SchematicItem,
    items: &[SchematicItem],
    emitters_active: &HashSet<i32>,
) -> bool {
    let emitters: Vec<&SchematicItem> = items.iter().filter(|i| i.tipo == 7551).collect();
    if emitters.is_empty() {
        return false;
    }
    let rx_norm = normalize_barrier_tag(&rx_item.tag);
    for tx in &emitters {
        if !emitters_active.contains(&tx.id) {
            continue;
        }
        if emitters.len() == 1 {
            return true;
        }
        let tx_norm = normalize_barrier_tag(&tx.tag);
        if !rx_norm.is_empty() && rx_norm == tx_norm {
            return true;
        }
    }
    false
}

/// Atualiza o estado físico (`sensor_triggered`) de todos os detectores (`7500..=7600`) antes da malha de condução.
pub fn refresh_detector_triggers(
    items: &[SchematicItem],
    sim: &mut SimState,
    auto_triggers: &HashSet<String>,
) {
    for item in items {
        if !matches!(item.tipo, 7500..=7600) {
            continue;
        }
        let tag = item.tag.trim().to_ascii_uppercase();
        let manual = sim.get(item.id).manual_latched;
        let coupled = match item.tipo {
            7576 | 7588 => vacuum_coupled_for_detector(item, items, sim, auto_triggers),
            7551 => false,
            _ => !tag.is_empty() && auto_triggers.contains(&tag),
        };
        let triggered = if item.tipo == 7551 {
            manual
        } else {
            manual || coupled
        };
        let st = sim.get_mut(item.id);
        st.sensor_triggered = triggered;
        if is_detector_two_wire(item) {
            st.active = triggered;
        }
    }
}

/// Atualiza estágios de saída 3-fios (`PNP` / `NPN`) e emissor `7551` durante a propagação BFS.
/// Retorna `true` se injetou novo potencial na fila BFS.
pub(super) fn update_detectors_in_cascade(
    items: &[SchematicItem],
    sim: &mut SimState,
    network: &NetworkGraph,
    supply: &mut Supply,
    auto_triggers: &HashSet<String>,
) {
    let mut emitters_active = HashSet::default();

    // 1. Avaliar emissores fotoelétricos de barreira (`7551`)
    for (idx, item) in items.iter().enumerate() {
        if item.tipo != 7551 {
            continue;
        }
        let Some(p) = network.item_pin_nodes.get(&idx) else {
            continue;
        };
        if p.len() < 2 {
            continue;
        }
        let powered = has_voltage_diff(supply.potentials[p[0]], supply.potentials[p[1]]);
        let blocked = sim.get(item.id).manual_latched;
        let emitting = powered && !blocked;
        let st = sim.get_mut(item.id);
        st.active = emitting;
        st.sensor_triggered = emitting;
        if emitting {
            emitters_active.insert(item.id);
        }
    }

    // 2. Avaliar detectores 3-fios (`7500..=7590`, exceto 7551 e modo 2F)
    for (idx, item) in items.iter().enumerate() {
        if !matches!(item.tipo, 7500..=7590) || item.tipo == 7551 || is_detector_two_wire(item) {
            continue;
        }
        let Some(p) = network.item_pin_nodes.get(&idx) else {
            continue;
        };
        if p.len() < 3 {
            continue;
        }
        let pot_pos = supply.potentials[p[0]];
        let pot_neg = supply.potentials[p[1]];
        let powered = match item.tipo {
            // Só trabalha em contínua, e não com os polos trocados.
            ELECTRONIC_AIR_SWITCH => (pot_pos, pot_neg) == (Potential::DcPos, Potential::DcNeg),
            _ => has_voltage_diff(pot_pos, pot_neg),
        };

        let tag = item.tag.trim().to_ascii_uppercase();
        let manual = sim.get(item.id).manual_latched;
        let triggered = match item.tipo {
            7553 => manual || barrier_beam_received(item, items, &emitters_active),
            7576 | 7588 => manual || vacuum_coupled_for_detector(item, items, sim, auto_triggers),
            _ => manual || (!tag.is_empty() && auto_triggers.contains(&tag)),
        };

        let is_nc = is_detector_nc(item.tipo);
        let output_conducting = powered && if is_nc { !triggered } else { triggered };
        let mode = DetectorWiringMode::from_item(item);

        let st = sim.get_mut(item.id);
        st.sensor_triggered = triggered;
        st.active = output_conducting;
        st.potential = if powered { pot_pos } else { Potential::None };

        if output_conducting {
            let from = match mode {
                DetectorWiringMode::Pnp | DetectorWiringMode::TwoWire => p[0],
                DetectorWiringMode::Npn => p[1],
            };
            supply.link(p[2], from);
        }
    }
}
