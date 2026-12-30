//! Os aparelhos de medida, o cronómetro e os sensores de força e Hall.

use super::semiconductors::{choice, ours, sheet};
use super::{Fault, Kind, Param, PartParams};

/// O que um voltímetro ou um amperímetro mostra.
pub const MODE: &str = "mode";
pub const AUTO: &str = "auto";
pub const MEAN: &str = "mean";
pub const INSTANT: &str = "instant";
pub const ALTERNATING: &str = "ac";
pub const EFFECTIVE: &str = "rms";
pub const INTERVAL: &str = "interval";
const EVERY: Param = sheet(INTERVAL, "Intervalo de tempo", ("s", 0.001, 100., 0.1));
pub const INPUT: &str = "input_ohms";
pub const SHUNT: &str = "shunt_ohms";
/// A corrente a partir da qual um amperímetro avisa (A).
pub const MOST_AMPS: &str = "most_amps";

const fn input(start: f64) -> Param {
    sheet(INPUT, "Resistência", ("MOhm", 0.001, 10., start))
}

const OHMMETER: &[Param] = &[
    sheet("test_volts", "Tensão", ("V", 0.1, 9., 9.)),
    sheet("series_ohms", "Resistor em série", ("kOhm", 1., 1000., 47.)),
];

const VOLTMETER: &[Param] = &[
    Param {
        key: MODE,
        name: "Modo de medição",
        sheet_name: "Modo de medição",
        kind: Kind::Choice {
            options: &[
                (INSTANT, "Valor instantâneo"),
                (ALTERNATING, "Tensão eficaz sem parcela CC"),
                (EFFECTIVE, "Tensão eficaz"),
                (AUTO, "Automático"),
                (MEAN, "Valor médio (CC)"),
            ],
            start: 3,
        },
    },
    EVERY,
    input(1.),
];
const AMMETER: &[Param] = &[
    Param {
        key: MODE,
        name: "Modo de medição",
        sheet_name: "Modo de medição",
        kind: Kind::Choice {
            options: &[
                (INSTANT, "Valor instantâneo"),
                (ALTERNATING, "Corrente eficaz sem parcela CC"),
                (EFFECTIVE, "Corrente eficaz"),
                (AUTO, "Automático"),
                (MEAN, "Valor médio (CC)"),
            ],
            start: 3,
        },
    },
    EVERY,
    sheet(SHUNT, "Resistência", ("Ohm", 1e-6, 10., 1e-3)),
    ours(MOST_AMPS, "Corrente máxima", ("A", 1e-3, 1e5, 1000.)),
];

/// O que o osciloscópio tem por canal.
pub const VOLTS_DIV: [&str; 2] = ["volts_div", "volts_div_2"];
pub const COUPLING: [&str; 2] = ["coupling", "coupling_2"];
pub const GROUND: &str = "gnd";
pub const DIRECT: &str = "dc";
pub const TIP: [&str; 2] = ["probe", "probe_2"];
pub const SHIFT: [&str; 2] = ["shift", "shift_2"];
pub const SECONDS_DIV: &str = "seconds_div";
pub const TRIGGER: &str = "trigger";
pub const LEVEL: &str = "level";
pub const SLOPE: &str = "slope";
pub const FALLING: &str = "falling";
pub const SWEEP: &str = "sweep";
pub const NORMAL: &str = "normal";
pub const SINGLE: &str = "single";
pub const BEFORE: &str = "before";
/// Amostras por segundo. A zero, mil em cada ecrã.
pub const RATE: &str = "rate";
/// As duas referências são a mesma, como num osciloscópio de bancada.
pub const COMMON: &str = "common";

