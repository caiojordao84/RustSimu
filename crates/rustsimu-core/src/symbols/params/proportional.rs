//! Os ajustes dos proporcionais: as válvulas, os reguladores e a bomba, o cartão de valores pedidos, os
//! solenoides e os amplificadores.

use super::actuators::{of_sheet, pick, DISPLACEMENT, LEAKAGE};
use super::air::{number, NOMINAL_FLOW};
use super::flow::PRESSURE_BAND;
use super::lamps::LEAST_VOLTS;
use super::oil_flow::{CHECK_RESISTANCE, TRANSITION, VALVE_LEAKAGE};
use super::oil_supply::{MAX_PRESSURE, RESISTANCE};
use super::sensors::SUPPLY_OHMS;
use super::{Fault, Kind, Param, PartParams};

/// A forma do entalhe por onde cada aresta abre.
pub const GROOVE: &str = "groove";
pub const TRIANGULAR: &str = "triangular";
/// Quanto o carretel anda até cada aresta abrir (% do curso); a segunda é a das que vão a T.
pub const OVERLAP: [&str; 2] = ["overlap", "overlap_t"];
/// A pressão com o comando no mínimo e no máximo.
pub const SET: [&str; 2] = ["set_min", "set_max"];
/// Entre que tensões vai o pedido de uma reguladora de ar (V).
pub const SIGNAL: [&str; 2] = ["signal_min", "signal_max"];
/// A corrente a que o ajuste começa a subir (% da máxima).
pub const LEAST_CURRENT: &str = "least_current";
/// O que o comando de uma bomba muda.
pub const PUMP_MODE: &str = "pump_mode";
pub const BY_SPEED: &str = "speed";
pub const SPEED: [&str; 2] = ["speed_min", "speed_max"];
pub const PART: [&str; 2] = ["ratio_min", "ratio_max"];
/// Onde está a alavanca (%), para um lado e para o outro.
pub const LEVER: &str = "lever";
/// As resistências de uma 6/3 de alavanca, de P1 a T1, de P2 a A e B, e destas a T2.
pub const WAYS: [&str; 3] = ["resistance_p1", "resistance_p2", "resistance_t2"];
/// O caudal de uma secção com a alavanca no fim (l/min).
pub const SECTION_FLOW: &str = "section_flow";
/// O carretel preso onde está.
pub const STUCK: &str = "spool_stuck";

/// O que o cartão faz para passar de um valor ao seguinte.
pub const CARD_MODE: &str = "card_mode";
pub const ON_ARRIVAL: &str = "arrival";
pub const BY_INPUTS: &str = "inputs";
/// Quanto dura cada valor (s), e quantos se usam.
pub const DWELL: &str = "dwell";
pub const USED: &str = "used";
pub const VALUES: [&str; 8] = [
    "value_1", "value_2", "value_3", "value_4", "value_5", "value_6", "value_7", "value_8",
];
/// As rampas (s/V): a subir acima de zero, a descer acima dele, a descer abaixo e a subir abaixo.
pub const RAMPS: [&str; 4] = ["ramp_1", "ramp_2", "ramp_3", "ramp_4"];

pub const RATED_VOLTS: &str = "rated_volts";
// Outra chave que não a dos fusíveis, que guardam a deles no valor da peça.
pub const RATED_AMPS: &str = "nominal_amps";
pub const COIL_TIME: &str = "coil_time";
pub const MOST_AMPS: &str = "most_amps";
/// A parte da corrente máxima com que um amplificador começa (%).
pub const JUMP: &str = "jump";

const RESISTS: &str = "Resistência hidráulica";
const BAND: &str = "Faixa de regulação da pressão";
const OHMIC: &str = "bar.min2/l2";
const LEAKS: &str = "l/(min.bar)";

const fn grooves(start: usize) -> Param {
    Param {
        key: GROOVE,
        name: "Perfil da ranhura de controle",
        sheet_name: "Perfil da ranhura de controle",
        kind: Kind::Choice {
            options: &[("rectangular", "Retangular"), (TRIANGULAR, "Triangular")],
            start,
        },
    }
}

const fn overlap(start: f64) -> Param {
    let name = "Sobreposição relativa do carretel";
    of_sheet(OVERLAP[0], name, ("%", -50.0, 50.0, start))
}

const fn resists(key: &'static str, name: &'static str, start: f64) -> Param {
    of_sheet(key, name, (OHMIC, 1e-6, 1000.0, start))
}

const fn leaks(start: f64) -> Param {
    of_sheet(VALVE_LEAKAGE, "Vazamento", (LEAKS, 0.0, 10.0, start))
}

