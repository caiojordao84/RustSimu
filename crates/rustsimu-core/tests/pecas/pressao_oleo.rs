//! As válvulas de pressão do óleo: limitadoras, contrabalanço, sequência, prioridade, redutoras,
//! compensadores, o comando manual, a antichoque e o pressostato (FS189 a FS216 e FS219).
//!
//! Cada peça escreve aqui a conta dela, em bar e l/min; `bloqueio_oleo/conta.rs` acha as pressões.

use crate::bloqueio_oleo::conta::{case, valve, At, Case, Flow, Settings, Valve};
use crate::circuito_oleo::{attach, opening, reads, rig, Bar, Drawn, End, Out};
use crate::ensaio::{set, PART};
use rustsimu_core::symbols::params::flow::{
    AREA_RATIO, CRACKING_PRESSURE, HYSTERESIS, PRESSURE_BAND, STUCK_CLOSED, STUCK_OPEN,
    SWITCH_PRESSURE,
};
use rustsimu_core::symbols::params::meters::{OFF_SCALE, SLOPE, ZERO_OFFSET};
use rustsimu_core::symbols::params::oil_flow as p;
use rustsimu_core::symbols::params::oil_supply::{PUMP_FLOW, RESISTANCE, SPRING};
use End::{Hose, Pump, Shut, Tank};

/// Quanto abre uma limitadora com esta pressão a mais do que a das costas dela.
fn relieves(s: &Settings, bar: f64) -> f64 {
    let asked = s.bar(CRACKING_PRESSURE);
    let opens = match s.failed(OFF_SCALE) {
        true => s.bar(ZERO_OFFSET) + s.n(SLOPE) * asked,
        false => asked,
    };
    opening(bar - opens, s.bar(PRESSURE_BAND))
}

fn relief(s: &Settings, at: &At) -> Flow {
    let open = relieves(s, at.p("P") - at.p("T"));
    at.q(["P", "T"], s.n(RESISTANCE), open)
}

const RELIEVING: Case = case("a descarregar", &[("P", Pump(10.0, 300.0)), ("T", Tank)], 1);
const BACKED: Case = case(
    "com pressão em T",
    &[("P", Pump(10.0, 300.0)), ("T", Hose(0.2))],
    1,
);
const QUIET: Case = case("fechada", &[("P", Pump(10.0, 25.0)), ("T", Tank)], 0);
const REFILLING: Case = case(
    "de T para P",
    &[("T", Pump(10.0, 100.0)), ("P", Hose(0.2))],
    2,
);

/// A escala desviada: o ajuste diz uma pressão, e a mola tem outra.
fn off_scale(valve: &Valve) {
    let ends = RELIEVING.ends;
    for (zero, slope) in [(0.0, 0.5), (-1.0, 1.0), (2.0, 1.5), (0.0, 0.0), (0.0, 10.0)] {
        let changes = [(OFF_SCALE, 1.0), (ZERO_OFFSET, zero), (SLOPE, slope)];
        let what = format!("{}, escala {zero} MPa + {slope}", valve.class);
        valve.measure(&what, ends, &changes);
    }
}

/// FS189.
#[test]
fn limitadora() {
    let shown = |case: Case| Case {
        drawn: case.drawn * 1000,
        ..case
    };
    let cases = [RELIEVING, BACKED, QUIET].map(shown);
    let valve = valve("HLIMP", |s, at| vec![relief(s, at)], &cases);
    valve.prove();
    off_scale(&valve);
}

/// FS190. A retenção ao lado deixa o óleo voltar.
#[test]
fn limitadora_com_retencao() {
    fn model(s: &Settings, at: &At) -> Vec<Flow> {
        let mut flows = vec![relief(s, at)];
        let resistance = s.n(p::CHECK_RESISTANCE);
        match () {
            () if s.failed(STUCK_CLOSED) => {}
            () if s.failed(STUCK_OPEN) => flows.push(at.q(["T", "P"], resistance, 1.0)),
            () => flows.push(at.check(["T", "P"], resistance, 1.0)),
        }
        flows
    }
    let valve = valve("HLIMD", model, &[RELIEVING, BACKED, QUIET, REFILLING]);
    valve.prove();
    off_scale(&valve);
    for (fault, back, ahead) in [(STUCK_CLOSED, 0.0, 0.0), (STUCK_OPEN, 10.0, 10.0)] {
        let b = valve.measure("de T para P", REFILLING.ends, &[(fault, 1.0)]);
        reads(fault, &b, &[(Out("P"), back)]);
        let b = valve.measure("de P para T", QUIET.ends, &[(fault, 1.0)]);
        reads(fault, &b, &[(Out("T"), ahead)]);
    }
}

