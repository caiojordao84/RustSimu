//! O sinaleiro, as lâmpadas e os sinais sonoros.

use super::semiconductors::{choice, sheet};
use super::{Fault, Kind, Param, PartParams};

/// De onde vem a resistência de um sinaleiro ou de um zumbador.
pub const BY: &str = "by";
/// Do valor escrito ou da rede em que está, como sempre foi.
pub const BY_VALUE: &str = "value";
pub const BY_OHMS: &str = "ohms";
pub const BY_POWER: &str = "power";
pub const LOAD_OHMS: &str = "load_ohms";
pub const LEAST_VOLTS: &str = "least_volts";
pub const MODEL: &str = "model";
pub const WARMS: &str = "warms";
pub const VOLTS: &str = "rated_volts";
/// A potência e a resistência a frio de cada filamento.
pub const WATTS: [&str; 2] = ["rated_watts", "rated_watts_2"];
pub const COLD: [&str; 2] = ["cold", "cold_2"];

pub const OPEN: [&str; 2] = ["open", "open_2"];
pub const SHORTED: [&str; 2] = ["shorted", "shorted_2"];
pub const WRONG_VOLTS: &str = "wrong_volts";
pub const WRONG_WATTS: [&str; 2] = ["wrong_watts", "wrong_watts_2"];
pub const FAULT_VOLTS: &str = "fault_volts";
pub const FAULT_WATTS: [&str; 2] = ["fault_watts", "fault_watts_2"];
pub const POOR_CONTACT: &str = "poor_contact";
pub const CONTACT_OHMS: &str = "contact_ohms";
pub const LEAK: &str = "leak";
pub const LEAK_OHMS: &str = "leak_ohms";

const fn by(options: &'static [(&'static str, &'static str)]) -> Param {
    choice(BY, "Cálculo", options, 0)
}
const fn load(start: f64) -> [Param; 2] {
    [
        sheet(LOAD_OHMS, "Resistência", ("Ohm", 0.01, 1e4, start)),
        sheet(LEAST_VOLTS, "Tensão mínima", ("V", 0.1, 300., 5.)),
    ]
}
const fn model(start: usize) -> Param {
    Param {
        key: MODEL,
        name: "Modelo físico",
        sheet_name: "Modelo físico",
        kind: Kind::Choice {
            options: &[
                ("constant", "Resistência constante"),
                (WARMS, "Resistência dependente da temperatura"),
            ],
            start,
        },
    }
}
const fn volts(start: f64) -> Param {
    sheet(VOLTS, "Tensão nominal", ("V", 0.1, 400., start))
}
const fn watts(filament: usize, name: &'static str, start: f64) -> Param {
    super::air::number(
        WATTS[filament],
        name,
        "Potência nominal",
        ("W", 0.1, 10_000., start),
    )
}
const fn cold(filament: usize, name: &'static str) -> Param {
    super::air::number(
        COLD[filament],
        name,
        "Razão R fria / R quente",
        ("", 0.001, 1000., 0.1),
    )
}

const PILOT: &[Param] = &[
    by(&[
        (BY_VALUE, "Pelo valor escrito"),
        (BY_OHMS, "Pela resistência"),
        (BY_POWER, "Pela potência"),
    ]),
    load(193.5)[0],
    load(193.5)[1],
    model(0),
    volts(12.),
    watts(0, "Potência nominal", 5.),
    cold(0, "Razão R fria / R quente"),
];
const BUZZER: &[Param] = &[
    by(&[
        (BY_VALUE, "Pelo valor escrito"),
        (BY_OHMS, "Pela resistência"),
    ]),
    load(100.)[0],
    load(100.)[1],
];
const EARTHED: &[Param] = &[volts(230.), watts(0, "Potência nominal", 50.)];
const DOUBLE: &[Param] = &[
    model(1),
    volts(12.),
    watts(0, "Potência do filamento 1", 21.),
    cold(0, "R fria / R quente do filamento 1"),
    watts(1, "Potência do filamento 2", 5.),
    cold(1, "R fria / R quente do filamento 2"),
];