const fn volts_div(key: &'static str, name: &'static str) -> Param {
    let options = &[
        ("0.001", "1 mV"),
        ("0.01", "10 mV"),
        ("0.1", "100 mV"),
        ("0.5", "500 mV"),
        ("1", "1 V"),
        ("2", "2 V"),
        ("5", "5 V"),
        ("10", "10 V"),
        ("20", "20 V"),
        ("50", "50 V"),
        ("100", "100 V"),
        ("200", "200 V"),
    ];
    choice(key, name, options, 7)
}
const fn coupling(key: &'static str, name: &'static str) -> Param {
    let options = &[(DIRECT, "CC"), (ALTERNATING, "CA"), (GROUND, "Terra")];
    choice(key, name, options, 0)
}
const fn tip(key: &'static str, name: &'static str) -> Param {
    choice(key, name, &[("1", "×1"), ("10", "×10"), ("100", "×100")], 0)
}
const SCOPE: &[Param] = &[
    input(10.),
    choice(
        SECONDS_DIV,
        "Tempo por divisão",
        &[
            ("0.000001", "1 µs"),
            ("0.00001", "10 µs"),
            ("0.0001", "100 µs"),
            ("0.0002", "200 µs"),
            ("0.0005", "500 µs"),
            ("0.001", "1 ms"),
            ("0.002", "2 ms"),
            ("0.005", "5 ms"),
            ("0.01", "10 ms"),
            ("0.02", "20 ms"),
            ("0.05", "50 ms"),
            ("0.1", "100 ms"),
            ("0.2", "200 ms"),
            ("0.5", "500 ms"),
            ("1", "1 s"),
        ],
        7,
    ),
    volts_div(VOLTS_DIV[0], "Tensão por divisão do canal 1"),
    volts_div(VOLTS_DIV[1], "Tensão por divisão do canal 2"),
    coupling(COUPLING[0], "Acoplamento do canal 1"),
    coupling(COUPLING[1], "Acoplamento do canal 2"),
    tip(TIP[0], "Ponta de prova do canal 1"),
    tip(TIP[1], "Ponta de prova do canal 2"),
    ours(SHIFT[0], "Posição do canal 1", ("div", -4., 4., 0.)),
    ours(SHIFT[1], "Posição do canal 2", ("div", -4., 4., 0.)),
    choice(
        TRIGGER,
        "Canal do disparo",
        &[("1", "Canal 1"), ("2", "Canal 2")],
        0,
    ),
    ours(LEVEL, "Nível do disparo", ("V", -1000., 1000., 0.)),
    choice(
        SLOPE,
        "Sentido do disparo",
        &[("rising", "A subir"), (FALLING, "A descer")],
        0,
    ),
    choice(
        SWEEP,
        "Modo do disparo",
        &[
            (AUTO, "Automático"),
            (NORMAL, "Normal"),
            (SINGLE, "Captura única"),
        ],
        0,
    ),
    ours(BEFORE, "Parte antes do disparo", ("%", 0., 100., 50.)),
    ours(RATE, "Amostras por segundo", ("1/s", 0., 1e7, 0.)),
    Param {
        key: COMMON,
        name: "Massa comum",
        sheet_name: "",
        kind: Kind::Switch(false),
    },
];

pub const NEWTONS: &str = "newtons";
pub const AREA: &str = "area";
/// A força e a resistência em cada ponta da curva.
pub const FORCES: [&str; 2] = ["force_1", "force_2"];
pub const FORCE_OHMS: [&str; 2] = ["force_ohms_1", "force_ohms_2"];
const FORCE: &[Param] = &[
    sheet(NEWTONS, "Força externa", ("N", 0., 10_000., 0.)),
    sheet(AREA, "Área", ("cm2", 0.01, 1000., 0.25)),
    sheet(FORCES[0], "Força externa mínima", ("N", 0., 10_000., 0.)),
    sheet(FORCES[1], "Força externa máxima", ("N", 1e-3, 10_000., 1.)),
    sheet(
        FORCE_OHMS[0],
        "Resistência em F mín.",
        ("kOhm", 1., 1e5, 900.),
    ),
    sheet(
        FORCE_OHMS[1],
        "Resistência em F máx.",
        ("kOhm", 1., 1e5, 11.1),
    ),
];

