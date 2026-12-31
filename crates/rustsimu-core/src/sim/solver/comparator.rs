//! O comparador com histerese: liga a saída aos 24 V e atua os contactos com a TAG dele.

use crate::base::tables::HashSet;

use super::grid::controls::ON;
use super::grid::Network;
use super::supply::Supply;
use crate::model::network::NetworkGraph;
use crate::model::{SchematicItem, SimState};
use crate::symbols::control::COMPARATOR;
use crate::symbols::params::control::{HYSTERESIS, REFERENCE};
use crate::symbols::params::lamps::LEAST_VOLTS;
use crate::symbols::params::number;
use crate::symbols::params::sensors::SUPPLY_OHMS;

/// Os lugares dos bornes.
const PLUS: usize = 0;
const MINUS: usize = 1;
const INPUT: usize = 2;
const OUT: usize = 3;
/// A resistência da entrada (Ω).
const INPUT_OHMS: f64 = 1e7;
/// O que a conta da rede pode deixar a menos (V).
const SETTLED: f64 = 1e-6;

fn each(items: &[SchematicItem]) -> impl Iterator<Item = (usize, &SchematicItem)> {
    (items.iter().enumerate()).filter(|(_, item)| item.tipo == COMPARATOR)
}

/// O que ele faz à rede em qualquer estado.
pub(super) fn rest(item: &SchematicItem) -> Vec<((usize, usize), f64)> {
    let supply = number(item, SUPPLY_OHMS).unwrap_or(100.0);
    vec![((PLUS, MINUS), supply), ((INPUT, MINUS), INPUT_OHMS)]
}

/// Cada volta do comando recomeça com todos em repouso.
pub(super) fn release(items: &[SchematicItem], sim: &mut SimState) {
    for (_, item) in each(items) {
        sim.get_mut(item.id).active = false;
    }
}

/// Liga os que têm a entrada acima do limite. Entre os dois limites fica como começou o passo. Quem
/// já ligou nesta volta não desliga nela.
pub(super) fn feed(
    items: &[SchematicItem],
    sim: &mut SimState,
    network: &NetworkGraph,
    supply: &mut Supply,
    grid: &Network,
) {
    for (idx, item) in each(items) {
        let Some(p) = network.item_pin_nodes.get(&idx).filter(|p| p.len() > OUT) else {
            continue;
        };
        if !sim.get(item.id).active {
            let read = |key| number(item, key).unwrap_or(0.0);
            if supply.direct(grid, p[PLUS], p[MINUS]) < read(LEAST_VOLTS) {
                continue;
            }
            let volts = (grid.between(p[INPUT], p[MINUS])).map_or(0.0, |volts| volts.dc);
            let half = read(HYSTERESIS) / 2.0;
            let was = sim.energy.start.get(&(item.id, ON)) == Some(&1.0);
            let limit = read(REFERENCE) + if was { -half } else { half };
            // No limite de desligar já está desligado.
            let on = match was {
                true if half > 0.0 => volts > limit + SETTLED,
                _ => volts >= limit - SETTLED,
            };
            if !on {
                continue;
            }
            sim.get_mut(item.id).active = true;
        }
        supply.link(p[OUT], p[PLUS]);
    }
}

/// Guarda o estado de cada um e junta às bobinas atuadas as TAGs dos que ligaram.
pub(super) fn settle(items: &[SchematicItem], sim: &mut SimState, coils: &mut HashSet<String>) {
    for (_, item) in each(items) {
        let on = sim.get(item.id).active;
        let stored = &mut sim.electric.stored;
        stored.insert((item.id, ON), f64::from(on));
        let tag = item.tag.trim().to_uppercase();
        if on && !tag.is_empty() {
            coils.insert(tag);
        }
    }
}
