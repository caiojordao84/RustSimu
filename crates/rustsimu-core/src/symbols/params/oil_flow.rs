//! O bloqueio e a pressão do óleo: molas, faixas, resistências, áreas, cursos e o que nelas se
//! avaria.

use super::air::{number, OPENING};
use super::flow::{
    fault as stuck, AREA_RATIO, CRACKING_PRESSURE, HYSTERESIS, NOMINAL_PRESSURE, PRESSURE_BAND,
    STUCK_CLOSED, STUCK_OPEN, SWITCH_PRESSURE,
};
use super::meters::{OFF_SCALE, SLOPE, ZERO_OFFSET};
use super::oil_supply::{resistance, RESISTANCE, SPRING};
use super::{Fault, Kind, Param, PartParams};
use crate::model::SchematicItem;
use crate::symbols::pneu::classe::fluidsim_class_of;
use crate::symbols::pneu::hidraulica as h;

/// A resistência da retenção que uma limitadora ou um contrabalanço tem ao lado.
pub const CHECK_RESISTANCE: &str = "check_resistance";
/// O que passa por uma válvula fechada (l/(min·bar)).
pub const VALVE_LEAKAGE: &str = "valve_leakage";
/// O estágio de comando de uma pilotada.
pub const PILOT_OPENS: &str = "pilot_cracking_pressure";
pub const PILOT_BAND: &str = "pilot_pressure_band";
pub const PILOT_RESISTANCE: &str = "pilot_resistance";
pub const PILOT_LEAKAGE: &str = "pilot_leakage";
/// O bocal por onde o óleo chega ao comando (mm).
pub const NOZZLE: &str = "nozzle_diameter";
/// Quanto a saída de uma redutora sobe entre fechar a entrada e abrir para T.
pub const TRANSITION: &str = "transition_pressure";
/// A limitadora do ramal B.
pub const SECOND_OPENS: &str = "cracking_pressure_2";
pub const SECOND_BAND: &str = "pressure_band_2";
pub const SECOND_RESISTANCE: &str = "hydraulic_resistance_2";
/// As passagens de uma válvula de prioridade.
pub const TO_EXCESS: &str = "resistance_p_ef";
pub const PILOT_ORIFICE: &str = "resistance_cf";
pub const LOAD_ORIFICE: &str = "resistance_ls";
/// A pressão com a alavanca toda inclinada, e quanto cada uma está (%, para a direita).
pub const FULL_PRESSURE: &str = "full_pressure";
pub const TILT: &str = "tilt_1";
pub const SECOND_TILT: &str = "tilt_2";
/// Se um cartucho tem limitador, a parte do curso que ele deixa (%) e as áreas (cm²).
pub const LIMITER: &str = "stroke_limiter";
const LIMITED: &str = "limited";
pub const STROKE_LIMIT: &str = "stroke_limit";
pub const AREA_A: &str = "area_a";
pub const AREA_B: &str = "area_b";
/// O que se avaria numa válvula de corte.
pub const LEVER_TURNED: &str = "lever_turned";
pub const ALWAYS_OPEN: &str = "always_open";
pub const ALWAYS_CLOSED: &str = "always_closed";

const OPENS: &str = "Pressão de abertura";
const BAND: &str = "Faixa de regulação da pressão";
const NOMINAL: &str = "Pressão nominal";
const RESISTS: &str = "Resistência hidráulica";
const LEAKS: &str = "Vazamento";

/// Uma pressão (MPa) com este nome no programa e este na ficha.
const fn pressure(
    key: &'static str,
    name: &'static str,
    sheet_name: &'static str,
    start: f64,
) -> Param {
    number(key, name, sheet_name, ("MPa", 0.0, 40.0, start))
}

const fn band_named(key: &'static str, name: &'static str, start: f64) -> Param {
    number(key, name, BAND, ("MPa", 0.01, 10.0, start))
}

