//! Eletrónica de potência: arrancadores, variadores, controladores de passo e relés eletrónicos.
//!
//! O que cada um faz avançar com o tempo está em [`ramps`] e [`steppers`], os relés em
//! [`relays`]. O que sai para a rede é a cascata que o põe (`solver::supply`).

mod commands;
mod ramps;
mod relays;
mod steppers;

use commands::Commands;
pub(crate) use relays::update_electronic_and_phase_relays;

use crate::model::network::NetworkGraph;
use crate::model::{Potential, SchematicItem, SimState};

/// Há tensão alternada entre dois bornes de um aparelho. Ao contrário de `solver::is_ac_diff`,
/// um borne em curto-circuito conta como tendo tensão.
pub(crate) fn is_ac_diff(a: Potential, b: Potential) -> bool {
    match (a, b) {
        (Potential::None, _)
        | (_, Potential::None)
        | (Potential::PE, _)
        | (_, Potential::PE)
        | (Potential::DcPos, _)
        | (_, Potential::DcPos)
        | (Potential::DcNeg, _)
        | (_, Potential::DcNeg) => false,
        (Potential::ShortCircuit, _) | (_, Potential::ShortCircuit) => true,
        _ => a != b,
    }
}

pub(crate) fn has_three_phases(a: Potential, b: Potential, c: Potential) -> bool {
    let arr = [a, b, c];
    arr.contains(&Potential::L1) && arr.contains(&Potential::L2) && arr.contains(&Potential::L3)
}

pub(crate) fn is_positive_sequence(a: Potential, b: Potential, c: Potential) -> bool {
    matches!(
        (a, b, c),
        (Potential::L1, Potential::L2, Potential::L3)
            | (Potential::L2, Potential::L3, Potential::L1)
            | (Potential::L3, Potential::L1, Potential::L2)
    )
}

/// O potencial de cada borne de uma peça, pela ordem.
fn pin_potentials(pins: &[usize], node_potentials: &[Potential]) -> Vec<Potential> {
    pins.iter().map(|&node| node_potentials[node]).collect()
}

/// Avança `dt_ms` as rampas de arrancadores e variadores e os impulsos dos controladores de
/// passo. Devolve se a saída de algum mudou, e a rede tem de ser calculada outra vez.
pub(crate) fn update_drives_and_steppers_step(
    items: &[SchematicItem],
    sim: &mut SimState,
    network: &NetworkGraph,
    node_potentials: &[Potential],
    dt_ms: u64,
) -> bool {
    let commands = Commands::of(items, network, node_potentials);
    let mut changed = false;
    for (idx, item) in items.iter().enumerate() {
        let Some(pins) = network.item_pin_nodes.get(&idx) else {
            continue;
        };
        let needed = match item.tipo {
            1053..=1055 | 1057..=1060 => 6,
            1065..=1067 => 8,
            _ => continue,
        };
        if pins.len() < needed {
            continue;
        }
        let pots = pin_potentials(pins, node_potentials);
        changed |= match item.tipo {
            1053 => ramps::soft_starter(item, sim, &pots, &commands, dt_ms),
            1054 | 1055 => ramps::inverter(item, sim, &pots, &commands, dt_ms),
            1057..=1060 => ramps::direct_current(item, sim, &pots, &commands, dt_ms),
            _ => steppers::step_driver(item, sim, &pots),
        };
    }
    changed
}
