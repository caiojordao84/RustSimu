//! A folha de prova do vácuo e dos blocos de válvulas (FS079 a FS093), com as peças da outra.

use crate::comum::bancada::{near, Bench, CONTACT_NO, LAMP, SOLENOID, SWITCH};
use crate::ensaio::set;
use crate::folha_de_prova::{case, cell, way, Case, End, Way};
use rustsimu_core::model::{ProjectPage, SchematicItem};
use rustsimu_core::symbols::params::air::OPENING;
use End::{Button, Cup, Gauge, Lever, Out};

/// As duas comutadas, com a alavanca do piloto à esquerda.
const fn switched(pilot: f64) -> [Way; 3] {
    [
        way("1", 0, 15, Lever(600.0)),
        way("12", -24, 18, Lever(pilot)),
        way("2", 0, -6, Out(600.0)),
    ]
}

const fn timer(end: f64) -> [Way; 3] {
    [
        way("1", 0, 15, Lever(600.0)),
        way("12", -33, 3, Lever(600.0)),
        way("2", 0, -6, Out(end)),
    ]
}

const STEPPER: &[Way] = &[
    way("P", -42, 24, Lever(600.0)).below(48),
    way("Yn", -66, 12, Button).below(48),
    way("X", 9, 39, Button).below(48),
    way("Zn+1", 48, 27, Button).below(48),
    way("L", -18, 30, Button).below(48),
    way("A", 18, -6, Out(600.0)),
    way("Yn+1", 54, 12, Out(0.0)),
];

const fn check(port: &'static str, x: i32, lane: i32) -> Way {
    way(port, x, lane, Button).below(78)
}

const SEQUENCER: &[Way] = &[
    way("P", -84, 0, Lever(600.0)),
    way("MAN", -60, 3, Button),
    way("AUTO", -36, 6, Lever(600.0)),
    way("L", -12, 9, Button),
    check("X1", -87, 54),
    check("X2", -63, 57),
    check("X3", -39, 60),
    check("X4", -15, 63),
    check("X5", 9, 66),
    check("X6", 33, 69),
    check("X7", 57, 69),
    check("X8", 81, 66),
    check("X9", 105, 63),
    check("X10", 129, 60),
    check("X11", 153, 57),
    check("X12", 177, 54),
    way("A1", 12, -9, Gauge),
    way("A2", 18, -21, Gauge),
    way("A3", 24, -33, Gauge),
    way("A4", 30, -9, Gauge),
    way("A5", 36, -21, Gauge),
    way("A6", 42, -33, Gauge),
    way("A7", 48, -9, Gauge),
    way("A8", 54, -21, Gauge),
    way("A9", 60, -33, Gauge),
    way("A10", 66, -9, Gauge),
    way("A11", 72, -21, Gauge),
    way("A12", 78, -33, Gauge),
];

type Placed = (Case, (i32, i32));

/// O que está em cada folha, e onde.
const SHEETS: [&[Placed]; 5] = [
    &[
        (
            case(
                "PAV1",
                &[way("1", -12, 0, Lever(600.0)), way("2", 12, 12, Cup)],
            ),
            (54, 51),
        ),
        (
            case(
                "PAVL",
                &[way("1", -12, 0, Lever(600.0)), way("2", 12, 12, Cup)],
            ),
            (159, 51),
        ),
        (
            case(
                "PAVS",
                &[way("1", -12, 0, Lever(600.0)), way("2", 15, 12, Cup)],
            ),
            (264, 51),
        ),
        (case("PAV1S", &[way("1", -24, -6, Lever(-60.0))]), (54, 150)),
        (
            case(
                "PVEF",
                &[way("1", -24, -6, Lever(-60.0)), way("2", 0, 21, Cup)],
            ),
            (159, 150),
        ),
        (case("PVG1V", &switched(-60.0)), (264, 150)),
    ],
    &[
        (case("PVG1", &switched(600.0)), (54, 51)),
        (case("PVG2", &timer(600.0)), (159, 51)),
        (case("PVG3", &timer(0.0)), (264, 51)),
        (
            case(
                "PBIM",
                &[
                    way("11", 0, 15, Lever(600.0)),
                    way("12", 54, 15, Lever(600.0)),
                    way("2", 36, -6, Out(600.0)),
                ],
            ),
            (54, 150),
        ),
    ],
    &[
        (case("PG1", STEPPER), (90, 75)),
        (case("PG2", STEPPER), (237, 75)),
    ],
    &[(case("PSEQ", SEQUENCER), (120, 84))],
    &[
        (
            case(
                "PSEG5",
                &[
                    way("1", 42, 21, Lever(600.0)).below(33),
                    way("4", 0, -6, Out(600.0)),
                    way("2", 45, -6, Out(0.0)),
                ],
            ),
            (54, 51),
        ),
        (
            case(
                "PSEG3",
                &[
                    way("1", -27, 21, Lever(600.0)).below(33),
                    way("2", 0, -6, Out(600.0)),
                ],
            ),
            (81, 156),
        ),
    ],
];