const fn band(range: (&'static str, f64, f64, f64)) -> Param {
    of_sheet(PRESSURE_BAND, BAND, range)
}

const fn air_flow(start: f64) -> Param {
    let range = ("l/min", 0.1, 5000.0, start);
    number(
        NOMINAL_FLOW,
        "Vazão nominal",
        "Vazão nominal normalizada",
        range,
    )
}

const fn spool(groove: usize, over: f64, resistance: f64, leak: f64) -> [Param; 4] {
    [
        grooves(groove),
        overlap(over),
        resists(RESISTANCE, RESISTS, resistance),
        leaks(leak),
    ]
}

const FAST: [Param; 4] = spool(0, 0.0, 1.4, 0.00026);
const CLOSED: [Param; 4] = spool(1, 25.0, 3.2, 0.001);
const THROTTLE: [Param; 4] = spool(1, 0.0, 0.1, 0.0);

const fn relief(resistance: f64) -> [Param; 4] {
    [
        of_sheet(
            SET[0],
            "Pressão mínima de abertura",
            ("MPa", 0.0, 40.0, 0.0),
        ),
        of_sheet(
            SET[1],
            "Pressão máxima de abertura",
            ("MPa", 0.0, 40.0, 10.0),
        ),
        band(("MPa", 0.01, 10.0, 2.0)),
        resists(RESISTANCE, RESISTS, resistance),
    ]
}

const DIRECT_RELIEF: [Param; 4] = relief(0.1);
const PILOTED_RELIEF: [Param; 4] = relief(0.05);

const fn value(k: usize, name: &'static str) -> Param {
    number(VALUES[k], name, "", ("V", -10.0, 10.0, 0.0))
}

const fn ramp(k: usize, name: &'static str) -> Param {
    number(RAMPS[k], name, "", ("s/V", 0.0, 10.0, 0.0))
}

const CARD: &[Param] = &[
    pick(
        CARD_MODE,
        "Passagem ao valor seguinte",
        "",
        &[
            ("time", "Ao fim do tempo de cada valor"),
            (ON_ARRIVAL, "Ao chegar a cada valor"),
            (BY_INPUTS, "Pelas entradas I1, I2 e I3"),
        ],
    ),
    number(DWELL, "Tempo de cada valor", "", ("s", 0.01, 3600.0, 1.0)),
    number(USED, "Quantos valores se usam", "", ("", 1.0, 8.0, 8.0)),
    value(0, "Valor W1"),
    value(1, "Valor W2"),
    value(2, "Valor W3"),
    value(3, "Valor W4"),
    value(4, "Valor W5"),
    value(5, "Valor W6"),
    value(6, "Valor W7"),
    value(7, "Valor W8"),
    ramp(0, "Rampa R1, a subir acima de 0 V"),
    ramp(1, "Rampa R2, a descer até 0 V"),
    ramp(2, "Rampa R3, a descer abaixo de 0 V"),
    ramp(3, "Rampa R4, a subir até 0 V"),
];

const fn most_amps(max: f64) -> Param {
    of_sheet(MOST_AMPS, "Corrente máxima", ("A", 0.01, max, 0.1))
}
const fn ohms(start: f64) -> Param {
    of_sheet(SUPPLY_OHMS, "Resistência", ("Ohm", 1.0, 1e4, start))
}
const LEAST: Param = of_sheet(LEAST_VOLTS, "Tensão mínima", ("V", 0.1, 300.0, 20.0));
const AMPLIFIER: &[Param] = &[
    most_amps(30.0),
    of_sheet(JUMP, "Degrau de corrente", ("%", 0.0, 25.0, 0.0)),
    ohms(100.0),
    LEAST,
];

const JAMMED: &[Fault] = &[Fault {
    key: STUCK,
    name: "Carretel travado",
    sheet_name: "",
    excludes: &[],
    params: &[],
}];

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
    part("PVPR", &["FS094"], &[air_flow(773.0)], JAMMED),
    part(
        "PREGE",
        &["FS095"],
        &[
            air_flow(850.0),
            of_sheet(SIGNAL[0], "Tensão mínima", ("V", 0.0, 100.0, 0.0)),
            of_sheet(SIGNAL[1], "Tensão máxima", ("V", 0.1, 100.0, 10.0)),
            of_sheet(SET[0], "Pressão nominal em U_min", ("bar", 0.0, 20.0, 0.0)),
            of_sheet(SET[1], "Pressão nominal em U_max", ("bar", 0.0, 20.0, 6.0)),
            band(("bar", 0.01, 10.0, 0.15)),
        ],
        &[],
    ),
    part(
        "HBPR",
        &["FS130"],
        &[
            pick(
                PUMP_MODE,
                "Modo de controle",
                "Modo de controle",
                &[
                    ("displacement", "Controle de deslocamento"),
                    (BY_SPEED, "Controle de velocidade"),
                ],
            ),
            of_sheet(
                DISPLACEMENT,
                "Deslocamento volumétrico",
                ("cm3", 0.1, 5000.0, 1.6),
            ),
            of_sheet(SPEED[0], "Rotação mínima", ("1/min", 0.0, 5000.0, 0.0)),
            of_sheet(SPEED[1], "Rotação máxima", ("1/min", 0.0, 5000.0, 1320.0)),
            of_sheet(PART[0], "Razão mínima de vazões", ("", 0.0, 1.0, 0.0)),
            of_sheet(PART[1], "Razão máxima de vazões", ("", 0.0, 1.0, 1.0)),
            of_sheet(MAX_PRESSURE, "Pressão máxima", ("MPa", 0.01, 40.0, 6.0)),
            of_sheet(LEAKAGE, "Vazamento interno", (LEAKS, 0.0, 10.0, 0.0)),
        ],
        &[],
    ),
    part("HPR43S", &["FS232"], &FAST, JAMMED),
    part("HPR43F", &["FS233"], &CLOSED, JAMMED),
    part(
        "HPR43T",
        &["FS234"],
        &[
            grooves(1),
            of_sheet(
                OVERLAP[0],
                "Sobreposição relativa PA e PB",
                ("%", -90.0, 90.0, 0.0),
            ),
            of_sheet(
                OVERLAP[1],
                "Sobreposição relativa TA e TB",
                ("%", -90.0, 90.0, -20.0),
            ),
            resists(RESISTANCE, RESISTS, 0.045),
            leaks(0.0016),
        ],
        JAMMED,
    ),
    part("HPRE", &["FS235"], &THROTTLE, JAMMED),
    part("HPRL", &["FS236"], &DIRECT_RELIEF, &[]),
    part("HPRLP", &["FS237"], &PILOTED_RELIEF, &[]),
    part(
        "HPRR3",
        &["FS238"],
        &[
            of_sheet(SET[0], "Pressão nominal mínima", ("bar", 0.0, 400.0, 0.0)),
            of_sheet(SET[1], "Pressão nominal máxima", ("bar", 0.0, 400.0, 110.0)),
            of_sheet(
                LEAST_CURRENT,
                "Corrente mínima (% de I máx.)",
                ("%", 0.0, 100.0, 10.0),
            ),
            resists(RESISTANCE, RESISTS, 0.0625),
            band(("bar", 0.1, 400.0, 20.0)),
            of_sheet(
                TRANSITION,
                "Faixa de pressão de transição",
                ("bar", 0.0, 400.0, 4.0),
            ),
        ],
        &[],
    ),
    part(
        "HPRR2",
        &["FS239"],
        &[
            of_sheet(SET[0], "Pressão nominal mínima", ("MPa", 0.0, 40.0, 0.0)),
            of_sheet(SET[1], "Pressão nominal máxima", ("MPa", 0.0, 40.0, 3.0)),
            band(("MPa", 0.01, 10.0, 0.1)),
            resists(RESISTANCE, RESISTS, 0.05),
        ],
        &[],
    ),
    part(
        "HPRM",
        &["FS240"],
        &[
            number(
                LEVER,
                "Posição da alavanca",
                "Deslocamento volumétrico",
                ("%", -100.0, 100.0, 0.0),
            ),
            resists(WAYS[0], "Resistência hidráulica P1 → T1", 0.045),
            resists(WAYS[1], "Resistência hidráulica P2 → A e B", 0.051),
            resists(WAYS[2], "Resistência hidráulica T2 → A e B", 0.0362),
            leaks(5e-6),
            number(
                CHECK_RESISTANCE,
                "Resistência da retenção",
                RESISTS,
                (OHMIC, 1e-6, 1000.0, 0.01),
            ),
        ],
        &[],
    ),
    part(
        "HPRLS",
        &["FS241"],
        &[number(
            SECTION_FLOW,
            "Vazão de cada seção com a alavanca no fim",
            "",
            ("l/min", 0.1, 500.0, 10.0),
        )],
        &[],
    ),
    part("1156", &["FS412"], CARD, &[]),
    part(
        "1157",
        &["FS420"],
        &[
            of_sheet(RATED_VOLTS, "Tensão nominal", ("V", 0.1, 400.0, 12.0)),
            of_sheet(RATED_AMPS, "Corrente nominal", ("A", 0.001, 100.0, 0.125)),
            of_sheet(
                COIL_TIME,
                "Constante de tempo da bobina",
                ("ms", 0.01, 1000.0, 2.5),
            ),
        ],
        &[],
    ),
    part(
        "1158",
        &["FS586"],
        &[most_amps(10.0), ohms(128.0), LEAST],
        &[],
    ),
    part("1159", &["FS587"], AMPLIFIER, &[]),
    part("1160", &["FS588"], AMPLIFIER, &[]),
];
