//! O caudal do óleo: aberturas, resistências, a mola que compensa a pressão e a razão de um
//! divisor.

use super::actuators::pick;
use super::air::{number, NOMINAL_FLOW, OPENING};
use super::flow::{fault as stuck, CRACKING_PRESSURE, PRESSURE_BAND, STUCK_CLOSED, STUCK_OPEN};
use super::oil_flow::{CHECK_RESISTANCE, SECOND_RESISTANCE};
use super::oil_supply::{resistance, SPRING};
use super::{Fault, Param, PartParams};

/// Como regula uma reguladora simples: com uma abertura, ou com um caudal certo.
pub const REGULATES: &str = "regulates";
pub const BY_OPENING: &str = "opening";
pub const BY_FLOW: &str = "flow";
/// Esse caudal (l/min).
pub const SET_FLOW: &str = "set_flow";
/// O compensador que não fecha nem abre.
pub const NO_COMPENSATION: &str = "no_compensation";
/// O que passa entre os dois ramais de um divisor (l/(min·bar)), quantas vezes o ramal A leva mais
/// do que o B, e a ligação que deixa chegar ao fim o cilindro que ficou para trás.
pub const BETWEEN: &str = "leakage_a_b";
pub const FLOW_RATIO_A_B: &str = "flow_ratio_a_b";
pub const SYNC_RESISTANCE: &str = "sync_resistance";

const fn opening() -> Param {
    number(OPENING, "Abertura", "Abertura", ("%", 0.0, 100.0, 100.0))
}

const RESISTS: &str = "Resistência hidráulica";

const fn resists(
    key: &'static str,
    name: &'static str,
    sheet_name: &'static str,
    start: f64,
) -> Param {
    number(key, name, sheet_name, ("bar.min2/l2", 1e-6, 1000.0, start))
}

const fn check(start: f64) -> Param {
    resists(CHECK_RESISTANCE, "Resistência da retenção", RESISTS, start)
}

const fn flow() -> Param {
    number(
        NOMINAL_FLOW,
        "Vazão nominal",
        "Vazão nominal",
        ("l/min", 0.0, 500.0, 1.0),
    )
}

const fn spring(max: f64, start: f64) -> Param {
    let name = "Pré-carga da mola";
    number(SPRING, name, name, ("MPa", 0.0, max, start))
}

const fn band(min: f64, start: f64) -> Param {
    let name = "Faixa de regulação da pressão";
    number(PRESSURE_BAND, name, name, ("MPa", min, 10.0, start))
}

const KIND: Param = pick(
    REGULATES,
    "Regula",
    "",
    &[
        (BY_OPENING, "Pela abertura"),
        (BY_FLOW, "Com vazão constante"),
    ],
);
const CONSTANT: Param = number(SET_FLOW, "Vazão constante", "", ("l/min", 0.0, 1000.0, 5.0));

const THROTTLE: &[Param] = &[opening(), resistance(0.19), KIND, CONSTANT];
const THROTTLE_WITH_CHECK: &[Param] = &[opening(), resistance(0.07), check(0.05), KIND, CONSTANT];
const TWO_WAY: &[Param] = &[flow(), spring(10.0, 0.6), band(0.01, 0.05), resistance(0.3)];
const TWO_WAY_WITH_CHECK: &[Param] = &[
    flow(),
    spring(10.0, 0.45),
    band(0.01, 0.05),
    resistance(0.4),
    check(0.08),
];
const THREE_WAY: &[Param] = &[flow(), spring(10.0, 0.5), band(0.01, 0.05), resistance(0.4)];

const RATIO: Param = number(
    FLOW_RATIO_A_B,
    "Razão entre a vazão de A e a de B",
    "Razão qA / qB",
    ("", 0.1, 10.0, 1.0),
);
const LEAKS: Param = number(
    BETWEEN,
    "Vazamento entre A e B",
    "Vazamento A–B",
    ("l/(min.bar)", 0.0, 100.0, 0.0),
);
const DIVIDER: &[Param] = &[
    resistance(0.375),
    resists(
        SECOND_RESISTANCE,
        "Resistência do compensador",
        RESISTS,
        0.537,
    ),
];
const COMBINER: &[Param] = &[resistance(0.01), LEAKS, RATIO, band(0.001, 0.025)];
const SYNCHRONIZER: &[Param] = &[
    resistance(0.01),
    LEAKS,
    RATIO,
    band(0.001, 0.025),
    resists(
        SYNC_RESISTANCE,
        "Resistência da ligação entre A e B",
        "",
        100.0,
    ),
];
const FLUSHING: &[Param] = &[
    spring(40.0, 0.25),
    resistance(0.08),
    number(
        CRACKING_PRESSURE,
        "Pressão de abertura",
        "Pressão de abertura",
        ("MPa", 0.0, 40.0, 0.5),
    ),
    resists(
        SECOND_RESISTANCE,
        "Resistência da limitadora",
        RESISTS,
        0.08,
    ),
];

const CHECK_CLOSED: Fault = stuck(STUCK_CLOSED, "Retenção travada fechada", &[STUCK_OPEN]);
const CHECK_OPEN: Fault = stuck(STUCK_OPEN, "Retenção travada aberta", &[STUCK_CLOSED]);
const COMPENSATOR: Fault = stuck(NO_COMPENSATION, "Falha da compensação de pressão", &[]);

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
    part("HBOC", &["FS220"], &[resistance(0.19)], &[]),
    part("HREGB", &["FS221"], THROTTLE, &[]),
    part("HORI", &["FS222"], &[resistance(0.19)], &[]),
    part("HORV", &["FS223"], &[opening(), resistance(0.19)], &[]),
    part(
        "HREGU",
        &["FS224"],
        THROTTLE_WITH_CHECK,
        &[CHECK_CLOSED, CHECK_OPEN],
    ),
    part("HRV2", &["FS225"], TWO_WAY, &[COMPENSATOR]),
    part(
        "HRV2R",
        &["FS226"],
        TWO_WAY_WITH_CHECK,
        &[CHECK_CLOSED, CHECK_OPEN, COMPENSATOR],
    ),
    part("HRV3", &["FS227"], THREE_WAY, &[]),
    part("HDIV", &["FS228"], DIVIDER, &[]),
    part("HDIVJ", &["FS229"], COMBINER, &[]),
    part("HDIVS", &["FS230"], SYNCHRONIZER, &[]),
    part("HLAV", &["FS231"], FLUSHING, &[]),
];
