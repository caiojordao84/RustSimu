//! Os motores de contínua e universais e a bancada: a velocidade e o sentido vêm da conta da rede
//! (`solver/grid/machines.rs`), e não da cor dos fios.

use crate::model::network::NetworkGraph;
use crate::model::{MotorMode, SchematicItem, SimState};
use crate::sim::measures::machines::{is_thermostat_hot, speed_rpm};
use crate::symbols::{SHAFT_LINK, TEST_BENCH};

pub(super) use crate::sim::solver::is_brushed;

/// Abaixo desta velocidade mostra-se parado (1/min).
const LEAST_RPM: f64 = 5.0;

fn direction(rpm: f64) -> i8 {
    match rpm.abs() >= LEAST_RPM {
        true => rpm.signum() as i8,
        false => 0,
    }
}

/// O estado que se vê: se roda, para que lado e a que velocidade.
pub(super) fn show(item: &SchematicItem, sim: &mut SimState, held: bool) {
    let rpm = speed_rpm(item, sim).unwrap_or(0.0);
    let hot = is_thermostat_hot(item, sim);
    let powered = (sim.electric.branches.get(&item.id))
        .and_then(|paths| paths.first())
        .is_some_and(|armature| armature.shown_amps().abs() > 1e-3);
    let turning = rpm.abs() >= LEAST_RPM;
    let s = sim.get_mut(item.id);
    s.active = turning;
    s.fault = hot;
    s.motor_dir = direction(rpm);
    s.motor_mode = match turning {
        true => MotorMode::DcDrive,
        false if held && powered => MotorMode::Braked,
        false => MotorMode::Off,
    };
    s.drive_level_tenths = rpm.abs().round() as i32;
}

/// A bancada mostra-se encostada quando há outra máquina no veio dela.
pub(super) fn show_bench(
    items: &[SchematicItem],
    idx: usize,
    sim: &mut SimState,
    network: &NetworkGraph,
) {
    let machine = |other: usize| !matches!(items[other].tipo, SHAFT_LINK | TEST_BENCH);
    let coupled = network.on_shaft(idx, 0).any(machine);
    let rpm = speed_rpm(&items[idx], sim).unwrap_or(0.0);
    let state = sim.get_mut(items[idx].id);
    state.active = coupled;
    state.motor_dir = direction(rpm);
}
