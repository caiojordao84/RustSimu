//! Um passo da simulação: a tensão em cada fio, as peças que ela atua e os contactos que mudam.

mod cascade;
mod contacts;
mod impulses;
mod interlocks;
mod loads;
mod pages;
mod paths;
pub(super) mod supply;
mod unwired;

use std::collections::{HashMap, HashSet};

use cascade::resolve_cascade_inner;
use impulses::{coils_at_start, count_impulses, refresh_counted_coils};
use unwired::rest_without_wires;

use crate::model::network::NetworkGraph;
use crate::model::{Potential, SchematicDocument, SchematicItem, SimState};
use crate::sim::cache::NetworkCache;
use crate::sim::rules::{detect_and_trip_protective_devices, detect_and_trip_rcd_earth_leakage};
use crate::sim::timers::{advance_timers, collect_initial_timers, ActiveTimers};
use crate::sim::{actuators, drives, fluids, motors};

pub use pages::{simulated_pages, step_project, step_simulation_pages};

/// Verifica se dois potenciais formam uma diferença de tensão CA válida (exclui CC e sem tensão).
#[inline]
fn is_ac_diff(p1: Potential, p2: Potential) -> bool {
    has_voltage_diff(p1, p2)
        && !matches!(p1, Potential::DcPos | Potential::DcNeg)
        && !matches!(p2, Potential::DcPos | Potential::DcNeg)
}

/// Verifica se dois potenciais formam uma diferença de tensão válida para acionar bobinas, lâmpadas ou motores 1~.
pub fn has_voltage_diff(p1: Potential, p2: Potential) -> bool {
    if p1 == p2
        || !p1.is_energized()
        || !p2.is_energized()
        || p1 == Potential::ShortCircuit
        || p2 == Potential::ShortCircuit
        || p1 == Potential::PE
        || p2 == Potential::PE
    {
        return false;
    }
    matches!(
        (p1, p2),
        (Potential::L1 | Potential::L2 | Potential::L3, Potential::N)
            | (Potential::N, Potential::L1 | Potential::L2 | Potential::L3)
            | (
                Potential::L1 | Potential::L2 | Potential::L3,
                Potential::L1 | Potential::L2 | Potential::L3
            )
            | (Potential::DcPos, Potential::DcNeg)
            | (Potential::DcNeg, Potential::DcPos)
    )
}

/// Contexto de estado compartilhado entre múltiplas folhas de um mesmo projeto.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ExternalSimContext {
    pub coils: HashSet<String>,
    pub ton_triggered: HashSet<String>,
    pub tof_triggered: HashSet<String>,
    pub ton_tof_triggered: HashSet<String>,
    pub flasher_triggered: HashSet<String>,
    pub thermal_faults: HashSet<String>,
    /// TAGs dos contactores disjuntores disparados.
    pub tripped_contactors: HashSet<String>,
    pub cross_sheet_potentials: HashMap<String, Potential>,
    /// Cilindros de ar e de óleo das outras folhas, para os fins de curso.
    pub cylinders: Vec<crate::sim::fluids::CylinderState>,
    /// TAGs dos pressostatos fechados.
    pub pressure_switches: HashSet<String>,
    /// TAGs dos motores elétricos a rodar, para as bombas.
    pub running_motors: HashSet<String>,
}

/// Executa um passo da simulação elétrica e de comando (`dt_ms` milissegundos) utilizando o `SimState` da folha.
pub fn step_simulation(doc: &mut SchematicDocument, dt_ms: u64) {
    step_simulation_state(&doc.items, &mut doc.sim, dt_ms);
}

/// Executa um passo da simulação elétrica e de comando (`dt_ms` milissegundos) de forma totalmente desacoplada,
/// mantendo a lista de elementos `items` estritamente imutável (somente leitura) e aplicando todas as mutações no `SimState`.
/// Utiliza cache topológico da rede para evitar reconstruções $O(N^2)$ a cada tick.
pub fn step_simulation_state(items: &[SchematicItem], sim: &mut SimState, dt_ms: u64) {
    step_simulation_state_with_context(items, sim, dt_ms, None);
    motors::turn_motor_shafts(items, sim, dt_ms);
}