const fn fault(
    key: &'static str,
    name: &'static str,
    excludes: &'static [&'static str],
    params: &'static [Param],
) -> Fault {
    Fault {
        key,
        name,
        sheet_name: name,
        excludes,
        params,
    }
}
const BROKEN: Fault = fault(OPEN[0], "Filamento rompido", &[SHORTED[0]], &[]);
const SHORT: Fault = fault(SHORTED[0], "Curto-circuito", &[OPEN[0]], &[]);
const WRONG: Fault = fault(
    WRONG_VOLTS,
    "Tensão incorreta",
    &[],
    &[sheet(FAULT_VOLTS, "Tensão nominal", ("V", 0.1, 400., 30.))],
);
const CHANGED: Fault = fault(
    WRONG_WATTS[0],
    "Potência alterada",
    &[],
    &[sheet(
        FAULT_WATTS[0],
        "Potência nominal",
        ("W", 0.1, 10_000., 1.),
    )],
);
const POOR: Fault = fault(
    POOR_CONTACT,
    "Mau contato",
    &[],
    &[sheet(
        CONTACT_OHMS,
        "Resistência em série",
        ("Ohm", 0.001, 1000., 50.),
    )],
);
const PILOT_FAULTS: &[Fault] = &[BROKEN, SHORT, WRONG, CHANGED, POOR];
const EARTHED_FAULTS: &[Fault] = &[
    BROKEN,
    SHORT,
    WRONG,
    CHANGED,
    POOR,
    fault(
        LEAK,
        "Fuga pelo borne PE",
        &[],
        &[sheet(
            LEAK_OHMS,
            "Resistência para a fuga de corrente",
            ("Ohm", 1e-4, 1000., 1.),
        )],
    ),
];
const DOUBLE_FAULTS: &[Fault] = &[
    fault(OPEN[0], "Filamento 1 rompido", &[SHORTED[0]], &[]),
    fault(OPEN[1], "Filamento 2 rompido", &[SHORTED[1]], &[]),
    fault(
        WRONG_WATTS[0],
        "Potência 1 alterada",
        &[],
        &[sheet(
            FAULT_WATTS[0],
            "Potência nominal 1",
            ("W", 0.1, 10_000., 1.),
        )],
    ),
    fault(
        WRONG_WATTS[1],
        "Potência 2 alterada",
        &[],
        &[sheet(
            FAULT_WATTS[1],
            "Potência nominal 2",
            ("W", 0.1, 10_000., 1.),
        )],
    ),
    fault(SHORTED[0], "Curto no circuito 1", &[OPEN[0]], &[]),
    fault(SHORTED[1], "Curto no circuito 2", &[OPEN[1]], &[]),
];

#[rustfmt::skip]
pub(super) const PARTS: &[PartParams] = &[
    PartParams { part: "9008", sheets: &["FS423", "FS424"], params: PILOT, faults: PILOT_FAULTS },
    PartParams { part: "9011", sheets: &["FS427"], params: BUZZER, faults: &[] },
    PartParams { part: "9013", sheets: &["FS427"], params: BUZZER, faults: &[] },
    PartParams { part: "1122", sheets: &["FS425"], params: EARTHED, faults: EARTHED_FAULTS },
    PartParams { part: "1123", sheets: &["FS426"], params: DOUBLE, faults: DOUBLE_FAULTS },
];

/// Escrever um ajuste de um dos cálculos escolhe-o.
pub fn typical(part: &str, key: &str) -> Option<(&'static str, &'static str)> {
    let by = match key {
        LOAD_OHMS | LEAST_VOLTS => BY_OHMS,
        MODEL | VOLTS | "rated_watts" | "cold" => BY_POWER,
        _ => return None,
    };
    ["9008", "9011", "9013"].contains(&part).then_some((BY, by))
}
