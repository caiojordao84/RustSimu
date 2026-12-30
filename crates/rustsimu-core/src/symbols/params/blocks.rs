//! Os blocos de válvulas de ar: pressões de comutação, reservatórios, posições iniciais e tempos.

use super::air::{number, NOMINAL_FLOW, OPENING, VOLUME};
use super::flow::SWITCH_PRESSURE;
use super::supply::VALVE_FLOW;
use super::valves::{HELD_POSITION, MIN_VOLTAGE, RETURN_TIME, SWITCH_TIME};
use super::{Kind, Param, PartParams};

/// Se um módulo de passo começa apagado (à esquerda) ou ligado.
pub const INITIAL_POSITION: &str = "initial_position";
pub const LEFT: &str = "left";
pub const RIGHT: &str = "right";

const FLOW_IN_SHEET: &str = "Vazão nominal normalizada";

const fn flow(key: &'static str, name: &'static str, start: f64) -> Param {
    number(key, name, FLOW_IN_SHEET, ("l/min", 0.1, 5000.0, start))
}

const fn seconds(key: &'static str, name: &'static str, start: f64) -> Param {
    number(key, name, name, ("s", 1e-4, 10.0, start))
}

const fn throttle(flow_start: f64) -> [Param; 2] {
    [
        number(
            OPENING,
            "Abertura do estrangulador",
            "Abertura",
            ("%", 0.0, 100.0, 100.0),
        ),
        flow(NOMINAL_FLOW, "Vazão nominal do estrangulador", flow_start),
    ]
}

const TIMER_THROTTLE: [Param; 2] = throttle(10.0);

const TIMER: &[Param] = &[
    TIMER_THROTTLE[0],
    TIMER_THROTTLE[1],
    number(
        VOLUME,
        "Volume do reservatório",
        "Volume",
        ("l", 0.001, 100.0, 0.01),
    ),
    flow(VALVE_FLOW, "Vazão nominal da válvula", 50.0),
    // A ficha não diz a que pressão do reservatório a válvula muda.
    number(
        SWITCH_PRESSURE,
        "Pressão de comutação",
        "",
        ("MPa", 0.01, 2.0, 0.3),
    ),
];

const fn stepper(start: usize) -> [Param; 3] {
    [
        Param {
            key: INITIAL_POSITION,
            name: "Posição inicial",
            sheet_name: "Posição inicial",
            kind: Kind::Choice {
                options: &[(LEFT, "Esquerda"), (RIGHT, "Direita")],
                start,
            },
        },
        number(
            HELD_POSITION,
            "Posição mantida à força (0 = nenhuma)",
            "Posição desejada",
            ("", 0.0, 2.0, 0.0),
        ),
        flow(NOMINAL_FLOW, "Vazão nominal", 60.0),
    ]
}

const fn safety(nominal: f64, switch: f64, back: f64) -> [Param; 4] {
    [
        flow(NOMINAL_FLOW, "Vazão nominal", nominal),
        number(
            MIN_VOLTAGE,
            "Tensão mínima do solenoide",
            "Tensão mínima",
            ("V", 0.1, 300.0, 20.0),
        ),
        seconds(SWITCH_TIME, "Tempo de posicionamento", switch),
        seconds(RETURN_TIME, "Tempo de retorno", back),
    ]
}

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
    part(
        "PVG1V",
        &["FS084"],
        &[
            number(
                SWITCH_PRESSURE,
                "Pressão de comutação",
                "Pressão de comutação",
                ("MPa", -0.1, 0.0, -0.025),
            ),
            flow(NOMINAL_FLOW, "Vazão nominal", 100.0),
        ],
    ),
    part(
        "PVG1",
        &["FS085"],
        &[
            number(
                SWITCH_PRESSURE,
                "Pressão de comutação",
                "Pressão de comutação",
                ("bar", 0.0, 20.0, 3.0),
            ),
            flow(NOMINAL_FLOW, "Vazão nominal", 100.0),
        ],
    ),
    part("PVG2", &["FS086"], TIMER),
    part("PVG3", &["FS087"], TIMER),
    part("PG1", &["FS088"], &stepper(0)),
    part("PG2", &["FS089"], &stepper(1)),
    part("PBIM", &["FS091"], &throttle(50.0)),
    part("PSEG5", &["FS092"], &safety(950.0, 0.022, 0.056)),
    part("PSEG3", &["FS093"], &safety(1050.0, 0.024, 0.054)),
];
