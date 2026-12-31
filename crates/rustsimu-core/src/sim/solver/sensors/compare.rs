//! O conversor de sinais: uma tensão que entra e duas saídas que comutam por ela.

use super::{CONVERTER, INPUT, MINUS};
use crate::model::network::NetworkGraph;
use crate::model::{SchematicItem, SimState};
use crate::sim::fluids::{is_on, Limits};
use crate::symbols::params::number;
use crate::symbols::params::sensors::SWITCH_TIME;

/// O que a conta da rede pode deixar a menos (V).
const SETTLED: f64 = 1e-6;

/// Vê a entrada de cada conversor no fim do passo. Uma saída só muda depois de a entrada estar do
/// outro lado do limite o tempo de comutação. Diz se alguma mudou.
pub(in crate::sim::solver) fn compare(
    items: &[SchematicItem],
    sim: &mut SimState,
    network: &NetworkGraph,
) -> bool {
    let (now, step) = (sim.energy.seconds, sim.energy.step);
    let mut changed = false;
    for (idx, item) in items.iter().enumerate() {
        let Some(p) = (network.item_pin_nodes.get(&idx)).filter(|_| item.tipo == CONVERTER) else {
            continue;
        };
        let volts = sim.electric.between(p[INPUT], p[MINUS]);
        let volts = volts.map_or(0.0, |volts| volts.dc);
        let Some(sensor) = sim.sensors.get_mut(&item.id) else {
            continue;
        };
        let read = |key: &str| number(item, key).unwrap_or(0.0);
        for k in 0..2 {
            let before = (sensor.met[k], sensor.on[k]);
            let limits = Limits::of(item, k, SETTLED, read);
            if !sensor.powered {
                (sensor.met[k], sensor.asked[k], sensor.changed[k]) = (false, None, 0.0);
            } else if limits.met(volts, sensor.met[k]) == sensor.met[k] {
                sensor.asked[k] = None;
            } else {
                // A entrada mudou no princípio do passo, ou quando a saída mudou por último.
                let start = (now - step).max(sensor.changed[k]);
                let asked = *sensor.asked[k].get_or_insert(start);
                if now - asked >= read(SWITCH_TIME) - 1e-9 {
                    sensor.met[k] = !sensor.met[k];
                    (sensor.asked[k], sensor.changed[k]) = (None, now);
                }
            }
            sensor.on[k] = sensor.powered && is_on(item, k, sensor.met[k]);
            changed |= before != (sensor.met[k], sensor.on[k]);
        }
    }
    changed
}
