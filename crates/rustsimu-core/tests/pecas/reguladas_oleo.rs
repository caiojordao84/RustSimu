//! As que mantêm uma pressão ou uma diferença: redutoras (FS201 a FS204), compensadores (FS205 a
//! FS210 e FS213 a FS216) e o comando manual (FS211).

use crate::bloqueio_oleo::conta::{case, valve, At, Case, Flow, Settings, Valve};
use crate::circuito_oleo::{opening, reads, rig, Bar, Drawn, End, Out};
use crate::ensaio::{regulate, set, PART};
use crate::pressao_oleo::nozzle;
use rustsimu_core::symbols::params::flow::{NOMINAL_PRESSURE, PRESSURE_BAND};
use rustsimu_core::symbols::params::oil_flow as p;
use rustsimu_core::symbols::params::oil_supply::RESISTANCE;
use End::{Hose, Pump, Shut, Tank};

/// O que fecha à medida que `bar` se chega ao ajuste, e o que abre a partir dele.
fn feeds(s: &Settings, bar: f64) -> f64 {
    opening(s.bar(NOMINAL_PRESSURE) - bar, s.bar(PRESSURE_BAND))
}

fn drains(s: &Settings, bar: f64) -> f64 {
    opening(bar - s.bar(NOMINAL_PRESSURE), s.bar(PRESSURE_BAND))
}

const REDUCING: Case = case(
    "a regular",
    &[("P", Pump(10.0, 100.0)), ("A", Hose(5.0))],
    0,
);
const DEMAND: Case = case(
    "sem chegar à pressão",
    &[("P", Pump(10.0, 100.0)), ("A", Hose(0.02))],
    0,
);
const STOPPED: Case = case("sem consumo", &[("P", Pump(10.0, 100.0)), ("A", Shut)], 1);

/// FS201 e FS202.
#[test]
fn redutora() {
    for class in ["HRP2F", "HRP2"] {
        let model =
            |s: &Settings, at: &At| vec![at.q(["P", "A"], s.n(RESISTANCE), feeds(s, at.p("A")))];
        valve(class, model, &[REDUCING, DEMAND, STOPPED]).prove();
    }
}

/// FS203. A terceira via deixa sair o que a carga empurra para trás.
#[test]
fn redutora_de_3_vias() {
    valve(
        "HRP3",
        |s, at| {
            let (resistance, out) = (s.n(RESISTANCE), at.p("A"));
            vec![
                at.q(["P", "A"], resistance, feeds(s, out)),
                at.q(["A", "T"], resistance, drains(s, out)),
            ]
        },
        &[
            case(
                "a regular",
                &[("P", Pump(10.0, 100.0)), ("A", Hose(5.0)), ("T", Tank)],
                0,
            ),
            case(
                "sem consumo",
                &[("P", Pump(10.0, 100.0)), ("A", Shut), ("T", Tank)],
                1,
            ),
            case(
                "a carga empurra",
                &[
                    ("P", Pump(10.0, 100.0)),
                    ("A", Pump(5.0, 200.0)),
                    ("T", Tank),
                ],
                2,
            ),
        ],
    )
    .prove();
}

/// FS204. A saída sobe até a pressão do comando mais a da mola.
#[test]
fn redutora_pilotada() {
    fn model(s: &Settings, at: &At) -> Vec<Flow> {
        let band = s.bar(PRESSURE_BAND);
        let over = at.p("A") - at.p("M") - s.bar(NOMINAL_PRESSURE);
        let resistance = s.n(RESISTANCE);
        let pilot = opening(at.p("M") - s.bar(p::PILOT_OPENS), s.bar(p::PILOT_BAND));
        vec![
            at.q(["P", "A"], resistance, 1.0 - opening(over, band)),
            at.leak(["P", "A"], s.n(p::VALVE_LEAKAGE)),
            at.q(
                ["A", "T"],
                resistance,
                opening(over - band - s.bar(p::TRANSITION), band),
            ),
            at.q(["A", "M"], 1.0, nozzle(s.n(p::NOZZLE))),
            at.q(["M", "T"], s.n(p::PILOT_RESISTANCE), pilot),
            at.leak(["M", "T"], s.n(p::PILOT_LEAKAGE)),
        ]
    }
    let piloted = Valve {
        inside: &["M"],
        ..valve(
            "HRP3P",
            model,
            &[
                case(
                    "a regular",
                    &[("P", Pump(10.0, 100.0)), ("A", Hose(5.0)), ("T", Tank)],
                    0,
                )
                // Um bocal quase tapado demora horas a encher o comando.
                .keeping(&[p::NOZZLE]),
                case(
                    "a carga empurra",
                    &[
                        ("P", Pump(10.0, 100.0)),
                        ("A", Pump(5.0, 200.0)),
                        ("T", Tank),
                    ],
                    2,
                )
                .keeping(&[p::NOZZLE]),
            ],
        )
    };
    piloted.prove();
    piloted.measure("bocal de 1 mm", piloted.cases[0].ends, &[(p::NOZZLE, 1.0)]);
}

