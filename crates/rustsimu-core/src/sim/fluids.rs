//! O ar e o óleo da folha: leva-os ao cálculo (crate `fluidos`) e traz de volta o que mudou.
//!
//! Por tick: bobinas/`A1`–`A2` → carretel; `MotorFluidos::passo`; curso/pressostato
//! → `ItemSimState.active`; `NoFluido` nos tubos para coloração.
//!
//! A ligação à parte elétrica faz-se pela TAG, como nos contactores, e funciona entre folhas:
//! explícita nos campos de [`SchematicItem::fluid_links`] ou, na falta deles, deduzida do nome
//! (`1V1` ↔ `1Y1`, `1A1` ↔ `1S1`/`1S2`). As marcas da régua de um cilindro também atuam pela TAG. Ver [`collect_triggers`].

mod actuators;
mod air;
mod blocks;
mod commands;
mod cylinders;
mod flow;
mod held;
mod links;
mod meters;
mod motor;
mod native;
mod oil;
mod oil_actuators;
mod oil_flow;
mod oil_meters;
mod oil_regulators;
mod oil_supply;
mod proportional;
mod readback;
mod reading;
mod sensors;
mod treatment;
mod tubes;
mod vacuum;
mod valves;

use crate::base::tables::{HashMap, HashSet};

use commands::{alternate_hands, coil_volts, Commands};

use crate::model::network::NetworkGraph;
use crate::model::{Potential, SchematicItem, SimState};
use crate::sim::solver::ExternalSimContext;
use crate::symbols::pneu::classe::fluidsim_class_of;
use crate::symbols::pneu::regua;

pub use cylinders::{
    closed_pressure_switches, collect_triggers, cylinder_position, cylinder_states,
    has_drawn_pressure_contact, is_cylinder_class, running_electric_motors, CylinderState,
};
pub use flow::{openings_as_one, pair_of_openings};
pub use held::mark_held;
pub(crate) use links::gives;
pub use links::{amplifiers, deduced_links, expected_coil, solenoid_count, solenoid_on};
pub use motor::{rebuild_motor, takes_part};
pub use native::{cup_kpa, native_reading};
pub use oil_flow::{pair_kept as oil_pair, set_key as oil_setting};
pub use oil_meters::flow_meter_volts;
pub use oil_regulators::setting as oil_flow_setting;
pub use proportional::reading as proportional_reading;
pub use proportional::{lever_of, levers_of};
pub use reading::live_reading_in;
pub use sensors::measured;
pub(super) use sensors::{along, is_on, supply, Limits};
pub use treatment::{empty_bowl, treatment_reading};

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
    alternate_hands(items, sim);
    oil_supply::move_levers(items, sim);
    sim.coil_volts = coil_volts(items, network, potentials, coils, sim);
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
    let drives = sim.drives.clone();
    let asked = |item: &SchematicItem, class: &str| {
        proportional::part_asked(item, [Some(&drives), ext.map(|other| &other.drives)], class)
    };
    if dt_ms > 0 {
        sim.rods_before = rod_positions(items, sim);
    }
    readback::show_parts(items, network, &motor, sim, &asked, dt_ms);
    tubes::show_tubes(items, network, &motor, sim);
    sim.fluids = motor;
    cylinders::show_rulers(items, sim);
}

/// Onde está cada cilindro que tem uma régua.
fn rod_positions(items: &[SchematicItem], sim: &SimState) -> HashMap<i32, u64> {
    let rulers = items.iter().filter(|i| regua::e_regua(i));
    rulers
        .filter_map(|ruler| {
            let cylinder = regua::cilindro_de(items, ruler)?;
            Some((
                cylinder.id,
                cylinder_position(cylinder, &sim.get(cylinder.id))?,
            ))
        })
        .collect()
}

/// Onde está o carretel da válvula desta folha que o amplificador com esta TAG comanda.
pub(super) fn spool_driven_by(items: &[SchematicItem], sim: &SimState, tag: &str) -> Option<f64> {
    let driven = items.iter().find(|item| {
        fluidsim_class_of(item).is_some_and(|class| links::is_driven_by(item, &class, tag))
    })?;
    let mut spools = sim.fluids.carreteis_continuos(driven.id as u32);
    Some(spools.next()?.posicao())
}

#[cfg(test)]
mod tests;
