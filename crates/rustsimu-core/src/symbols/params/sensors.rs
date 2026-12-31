//! Os sensores de medida: a escala da saída contínua, os limites das saídas de comutação e a
//! alimentação de que a parte elétrica precisa.
//!
//! Num sensor de duas partes, os ajustes são os da parte de ar ou de óleo.

use super::actuators::{of_sheet, pick};
use super::air::{number, NOMINAL_FLOW};
use super::lamps::LEAST_VOLTS;
use super::oil_meters::{
    DIRECTION, HIGHEST_FLOW, HIGHEST_VOLTS, LOWEST_FLOW, LOWEST_VOLTS, SIGNED,
};
use super::oil_supply::resistance;
use super::{Kind, Param, PartParams};

/// Os dois pontos da escala de um sensor de pressão (MPa).
pub const LOWEST_PRESSURE: &str = "lowest_pressure";
pub const HIGHEST_PRESSURE: &str = "highest_pressure";
/// A corrente de um transmissor com a haste recuada e avançada (mA).
pub const LOWEST_AMPS: &str = "lowest_milliamps";
pub const HIGHEST_AMPS: &str = "highest_milliamps";
/// O que o aparelho gasta com as saídas em vazio, alimentado a 24 V (mA).
pub const REST_MILLIAMPS: &str = "rest_milliamps";
pub const SUPPLY_OHMS: &str = "supply_ohms";
/// Quanto tempo o sinal tem de estar do outro lado do limite para a saída mudar (s).
pub const SWITCH_TIME: &str = "switch_time";

/// Cada saída de comutação: normalmente aberta ou fechada, e por um limite ou entre dois.
pub const OUTPUT: [&str; 2] = ["output_1", "output_2"];
pub const CLOSED: &str = "nc";
pub const SWITCHING: [&str; 2] = ["switching_1", "switching_2"];
pub const WINDOW: &str = "window";
/// Os limites e a histerese, na grandeza da peça: MPa, V ou l/min.
pub const FIRST: [&str; 2] = ["limit_1_of_1", "limit_1_of_2"];
pub const SECOND: [&str; 2] = ["limit_2_of_1", "limit_2_of_2"];
pub const HYSTERESIS: [&str; 2] = ["hysteresis_of_1", "hysteresis_of_2"];
/// Um sensor de vazão também comuta pelo volume que já passou (l).
pub const BY_VOLUME: [&str; 2] = ["by_volume_1", "by_volume_2"];
pub const FIRST_VOLUME: [&str; 2] = ["volume_1_of_1", "volume_1_of_2"];
pub const SECOND_VOLUME: [&str; 2] = ["volume_2_of_1", "volume_2_of_2"];
pub const VOLUME_HYSTERESIS: [&str; 2] = ["volume_hysteresis_of_1", "volume_hysteresis_of_2"];

