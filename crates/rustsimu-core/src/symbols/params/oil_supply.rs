//! O que dá, guarda e trata o óleo: rotação e cilindrada, pressões máximas, fugas, resistências,
//! acumuladores e temperaturas.

use super::actuators::{DISPLACEMENT, EXTERNAL_TORQUE, FRICTION, INERTIA, LEAKAGE};
use super::air::{number, STROKE, VOLUME};
use super::flow::{CRACKING_PRESSURE, PRESSURE_BAND};
use super::supply::{CLOGGED, PRECHARGE};
use super::{Fault, Kind, Param, PartParams};

/// A que velocidade a bomba roda (1/min). Negativa, roda ao contrário.
pub const ROTATION: &str = "rotation";
/// A pressão a que a bomba deixa de dar óleo.
pub const MAX_PRESSURE: &str = "max_pressure";
/// A parte da cilindrada que se usa (%).
pub const FLOW_RATIO: &str = "flow_ratio";
/// O que a bomba dá, quando não se diz a rotação e a cilindrada (l/min).
pub const PUMP_FLOW: &str = "pump_flow";
/// A pressão que se perde a passar (bar·min²/l²).
pub const RESISTANCE: &str = "hydraulic_resistance";
/// Se uma bomba-motor recebe ou dá força.
pub const MODE: &str = "mode";
pub const AS_MOTOR: &str = "motor";
/// Quantas vezes uma área é a outra.
pub const RATIO: &str = "ratio";
/// A pressão do óleo que rebenta o disco (bar).
pub const BURST_PRESSURE: &str = "burst_pressure";
/// A parte do curso que se usa (%).
pub const STROKE_PART: &str = "stroke_part";
/// A diferença de pressão que a mola do sensor de carga pede (MPa).
pub const SPRING: &str = "spring_preload";
/// A pressão a que a bomba deixa de dar tudo (MPa).
pub const SET_PRESSURE: &str = "set_pressure";
/// Quanto a bomba demora a mudar de cilindrada (s).
pub const TIME: &str = "time_constant";
/// A limitadora do sinal de carga (MPa).
pub const LOAD_LIMIT: &str = "load_limit";
/// Os da bomba de cilindrada fixa de uma central.
pub const SECOND_DISPLACEMENT: &str = "displacement_2";
pub const SECOND_LEAKAGE: &str = "leakage_2";
/// O expoente politrópico do gás de um acumulador.
pub const POLYTROPIC: &str = "polytropic";
/// A temperatura a que o óleo sai de um permutador (°C).
pub const OUTLET_TEMPERATURE: &str = "outlet_temperature";
/// A pressão a partir da qual um multiplicador trabalha (MPa).
pub const START_PRESSURE: &str = "start_pressure";
/// A resistência de um filtro entupido (bar·min²/l²).
pub const CLOGGED_RESISTANCE: &str = "clogged_resistance";

/// Um ajuste com o nome da ficha.
const fn of_sheet(
    key: &'static str,
    name: &'static str,
    range: (f64, f64, f64),
    unit: &'static str,
) -> Param {
    number(key, name, name, (unit, range.0, range.1, range.2))
}

/// Um ajuste só nosso.
const fn own(
    key: &'static str,
    name: &'static str,
    range: (f64, f64, f64),
    unit: &'static str,
) -> Param {
    number(key, name, "", (unit, range.0, range.1, range.2))
}

const fn rotation(start: f64) -> Param {
    of_sheet(ROTATION, "Rotação", (0.0, 5000.0, start), "1/min")
}

const fn displacement(
    key: &'static str,
    name: &'static str,
    min: f64,
    max: f64,
    start: f64,
) -> Param {
    number(
        key,
        name,
        "Deslocamento volumétrico",
        ("cm3", min, max, start),
    )
}

const fn pump_displacement(max: f64) -> Param {
    displacement(DISPLACEMENT, "Deslocamento volumétrico", 0.1, max, 1.6)
}

const fn inside_leakage(start: f64) -> Param {
    of_sheet(
        LEAKAGE,
        "Vazamento interno",
        (0.0, 10.0, start),
        "l/(min.bar)",
    )
}

const fn leakage(key: &'static str, name: &'static str, min: f64, start: f64) -> Param {
    number(key, name, "Vazamento", ("l/(min.bar)", min, 10.0, start))
}

const fn max_pressure(min: f64) -> Param {
    of_sheet(MAX_PRESSURE, "Pressão máxima", (min, 40.0, 6.0), "MPa")
}

const fn opens(key: &'static str, name: &'static str, max: f64, start: f64) -> Param {
    number(key, name, "Pressão de abertura", ("MPa", 0.0, max, start))
}

const fn band(start: f64) -> Param {
    let name = "Faixa de regulação da pressão";
    of_sheet(PRESSURE_BAND, name, (0.01, 10.0, start), "MPa")
}

