//! O bloqueio do óleo (FS177 a FS188) e os dois cartuchos (FS217 e FS218).
//!
//! Cada peça escreve aqui a conta dela, em bar e l/min, e os circuitos em que se ensaia. O que se
//! deve medir em cada via vem de `conta.rs`.

pub mod conta;
mod folha;

use crate::circuito_oleo::{opening, reads, rig, Drawn, End, Out};
use crate::ensaio::{set, PART};
use conta::{case, valve, At, Case, Flow, Settings, Valve};
use rustsimu_core::editing::properties::Change;
use rustsimu_core::symbols::params::air::OPENING;
use rustsimu_core::symbols::params::flow::{AREA_RATIO, CRACKING_PRESSURE, PRESSURE_BAND};
use rustsimu_core::symbols::params::oil_flow as p;
use rustsimu_core::symbols::params::oil_supply::RESISTANCE;
use End::{Hose, Pump, Tank};

/// A mais do que se vê e a menos do que se mede: uma esfera sem mola abre toda em 0,02 bar.
const FREE: f64 = 0.02;

fn shut_off(s: &Settings, at: &At) -> Vec<Flow> {
    let part = match () {
        () if s.failed(p::ALWAYS_OPEN) => 1.0,
        () if s.failed(p::ALWAYS_CLOSED) => 0.0,
        () => s.n(OPENING) / 100.0,
    };
    vec![at.q(["A", "B"], s.n(RESISTANCE), part)]
}

/// FS177. Regula-se nos ajustes, e com o rato fecha-se e abre-se.
#[test]
fn corte() {
    const ENDS: &[(&str, End)] = &[("A", Pump(10.0, 200.0)), ("B", Hose(0.5))];
    let valve = valve(
        "HCORT",
        shut_off,
        &[
            case("de A para B", ENDS, 0),
            case(
                "de B para A",
                &[("B", Pump(10.0, 200.0)), ("A", Hose(0.5))],
                0,
            ),
        ],
    );
    valve.prove();
    valve.measure("a um quarto", ENDS, &[(OPENING, 25.0)]);

    let mut b = rig("HCORT", ENDS);
    b.press(PART);
    b.release(PART);
    b.run_ms(1000);
    reads("fechada à mão", &b, &[(Out("B"), 0.0), (Drawn, 1.0)]);
    b.press(PART);
    b.release(PART);
    b.run_ms(1000);
    reads("aberta outra vez", &b, &[(Out("B"), 10.0), (Drawn, 0.0)]);
    let mut b = rig("HCORT", ENDS);
    set(&mut b, PART, OPENING, 0.0);
    b.run_ms(1000);
    reads("fechada nos ajustes", &b, &[(Out("B"), 0.0), (Drawn, 1.0)]);
    b.press(PART);
    b.release(PART);
    b.run_ms(1000);
    reads("abre-se toda", &b, &[(Out("B"), 10.0), (Drawn, 0.0)]);

    // A alavanca do avesso só engana quem a lê; uma passagem encravada não obedece.
    let turned = valve.measure("alavanca girada", ENDS, &[(p::LEVER_TURNED, 1.0)]);
    reads(
        "alavanca girada",
        &turned,
        &[(Out("B"), 10.0), (Drawn, 2.0)],
    );
    for (fault, passes) in [(p::ALWAYS_OPEN, 10.0), (p::ALWAYS_CLOSED, 0.0)] {
        for kept in [0.0, 100.0] {
            let mut b = valve.measure(fault, ENDS, &[(OPENING, kept), (fault, 1.0)]);
            b.press(PART);
            b.release(PART);
            b.run_ms(1000);
            reads(fault, &b, &[(Out("B"), passes)]);
        }
    }
}

const FORWARD: &[(&str, End)] = &[("1", Pump(10.0, 200.0)), ("2", Hose(0.5))];
const BACKWARD: &[(&str, End)] = &[("2", Pump(10.0, 200.0)), ("1", Hose(0.5))];

