//! Quem manda nas peças que dão e guardam o óleo: o motor elétrico, o cursor, a alavanca, o engate e
//! o volante.

use fluidos::motor::MotorFluidos;
use fluidos::oleo::{PassagemOleo, PecaOleo};

use super::delivery;
use crate::model::{ItemSimState, SchematicItem, SimState};
use crate::symbols::params;
use crate::symbols::params::actuators::{DISPLACEMENT, EXTERNAL_TORQUE};
use crate::symbols::pneu::alimentacao_oleo as a;
use crate::symbols::pneu::classe::fluidsim_class_of;
use crate::symbols::pneu::hidraulica as h;

/// O binário que começa a abrir a válvula de uma direção, e o que a abre toda (N·m).
const VALVE_OPENS_NM: [f64; 2] = [0.2, 2.0];

/// O binário no volante de uma direção (N·m): o cursor, ou o ajuste da peça.
pub(super) fn wheel_torque(item: &SchematicItem, state: &ItemSimState) -> f64 {
    match state.drive_setpoint_custom {
        true => f64::from(state.drive_setpoint_tenths) / 10.0,
        false => params::number(item, EXTERNAL_TORQUE).unwrap_or(0.0),
    }
}

/// Quanto o volante abre a válvula rotativa, de 0 a 1.
pub(super) fn steering_opening(torque: f64) -> f64 {
    let [from, to] = VALVE_OPENS_NM;
    ((torque.abs() - from) / (to - from)).clamp(0.0, 1.0)
}

/// Quem manda nestas peças: o motor elétrico, o cursor, a alavanca, o engate e o volante.
pub(in crate::sim::fluids) fn apply_commands(
    item: &SchematicItem,
    sim: &SimState,
    m: &mut MotorFluidos,
    motor_runs: &dyn Fn(&str) -> bool,
) {
    let Some(class) = fluidsim_class_of(item) else {
        return;
    };
    let class = class.as_str();
    if class != h::BOMBA && !a::CLASSES.contains(&class) {
        return;
    }
    let state = sim.get(item.id);
    let on = !a::tem_motor_eletrico(class) || {
        let [tag, _] = item.fluid_links();
        tag.is_empty() || motor_runs(tag)
    };
    let wanted = (state.drive_setpoint_custom && a::e_regulavel(class) && !a::e_direcao(class))
        .then(|| f64::from(state.drive_setpoint_tenths) / 1000.0);
    let torque = wheel_torque(item, &state);
    for part in m.oleo.iter_mut().filter(|part| part.id() == item.id as u32) {
        match part {
            PecaOleo::Bomba { ligada, lpm, .. } => {
                *ligada = on;
                if let Some(ratio) = wanted {
                    *lpm = delivery(item, ratio);
                }
            }
            PecaOleo::Rotativa {
                cilindrada_cm3,
                externo,
                ..
            } => {
                if let Some(ratio) = wanted {
                    *cilindrada_cm3 =
                        params::number(item, DISPLACEMENT).unwrap_or(0.0) * 1000.0 * ratio;
                }
                if a::e_direcao(class) {
                    *externo = if steering_opening(torque) > 0.0 {
                        -torque.abs()
                    } else {
                        0.0
                    };
                }
            }
            PecaOleo::Passagens { passagens, .. } => match class {
                a::MANGUEIRA if state.manual_latched => passagens.clear(),
                a::ACUMULADOR_COM_BLOCO => keep_ways(passagens, |k| match lever(&state) {
                    Lever::Closed => k == 2,
                    Lever::Open => k != 1,
                    Lever::Emptying => k != 0,
                }),
                c if a::e_direcao(c) => {
                    let opening = steering_opening(torque);
                    let idle = opening == 0.0;
                    keep_ways(passagens, |k| match k {
                        0 | 5 | 7 => !idle,
                        1 | 2 => !idle && torque > 0.0,
                        3 | 4 => !idle && torque < 0.0,
                        _ => idle,
                    });
                    // O sinal de carga e a aspiração não passam pela válvula.
                    let through = if idle { 0 } else { 3 };
                    for way in &mut passagens[..through] {
                        way.resistencia /= opening * opening;
                    }
                }
                _ => {}
            },
            _ => {}
        }
    }
}

fn keep_ways(ways: &mut Vec<PassagemOleo>, keep: impl Fn(usize) -> bool) {
    let mut k = 0;
    ways.retain(|_| {
        k += 1;
        keep(k - 1)
    });
}

/// Onde está a alavanca do bloco de um acumulador. Cada toque passa-a à seguinte.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Lever {
    Closed,
    Open,
    Emptying,
}

pub(super) fn lever(state: &ItemSimState) -> Lever {
    match state.switch_pos {
        1 => Lever::Open,
        2 => Lever::Emptying,
        _ => Lever::Closed,
    }
}

/// Carregar num bloco de acumulador passa a alavanca à posição seguinte.
pub(in crate::sim::fluids) fn move_levers(items: &[SchematicItem], sim: &mut SimState) {
    for item in items {
        let latched = sim.is_latched(item.id);
        if latched == sim.get(item.id).prev_input
            || fluidsim_class_of(item).is_none_or(|c| c != a::ACUMULADOR_COM_BLOCO)
        {
            continue;
        }
        let state = sim.get_mut(item.id);
        state.prev_input = latched;
        state.switch_pos = (state.switch_pos + 1) % 3;
    }
}