/// Os números das peças de cada folha.
fn numbered() -> Vec<Vec<(usize, &'static Placed)>> {
    let mut next = 0;
    let mut number = |placed| {
        next += 1;
        (next, placed)
    };
    (SHEETS.iter())
        .map(|sheet| sheet.iter().map(&mut number).collect())
        .collect()
}

/// Um contacto e uma carga entre o + e o −, de cima para baixo.
fn branch(b: &mut Bench, (x, y): (i32, i32), contact: (i32, String), load: (i32, String)) {
    b.native(3008, "+24V", (x, y));
    b.native(contact.0, &contact.1, (x, y + 6));
    b.native(load.0, &load.1, (x, y + 24));
    b.native(3009, "0V", (x, y + 42));
    for (from, to) in [(0, 6), (18, 24), (36, 42)] {
        let doc = b.doc(0);
        let id = doc.next_id();
        let wire = SchematicItem::new_wire(id, 4000, x, y + from, x, y + to);
        doc.items.push(wire);
    }
}

/// Os interruptores das duas bobinas e as lâmpadas dos dois detectores.
fn electric(b: &mut Bench, n: usize, y: i32) {
    for (k, side) in (0..).zip(["A", "B"]) {
        let coil = (SOLENOID, format!("{n}Y1{side}"));
        let x = 162 + 36 * k;
        branch(b, (x, y), (SWITCH, format!("{n}S{side}")), coil);
        let lamp = (LAMP, format!("{n}H{side}"));
        branch(b, (x + 72, y), (CONTACT_NO, format!("{n}B1{side}")), lamp);
    }
}

fn proof_sheets() -> Vec<ProjectPage> {
    let mut pages = Vec::new();
    for (sheet, cases) in numbered().into_iter().enumerate() {
        let mut b = Bench::new(1);
        for (n, (case, at)) in cases {
            cell(&mut b, case, n, *at);
            let part = format!("{n}V1");
            match case.class {
                // Com o rato não se chega às duas alavancas em meio segundo: aqui são 2,5.
                "PBIM" => set(&mut b, &part, OPENING, 20.0),
                "PVG2" | "PVG3" => set(&mut b, &part, OPENING, 5.0),
                "PSEG5" | "PSEG3" => electric(&mut b, n, at.1 - 24),
                _ => {}
            }
        }
        let mut page = b.pages.remove(0);
        page.id = sheet + 1;
        page.name = format!("Folha {}", sheet + 1);
        let block = &mut page.doc.title_block;
        block.title = "Vácuo e blocos".into();
        block.subtitle = "FS079 a FS093".into();
        block.file_ref = String::new();
        pages.push(page);
    }
    pages
}

/// Grava a folha em `.provas/`, para a abrir no programa.
#[test]
#[ignore = "só a pedido: grava a folha de prova"]
fn escreve_a_folha_de_prova() {
    crate::ensaio::write_proof("vácuo e blocos", &proof_sheets());
}

fn pulse(b: &mut Bench, button: &str) {
    b.press(button);
    b.run_ms(300);
    b.release(button);
    b.run_ms(300);
}

#[test]
fn a_folha_de_prova_da_ar_as_15_pecas() {
    let numbered = numbered();
    for (page, cases) in proof_sheets().into_iter().zip(&numbered) {
        let mut b = Bench::of(vec![page]);
        for (n, (case, _)) in cases {
            for way in case.ways {
                if let Lever(_) = way.end {
                    b.switch(&case.hand(*n, way.port), true);
                }
            }
        }
        for (n, (case, _)) in cases {
            match case.class {
                "PG1" => pulse(&mut b, &case.hand(*n, "Yn")),
                "PSEG5" | "PSEG3" => {
                    b.switch(&format!("{n}SA"), true);
                    b.switch(&format!("{n}SB"), true);
                }
                _ => {}
            }
        }
        b.run_ms(12_000);
        for (n, (case, _)) in cases {
            for (k, way) in (1..).zip(case.ways) {
                match way.end {
                    Out(kpa) => {
                        let what = format!("{}, via {}", case.class, way.port);
                        near(&what, b.kpa_in(&format!("{n}Z{k}")), kpa, 6.0);
                    }
                    Cup => assert!(b.active(&format!("{n}U{k}")), "{}", case.class),
                    _ => {}
                }
            }
            match case.class {
                "PAV1S" => assert!(b.active(&format!("{n}V1"))),
                "PSEG5" | "PSEG3" => {
                    assert!(b.active(&format!("{n}HA")) && b.active(&format!("{n}HB")));
                }
                "PSEQ" => {
                    for step in 1..=12 {
                        let gauge = case.ways.iter().position(|w| w.port == format!("A{step}"));
                        let gauge = format!("{n}P{}", gauge.unwrap() + 1);
                        near(&gauge, b.gauge_at(&gauge, "1"), 600.0, 2.0);
                        pulse(&mut b, &case.hand(*n, &format!("X{step}")));
                    }
                }
                _ => {}
            }
        }
    }
}