/// FS178.
#[test]
fn retencao() {
    valve(
        "HRETN",
        |s, at| vec![at.check(["1", "2"], s.n(RESISTANCE), 1.0)],
        &[case("livre", FORWARD, 1000), case("fechada", BACKWARD, 0)],
    )
    .prove();
}

/// FS179. Abre à medida que a pressão vence a mola.
#[test]
fn retencao_com_mola() {
    let valve = valve(
        "HRETM",
        |s, at| {
            let over = at.p("1") - at.p("2") - s.bar(CRACKING_PRESSURE);
            let open = opening(over, s.bar(PRESSURE_BAND));
            vec![at.check(["1", "2"], s.n(RESISTANCE), open)]
        },
        &[case("livre", FORWARD, 1), case("fechada", BACKWARD, 0)],
    );
    valve.prove();
    const LOW: &[(&str, End)] = &[("1", Pump(10.0, 10.0)), ("2", Tank)];
    let stiff = &[(CRACKING_PRESSURE, 1.2)];
    let b = valve.measure("uma mola de 12 bar com 10", LOW, stiff);
    reads("10 bar", &b, &[(Out("2"), 0.0), (Drawn, 0.0)]);
}

fn piloted(s: &Settings, at: &At, pilot: f64, spring: bool) -> f64 {
    let push = at.p("A") - at.p("B") + pilot * s.n(AREA_RATIO) * at.p("X");
    match spring {
        true => opening(push - s.bar(CRACKING_PRESSURE), s.bar(PRESSURE_BAND)),
        false => opening(push, FREE),
    }
}

const TO_B: Case = case("livre", &[("A", Pump(10.0, 200.0)), ("B", Hose(0.5))], 1);
const HELD: Case = case(
    "fechada",
    &[("B", Pump(10.0, 200.0)), ("A", Hose(0.5)), ("X", Tank)],
    0,
);
const RELEASED: Case = case(
    "aberta pelo piloto",
    &[
        ("B", Pump(10.0, 100.0)),
        ("A", Hose(0.5)),
        ("X", Pump(1.0, 50.0)),
    ],
    1,
);

/// FS180 e FS181. O piloto vence a pressão que a fecha.
#[test]
fn pilotada_para_abrir() {
    let cases = &[TO_B, HELD, RELEASED];
    valve(
        "HRPA",
        |s, at| vec![at.q(["A", "B"], s.n(RESISTANCE), piloted(s, at, 1.0, false))],
        cases,
    )
    .prove();
    valve(
        "HRPAM",
        |s, at| vec![at.q(["A", "B"], s.n(RESISTANCE), piloted(s, at, 1.0, true))],
        cases,
    )
    .prove();
}

/// FS182. O dreno afasta a mola do que está em A, e o piloto conta contra Y. Pressões em bar.
#[test]
fn pilotada_com_dreno() {
    valve(
        "HRPAY",
        |s, at| {
            let [opens, band] = [CRACKING_PRESSURE, PRESSURE_BAND].map(|key| s.n(key));
            // A faixa pode ser nula: abre toda de uma vez.
            let band = band.max(FREE);
            let forward = opening(at.p("A") - at.p("B") - opens, band);
            let pilot = s.n(AREA_RATIO) * (at.p("X") - at.p("Y")) - at.p("B");
            let resistance = s.n(RESISTANCE);
            vec![
                at.check(["A", "B"], resistance, forward),
                at.check(["B", "A"], resistance, opening(pilot - opens, band)),
            ]
        },
        &[
            TO_B,
            HELD,
            RELEASED,
            case(
                "com pressão no dreno",
                &[
                    ("B", Pump(10.0, 60.0)),
                    ("A", Hose(0.5)),
                    ("X", Pump(1.0, 50.0)),
                    ("Y", Pump(1.0, 45.0)),
                ],
                0,
            ),
        ],
    )
    .prove();
}

