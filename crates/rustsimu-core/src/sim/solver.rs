//! Um passo da simulação: a tensão em cada fio, as peças que ela atua e os contactos que mudam.

pub mod blocks;
mod cascade;
mod comparator;
mod contacts;
pub mod control;
mod control_parts;
mod grid;
mod groups;
mod impulses;
mod interlocks;
mod loads;
pub(in crate::sim) mod mains;
mod pages;
mod paths;
pub mod proportional;
mod sensors;
mod shares;
pub mod signals;
pub(super) mod sources;
pub(super) mod supply;
mod unwired;
pub mod values;

use crate::base::tables::{HashMap, HashSet};

use cascade::resolve_cascade_inner;
use impulses::{coils_at_start, count_impulses, refresh_counted_coils};
use unwired::rest_without_wires;

use crate::model::network::{Level, NetworkGraph};
use crate::model::{Potential, SchematicDocument, SchematicItem, SimState};
use crate::sim::cache::NetworkCache;
use crate::sim::rules::{detect_and_trip_protective_devices, detect_and_trip_rcd_earth_leakage};
use crate::sim::timers::{advance_timers, collect_initial_timers, ActiveTimers};
use crate::sim::{actuators, drives, fluids, instruments, motors};

pub(in crate::sim) use grid::controls::shown as control_part;
pub(super) use grid::machines::plate::RPM;
pub(super) use grid::machines::{self, is_motor as is_brushed};
pub(super) use grid::{meters, HEAT_PART};
pub use pages::{simulated_pages, step_project, step_simulation_pages};
pub use sensors::pairs::{follow, followers, sensor_pairs, At, Pair, Unpaired};
pub(in crate::sim) use sensors::switched_pins;
pub use supply::has_zero;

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

/// A tensão nominal entre dois potenciais (V): 24 em contínua, 230 entre fase e neutro e 400 entre
/// fases. Zero se não houver tensão.
pub fn nominal_volts(p1: Potential, p2: Potential) -> u32 {
    if !has_voltage_diff(p1, p2) {
        return 0;
    }
    match (p1, p2) {
        (Potential::DcPos | Potential::DcNeg, _) => 24,
        (Potential::N, _) | (_, Potential::N) => 230,
        _ => 400,
    }
}

/// A tensão entre dois nós (V, sem sinal): a da conta da folha ou, onde ela não chega, a nominal.
pub fn volts_between(sim: &SimState, potentials: &[Potential], a: usize, b: usize) -> f64 {
    match sim.electric.between(a, b) {
        Some(volts) => volts.shown().abs(),
        None => f64::from(nominal_volts(potentials[a], potentials[b])),
    }
}

/// Contexto de estado compartilhado entre múltiplas folhas de um mesmo projeto.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ExternalSimContext {
    pub coils: HashSet<String>,
    /// A tensão de cada uma, se se souber (V).
    pub coil_volts: HashMap<String, f64>,
    /// O que os amplificadores delas pedem, pela TAG.
    pub drives: HashMap<String, crate::model::Drive>,
    pub ton_triggered: HashSet<String>,
    pub tof_triggered: HashSet<String>,
    pub ton_tof_triggered: HashSet<String>,
    pub flasher_triggered: HashSet<String>,
    pub thermal_faults: HashSet<String>,
    /// TAGs dos contactores disjuntores disparados.
    pub tripped_contactors: HashSet<String>,
    pub cross_sheet_potentials: HashMap<String, Potential>,
    /// A tensão desses fios, se a conta da folha de onde vêm a souber.
    pub cross_sheet_volts: HashMap<String, Level>,
    /// Cilindros de ar e de óleo das outras folhas, para os fins de curso.
    pub cylinders: Vec<crate::sim::fluids::CylinderState>,
    /// TAGs dos pressostatos fechados.
    pub pressure_switches: HashSet<String>,
    /// TAGs dos motores elétricos a rodar, para as bombas.
    pub running_motors: HashSet<String>,
    /// As peças das outras folhas que medem para uma parte elétrica.
    pub measured: Vec<crate::model::sensors::Measured>,
    /// O âmbito desta folha, onde valem as TAGs dela.
    pub scope: String,
    /// Se no projeto há por onde fechar uma malha. Aí uma válvula obedece ao que lhe pediam no fim
    /// do passo anterior: a meio deste, um PID ainda só vê a medida antiga, parada, e o que a
    /// derivada dá perde-se.
    pub closes_loop: bool,
}

