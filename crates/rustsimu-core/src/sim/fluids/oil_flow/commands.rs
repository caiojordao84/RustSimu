//! O que se manda nestas peças durante a simulação: a alavanca de uma válvula de corte, as molas
//! que se regulam com um cursor e as alavancas de um comando manual.

use fluidos::motor::MotorFluidos;
use fluidos::oleo::PecaOleo;

use super::{p, true_setting};
use crate::model::{ItemSimState, SchematicItem, SimState};
use crate::sim::fluids::pair_of_openings;
use crate::symbols::params::air::OPENING;
use crate::symbols::params::flow::{CRACKING_PRESSURE, NOMINAL_PRESSURE};
use crate::symbols::params::{self, oil_supply::RESISTANCE};
use crate::symbols::pneu::bloqueio_oleo as b;
use crate::symbols::pneu::classe::fluidsim_class_of;

/// O ajuste da mola que o cursor regula.
pub fn set_key(class: &str) -> &'static str {
    match class {
        b::LIMITADORA_REMOTA | b::REDUTORA_PILOTADA => p::PILOT_OPENS,
        b::REDUTORA | b::REDUTORA_3_VIAS | b::FECHAMENTO | b::ABERTURA => NOMINAL_PRESSURE,
        _ => CRACKING_PRESSURE,
    }
}

/// Os dois ajustes de uma peça que se regula em duas partes: as molas (MPa) ou as alavancas (%).
/// Com `now`, que é a referência guardada, os que o cursor lá deixou.
pub fn pair_kept(item: &SchematicItem, class: &str, now: Option<i32>) -> [f64; 2] {
    let joystick = class == b::COMANDO_MANUAL;
    if let Some(now) = now {
        return pair_of_openings(now).map(|kept| match joystick {
            true => f64::from(kept) - b::TODA_INCLINADA,
            false => f64::from(kept) / b::PASSOS_POR_MPA,
        });
    }
    let keys = match joystick {
        true => [p::TILT, p::SECOND_TILT],
        false => [CRACKING_PRESSURE, p::SECOND_OPENS],
    };
    keys.map(|key| params::number(item, key).unwrap_or(0.0))
}

/// A pressão de cada mola que se regula (kPa), com a referência do cursor ou, sem ela, a da peça.
pub(super) fn springs(item: &SchematicItem, class: &str, now: Option<i32>) -> Vec<f64> {
    if class == b::COMANDO_MANUAL {
        let full = params::number(item, p::FULL_PRESSURE).unwrap_or(0.0) * 1000.0;
        // Cada alavanca carrega numa de duas: a da esquerda ou a da direita.
        let pressed = |tilt: f64| [-tilt, tilt].map(|side| side.max(0.0) / 100.0 * full);
        return pair_kept(item, class, now).map(pressed).concat();
    }
    if b::e_dupla(class) {
        return pair_kept(item, class, now).map(|mpa| mpa * 1000.0).into();
    }
    let kept = || params::number(item, set_key(class)).unwrap_or(0.0);
    let asked = now.map_or_else(kept, |tenths| f64::from(tenths) / 10_000.0);
    vec![true_setting(item, asked) * 1000.0]
}

/// A mola que manda na passagem `k`, e se a abre (1) ou a fecha (-1) quando aperta.
fn spring_of(class: &str, k: usize) -> Option<(usize, f64)> {
    let (one, threshold, closing) = (0, 1.0, -1.0);
    match (class, k) {
        (b::COMANDO_MANUAL, _) => Some((
            k / 2,
            if k.is_multiple_of(2) {
                closing
            } else {
                threshold
            },
        )),
        (b::ANTICHOQUE, 0 | 1) => Some((k, threshold)),
        (b::LIMITADORA_REMOTA, 2) | (b::REDUTORA_PILOTADA, 3) => Some((one, threshold)),
        (b::ANTICHOQUE | b::LIMITADORA_REMOTA | b::REDUTORA_PILOTADA, _) => None,
        (b::REDUTORA | b::REDUTORA_3_VIAS | b::FECHAMENTO, 0) => Some((one, closing)),
        (b::REDUTORA_3_VIAS | b::LIMITADORA_DUPLA | b::LIMITADORA_COM_DRENO, 1) | (_, 0) => {
            Some((one, threshold))
        }
        _ => None,
    }
}

/// Quanto está aberta uma válvula de corte, de 0 a 1. Carregar nela fecha-a ou, se está fechada nos
/// ajustes, abre-a toda.
pub(super) fn shut_off_opening(item: &SchematicItem, state: &ItemSimState) -> f64 {
    if params::has_fault(item, p::ALWAYS_OPEN) {
        return 1.0;
    }
    if params::has_fault(item, p::ALWAYS_CLOSED) {
        return 0.0;
    }
    let kept = params::number(item, OPENING).unwrap_or(0.0) / 100.0;
    match (state.manual_latched, kept > 0.0) {
        (false, _) => kept,
        (true, was_open) => f64::from(u8::from(!was_open)),
    }
}

pub(in crate::sim::fluids) fn apply_commands(
    item: &SchematicItem,
    sim: &SimState,
    m: &mut MotorFluidos,
) {
    let Some(class) = fluidsim_class_of(item) else {
        return;
    };
    let class = class.as_str();
    let state = sim.get(item.id);
    let moved = state.drive_setpoint_custom && b::e_regulavel(class);
    if class != b::CORTE && !moved {
        return;
    }
    let ways = m.oleo.iter_mut().find_map(|part| match part {
        PecaOleo::Passagens { id, passagens } if *id == item.id as u32 => Some(passagens),
        _ => None,
    });
    let Some(ways) = ways else { return };
    if class == b::CORTE {
        let opening = shut_off_opening(item, &state);
        if opening == 0.0 {
            ways.clear();
        }
        let whole = params::number(item, RESISTANCE).unwrap_or(0.0);
        for way in ways {
            way.resistencia = whole / (opening * opening);
        }
        return;
    }
    let before = springs(item, class, None);
    let now = springs(item, class, Some(state.drive_setpoint_tenths));
    for (k, way) in ways.iter_mut().enumerate() {
        if let (Some((spring, sign)), Some(by)) = (spring_of(class, k), &mut way.comando) {
            by.limiar_kpa += sign * (now[spring] - before[spring]);
        }
    }
}
