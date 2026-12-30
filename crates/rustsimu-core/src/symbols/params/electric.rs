//! Fontes de tensão, fases, geradores e ligações elétricas.

use super::{air::number, Fault, Kind, Param, PartParams};

const fn setting(key: &'static str, name: &'static str, kind: Kind) -> Param {
    Param {
        key,
        name,
        sheet_name: name,
        kind,
    }
}
const fn volts(min: f64, start: f64) -> Param {
    number("volts", "Tensão", "Tensão", ("V", min, 400., start))
}
pub(super) const fn hz(min: f64, max: f64, start: f64) -> Param {
    number("hz", "Frequência", "Frequência", ("Hz", min, max, start))
}
const fn phase(start: f64) -> Param {
    number("phase", "Defasagem", "Defasagem", ("deg", 0., 360., start))
}
pub(super) const RMS: Param = number(
    "rms",
    "Tensão eficaz",
    "Tensão eficaz",
    ("V", 0., 400., 230.),
);
const AMP: Param = number("amplitude", "Amplitude", "Amplitude", ("V", 0., 400., 5.));
const WRONG: &[Fault] = &[Fault {
    key: "wrong_voltage",
    name: "Tensão incorreta",
    sheet_name: "Tensão incorreta",
    excludes: &[],
    params: &[number(
        "fault_volts",
        "Tensão de falha",
        "Tensão",
        ("V", 0., 400., 0.),
    )],
}];
/// Um ajuste nosso, que a ficha não tem.
const fn ours(
    key: &'static str,
    name: &'static str,
    range: (&'static str, f64, f64, f64),
) -> Param {
    number(key, name, "", range)
}
/// A tensão máxima vai para o aviso; a conta não a usa.
const CAPACITOR: &[Param] = &[
    number(
        "farads",
        "Capacitância",
        "Capacitância",
        ("uF", 1e-4, 1e7, 1.),
    ),
    ours("start_volts", "Tensão inicial", ("V", -400., 400., 0.)),
    ours("rated_volts", "Tensão nominal", ("V", 1., 10_000., 400.)),
    ours(
        "series_ohms",
        "Resistência em série",
        ("Ohm", 0., 1000., 0.),
    ),
    ours(
        "leak_ohms",
        "Resistência de fuga",
        ("Ohm", 1000., 1e12, 1e12),
    ),
];
/// A resistência do fio que não se escreveu (Ω): sem ela, ligada a uma fonte, a corrente de uma
/// bobina nunca parava de crescer.
const WIRE: f64 = 1.;
const COIL: &[Param] = &[
    number(
        "henries",
        "Indutância",
        "Indutância",
        ("mH", 1e-3, 1e4, 100.),
    ),
    ours("winding", "Resistência do fio", ("Ohm", 0., 10_000., WIRE)),
    ours("start_amps", "Corrente inicial", ("A", -100., 100., 0.)),
];
pub(super) const HENRIES: Param = number(
    "henries",
    "Indutância 1",
    "Indutância 1",
    ("mH", 1e-3, 1e4, 595.),
);
const TRANSFORMER: &[Param] = &[
    HENRIES,
    number("turns_1", "Espiras 1", "Espiras 1", ("", 1e-3, 5e4, 600.)),
    number(TURNS_2, "Espiras 2", "Espiras 2", ("", 1e-3, 5e4, 200.)),
    number(
        "coupling",
        "Coeficiente de acoplamento",
        "Coeficiente de acoplamento",
        ("", 0., 1., 0.9),
    ),
    ours(
        "winding",
        "Resistência do fio",
        ("Ohm", 0.001, 10_000., 10. * WIRE),
    ),
];
pub(super) const TURNS_2: &str = "turns_2";
const PLUG: &[Fault] = &[
    Fault {
        key: "open",
        name: "Interrupção da corrente",
        sheet_name: "Interrupção da corrente",
        excludes: &["changed", "grounded"],
        params: &[],
    },
    Fault {
        key: "changed",
        name: "Resistência alterada",
        sheet_name: "Resistência alterada",
        excludes: &["open", "grounded"],
        params: &[number(
            "fault_ohms",
            "Resistência de falha",
            "Resistência",
            ("Ohm", 0.001, 1e8, 100.),
        )],
    },
    Fault {
        key: "grounded",
        name: "Curto à massa",
        sheet_name: "Curto à massa",
        excludes: &["open", "changed"],
        params: &[],
    },
];
const GENERATOR: &[Param] = &[
    setting(
        "wave",
        "Tipo de sinal",
        Kind::Choice {
            options: &[
                ("square", "Retangular"),
                ("sine", "Senoidal"),
                ("triangle", "Triangular"),
                ("dc", "Constante"),
                ("profile", "Perfil"),
            ],
            start: 1,
        },
    ),
    hz(0.01, 100000., 1.),
    AMP,
    number(
        "offset",
        "Deslocamento em y",
        "Deslocamento em y",
        ("V", -400., 400., 0.),
    ),
    number(
        "low",
        "Tensão mínima",
        "Tensão mínima",
        ("V", -400., 400., -400.),
    ),
    number(
        "high",
        "Tensão máxima",
        "Tensão máxima",
        ("V", -400., 400., 400.),
    ),
];

#[rustfmt::skip]
pub(super) const PARTS:&[PartParams]=&[
    PartParams { part: "1080", sheets: &["FS284"], params: CAPACITOR, faults: &[] },
    PartParams { part: "1081", sheets: &["FS285"], params: CAPACITOR, faults: &[] },
    PartParams { part: "1082", sheets: &["FS286"], params: COIL, faults: &[] },
    PartParams { part: "3012", sheets: &["FS287"], params: TRANSFORMER, faults: &[] },
    PartParams { part: "3021", sheets: &["FS259"], params: &[volts(0.,12.)], faults: WRONG },
    PartParams { part: "3022", sheets: &["FS260"], params: &[volts(-400.,5.)], faults: &[] },
    PartParams { part: "3023", sheets: &["FS261"], params: &[setting("supply","Conectado ao potencial",Kind::Switch(true)),volts(0.,12.),setting("enabled","Ligado",Kind::Switch(true))], faults: WRONG },
    PartParams { part: "3025", sheets: &["FS263"], params: &[hz(0.01,1000.,50.),number("rms","Tensão de fase","Tensão de fase",("V",0.,400.,7.))], faults: &[] },
    PartParams { part: "3014", sheets: &["FS265"], params: &[
        number("min_rms","Tensão eficaz mínima","Tensão eficaz mínima",("V",10.,400.,90.)),
        number("min_hz","Frequência CA mínima","Frequência CA mínima",("Hz",10.,100.,30.)),
        number("volts","Tensão CC","Tensão CC",("V",0.,400.,12.)),
        number("efficiency","Rendimento","Rendimento",("",0.1,1.,0.9))], faults: &[] },
    PartParams { part: "3027", sheets: &["FS266"], params: &[RMS,hz(1.,100.,50.),phase(0.)], faults: &[] },
    PartParams { part: "3028", sheets: &["FS267"], params: &[RMS,hz(1.,100.,50.),phase(120.)], faults: &[] },
    PartParams { part: "3029", sheets: &["FS268"], params: &[RMS,hz(1.,100.,50.),phase(240.)], faults: &[] },
    PartParams { part: "3030", sheets: &["FS271"], params: &[setting("connected","Conectado",Kind::Switch(true))], faults: PLUG },
    PartParams { part: "3031", sheets: &["FS273"], params: &[volts(0.1,5.)], faults: &[] },
    PartParams { part: "3032", sheets: &["FS274"], params: &[hz(0.01,10000.,1.),number("duty","Razão cíclica","Razão cíclica",("%",0.,100.,50.)),AMP], faults: &[] },
    PartParams { part: "3033", sheets: &["FS408"], params: &[volts(-400.,0.)], faults: &[] },
    PartParams { part: "3034", sheets: &["FS409"], params: &[volts(-400.,24.)], faults: &[] },
    PartParams { part: "3035", sheets: &["FS410"], params: GENERATOR, faults: &[] },
    PartParams { part: "3036", sheets: &["FS411"], params: GENERATOR, faults: &[] },
];
