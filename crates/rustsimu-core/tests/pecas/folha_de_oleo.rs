//! A folha de prova da alimentação de óleo (FS125 a FS148): cada peça com óleo à entrada, uma
//! mangueira que se solta com o rato a fazer de carga, e manómetros.

use crate::comum::bancada::{near, Bench};
use crate::ensaio::{fluid, lay, set};
use rustsimu_core::editing::{place_shape, Shape};
use rustsimu_core::library::LibraryPart;
use rustsimu_core::model::{ProjectPage, SchematicItem};
use rustsimu_core::symbols::params::air::VOLUME;
use rustsimu_core::symbols::params::oil_supply::{OUTLET_TEMPERATURE, PUMP_FLOW, RESISTANCE};
use rustsimu_core::text::i18n::AppLanguage;
use End::{Gauge, Load, Source, Store, Tank};

/// O que se liga a uma via.
enum End {
    /// Uma unidade que dá este caudal (l/min).
    Source(f64),
    /// Uma mangueira com esta resistência, e um reservatório a esta distância dela.
    Load(f64, i32),
    /// Um acumulador pequeno.
    Store,
    Tank,
    Gauge,
}

/// O tubo vai a direito da via até à altura `lane`, e por ela até à coluna `x`. As medidas são a
/// partir da peça.
struct Way {
    port: &'static str,
    x: i32,
    lane: i32,
    end: End,
    /// A coluna de um manómetro, a meio do caminho.
    gauge: Option<i32>,
}

const fn way(port: &'static str, x: i32, lane: i32, end: End) -> Way {
    Way {
        port,
        x,
        lane,
        end,
        gauge: None,
    }
}

impl Way {
    const fn read_at(self, x: i32) -> Way {
        Way {
            gauge: Some(x),
            ..self
        }
    }
}

struct Case {
    class: &'static str,
    /// Quanto a peça se chega para o lado e para baixo, para o circuito caber.
    aside: (i32, i32),
    ways: &'static [Way],
    /// O que os manómetros mostram ao fim de um tempo (bar), pelas contas das provas.
    reads: &'static [f64],
}

const fn case(class: &'static str, ways: &'static [Way], reads: &'static [f64]) -> Case {
    Case {
        class,
        aside: (0, 0),
        ways,
        reads,
    }
}

const fn aside(aside: (i32, i32), case: Case) -> Case {
    Case { aside, ..case }
}

/// A saída de uma bomba, por cima dela.
const fn out(resistance: f64) -> Way {
    way("P", 12, -9, Load(resistance, 6)).read_at(6)
}

