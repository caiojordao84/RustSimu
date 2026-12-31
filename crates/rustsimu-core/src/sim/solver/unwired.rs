//! O estado das peças de uma folha sem um único fio: nada recebe tensão.

use super::contacts::foreign_contact;
use crate::model::{MotorMode, Potential, SchematicItem, SimState};

/// Mostra os comandos como estão à mão e desliga tudo o resto.
pub(super) fn rest_without_wires(items: &[SchematicItem], sim: &mut SimState) {
    for item in items {
        let s = sim.get_mut(item.id);
        s.potential = Potential::None;
        match item.tipo {
            3023 => s.active = super::sources::connected(item),
            3030 => s.active = s.manual_latched,
            5000..=5004 => s.active = !s.manual_latched,
            2003..=2005 | 2007 | 5005..=5009 | 6000..=6014 | 8000..=8034 | 9044 | 9045 => {
                s.active = s.manual_latched;
            }
            // Motores, travão e bancada.
            1000..=1018 => {
                s.active = false;
                s.fault = false;
                s.motor_dir = 0;
                s.motor_mode = MotorMode::Off;
            }
            // Detetores: um de dois fios mostra o contacto, os outros não têm alimentação.
            7500..=7600 => {
                s.sensor_triggered = s.manual_latched;
                s.active = s.manual_latched && crate::symbols::config::is_detector_two_wire(item);
            }
            // Atuadores pneumáticos e lineares nossos.
            10500..=10509 | 10550 => {
                s.active = false;
                s.motor_dir = 0;
                s.valve_spool = 0;
                s.vacuum_active = false;
            }
            // Contactores, temporizadores, variadores e relés eletrónicos.
            1053..=1076
            | 2000..=2002
            | 2006
            | 2008
            | 2009
            | 7000..=7015
            | 9004..=9016
            | 9040..=9043 => {
                s.active = false;
                s.timer_elapsed_ms = 0;
            }
            1135..=1160 => {
                s.active = false;
                s.timer_elapsed_ms = 0;
            }
            // Um sensor de medida sem alimentação não tem saídas.
            1124..=1134 => {
                s.active = false;
                s.timer_elapsed_ms = 0;
                if let Some(sensor) = sim.sensors.get_mut(&item.id) {
                    sensor.powered = false;
                }
            }
            _ => {
                if let Some(active) = foreign_contact(item, s.manual_latched, s.manual_latched) {
                    s.active = active;
                } else {
                    s.active = false;
                    if item.symbol_id_or_slug().is_some() {
                        s.motor_dir = 0;
                    }
                }
            }
        }
    }
}