/// FS183 e FS184. Cada ramal abre o outro: o cilindro só anda com pressão num dos lados.
#[test]
fn dupla_pilotada() {
    const CASES: &[Case] = &[
        case(
            "a andar",
            &[
                ("A1", Pump(10.0, 200.0)),
                ("A2", Hose(0.5)),
                ("B2", Pump(10.0, 100.0)),
                ("B1", Hose(0.05)),
            ],
            3,
        ),
        case(
            "para o outro lado",
            &[
                ("B1", Pump(10.0, 200.0)),
                ("B2", Hose(0.5)),
                ("A2", Pump(10.0, 100.0)),
                ("A1", Hose(0.05)),
            ],
            3,
        ),
        case(
            "a segurar a carga",
            &[
                ("A2", Pump(10.0, 100.0)),
                ("B2", Hose(0.5)),
                ("A1", Tank),
                ("B1", Tank),
            ],
            0,
        ),
    ];
    fn both(s: &Settings, at: &At, opens: f64, band: f64) -> Vec<Flow> {
        let line = |from, to, other| {
            let push = at.p(from) - at.p(to) + s.n(AREA_RATIO) * at.p(other);
            at.q([from, to], s.n(RESISTANCE), opening(push - opens, band))
        };
        vec![line("A1", "A2", "B1"), line("B1", "B2", "A1")]
    }
    valve("HRDP", |s, at| both(s, at, 0.0, FREE), CASES).prove();
    // A mola desta abre toda num bar.
    let with_spring = |s: &Settings, at: &At| both(s, at, s.bar(CRACKING_PRESSURE), 1.0);
    valve("HRDPM", with_spring, CASES).prove();
}

/// FS185 e FS186. O piloto segura-a fechada.
#[test]
fn pilotada_para_fechar() {
    const CASES: &[Case] = &[
        TO_B,
        HELD,
        case(
            "fechada pelo piloto",
            &[
                ("A", Pump(10.0, 100.0)),
                ("B", Hose(0.5)),
                ("X", Pump(1.0, 50.0)),
            ],
            0,
        ),
    ];
    valve(
        "HRPF",
        |s, at| vec![at.check(["A", "B"], s.n(RESISTANCE), piloted(s, at, -1.0, false))],
        CASES,
    )
    .prove();
    valve(
        "HRPFM",
        |s, at| vec![at.check(["A", "B"], s.n(RESISTANCE), piloted(s, at, -1.0, true))],
        CASES,
    )
    .prove();
}

/// Cada entrada passa enquanto tem mais (1) ou menos (-1) pressão do que a outra.
fn two_inputs(s: &Settings, at: &At, more: f64) -> Vec<Flow> {
    let ahead = more * (at.p("A1") - at.p("A2"));
    let resistance = s.n(RESISTANCE);
    vec![
        at.q(["A1", "B"], resistance, opening(ahead + FREE / 2.0, FREE)),
        at.q(["A2", "B"], resistance, opening(FREE / 2.0 - ahead, FREE)),
    ]
}

/// FS187. Sai a pressão maior.
#[test]
fn alternancia() {
    valve(
        "HALT",
        |s, at| two_inputs(s, at, 1.0),
        &[
            case(
                "só A1",
                &[("A1", Pump(10.0, 200.0)), ("A2", Tank), ("B", Hose(0.5))],
                0,
            ),
            case(
                "só A2",
                &[("A2", Pump(10.0, 200.0)), ("A1", Tank), ("B", Hose(0.5))],
                1,
            ),
            case(
                "A2 com mais",
                &[
                    ("A1", Pump(5.0, 30.0)),
                    ("A2", Pump(10.0, 100.0)),
                    ("B", Hose(0.5)),
                ],
                1,
            )
            // Sem perdas, as duas entradas ficam ligadas uma à outra.
            .keeping(&[RESISTANCE]),
        ],
    )
    .prove();
}