const fn spring(start: f64) -> Param {
    of_sheet(SPRING, "Pré-carga da mola", (0.1, 10.0, start), "MPa")
}

pub(super) const fn resistance(start: f64) -> Param {
    of_sheet(
        RESISTANCE,
        "Resistência hidráulica",
        (1e-6, 1000.0, start),
        "bar.min2/l2",
    )
}

const FLOW_PART: Param = of_sheet(FLOW_RATIO, "Razão de vazões", (0.0, 100.0, 100.0), "%");
const GAS_VOLUME: Param = of_sheet(VOLUME, "Volume", (0.01, 100.0, 0.32), "l");
const GAS_PRESSURE: Param = of_sheet(PRECHARGE, "Pressão de pré-carga", (0.0, 40.0, 1.0), "MPa");

const UNIT: &[Param] = &[
    opens(CRACKING_PRESSURE, "Pressão de abertura", 40.0, 6.0),
    band(1.0),
    resistance(0.1),
    rotation(1450.0),
    pump_displacement(5000.0),
    inside_leakage(0.002),
];
const SIMPLE_UNIT: &[Param] = &[
    of_sheet(PUMP_FLOW, "Vazão fornecida", (0.0, 500.0, 2.0), "l/min"),
    max_pressure(0.0),
    inside_leakage(0.0),
];
const PUMP: &[Param] = &[
    rotation(1320.0),
    pump_displacement(10_000.0),
    max_pressure(0.1),
    inside_leakage(0.0),
];
const VARIABLE_PUMP: &[Param] = &[
    rotation(1320.0),
    pump_displacement(10_000.0),
    FLOW_PART,
    max_pressure(0.01),
    inside_leakage(0.0),
];
const PUMP_MOTOR: &[Param] = &[
    Param {
        key: MODE,
        name: "Modo de operação",
        sheet_name: "Modo de operação",
        kind: Kind::Choice {
            options: &[("pump", "Bomba"), (AS_MOTOR, "Motor")],
            start: 0,
        },
    },
    of_sheet(ROTATION, "Rotação", (-5000.0, 5000.0, 1450.0), "1/min"),
    FLOW_PART,
    of_sheet(MAX_PRESSURE, "Pressão máxima", (1.0, 400.0, 160.0), "bar"),
    of_sheet(
        DISPLACEMENT,
        "Deslocamento volumétrico",
        (0.001, 5.0, 0.008),
        "l",
    ),
    leakage(LEAKAGE, "Vazamento", 0.0, 0.01),
    of_sheet(
        EXTERNAL_TORQUE,
        "Torque externo",
        (-1000.0, 1000.0, 0.0),
        "N.m",
    ),
    of_sheet(FRICTION, "Atrito", (0.001, 100.0, 0.0108), "N.m.s/rad"),
    of_sheet(
        INERTIA,
        "Momento de inércia",
        (0.0001, 10.0, 0.0001),
        "kg.m2",
    ),
];
const VANE_PUMP: &[Param] = &[
    own(PUMP_FLOW, "Vazão máxima", (0.1, 500.0, 10.0), "l/min"),
    own(SET_PRESSURE, "Pressão de ajuste", (0.5, 40.0, 6.0), "MPa"),
    own(
        PRESSURE_BAND,
        "Faixa de regulação da pressão",
        (0.01, 10.0, 0.5),
        "MPa",
    ),
    own(LEAKAGE, "Vazamento", (0.0, 10.0, 0.01), "l/(min.bar)"),
    own(TIME, "Constante de tempo", (0.001, 10.0, 0.05), "s"),
];
const AIR_PUMP: &[Param] = &[
    of_sheet(
        DISPLACEMENT,
        "Deslocamento volumétrico",
        (0.01, 10_000.0, 0.5),
        "cm3",
    ),
    number(
        RATIO,
        "Relação entre as áreas",
        "Relação 1 para",
        ("", 0.1, 1000.0, 28.0),
    ),
    of_sheet(
        BURST_PRESSURE,
        "Pressão de ruptura",
        (0.1, 1000.0, 160.0),
        "bar",
    ),
    number(
        STROKE_PART,
        "Parte do curso que se usa",
        "Curso total (%)",
        ("%", 0.1, 100.0, 100.0),
    ),
    of_sheet(STROKE, "Curso total", (1.0, 1000.0, 50.0), "mm"),
];

const VARIABLE: &str = "Deslocamento volumétrico de P1";
const FIXED: Param = displacement(
    SECOND_DISPLACEMENT,
    "Deslocamento volumétrico de P2",
    0.0,
    10_000.0,
    4.7368,
);
const FIXED_LEAKAGE: &str = "Vazamento de P2";
const FIXED_OPENS: Param = opens(CRACKING_PRESSURE, "Pressão de abertura em P2", 40.0, 5.0);

