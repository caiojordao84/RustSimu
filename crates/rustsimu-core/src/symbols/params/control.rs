//! As peças de controlo: os blocos em circuito e em diagrama, o comparador e as duas placas.

use super::actuators::{of_sheet, pick};
use super::air::number;
use super::lamps::LEAST_VOLTS;
use super::sensors::SUPPLY_OHMS;
use super::{Param, PartParams};

pub const OFFSET: &str = "offset";
/// Que parte da alimentação a saída alcança.
pub const EFFICIENCY: &str = "efficiency";
/// O ganho de um derivador (ms), de um integrador (1/s) ou de uma amplificação.
pub const GAIN: &str = "gain";
/// A constante de tempo de um atraso (s), e a do filtro de um derivador (ms).
pub const SECONDS: &str = "seconds";
pub const FILTER: &str = "filter_ms";
pub const DAMPING: &str = "damping";
pub const HYSTERESIS: &str = "hysteresis";
pub const REFERENCE: &str = "reference";

/// Entre que tensões trabalha um limitador, ou a saída de uma placa.
pub const MODE: &str = "mode";
pub const TO_POSITIVE: &str = "positive";
pub const BOTH: &str = "both";
pub const MANUAL: &str = "manual";
/// As gamas da entrada e da saída, o menor e o maior valor de cada uma (V).
pub const INPUT: [&str; 2] = ["input_min", "input_max"];
pub const OUTPUT: [&str; 2] = ["output_min", "output_max"];

/// Os ganhos do PID: sem unidade, 1/s e ms.
pub const PID: [&str; 3] = ["kp", "ki", "kd"];
/// Os da placa de estado: do erro, da velocidade (ms), da aceleração (ms²) e de tudo.
pub const STATE: [&str; 3] = ["k_error", "k_speed", "k_acceleration"];
pub const TOTAL: &str = "k_total";

const SHIFT: Param = of_sheet(OFFSET, "Deslocamento em y", ("V", -5.0, 5.0, 0.0));
const EFFICIENT: Param = of_sheet(EFFICIENCY, "Rendimento", ("", 0.0, 1.0, 0.9));
const LEAST: Param = of_sheet(LEAST_VOLTS, "Tensão mínima", ("V", 0.0, 10.0, 1.5));
const DERIVATIVE: Param = of_sheet(GAIN, "Ganho derivativo", ("ms", 1.0, 1000.0, 2.0));
const FILTERED: Param = of_sheet(FILTER, "Constante de tempo PT1", ("ms", 0.01, 100.0, 0.8));
const PROPORTIONAL: Param = of_sheet(GAIN, "Ganho proporcional", ("", 0.0, 1000.0, 1.0));
const SWITCHING: Param = of_sheet(HYSTERESIS, "Histerese", ("V", 0.0, 10.0, 0.0));
const INTEGRAL: Param = of_sheet(GAIN, "Ganho integral", ("1/s", 1.0, 1000.0, 100.0));
const LAG: Param = of_sheet(SECONDS, "Constante de tempo", ("s", 0.001, 1.0, 0.01));
const LAG_2: Param = of_sheet(SECONDS, "Constante de tempo", ("s", 1e-5, 1.0, 0.01));
const LAG_GAIN: Param = of_sheet(GAIN, "Ganho proporcional", ("", 0.0, 10.0, 1.0));
const DAMPED: Param = number(
    DAMPING,
    "Fator de amortecimento",
    "Amortecimento",
    ("", 1e-5, 1000.0, 1.0),
);
const LIMITS: Param = pick(
    MODE,
    "Modo de operação",
    "Modo de operação",
    &[
        (TO_POSITIVE, "−10 a 10 V para 0 a 10 V"),
        (BOTH, "−10 a 10 V para −10 a 10 V"),
        (MANUAL, "Limites escritos"),
    ],
);

const fn end(key: &'static str, name: &'static str, sheet: &'static str, start: f64) -> Param {
    number(key, name, sheet, ("V", -400.0, 400.0, start))
}
const FROM: Param = end(
    INPUT[0],
    "Tensão mínima de entrada",
    "Tensão mínima de entrada",
    -10.0,
);
const UP_TO: Param = end(
    INPUT[1],
    "Tensão máxima de entrada",
    "Tensão máxima de entrada",
    10.0,
);
const LOW: &str = "Tensão mínima de saída";
const HIGH: &str = "Tensão máxima de saída";
const OUT_FROM: Param = end(OUTPUT[0], LOW, LOW, -10.0);
const OUT_TO: Param = end(OUTPUT[1], HIGH, HIGH, 10.0);

