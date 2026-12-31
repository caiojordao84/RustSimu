//! Relés eletrónicos (1070–1076) e de vigilância de fases (9040–9043).

use crate::base::tables::HashSet;

use super::{has_three_phases, is_positive_sequence, pin_potentials};
use crate::model::network::NetworkGraph;
use crate::model::{ItemSimState, Potential, SchematicItem, SimState};
use crate::sim::solver::has_voltage_diff;
use Potential::{DcNeg, DcPos, L1, L2, L3, N};

/// Atualiza os relés e junta a `next_coils` a TAG dos atuados. Devolve se algum mudou, e a
/// cascata tem de dar outra volta.
pub(crate) fn update_electronic_and_phase_relays(
    items: &[SchematicItem],
    sim: &mut SimState,
    network: &NetworkGraph,
    node_potentials: &[Potential],
    next_coils: &mut HashSet<String>,
) -> bool {
    let mut changed = false;
    for (idx, item) in items.iter().enumerate() {
        if !matches!(item.tipo, 1070..=1076 | 9040..=9043) {
            continue;
        }
        let Some(pins) = network.item_pin_nodes.get(&idx) else {
            continue;
        };
        let before = sim.get(item.id);
        let pots = pin_potentials(pins, node_potentials);
        let Some(after) = relay_state(item.tipo, &pots, before) else {
            continue;
        };
        changed |= (before.active, before.motor_dir, before.fault)
            != (after.active, after.motor_dir, after.fault);
        *sim.get_mut(item.id) = after;
        // O inversor não tem contactos com a TAG dele.
        let tag = item.tag.trim().to_uppercase();
        if after.active && item.tipo != 1073 && !tag.is_empty() {
            next_coils.insert(tag);
        }
    }
    changed
}

/// O estado de um relé com estas tensões nos bornes. `None` se lhe faltarem bornes.
fn relay_state(tipo: i32, pots: &[Potential], mut s: ItemSimState) -> Option<ItemSimState> {
    let live = match (tipo, pots) {
        // Comando em corrente contínua: A1+ e A2−.
        (1070, &[a1, a2, ..]) => {
            s.active = a1 == DcPos && a2 == DcNeg;
            a1
        }
        (1071 | 1072 | 1074 | 1075, &[a1, a2, ..]) => {
            s.active = has_voltage_diff(a1, a2);
            a1
        }
        // Inversor de estado sólido: os dois sentidos ao mesmo tempo são uma avaria.
        (1073, &[forward, reverse, common, ..]) => {
            let ahead = has_voltage_diff(forward, common);
            let back = has_voltage_diff(reverse, common);
            s.active = ahead != back;
            s.motor_dir = i8::from(ahead) - i8::from(back);
            s.fault = ahead && back;
            s.potential = if ahead {
                forward
            } else if back {
                reverse
            } else {
                Potential::None
            };
            return Some(s);
        }
        // Módulo de um canal: VCC, GND e IN.
        (1076, &[vcc, gnd, input, ..]) => {
            s.active = has_voltage_diff(vcc, gnd) && matches!(input, DcPos | L1 | L2 | L3);
            vcc
        }
        // Falta de fase (9040, 9041) e sequência de fases (9042, 9043), os pares com neutro.
        (9040 | 9042, &[l1, l2, l3, n, ..]) => {
            s.active = watched_phases_ok(tipo, l1, l2, l3) && n == N;
            s.fault = !s.active && any_live_present(&[l1, l2, l3, n]);
            l1
        }
        (9041 | 9043, &[l1, l2, l3, ..]) => {
            s.active = watched_phases_ok(tipo, l1, l2, l3);
            s.fault = !s.active && any_live_present(&[l1, l2, l3]);
            l1
        }
        _ => return None,
    };
    s.potential = if s.active { live } else { Potential::None };
    Some(s)
}

fn watched_phases_ok(tipo: i32, l1: Potential, l2: Potential, l3: Potential) -> bool {
    if matches!(tipo, 9042 | 9043) {
        is_positive_sequence(l1, l2, l3)
    } else {
        has_three_phases(l1, l2, l3)
    }
}

fn any_live_present(pots: &[Potential]) -> bool {
    pots.iter()
        .any(|p| !matches!(p, Potential::None | Potential::PE))
}
