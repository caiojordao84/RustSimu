//! As válvulas direcionais de óleo: o que o óleo perde a passar, as forças e as áreas do carretel, e
//! o que nele se avaria. As chaves e os nomes são os das de ar.

use super::air::NOMINAL_FLOW;
use super::oil_supply::{resistance, RESISTANCE};
use super::valves::{
    fault, JAMMED, MIN_FORCE, ONLY_JAMMED, PILOT_AREA, SECOND_OPEN, SPOOL_AREA, SPRING_FORCE, VALVE,
};
use super::{Fault, Kind, Param, PartParams};
use crate::model::SchematicItem;
use crate::symbols::pneu::classe::fluidsim_class_of;
use crate::symbols::pneu::valvula::Meio;
use crate::symbols::pneu::valvulas_fixas::corpos;

/// O mesmo ajuste, com outro valor inicial.
const fn starting(param: Param, at: f64) -> Param {
    let Kind::Number { unit, min, max, .. } = param.kind else {
        return param;
    };
    let kind = Kind::Number {
        unit,
        min,
        max,
        start: at,
    };
    Param { kind, ..param }
}

const fn same(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let mut i = 0;
    while i < a.len() && i < b.len() && a[i] == b[i] {
        i += 1;
    }
    i == a.len() && i == b.len()
}

/// Os das de ar, sem as molas pneumáticas (as duas últimas), com a resistência no lugar do caudal e
/// uma mola mais forte.
const SPOOL: [Param; 16] = {
    let mut all = [VALVE[0]; 16];
    let mut i = 0;
    while i < all.len() {
        let param = VALVE[i];
        all[i] = if same(param.key, NOMINAL_FLOW) {
            resistance(0.164)
        } else if same(param.key, SPRING_FORCE) {
            starting(param, 30.0)
        } else if same(param.key, MIN_FORCE) {
            starting(param, 20.0)
        } else if same(param.key, PILOT_AREA[0]) || same(param.key, PILOT_AREA[1]) {
            starting(param, 1.0)
        } else {
            param
        };
        i += 1;
    }
    all
};

const FOUR_WAYS: &[Fault] = &[
    JAMMED,
    fault(
        SECOND_OPEN,
        "Todas as vias unidas na posição 2",
        "Interligação de todas as vias na posição 2",
        &[],
    ),
];

const fn valve(
    part: &'static str,
    sheets: &'static [&'static str],
    faults: &'static [Fault],
) -> PartParams {
    PartParams {
        part,
        sheets,
        params: &SPOOL,
        faults,
    }
}

pub(super) const PARTS: &[PartParams] = &[
    valve(
        "VALV:M=OL;V=2;C=1-2/X;I=1;E=EL:SOL;D=MOLA;Q=20",
        &["FS152"],
        ONLY_JAMMED,
    ),
    valve(
        "VALV:M=OL;V=3;C=1-2/2-3;I=1;E=EL:SOL;D=MOLA;Q=20",
        &["FS153"],
        ONLY_JAMMED,
    ),
    valve(
        "VALV:M=OL;V=4;C=1-4.2-3/1-2.4-3;I=1;E=EL:SOL;D=MOLA;Q=20",
        &["FS154"],
        FOUR_WAYS,
    ),
    valve(
        "VALV:M=OL;V=4;C=1-4.2-3/X/1-2.4-3;I=1;E=MOLA+EL:SOL;D=MOLA+EL:SOL;Q=20",
        &["FS154"],
        FOUR_WAYS,
    ),
    valve(
        "VALV:M=OL;V=5;C=1-4.2-3/1-2.4-5;I=1;E=EL:SOL;D=MOLA;Q=20",
        &["FS155"],
        ONLY_JAMMED,
    ),
    valve(
        "VALV:M=OL;V=6;C=1-2.3-4.5-6/1-4.3-2.5-6;I=1;E=EL:SOL;D=MOLA;Q=20",
        &["FS156"],
        ONLY_JAMMED,
    ),
    valve(
        "VALV:M=OL;V=8;C=1-2.3-4.5-6.7-8/1-4.3-2.5-8.7-6;I=1;E=EL:SOL;D=MOLA;Q=20",
        &["FS157"],
        ONLY_JAMMED,
    ),
    valve("HV22F", &["FS158"], ONLY_JAMMED),
    valve("HV22A", &["FS159"], ONLY_JAMMED),
    valve("HV32M", &["FS160"], ONLY_JAMMED),
    valve("HV42M", &["FS161"], FOUR_WAYS),
    valve("HV42MI", &["FS162"], FOUR_WAYS),
    valve("HM43F", &["FS163"], FOUR_WAYS),
    valve("HM43FI", &["FS164"], FOUR_WAYS),
    valve("HM43L", &["FS165"], FOUR_WAYS),
    valve("HM43LI", &["FS166"], FOUR_WAYS),
    valve("HM43C", &["FS167"], FOUR_WAYS),
    valve("HM43CI", &["FS168"], FOUR_WAYS),
    valve("HV42E", &["FS169"], FOUR_WAYS),
    valve("HV42EI", &["FS170"], FOUR_WAYS),
    valve("HV43F", &["FS171"], FOUR_WAYS),
    valve("HV43FI", &["FS172"], FOUR_WAYS),
    valve("HV43L", &["FS173"], FOUR_WAYS),
    valve("HV43LI", &["FS174"], FOUR_WAYS),
    valve("HV43C", &["FS175"], FOUR_WAYS),
    valve("HV43CI", &["FS176"], FOUR_WAYS),
];

/// O que valiam até à versão 9 da grelha: o óleo quase não perdia pressão a passar, e a pilotagem
/// mudava a válvula a 1,5 bar, que com a mola de 30 N é uma área de 2 cm².
const OLD_RESISTANCE: &str = "0.0005";
const OLD_AREA: &str = "2";

/// Uma válvula de óleo de um projeto antigo fica com os números que então tinha. Uma configurável
/// de duas ou três vias tem agora letras nas vias.
pub(crate) fn keep_old_valve(item: &mut SchematicItem) {
    let Some(class) = fluidsim_class_of(item) else {
        return;
    };
    let bodies = corpos(&class);
    let [body] = bodies.as_slice() else { return };
    if body.cfg.meio != Meio::Oleo {
        return;
    }
    let mut keep = |key: &str, value: &str| {
        let known = item.params.entry(key.to_string());
        known.or_insert_with(|| value.to_string());
    };
    keep(RESISTANCE, OLD_RESISTANCE);
    for (k, side) in [&body.cfg.esquerdo, &body.cfg.direito]
        .into_iter()
        .enumerate()
    {
        if side.piloto() {
            keep(PILOT_AREA[k], OLD_AREA);
        }
        if side.pilotada {
            keep(SPOOL_AREA[k], OLD_AREA);
        }
    }
    if matches!(body.cfg.vias, 2 | 3) {
        for name in &mut item.pins {
            let number = name.trim().parse().ok();
            if let Some(number) = number.filter(|n| (1..=body.cfg.vias).contains(n)) {
                *name = body.cfg.nome_via(number);
            }
        }
    }
}
