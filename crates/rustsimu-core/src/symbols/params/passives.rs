//! Resistências, termístores, varístor, LDR, potenciómetros e fusíveis.

use super::semiconductors::{ours, sheet, FAULTS, LAMP, LIT_FAULTS, MAX_WATTS};
use super::{Fault, Kind, Param, PartParams};

/// A resistência de uma peça sem valor escrito (Ω).
pub(super) const OHMS_UNWRITTEN: f64 = 100.0;
const OHMS: Param = sheet("ohms", "Resistência", ("Ohm", 0.001, 1e8, OHMS_UNWRITTEN));
pub const TOLERANCE: &str = "tolerance";
/// Com quantas faixas se marca.
pub const BANDS: &str = "bands";
pub const DEVIATION: &str = "deviation";
/// O valor escrito, o mais baixo e o mais alto que a tolerância deixa.
pub const LOWEST: &str = "lowest";
pub const HIGHEST: &str = "highest";
pub const DRIFT: &str = "drift";
const RESISTOR: &[Param] = &[
    OHMS,
    Param {
        key: BANDS,
        name: "Faixas de cor",
        sheet_name: "",
        kind: Kind::Choice {
            options: &[("4", "4"), ("5", "5"), ("6", "6")],
            start: 0,
        },
    },
    ours(TOLERANCE, "Tolerância", ("%", 0., 50., 5.)),
    Param {
        key: DEVIATION,
        name: "Valor usado",
        sheet_name: "",
        kind: Kind::Choice {
            options: &[
                ("nominal", "Nominal"),
                (LOWEST, "Mínimo da tolerância"),
                (HIGHEST, "Máximo da tolerância"),
            ],
            start: 0,
        },
    },
    ours(
        DRIFT,
        "Coeficiente de temperatura",
        ("ppm/K", -10_000., 10_000., 0.),
    ),
    ours("celsius", "Temperatura", ("°C", -55., 155., 20.)),
    // Sem limite, até se escrever o da peça.
    ours(
        MAX_WATTS,
        "Potência máxima",
        ("W", 0.01, 100_000., 100_000.),
    ),
];
const fn fault_ohms(start: f64) -> Param {
    super::air::number(
        "fault_ohms",
        "Resistência de falha",
        "Resistência",
        ("Ohm", 0.001, 1e8, start),
    )
}
const fn fault(
    key: &'static str,
    name: &'static str,
    excludes: &'static [&'static str],
    params: &'static [Param],
) -> Fault {
    Fault {
        key,
        name,
        sheet_name: name,
        excludes,
        params,
    }
}
const CHANGED: Fault = fault(
    "changed",
    "Resistência alterada",
    &["open"],
    &[fault_ohms(100.)],
);
const RESISTOR_FAULTS: &[Fault] = &[
    CHANGED,
    fault("open", "Interrupção da corrente", &["changed"], &[]),
];

const AMBIENT: Param = sheet("celsius", "Temperatura ambiente", ("°C", -40., 140., 22.));
const fn slowness(start: f64) -> Param {
    sheet(
        "seconds",
        "Constante térmica de tempo",
        ("s", 0.001, 1000., start),
    )
}
const fn loss(start: f64) -> Param {
    sheet("loss", "Fator de dissipação", ("W/K", 1e-5, 1., start))
}
/// As resistências de um NTC e a temperatura de cada uma (°C).
pub const NTC_POINTS: [(&str, f64); 4] = [
    ("ohms_1", -40.),
    ("ohms_2", 0.),
    ("ohms_3", 20.),
    ("ohms_4", 120.),
];
const fn at_celsius(key: &'static str, name: &'static str, start: f64) -> Param {
    sheet(key, name, ("Ohm", 1., 1e7, start))
}
const NTC: &[Param] = &[
    AMBIENT,
    at_celsius("ohms_1", "Resistência 1 a −40 °C", 147_560.),
    at_celsius("ohms_2", "Resistência 2 a 0 °C", 15_040.),
    at_celsius("ohms_3", "Resistência 3 a 20 °C", 5855.),
    at_celsius("ohms_4", "Resistência 4 a 120 °C", 187.9),
    slowness(15.),
    loss(0.0156),
];
/// Os três pontos de um PTC: a temperatura e a resistência.
pub const PTC_POINTS: [(&str, &str); 3] = [
    ("celsius_1", "ohms_1"),
    ("celsius_2", "ohms_2"),
    ("celsius_3", "ohms_3"),
];
const fn point(
    i: usize,
    names: (&'static str, &'static str),
    (celsius, ohms): (f64, f64),
) -> [Param; 2] {
    let (t, r) = PTC_POINTS[i];
    [
        super::air::number(
            t,
            names.0,
            "Temperatura de referência",
            ("°C", -80., 300., celsius),
        ),
        super::air::number(
            r,
            names.1,
            "Resistência de referência",
            ("Ohm", 1., 1e7, ohms),
        ),
    ]
}
const COLD: [Param; 2] = point(
    0,
    ("Ponto 1 · temperatura", "Ponto 1 · resistência"),
    (-40., 105.),
);
const MIDDLE: [Param; 2] = point(
    1,
    ("Ponto 2 · temperatura", "Ponto 2 · resistência"),
    (20., 63.),
);
const HOT: [Param; 2] = point(
    2,
    ("Ponto 3 · temperatura", "Ponto 3 · resistência"),
    (80., 22_000.),
);
const PTC: &[Param] = &[
    AMBIENT,
    slowness(5.),
    loss(7.5e-4),
    COLD[0],
    COLD[1],
    MIDDLE[0],
    MIDDLE[1],
    HOT[0],
    HOT[1],
];
const VARISTOR: &[Param] = &[
    ours("knee", "Tensão a 1 mA", ("V", 1., 2000., 39.)),
    ours("exponent", "Expoente da curva", ("", 2., 100., 30.)),
    ours(MAX_WATTS, "Potência máxima", ("W", 0.01, 100_000., 1000.)),
];

