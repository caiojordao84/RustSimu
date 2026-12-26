//! O que cada tubo da folha leva: ar, óleo, vácuo ou os dois por engano.

use fluidos::contrato::NoFluido;
use fluidos::motor::MotorFluidos;

use crate::model::network::NetworkGraph;
use crate::model::{SchematicItem, SimState};

/// Coloração de tubos: `NoFluido` do nó de cada extremidade do fio.
pub(super) fn show_tubes(
    items: &[SchematicItem],
    network: &NetworkGraph,
    motor: &MotorFluidos,
    sim: &mut SimState,
) {
    sim.fluid_by_wire.clear();
    sim.oil_wires.clear();
    sim.mixed_fluid_wires.clear();
    sim.fluid_kpa_by_wire.clear();
    sim.vacuum_wires.clear();
    for &(widx, n1, n2) in &network.wire_nodes {
        let item = &items[widx];
        let ends = [n1 as u32, n2 as u32];
        let states = ends.map(|n| motor.no(n));
        let state = [NoFluido::Suprimento, NoFluido::Escape]
            .into_iter()
            .find(|s| states.contains(s))
            .unwrap_or(NoFluido::SemPressao);
        sim.fluid_by_wire.insert(item.id, state);
        let [kpa1, kpa2] = ends.map(|n| motor.pressao_kpa(n));
        let kpa = kpa1.max(kpa2);
        if kpa > 0 {
            sim.fluid_kpa_by_wire.insert(item.id, kpa);
        }
        if state != NoFluido::Suprimento && ends.iter().any(|n| motor.nos_vacuo.contains(n)) {
            sim.vacuum_wires.insert(item.id);
        }
        if item.is_tube() {
            let node = &ends[0];
            let oil_parts = motor.nos_oleo.contains(node);
            // Um tubo de óleo ligado a peças de ar, ou um de ar ligado a peças de óleo, também
            // é engano.
            let wrong = if item.is_oil_tube() {
                motor.nos_ar.contains(node)
            } else {
                oil_parts
            };
            if wrong || motor.nos_misturados.contains(node) {
                sim.mixed_fluid_wires.insert(item.id);
            } else if oil_parts || item.is_oil_tube() {
                sim.oil_wires.insert(item.id);
            }
        }
    }
}