const fn resists(
    key: &'static str,
    name: &'static str,
    sheet_name: &'static str,
    start: f64,
) -> Param {
    number(key, name, sheet_name, ("bar.min2/l2", 1e-6, 1000.0, start))
}

const fn leaks(key: &'static str, name: &'static str) -> Param {
    number(key, name, LEAKS, ("l/(min.bar)", 0.0, 100.0, 0.0))
}

const fn percent(key: &'static str, name: &'static str, sheet_name: &'static str) -> Param {
    number(key, name, sheet_name, ("%", 0.0, 100.0, 100.0))
}

const fn area(key: &'static str, name: &'static str, start: f64) -> Param {
    number(key, name, name, ("cm2", 0.1, 100.0, start))
}

const fn opens(start: f64) -> Param {
    pressure(CRACKING_PRESSURE, OPENS, OPENS, start)
}

const fn nominal(start: f64) -> Param {
    pressure(NOMINAL_PRESSURE, NOMINAL, NOMINAL, start)
}

/// A diferença que um compensador mantém: na ficha, umas vezes a pressão de abertura e outras a
/// nominal.
const fn difference(sheet_name: &'static str, start: f64) -> Param {
    pressure(NOMINAL_PRESSURE, "Diferença de pressão", sheet_name, start)
}

const fn band(start: f64) -> Param {
    band_named(PRESSURE_BAND, BAND, start)
}

const fn check(start: f64) -> Param {
    resists(CHECK_RESISTANCE, "Resistência da retenção", RESISTS, start)
}

const RATIO: Param = number(
    AREA_RATIO,
    "Razão entre as áreas do piloto e da esfera",
    "Razão entre áreas",
    ("", 0.1, 10.0, 3.3),
);
const PILOT_RATIO: Param = number(
    AREA_RATIO,
    "Razão entre as áreas de X e de P",
    "Razão entre áreas",
    ("", 0.1, 10.0, 3.0),
);

const PILOTED: &[Param] = &[RATIO, resistance(0.093)];
const PILOTED_SPRING: &[Param] = &[opens(0.2), band(0.864), RATIO, resistance(0.093)];
const TWO_STAGES: &[Param] = &[opens(3.5), band(3.5), resistance(0.08)];
const COUNTERBALANCE: &[Param] = &[
    opens(3.0),
    band(1.0),
    resistance(0.1),
    PILOT_RATIO,
    check(0.1),
];
const REDUCER: &[Param] = &[nominal(1.0), band(0.2), resistance(0.1)];
const UPSTREAM: &[Param] = &[difference(OPENS, 0.4), band(0.15), resistance(0.06)];
const DOWNSTREAM: &[Param] = &[difference(OPENS, 0.02), band(0.018), resistance(0.058)];
const OPEN_CENTRE: &[Param] = &[difference(OPENS, 0.4), band(0.15), resistance(0.058)];
const COMPENSATOR: &[Param] = &[difference(NOMINAL, 1.0), band(0.2), resistance(0.1)];

const PILOT_OPENS_AT: Param = pressure(PILOT_OPENS, "Pressão de abertura do comando", OPENS, 1.0);
const fn pilot_resists(start: f64) -> Param {
    resists(PILOT_RESISTANCE, "Resistência do comando", RESISTS, start)
}
const PILOT_REGULATES: Param = band_named(PILOT_BAND, "Faixa de regulação do comando", 0.1);
const PILOT_LEAKS: Param = leaks(PILOT_LEAKAGE, "Vazamento do comando");
const NOZZLE_SIZE: Param = number(
    NOZZLE,
    "Diâmetro do bocal",
    "Diâmetro",
    ("mm", 0.001, 100.0, 0.5),
);