const SHEETS: [&[Case]; 4] = [
    &[
        case("HUNID", &[out(10.0), way("T", 24, -3, Tank)], &[49.3]),
        case("HUNIS", &[out(10.0)], &[40.0]),
        case("HBOMB", &[out(10.0), way("S", 0, 12, Tank)], &[44.6]),
        case("HBOMV", &[out(10.0), way("S", 0, 12, Tank)], &[44.6]),
        case(
            "HBMOT",
            &[
                way("A", 12, -9, Load(0.5, 6)).read_at(6),
                way("B", 0, 12, Tank),
                way("L", 12, 12, Tank),
            ],
            &[60.5],
        ),
        case(
            "HBPAL",
            &[out(1.0), way("S", 0, 21, Tank), way("L", 12, 21, Tank)],
            &[56.0],
        ),
    ],
    &[
        case(
            "HBPNE",
            &[way("P", 12, -9, Store).read_at(24), way("S", 0, 21, Tank)],
            &[],
        ),
        aside(
            (-27, 15),
            case(
                "HCLS2",
                &[
                    way("LS", 12, -27, Load(2.0, 6)).read_at(6),
                    way("P2", 45, -6, Load(1.0, 15)).read_at(42),
                ],
                &[37.8, 18.1],
            ),
        ),
        aside(
            (-27, 15),
            case(
                "HCLS1",
                &[
                    way("LS", 12, -27, Load(2.0, 6)).read_at(6),
                    way("P2", 45, -6, Load(1.0, 15)).read_at(42),
                ],
                &[31.5, 16.4],
            ),
        ),
        case("HDIRD", STEERING, &[]),
        case("HDIRS", STEERING, &[]),
        case(
            "HMANG",
            &[
                way("1", -15, 0, Source(4.0)).read_at(-9),
                way("2", 24, 0, Tank),
            ],
            &[1.6],
        ),
    ],
    &[
        case("HACUG", STORED, &[60.0]),
        case("HACUM", STORED, &[60.0]),
        case(
            "HACBL",
            &[way("P", -12, 6, Source(2.0)), way("T", 21, 3, Tank)],
            &[],
        ),
        case("HFILT", TREATED, &[40.0]),
        case("HARRE", TREATED, &[40.0]),
        case("HAQUE", TREATED, &[40.0]),
    ],
    &[
        case(
            "HMULT",
            &[
                way("H", 12, -9, Load(500.0, 6)).read_at(6),
                way("IN", -24, 24, Source(4.0)).read_at(-15),
                way("R", 12, 24, Tank),
            ],
            &[],
        ),
        case(
            "HDIS3",
            &[
                way("1", -15, 0, Source(4.0)).read_at(-9),
                way("2", 12, -12, Load(2.0, 6)),
                way("3", 18, 0, Load(2.0, 6)),
            ],
            &[8.4],
        ),
        aside((-24, 9), case("HDIS4", FOUR_WAYS, &[2.4])),
        aside((0, 9), case("HDISM", FOUR_WAYS, &[2.4])),
    ],
];

const STEERING: &[Way] = &[
    way("P", -12, 33, Source(6.0)),
    way("T", 18, 33, Tank),
    way("LS", 30, 42, Gauge),
];
const STORED: &[Way] = &[
    way("1", -21, 3, Source(2.0)).read_at(-12),
    way("1", 12, 3, Load(50.0, 6)),
];
const TREATED: &[Way] = &[
    way("1", -15, 0, Source(2.0)).read_at(-9),
    way("2", 18, 0, Load(10.0, 6)),
];
const FOUR_WAYS: &[Way] = &[
    way("1", -15, 0, Source(4.0)).read_at(-9),
    way("5", 30, -9, Load(2.0, 6)),
    way("4", 30, -15, Load(2.0, 15)),
    way("3", 30, -21, Load(2.0, 24)),
    way("2", 30, -27, Load(2.0, 33)),
];

fn hidden(b: &mut Bench, class: &str, tag: &str, at: (i32, i32)) {
    fluid(b, class, tag, at);
    b.doc(0).items.last_mut().unwrap().show_tag = 0;
}

fn dot(b: &mut Bench, (x, y): (i32, i32)) {
    let id = b.doc(0).next_id();
    b.doc(0).items.push(SchematicItem::new_junction(id, x, y));
}

fn part_of(case: &Case, n: usize) -> String {
    let letter = match case.class {
        c if c.starts_with("HB") || c.starts_with("HUN") || c.starts_with("HCLS") => 'P',
        c if c.starts_with("HDIR") => 'V',
        _ => 'Z',
    };
    format!("{n}{letter}1")
}