/// FS188. Sai a pressão menor, e só com as duas.
#[test]
fn duas_pressoes() {
    valve(
        "HDPR",
        |s, at| two_inputs(s, at, -1.0),
        &[
            case(
                "só A1",
                &[("A1", Pump(10.0, 200.0)), ("A2", Tank), ("B", Hose(0.5))],
                1,
            ),
            case(
                "só A2",
                &[("A2", Pump(10.0, 200.0)), ("A1", Tank), ("B", Hose(0.5))],
                2,
            ),
            case(
                "as duas",
                &[
                    ("A1", Pump(8.0, 100.0)),
                    ("A2", Pump(3.0, 30.0)),
                    ("B", Hose(0.5)),
                ],
                1,
            ),
        ],
    )
    .prove();
}

/// FS217 e FS218 com o limitador de curso em cada ponto.
fn limited(valve: &Valve) {
    for case in &valve.cases {
        for part in [0.0, 30.0, 100.0] {
            let mut b = rig(valve.class, case.ends);
            b.change(PART, Change::Param(p::LIMITER, "limited".into()));
            set(&mut b, PART, p::STROKE_LIMIT, part);
            let expected = valve.expected(&b, case.ends);
            b.run_ms(2000);
            let what = format!("{}, {}, curso de {part} %", valve.class, case.what);
            reads(&what, &b, &expected);
            assert!(b.stroke(PART) >= 2, "{what}: o limitador vê-se");
        }
    }
}

fn stroke(s: &Settings) -> f64 {
    match s.chosen(p::LIMITER) {
        "limited" => s.n(p::STROKE_LIMIT) / 100.0,
        _ => 1.0,
    }
}

/// FS217. A e B levantam-no, X e a mola fecham-no. As áreas contam pela razão entre elas.
#[test]
fn cartucho_de_abertura() {
    let valve = valve(
        "HCARA",
        |s, at| {
            let (a, b) = (s.n(p::AREA_A), s.n(p::AREA_B));
            // Em newtons por cm² da área A.
            let force = (at.p("A") * a + at.p("B") * b - at.p("X") * (a + b)) / a;
            let lift = opening(force - s.bar(CRACKING_PRESSURE), s.bar(PRESSURE_BAND));
            let passes = lift.min(stroke(s));
            vec![at.q(["A", "B"], s.n(RESISTANCE), passes)]
        },
        &[
            case(
                "de A para B",
                &[("A", Pump(10.0, 200.0)), ("B", Hose(0.5)), ("X", Tank)],
                1,
            ),
            case(
                "de B para A",
                &[("B", Pump(10.0, 200.0)), ("A", Hose(0.5)), ("X", Tank)],
                1,
            ),
            case(
                "fechado por X",
                &[
                    ("A", Pump(10.0, 100.0)),
                    ("B", Hose(0.5)),
                    ("X", Pump(1.0, 100.0)),
                ],
                0,
            ),
        ],
    );
    valve.prove();
    limited(&valve);
}

/// FS218. Aberto pela mola e por X; a pressão em A fecha-o. O limitador não o deixa fechar todo.
#[test]
fn cartucho_de_fechamento() {
    let valve = valve(
        "HCARF",
        |s, at| {
            let force = at.p("X") + s.bar(CRACKING_PRESSURE) - at.p("A");
            let lift = opening(force, s.bar(PRESSURE_BAND));
            let passes = lift.max(1.0 - stroke(s));
            vec![at.q(["A", "B"], s.n(RESISTANCE), passes)]
        },
        &[
            case(
                "aberto pela mola",
                &[("A", Pump(4.0, 200.0)), ("B", Hose(0.1)), ("X", Tank)],
                0,
            ),
            case(
                "aberto por X",
                &[
                    ("A", Pump(10.0, 90.0)),
                    ("B", Hose(0.5)),
                    ("X", Pump(1.0, 100.0)),
                ],
                0,
            ),
            case(
                "fechado por A",
                &[("A", Pump(10.0, 100.0)), ("B", Hose(0.5)), ("X", Tank)],
                1,
            ),
        ],
    );
    valve.prove();
    limited(&valve);
}
