//! As peças da rede sem ficha: alimentações com vários condutores, ponte retificadora,
//! transformador trifásico e fonte trifásica.

use super::electric::{hz, HENRIES, RMS, TURNS_2};
use super::semiconductors::{choice, series, BREAK, OPEN, SHORTED, WATTS};
use super::semiconductors::{milliamps, saturation, volts};
use super::{air::number, Fault, Param, PartParams};

/// A alimentação com um condutor interrompido, e qual.
pub const BROKEN: &str = "broken_wire";
pub const WIRE: &str = "wire";
/// Qual dos quatro díodos da ponte está interrompido, e qual em curto-circuito.
pub const WHICH_OPEN: &str = "open_diode";
pub const WHICH_SHORTED: &str = "shorted_diode";
/// Como se ligam os enrolamentos de um transformador trifásico.
pub const GROUP: &str = "group";
pub const DY11: &str = "dy11";
pub const YD11: &str = "yd11";
pub const DD0: &str = "dd0";

const MAINS: &[Param] = &[RMS, hz(1., 100., 50.)];

const fn broken(params: &'static [Param]) -> Fault {
    Fault {
        key: BROKEN,
        name: "Condutor interrompido",
        sheet_name: "Condutor interrompido",
        excludes: &[],
        params,
    }
}
const fn wire(options: &'static [(&'static str, &'static str)]) -> Param {
    named(WIRE, "Condutor", options)
}
const fn named(
    key: &'static str,
    name: &'static str,
    options: &'static [(&'static str, &'static str)],
) -> Param {
    Param {
        sheet_name: name,
        ..choice(key, name, options, 0)
    }
}

/// Os quatro díodos são iguais. A potência é a dos quatro.
const BRIDGE: &[Param] = &[
    WATTS,
    volts(0.7),
    milliamps(12.6),
    series(0.0341512),
    saturation(1e-15, 7.02767e-9),
    Param {
        sheet_name: BREAK.name,
        ..BREAK
    },
];
const fn which(key: &'static str) -> Param {
    named(
        key,
        "Diodo",
        &[("1", "1"), ("2", "2"), ("3", "3"), ("4", "4")],
    )
}
const BRIDGE_FAULTS: &[Fault] = &[
    Fault {
        key: OPEN,
        name: "Diodo interrompido",
        sheet_name: "Diodo interrompido",
        excludes: &[SHORTED],
        params: &[which(WHICH_OPEN)],
    },
    Fault {
        key: SHORTED,
        name: "Diodo em curto-circuito",
        sheet_name: "Diodo em curto-circuito",
        excludes: &[OPEN],
        params: &[which(WHICH_SHORTED)],
    },
];

const TRANSFORMER: &[Param] = &[
    named(
        GROUP,
        "Grupo de ligação",
        &[
            ("yy0", "Yy0 (estrela-estrela)"),
            (DD0, "Dd0 (triângulo-triângulo)"),
            (DY11, "Dy11 (triângulo-estrela)"),
            (YD11, "Yd11 (estrela-triângulo)"),
        ],
    ),
    HENRIES,
    number("turns_1", "Espiras 1", "Espiras 1", ("", 1e-3, 5e4, 600.)),
    number(TURNS_2, "Espiras 2", "Espiras 2", ("", 1e-3, 5e4, 600.)),
    number(
        "coupling",
        "Coeficiente de acoplamento",
        "Coeficiente de acoplamento",
        ("", 0., 1., 0.99),
    ),
    number(
        "winding",
        "Resistência do fio",
        "Resistência do fio",
        ("Ohm", 0.001, 10_000., 10.),
    ),
];

const SUPPLY: &[Param] = &[
    number(
        "min_rms",
        "Tensão eficaz mínima",
        "Tensão eficaz mínima",
        ("V", 10., 690., 90.),
    ),
    number(
        "min_hz",
        "Frequência CA mínima",
        "Frequência CA mínima",
        ("Hz", 10., 100., 30.),
    ),
    number("volts", "Tensão CC", "Tensão CC", ("V", 0., 400., 24.)),
    number("efficiency", "Rendimento", "Rendimento", ("", 0.1, 1., 0.9)),
];

/// Com uma só fase, o borne chama-se L.
const L: (&str, &str) = ("l1", "L");
const L1: (&str, &str) = ("l1", "L1");
const L2: (&str, &str) = ("l2", "L2");
const L3: (&str, &str) = ("l3", "L3");
const N: (&str, &str) = ("n", "N");
const PE: (&str, &str) = ("pe", "PE");

#[rustfmt::skip]
pub(super) const PARTS: &[PartParams] = &[
    PartParams { part: "3003", sheets: &["RS3003"], params: MAINS, faults: &[broken(&[wire(&[L, N])])] },
    PartParams { part: "3005", sheets: &["RS3005"], params: MAINS, faults: &[broken(&[wire(&[L1, L2, L3, PE])])] },
    PartParams { part: "3007", sheets: &["RS3007"], params: MAINS, faults: &[broken(&[wire(&[L1, L2, L3, N, PE])])] },
    PartParams { part: "3011", sheets: &["RS3011"], params: MAINS, faults: &[broken(&[wire(&[L, N, PE])])] },
    PartParams { part: "3013", sheets: &["RS3013"], params: BRIDGE, faults: BRIDGE_FAULTS },
    PartParams { part: "3017", sheets: &["RS3017"], params: TRANSFORMER, faults: &[] },
    PartParams { part: "3018", sheets: &["RS3018"], params: SUPPLY, faults: &[] },
];