const REMOTE: &[Param] = &[
    PILOT_OPENS_AT,
    pilot_resists(1.0),
    PILOT_REGULATES,
    PILOT_LEAKS,
    opens(0.55),
    resistance(0.3),
    band(0.7),
    leaks(VALVE_LEAKAGE, LEAKS),
    NOZZLE_SIZE,
];
const PILOTED_REDUCER: &[Param] = &[
    PILOT_OPENS_AT,
    pilot_resists(0.1),
    PILOT_REGULATES,
    PILOT_LEAKS,
    nominal(0.1),
    resistance(0.15),
    leaks(VALVE_LEAKAGE, LEAKS),
    number(PRESSURE_BAND, BAND, BAND, ("MPa", 0.01, 40.0, 0.5)),
    number(
        TRANSITION,
        "Faixa de pressão de transição",
        "Faixa de pressão de transição",
        ("MPa", -5.0, 5.0, 0.0),
    ),
    NOZZLE_SIZE,
];

const PRIORITY: &[Param] = &[
    pressure(SPRING, "Pré-carga da mola", "Pré-carga da mola", 0.8),
    band(0.24),
    resists(
        RESISTANCE,
        "Resistência de P para CF",
        "Resistência hidráulica P–CF",
        0.9,
    ),
    resists(
        TO_EXCESS,
        "Resistência de P para EF",
        "Resistência hidráulica P–EF",
        0.9,
    ),
    resists(
        PILOT_ORIFICE,
        "Resistência do bocal de comando em CF",
        "Resistência hidráulica CF",
        10.0,
    ),
    // A ficha dá 1450, acima do máximo de 1000 que ela própria escreve.
    number(
        LOAD_ORIFICE,
        "Resistência do bocal de CF para LS",
        "Resistência hidráulica LS–EF",
        ("bar.min2/l2", 1e-6, 10_000.0, 1450.0),
    ),
];

const fn tilt(key: &'static str, name: &'static str) -> Param {
    number(
        key,
        name,
        "Deslocamento volumétrico",
        ("%", -100.0, 100.0, 0.0),
    )
}

const JOYSTICK: &[Param] = &[
    pressure(FULL_PRESSURE, "Pressão máxima", "Pressão máxima", 1.5),
    tilt(TILT, "Inclinação da alavanca do canal 1"),
    tilt(SECOND_TILT, "Inclinação da alavanca do canal 2"),
];
const SHOCK: &[Param] = &[
    pressure(CRACKING_PRESSURE, "Pressão de abertura em A", OPENS, 3.0),
    band_named(PRESSURE_BAND, "Faixa de regulação em A", 3.8),
    resists(RESISTANCE, "Resistência hidráulica em A", RESISTS, 0.08),
    pressure(SECOND_OPENS, "Pressão de abertura em B", OPENS, 3.0),
    band_named(SECOND_BAND, "Faixa de regulação em B", 3.8),
    resists(
        SECOND_RESISTANCE,
        "Resistência hidráulica em B",
        RESISTS,
        0.08,
    ),
];

const WITH_LIMITER: Param = Param {
    key: LIMITER,
    name: "Tipo",
    sheet_name: "Tipo",
    kind: Kind::Choice {
        options: &[
            ("free", "Sem limitador de curso"),
            (LIMITED, "Com limitador de curso"),
        ],
        start: 0,
    },
};
const STROKE: Param = percent(STROKE_LIMIT, "Curso máximo", "Curso máximo");
const OPENING_CARTRIDGE: &[Param] = &[
    WITH_LIMITER,
    STROKE,
    opens(0.5),
    area(AREA_A, "Área A", 6.0),
    area(AREA_B, "Área B", 3.0),
    band(0.05),
    resistance(0.01),
];
const CLOSING_CARTRIDGE: &[Param] = &[
    WITH_LIMITER,
    STROKE,
    pressure(
        CRACKING_PRESSURE,
        "Pressão de fechamento",
        "Pressão de abertura",
        0.5,
    ),
    area(AREA_A, "Área", 6.0),
    band(0.05),
    resistance(0.01),
];