const RANGE: Param = pick(
    MODE,
    "Faixa dos sinais",
    "Seleção de faixa",
    &[(BOTH, "−10 a 10 V"), (TO_POSITIVE, "0 a 10 V")],
);
const COMMAND_SHIFT: Param = of_sheet(
    OFFSET,
    "Desvio da grandeza de controle",
    ("V", -7.0, 7.0, 0.0),
);
const CARD_LEAST: Param = of_sheet(LEAST_VOLTS, "Tensão mínima", ("V", 0.1, 300.0, 21.6));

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

#[rustfmt::skip]
pub(super) const PARTS: &[PartParams] = &[
    part("1135", &["FS356"], &[SHIFT, EFFICIENT, LEAST]),
    part("1136", &["FS357"], &[DERIVATIVE, FILTERED, EFFICIENT, LEAST]),
    part("1137", &["FS358"], &[PROPORTIONAL, EFFICIENT, LEAST]),
    part("1138", &["FS359"], &[SWITCHING, EFFICIENT, LEAST]),
    part("1139", &["FS360"], &[INTEGRAL, EFFICIENT, LEAST]),
    part("1140", &["FS361"], &[LAG, LAG_GAIN, EFFICIENT, LEAST]),
    part("1141", &["FS362"], &[LAG_2, LAG_GAIN, DAMPED, EFFICIENT, LEAST]),
    part("1142", &["FS363"], &[EFFICIENT, LEAST]),
    part("1143", &["FS364"], &[LIMITS, EFFICIENT, FROM, UP_TO, OUT_FROM, OUT_TO, LEAST]),
    part("1144", &["FS365"], &[SHIFT]),
    part("1145", &["FS366"], &[DERIVATIVE, FILTERED]),
    part("1146", &["FS367"], &[PROPORTIONAL]),
    part("1147", &["FS368"], &[
        SWITCHING,
        end(OUTPUT[0], LOW, "Tensão mínima na saída", -1.0),
        end(OUTPUT[1], HIGH, "Tensão máxima na saída", 1.0),
    ]),
    part("1148", &["FS369"], &[INTEGRAL]),
    part("1149", &["FS370"], &[LAG, LAG_GAIN]),
    part("1150", &["FS371"], &[LAG_2, LAG_GAIN, DAMPED]),
    part("1151", &["FS372"], &[]),
    part("1152", &["FS373"], &[LIMITS, FROM, UP_TO, OUT_FROM, OUT_TO]),
    part("1153", &["FS495"], &[
        of_sheet(REFERENCE, "Tensão de referência", ("V", -300.0, 300.0, 5.0)),
        of_sheet(HYSTERESIS, "Histerese", ("V", 0.0, 100.0, 0.0)),
        of_sheet(LEAST_VOLTS, "Tensão mínima", ("V", 0.1, 300.0, 13.0)),
        of_sheet(SUPPLY_OHMS, "Resistência", ("Ohm", 1.0, 1e4, 100.0)),
    ]),
    part("1154", &["FS496"], &[
        RANGE,
        of_sheet(PID[0], "Ganho proporcional", ("", 0.0, 1000.0, 1.0)),
        of_sheet(PID[1], "Ganho integral", ("1/s", 0.0, 1000.0, 0.0)),
        of_sheet(PID[2], "Ganho derivativo", ("ms", 0.0, 1000.0, 0.0)),
        COMMAND_SHIFT,
        CARD_LEAST,
    ]),
    part("1155", &["FS497"], &[
        RANGE,
        of_sheet(STATE[0], "Ganho do erro", ("", 0.0, 10.0, 1.0)),
        of_sheet(STATE[1], "Amortecimento por velocidade", ("ms", 0.0, 100.0, 0.0)),
        of_sheet(STATE[2], "Amortecimento por aceleração", ("ms2", 0.0, 10.0, 0.0)),
        of_sheet(TOTAL, "Ganho total", ("", 0.0, 1000.0, 1.0)),
        COMMAND_SHIFT,
        CARD_LEAST,
    ]),
];

/// Escrever um dos limites de um limitador escolhe os limites escritos.
pub fn typical(part: &str, key: &str) -> Option<(&'static str, &'static str)> {
    let written = INPUT.contains(&key) || OUTPUT.contains(&key);
    (["1143", "1152"].contains(&part) && written).then_some((MODE, MANUAL))
}
