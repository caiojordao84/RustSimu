//! Os motores que rodam enquanto têm tensão: trifásicos, monofásicos e de corrente contínua.

use super::{DriveOutputs, Running, Terminals};
use crate::model::{MotorMode, Potential};
use crate::sim::drives::{has_three_phases, is_ac_diff, is_positive_sequence};
use crate::sim::solver::has_voltage_diff;
use Potential::{DcNeg, DcPos, L1, L2, L3};

/// O que um motor faz com a tensão nos bornes. `None` se não tiver os bornes que devia.
pub(super) fn running(tipo: i32, t: &Terminals, outputs: &DriveOutputs) -> Option<Running> {
    let pins = t.pins.len();
    Some(match tipo {
        1000 if pins >= 3 => three_phase(t),
        1001 if pins >= 7 => star_delta(t),
        1002 if pins >= 2 => single_phase(t),
        1003 if pins >= 7 => dahlander(t),
        1004 if pins >= 7 => wound_rotor(t),
        1005 if pins >= 7 => two_windings(t),
        1006 if pins >= 2 => permanent_magnet(t, outputs),
        1007 if pins >= 4 => separate_field(t),
        1008 if pins >= 4 => with_auxiliary_winding(t),
        1010 if pins >= 3 => steinmetz(t),
        _ => return None,
    })
}

/// As três fases estão nos três bornes, por qualquer ordem.
fn has_all(phases: [Potential; 3]) -> bool {
    has_three_phases(phases[0], phases[1], phases[2])
}

/// O sentido em que as três fases fazem rodar.
fn direction(phases: [Potential; 3]) -> i8 {
    if is_positive_sequence(phases[0], phases[1], phases[2]) {
        1
    } else {
        -1
    }
}

/// O sentido em que a tensão contínua faz rodar; 0 sem ela.
fn polarity(plus: Potential, minus: Potential) -> i8 {
    match (plus, minus) {
        (DcPos, DcNeg) => 1,
        (DcNeg, DcPos) => -1,
        _ => 0,
    }
}

/// U1, V1, W1 e PE.
fn three_phase(t: &Terminals) -> Running {
    let phases = t.three(0);
    if has_all(phases) {
        Running::on(direction(phases), MotorMode::Direct)
    } else if phases.iter().any(|p| matches!(p, L1 | L2 | L3)) {
        Running::Fault
    } else {
        Running::Stopped
    }
}

/// U1, V1, W1, PE, W2, U2 e V2: em estrela com os três últimos em ponte, em triângulo com eles
/// alimentados.
fn star_delta(t: &Terminals) -> Running {
    let top @ [u1, v1, w1] = t.three(0);
    let bottom @ [w2, u2, v2] = t.three(4);
    if !has_all(top) {
        return Running::Stopped;
    }
    let star = t.bridged(4) && w2 != Potential::ShortCircuit;
    let delta = has_all(bottom) && u1 != u2 && v1 != v2 && w1 != w2;
    if star {
        Running::on(direction(top), MotorMode::Star)
    } else if delta {
        Running::on(direction(top), MotorMode::Delta)
    } else {
        Running::Stopped
    }
}

/// U1, V1 e PE.
fn single_phase(t: &Terminals) -> Running {
    if has_voltage_diff(t.at(0), t.at(1)) {
        Running::on(1, MotorMode::Direct)
    } else {
        Running::Stopped
    }
}

/// Dahlander, 1U 1V 1W, PE e 2U 2V 2W: na velocidade alta, os três primeiros ficam em estrela.
fn dahlander(t: &Terminals) -> Running {
    let (low, high) = (t.three(0), t.three(4));
    let star = t.bridged(0) && low[0] != Potential::ShortCircuit;
    match (has_all(low), has_all(high)) {
        (_, true) if star => Running::at_level(direction(high), MotorMode::HighSpeed, 3000),
        (true, false) => Running::at_level(direction(low), MotorMode::LowSpeed, 1500),
        (true, true) => Running::Fault,
        (false, _) => Running::Stopped,
    }
}

/// Rotor bobinado, U V W, PE e K L M: arranca com resistências e acaba com o rotor em curto.
fn wound_rotor(t: &Terminals) -> Running {
    let stator = t.three(0);
    let shorted = t.bridged_without_resistors(4);
    if !has_all(stator) || !(shorted || t.bridged(4)) {
        return Running::Stopped;
    }
    let mode = if shorted {
        MotorMode::RotorShorted
    } else {
        MotorMode::RotorStart
    };
    Running::on(direction(stator), mode)
}

/// Dois enrolamentos separados, um por velocidade.
fn two_windings(t: &Terminals) -> Running {
    let (low, high) = (t.three(0), t.three(4));
    match (has_all(low), has_all(high)) {
        (true, true) => Running::Fault,
        (true, false) => Running::on(direction(low), MotorMode::LowSpeed),
        (false, true) => Running::on(direction(high), MotorMode::HighSpeed),
        (false, false) => Running::Stopped,
    }
}

/// Corrente contínua de íman permanente. Sem variador, mostra a velocidade de 120 V.
fn permanent_magnet(t: &Terminals, outputs: &DriveOutputs) -> Running {
    let dir = polarity(t.at(0), t.at(1));
    if dir == 0 {
        return Running::Stopped;
    }
    let from_drive = |pin: usize| outputs.direct_current.get(&t.groups[t.pins[pin]]);
    let volts = from_drive(0).or_else(|| from_drive(1)).unwrap_or(&1200);
    Running::at_level(dir, MotorMode::DcDrive, volts.abs() * 2)
}

/// Corrente contínua de excitação independente: armadura A1 A2 e campo F1 F2.
fn separate_field(t: &Terminals) -> Running {
    match polarity(t.at(0), t.at(1)) * polarity(t.at(2), t.at(3)) {
        0 => Running::Stopped,
        dir => Running::on(dir, MotorMode::DcDrive),
    }
}

/// Monofásico de quatro fios: principal U1 U2 e auxiliar Z1 Z2, que decide o sentido.
fn with_auxiliary_winding(t: &Terminals) -> Running {
    if !is_ac_diff(t.at(0), t.at(1)) || !is_ac_diff(t.at(2), t.at(3)) {
        return Running::Stopped;
    }
    let phase_first = |pin: usize| matches!(t.at(pin), L1 | L2 | L3);
    let same = phase_first(0) == phase_first(2);
    Running::on(if same { 1 } else { -1 }, MotorMode::Direct)
}

/// Trifásico ligado a uma só fase, com condensador (Steinmetz).
fn steinmetz(t: &Terminals) -> Running {
    let [a, b, c] = t.three(0);
    if is_ac_diff(a, b) || is_ac_diff(b, c) || is_ac_diff(a, c) {
        Running::on(1, MotorMode::Direct)
    } else {
        Running::Stopped
    }
}