const SCALE: &[Param] = &[
    number(
        ZERO_OFFSET,
        "Desvio de zero",
        "Desvio de zero",
        ("MPa", -40.0, 40.0, 0.0),
    ),
    number(SLOPE, "Inclinação", "Inclinação", ("", 0.0, 10.0, 0.5)),
];
const SCALE_CHANGED: Fault = Fault {
    params: SCALE,
    ..stuck(OFF_SCALE, "Alteração da escala linear", &[])
};

const SHUT_OFF_FAULTS: &[Fault] = &[
    stuck(LEVER_TURNED, "Alavanca girada 90°", &[]),
    stuck(ALWAYS_OPEN, "Passagem sempre aberta", &[ALWAYS_CLOSED]),
    stuck(ALWAYS_CLOSED, "Passagem sempre fechada", &[ALWAYS_OPEN]),
];
const RELIEF_FAULTS: &[Fault] = &[SCALE_CHANGED];
const RELIEF_CHECK_FAULTS: &[Fault] = &[
    stuck(STUCK_CLOSED, "Retenção travada fechada", &[STUCK_OPEN]),
    stuck(STUCK_OPEN, "Retenção travada aberta", &[STUCK_CLOSED]),
    SCALE_CHANGED,
];

const fn failing(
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

const fn part(
    part: &'static str,
    sheets: &'static [&'static str],
    params: &'static [Param],
) -> PartParams {
    failing(part, sheets, params, &[])
}

const fn in_bar(key: &'static str, name: &'static str, max: f64) -> Param {
    number(key, name, name, ("bar", 0.0, max, 5.0))
}

pub(super) const PARTS: &[PartParams] = &[
    failing(
        "HCORT",
        &["FS177"],
        &[percent(OPENING, "Abertura", "Abertura"), resistance(0.1)],
        SHUT_OFF_FAULTS,
    ),
    part("HRETN", &["FS178"], &[resistance(0.09)]),
    part(
        "HRETM",
        &["FS179"],
        &[opens(0.6), band(0.864), resistance(0.09)],
    ),
    part("HRPA", &["FS180"], PILOTED),
    part("HRPAM", &["FS181"], PILOTED_SPRING),
    part(
        "HRPAY",
        &["FS182"],
        &[
            in_bar(CRACKING_PRESSURE, OPENS, 400.0),
            in_bar(PRESSURE_BAND, BAND, 100.0),
            number(
                AREA_RATIO,
                "Razão de áreas X / B",
                "Razão de áreas X / B",
                ("", 0.1, 10.0, 3.0),
            ),
            resistance(0.01),
        ],
    ),
    part("HRDP", &["FS183"], &[resistance(0.093), RATIO]),
    part("HRDPM", &["FS184"], &[opens(0.2), resistance(0.093), RATIO]),
    part("HRPF", &["FS185"], PILOTED),
    part("HRPFM", &["FS186"], PILOTED_SPRING),
    part("HALT", &["FS187"], &[resistance(0.09)]),
    part("HDPR", &["FS188"], &[resistance(0.09)]),
    failing(
        "HLIMP",
        &["FS189"],
        &[opens(3.0), band(3.8), resistance(0.17)],
        RELIEF_FAULTS,
    ),
    failing(
        "HLIMD",
        &["FS190"],
        &[opens(3.0), band(3.5), resistance(0.08), check(0.06)],
        RELIEF_CHECK_FAULTS,
    ),
    part(
        "HLIMB",
        &["FS191"],
        &[
            pressure(CRACKING_PRESSURE, OPENS, NOMINAL, 3.0),
            band(3.5),
            resistance(0.09),
            check(0.7),
        ],
    ),
    part(
        "HLIM2",
        &["FS192"],
        &[
            opens(10.0),
            resistance(0.16),
            leaks(VALVE_LEAKAGE, LEAKS),
            band(2.3),
        ],
    ),
    part("HCB1", &["FS193"], COUNTERBALANCE),
    part("HCB2", &["FS194"], COUNTERBALANCE),
    part("HSEQ1", &["FS195"], &[opens(3.0), band(0.7)]),
    part(
        "HSEQ2",
        &["FS196"],
        &[opens(3.0), band(0.7), resistance(0.1)],
    ),
    part("HPRI", &["FS197"], PRIORITY),
    part("HLPT", &["FS198"], TWO_STAGES),
    part("HLPY", &["FS199"], TWO_STAGES),
    part("HLPX", &["FS200"], REMOTE),
    part("HRP2F", &["FS201"], REDUCER),
    part("HRP2", &["FS202"], REDUCER),
    part(
        "HRP3",
        &["FS203"],
        &[nominal(3.0), band(1.9), resistance(0.1)],
    ),
    part("HRP3P", &["FS204"], PILOTED_REDUCER),
    part("HCM1", &["FS205"], UPSTREAM),
    part("HCM2", &["FS206"], UPSTREAM),
    part("HCJ1", &["FS207"], DOWNSTREAM),
    part("HCJ2", &["FS208"], DOWNSTREAM),
    part("HCA1", &["FS209"], OPEN_CENTRE),
    part("HCA2", &["FS210"], OPEN_CENTRE),
    part("HJOY", &["FS211"], JOYSTICK),
    part("HCHOQ", &["FS212"], SHOCK),
    part("HCOF", &["FS213"], COMPENSATOR),
    part("HCOFV", &["FS214"], COMPENSATOR),
    part("HCOA", &["FS215"], COMPENSATOR),
    part("HCOAV", &["FS216"], COMPENSATOR),
    part("HCARA", &["FS217"], OPENING_CARTRIDGE),
    part("HCARF", &["FS218"], CLOSING_CARTRIDGE),
    part(
        "HPRES",
        &["FS219"],
        &[
            number(
                SWITCH_PRESSURE,
                "Pressão de comutação",
                "Pressão de comutação",
                ("MPa", -0.1, 40.0, 3.0),
            ),
            number(
                HYSTERESIS,
                "Histerese",
                "Histerese",
                ("MPa", 0.0, 10.0, 0.0),
            ),
        ],
    ),
];

