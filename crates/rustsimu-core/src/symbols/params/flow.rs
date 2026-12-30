//! O bloqueio, o caudal, a pressão e a comutação do ar: caudais nominais, aberturas, molas, áreas,
//! tempos, contagens e pressões de comutação.

use super::air::{number, NOMINAL_FLOW, OPENING};
use super::supply::{PRESSURE, REGULATOR_FLOW};
use super::{Fault, Kind, Param, PartParams};

/// O caudal nominal da retenção de uma reguladora de caudal, que passa livre (l/min).
pub const RETURN_FLOW: &str = "return_flow";
/// O caudal nominal de 2 para 3 de um escape rápido (l/min).
pub const EXHAUST_FLOW: &str = "exhaust_flow";
/// Os da segunda reguladora de uma dupla.
pub const SECOND_OPENING: &str = "opening_2";
pub const SECOND_FLOW: &str = "nominal_flow_2";
pub const SECOND_RETURN_FLOW: &str = "return_flow_2";
/// A pressão que começa a vencer a mola de uma retenção (MPa).
pub const CRACKING_PRESSURE: &str = "cracking_pressure";
/// Quanto a pressão varia até a passagem ir de um extremo ao outro (MPa).
pub const PRESSURE_BAND: &str = "pressure_band";
/// A área do piloto a dividir pela da esfera.
pub const AREA_RATIO: &str = "area_ratio";
/// A diferença de pressão que vence a mola de um compensador (MPa).
pub const NOMINAL_PRESSURE: &str = "nominal_pressure";
/// Os impulsos de um contador.
pub const COUNT: &str = "count";
/// O tempo de um temporizador (s).
pub const DELAY: &str = "delay";
/// Se um sensor de anel começa com um objeto à frente.
pub const OCCUPIED: &str = "occupied";
/// Se o contacto muda com pressão a mais ou a menos.
pub const SWITCH_KIND: &str = "switch_kind";
pub const VACUUM: &str = "vacuum";
/// A pressão a que o contacto muda, e quanto ela tem de voltar atrás (MPa).
pub const SWITCH_PRESSURE: &str = "switch_pressure";
pub const HYSTERESIS: &str = "hysteresis";
/// A retenção que não abre, e a que não fecha.
pub const STUCK_CLOSED: &str = "check_stuck_closed";
pub const STUCK_OPEN: &str = "check_stuck_open";

const FLOW_IN_SHEET: &str = "Vazão nominal normalizada";

const fn flow_named(
    key: &'static str,
    name: &'static str,
    sheet_name: &'static str,
    start: f64,
) -> Param {
    number(key, name, sheet_name, ("l/min", 0.1, 5000.0, start))
}

const fn flow(start: f64) -> Param {
    flow_named(NOMINAL_FLOW, "Vazão nominal", FLOW_IN_SHEET, start)
}

const fn opening(key: &'static str, name: &'static str) -> Param {
    number(key, name, "Abertura", ("%", 0.0, 100.0, 100.0))
}

const CRACKING: Param = number(
    CRACKING_PRESSURE,
    "Pressão de abertura",
    "Pressão de abertura",
    ("MPa", 0.0, 2.0, 0.1),
);

const BAND: Param = number(
    PRESSURE_BAND,
    "Faixa de regulação da pressão",
    "Faixa de regulação da pressão",
    ("MPa", 0.01, 1.0, 0.05),
);

const RATIO: Param = number(
    AREA_RATIO,
    "Razão entre as áreas do piloto e da esfera",
    "Razão entre áreas",
    ("", 0.1, 10.0, 3.3),
);

const PILOTED: &[Param] = &[RATIO, flow(108.0)];
const PILOTED_SPRING: &[Param] = &[CRACKING, BAND, RATIO, flow(108.0)];
const THROTTLE: &[Param] = &[opening(OPENING, "Abertura"), flow(100.0)];

const TIMER: &[Param] = &[
    number(
        DELAY,
        "Tempo de atraso",
        "Tempo de atraso",
        ("s", 0.1, 100.0, 3.0),
    ),
    flow(50.0),
];

const REGULATOR: &[Param] = &[
    number(
        PRESSURE,
        "Pressão de saída",
        "Pressão nominal",
        ("MPa", 0.0, 2.0, 0.4),
    ),
    BAND,
    flow_named(
        REGULATOR_FLOW,
        "Vazão nominal da reguladora",
        FLOW_IN_SHEET,
        300.0,
    ),
];

const COMPENSATOR: &[Param] = &[
    number(
        NOMINAL_PRESSURE,
        "Diferença de pressão",
        "Pressão nominal",
        ("MPa", 0.0, 2.0, 0.4),
    ),
    BAND,
    flow(300.0),
];

const fn switch_pressure(min: f64, start: f64) -> Param {
    number(
        SWITCH_PRESSURE,
        "Pressão de comutação",
        "Pressão de comutação",
        ("MPa", min, 2.0, start),
    )
}

const HYSTERESIS_BAND: Param = number(HYSTERESIS, "Histerese", "Histerese", ("MPa", 0.0, 1.0, 0.0));

