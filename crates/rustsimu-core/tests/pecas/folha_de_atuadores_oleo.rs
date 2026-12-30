//! A folha de prova do caudal, dos atuadores e dos medidores de óleo (FS220 a FS231, FS242 a FS253,
//! FS256 e FS257). Os atuadores andam nos dois sentidos com a alavanca de uma válvula 4/2.

use crate::celula_oleo::{connect, hidden, named, placed, titled, way, End, Point, Way};
use crate::comum::bancada::{near, Bench};
use crate::ensaio::{fluid, lay, set};
use fluidos::oleo::PecaOleo;
use rustsimu_core::model::ProjectPage;
use rustsimu_core::symbols::params::air::NOMINAL_FLOW;
use rustsimu_core::symbols::params::oil_supply::{MAX_PRESSURE, PUMP_FLOW, RESISTANCE};
use rustsimu_core::symbols::pneu::atuadores_oleo::curso_do_estado;
use rustsimu_core::symbols::pneu::symbols::leitura_manometro;
use End::{Lever, Load, Source, Tank};

/// O que se deve ver na peça.
enum Seen {
    /// O número do desenho.
    Drawn(u64),
    Lit(bool),
    Reads(&'static str),
}
use Seen::{Drawn, Lit, Reads};

/// Com a alavanca largada e com ela puxada: a peça e os manómetros (bar), pela conta das provas.
struct Case {
    class: &'static str,
    ways: &'static [Way],
    seen: [(Seen, &'static [f64]); 2],
}

/// Uma peça sem alavanca.
macro_rules! still {
    ($class:literal, $ways:expr, $seen:expr, $bar:expr) => {
        Case {
            class: $class,
            ways: $ways,
            seen: [($seen, $bar), ($seen, $bar)],
        }
    };
}

/// A saída que sai por cima, com a carga à direita.
const fn up(port: &'static str, resistance: f64) -> Way {
    way(port, (12, -6), Load(resistance)).read_at(6)
}

const fn feed(port: &'static str, y: i32) -> Way {
    way(port, (0, y), Source(60.0))
}

const TWO_WAYS: &[Way] = &[up("2", 1.0), feed("1", 15)];
/// Uma saída com três vezes a carga da outra.
const UNEVEN: [Way; 2] = [
    way("A", (12, -15), Load(1.0)).read_at(9),
    way("B", (15, -3), Load(3.0)).read_at(12),
];

const FLOW: &[Case] = &[
    still!("HBOC", TWO_WAYS, Drawn(0), &[36.0]),
    still!("HREGB", TWO_WAYS, Drawn(0), &[36.0]),
    still!("HORI", TWO_WAYS, Drawn(0), &[36.0]),
    still!("HORV", TWO_WAYS, Drawn(0), &[36.0]),
    still!("HREGU", TWO_WAYS, Drawn(0), &[36.0]),
    // Reguladas para 4 l/min.
    still!("HRV2", &[up("A", 1.0), feed("P", 15)], Drawn(0), &[16.0]),
    still!("HRV2R", &[up("B", 1.0), feed("A", 18)], Drawn(0), &[16.0]),
    still!(
        "HRV3",
        &[
            way("B", (12, -12), Load(1.0)).read_at(6),
            feed("A", 15),
            way("T", (9, -3), Tank),
        ],
        Drawn(0),
        &[16.0]
    ),
    // As últimas ficam por esta ordem para nenhuma tapar a legenda da folha.
    // Lava-se o ramal de menos pressão: o A largado, o B com a alavanca puxada.
    Case {
        class: "HLAV",
        ways: &[
            way("A", (-21, -6), Lever(60.0)),
            way("B", (27, -6), Source(20.0)).read_at(21),
            way("T", (6, 24), Tank),
        ],
        seen: [(Drawn(2), &[20.0]), (Drawn(1), &[8.59])],
    },
    // A juntar: 6 l/min de cada lado.
    still!(
        "HDIVJ",
        &[
            way("A", (-18, -6), Source(60.0)),
            way("B", (24, -6), Source(60.0)),
            way("P", (18, 21), Load(0.25)).read_at(12),
        ],
        Drawn(0),
        &[36.0]
    ),
    // O mesmo, com 0,32 l/min que passam do lado B para o A pela ligação entre os dois.
    still!(
        "HDIVS",
        &[UNEVEN[0], UNEVEN[1], way("P", (3, 18), Source(60.0))],
        Drawn(0),
        &[11.0, 21.5]
    ),
    // Metade dos 6 l/min para cada lado.
    still!(
        "HDIV",
        &[UNEVEN[0], UNEVEN[1], way("P", (3, 15), Source(60.0))],
        Drawn(0),
        &[9.0, 27.0]
    ),
];

const METERS: &[Case] = &[
    Case {
        class: "HMANO",
        ways: &[way("1", (-21, 9), Lever(60.0))],
        seen: [(Reads("0"), &[]), (Reads("60"), &[])],
    },
    Case {
        class: "HMAND",
        ways: &[
            way("1", (-21, 9), Lever(60.0)),
            way("2", (18, 9), Source(20.0)),
        ],
        seen: [(Reads("-20.0"), &[]), (Reads("40.0"), &[])],
    },
    Case {
        class: "HPIND",
        ways: &[way("1", (-21, 9), Lever(60.0)).read_at(-12)],
        seen: [(Lit(false), &[0.0]), (Lit(true), &[60.0])],
    },
    still!(
        "HVAZ",
        &[feed("1", 12), way("2", (18, 9), Load(1.0))],
        Reads("6.0"),
        &[]
    ),
    still!(
        "HVAZM",
        &[way("A", (-18, -6), Source(60.0)), way("B", (0, 15), Tank)],
        Reads("5.9"),
        &[]
    ),
];

/// Um atuador com uma válvula 4/2: onde ela fica, e por onde vão os tubos até às vias `A` e `B`
/// dela. As medidas são a partir da peça.
struct Driven {
    class: &'static str,
    valve: Point,
    pipes: [&'static [Point]; 2],
    /// O que dá a unidade (l/min).
    lpm: f64,
    ways: &'static [Way],
}

const TO_A: &[Point] = &[(0, 0), (0, 15)];

const fn cylinder(class: &'static str) -> Driven {
    Driven {
        class,
        valve: (0, 15),
        pipes: [TO_A, &[(15, 0), (15, 9), (3, 9), (3, 15)]],
        lpm: 1.0,
        ways: &[],
    }
}

const ACTUATORS: &[Driven] = &[
    cylinder("HCILC"),
    cylinder("HCILD"),
    cylinder("HCILA"),
    cylinder("HCILP"),
    Driven {
        pipes: [TO_A, &[]],
        ..cylinder("HCILS")
    },
    // De um cilindro ao outro: o óleo do lado das hastes só sai pelas limitadoras.
    Driven {
        pipes: [TO_A, &[(36, 0), (36, 9), (3, 9), (3, 15)]],
        ..cylinder("HCARL")
    },
    // O segundo cilindro é a carga do primeiro: despeja-se por uma mangueira apertada.
    Driven {
        ways: &[way("B2", (21, 6), Tank), way("A2", (42, 6), Load(20.0))],
        pipes: [TO_A, &[(15, 0), (15, 12), (3, 12), (3, 15)]],
        ..cylinder("HCAR")
    },
    Driven {
        pipes: [TO_A, &[(6, 0), (6, 9), (3, 9), (3, 15)]],
        ..cylinder("HGIR")
    },
    Driven {
        class: "HMOTO",
        valve: (12, 18),
        pipes: [
            &[(0, 9), (0, 15), (12, 15), (12, 18)],
            &[(0, 0), (0, -6), (15, -6), (15, 18)],
        ],
        lpm: 6.0,
        ways: &[],
    },
];

/// A primeira peça de cada folha, e as folhas.
const SHEETS: [(&str, usize); 3] = [("caudal", 1), ("atuadores", 13), ("medida", 22)];

fn actuator(b: &mut Bench, case: &Driven, n: usize, at: Point) {
    named(b, case.class, at);
    // O simulador com limitadoras é mais alto: desce, para não chegar ao nome.
    let lower = if case.class == "HCARL" { 6 } else { 0 };
    let at = (at.0, at.1 + lower);
    let near_part = |(x, y): Point| (at.0 + x, at.1 + y);
    fluid(b, case.class, &format!("{n}V1"), at);
    let (lever, unit) = (format!("{n}S1"), format!("{n}Z1"));
    fluid(b, "HV42M", &lever, near_part(case.valve));
    for pipe in case.pipes {
        lay(b, &pipe.iter().copied().map(near_part).collect::<Vec<_>>());
    }
    let [feed, back] = ["P", "T"].map(|way| b.port(&lever, way));
    let below = (feed.0, feed.1 + 3);
    lay(b, &[feed, below]);
    hidden(b, "HUNIS", &unit, below);
    set(b, &unit, PUMP_FLOW, case.lpm);
    set(b, &unit, MAX_PRESSURE, 15.0);
    let aside = (back.0 + 3, back.1 + 3);
    lay(b, &[back, (back.0, aside.1), aside]);
    hidden(b, "HTANQ", &format!("{n}T1"), aside);
    connect(b, case.ways, n, at);
}

fn numbered<T>(first: usize, cases: &[T]) -> impl Iterator<Item = (usize, &T)> {
    (first..).zip(cases)
}

fn proof_sheets() -> Vec<ProjectPage> {
    let sheets = [FLOW, &[], METERS];
    let pages = SHEETS.iter().enumerate().map(|(sheet, (title, first))| {
        let mut b = Bench::new(1);
        for (i, (n, case)) in (0..).zip(numbered(*first, sheets[sheet])) {
            let at = (39 + 78 * (i % 4), 42 + 69 * (i / 4));
            placed(&mut b, case.class, n, at);
            connect(&mut b, case.ways, n, at);
            let part = format!("{n}V1");
            match case.class {
                "HRV2" | "HRV2R" | "HRV3" => set(&mut b, &part, NOMINAL_FLOW, 4.0),
                // Com 3 l/min, a medida larga com que vem mal os distingue.
                "HDIVS" => set(&mut b, &part, RESISTANCE, 0.3),
                _ => {}
            }
        }
        if *title == "atuadores" {
            for (i, (n, case)) in (0..).zip(numbered(*first, ACTUATORS)) {
                actuator(&mut b, case, n, (39 + 78 * (i % 4), 42 + 69 * (i / 4)));
            }
        }
        titled(
            b,
            sheet,
            title,
            "FS220 a FS231, FS242 a FS253, FS256 e FS257",
        )
    });
    pages.collect()
}

/// Grava a folha em `.provas/`, para a abrir no programa.
#[test]
#[ignore = "só a pedido: grava a folha de prova"]
fn escreve_a_folha_de_prova() {
    crate::ensaio::write_proof("caudal, atuadores e medida do óleo", &proof_sheets());
}

fn check(b: &Bench, n: usize, case: &Case, (seen, bars): &(Seen, &[f64])) {
    let part = format!("{n}V1");
    match seen {
        Drawn(state) => assert_eq!(b.stroke(&part), *state, "{}", case.class),
        Lit(lit) => assert_eq!(b.active(&part), *lit, "{}", case.class),
        Reads(text) => assert_eq!(leitura_manometro(case.class, b.stroke(&part)), *text),
    }
    let gauges = (2..).zip(case.ways).filter(|(_, way)| way.gauge.is_some());
    for ((k, _), bar) in gauges.zip(*bars) {
        let read = b.oil_bar(&format!("{n}M{k}"), "1");
        let what = format!("{} no manómetro {k}", case.class);
        near(&what, read, *bar, bar * 0.04 + 0.1);
    }
}

/// Onde está o atuador, de 0 a 1; no motor, 0 se roda para a frente e 1 se roda para trás.
fn where_it_is(b: &Bench, n: usize, case: &Driven) -> f64 {
    let part = format!("{n}V1");
    let (sheet, id) = b.id_of(&part);
    let mut parts = b.pages[sheet].doc.sim.fluids.pecas_oleo(id as u32);
    match case.class {
        "HMOTO" => parts
            .find_map(|part| match part {
                PecaOleo::Rotativa { velocidade, .. } => Some(*velocidade),
                _ => None,
            })
            // Parado é que não pode estar.
            .map_or(f64::NAN, |speed| if speed > 0.0 { 0.0 } else { 1.0 }),
        "HCAR" | "HCARL" => curso_do_estado(b.stroke(&part)) as f64 / 1000.0,
        _ => b.stroke(&part) as f64 / 1000.0,
    }
}

#[test]
fn a_folha_de_prova_poe_as_26_pecas_a_trabalhar() {
    let mut classes = std::collections::HashSet::new();
    let sheets = [FLOW, &[], METERS];
    for (sheet, page) in proof_sheets().into_iter().enumerate() {
        let first = SHEETS[sheet].1;
        let actuators = if sheet == 1 { ACTUATORS } else { &[] };
        let mut b = Bench::of(vec![page]);
        for (pulled, look) in [(false, 0), (true, 1), (false, 0)] {
            for (n, case) in numbered(first, sheets[sheet]) {
                for (k, way) in (2..).zip(case.ways) {
                    if matches!(way.end, Lever(_)) {
                        b.switch(&format!("{n}S{k}"), pulled);
                    }
                }
            }
            for (n, _) in numbered(first, actuators) {
                b.switch(&format!("{n}S1"), pulled);
            }
            b.run_ms(6000);
            for (n, case) in numbered(first, sheets[sheet]) {
                classes.insert(case.class);
                check(&b, n, case, &case.seen[look]);
            }
            for (n, case) in numbered(first, actuators) {
                classes.insert(case.class);
                near(case.class, where_it_is(&b, n, case), look as f64, 0.0);
            }
        }
    }
    assert_eq!(classes.len(), 26);
}