/// FS191. A pressão em T não conta para a abertura.
#[test]
fn limitadora_balanceada() {
    valve(
        "HLIMB",
        |s, at| {
            let main = at.q(["P", "T"], s.n(RESISTANCE), relieves(s, at.p("P")));
            vec![main, at.check(["T", "P"], s.n(p::CHECK_RESISTANCE), 1.0)]
        },
        &[RELIEVING, BACKED, QUIET, REFILLING],
    )
    .prove();
}

/// FS192.
#[test]
fn limitadora_dupla() {
    valve(
        "HLIM2",
        |s, at| {
            let resistance = s.n(RESISTANCE);
            let ahead = at.p("A") - at.p("B");
            vec![
                at.q(["A", "B"], resistance, relieves(s, ahead)),
                at.q(["B", "A"], resistance, relieves(s, -ahead)),
                at.leak(["A", "B"], s.n(p::VALVE_LEAKAGE)),
            ]
        },
        &[
            case("de A para B", &[("A", Pump(10.0, 300.0)), ("B", Tank)], 1),
            case(
                "de B para A",
                &[("B", Pump(10.0, 300.0)), ("A", Hose(0.2))],
                2,
            ),
            case("fechada", &[("A", Pump(10.0, 80.0)), ("B", Hose(0.2))], 0),
        ],
    )
    .prove();
}

/// FS198. Os dois estágios juntos, com o comando a escoar em T.
#[test]
fn limitadora_pilotada() {
    valve(
        "HLPT",
        |s, at| vec![relief(s, at)],
        &[RELIEVING, BACKED, QUIET],
    )
    .prove();
}

/// O óleo que passa num bocal (l/min por √bar): seis décimos da secção, com óleo de 870 kg/m³.
pub fn nozzle(mm: f64) -> f64 {
    let area = std::f64::consts::PI * mm * mm / 4.0;
    0.6 * area * 1e-6 * (2.0 * 1e5 / 870.0_f64).sqrt() * 1000.0 * 60.0
}