const fn kind(start: usize) -> Param {
    Param {
        key: SWITCH_KIND,
        name: "Tipo",
        sheet_name: "Tipo",
        kind: Kind::Choice {
            options: &[("pressure", "Pressostato"), (VACUUM, "Vacuostato")],
            start,
        },
    }
}

pub(super) const fn fault(
    key: &'static str,
    name: &'static str,
    excludes: &'static [&'static str],
) -> Fault {
    Fault {
        key,
        name,
        sheet_name: name,
        excludes,
        params: &[],
    }
}

const CHECK_FAULTS: &[Fault] = &[
    fault(STUCK_CLOSED, "Retenção travada fechada", &[STUCK_OPEN]),
    fault(STUCK_OPEN, "Retenção travada aberta", &[STUCK_CLOSED]),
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
    part("PVS1", &["FS048"], &[flow(500.0)]),
    part(
        "PVS2",
        &["FS049"],
        &[
            flow_named(
                NOMINAL_FLOW,
                "Vazão nominal de 1 para 2",
                "Vazão nominal normalizada 1–2",
                300.0,
            ),
            flow_named(
                EXHAUST_FLOW,
                "Vazão nominal de 2 para 3",
                "Vazão nominal normalizada 2–3",
                550.0,
            ),
        ],
    ),
    part("PVS3", &["FS050"], &[flow(550.0)]),
    part("PRET", &["FS051"], &[flow(136.0)]),
    part("PRETM", &["FS052"], &[CRACKING, BAND, flow(136.0)]),
    part("PRETA", &["FS053"], PILOTED),
    part("PRETAM", &["FS054"], PILOTED_SPRING),
    part("PRETF", &["FS055"], PILOTED),
    part("PRETFM", &["FS056"], PILOTED_SPRING),
    part("PBOC", &["FS057"], &[flow(100.0)]),
    part("PEST", &["FS058"], THROTTLE),
    part("PORI", &["FS059"], &[flow(100.0)]),
    part("PORV", &["FS060"], THROTTLE),
    PartParams {
        part: "PVS4",
        sheets: &["FS061"],
        params: &[
            opening(OPENING, "Abertura"),
            flow_named(
                NOMINAL_FLOW,
                "Vazão nominal do estrangulador",
                FLOW_IN_SHEET,
                85.0,
            ),
            flow_named(
                RETURN_FLOW,
                "Vazão nominal da retenção",
                FLOW_IN_SHEET,
                110.0,
            ),
        ],
        faults: CHECK_FAULTS,
    },
    part(
        "PVS4D",
        &["FS062"],
        &[
            opening(OPENING, "Abertura de 1.1 para 2.1"),
            flow_named(
                NOMINAL_FLOW,
                "Vazão nominal do estrangulador, 1.1 para 2.1",
                FLOW_IN_SHEET,
                85.0,
            ),
            flow_named(
                RETURN_FLOW,
                "Vazão nominal da retenção, 2.1 para 1.1",
                FLOW_IN_SHEET,
                110.0,
            ),
            opening(SECOND_OPENING, "Abertura de 1.2 para 2.2"),
            flow_named(
                SECOND_FLOW,
                "Vazão nominal do estrangulador, 1.2 para 2.2",
                FLOW_IN_SHEET,
                85.0,
            ),
            flow_named(
                SECOND_RETURN_FLOW,
                "Vazão nominal da retenção, 2.2 para 1.2",
                FLOW_IN_SHEET,
                110.0,
            ),
        ],
    ),
    part(
        "PCNT",
        &["FS063"],
        &[
            number(COUNT, "Contagem", "Contagem", ("", 0.0, 9999.0, 3.0)),
            flow(60.0),
        ],
    ),
    part("PTNF", &["FS064"], TIMER),
    part("PTNA", &["FS065"], TIMER),
    part(
        "PANE",
        &["FS066"],
        &[Param {
            key: OCCUPIED,
            name: "Com objeto ao iniciar a simulação",
            sheet_name: "Acionado",
            kind: Kind::Switch(false),
        }],
    ),
    part("PVR2F", &["FS067"], REGULATOR),
    part("PVR2", &["FS068"], REGULATOR),
    part("PVRM", &["FS069"], REGULATOR),
    part("PVR3F", &["FS070"], REGULATOR),
    part("PVP1", &["FS071"], REGULATOR),
    part("PCOF", &["FS072"], COMPENSATOR),
    part("PCOFV", &["FS073"], COMPENSATOR),
    part("PCOA", &["FS074"], COMPENSATOR),
    part("PCOAV", &["FS075"], COMPENSATOR),
    part(
        "PSW1",
        &["FS076"],
        &[kind(0), switch_pressure(-0.1, 0.3), HYSTERESIS_BAND],
    ),
    part(
        "PVCS",
        &["FS077"],
        &[kind(1), switch_pressure(-0.1, -0.04), HYSTERESIS_BAND],
    ),
    part(
        "PEW",
        &["FS078"],
        &[switch_pressure(-2.0, 0.3), HYSTERESIS_BAND],
    ),
];