fn cell(b: &mut Bench, case: &Case, n: usize, (left, top): (i32, i32)) {
    let part = part_of(case, n);
    let (x, y) = (left + case.aside.0, top + case.aside.1);
    fluid(b, case.class, &part, (x, y));
    let name = LibraryPart::Fluid(case.class.into()).name(AppLanguage::PtPt);
    let (from, to) = ((left - 39, top - 42), (left + 57, top - 33));
    place_shape(b.doc(0), AppLanguage::PtPt, Shape::TextField, from, to);
    b.doc(0).items.last_mut().unwrap().trailing_str = name;
    for (k, way) in (2..).zip(case.ways) {
        let port = b.port(&part, way.port);
        let end = (x + way.x, y + way.lane);
        lay(b, &[port, (port.0, end.1), end]);
        if let Some(column) = way.gauge {
            let at = (x + column, end.1);
            dot(b, at);
            // O de um acumulador fica para lá dele.
            lay(b, &[end, at]);
            lay(b, &[at, (at.0, at.1 - 3)]);
            hidden(b, "HMANO", &format!("{n}M{k}"), (at.0, at.1 - 3));
        }
        let tag = format!("{n}Z{k}");
        match way.end {
            Source(lpm) => {
                hidden(b, "HUNIS", &tag, end);
                set(b, &tag, PUMP_FLOW, lpm);
            }
            Load(resistance, beyond) => {
                hidden(b, "HMANG", &tag, end);
                set(b, &tag, RESISTANCE, resistance);
                let tank = (end.0 + 18 + beyond, end.1 + 3);
                lay(b, &[(end.0 + 18, end.1), (tank.0, end.1), tank]);
                hidden(b, "HTANQ", &format!("{n}T{k}"), tank);
            }
            Store => {
                hidden(b, "HACUG", &tag, end);
                set(b, &tag, VOLUME, 0.01);
            }
            Tank => hidden(b, "HTANQ", &format!("{n}T{k}"), end),
            Gauge => hidden(b, "HMANO", &format!("{n}M{k}"), end),
        }
    }
    beside(b, case, n, (x, y));
}

/// O que é só de uma peça: a válvula de ar da bomba, a mangueira entre duas vias, e o aquecedor
/// antes do resfriador.
fn beside(b: &mut Bench, case: &Case, n: usize, (x, y): (i32, i32)) {
    let part = part_of(case, n);
    let joined = |b: &mut Bench, from: &str, to: &str, at: (i32, i32), resistance: f64| {
        let (from, to) = (b.port(&part, from), b.port(&part, to));
        let tag = format!("{n}Z9");
        hidden(b, "HMANG", &tag, at);
        set(b, &tag, RESISTANCE, resistance);
        let ends = [at, (at.0 + 18, at.1)];
        let corner = |port: (i32, i32), end: (i32, i32), lane: i32| {
            [port, (port.0, lane), (end.0, lane), end]
        };
        lay(b, &corner(from, ends[0], y - 6));
        lay(b, &corner(to, ends[1], y - 3));
    };
    match case.class {
        "HBPNE" => {
            let at = (x - 33, y + 12);
            fluid(b, "PVWM9", &format!("{n}S1"), at);
            hidden(b, "PPE1", &format!("{n}Z1"), (at.0, at.1 + 21));
            let port = b.port(&part, "1");
            lay(b, &[port, (at.0, port.1), at]);
            lay(b, &[(at.0, at.1 + 9), (at.0, at.1 + 21)]);
        }
        "HCLS1" | "HCLS2" => {
            // P1 passa pela mangueira para a linha do sinal de carga.
            let (load, p1) = (b.port(&part, "LS"), b.port(&part, "P1"));
            let tag = format!("{n}Z9");
            hidden(b, "HMANG", &tag, (x + 6, y - 12));
            set(b, &tag, RESISTANCE, 0.5);
            lay(b, &[(load.0, y - 12), (x + 6, y - 12)]);
            dot(b, (load.0, y - 12));
            lay(b, &[(x + 24, y - 12), (p1.0, y - 12), p1]);
            lay(b, &[(p1.0, y - 12), (p1.0, y - 15)]);
            dot(b, (p1.0, y - 12));
            hidden(b, "HMANO", &format!("{n}M9"), (p1.0, y - 15));
        }
        "HDIRD" | "HDIRS" => joined(b, "L", "R", (x - 6, y - 12), 1.0),
        "HARRE" => set_hot(b, &format!("{n}Z2"), (x, y)),
        _ => {}
    }
}