/// Executa um passo de simulação recebendo contexto opcional compartilhado de outras folhas do projeto.
pub fn step_simulation_state_with_context(
    items: &[SchematicItem],
    sim: &mut SimState,
    dt_ms: u64,
    ext: Option<&ExternalSimContext>,
) {
    let network = NetworkCache::get_or_build(items, sim);
    if network.is_empty() {
        rest_without_wires(items, sim);
        sim.sim_tick_count = sim.sim_tick_count.saturating_add(1);
        return;
    }

    let mut coils = coils_at_start(items, sim);
    let mut timers = collect_initial_timers(items, sim);
    if let Some(ext) = ext {
        coils.extend(ext.coils.iter().cloned());
        (timers.ton_triggered).extend(ext.ton_triggered.iter().cloned());
        (timers.tof_triggered).extend(ext.tof_triggered.iter().cloned());
        (timers.ton_tof_triggered).extend(ext.ton_tof_triggered.iter().cloned());
        (timers.flasher_triggered).extend(ext.flasher_triggered.iter().cloned());
    }
    let resolve = |sim: &mut SimState, coils: &mut HashSet<String>, timers: &ActiveTimers| {
        resolve_cascade_inner(items, sim, &network, coils, timers, ext)
    };

    // O circuito como está, e outra vez se um curto-circuito ou uma fuga à terra disparar algo.
    let (mut potentials, mut adj) = resolve(sim, &mut coils, &timers);
    if trip_protections(items, sim, &network, &potentials, &adj) {
        (potentials, adj) = resolve(sim, &mut coils, &timers);
    }

    if count_impulses(items, sim, &network, &potentials) {
        refresh_counted_coils(items, sim, &mut coils);
        (potentials, adj) = resolve(sim, &mut coils, &timers);
    }

    // O tempo passa: temporizadores, rampas, controladores de passo e atuadores nossos.
    let timers_changed = advance_timers(items, sim, dt_ms, &mut timers);
    let drives_changed =
        drives::update_drives_and_steppers_step(items, sim, &network, &potentials, dt_ms);
    let actuators_changed =
        actuators::step_native_actuators(items, sim, &network, &potentials, &coils, dt_ms);
    if timers_changed || drives_changed || actuators_changed {
        (potentials, adj) = resolve(sim, &mut coils, &timers);
        if trip_protections(items, sim, &network, &potentials, &adj) {
            (potentials, adj) = resolve(sim, &mut coils, &timers);
        }
    }

    motors::run_motors(items, sim, &network, &adj, &potentials);
    show_potentials(items, sim, &network, &potentials);

    // Ar e óleo: das bobinas às válvulas, aos cilindros e pressostatos e aos tubos.
    let vacuum = |sim: &SimState| -> Vec<bool> {
        items.iter().map(|i| sim.get(i.id).vacuum_active).collect()
    };
    let triggers_before = fluids::collect_triggers(items, sim, ext);
    let vacuum_before = vacuum(sim);
    fluids::step_fluids(items, sim, &network, &potentials, &coils, ext, dt_ms);
    let vacuum_changed =
        actuators::update_suction_cups(items, sim, &network) || vacuum_before != vacuum(sim);
    if vacuum_changed || triggers_before != fluids::collect_triggers(items, sim, ext) {
        (potentials, _) = resolve(sim, &mut coils, &timers);
        show_potentials(items, sim, &network, &potentials);
    }

    sim.sim_tick_count = sim.sim_tick_count.saturating_add(1);
}

/// Dispara as proteções que veem um curto-circuito e os diferenciais que veem uma fuga à terra.
fn trip_protections(
    items: &[SchematicItem],
    sim: &mut SimState,
    network: &NetworkGraph,
    potentials: &[Potential],
    adj: &[Vec<usize>],
) -> bool {
    let short = detect_and_trip_protective_devices(items, sim, &network.item_pin_nodes, potentials);
    let leak = detect_and_trip_rcd_earth_leakage(items, sim, network, adj, potentials);
    short || leak
}

/// Mostra em cada fio e junção o potencial que lá está.
fn show_potentials(
    items: &[SchematicItem],
    sim: &mut SimState,
    network: &NetworkGraph,
    potentials: &[Potential],
) {
    let mut show = |id: i32, pot: Potential| {
        let s = sim.get_mut(id);
        s.potential = pot;
        s.active = pot.is_energized();
    };
    for &(wire, start, end) in &network.wire_nodes {
        let pot = match potentials[start] {
            Potential::None => potentials[end],
            pot => pot,
        };
        show(items[wire].id, pot);
    }
    for item in items.iter().filter(|i| i.is_junction()) {
        if let Some(&node) = network.pt_map.get(&(item.x1, item.y1)) {
            show(item.id, potentials[node]);
        }
    }
}

#[cfg(test)]
mod tests;
