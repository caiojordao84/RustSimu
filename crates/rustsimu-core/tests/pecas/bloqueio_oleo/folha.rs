//! A folha de prova do bloqueio e da pressão do óleo (FS177 a FS219): cada peça com a sua unidade,
//! uma mangueira a fazer de carga, manómetros e, nas pilotadas, uma alavanca que dá e tira a
//! pressão do piloto.

use crate::celula_oleo::{connect, placed, titled, way, End, Point, Way};
use crate::comum::bancada::{near, Bench};
use crate::ensaio::set;
use rustsimu_core::model::ProjectPage;
use rustsimu_core::symbols::params::oil_flow::{SECOND_TILT, TILT};
use End::{Gauge, Lever, Load, Source, Tank};

/// Como se deve ver a peça e o que devem mostrar os manómetros (bar), pela conta das provas.
struct Seen(u32, &'static [f64]);

struct Case {
    class: &'static str,
    ways: &'static [Way],
    rest: Seen,
    /// O mesmo com as alavancas puxadas.
    moved: Option<Seen>,
}

const fn still(class: &'static str, ways: &'static [Way], drawn: u32, bar: &'static [f64]) -> Case {
    Case {
        class,
        ways,
        rest: Seen(drawn, bar),
        moved: None,
    }
}

const fn piloted(class: &'static str, ways: &'static [Way], rest: Seen, moved: Seen) -> Case {
    Case {
        class,
        ways,
        rest,
        moved: Some(moved),
    }
}

/// A saída que sai por cima, com a carga à direita.
const fn up(port: &'static str, resistance: f64) -> Way {
    way(port, (12, -6), Load(resistance)).read_at(6)
}

/// A unidade por baixo da via.
const fn feed(port: &'static str, y: i32) -> Way {
    way(port, (0, y), Source(60.0))
}

/// A unidade à esquerda de uma via de cima.
const fn over(port: &'static str, bar: f64) -> Way {
    way(port, (-18, -6), Source(bar)).read_at(-9)
}

const HELD: &[Way] = &[
    over("B", 60.0),
    way("A", (9, 27), Load(1.0)).read_at(6),
    way("X", (39, 9), Lever(60.0)),
];
const SHUT_BY_PILOT: &[Way] = &[
    way("B", (12, -15), Load(1.0)).read_at(6),
    feed("A", 15),
    way("X", (33, -6), Lever(60.0)),
];
const DOUBLE: &[Way] = &[
    way("A2", (12, -15), Load(1.0)).read_at(6),
    way("B2", (24, -6), Source(60.0)),
    way("A1", (-21, 15), Lever(60.0)),
    way("B1", (15, 15), Tank),
];
/// Pela alavanca e pela válvula perdem-se 0,25 bar·min²/l², e a carga gasta 5: 56,8 bar dos 59,7.
const TWO_INPUTS: &[Way] = &[
    way("A1", (-18, 0), Lever(60.0)),
    way("A2", (24, 0), Source(20.0)),
    way("B", (12, -15), Load(5.0)).read_at(9),
];
const OUT_OF_PILOT: &[Way] = &[
    way("P", (24, -6), Source(25.0)).read_at(12),
    way("T", (0, 21), Tank),
    way("X", (-24, 9), Lever(60.0)),
];

const LOCKING: &[Case] = &[
    still("HCORT", &[up("A", 1.0), feed("B", 15)], 0, &[36.0]),
    still("HRETN", &[up("2", 1.0), feed("1", 15)], 1000, &[36.0]),
    still("HRETM", &[up("2", 1.0), feed("1", 15)], 1, &[36.0]),
    piloted("HRPA", HELD, Seen(0, &[60.0, 0.0]), Seen(1, &[39.35, 36.0])),
    piloted(
        "HRPAM",
        HELD,
        Seen(0, &[60.0, 0.0]),
        Seen(1, &[39.35, 36.0]),
    ),
    piloted(
        "HRPAY",
        &[
            over("B", 60.0),
            way("A", (9, 27), Load(1.0)).read_at(6),
            way("X", (39, 9), Lever(60.0)),
            way("Y", (12, -6), Tank),
        ],
        Seen(0, &[60.0, 0.0]),
        Seen(1, &[36.36, 36.0]),
    ),
    piloted("HRDP", DOUBLE, Seen(0, &[0.0]), Seen(3, &[36.0])),
    piloted("HRDPM", DOUBLE, Seen(0, &[0.0]), Seen(3, &[36.0])),
    piloted("HRPF", SHUT_BY_PILOT, Seen(1, &[36.0]), Seen(0, &[0.0])),
    piloted("HRPFM", SHUT_BY_PILOT, Seen(1, &[36.0]), Seen(0, &[0.0])),
    piloted("HALT", TWO_INPUTS, Seen(1, &[19.9]), Seen(0, &[56.8])),
    piloted("HDPR", TWO_INPUTS, Seen(2, &[0.0]), Seen(1, &[19.9])),
];

const PRESSURE: &[Case] = &[
    still(
        "HLIMP",
        &[over("P", 200.0), way("T", (0, 12), Tank)],
        1000,
        &[44.15],
    ),
    still(
        "HLIMD",
        &[over("P", 200.0), way("T", (0, 18), Tank)],
        1,
        &[39.46],
    ),
    still(
        "HLIMB",
        &[over("P", 200.0), way("T", (0, 18), Tank)],
        1,
        &[39.97],
    ),
    still(
        "HLIM2",
        &[over("A", 200.0), way("B", (0, 18), Tank)],
        1,
        &[105.38],
    ),
    still(
        "HLPT",
        &[over("P", 200.0), way("T", (0, 12), Tank)],
        1,
        &[43.96],
    ),
    still(
        "HLPY",
        &[
            over("P", 200.0),
            way("T", (0, 12), Tank),
            way("Y", (9, 12), Tank),
        ],
        1,
        &[43.72],
    ),
    still(
        "HLPX",
        &[
            over("P", 200.0),
            way("T", (0, 15), Tank),
            way("Y", (9, 15), Tank),
            way("X", (15, -6), Gauge),
        ],
        1,
        &[20.41],
    ),
    still(
        "HCHOQ",
        &[
            way("A1", (-12, 24), Source(200.0)).read_at(-6),
            way("T", (12, 24), Tank),
            way("B1", (27, 24), Tank),
            way("A2", (0, -6), Gauge),
        ],
        1,
        &[40.17],
    ),
    piloted("HCB1", OUT_OF_PILOT, Seen(0, &[25.0]), Seen(1, &[3.6])),
    piloted("HCB2", OUT_OF_PILOT, Seen(0, &[25.0]), Seen(1, &[3.6])),
    piloted(
        "HSEQ1",
        &[
            way("P", (24, -6), Source(60.0)).read_at(12),
            way("A", (9, 15), Load(0.3)),
            way("X", (-24, 6), Lever(60.0)),
        ],
        Seen(0, &[60.0]),
        Seen(1, &[14.4]),
    ),
    piloted(
        "HSEQ2",
        &[
            way("P", (24, -6), Source(60.0)).read_at(12),
            way("A", (9, 15), Load(0.3)),
            way("X", (-18, 3), Lever(60.0)),
        ],
        Seen(0, &[60.0]),
        Seen(1, &[14.4]),
    ),
];

const REGULATED: &[Case] = &[
    still(
        "HPRI",
        &[
            way("CF", (12, -15), Load(1.0)).read_at(6),
            way("EF", (12, -6), Load(1.0)),
            way("P", (0, 21), Source(200.0)),
            way("LS", (24, 9), Tank),
        ],
        1,
        &[9.15],
    ),
    still("HRP2F", &[up("A", 5.0), feed("P", 15)], 0, &[9.87]),
    still("HRP2", &[up("A", 5.0), feed("P", 15)], 0, &[9.87]),
    still(
        "HRP3",
        &[up("A", 5.0), feed("P", 18), way("T", (12, 12), Tank)],
        0,
        &[27.52],
    ),
    still(
        "HRP3P",
        &[up("A", 5.0), feed("P", 18), way("T", (12, 12), Tank)],
        0,
        &[15.44],
    ),
    still(
        "HJOY",
        &[
            way("P", (-12, 18), Source(60.0)),
            way("T", (-6, 27), Tank),
            way("X11", (0, -6), Gauge),
            way("X12", (15, -6), Gauge),
            way("X21", (21, -6), Gauge),
            way("X22", (36, -6), Gauge),
        ],
        6,
        &[],
    ),
];

const HOLDS_A: &[Way] = &[
    up("A", 5.0),
    way("P", (0, 18), Source(60.0)),
    way("X", (30, 9), Lever(20.0)),
];
const HOLDS_A_SMALL: &[Way] = &[
    up("A", 5.0),
    way("P", (0, 15), Source(60.0)),
    way("X", (27, 6), Lever(20.0)),
];
const HOLDS_P: &[Way] = &[
    way("A", (12, -6), Load(0.05)),
    way("P", (-18, 24), Source(60.0)).read_at(-12),
    way("X", (30, 9), Lever(20.0)),
];
const HOLDS_P_SMALL: &[Way] = &[
    way("A", (12, -6), Load(0.05)),
    way("P", (-18, 24), Source(60.0)).read_at(-12),
    way("X", (27, 6), Lever(20.0)),
];
const BY_DIFFERENCE: &[Way] = &[
    up("A", 1.0),
    way("P", (0, 15), Source(60.0)),
    way("X", (-18, 6), Lever(20.0)),
    way("Y", (12, 6), Tank),
];
const CARTRIDGE: &[Way] = &[
    way("X", (-18, -6), Lever(60.0)),
    way("A", (0, 18), Source(60.0)),
    way("B", (21, 9), Load(1.0)).read_at(15),
];

const COMPENSATED: &[Case] = &[
    piloted("HCM1", HOLDS_A, Seen(1, &[3.96]), Seen(1, &[23.87])),
    piloted("HCM2", HOLDS_A_SMALL, Seen(1, &[3.96]), Seen(1, &[23.87])),
    piloted("HCJ1", HOLDS_P, Seen(1, &[3.89]), Seen(1, &[20.26])),
    piloted("HCJ2", HOLDS_P_SMALL, Seen(1, &[3.89]), Seen(1, &[20.26])),
    piloted(
        "HCA1",
        &[
            over("P", 60.0),
            way("T", (0, 15), Tank),
            way("X", (30, 9), Lever(20.0)),
        ],
        Seen(1, &[4.97]),
        Seen(1, &[24.44]),
    ),
    piloted(
        "HCA2",
        &[
            over("P", 60.0),
            way("T", (0, 12), Tank),
            way("X", (27, 6), Lever(20.0)),
        ],
        Seen(1, &[4.97]),
        Seen(1, &[24.44]),
    ),
    piloted("HCOF", BY_DIFFERENCE, Seen(0, &[36.0]), Seen(1, &[0.0])),
    piloted("HCOFV", BY_DIFFERENCE, Seen(0, &[36.0]), Seen(1, &[0.0])),
    piloted("HCOA", BY_DIFFERENCE, Seen(0, &[0.0]), Seen(1, &[36.0])),
    piloted("HCOAV", BY_DIFFERENCE, Seen(0, &[0.0]), Seen(1, &[36.0])),
    piloted("HCARA", CARTRIDGE, Seen(1, &[36.0]), Seen(0, &[0.0])),
    piloted("HCARF", CARTRIDGE, Seen(1, &[0.0]), Seen(0, &[36.0])),
];
const SWITCH: &[Case] = &[piloted(
    "HPRES",
    &[way("1", (-21, 9), Lever(60.0)).read_at(-12)],
    Seen(0, &[0.0]),
    Seen(1, &[60.0]),
)];

const SHEETS: [(&str, &[&[Case]]); 4] = [
    ("bloqueio", &[LOCKING]),
    ("limitar e encadear", &[PRESSURE]),
    ("reduzir, dar prioridade e comutar", &[REGULATED, SWITCH]),
    ("compensadores e cartuchos", &[COMPENSATED]),
];

fn cell(b: &mut Bench, case: &Case, n: usize, at: Point) {
    let part = placed(b, case.class, n, at);
    connect(b, case.ways, n, at);
    if case.class == "HJOY" {
        set(b, &part, TILT, 50.0);
        set(b, &part, SECOND_TILT, -100.0);
    }
}

fn cases(sheet: usize) -> impl Iterator<Item = (usize, &'static Case)> {
    let before = |s: &(&str, &[&[Case]])| s.1.iter().map(|part| part.len()).sum::<usize>();
    let first = SHEETS[..sheet].iter().map(before).sum::<usize>() + 1;
    (first..).zip(SHEETS[sheet].1.iter().copied().flatten())
}

fn proof_sheets() -> Vec<ProjectPage> {
    let mut pages = Vec::new();
    for (sheet, (title, _)) in SHEETS.iter().enumerate() {
        let mut b = Bench::new(1);
        for (i, (n, case)) in (0..).zip(cases(sheet)) {
            cell(&mut b, case, n, (39 + 78 * (i % 4), 42 + 69 * (i / 4)));
        }
        pages.push(titled(b, sheet, title, "FS177 a FS219"));
    }
    pages
}

/// Grava a folha em `.provas/`, para a abrir no programa.
#[test]
#[ignore = "só a pedido: grava a folha de prova"]
fn escreve_a_folha_de_prova() {
    crate::ensaio::write_proof("bloqueio e pressão do óleo", &proof_sheets());
}

fn check(b: &Bench, n: usize, case: &Case, Seen(drawn, bars): &Seen) {
    let part = format!("{n}V1");
    match case.class {
        "HPRES" => assert_eq!(b.active(&part), *drawn == 1, "pressostato"),
        class => assert_eq!(b.stroke(&part), u64::from(*drawn), "{class}"),
    }
    let gauges = (2..).zip(case.ways).filter(|(_, way)| way.gauge.is_some());
    for ((k, _), bar) in gauges.zip(*bars) {
        let read = b.oil_bar(&format!("{n}M{k}"), "1");
        let what = format!("{} no manómetro {k}", case.class);
        near(&what, read, *bar, bar * 0.02 + 0.1);
    }
}

#[test]
fn a_folha_de_prova_poe_as_43_pecas_a_trabalhar() {
    let mut classes = std::collections::HashSet::new();
    for (sheet, page) in proof_sheets().into_iter().enumerate() {
        let mut b = Bench::of(vec![page]);
        for pulled in [false, true, false] {
            for (n, case) in cases(sheet) {
                classes.insert(case.class);
                for (k, way) in (2..).zip(case.ways) {
                    if matches!(way.end, Lever(_)) {
                        b.switch(&format!("{n}S{k}"), pulled);
                    }
                }
            }
            b.run_ms(4000);
            for (n, case) in cases(sheet) {
                let moved = case.moved.as_ref().filter(|_| pulled);
                check(&b, n, case, moved.unwrap_or(&case.rest));
            }
        }
    }
    assert_eq!(classes.len(), 43);
}
