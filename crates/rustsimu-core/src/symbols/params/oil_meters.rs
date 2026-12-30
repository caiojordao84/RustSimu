//! Os medidores de óleo: a pressão a que o indicador acende, a resistência dos de vazão, e o motor
//! e a escala do que tem tacómetro.

use super::actuators::{friction, inertia, of_sheet, pick, DISPLACEMENT, LEAKAGE, PULSES};
use super::air::number;
use super::flow::SWITCH_PRESSURE;
use super::meters::{SHOWS, TOTAL};
use super::oil_supply::resistance;
use super::{Param, PartParams};

/// Se o que passa ao contrário conta com sinal.
pub const DIRECTION: &str = "flow_direction";
pub const SIGNED: &str = "signed";
/// Os dois pontos da escala: a vazão (l/min) e a tensão que lhe corresponde (V).
pub const LOWEST_FLOW: &str = "lowest_flow";
pub const HIGHEST_FLOW: &str = "highest_flow";
pub const LOWEST_VOLTS: &str = "lowest_volts";
pub const HIGHEST_VOLTS: &str = "highest_volts";

const fn point(key: &'static str, name: &'static str, start: f64) -> Param {
    of_sheet(key, name, ("l/min", -500.0, 500.0, start))
}
const fn volts(
    key: &'static str,
    name: &'static str,
    sheet_name: &'static str,
    start: f64,
) -> Param {
    number(key, name, sheet_name, ("V", -100.0, 100.0, start))
}

const WITH_MOTOR: &[Param] = &[
    of_sheet(
        DISPLACEMENT,
        "Deslocamento volumétrico",
        ("cm3", 0.1, 5000.0, 8.2),
    ),
    friction((0.001, 0.0108)),
    inertia((0.0001, 10.0, 0.0001)),
    of_sheet(LEAKAGE, "Vazamento", ("l/(min.bar)", 0.0, 10.0, 0.0126)),
    of_sheet(PULSES, "Pulsos por volta", ("", 0.0, 20.0, 3.0)),
    pick(
        DIRECTION,
        "Sentido da vazão",
        "Sentido da vazão",
        &[("ignored", "Ignorar"), (SIGNED, "Considerar")],
    ),
    point(LOWEST_FLOW, "Vazão mínima", 0.0),
    point(HIGHEST_FLOW, "Vazão máxima", 10.0),
    volts(LOWEST_VOLTS, "Tensão na vazão mínima", "Tensão em q1", 0.0),
    volts(
        HIGHEST_VOLTS,
        "Tensão na vazão máxima",
        "Tensão em q2",
        10.0,
    ),
];

const fn part(
    part: &'static str,
    sheets: &'static [&'static str],
    params: &'static [Param],
) -> PartParams {
    PartParams {
        part,
        sheets,
        params,
        faults: &[],
    }
}

pub(super) const PARTS: &[PartParams] = &[
    part("HMANO", &["FS251"], &[]),
    part("HMAND", &["FS252"], &[]),
    part(
        "HPIND",
        &["FS253"],
        &[of_sheet(
            SWITCH_PRESSURE,
            "Pressão de comutação",
            ("MPa", -0.1, 40.0, 3.0),
        )],
    ),
    part(
        "HVAZ",
        &["FS256"],
        &[
            resistance(0.001),
            pick(
                SHOWS,
                "Mostra",
                "",
                &[("flow", "Vazão instantânea"), (TOTAL, "Total de óleo")],
            ),
        ],
    ),
    part("HVAZM", &["FS257"], WITH_MOTOR),
];
