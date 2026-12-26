//! Os motores de passo: avançam 90° por cada mudança de fase.

use super::Terminals;
use crate::model::{ItemSimState, MotorMode, Potential};
use Potential::{DcNeg, DcPos};

/// Em `stepper_phase`, diz que o motor já teve uma fase ligada; os dois bits de baixo são ela.
const HAD_PHASE: u8 = 0x80;

/// A fase ligada: um dos bornes A, B, C, D no unipolar (1011); no bipolar (1012), a bobina
/// A+ A− ou B+ B− e o sentido da corrente nela.
pub(super) fn phase(tipo: i32, t: &Terminals) -> Option<u8> {
    if tipo == 1011 {
        return (0..4u8).find(|&ph| t.at(usize::from(ph)) == DcPos);
    }
    match ((t.at(0), t.at(1)), (t.at(2), t.at(3))) {
        ((DcPos, DcNeg), _) => Some(0),
        (_, (DcPos, DcNeg)) => Some(1),
        ((DcNeg, DcPos), _) => Some(2),
        (_, (DcNeg, DcPos)) => Some(3),
        _ => None,
    }
}

/// Leva o motor à fase ligada; sem nenhuma, para.
pub(super) fn advance(s: &mut ItemSimState, phase: Option<u8>) {
    let Some(phase) = phase else {
        s.active = false;
        s.motor_dir = 0;
        s.motor_mode = MotorMode::Off;
        return;
    };
    let had_phase = s.stepper_phase & HAD_PHASE != 0;
    let before = s.stepper_phase & 0x03;
    // Um salto de duas fases não diz para que lado: o motor fica onde está.
    match (phase + 4 - before) % 4 {
        _ if !had_phase => turn(s, 1),
        1 => turn(s, 1),
        3 => turn(s, -1),
        _ => {}
    }
    s.stepper_phase = HAD_PHASE | phase;
    s.active = true;
    s.motor_mode = MotorMode::Stepper;
}

fn turn(s: &mut ItemSimState, dir: i8) {
    s.motor_dir = dir;
    s.stepper_angle_tenths = (s.stepper_angle_tenths + 900 * i32::from(dir)).rem_euclid(3600);
}
