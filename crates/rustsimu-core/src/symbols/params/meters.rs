//! Os medidores de ar: manómetros, indicador de pressão e medidores de vazão.

use super::air::{number, NOMINAL_FLOW};
use super::flow::SWITCH_PRESSURE;
use super::{Fault, Kind, Param, PartParams};

/// O manómetro descalibrado: o que lê a zero (MPa), e quanto sobe por cada MPa.
pub const OFF_SCALE: &str = "off_scale";
pub const ZERO_OFFSET: &str = "zero_offset";
pub const SLOPE: &str = "slope";
/// O que um medidor de vazão mostra: o que passa agora ou o que já passou.
pub const SHOWS: &str = "shows";
pub const TOTAL: &str = "total";

const GAUGE_FAULTS: &[Fault] = &[Fault {
    key: OFF_SCALE,
    name: "Escala alterada",
    sheet_name: "Alteração da escala linear",
    excludes: &[],
    params: &[
        number(
            ZERO_OFFSET,
            "Desvio de zero",
            "Desvio de zero",
            ("MPa", 0.0, 100.0, 0.5),
        ),
        number(SLOPE, "Inclinação", "Inclinação", ("", -10.0, 10.0, 1.0)),
    ],
}];

const INDICATOR: &[Param] = &[number(
    SWITCH_PRESSURE,
    "Pressão de comutação",
    "Pressão de comutação",
    ("MPa", -0.1, 2.0, 0.3),
)];

const FLOW_METER: &[Param] = &[
    number(
        NOMINAL_FLOW,
        "Vazão nominal",
        "Vazão nominal normalizada",
        ("l/min", 0.1, 5000.0, 2000.0),
    ),
    Param {
        key: SHOWS,
        name: "Mostra",
        sheet_name: "",
        kind: Kind::Choice {
            options: &[("flow", "Vazão instantânea"), (TOTAL, "Total de ar")],
            start: 0,
        },
    },
];

const fn part(
    part: &'static str,
    sheets: &'static [&'static str],
    params: &'static [Param],
    faults: &'static [Fault],
) -> PartParams {
    PartParams {
        part,
        sheets,
        params,
        faults,
    }
}

pub(super) const PARTS: &[PartParams] = &[
    part("152841", &["FS114"], &[], GAUGE_FAULTS),
    part("PMAND", &["FS115"], &[], &[]),
    part("PIND", &["FS116"], INDICATOR, &[]),
    part("PVAZ", &["FS119"], FLOW_METER, &[]),
    part("PVAZD", &["FS120"], FLOW_METER, &[]),
];