const fn bright(start: f64) -> Param {
    sheet("bright", "Resistência mínima", ("Ohm", 1., 1e6, start))
}
const fn dark(start: f64) -> Param {
    sheet("dark_ohms", "Resistência máxima", ("Ohm", 1., 1e6, start))
}
const LIGHT_LAW: Param = ours("light_law", "Expoente da luz", ("", 0.1, 3., 0.7));
const LDR: &[Param] = &[
    sheet("shine", "Intensidade luminosa", ("%", 0., 100., 0.)),
    bright(183.),
    dark(34_324.),
    LIGHT_LAW,
];
const LIT_LDR: &[Param] = &[
    LAMP[0],
    LAMP[1],
    LAMP[2],
    LAMP[3],
    bright(176.5),
    dark(2333.3),
    LIGHT_LAW,
];

pub const TAPER: &str = "taper";
pub const LOGARITHMIC: &str = "log";
pub const REVERSE_LOG: &str = "reverse_log";
/// A posição do cursor: 0 % no último borne, 100 % no primeiro.
pub const POSITION: &str = "position";
const CURSOR: Param = sheet(POSITION, "Posição do cursor", ("%", 0., 100., 0.));
const TAPERS: Param = Param {
    key: TAPER,
    name: "Lei do cursor",
    sheet_name: "",
    kind: Kind::Choice {
        options: &[
            ("linear", "Linear"),
            (LOGARITHMIC, "Logarítmica"),
            (REVERSE_LOG, "Logarítmica inversa"),
        ],
        start: 0,
    },
};
/// A resistência da pista e a que sobra no fim dela, em cada metade de um potenciómetro.
pub const TRACKS: [(&str, &str); 2] = [("track", "guard"), ("track_2", "guard_2")];
const fn track(i: usize, names: (&'static str, &'static str)) -> [Param; 2] {
    let (track, guard) = TRACKS[i];
    [
        super::air::number(track, names.0, "Resistência", ("kOhm", 1e-4, 1e5, 1.)),
        super::air::number(
            guard,
            names.1,
            "Resistência de proteção",
            ("Ohm", 1e-6, 1000., 1e-6),
        ),
    ]
}
const ONE: [Param; 2] = track(0, ("Resistência", "Resistência de proteção"));
const FIRST: [Param; 2] = track(
    0,
    ("Pista 1 · resistência", "Pista 1 · resistência de proteção"),
);
const SECOND: [Param; 2] = track(
    1,
    ("Pista 2 · resistência", "Pista 2 · resistência de proteção"),
);
const POTENTIOMETER: &[Param] = &[CURSOR, ONE[0], ONE[1], TAPERS];
const DOUBLE: &[Param] = &[CURSOR, FIRST[0], FIRST[1], SECOND[0], SECOND[1], TAPERS];
pub const WRONG_POSITION: &str = "wrong_position";
const WRONG_OHMS: Param = fault_ohms(10.);
const WRONG_PLACE: Param = super::air::number(
    "fault_position",
    "Posição de falha",
    "Posição do cursor",
    ("%", 0., 100., 50.),
);
const POTENTIOMETER_FAULTS: &[Fault] = &[
    fault("changed", "Resistência alterada", &[], &[WRONG_OHMS]),
    fault(WRONG_POSITION, "Posição incorreta", &[], &[WRONG_PLACE]),
];
/// Um ajuste que a ficha não tem.
const fn unlisted(param: Param) -> Param {
    Param {
        sheet_name: "",
        ..param
    }
}
/// A ficha do duplo não tem avarias: são as do simples.
const DOUBLE_FAULTS: &[Fault] = &[
    Fault {
        sheet_name: "",
        ..fault(
            "changed",
            "Resistência alterada",
            &[],
            &[unlisted(WRONG_OHMS)],
        )
    },
    Fault {
        sheet_name: "",
        ..fault(
            WRONG_POSITION,
            "Posição incorreta",
            &[],
            &[unlisted(WRONG_PLACE)],
        )
    },
];

