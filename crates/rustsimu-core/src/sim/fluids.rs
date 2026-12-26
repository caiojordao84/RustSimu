//! O ar e o óleo da folha: leva-os ao cálculo (crate `fluidos`) e traz de volta o que mudou.
//!
//! Por tick: bobinas/`A1`–`A2` → carretel; `MotorFluidos::passo`; curso/pressostato
//! → `ItemSimState.active`; `NoFluido` nos tubos para coloração.
//!
//! A ligação à parte elétrica faz-se pela TAG, como nos contactores, e funciona entre folhas:
//! explícita nos campos de [`SchematicItem::fluid_links`] ou, na falta deles, deduzida do nome
//! (`1V1` ↔ `1Y1`, `1A1` ↔ `1S1`/`1S2`). Ver [`collect_triggers`].

mod air;
mod commands;
mod cylinders;
mod links;
mod motor;
mod oil;
mod readback;
mod reading;
mod tubes;

use std::collections::HashSet;

use commands::Commands;

use crate::model::network::NetworkGraph;
use crate::model::{Potential, SchematicItem, SimState};
use crate::sim::solver::ExternalSimContext;

pub use cylinders::{
    closed_pressure_switches, collect_triggers, cylinder_position, cylinder_states,
    has_drawn_pressure_contact, running_electric_motors, CylinderState,
};
pub use links::{deduced_links, expected_coil, solenoid_count, solenoid_on};
pub use motor::rebuild_motor;
pub use reading::live_reading_in;

/// Um passo do ar e do óleo após o cascade elétrico.
pub fn step_fluids(
    items: &[SchematicItem],
    sim: &mut SimState,
    network: &NetworkGraph,
    potentials: &[Potential],
    coils: &HashSet<String>,
    ext: Option<&ExternalSimContext>,
    dt_ms: u64,
) {
    let previous = std::mem::take(&mut sim.fluids);
    let mut motor = rebuild_motor(items, network, &previous);
    let commands = Commands {
        items,
        sim,
        network,
        potentials,
        coils,
        ext,
    };
    commands.apply(&mut motor);
    // Nas passagens extra entre folhas (`dt_ms == 0`) nada se move.
    motor.passo_dt((dt_ms as f32 / 1000.0).min(0.25));
    readback::show_parts(items, network, &motor, sim, dt_ms);
    tubes::show_tubes(items, network, &motor, sim);
    sim.fluids = motor;
}

#[cfg(test)]
mod tests;