const PACK_WITH_CUTOFF: &[Param] = &[
    rotation(950.0),
    displacement(DISPLACEMENT, VARIABLE, 0.0, 10_000.0, 5.3684),
    leakage(LEAKAGE, "Vazamento de P1", 0.0001, 0.0075),
    spring(1.05),
    max_pressure(0.1),
    band(0.1),
    of_sheet(TIME, "Constante de tempo", (0.001, 10.0, 0.02), "s"),
    FIXED,
    leakage(SECOND_LEAKAGE, FIXED_LEAKAGE, 0.0001, 0.01375),
    FIXED_OPENS,
];
const PACK: &[Param] = &[
    rotation(910.0),
    displacement(DISPLACEMENT, VARIABLE, 0.0, 10_000.0, 5.6044),
    opens(
        LOAD_LIMIT,
        "Pressão de abertura no sinal de carga",
        40.0,
        5.0,
    ),
    spring(1.17),
    leakage(LEAKAGE, "Vazamento de P1", 0.0001, 0.028_333),
    displacement(
        SECOND_DISPLACEMENT,
        "Deslocamento volumétrico de P2",
        0.0,
        10_000.0,
        4.5055,
    ),
    FIXED_OPENS,
    leakage(SECOND_LEAKAGE, FIXED_LEAKAGE, 0.0001, 0.003_333),
];
const STEERING: &[Param] = &[
    of_sheet(EXTERNAL_TORQUE, "Torque externo", (-10.0, 10.0, 0.0), "N.m"),
    of_sheet(
        DISPLACEMENT,
        "Deslocamento volumétrico",
        (0.0, 10_000.0, 32.0),
        "cm3",
    ),
    resistance(0.1),
];
const ACCUMULATOR: &[Param] = &[
    GAS_VOLUME,
    GAS_PRESSURE,
    of_sheet(POLYTROPIC, "Expoente politrópico", (0.5, 3.0, 1.4), ""),
];
const ACCUMULATOR_BLOCK: &[Param] = &[
    GAS_PRESSURE,
    GAS_VOLUME,
    opens(CRACKING_PRESSURE, "Pressão de abertura", 35.0, 8.0),
];
const INTENSIFIER: &[Param] = &[
    own(RATIO, "Relação entre as pressões", (1.1, 20.0, 4.0), ""),
    own(START_PRESSURE, "Pressão de início", (0.1, 10.0, 2.0), "MPa"),
    own(LEAKAGE, "Vazamento", (0.0, 1.0, 0.0005), "l/(min.bar)"),
];

const fn outlet_temperature(start: f64) -> Param {
    own(
        OUTLET_TEMPERATURE,
        "Temperatura de saída",
        (5.0, 90.0, start),
        "°C",
    )
}

const CLOGGED_FILTER: &[Fault] = &[Fault {
    key: CLOGGED,
    name: "Filtro entupido",
    sheet_name: "",
    excludes: &[],
    params: &[own(
        CLOGGED_RESISTANCE,
        "Resistência do filtro entupido",
        (1e-6, 1000.0, 1.0),
        "bar.min2/l2",
    )],
}];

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
    part("HUNID", &["FS125"], UNIT),
    part("HUNIS", &["FS126"], SIMPLE_UNIT),
    part("HBOMB", &["FS127"], PUMP),
    part("HBOMV", &["FS128"], VARIABLE_PUMP),
    part("HBMOT", &["FS129"], PUMP_MOTOR),
    part("HBPAL", &["FS131"], VANE_PUMP),
    part("HBPNE", &["FS132"], AIR_PUMP),
    part("HCLS2", &["FS133"], PACK_WITH_CUTOFF),
    part("HCLS1", &["FS134"], PACK),
    part("HDIRD", &["FS135"], STEERING),
    part("HDIRS", &["FS136"], STEERING),
    part("HTANQ", &["FS137"], &[]),
    part("HMANG", &["FS138"], &[resistance(0.1)]),
    part("HACUG", &["FS139"], ACCUMULATOR),
    part("HACUM", &["FS140"], ACCUMULATOR),
    part("HACBL", &["FS141"], ACCUMULATOR_BLOCK),
    PartParams {
        part: "HFILT",
        sheets: &["FS142"],
        params: &[resistance(0.001)],
        faults: CLOGGED_FILTER,
    },
    part(
        "HARRE",
        &["FS143"],
        &[resistance(0.001), outlet_temperature(35.0)],
    ),
    part(
        "HAQUE",
        &["FS144"],
        &[resistance(0.001), outlet_temperature(45.0)],
    ),
    part("HMULT", &["FS145"], INTENSIFIER),
    part("HDIS3", &["FS146"], &[resistance(0.04)]),
    part("HDIS4", &["FS147"], &[resistance(0.04)]),
    part("HDISM", &["FS148"], &[resistance(0.04)]),
];
