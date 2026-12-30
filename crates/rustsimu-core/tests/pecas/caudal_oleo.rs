//! O caudal do óleo: bocais, orifícios, reguladoras, divisores e a válvula de lavagem (FS220 a
//! FS231).
//!
//! Cada peça escreve aqui a conta dela, em bar e l/min; as pressões saem de `bloqueio_oleo/conta.rs`.

use crate::bloqueio_oleo::conta::{case, valve, At, Case, Flow, Settings, Valve};
use crate::circuito_oleo::{opening, reads, rig, Drawn, End, Out};
use crate::comum::bancada::{near, Bench};
use crate::ensaio::{regulate, PART};
use rustsimu_core::editing::properties::Change;
use rustsimu_core::sim::fluids::live_reading_in;
use rustsimu_core::symbols::params::air::{NOMINAL_FLOW, OPENING};
use rustsimu_core::symbols::params::flow::{
    CRACKING_PRESSURE, PRESSURE_BAND, STUCK_CLOSED, STUCK_OPEN,
};
use rustsimu_core::symbols::params::oil_flow::{CHECK_RESISTANCE, SECOND_RESISTANCE};
use rustsimu_core::symbols::params::oil_regulators as p;
use rustsimu_core::symbols::params::oil_supply::{RESISTANCE, SPRING};
use rustsimu_core::text::i18n::AppLanguage;
use End::{Hose, Pump, Shut, Tank};

const FORWARD: Case = case(
    "de 1 para 2",
    &[("1", Pump(10.0, 100.0)), ("2", Hose(0.5))],
    0,
);
const BACKWARD: Case = case(
    "de 2 para 1",
    &[("2", Pump(10.0, 100.0)), ("1", Hose(0.5))],
    0,
);

fn whole(s: &Settings, at: &At) -> Vec<Flow> {
    vec![at.q(["1", "2"], s.n(RESISTANCE), 1.0)]
}

/// FS220.
#[test]
fn bocal() {
    valve("HBOC", whole, &[FORWARD, BACKWARD]).prove();
}

/// FS222.
#[test]
fn orificio() {
    valve("HORI", whole, &[FORWARD, BACKWARD]).prove();
}

fn throttled(s: &Settings, at: &At) -> Vec<Flow> {
    vec![at.q(["1", "2"], s.n(RESISTANCE), s.n(OPENING) / 100.0)]
}

/// Com 100 bar e a mangueira de 0,5: 0,19 / 0,25² + 0,5 dão 5,30 l/min.
#[track_caller]
fn a_quarter_open(class: &str) {
    let mut b = rig(class, &[("1", Pump(500.0, 100.0)), ("2", Hose(0.5))]);
    regulate(&mut b, 25.0);
    b.run_ms(2000);
    near(class, -b.lpm_at(PART, "2"), 5.30, 0.06);
}

/// FS223. Regula-se nos ajustes ou com o cursor.
#[test]
fn orificio_variavel() {
    let part = valve("HORV", throttled, &[FORWARD, BACKWARD]);
    part.prove();
    part.measure("a um terço", FORWARD.ends, &[(OPENING, 33.0)]);
    a_quarter_open("HORV");
}

fn constant(class: &str, ends: &[(&str, End)], lpm: f64) -> Bench {
    let mut b = rig(class, ends);
    b.change(PART, Change::Param(p::REGULATES, p::BY_FLOW.into()));
    b.change(PART, Change::Param(p::SET_FLOW, lpm.to_string()));
    b
}

/// O caudal certo, seja qual for a carga a seguir, e nunca mais do que o que chega.
#[track_caller]
fn keeps_its_flow(class: &str) {
    for load in [0.01, 1.0, 3.0] {
        for (lpm, passes) in [(0.0, 0.0), (2.5, 2.5), (5.0, 5.0), (1000.0, 10.0)] {
            let ends = [("1", Pump(10.0, 400.0)), ("2", Hose(load))];
            let mut b = constant(class, &ends, lpm).reopened("qet");
            b.run_ms(3000);
            let what = format!("{class}: {lpm} l/min com {load}");
            reads(&what, &b, &[(Out("2"), passes), (Drawn, 0.0)]);
        }
    }
    let mut b = constant(class, FORWARD.ends, 5.0);
    regulate(&mut b, 3.3);
    b.run_ms(2000);
    reads("pelo cursor", &b, &[(Out("2"), 3.3)]);
}