/// Executa um passo da simulação elétrica e de comando (`dt_ms` milissegundos) utilizando o `SimState` da folha.
pub fn step_simulation(doc: &mut SchematicDocument, dt_ms: u64) {
    let ext = ExternalSimContext {
        scope: sensors::scope_of(doc),
        closes_loop: shares::is_loop(doc.items.iter()),
        ..ExternalSimContext::default()
    };
    let parts = shares::of(ext.closes_loop, &doc.sim, dt_ms);
    let ext = (ext.closes_loop || !ext.scope.is_empty()).then_some(&ext);
    for ms in parts {
        step_alone(&doc.items, &mut doc.sim, ms, ext);
    }
}

/// Executa um passo da simulação elétrica e de comando (`dt_ms` milissegundos) de forma totalmente desacoplada,
/// mantendo a lista de elementos `items` estritamente imutável (somente leitura) e aplicando todas as mutações no `SimState`.
/// Utiliza cache topológico da rede para evitar reconstruções $O(N^2)$ a cada tick.
pub fn step_simulation_state(items: &[SchematicItem], sim: &mut SimState, dt_ms: u64) {
    step_alone(items, sim, dt_ms, None);
}

/// Um passo de uma folha que não recebe nada das outras.
fn step_alone(
    items: &[SchematicItem],
    sim: &mut SimState,
    dt_ms: u64,
    ext: Option<&ExternalSimContext>,
) {
    step_simulation_state_with_context(items, sim, dt_ms, ext);
    motors::turn_motor_shafts(items, sim, dt_ms);
    instruments::sheet::read(items, sim, dt_ms as f64 / 1000.0);
}

/// Executa um passo de simulação recebendo contexto opcional compartilhado de outras folhas do projeto.
pub fn step_simulation_state_with_context(
    items: &[SchematicItem],
    sim: &mut SimState,
    dt_ms: u64,
    ext: Option<&ExternalSimContext>,
) {
    step_remembering(items, sim, dt_ms, (ext, &grid::Done::default()));
}

/// O mesmo, com as contas da rede que já se fizeram neste passo.
fn step_remembering(
    items: &[SchematicItem],
    sim: &mut SimState,
    dt_ms: u64,
    (ext, done): (Option<&ExternalSimContext>, &grid::Done),
) {
    if sim.sim_tick_count == 0 {
        crate::sim::start::set_start(items, sim);
    }
    sources::advance(items, sim, dt_ms);
    // Um passo sem tempo repete o último, a partir da mesma energia.
    if dt_ms > 0 {
        sim.energy.start.clone_from(&sim.electric.stored);
        sim.energy.step = dt_ms as f64 / 1000.0;
        sim.energy.seconds += sim.energy.step;
        instruments::sheet::turn_wheels(items, sim, sim.energy.step);
    }
    let network = NetworkCache::get_or_build(items, sim);
    if network.is_empty() {
        rest_without_wires(items, sim);
        sim.sim_tick_count = sim.sim_tick_count.saturating_add(1);
        return;
    }

    sensors::link(items, sim, ext);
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
        resolve_cascade_inner(items, sim, &network, coils, timers, (ext, done))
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

    // O tempo passa: temporizadores, rampas, controladores de passo e atuadores elétricos.
    let timers_changed = advance_timers(items, sim, dt_ms, &mut timers);
    let drives_changed =
        drives::update_drives_and_steppers_step(items, sim, &network, &potentials, dt_ms);
    let actuators_changed =
        actuators::step_linear_actuators(items, sim, &network, &potentials, &coils, dt_ms);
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
    let in_loop = ext.is_some_and(|project| project.closes_loop);
    if !in_loop {
        sim.drives = proportional::drives(items, sim, &network, &potentials);
    }
    fluids::step_fluids(items, sim, &network, &potentials, &coils, ext, dt_ms);
    let measured = sensors::link(items, sim, ext);
    if measured
        || vacuum_before != vacuum(sim)
        || triggers_before != fluids::collect_triggers(items, sim, ext)
    {
        (potentials, _) = resolve(sim, &mut coils, &timers);
        show_potentials(items, sim, &network, &potentials);
    }
    // Os conversores de sinais veem a tensão que os sensores acabaram de pôr.
    if sensors::compare(items, sim, &network) {
        (potentials, _) = resolve(sim, &mut coils, &timers);
        show_potentials(items, sim, &network, &potentials);
    }
    if in_loop {
        sim.drives = proportional::drives(items, sim, &network, &potentials);
    }
    sensors::show(items, sim);
    control_parts::show(items, sim);
    proportional::show(items, sim, &network, &potentials);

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