fn joystick(s: &Settings, at: &At) -> Vec<Flow> {
    let full = s.bar(p::FULL_PRESSURE);
    let sides = [
        ("X11", -s.n(p::TILT)),
        ("X12", s.n(p::TILT)),
        ("X21", -s.n(p::SECOND_TILT)),
        ("X22", s.n(p::SECOND_TILT)),
    ];
    let outputs = sides.map(|(out, tilt)| {
        let asked = tilt.max(0.0) / 100.0 * full;
        [
            at.q(["P", out], 0.1, opening(asked - at.p(out), 1.0)),
            at.q([out, "T"], 0.1, opening(at.p(out) - asked, 1.0)),
        ]
    });
    outputs.concat()
}

/// FS211. Cada alavanca dá à saída do lado para onde se inclina uma pressão em proporção.
#[test]
fn comando_manual() {
    const ENDS: &[(&str, End)] = &[
        ("P", Pump(10.0, 100.0)),
        ("T", Tank),
        ("X11", Hose(5.0)),
        ("X12", Hose(5.0)),
        ("X21", Hose(5.0)),
        ("X22", Hose(5.0)),
    ];
    let valve = valve("HJOY", joystick, &[case("ao centro", ENDS, 0)]);
    valve.prove();
    for (first, second, drawn) in [(50.0, -100.0, 2 + 4), (-25.0, 10.0, 1 + 8), (100.0, 0.0, 2)] {
        for full in [0.5, 1.5, 6.0] {
            let tilts = [
                (p::TILT, first),
                (p::SECOND_TILT, second),
                (p::FULL_PRESSURE, full),
            ];
            let what = format!("{first} % e {second} %, até {full} MPa");
            let b = valve.measure(&what, ENDS, &tilts);
            reads(&what, &b, &[(Drawn, f64::from(drawn))]);
        }
    }
    // Com os cursores, a mesma coisa; e largar uma alavanca descarrega a saída dela.
    let mut b = rig("HJOY", ENDS);
    let id = b.id_of(PART).1;
    regulate(&mut b, 60.0);
    rustsimu_core::sim::set_drive_direction(b.doc(0), id, 1);
    regulate(&mut b, -40.0);
    b.run_ms(1000);
    let mut same = rig("HJOY", ENDS);
    set(&mut same, PART, p::TILT, 60.0);
    set(&mut same, PART, p::SECOND_TILT, -40.0);
    let expected = valve.expected(&same, ENDS);
    reads("com os cursores", &b, &expected);
    reads("com os cursores", &b, &[(Drawn, 6.0)]);
    rustsimu_core::sim::set_drive_direction(b.doc(0), id, 0);
    regulate(&mut b, 0.0);
    b.run_ms(1000);
    reads("largada", &b, &[(Bar("X12"), 0.0), (Drawn, 4.0)]);
}