type Range = (&'static str, f64, f64, f64);

const fn output(k: usize) -> Param {
    let name = ["Função da saída 1", "Função da saída 2"][k];
    let options = &[("no", "NA"), (CLOSED, "NF")];
    pick(OUTPUT[k], name, "Função de saída", options)
}

const fn switching(k: usize) -> Param {
    let name = ["Comutação da saída 1", "Comutação da saída 2"][k];
    let options = &[("threshold", "Limiar"), (WINDOW, "Comparador de janela")];
    pick(SWITCHING[k], name, "Função de comutação", options)
}

/// Os limites de uma saída, com os nomes que a ficha lhes dá.
const fn limit(k: usize, second: bool, sheet: [&'static str; 2], range: Range) -> Param {
    let names = [
        ["Limite 1 da saída 1", "Limite 1 da saída 2"],
        ["Limite 2 da saída 1", "Limite 2 da saída 2"],
    ];
    match second {
        false => number(FIRST[k], names[0][k], sheet[0], range),
        true => number(SECOND[k], names[1][k], sheet[1], range),
    }
}

const fn hysteresis(k: usize, sheet_name: &'static str, range: Range) -> Param {
    let name = ["Histerese da saída 1", "Histerese da saída 2"][k];
    number(HYSTERESIS[k], name, sheet_name, range)
}

const PRESSURES: [&str; 2] = ["Pressão de comutação 1", "Pressão de comutação 2"];
const FLOWS: [&str; 2] = ["Limite 1 de vazão", "Limite 2 de vazão"];
const VOLTS: [&str; 2] = ["Limite de comutação 1", "Limite de comutação 2"];

/// Uma saída que comuta pela pressão, de ar ou de óleo.
const fn by_air(k: usize) -> [Param; 5] {
    [
        output(k),
        switching(k),
        limit(k, false, PRESSURES, ("MPa", -0.1, 2.0, 0.3)),
        limit(k, true, PRESSURES, ("MPa", -0.1, 2.0, 1.0)),
        hysteresis(k, "Histerese", ("MPa", 0.0, 2.0, 0.0)),
    ]
}

const fn by_oil(k: usize) -> [Param; 5] {
    [
        output(k),
        switching(k),
        limit(k, false, PRESSURES, ("MPa", 0.0, 40.0, 3.0)),
        limit(k, true, PRESSURES, ("MPa", 0.0, 40.0, 4.0)),
        hysteresis(k, "Histerese", ("MPa", 0.0, 40.0, 0.0)),
    ]
}

const fn by_volts(k: usize) -> [Param; 5] {
    [
        output(k),
        switching(k),
        limit(k, false, VOLTS, ("V", -100.0, 100.0, 1.0)),
        limit(k, true, VOLTS, ("V", -100.0, 100.0, 8.0)),
        hysteresis(k, "Histerese", ("V", 0.0, 100.0, 0.0)),
    ]
}

/// Uma saída que comuta pela vazão ou pelo volume.
const fn by_flow(k: usize) -> [Param; 9] {
    let volume = [
        "Volume 1 da saída 1",
        "Volume 1 da saída 2",
        "Volume 2 da saída 1",
        "Volume 2 da saída 2",
    ];
    let spread = [
        "Histerese do volume da saída 1",
        "Histerese do volume da saída 2",
    ][k];
    [
        output(k),
        switching(k),
        Param {
            key: BY_VOLUME[k],
            name: ["Saída 1 pelo volume", "Saída 2 pelo volume"][k],
            sheet_name: "Medição de volume",
            kind: Kind::Switch(false),
        },
        limit(k, false, FLOWS, ("l/min", -5000.0, 5000.0, 10.0)),
        limit(k, true, FLOWS, ("l/min", -5000.0, 5000.0, 20.0)),
        hysteresis(k, "Histerese de vazão", ("l/min", 0.0, 5000.0, 0.0)),
        number(
            FIRST_VOLUME[k],
            volume[k],
            "Limite 1 de volume",
            ("l", 0.0, 1e5, 100.0),
        ),
        number(
            SECOND_VOLUME[k],
            volume[2 + k],
            "Limite 2 de volume",
            ("l", 0.0, 1e5, 200.0),
        ),
        number(
            VOLUME_HYSTERESIS[k],
            spread,
            "Histerese de volume",
            ("l", 0.0, 1e4, 0.0),
        ),
    ]
}

/// A escala de um sensor de pressão: dois pontos e as tensões que lhes correspondem.
const fn pressure_scale(min: f64, max: f64, top: f64) -> [Param; 4] {
    let sheet = ["Tensão em p1", "Tensão em p2"];
    [
        of_sheet(LOWEST_PRESSURE, "Pressão mínima", ("MPa", min, max, 0.0)),
        of_sheet(HIGHEST_PRESSURE, "Pressão máxima", ("MPa", min, max, top)),
        number(LOWEST_VOLTS, "Tensão na pressão mínima", sheet[0], OUT_LOW),
        number(
            HIGHEST_VOLTS,
            "Tensão na pressão máxima",
            sheet[1],
            OUT_HIGH,
        ),
    ]
}

const OUT_LOW: Range = ("V", -100.0, 100.0, 0.0);
const OUT_HIGH: Range = ("V", -100.0, 100.0, 10.0);

const fn flow_scale(limit: f64, top: f64) -> [Param; 4] {
    let sheet = ["Tensão em q1", "Tensão em q2"];
    [
        of_sheet(LOWEST_FLOW, "Vazão mínima", ("l/min", -limit, limit, 0.0)),
        of_sheet(HIGHEST_FLOW, "Vazão máxima", ("l/min", -limit, limit, top)),
        number(LOWEST_VOLTS, "Tensão na vazão mínima", sheet[0], OUT_LOW),
        number(HIGHEST_VOLTS, "Tensão na vazão máxima", sheet[1], OUT_HIGH),
    ]
}

const DIRECTIONS: Param = pick(
    DIRECTION,
    "Sentido da vazão",
    "Sentido da vazão",
    &[("ignored", "Ignorar"), (SIGNED, "Considerar")],
);

const fn least(sheet_name: &'static str, start: f64) -> Param {
    number(
        LEAST_VOLTS,
        "Tensão mínima",
        sheet_name,
        ("V", 1.0, 300.0, start),
    )
}

const fn rest(sheet_name: &'static str) -> Param {
    number(
        REST_MILLIAMPS,
        "Corrente de repouso a 24 V",
        sheet_name,
        ("mA", 1.0, 10000.0, 32.0),
    )
}

const LEAST: &str = "Tensão mínima";
const REST: &str = "Corrente de repouso a 24 V";

const A: [[Param; 5]; 2] = [by_air(0), by_air(1)];
const O: [[Param; 5]; 2] = [by_oil(0), by_oil(1)];
const V: [[Param; 5]; 2] = [by_volts(0), by_volts(1)];
const F: [[Param; 9]; 2] = [by_flow(0), by_flow(1)];
const AIR: [Param; 4] = pressure_scale(-2.0, 2.0, 1.0);
const SHOWN: [Param; 4] = pressure_scale(-0.1, 2.0, 1.0);
const OIL: [Param; 4] = pressure_scale(-40.0, 40.0, 10.0);
const OIL_SHOWN: [Param; 4] = pressure_scale(0.0, 40.0, 10.0);
const AIR_FLOW: [Param; 4] = flow_scale(5000.0, 1000.0);
const FLOW_SHOWN: [Param; 4] = flow_scale(5000.0, 100.0);
const OIL_FLOW: [Param; 4] = flow_scale(500.0, 10.0);

const fn nominal(sheet_name: &'static str) -> Param {
    number(
        NOMINAL_FLOW,
        "Vazão nominal",
        sheet_name,
        ("l/min", 0.1, 5000.0, 2000.0),
    )
}

/// A tensão ou a corrente com a haste num dos extremos.
const fn at_end(key: &'static str, name: &'static str, range: Range) -> Param {
    of_sheet(key, name, range)
}

const AIR_PRESSURE: &[Param] = &[AIR[0], AIR[1], AIR[2], AIR[3], least("", 13.0), rest("")];
const OIL_PRESSURE: &[Param] = &[OIL[0], OIL[1], OIL[2], OIL[3], least("", 13.0), rest("")];
const RETRACTED: &str = "Tensão com cilindro recuado";
const EXTENDED: &str = "Tensão com cilindro avançado";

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
    part("PSAN", &["FS117"], AIR_PRESSURE),
    part("PSANI", &["FS118"], AIR_PRESSURE),
    part(
        "PVAZA",
        &["FS121"],
        &[
            DIRECTIONS,
            AIR_FLOW[0],
            AIR_FLOW[1],
            AIR_FLOW[2],
            AIR_FLOW[3],
            nominal("Vazão nominal normalizada"),
            least("", 13.0),
            rest(""),
        ],
    ),
    part(
        "PSWD",
        &["FS122"],
        &[
            A[0][0],
            A[0][1],
            A[0][2],
            A[0][3],
            A[0][4],
            A[1][0],
            A[1][1],
            A[1][2],
            A[1][3],
            A[1][4],
            least(LEAST, 13.0),
            rest(REST),
        ],
    ),
    part(
        "PSWA",
        &["FS123"],
        &[
            A[0][0],
            A[0][1],
            A[0][2],
            A[0][3],
            A[0][4],
            SHOWN[0],
            SHOWN[1],
            SHOWN[2],
            SHOWN[3],
            least(LEAST, 13.0),
            rest(REST),
        ],
    ),
    part(
        "PVAZS",
        &["FS124"],
        &[
            F[0][0],
            F[0][1],
            F[0][2],
            F[0][3],
            F[0][4],
            F[0][5],
            F[0][6],
            F[0][7],
            F[0][8],
            F[1][0],
            F[1][1],
            F[1][2],
            F[1][3],
            F[1][4],
            F[1][5],
            F[1][6],
            F[1][7],
            F[1][8],
            FLOW_SHOWN[0],
            FLOW_SHOWN[1],
            FLOW_SHOWN[2],
            FLOW_SHOWN[3],
            least(LEAST, 12.0),
            rest(REST),
            nominal(""),
        ],
    ),
    part("HSAN", &["FS254"], OIL_PRESSURE),
    part(
        "HPRESE",
        &["FS255"],
        &[
            O[0][0],
            O[0][1],
            O[0][2],
            O[0][3],
            O[0][4],
            O[1][0],
            O[1][1],
            O[1][2],
            O[1][3],
            O[1][4],
            OIL_SHOWN[0],
            OIL_SHOWN[1],
            OIL_SHOWN[2],
            OIL_SHOWN[3],
            least(LEAST, 18.0),
            rest(""),
        ],
    ),
    part(
        "HVAZA",
        &["FS258"],
        &[
            DIRECTIONS,
            OIL_FLOW[0],
            OIL_FLOW[1],
            OIL_FLOW[2],
            OIL_FLOW[3],
            resistance(0.001),
            least("", 13.0),
            rest(""),
        ],
    ),
    part(
        "1124",
        &["FS428"],
        &[
            at_end(LOWEST_VOLTS, RETRACTED, ("V", -10.0, 10.0, 0.0)),
            at_end(HIGHEST_VOLTS, EXTENDED, ("V", -10.0, 10.0, 10.0)),
            of_sheet(LEAST_VOLTS, LEAST, ("V", 0.1, 300.0, 13.0)),
            of_sheet(SUPPLY_OHMS, "Resistência", ("Ohm", 1.0, 1e4, 100.0)),
        ],
    ),
    part(
        "1133",
        &["FS437"],
        &[
            at_end(LOWEST_VOLTS, RETRACTED, ("V", -100.0, 100.0, 2.0)),
            at_end(HIGHEST_VOLTS, EXTENDED, OUT_HIGH),
            at_end(
                LOWEST_AMPS,
                "Corrente com cilindro recuado",
                ("mA", -1e4, 1e4, 4.0),
            ),
            at_end(
                HIGHEST_AMPS,
                "Corrente com cilindro avançado",
                ("mA", -1e4, 1e4, 20.0),
            ),
            least(LEAST, 15.0),
            rest(REST),
        ],
    ),
    part(
        "1134",
        &["FS438"],
        &[
            V[0][0],
            V[0][1],
            V[0][2],
            V[0][3],
            V[0][4],
            V[1][0],
            V[1][1],
            V[1][2],
            V[1][3],
            V[1][4],
            number(
                SWITCH_TIME,
                "Tempo de comutação da saída",
                "Tempo de comutação",
                ("s", 1e-5, 10.0, 0.001),
            ),
            least(LEAST, 15.0),
            rest(REST),
        ],
    ),
];