fn through_nozzle(at: &At, ways: [&'static str; 2], mm: f64, open: f64) -> Flow {
    at.q(ways, 1.0, nozzle(mm) * open)
}

/// FS199. A pressão conta-se contra o dreno: a de T não a muda.
#[test]
fn limitadora_com_dreno() {
    valve(
        "HLPY",
        |s, at| {
            let open = relieves(s, at.p("P") - at.p("Y"));
            vec![
                at.q(["P", "T"], s.n(RESISTANCE), open),
                through_nozzle(at, ["P", "Y"], 0.5, open),
            ]
        },
        &[
            case(
                "a descarregar",
                &[("P", Pump(10.0, 300.0)), ("T", Hose(0.2)), ("Y", Tank)],
                1,
            ),
            case(
                "com pressão no dreno",
                &[("P", Pump(10.0, 300.0)), ("T", Tank), ("Y", Hose(200.0))],
                1,
            ),
            case(
                "fechada",
                &[("P", Pump(10.0, 30.0)), ("T", Tank), ("Y", Tank)],
                0,
            ),
        ],
    )
    .prove();
}

/// FS200. O que se liga a X manda na pressão: fechado, é a do comando; ao tanque, quase nenhuma.
#[test]
fn limitadora_remota() {
    fn model(s: &Settings, at: &At) -> Vec<Flow> {
        let pilot = at.p("X") - at.p("Y") - s.bar(p::PILOT_OPENS);
        let pilot = opening(pilot, s.bar(p::PILOT_BAND));
        let main = at.p("P") - at.p("X") - s.bar(CRACKING_PRESSURE);
        let main = opening(main, s.bar(PRESSURE_BAND));
        vec![
            at.q(["P", "T"], s.n(RESISTANCE), main),
            at.leak(["P", "T"], s.n(p::VALVE_LEAKAGE)),
            through_nozzle(at, ["P", "X"], s.n(p::NOZZLE), 1.0),
            at.q(["X", "Y"], s.n(p::PILOT_RESISTANCE), pilot),
            at.leak(["X", "Y"], s.n(p::PILOT_LEAKAGE)),
        ]
    }
    let own = &[
        ("P", Pump(10.0, 300.0)),
        ("T", Tank),
        ("X", Shut),
        ("Y", Tank),
    ];
    let vented = &[
        ("P", Pump(10.0, 300.0)),
        ("T", Tank),
        ("X", Tank),
        ("Y", Tank),
    ];
    // Um bocal quase tapado demora horas a encher o comando.
    let own = case("X fechado", own, 1).keeping(&[p::NOZZLE]);
    let valve = valve("HLPX", model, &[own, case("X ao tanque", vented, 1)]);
    valve.prove();
    valve.measure("bocal de 1 mm", own.ends, &[(p::NOZZLE, 1.0)]);
}

/// FS212. Uma limitadora e uma retenção em cada ramal.
#[test]
fn antichoque() {
    fn model(s: &Settings, at: &At) -> Vec<Flow> {
        let line = |name, [opens, band, resistance]: [&str; 3]| {
            let over = at.p(name) - at.p("T") - s.bar(opens);
            let resistance = s.n(resistance);
            [
                at.q([name, "T"], resistance, opening(over, s.bar(band))),
                at.check(["T", name], resistance, 1.0),
            ]
        };
        let a = line("A1", [CRACKING_PRESSURE, PRESSURE_BAND, RESISTANCE]);
        let b = line(
            "B1",
            [p::SECOND_OPENS, p::SECOND_BAND, p::SECOND_RESISTANCE],
        );
        // Os ramais atravessam a peça sem perder quase nada.
        let across = [["A1", "A2"], ["B1", "B2"]].map(|ways| at.q(ways, 1e-4, 1.0));
        a.into_iter().chain(b).chain(across).collect()
    }
    valve(
        "HCHOQ",
        model,
        &[
            case(
                "choque em A",
                &[
                    ("A1", Pump(10.0, 300.0)),
                    ("A2", Shut),
                    ("B1", Tank),
                    ("T", Tank),
                ],
                1,
            ),
            case(
                "choque em B",
                &[
                    ("B1", Pump(10.0, 300.0)),
                    ("B2", Shut),
                    ("A1", Tank),
                    ("T", Tank),
                ],
                2,
            ),
            case(
                "a trabalhar",
                &[("A1", Pump(10.0, 300.0)), ("A2", Hose(0.2)), ("T", Tank)],
                0,
            ),
            case(
                "a repor óleo",
                &[
                    ("T", Pump(10.0, 100.0)),
                    ("A1", Hose(0.2)),
                    ("B1", Hose(0.2)),
                    ("A2", Shut),
                    ("B2", Shut),
                ],
                12,
            ),
        ],
    )
    .prove();
}

fn counterbalance(s: &Settings, at: &At, behind: f64) -> Vec<Flow> {
    let push = at.p("P") + s.n(AREA_RATIO) * at.p("X") - behind;
    vec![
        at.q(["P", "T"], s.n(RESISTANCE), relieves(s, push)),
        at.check(["T", "P"], s.n(p::CHECK_RESISTANCE), 1.0),
    ]
}

const HOLDING: &[Case] = &[
    case(
        "a carga abre-a",
        &[("P", Pump(10.0, 300.0)), ("T", Hose(0.2)), ("X", Tank)],
        1,
    ),
    case(
        "a carga segura",
        &[("P", Pump(10.0, 25.0)), ("T", Hose(0.2)), ("X", Tank)],
        0,
    ),
    case(
        "o piloto ajuda",
        &[
            ("P", Pump(10.0, 100.0)),
            ("T", Hose(0.2)),
            ("X", Pump(1.0, 8.0)),
        ],
        1,
    ),
    case(
        "de T para P",
        &[("T", Pump(10.0, 100.0)), ("P", Hose(0.2)), ("X", Tank)],
        2,
    ),
];

/// FS193.
#[test]
fn contrabalanco() {
    valve("HCB1", |s, at| counterbalance(s, at, at.p("T")), HOLDING).prove();
}

/// FS194. A pressão em T não a fecha.
#[test]
fn contrabalanco_sem_t() {
    valve("HCB2", |s, at| counterbalance(s, at, 0.0), HOLDING).prove();
}

const IN_SEQUENCE: &[Case] = &[
    case(
        "X com pressão",
        &[
            ("P", Pump(10.0, 200.0)),
            ("X", Pump(1.0, 60.0)),
            ("A", Hose(0.1)),
        ],
        1,
    ),
    case(
        "X a meio da faixa",
        &[
            ("P", Pump(10.0, 200.0)),
            ("X", Pump(1.0, 34.0)),
            ("A", Tank),
        ],
        1,
    ),
    case(
        "X sem pressão que chegue",
        &[
            ("P", Pump(10.0, 200.0)),
            ("X", Pump(1.0, 29.0)),
            ("A", Tank),
        ],
        0,
    ),
];

/// FS195 e FS196. Uma conta a pressão de X contra a de A; na outra, a mola escoa cá para fora.
#[test]
fn sequencia() {
    valve(
        "HSEQ1",
        |s, at| {
            let open = relieves(s, at.p("X") - at.p("A"));
            vec![at.q(["P", "A"], 0.1, open)]
        },
        IN_SEQUENCE,
    )
    .prove();
    valve(
        "HSEQ2",
        |s, at| vec![at.q(["P", "A"], s.n(RESISTANCE), relieves(s, at.p("X")))],
        IN_SEQUENCE,
    )
    .prove();
}

/// FS197. CF recebe primeiro; o que lhe sobra vai para EF.
#[test]
fn prioridade() {
    fn model(s: &Settings, at: &At) -> Vec<Flow> {
        let (spring, band) = (s.bar(SPRING), s.bar(PRESSURE_BAND));
        // Parado, o bocal do comando não perde nada: o comando tem a pressão de CF.
        let pilot = at.p("CF") - at.p("LS");
        vec![
            at.q(
                ["P", "CF"],
                s.n(RESISTANCE),
                opening(spring + band - pilot, band),
            ),
            at.q(
                ["P", "EF"],
                s.n(p::TO_EXCESS),
                opening(pilot - spring, band),
            ),
            at.q(["CF", "LS"], s.n(p::LOAD_ORIFICE), 1.0),
        ]
    }
    valve(
        "HPRI",
        model,
        &[
            case(
                "CF parado",
                &[
                    ("P", Pump(10.0, 200.0)),
                    ("CF", Shut),
                    ("EF", Hose(0.2)),
                    ("LS", Tank),
                ],
                1,
            ),
            case(
                "CF a gastar tudo",
                &[
                    ("P", Pump(10.0, 200.0)),
                    ("CF", Hose(0.05)),
                    ("EF", Hose(0.2)),
                    ("LS", Tank),
                ],
                0,
            ),
            case(
                "com pressão em LS",
                &[
                    ("P", Pump(10.0, 200.0)),
                    ("CF", Hose(1.0)),
                    ("EF", Hose(0.2)),
                    ("LS", Hose(1000.0)),
                ],
                1,
            ),
        ],
    )
    .prove();
}

/// FS219. Fecha na pressão de comutação e só abre quando desce a histerese.
#[test]
fn pressostato() {
    // 1 bar·min²/l²: 5 l/min são 25 bar.
    let mut b = rig("HPRES", &[("1", Pump(5.0, 200.0))]);
    attach(&mut b, "1", "9ZB", Hose(1.0), 1);
    let at = |b: &mut crate::comum::bancada::Bench, bar: f64, closed: bool| {
        set(b, "9Z1", PUMP_FLOW, bar.sqrt());
        b.run_ms(1000);
        reads("pressostato", b, &[(Bar("1"), bar)]);
        assert_eq!(b.active(PART), closed, "{bar} bar");
    };
    for extension in crate::ensaio::FORMATS {
        // O ajuste, a histerese, e onde fecha e abre.
        for (set_mpa, back_mpa) in [(3.0, 0.0), (3.0, 1.0), (0.5, 0.2), (12.0, 10.0)] {
            let mut b = b.reopened(extension);
            set(&mut b, PART, SWITCH_PRESSURE, set_mpa);
            set(&mut b, PART, HYSTERESIS, back_mpa);
            let (closes, opens) = (set_mpa * 10.0, (set_mpa - back_mpa) * 10.0);
            at(&mut b, closes * 0.95, false);
            at(&mut b, closes * 1.05, true);
            if back_mpa > 0.0 {
                at(&mut b, (closes + opens) / 2.0, true);
            }
            at(&mut b, opens * 0.95, false);
        }
        // O ajuste mais baixo é abaixo do repouso: está sempre fechado. Ao mais alto não se chega.
        let mut low = b.reopened(extension);
        set(&mut low, PART, SWITCH_PRESSURE, -0.1);
        at(&mut low, 1.0, true);
        let mut high = b.reopened(extension);
        set(&mut high, PART, SWITCH_PRESSURE, 40.0);
        at(&mut high, 150.0, false);
        reads("aberto", &high, &[(Drawn, 0.0)]);
    }
}