/// Um compensador que passa de P para `out`, conforme a diferença entre duas vias.
fn compensates(classes: [&'static str; 2], model: fn(&Settings, &At) -> Vec<Flow>, cases: &[Case]) {
    for class in classes {
        valve(class, model, cases).prove();
    }
}

/// FS205 e FS206. Mantém A acima de X a diferença da mola.
#[test]
fn compensador_a_montante() {
    compensates(
        ["HCM1", "HCM2"],
        |s, at| {
            let open = feeds(s, at.p("A") - at.p("X"));
            vec![at.q(["P", "A"], s.n(RESISTANCE), open)]
        },
        &[
            case(
                "a regular",
                &[
                    ("P", Pump(10.0, 100.0)),
                    ("A", Hose(5.0)),
                    ("X", Pump(1.0, 20.0)),
                ],
                1,
            ),
            case(
                "toda aberta",
                &[
                    ("P", Pump(10.0, 100.0)),
                    ("A", Hose(0.05)),
                    ("X", Pump(1.0, 20.0)),
                ],
                0,
            ),
        ],
    );
}

/// FS207 e FS208. Mantém P acima de X.
#[test]
fn compensador_a_jusante() {
    compensates(
        ["HCJ1", "HCJ2"],
        |s, at| {
            let open = drains(s, at.p("P") - at.p("X"));
            vec![at.q(["P", "A"], s.n(RESISTANCE), open)]
        },
        &[
            case(
                "a segurar X",
                &[
                    ("P", Pump(10.0, 100.0)),
                    ("A", Hose(0.05)),
                    ("X", Pump(1.0, 20.0)),
                ],
                1,
            ),
            case(
                "fechado por X",
                &[
                    ("P", Pump(10.0, 30.0)),
                    ("A", Hose(0.05)),
                    ("X", Pump(1.0, 50.0)),
                ],
                0,
            ),
        ],
    );
}

/// FS209 e FS210. A bomba descarrega para T com a pressão da carga mais a da mola.
#[test]
fn compensador_de_centro_aberto() {
    compensates(
        ["HCA1", "HCA2"],
        |s, at| {
            let open = drains(s, at.p("P") - at.p("X"));
            vec![at.q(["P", "T"], s.n(RESISTANCE), open)]
        },
        &[
            case(
                "sem carga",
                &[("P", Pump(10.0, 100.0)), ("T", Tank), ("X", Tank)],
                1,
            ),
            case(
                "com carga",
                &[
                    ("P", Pump(10.0, 100.0)),
                    ("T", Tank),
                    ("X", Pump(1.0, 40.0)),
                ],
                1,
            ),
            case(
                "a carga pede mais do que a bomba",
                &[("P", Pump(10.0, 30.0)), ("T", Tank), ("X", Pump(1.0, 40.0))],
                0,
            ),
        ],
    );
}

const BY_DIFFERENCE: [Case; 3] = [
    case(
        "X e Y iguais",
        &[
            ("P", Pump(10.0, 100.0)),
            ("A", Hose(0.1)),
            ("X", Tank),
            ("Y", Tank),
        ],
        0,
    ),
    case(
        "a meio da faixa",
        &[
            ("P", Pump(10.0, 100.0)),
            ("A", Hose(0.1)),
            ("X", Pump(1.0, 29.0)),
            ("Y", Pump(1.0, 20.0)),
        ],
        1,
    ),
    case(
        "X muito acima",
        &[
            ("P", Pump(10.0, 100.0)),
            ("A", Hose(0.1)),
            ("X", Pump(1.0, 40.0)),
            ("Y", Pump(1.0, 20.0)),
        ],
        1,
    ),
];

/// FS213 e FS214. Aberto em repouso, fecha com X acima de Y.
#[test]
fn compensador_de_fechamento() {
    compensates(
        ["HCOF", "HCOFV"],
        |s, at| {
            let open = feeds(s, at.p("X") - at.p("Y"));
            vec![at.q(["P", "A"], s.n(RESISTANCE), open)]
        },
        &BY_DIFFERENCE,
    );
    let shut = rig("HCOF", BY_DIFFERENCE[2].ends);
    let mut shut = shut;
    shut.run_ms(1000);
    reads("X muito acima", &shut, &[(Out("A"), 0.0)]);
}

/// FS215 e FS216. O contrário: fechado em repouso, abre com X acima de Y.
#[test]
fn compensador_de_abertura() {
    let half = Case {
        ends: &[
            ("P", Pump(10.0, 100.0)),
            ("A", Hose(0.1)),
            ("X", Pump(1.0, 31.0)),
            ("Y", Pump(1.0, 20.0)),
        ],
        ..BY_DIFFERENCE[1]
    };
    compensates(
        ["HCOA", "HCOAV"],
        |s, at| {
            let open = drains(s, at.p("X") - at.p("Y"));
            vec![at.q(["P", "A"], s.n(RESISTANCE), open)]
        },
        &[BY_DIFFERENCE[0], half, BY_DIFFERENCE[2]],
    );
}