pub const FUSE_CURVE: &str = "fuse_curve";
const CUSTOM: &str = "custom";
pub const RATED_AMPS: &str = "rated_amps";
/// A corrente nominal de um fusível sem valor escrito (A).
pub(super) const AMPS_UNWRITTEN: f64 = 5.0;
pub const SECONDS_AT_TEN: &str = "seconds_at_ten";
pub const HOUR_MULTIPLE: &str = "hour_multiple";
/// O tempo de cada curva a dez vezes a corrente nominal (s). A de uma hora é a mesma em todas.
const CURVES: &[(&str, f64)] = &[
    ("ff", 0.002),
    ("f", 0.008),
    ("m", 0.02),
    ("t", 0.1),
    ("tt", 1.),
];
const HOUR: f64 = 1.5;
const FUSE: &[Param] = &[
    Param {
        key: FUSE_CURVE,
        name: "Curva de atuação",
        sheet_name: "Curva de atuação",
        kind: Kind::Choice {
            options: &[
                (CUSTOM, "Personalizada"),
                ("ff", "FF (ultrarrápida)"),
                ("f", "F (rápida)"),
                ("m", "M (média)"),
                ("t", "T (retardada)"),
                ("tt", "TT (muito retardada)"),
            ],
            start: 3,
        },
    },
    sheet(
        RATED_AMPS,
        "Corrente nominal",
        ("A", 0.01, 10_000., AMPS_UNWRITTEN),
    ),
    sheet(
        SECONDS_AT_TEN,
        "Tempo de atuação a 10 × I nominal",
        ("s", 1e-4, 10., 0.02),
    ),
    sheet(
        HOUR_MULTIPLE,
        "Múltiplo da corrente nominal para atuação em 1 h",
        ("", 1.21, 9.9, HOUR),
    ),
    sheet("link_ohms", "Resistência", ("Ohm", 1e-4, 100., 0.01)),
];
pub const POOR_CONTACT: &str = "poor_contact";
const FUSE_FAULTS: &[Fault] = &[
    fault("open", "Fusível aberto", &[POOR_CONTACT], &[]),
    fault(POOR_CONTACT, "Mau contato", &["open"], &[fault_ohms(750.)]),
];

#[rustfmt::skip]
pub(super) const PARTS: &[PartParams] = &[
    PartParams { part: "1050", sheets: &["FS275"], params: RESISTOR, faults: RESISTOR_FAULTS },
    PartParams { part: "1051", sheets: &[], params: &[OHMS], faults: &[] },
    PartParams { part: "1105", sheets: &["FS276"], params: NTC, faults: FAULTS },
    PartParams { part: "1106", sheets: &["FS277"], params: PTC, faults: FAULTS },
    PartParams { part: "1107", sheets: &["FS278"], params: VARISTOR, faults: FAULTS },
    PartParams { part: "1108", sheets: &["FS279"], params: LDR, faults: FAULTS },
    PartParams { part: "1109", sheets: &["FS280"], params: LIT_LDR, faults: LIT_FAULTS },
    PartParams { part: "1110", sheets: &["FS282"], params: POTENTIOMETER, faults: POTENTIOMETER_FAULTS },
    PartParams { part: "1111", sheets: &["FS283"], params: DOUBLE, faults: DOUBLE_FAULTS },
    PartParams { part: "5000", sheets: &["FS281"], params: FUSE, faults: FUSE_FAULTS },
    PartParams { part: "5001", sheets: &["RS5001"], params: FUSE, faults: FUSE_FAULTS },
    PartParams { part: "5002", sheets: &["RS5002"], params: FUSE, faults: FUSE_FAULTS },
    PartParams { part: "5003", sheets: &["RS5003"], params: FUSE, faults: FUSE_FAULTS },
    PartParams { part: "5004", sheets: &["RS5004"], params: FUSE, faults: FUSE_FAULTS },
    PartParams { part: "5005", sheets: &["RS5005"], params: FUSE, faults: FUSE_FAULTS },
    PartParams { part: "5006", sheets: &["RS5006"], params: FUSE, faults: FUSE_FAULTS },
    PartParams { part: "5007", sheets: &["RS5007"], params: FUSE, faults: FUSE_FAULTS },
    PartParams { part: "5008", sheets: &["RS5008"], params: FUSE, faults: FUSE_FAULTS },
    PartParams { part: "5009", sheets: &["RS5009"], params: FUSE, faults: FUSE_FAULTS },
];

/// Escolher uma curva escreve os tempos dela, e mudar um deles à mão deixa de ser essa curva.
pub fn typical(key: &str, value: &str) -> Vec<(&'static str, String)> {
    let known = CURVES.iter().find(|(curve, _)| *curve == value);
    match (key, known) {
        (FUSE_CURVE, Some((_, seconds))) => vec![
            (SECONDS_AT_TEN, seconds.to_string()),
            (HOUR_MULTIPLE, HOUR.to_string()),
        ],
        (SECONDS_AT_TEN | HOUR_MULTIPLE, _) => vec![(FUSE_CURVE, CUSTOM.into())],
        _ => Vec::new(),
    }
}
