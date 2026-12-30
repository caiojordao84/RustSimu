//! Díodos, LED, transístores, tirístores, fotodíodos, operacionais, optoacoplador e fonte de
//! corrente.
//!
//! Escolher o tipo de um díodo ou a cor de um LED escreve também os valores típicos dele
//! ([`typical`]): o ponto de referência de um LED azul não é o de um vermelho.

use super::{air::number, Fault, Kind, Param, PartParams};

pub const DIODE_KIND: &str = "diode_kind";
pub const NORMAL: &str = "normal";
pub const SCHOTTKY: &str = "schottky";
pub const TVS: &str = "tvs";
pub const TVS_BOTH: &str = "tvs_both";
/// A cor de cada canal: a do LED simples é a do primeiro.
pub const LIGHTS: [&str; 2] = ["light", "light_2"];
/// O ponto de referência, a corrente de saturação e a resistência de cada canal.
pub const REF_VOLTS: [&str; 2] = ["ref_volts", "ref_volts_2"];
pub const REF_AMPS: [&str; 2] = ["ref_amps", "ref_amps_2"];
pub const SATURATION: [&str; 2] = ["saturation", "saturation_2"];
pub const SERIES: &str = "series_ohms";
pub const MAX_WATTS: &str = "max_watts";
pub const OPEN: &str = "open";
pub const SHORTED: &str = "shorted";