pub const RPM: &str = "rpm";
pub const DEGREES: &str = "degrees";
const HALL: &[Param] = &[
    sheet(RPM, "Rotação", ("1/min", -8000., 8000., 0.)),
    sheet(DEGREES, "Posição da roda", ("deg", 0., 360., 0.)),
    sheet("rated_volts", "Tensão nominal", ("V", 0.1, 400., 12.)),
    sheet("rated_watts", "Potência nominal", ("W", 0.1, 1000., 0.1)),
];

pub const LEAST_VOLTS: &str = "least_volts";
const STOPWATCH: &[Param] = &[sheet(LEAST_VOLTS, "Tensão mínima", ("V", 0.1, 30., 15.))];

/// A posição do seletor do multímetro.
pub const DIAL: &str = "dial";
pub const OFF: &str = "off";
pub const DC_VOLTS: &str = "dc_volts";
pub const AC_VOLTS: &str = "ac_volts";
pub const OHMS: &str = "ohms";
pub const DIODE: &str = "diode";
pub const CONTINUITY: &str = "continuity";
pub const FARADS: &str = "farads";
pub const MILLIAMPS: &str = "milliamps";
pub const AMPS: &str = "amps";
/// Os dois fusíveis: a corrente em que cada um funde (mA e A).
pub const FUSES: [&str; 2] = ["fuse_ma", "fuse_a"];
pub const BLOWN: [&str; 2] = ["blown_ma", "blown_a"];

const MULTIMETER: &[Param] = &[
    Param {
        key: DIAL,
        name: "Seletor",
        sheet_name: "Seletor",
        kind: Kind::Choice {
            options: &[
                (OFF, "Desligado"),
                (DC_VOLTS, "Tensão contínua"),
                (AC_VOLTS, "Tensão alternada"),
                (OHMS, "Resistência"),
                (DIODE, "Diodo"),
                (CONTINUITY, "Continuidade"),
                (FARADS, "Capacitância"),
                (MILLIAMPS, "Corrente em mA"),
                (AMPS, "Corrente em A"),
            ],
            start: 1,
        },
    },
    sheet(INPUT, "Resistência de entrada", ("MOhm", 0.001, 1000., 10.)),
    sheet(
        "ma_ohms",
        "Resistência da entrada mA",
        ("Ohm", 1e-3, 100., 1.),
    ),
    sheet(
        "a_ohms",
        "Resistência da entrada A",
        ("Ohm", 1e-6, 1., 0.01),
    ),
    sheet(FUSES[0], "Fusível da entrada mA", ("mA", 1., 10_000., 400.)),
    sheet(FUSES[1], "Fusível da entrada A", ("A", 0.1, 100., 10.)),
];
const MULTIMETER_FAULTS: &[Fault] = &[
    Fault {
        key: BLOWN[0],
        name: "Fusível mA queimado",
        sheet_name: "Fusível mA queimado",
        excludes: &[],
        params: &[],
    },
    Fault {
        key: BLOWN[1],
        name: "Fusível A queimado",
        sheet_name: "Fusível A queimado",
        excludes: &[],
        params: &[],
    },
];

#[rustfmt::skip]
pub(super) const PARTS: &[PartParams] = &[
    PartParams { part: "1084", sheets: &["RS1084"], params: MULTIMETER, faults: MULTIMETER_FAULTS },
    PartParams { part: "1112", sheets: &["FS308"], params: OHMMETER, faults: &[] },
    PartParams { part: "1113", sheets: &["FS309"], params: SCOPE, faults: &[] },
    PartParams { part: "1114", sheets: &["FS310"], params: &[], faults: &[] },
    PartParams { part: "1115", sheets: &["FS311"], params: &[EVERY], faults: &[] },
    PartParams { part: "1116", sheets: &["FS312"], params: &[EVERY], faults: &[] },
    PartParams { part: "1117", sheets: &["FS313"], params: FORCE, faults: &[] },
    PartParams { part: "1118", sheets: &["FS317"], params: HALL, faults: &[] },
    PartParams { part: "1119", sheets: &["FS421"], params: VOLTMETER, faults: &[] },
    PartParams { part: "1120", sheets: &["FS422"], params: AMMETER, faults: &[] },
    PartParams { part: "1121", sheets: &["FS439"], params: STOPWATCH, faults: &[] },
];
