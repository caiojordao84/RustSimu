//! Os controladores de motor de passo (1065–1067): mudam de fase a cada impulso.

use crate::model::{Potential, SchematicItem, SimState};
use crate::sim::solver::has_voltage_diff;

/// Conta os impulsos de um controlador. O 1066 tem uma entrada para cada sentido; os outros têm
/// uma de impulsos e outra que inverte o sentido.
pub(super) fn step_driver(item: &SchematicItem, sim: &mut SimState, pots: &[Potential]) -> bool {
    let supplied = has_voltage_diff(pots[0], pots[1]);
    let first = supplied && has_voltage_diff(pots[2], pots[1]);
    let second = supplied && has_voltage_diff(pots[3], pots[1]);
    let two_clocks = item.tipo == 1066;

    let s = sim.get_mut(item.id);
    let mut changed = false;
    if supplied {
        s.active = true;
        let dir = if first && !s.prev_input {
            if second && !two_clocks {
                -1
            } else {
                1
            }
        } else if two_clocks && second && !s.prev_input_b {
            -1
        } else {
            0
        };
        if dir != 0 {
            s.stepper_phase = (s.stepper_phase + if dir > 0 { 1 } else { 3 }) % 4;
            s.motor_dir = dir;
            changed = true;
        }
    } else {
        changed = s.active;
        s.active = false;
        s.motor_dir = 0;
    }
    s.prev_input = first;
    if two_clocks {
        s.prev_input_b = second;
    }
    changed
}