pub(super) const fn sheet(
    key: &'static str,
    name: &'static str,
    range: (&'static str, f64, f64, f64),
) -> Param {
    number(key, name, name, range)
}
/// Um ajuste nosso, que a ficha não tem.
pub(super) const fn ours(
    key: &'static str,
    name: &'static str,
    range: (&'static str, f64, f64, f64),
) -> Param {
    number(key, name, "", range)
}
pub(super) const fn choice(
    key: &'static str,
    name: &'static str,
    options: &'static [(&'static str, &'static str)],
    start: usize,
) -> Param {
    Param {
        key,
        name,
        sheet_name: "",
        kind: Kind::Choice { options, start },
    }
}

/// A potência máxima vai para o aviso; a conta não a usa.
pub(super) const WATTS: Param = sheet(MAX_WATTS, "Potência máxima", ("W", 0.1, 100_000., 1000.));
pub(super) const fn series(start: f64) -> Param {
    sheet(SERIES, "Resistência em série", ("Ohm", 0.001, 1000., start))
}
pub(super) const fn volts(start: f64) -> Param {
    sheet(
        REF_VOLTS[0],
        "Tensão de referência",
        ("V", 0.1, 100., start),
    )
}
pub(super) const fn milliamps(start: f64) -> Param {
    sheet(
        REF_AMPS[0],
        "Corrente de referência",
        ("mA", 1., 10_000., start),
    )
}
pub(super) const fn saturation(least: f64, start: f64) -> Param {
    sheet(
        SATURATION[0],
        "Corrente de saturação",
        ("A", least, 100., start),
    )
}

pub(super) const BREAK: Param = ours(
    "break_volts",
    "Tensão de ruptura",
    ("V", 1., 10_000., 1000.),
);
const DIODE: &[Param] = &[
    choice(
        DIODE_KIND,
        "Tipo",
        &[
            (NORMAL, "Normal"),
            (SCHOTTKY, "Schottky"),
            (TVS, "TVS de um sentido"),
            (TVS_BOTH, "TVS de dois sentidos"),
        ],
        0,
    ),
    WATTS,
    volts(0.7),
    milliamps(12.6),
    series(0.0341512),
    saturation(1e-15, 7.02767e-9),
    BREAK,
];

/// O nome de cada cor e a luz que se vê. As que não se veem têm uma cor de ensino.
const COLOURS: &[(&str, &str, [u8; 3])] = &[
    ("red", "Vermelho", [0xe6, 0x42, 0x45]),
    ("green", "Verde", [0x16, 0xa6, 0x6a]),
    ("blue", "Azul", [0x32, 0x85, 0xff]),
    ("yellow", "Amarelo", [0xe5, 0xb9, 0x00]),
    ("amber", "Âmbar", [0xf9, 0x95, 0x13]),
    ("orange", "Laranja", [0xf2, 0x6a, 0x19]),
    ("lime", "Lima", [0x91, 0xbf, 0x29]),
    ("cyan", "Ciano", [0x15, 0xba, 0xd3]),
    ("turquoise", "Turquesa", [0x0d, 0xba, 0x99]),
    ("violet", "Violeta", [0x95, 0x50, 0xee]),
    ("pink", "Rosa", [0xf1, 0x56, 0xa8]),
    ("magenta", "Magenta", [0xcb, 0x38, 0xcc]),
    ("cold_white", "Branco frio", [0xdb, 0xed, 0xff]),
    ("white", "Branco neutro", [0xff, 0xff, 0xff]),
    ("warm_white", "Branco quente", [0xff, 0xda, 0x98]),
    ("uv", "Ultravioleta (UV)", [0x85, 0x41, 0xed]),
    ("ir", "Infravermelho (IR)", [0xb0, 0x2b, 0x47]),
];
/// A luz de uma cor, pela chave dela.
pub fn light_of(colour: &str) -> [u8; 3] {
    (COLOURS.iter().find(|(key, ..)| *key == colour)).map_or(COLOURS[0].2, |c| c.2)
}
const COLOUR_NAMES: &[(&str, &str)] = &{
    let mut names = [("", ""); COLOURS.len()];
    let mut i = 0;
    while i < COLOURS.len() {
        names[i] = (COLOURS[i].0, COLOURS[i].1);
        i += 1;
    }
    names
};
const LED: &[Param] = &[
    choice(LIGHTS[0], "Cor", COLOUR_NAMES, 0),
    WATTS,
    volts(2.),
    milliamps(25.),
    series(9.),
    saturation(1e-15, 1e-12),
];
const fn channel(
    key: &'static str,
    (name, sheet_name): (&'static str, &'static str),
    range: (&'static str, f64, f64, f64),
) -> Param {
    number(key, name, sheet_name, range)
}
/// Os dois canais, pela ordem da ficha. O segundo é o que conduz do borne 1 para o 2.
const TWO_LEDS: &[Param] = &[
    choice(LIGHTS[0], "Cor do canal 1", COLOUR_NAMES, 1),
    choice(LIGHTS[1], "Cor do canal 2", COLOUR_NAMES, 0),
    WATTS,
    series(9.),
    channel(
        REF_VOLTS[1],
        ("Canal 2 · tensão de referência", "Tensão de referência"),
        ("V", 0.1, 100., 2.),
    ),
    channel(
        REF_AMPS[1],
        ("Canal 2 · corrente de referência", "Corrente de referência"),
        ("mA", 1., 10_000., 25.),
    ),
    channel(
        SATURATION[1],
        ("Canal 2 · corrente de saturação", "Corrente de saturação"),
        ("A", 1e-15, 100., 1e-12),
    ),
    channel(
        REF_VOLTS[0],
        ("Canal 1 · tensão de referência", "Tensão de referência"),
        ("V", 0.1, 100., 2.2),
    ),
    channel(
        REF_AMPS[0],
        ("Canal 1 · corrente de referência", "Corrente de referência"),
        ("mA", 1., 10_000., 30.),
    ),
    channel(
        SATURATION[0],
        ("Canal 1 · corrente de saturação", "Corrente de saturação"),
        ("A", 1e-15, 100., 1e-12),
    ),
];
const ZENER: &[Param] = &[
    volts(0.7),
    milliamps(9.),
    saturation(1e-10, 1e-10),
    sheet("zener_volts", "Tensão Zener", ("V", 0.1, 100., 10.)),
    sheet(
        "zener_amps",
        "Corrente na tensão Zener",
        ("mA", 1., 10_000., 15.),
    ),
];
const fn bipolar(gain: f64) -> [Param; 4] {
    [
        sheet("gain", "Ganho direto de corrente", ("", 0.1, 1000., gain)),
        sheet(
            "reverse_gain",
            "Ganho reverso de corrente",
            ("", 0.1, 1000., 1.),
        ),
        sheet(
            SATURATION[0],
            "Corrente de saturação",
            ("A", 1e-16, 1e-3, 8.81138e-14),
        ),
        sheet("early", "Tensão Early direta", ("V", 1., 1000., 64.)),
    ]
}
const fn jfet(threshold: (f64, f64, f64), beta: f64, lambda: f64) -> [Param; 3] {
    let (min, max, start) = threshold;
    [
        sheet("threshold", "Tensão de limiar", ("V", min, max, start)),
        sheet(
            "beta",
            "Parâmetro de transcondutância",
            ("A/V2", 1e-6, 1e-1, beta),
        ),
        sheet(
            "lambda",
            "Modulação do comprimento do canal",
            ("1/V", 1e-6, 1e-1, lambda),
        ),
    ]
}
/// A tensão de limiar e a da porta escrevem-se sem sinal, também no canal P.
const fn mosfet(threshold: f64, ohms: f64) -> [Param; 3] {
    [
        ours("threshold", "Tensão de limiar", ("V", 0.5, 10., threshold)),
        ours("on_ohms", "Resistência ligado", ("Ohm", 0.001, 100., ohms)),
        ours("gate_volts", "Tensão da porta, ligado", ("V", 1., 20., 10.)),
    ]
}
const IGBT: &[Param] = &[
    sheet("threshold", "Tensão de limiar", ("V", 0.5, 10., 5.5)),
    sheet("on_volts", "Queda ligado", ("V", 0.5, 5., 1.8)),
    sheet("on_amps", "Corrente nominal", ("A", 0.1, 1000., 20.)),
    sheet("gate_volts", "Tensão da porta, ligado", ("V", 5., 20., 15.)),
    Param {
        key: "diode",
        name: "Diodo em antiparalelo",
        sheet_name: "Diodo em antiparalelo",
        kind: Kind::Switch(false),
    },
];
const OPTOCOUPLER: &[Param] = &[
    volts(1.2),
    milliamps(10.),
    sheet(
        "transfer",
        "Relação de transferência",
        ("%", 1., 1000., 100.),
    ),
];
const CURRENT_SOURCE: &[Param] = &[
    sheet("amps", "Corrente", ("mA", -10_000., 10_000., 10.)),
    sheet("limit", "Limite de tensão", ("V", 0.1, 400., 24.)),
    Param {
        key: "enabled",
        name: "Ligado",
        sheet_name: "Ligado",
        kind: Kind::Switch(true),
    },
];

/// O ponto em que um tirístor ou um TRIAC conduz, e o que o dispara e o segura.
const LATCH: &[Param] = &[
    ours("gate_amps", "Corrente de disparo", ("mA", 0.01, 500., 5.)),
    ours(
        "gate_volts",
        "Tensão de disparo da porta",
        ("V", 0.1, 10., 0.8),
    ),
    ours("latching", "Corrente de engate", ("mA", 0.1, 5000., 20.)),
    ours("holding", "Corrente de manutenção", ("mA", 0.1, 5000., 10.)),
    ours("on_volts", "Queda ligado", ("V", 0.1, 5., 1.2)),
    ours("on_amps", "Corrente nominal", ("A", 0.1, 1000., 8.)),
    ours("breakover", "Tensão de ruptura", ("V", 10., 10_000., 600.)),
];
const DIAC: &[Param] = &[
    ours("breakover", "Tensão de disparo", ("V", 1., 400., 32.)),
    ours("holding", "Corrente de manutenção", ("mA", 0.01, 5000., 1.)),
    ours("on_volts", "Queda ligado", ("V", 0.1, 400., 26.)),
    ours("on_amps", "Corrente nominal", ("A", 0.001, 100., 0.1)),
];
const UNIJUNCTION: &[Param] = &[
    ours(
        "bases",
        "Resistência entre as bases",
        ("kOhm", 0.1, 1000., 7.),
    ),
    ours("standoff", "Relação intrínseca", ("", 0.1, 0.95, 0.6)),
    ours("peak_amps", "Corrente de pico", ("uA", 0.01, 1000., 5.)),
    ours("valley_amps", "Corrente de vale", ("mA", 0.01, 1000., 4.)),
    ours("on_ohms", "Resistência ligado", ("Ohm", 1., 1000., 50.)),
];
/// A luz que chega a um fotodíodo (lx).
pub const LUX: &str = "lux";
const DARK: Param = sheet("dark", "Corrente de escuro", ("uA", 1e-6, 1000., 1e-3));
const fn short_circuit(start: f64) -> Param {
    sheet(
        "short_amps",
        "Corrente de curto a 100 lx",
        ("uA", 0.001, 1000., start),
    )
}
const PHOTODIODE: &[Param] = &[
    sheet(LUX, "Iluminância", ("lx", 0., 100_000., 0.)),
    DARK,
    short_circuit(2.),
];
/// A lâmpada que ilumina outra peça, e a parte da luz que se tapa.
pub(super) const LAMP: [Param; 4] = [
    sheet("rated_volts", "Tensão nominal", ("V", 0.1, 400., 12.)),
    sheet("rated_watts", "Potência nominal", ("W", 0.1, 10_000., 2.4)),
    sheet("cold", "Razão R fria / R quente", ("", 0.001, 1000., 0.1)),
    sheet("cover", "Cobertura", ("", 0., 1., 0.)),
];
const LIT_PHOTODIODE: &[Param] = &[LAMP[0], LAMP[1], LAMP[2], LAMP[3], DARK, short_circuit(10.)];
/// O modelo linear não tem limites na saída.
pub const LINEAR: &str = "linear";
pub const AMPLIFIER_MODEL: &str = "model";
const MODEL: Param = Param {
    key: AMPLIFIER_MODEL,
    name: "Modelo físico",
    sheet_name: "Modelo físico",
    kind: Kind::Choice {
        options: &[(LINEAR, "Modelo linear"), ("real", "Modelo não linear")],
        start: 1,
    },
};
const OPEN_GAIN: Param = sheet("gain", "Ganho em malha aberta", ("", 1., 1e7, 200_000.));
const INPUT: Param = sheet(
    "input_ohms",
    "Resistência de entrada",
    ("MOhm", 0.001, 1e3, 6.3),
);
const OUTPUT: Param = sheet(
    "output_ohms",
    "Resistência de saída",
    ("Ohm", 1., 1000., 10.),
);
const UPPER: Param = sheet("upper", "Limite superior de controle", ("%", 1., 100., 92.));
const LOWER: Param = sheet("lower", "Limite inferior de controle", ("%", 1., 100., 83.));
const OFFSET: Param = sheet("offset", "Tensão de desvio", ("V", -10., 10., 0.));
const SLEW: Param = sheet(
    "slew",
    "Taxa máxima de variação",
    ("V/us", 0.01, 100_000., 0.5),
);
const AMPLIFIER: &[Param] = &[
    MODEL,
    OPEN_GAIN,
    INPUT,
    OUTPUT,
    sheet("most", "Tensão máxima", ("V", -400., 400., 15.)),
    sheet("least", "Tensão mínima", ("V", -400., 400., -15.)),
    UPPER,
    LOWER,
    OFFSET,
    SLEW,
];
const SUPPLIED_AMPLIFIER: &[Param] = &[MODEL, OPEN_GAIN, INPUT, OUTPUT, UPPER, LOWER, OFFSET, SLEW];

pub const BLOWN: &str = "lamp_blown";
pub(super) const LIT_FAULTS: &[Fault] = &[
    FAULTS[0],
    FAULTS[1],
    fault(BLOWN, "Lâmpada queimada", "", &[]),
];
/// A saída de um operacional encostada ao limite de cima.
pub const STUCK: &str = "stuck";
const AMPLIFIER_FAULTS: &[Fault] = &[
    fault(OPEN, "Interrupção da corrente", "", &[STUCK]),
    fault(STUCK, "Saída presa no máximo", "", &[OPEN]),
];

/// As duas avarias de qualquer semicondutor. A coleção de referência não as tem.
pub(super) const FAULTS: &[Fault] = &faults("");
/// As mesmas nas peças com ficha nossa.
const OWN_FAULTS: &[Fault] = &[
    fault(
        OPEN,
        "Interrupção da corrente",
        "Interrupção da corrente",
        &[SHORTED],
    ),
    fault(
        SHORTED,
        "Curto-circuito interno",
        "Curto-circuito interno",
        &[OPEN],
    ),
];
const fn faults(sheet_name: &'static str) -> [Fault; 2] {
    [
        fault(OPEN, "Interrupção da corrente", sheet_name, &[SHORTED]),
        fault(SHORTED, "Curto-circuito interno", sheet_name, &[OPEN]),
    ]
}
const fn fault(
    key: &'static str,
    name: &'static str,
    sheet_name: &'static str,
    excludes: &'static [&'static str],
) -> Fault {
    Fault {
        key,
        name,
        sheet_name,
        excludes,
        params: &[],
    }
}
const SOURCE_FAULTS: &[Fault] = &[
    fault(
        OPEN,
        "Interrupção da corrente",
        "Interrupção da corrente",
        &["wrong_current"],
    ),
    Fault {
        params: &[number(
            "fault_amps",
            "Corrente de falha",
            "Corrente",
            ("mA", -10_000., 10_000., 0.),
        )],
        ..fault(
            "wrong_current",
            "Corrente incorreta",
            "Corrente incorreta",
            &[OPEN],
        )
    },
];

#[rustfmt::skip]
pub(super) const PARTS:&[PartParams]=&[
    PartParams { part: "3016", sheets: &["FS288"], params: DIODE, faults: FAULTS },
    PartParams { part: "1083", sheets: &["RS1083"], params: CURRENT_SOURCE, faults: SOURCE_FAULTS },
    PartParams { part: "1085", sheets: &["RS1085"], params: IGBT, faults: OWN_FAULTS },
    PartParams { part: "1086", sheets: &["RS1086"], params: OPTOCOUPLER, faults: OWN_FAULTS },
    PartParams { part: "1087", sheets: &["FS289","FS290","FS291"], params: LED, faults: FAULTS },
    PartParams { part: "1088", sheets: &["FS292"], params: TWO_LEDS, faults: FAULTS },
    PartParams { part: "1089", sheets: &["RS1089"], params: TWO_LEDS, faults: OWN_FAULTS },
    PartParams { part: "1090", sheets: &["FS293"], params: ZENER, faults: FAULTS },
    PartParams { part: "1091", sheets: &["FS294"], params: &bipolar(120.), faults: FAULTS },
    PartParams { part: "1092", sheets: &["FS295"], params: &bipolar(230.), faults: FAULTS },
    PartParams { part: "1093", sheets: &["FS296"], params: &jfet((-20.,0.,-3.),1.304e-3,2.25e-3), faults: FAULTS },
    PartParams { part: "1094", sheets: &["FS297"], params: &jfet((0.,20.,2.5),1.271e-3,0.04), faults: FAULTS },
    PartParams { part: "1095", sheets: &["FS298"], params: &mosfet(3.,0.07), faults: FAULTS },
    PartParams { part: "1096", sheets: &["FS299"], params: &mosfet(3.,10.), faults: FAULTS },
    PartParams { part: "1097", sheets: &["FS300"], params: UNIJUNCTION, faults: FAULTS },
    PartParams { part: "1098", sheets: &["FS301"], params: LATCH, faults: FAULTS },
    PartParams { part: "1099", sheets: &["FS302"], params: DIAC, faults: FAULTS },
    PartParams { part: "1100", sheets: &["FS303"], params: LATCH, faults: FAULTS },
    PartParams { part: "1101", sheets: &["FS304"], params: PHOTODIODE, faults: FAULTS },
    PartParams { part: "1102", sheets: &["FS305"], params: LIT_PHOTODIODE, faults: LIT_FAULTS },
    PartParams { part: "1103", sheets: &["FS306"], params: AMPLIFIER, faults: AMPLIFIER_FAULTS },
    PartParams { part: "1104", sheets: &["FS307"], params: SUPPLIED_AMPLIFIER, faults: AMPLIFIER_FAULTS },
];

/// O ponto de referência de uma cor: a tensão (V), a corrente (mA) e a resistência em série (Ω). O
/// vermelho, o verde e o azul são os das fichas; as outras cores, valores típicos.
fn reference(colour: &str) -> [f64; 3] {
    match colour {
        "red" => [2., 25., 9.],
        "green" => [2.2, 30., 9.],
        "blue" => [4., 35., 12.5],
        "ir" => [1.3, 25., 3.],
        "yellow" | "amber" | "orange" | "lime" => [2.1, 25., 9.],
        "uv" => [3.6, 25., 12.5],
        _ => [3.3, 25., 12.5],
    }
}

/// Os outros ajustes que mudam com a escolha de uma opção: a chave e o valor típico de cada um.
pub fn typical(part: &str, key: &str, value: &str) -> Vec<(&'static str, f64)> {
    if key == DIODE_KIND {
        let [volts, milliamps, ohms, amps, limit] = match value {
            SCHOTTKY => [0.3, 100., 0.1, 1e-6, 40.],
            TVS | TVS_BOTH => [0.7, 12.6, 0.0341512, 7.02767e-9, 26.7],
            _ => [0.7, 12.6, 0.0341512, 7.02767e-9, 1000.],
        };
        return vec![
            (REF_VOLTS[0], volts),
            (REF_AMPS[0], milliamps),
            (SERIES, ohms),
            (SATURATION[0], amps),
            ("break_volts", limit),
        ];
    }
    let Some(channel) = LIGHTS.iter().position(|light| *light == key) else {
        return Vec::new();
    };
    let [volts, milliamps, ohms] = reference(value);
    let mut all = vec![(REF_VOLTS[channel], volts), (REF_AMPS[channel], milliamps)];
    // No bicolor, a resistência em série é dos dois.
    if part == "1087" {
        all.push((SERIES, ohms));
    }
    all
}
