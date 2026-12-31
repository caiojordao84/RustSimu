//! As bobinas que se lembram: retenção, telerruptor, contador e interruptor horário.

use crate::base::tables::HashSet;

use super::has_voltage_diff;
use super::loads::counter_preset;
use crate::model::network::NetworkGraph;
use crate::model::{Potential, SchematicItem, SimState};
use crate::symbols::control::COMPARATOR;

/// As TAGs das bobinas que já estavam atuadas quando o passo começou.
pub(super) fn coils_at_start(items: &[SchematicItem], sim: &SimState) -> HashSet<String> {
    let mut coils = HashSet::default();
    for item in items {
        let s = sim.get(item.id);
        let on = match item.tipo {
            9000 | 9003 | 9014 | COMPARATOR => s.active,
            9001 | 9002 => s.latched_coil,
            9016 => s.counter_value >= counter_preset(item),
            _ => false,
        };
        let tag = item.tag.trim().to_uppercase();
        if on && !tag.is_empty() {
            coils.insert(tag);
        }
    }
    coils
}

/// Conta os impulsos que chegaram ao telerruptor (9002) e ao contador (9016), uma só vez por
/// passo. Devolve se algum mudou.
pub(super) fn count_impulses(
    items: &[SchematicItem],
    sim: &mut SimState,
    network: &NetworkGraph,
    potentials: &[Potential],
) -> bool {
    let mut changed = false;
    for (idx, item) in items.iter().enumerate() {
        if !matches!(item.tipo, 9002 | 9016) {
            continue;
        }
        let Some(p) = network.item_pin_nodes.get(&idx).filter(|p| p.len() >= 2) else {
            continue;
        };
        let input = has_voltage_diff(potentials[p[0]], potentials[p[1]]);
        let reset = p.len() >= 4 && has_voltage_diff(potentials[p[2]], potentials[p[3]]);
        let s = sim.get_mut(item.id);
        let rising = input && !s.prev_input;
        s.prev_input = input;
        if item.tipo == 9002 {
            if rising {
                s.latched_coil = !s.latched_coil;
                s.active = s.latched_coil;
                changed = true;
            }
            continue;
        }
        if reset {
            changed |= s.counter_value != 0;
            s.counter_value = 0;
        } else if rising {
            s.counter_value = s.counter_value.saturating_add(1);
            changed = true;
        }
        let active = s.counter_value >= counter_preset(item);
        changed |= s.active != active;
        s.active = active;
    }
    changed
}

/// Acerta as TAGs atuadas com o que o telerruptor e o contador guardam.
pub(super) fn refresh_counted_coils(
    items: &[SchematicItem],
    sim: &SimState,
    coils: &mut HashSet<String>,
) {
    for item in items {
        let s = sim.get(item.id);
        let on = match item.tipo {
            9002 => s.latched_coil,
            9016 => s.counter_value >= counter_preset(item),
            _ => continue,
        };
        let tag = item.tag.trim().to_uppercase();
        if tag.is_empty() {
            continue;
        }
        if on {
            coils.insert(tag);
        } else {
            coils.remove(&tag);
        }
    }
}