/// Põe um aquecedor entre a unidade e a peça.
fn set_hot(b: &mut Bench, source: &str, (x, y): (i32, i32)) {
    let tag = format!("{source}A");
    let id = b.id_of(source).1;
    let doc = b.doc(0);
    // A unidade recua, e o aquecedor fica no lugar dela.
    let item = doc.items.iter_mut().find(|i| i.id == id).unwrap();
    (item.x1, item.x2) = (x - 33, x - 33);
    hidden(b, "HAQUE", &tag, (x - 27, y));
    set(b, &tag, OUTLET_TEMPERATURE, 80.0);
    lay(b, &[(x - 33, y), (x - 27, y)]);
}

fn proof_sheets() -> Vec<ProjectPage> {
    let mut pages = Vec::new();
    for (sheet, cases) in SHEETS.iter().enumerate() {
        let mut b = Bench::new(1);
        for (i, case) in cases.iter().enumerate() {
            let (column, row) = (i as i32 % 3, i as i32 / 3);
            cell(
                &mut b,
                case,
                6 * sheet + i + 1,
                (54 + 105 * column, 51 + 99 * row),
            );
        }
        let mut page = b.pages.remove(0);
        page.id = sheet + 1;
        page.name = format!("Folha {}", sheet + 1);
        let block = &mut page.doc.title_block;
        block.title = "Alimentação e armazenamento de óleo".into();
        block.subtitle = "FS125 a FS148".into();
        block.file_ref = String::new();
        pages.push(page);
    }
    pages
}

/// Grava a folha em `.provas/`, para a abrir no programa.
#[test]
#[ignore = "só a pedido: grava a folha de prova"]
fn escreve_a_folha_de_prova() {
    crate::ensaio::write_proof("alimentação de óleo", &proof_sheets());
}

#[test]
fn a_folha_de_prova_poe_as_pecas_a_trabalhar() {
    for (sheet, page) in proof_sheets().into_iter().enumerate() {
        let mut b = Bench::of(vec![page]);
        b.run_ms(20_000);
        let numbered = || (6 * sheet + 1..).zip(SHEETS[sheet]);
        for (n, case) in numbered() {
            let gauges = (2..).zip(case.ways).filter(|(_, way)| way.gauge.is_some());
            for ((k, _), bar) in gauges.zip(case.reads) {
                let read = b.oil_bar(&format!("{n}M{k}"), "1");
                near(
                    &format!("{} no manómetro {k}", case.class),
                    read,
                    *bar,
                    bar * 0.02 + 0.1,
                );
            }
            let part = part_of(case, n);
            match case.class {
                "HBPNE" => {
                    // Cada curso junta óleo ao acumulador.
                    let mut before = b.oil_bar(&part, "P");
                    for _ in 0..3 {
                        b.switch(&format!("{n}S1"), true);
                        b.run_ms(1500);
                        b.switch(&format!("{n}S1"), false);
                        b.run_ms(1500);
                        let now = b.oil_bar(&part, "P");
                        assert!(now > before + 0.4, "{now} depois de {before}");
                        before = now;
                    }
                }
                "HDIRD" | "HDIRS" => {
                    let id = b.id_of(&part).1;
                    rustsimu_core::sim::set_drive_setpoint(b.doc(0), id, 50);
                    b.run_ms(1000);
                    assert_eq!(b.stroke(&part), 2, "{part}");
                    assert!(b.lpm_at(&part, "R") < -1.0, "{part}");
                }
                "HACBL" => {
                    b.switch(&part, true);
                    b.run_ms(20_000);
                    assert!(b.oil_in(&part) > 200.0, "{part}");
                }
                "HARRE" => near(&part, b.oil_celsius(&part, "2"), 35.0, 0.5),
                "HAQUE" => near(&part, b.oil_celsius(&part, "2"), 45.0, 0.5),
                "HMULT" => assert!(b.oil_bar(&part, "H") > 150.0, "{part}"),
                _ => {}
            }
        }
    }
}