/// FS221.
#[test]
fn estranguladora() {
    let part = valve("HREGB", throttled, &[FORWARD, BACKWARD]);
    part.prove();
    part.measure("a meio", FORWARD.ends, &[(OPENING, 50.0)]);
    a_quarter_open("HREGB");
    keeps_its_flow("HREGB");
}

fn check_open(s: &Settings, at: &At, ways: [&'static str; 2]) -> Flow {
    let resistance = s.n(CHECK_RESISTANCE);
    match () {
        () if s.failed(STUCK_CLOSED) => at.q(ways, resistance, 0.0),
        () if s.failed(STUCK_OPEN) => at.q(ways, resistance, 1.0),
        () => at.check(ways, resistance, 1.0),
    }
}

/// FS224.
#[test]
fn estranguladora_com_retencao() {
    let part = valve(
        "HREGU",
        |s, at| {
            let mut flows = throttled(s, at);
            flows.push(check_open(s, at, ["2", "1"]));
            flows
        },
        &[
            FORWARD,
            Case {
                drawn: 1000,
                ..BACKWARD
            },
        ],
    );
    part.prove();
    for fault in [STUCK_CLOSED, STUCK_OPEN] {
        for ends in [FORWARD.ends, BACKWARD.ends] {
            part.measure(fault, ends, &[(OPENING, 20.0), (fault, 1.0)]);
        }
    }
    keeps_its_flow("HREGU");
    // Ao contrário passa pela retenção, com o caudal que vier.
    let mut b = constant("HREGU", BACKWARD.ends, 2.0);
    b.run_ms(2000);
    reads("volta livre", &b, &[(Out("1"), 10.0), (Drawn, 1000.0)]);
}

/// A medida, onde a mola pede a pressão dela com o caudal nominal.
fn measure(s: &Settings, at: &At, ways: [&'static str; 2]) -> Flow {
    let lpm = s.n(NOMINAL_FLOW);
    let resistance = match lpm > 0.0 {
        true => (s.bar(SPRING) / (lpm * lpm)).max(1e-6),
        false => f64::INFINITY,
    };
    at.q(ways, resistance, 1.0)
}

/// O compensador fecha à medida que na medida se chega à pressão da mola.
fn compensated(s: &Settings, at: &At, [from, to]: [&'static str; 2]) -> Vec<Flow> {
    let lost = at.p("M") - at.p(to);
    let open = match s.failed(p::NO_COMPENSATION) {
        true => 1.0,
        false => opening(s.bar(SPRING) - lost, s.bar(PRESSURE_BAND)),
    };
    vec![
        at.q([from, "M"], s.n(RESISTANCE), open),
        measure(s, at, ["M", to]),
    ]
}

/// O nominal com qualquer carga, a menos da faixa do compensador; com ele avariado, o que a carga
/// deixar.
#[track_caller]
fn holds_the_nominal(part: &Valve, [from, to]: [&'static str; 2]) {
    let ends = |load| -> &'static [(&'static str, End)] {
        vec![(from, Pump(20.0, 100.0)), (to, Hose(load))].leak()
    };
    let flow = |b: &Bench| -b.lpm_at(PART, to);
    let class = part.class;
    for lpm in [1.0, 5.0, 8.0] {
        for load in [0.01, 0.3, 1.0] {
            let changes = [(NOMINAL_FLOW, lpm), (PRESSURE_BAND, 0.01)];
            let b = part.measure("com carga", ends(load), &changes);
            near(&format!("{class} {lpm} {load}"), flow(&b), lpm, lpm * 0.02);
        }
    }
    let failed = [0.01, 5.0].map(|load| {
        let changes = [(NOMINAL_FLOW, 5.0), (p::NO_COMPENSATION, 1.0)];
        flow(&part.measure("sem compensar", ends(load), &changes))
    });
    assert!(failed[0] > 9.0 && failed[1] < 5.0, "{class} {failed:?}");
    let mut b = rig(class, ends(0.3));
    regulate(&mut b, 6.5);
    b.run_ms(2000);
    near("pelo cursor", flow(&b), 6.5, 6.5 * 0.05);
}

/// FS225.
#[test]
fn reguladora_de_2_vias() {
    let part = Valve {
        inside: &["M"],
        ..valve(
            "HRV2",
            |s, at| compensated(s, at, ["P", "A"]),
            &[
                case("ida", &[("P", Pump(10.0, 100.0)), ("A", Hose(0.5))], 0),
                case("volta", &[("A", Pump(10.0, 100.0)), ("P", Hose(0.5))], 0),
            ],
        )
    };
    part.prove();
    holds_the_nominal(&part, ["P", "A"]);
}

/// FS226.
#[test]
fn reguladora_de_2_vias_com_retencao() {
    const BACK: Case = case("volta", &[("B", Pump(10.0, 100.0)), ("A", Hose(0.5))], 1);
    const AHEAD: Case = case("ida", &[("A", Pump(10.0, 100.0)), ("B", Hose(0.5))], 0);
    let part = Valve {
        inside: &["M"],
        ..valve(
            "HRV2R",
            |s, at| {
                let mut flows = compensated(s, at, ["A", "B"]);
                flows.push(check_open(s, at, ["B", "A"]));
                flows
            },
            &[AHEAD, BACK],
        )
    };
    part.prove();
    for fault in [STUCK_CLOSED, STUCK_OPEN] {
        for ends in [AHEAD.ends, BACK.ends] {
            part.measure(fault, ends, &[(fault, 1.0)]);
        }
    }
    holds_the_nominal(&part, ["A", "B"]);
}

/// FS227. O que sobra vai para o reservatório, à pressão da carga mais a da mola.
#[test]
fn reguladora_de_3_vias() {
    const REGULATING: Case = case(
        "a regular",
        &[("A", Pump(10.0, 100.0)), ("B", Hose(1.0)), ("T", Tank)],
        0,
    );
    let part = valve(
        "HRV3",
        |s, at| {
            let over = at.p("A") - at.p("B") - s.bar(SPRING);
            let spare = opening(over, s.bar(PRESSURE_BAND));
            vec![
                measure(s, at, ["A", "B"]),
                at.q(["A", "T"], s.n(RESISTANCE), spare),
            ]
        },
        &[
            REGULATING,
            case(
                "carga sem pressão que chegue",
                &[("A", Pump(0.5, 100.0)), ("B", Hose(1.0)), ("T", Tank)],
                0,
            ),
        ],
    );
    part.prove();
    // 4 l/min pela carga de 1 bar·min²/l² pedem 16 bar; a bomba fica 5 bar acima, e não a 100.
    let changes = [(NOMINAL_FLOW, 4.0), (PRESSURE_BAND, 0.01)];
    let b = part.measure("4 l/min", REGULATING.ends, &changes);
    near("a carga", -b.lpm_at(PART, "B"), 4.0, 0.08);
    near("o que sobra", -b.lpm_at(PART, "T"), 6.0, 0.08);
    near("a bomba", b.oil_bar(PART, "A"), 21.0, 0.4);
    let mut b = rig("HRV3", REGULATING.ends);
    regulate(&mut b, 7.0);
    b.run_ms(2000);
    near("pelo cursor", -b.lpm_at(PART, "B"), 7.0, 0.35);
}

const UNEVEN: &[(&str, End)] = &[("P", Pump(10.0, 200.0)), ("A", Hose(2.0)), ("B", Hose(0.2))];
const OTHER_WAY: &[(&str, End)] = &[("P", Pump(10.0, 200.0)), ("A", Hose(0.2)), ("B", Hose(2.0))];

/// FS228.
#[test]
fn divisor() {
    let part = Valve {
        inside: &["M", "N"],
        ..valve(
            "HDIV",
            |s, at| {
                // Fecha-se um lado à medida que nele se perde até meio bar mais do que no outro.
                let more = at.p("M") - at.p("N");
                let (first, second) = (gauged(s, RESISTANCE), gauged(s, SECOND_RESISTANCE));
                vec![
                    at.q(["P", "M"], first, 1.0),
                    at.q(["P", "N"], first, 1.0),
                    at.check(["M", "A"], second, opening(more + 0.5, 1.0)),
                    at.check(["N", "B"], second, opening(0.5 - more, 1.0)),
                ]
            },
            &[
                case("A com mais carga", UNEVEN, 0),
                case("B com mais carga", OTHER_WAY, 0),
            ],
        )
    };
    part.prove();
    for ends in [UNEVEN, OTHER_WAY] {
        let mut b = rig("HDIV", ends);
        b.run_ms(2000);
        for way in ["A", "B"] {
            near(way, -b.lpm_at(PART, way), 5.0, 0.2);
        }
    }
}

const JOINING: &[(&str, End)] = &[
    ("A", Pump(8.0, 100.0)),
    ("B", Pump(5.0, 60.0)),
    ("P", Hose(0.2)),
];

/// A resistência de uma medida. Quase nula, a conta não anda: 1e-4 já não se nota nestas pressões.
fn gauged(s: &Settings, key: &str) -> f64 {
    s.n(key).max(1e-4)
}

fn combined(s: &Settings, at: &At) -> Vec<Flow> {
    let band = s.bar(PRESSURE_BAND);
    let ratio = s.n(p::FLOW_RATIO_A_B);
    let (one, two) = (gauged(s, RESISTANCE), gauged(s, RESISTANCE) * ratio * ratio);
    let more = at.p("M") - at.p("N");
    let open = |by: f64| opening(by + band / 2.0, band);
    vec![
        at.q(["P", "M"], one, 1.0),
        at.q(["P", "N"], two, 1.0),
        at.check(["M", "A"], one, open(more)),
        at.check(["A", "M"], one, open(-more)),
        at.check(["N", "B"], two, open(-more)),
        at.check(["B", "N"], two, open(more)),
        at.leak(["A", "B"], s.n(p::BETWEEN)),
    ]
}

/// A mesma medida em cada ramal, ou a razão pedida, a menos de `apart` e com estes ajustes.
fn divides_and_joins(part: &Valve, apart: f64, also: &[(&'static str, f64)]) {
    part.prove();
    for ratio in [0.5, 1.0, 2.0] {
        for ends in [UNEVEN, OTHER_WAY, JOINING] {
            let mut changes = vec![
                (p::FLOW_RATIO_A_B, ratio),
                (RESISTANCE, 0.1),
                (PRESSURE_BAND, 0.002),
            ];
            changes.extend(also);
            let what = format!("razão {ratio}");
            let b = part.measure(&what, ends, &changes);
            let [a, other] = ["A", "B"].map(|way| b.lpm_at(PART, way));
            near(&what, a / other, ratio, ratio * apart);
        }
    }
}

const COMBINER_CASES: [Case; 3] = [
    case("A com mais carga", UNEVEN, 0),
    case("B com mais carga", OTHER_WAY, 0),
    case("a juntar", JOINING, 0),
];

/// FS229.
#[test]
fn divisor_e_somador() {
    let part = Valve {
        inside: &["M", "N"],
        ..valve("HDIVJ", combined, &COMBINER_CASES)
    };
    divides_and_joins(&part, 0.03, &[]);
}

/// FS230. O mesmo, com uma ligação estreita entre os dois ramais: com um deles tapado, o óleo
/// ainda chega ao outro.
#[test]
fn divisor_e_somador_com_sincronismo() {
    let part = Valve {
        inside: &["M", "N"],
        ..valve(
            "HDIVS",
            |s, at| {
                let mut flows = combined(s, at);
                flows.push(at.q(["A", "B"], s.n(p::SYNC_RESISTANCE), 1.0));
                flows
            },
            &COMBINER_CASES,
        )
    };
    // A ligação estreita desacerta-os um pouco, quase nada quando é a mais estreita que há.
    divides_and_joins(&part, 0.3, &[(p::SYNC_RESISTANCE, 1000.0)]);
    // Tapado o ramal A, o B recebe também o que o A já não leva.
    let one_shut: &[(&str, End)] = &[("P", Pump(10.0, 200.0)), ("A", Shut), ("B", Hose(0.2))];
    let with = part.measure("A tapado", one_shut, &[(p::SYNC_RESISTANCE, 2.0)]);
    let without = part.measure("A tapado", one_shut, &[(p::SYNC_RESISTANCE, 1000.0)]);
    let [with, without] = [with, without].map(|b| -b.lpm_at(PART, "B"));
    assert!(with > without + 2.0, "{with} contra {without} l/min");
}

/// FS231. O ramal com mais pressão liga o outro à limitadora.
#[test]
fn valvula_de_lavagem() {
    const FIRST: &[(&str, End)] = &[
        ("A", Pump(10.0, 100.0)),
        ("B", Pump(5.0, 20.0)),
        ("T", Tank),
    ];
    let part = Valve {
        inside: &["C"],
        ..valve(
            "HLAV",
            |s, at| {
                let more = at.p("A") - at.p("B");
                let spring = s.bar(SPRING);
                // O carretel e a limitadora abrem todos em 1 bar.
                let over = at.p("C") - at.p("T") - s.bar(CRACKING_PRESSURE);
                vec![
                    at.q(["B", "C"], s.n(RESISTANCE), opening(more - spring, 1.0)),
                    at.q(["A", "C"], s.n(RESISTANCE), opening(-more - spring, 1.0)),
                    at.check(["C", "T"], s.n(SECOND_RESISTANCE), opening(over, 1.0)),
                ]
            },
            &[
                case("A com mais pressão", FIRST, 1).keeping(&[SPRING]),
                case(
                    "B com mais pressão",
                    &[
                        ("B", Pump(10.0, 100.0)),
                        ("A", Pump(5.0, 20.0)),
                        ("T", Tank),
                    ],
                    2,
                )
                .keeping(&[SPRING]),
                case(
                    "iguais",
                    &[("A", Pump(5.0, 20.0)), ("B", Pump(5.0, 20.0)), ("T", Tank)],
                    0,
                )
                .keeping(&[
                    SPRING,
                    RESISTANCE,
                    CRACKING_PRESSURE,
                    SECOND_RESISTANCE,
                ]),
            ],
        )
    };
    part.prove();
    // Só com a mola vencida pela diferença, de 80 bar, é que o ramal de menos pressão se lava.
    for (spring, washes) in [(0.0, 5.0), (7.0, 5.0), (40.0, 0.0)] {
        let b = part.measure("a mola", FIRST, &[(SPRING, spring)]);
        near("lava", -b.lpm_at(PART, "T"), washes, 0.06);
    }
}

#[test]
fn a_leitura_diz_o_caudal_de_cada_saida() {
    type Ends = &'static [(&'static str, End)];
    let cases: [(&str, Ends, &str); 4] = [
        ("HBOC", FORWARD.ends, "10.0 l/min"),
        ("HREGU", BACKWARD.ends, "Livre pela retenção · 10.0 l/min"),
        ("HDIV", UNEVEN, "A: 5.0 l/min · B: 5.0 l/min"),
        (
            "HLAV",
            &[("A", Pump(5.0, 20.0)), ("B", Pump(5.0, 20.0)), ("T", Tank)],
            "Fechada · 0.0 l/min",
        ),
    ];
    for (class, ends, expected) in cases {
        let mut b = rig(class, ends);
        b.run_ms(2000);
        let doc = &b.pages[0].doc;
        let item = doc.items.iter().find(|i| i.tag == PART).unwrap();
        let told = live_reading_in(AppLanguage::PtPt, item, &doc.sim);
        assert_eq!(told.as_deref(), Some(expected), "{class}");
    }
}
