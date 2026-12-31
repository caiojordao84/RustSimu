//! A régua de distâncias: em que lugar do cilindro fica, e o nome, o início e o fim de cada marca.

use super::actuators::pick;
use super::air::STROKE;
use super::{Kind, Param, PartParams};

/// O lugar da régua no cilindro.
pub const PLACE: &str = "place";
/// Por cima do êmbolo, ou à frente, por cima da ponta da haste.
pub const BODY: &str = "body";
pub const FRONT: &str = "front";

/// O sensor de cada marca, e o troço do curso em que atua (mm).
pub const NAME: [&str; 8] = [
    "mark_1", "mark_2", "mark_3", "mark_4", "mark_5", "mark_6", "mark_7", "mark_8",
];
pub const START: [&str; 8] = [
    "start_1", "start_2", "start_3", "start_4", "start_5", "start_6", "start_7", "start_8",
];
pub const END: [&str; 8] = [
    "end_1", "end_2", "end_3", "end_4", "end_5", "end_6", "end_7", "end_8",
];

/// O curso mais comprido de um cilindro (mm).
const LONGEST: f64 = 5000.0;

const fn ours(key: &'static str, name: &'static str, kind: Kind) -> Param {
    Param {
        key,
        name,
        sheet_name: "",
        kind,
    }
}

const fn mm(key: &'static str, name: &'static str, start: f64) -> Param {
    let kind = Kind::Number {
        unit: "mm",
        min: 0.0,
        max: LONGEST,
        start,
    };
    ours(key, name, kind)
}

const PLACES: &[(&str, &str)] = &[(BODY, "Sobre o corpo"), (FRONT, "À frente da haste")];

const ALL: [Param; 26] = {
    let mut all = [pick(PLACE, "Lugar da régua", "", PLACES); 26];
    all[1] = mm(STROKE, "Curso", 200.0);
    let mut k = 0;
    while k < NAME.len() {
        all[2 + 3 * k] = ours(NAME[k], "TAG do sensor", Kind::Text(16));
        all[3 + 3 * k] = mm(START[k], "Início", 0.0);
        all[4 + 3 * k] = mm(END[k], "Fim", 0.0);
        k += 1;
    }
    all
};

pub(super) const PARTS: &[PartParams] = &[PartParams {
    part: crate::symbols::pneu::regua::REGUA,
    sheets: &["FS590"],
    params: &ALL,
    faults: &[],
}];