/// Se um cartucho tem o limitador de curso.
pub fn has_limiter(item: &SchematicItem) -> bool {
    super::choice(item, LIMITER) == Some(LIMITED)
}

/// O que valiam até à versão 10 da grelha: a limitadora e a retenção quase não perdiam pressão, a
/// limitadora abria toda em meio bar, e o pressostato voltava a 85 % do ajuste.
const OLD_RESISTANCE: f64 = 0.0005;
const OLD_BAND: f64 = 0.05;
const OLD_HYSTERESIS: f64 = 0.15;
/// Os ajustes que então valia uma peça com o valor vazio.
pub(super) const OLD_RELIEF: &str = "50 bar";
pub(super) const OLD_SWITCH: &str = "40 bar";

/// Os ajustes que uma pressão escrita no valor («50 bar») queria dizer.
pub(super) fn from_text(class: &str, value: &str) -> Option<Vec<(&'static str, f64)>> {
    let mpa = || Some(f64::from(h::pressao_kpa(value)?) / 1000.0);
    match class {
        h::LIMITADORA => Some(vec![
            (CRACKING_PRESSURE, mpa()?),
            (PRESSURE_BAND, OLD_BAND),
            (RESISTANCE, OLD_RESISTANCE),
        ]),
        h::PRESSOSTATO => {
            let mpa = mpa()?;
            let back = (mpa * OLD_HYSTERESIS * 1e6).round() / 1e6;
            Some(vec![(SWITCH_PRESSURE, mpa), (HYSTERESIS, back)])
        }
        _ => None,
    }
}

/// Uma retenção de um projeto antigo fica com a resistência que então tinha.
pub(crate) fn keep_old_check(item: &mut SchematicItem) {
    if fluidsim_class_of(item).is_some_and(|c| c == h::RETENCAO) {
        let known = item.params.entry(RESISTANCE.to_string());
        known.or_insert_with(|| OLD_RESISTANCE.to_string());
    }
}
