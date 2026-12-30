//! A folha de prova das direcionais: cada uma com a sua fonte, um reservatório em cada saída e quem
//! a comanda, para as experimentar no programa.

use super::circuito::{fluid, links, set};
use crate::comum::bancada::{near, Bench, SOLENOID, SWITCH};
use rustsimu_core::editing::{place_shape, Shape};
use rustsimu_core::library::LibraryPart;
use rustsimu_core::model::{ProjectPage, SchematicItem, TUBO};
use rustsimu_core::symbols::params::air::VOLUME;
use rustsimu_core::text::i18n::AppLanguage;

type Point = (i32, i32);

struct Case {
    class: &'static str,
    /// As saídas que têm ar em repouso, e com o primeiro comando atuado.
    rest: &'static [&'static str],
    moved: &'static [&'static str],
}

const fn case(
    class: &'static str,
    rest: &'static [&'static str],
    moved: &'static [&'static str],
) -> Case {
    Case { class, rest, moved }
}

impl Case {
    /// Todas as saídas, sem repetir.
    fn outlets(&self) -> Vec<&'static str> {
        let mut all = [self.rest, self.moved].concat();
        // Numa 5/3, a via 2 só recebe ar do outro comando.
        if all.contains(&"4") {
            all.push("2");
        }
        all.sort_unstable();
        all.dedup();
        all
    }

    /// As vias por onde entra ar.
    fn inlets(&self) -> &'static [&'static str] {
        match self.class {
            c if c.contains("V=8") => &["1", "3", "5", "7"],
            c if c.contains("V=6") => &["1", "3", "5"],
            "AAMP" => &["1.1", "1.2"],
            "PVWEI" => &["1", "14"],
            _ => &["1"],
        }
    }

    fn pilots(&self) -> &'static [&'static str] {
        match self.class {
            "PVWP1" | "PVWP2" => &["12"],
            "PVWP3" => &["14"],
            "PVWP4" | "PVWP5" => &["14", "12"],
            "AAMP" => &["12.1", "12.2"],
            _ => &[],
        }
    }

    fn coils(&self) -> usize {
        match self.class {
            "PVWE3" | "PVWE5" | "PVWE5E" | "PVWE5P" => 2,
            c if c.contains("/X/") => 2,
            c if c.starts_with("PVWE") || c.starts_with("VALV") => 1,
            _ => 0,
        }
    }
}

struct Sheet {
    title: &'static str,
    left: i32,
    columns: i32,
    /// Distância entre peças.
    step: Point,
    cases: &'static [Case],
}

const TWO: &[&str] = &["2"];
const FOUR: &[&str] = &["4"];

const SHEETS: [Sheet; 4] = [
    Sheet {
        title: "À mão, mecânicas e magnética",
        left: 33,
        columns: 4,
        step: (78, 63),
        cases: &[
            case("PVWM1", &[], TWO),
            case("PVWM2", TWO, &[]),
            case("PVWM9", &[], TWO),
            case("PVWM8", TWO, FOUR),
            case("PVWM3", &[], TWO),
            case("PVWM4", TWO, &[]),
            case("PVWM5", &[], TWO),
            case("PVWM7", &[], TWO),
            case("PSGM", &[], TWO),
            case("PSG1", &[], TWO),
        ],
    },
    Sheet {
        title: "Pilotadas por ar",
        left: 51,
        columns: 3,
        step: (96, 84),
        cases: &[
            case("PVWP1", &[], TWO),
            case("PVWP2", TWO, &[]),
            case("PVWP3", TWO, FOUR),
            case("PVWP4", TWO, FOUR),
            case("PVWP5", &[], FOUR),
            case("AAMP", &[], &["2.1", "2.2"]),
        ],
    },
    Sheet {
        title: "Eletroválvulas",
        left: 33,
        columns: 4,
        step: (78, 63),
        cases: &[
            case("PVWE1", &[], TWO),
            case("PVWE2", TWO, &[]),
            case("PVWE4", TWO, FOUR),
            case("PVWE3", TWO, FOUR),
            case("PVWE5", &[], FOUR),
            case("PVWE5E", &[], FOUR),
            case("PVWE5P", &["2", "4"], FOUR),
            case("PVWEI", TWO, FOUR),
        ],
    },
    Sheet {
        title: "Configuráveis",
        left: 33,
        columns: 4,
        step: (78, 63),
        cases: &[
            case("VALV:M=AR;V=2;C=1-2/X;I=1;E=EL:SOL;D=MOLA;Q=360", &[], TWO),
            case(
                "VALV:M=AR;V=3;C=1-2/2-3;I=1;E=EL:SOL;D=MOLA;Q=360",
                &[],
                TWO,
            ),
            case(
                "VALV:M=AR;V=4;C=1-4.2-3/1-2.4-3;I=1;E=EL:SOL;D=MOLA;Q=360",
                TWO,
                FOUR,
            ),
            case(
                "VALV:M=AR;V=5;C=1-4.2-3/1-2.4-5;I=1;E=EL:SOL;D=MOLA;Q=360",
                TWO,
                FOUR,
            ),
            case(
                "VALV:M=AR;V=5;C=1-4.2-3/X/1-2.4-5;I=1;E=MOLA+EL:SOL;D=MOLA+EL:SOL;Q=360",
                &[],
                FOUR,
            ),
            case(
                "VALV:M=AR;V=6;C=1-2.3-4.5-6/1-4.3-2.5-6;I=1;E=EL:SOL;D=MOLA;Q=360",
                &["2", "4", "6"],
                &["2", "4", "6"],
            ),
            case(
                "VALV:M=AR;V=8;C=1-2.3-4.5-6.7-8/1-4.3-2.5-8.7-6;I=1;E=EL:SOL;D=MOLA;Q=360",
                &["2", "4", "6", "8"],
                &["2", "4", "6", "8"],
            ),
        ],
    },
];

fn lay(b: &mut Bench, kind: i32, points: &[Point]) {
    let doc = b.doc(0);
    for pair in points.windows(2).filter(|p| p[0] != p[1]) {
        let id = doc.next_id();
        let ((x1, y1), (x2, y2)) = (pair[0], pair[1]);
        let line = SchematicItem::new_wire(id, kind, x1, y1, x2, y2);
        doc.items.push(line);
    }
}

fn tank(n: usize, k: usize) -> String {
    format!("{n}Z{}", 5 + k)
}

/// Os reservatórios por cima, afastados uns dos outros sem os tubos se cruzarem.
fn tanks(b: &mut Bench, case: &Case, n: usize, valve: &str) {
    let mut ports: Vec<(usize, Point)> = (case.outlets().iter().enumerate())
        .map(|(k, way)| (k, b.port(valve, way)))
        .collect();
    ports.sort_by_key(|(_, at)| at.0);
    let count = ports.len() as i32;
    let middle = (ports[0].1 .0 + ports[ports.len() - 1].1 .0) / 2 / 3 * 3;
    for (i, (k, (x, y))) in (0..).zip(ports) {
        let at = middle + (2 * i - (count - 1)) * 9;
        let inner = i.min(count - 1 - i);
        let lane = y - 3 - 3 * inner;
        lay(b, TUBO, &[(x, y), (x, lane), (at, lane), (at, y - 12)]);
        fluid(b, "ADEP1", &tank(n, k), (at, y - 12));
        set(b, &tank(n, k), VOLUME, 0.5);
    }
}

fn controls(b: &mut Bench, case: &Case, n: usize, valve: &str) {
    for (k, way) in case.pilots().iter().enumerate() {
        let (x, y) = b.port(valve, way);
        let left = x < b.port(valve, case.inlets()[0]).0;
        let at = x + if left { -12 } else { 12 };
        let lever = format!("{n}S{}", k + 1);
        fluid(b, "PVWM9", &lever, (at, y + 9));
        lay(b, TUBO, &[(x, y), (at, y), (at, y + 9)]);
        lay(b, TUBO, &[(at, y + 18), (at, y + 33)]);
        fluid(b, "PPE1", &format!("{n}Z{}", 3 + k), (at, y + 33));
    }
}

/// Uma coluna de 24 V por bobina, por baixo das válvulas.
fn coils(b: &mut Bench, case: &Case, n: usize, valve: &str, column: &mut i32) {
    let tags: Vec<String> = (1..=case.coils()).map(|k| format!("{n}Y{k}")).collect();
    for (k, coil) in tags.iter().enumerate() {
        let x = 30 + 24 * *column;
        *column += 1;
        b.native(3008, "+24V", (x, 150));
        b.native(SWITCH, &format!("{n}S{}", k + 1), (x, 156));
        b.native(SOLENOID, coil, (x, 174));
        b.native(3009, "0V", (x, 192));
        b.doc(0).items.last_mut().unwrap().orientation = 2;
        for (from, to) in [(150, 156), (168, 174), (186, 192)] {
            lay(b, 4000, &[(x, from), (x, to)]);
        }
    }
    let tag = |k: usize| tags.get(k).map_or("", |t| t.as_str());
    links(b, valve, [tag(0), tag(1)]);
}

fn cell(b: &mut Bench, case: &Case, n: usize, at: Point, column: &mut i32) {
    let valve = format!("{n}V1");
    fluid(b, case.class, &valve, at);
    let title = LibraryPart::Fluid(case.class.into()).name(AppLanguage::PtPt);
    let (from, to) = ((at.0 - 24, at.1 - 33), (at.0 + 51, at.1 - 24));
    place_shape(b.doc(0), AppLanguage::PtPt, Shape::TextField, from, to);
    b.doc(0).items.last_mut().unwrap().trailing_str = title;
    tanks(b, case, n, &valve);
    let feed = b.port(&valve, case.inlets()[0]);
    let source = (feed.0, feed.1 + 15);
    fluid(b, "PPE1", &format!("{n}Z1"), source);
    lay(b, TUBO, &[feed, source]);
    for (k, way) in case.inlets().iter().enumerate().skip(1) {
        let (x, y) = b.port(&valve, way);
        // A via 14 da válvula de terminal está por cima: o tubo contorna-a.
        let at = if *way == "14" { x - 9 } else { x };
        let source = (at, y + if at == x { 15 } else { 18 });
        fluid(b, "PPE1", &format!("{n}Z{}", 1 + k), source);
        b.doc(0).items.last_mut().unwrap().show_tag = 0;
        lay(b, TUBO, &[(x, y), (at, y), source]);
    }
    controls(b, case, n, &valve);
    if case.coils() > 0 {
        coils(b, case, n, &valve, column);
    }
}

/// O cilindro que carrega num rolete e no escamoteável, comandado por uma alavanca.
fn cylinder(b: &mut Bench, at: Point) {
    fluid(b, "PVWM8", "11S1", at);
    let [feed, out, back] = ["1", "4", "2"].map(|way| b.port("11S1", way));
    fluid(b, "PPE1", "11Z1", (feed.0, feed.1 + 15));
    fluid(b, "PAL2", "11A1", (out.0, out.1 - 12));
    lay(b, TUBO, &[feed, (feed.0, feed.1 + 15)]);
    lay(b, TUBO, &[out, (out.0, out.1 - 12)]);
    let (x, lane) = (out.0 + 15, back.1 - 6);
    lay(b, TUBO, &[back, (back.0, lane), (x, lane), (x, out.1 - 12)]);
    links(b, "11A1", ["5V1", "7V1"]);
}

pub fn proof_sheets() -> Vec<ProjectPage> {
    let mut pages = Vec::new();
    for (number, sheet) in (1..).zip(&SHEETS) {
        let mut b = Bench::new(1);
        let mut column = 0;
        let place = |i: i32| {
            let (dx, dy) = sheet.step;
            (
                sheet.left + (i % sheet.columns) * dx,
                42 + (i / sheet.columns) * dy,
            )
        };
        for (i, case) in (0..).zip(sheet.cases) {
            cell(&mut b, case, i as usize + 1, place(i), &mut column);
        }
        if number == 1 {
            cylinder(&mut b, place(10));
        }
        let mut page = b.pages.remove(0);
        page.id = number;
        page.name = format!("Folha {number}");
        let block = &mut page.doc.title_block;
        block.title = format!("Direcionais de ar: {}", sheet.title);
        block.subtitle = "FS021 a FS047".into();
        block.file_ref = String::new();
        pages.push(page);
    }
    pages
}

/// Grava a folha em `.provas/`, para a abrir no programa.
#[test]
#[ignore = "só a pedido: grava a folha de prova"]
fn escreve_a_folha_de_prova() {
    crate::ensaio::write_proof("direcionais de ar", &proof_sheets());
}

#[test]
fn a_folha_de_prova_muda_as_31_valvulas() {
    let mut seen = 0;
    for (sheet, page) in SHEETS.iter().zip(proof_sheets()) {
        let mut b = Bench::of(vec![page]);
        for on in [false, true] {
            for (n, case) in (1..).zip(sheet.cases).filter(|_| on) {
                seen += 1;
                let by_hand = case.pilots().is_empty() && case.coils() == 0;
                match case.class {
                    // O cilindro recuado já o tem premido.
                    "PVWM3" => {}
                    "PVWM8" | "PVWM9" => b.switch(&format!("{n}V1"), true),
                    _ if by_hand => b.press(&format!("{n}V1")),
                    "AAMP" => {
                        b.switch(&format!("{n}S1"), true);
                        b.switch(&format!("{n}S2"), true);
                    }
                    _ => b.switch(&format!("{n}S1"), true),
                }
            }
            b.run_ms(8000);
            for (n, case) in (1..).zip(sheet.cases) {
                let fed = if on || case.class == "PVWM3" {
                    case.moved
                } else {
                    case.rest
                };
                for (k, outlet) in case.outlets().iter().enumerate() {
                    let expected = if fed.contains(outlet) { 600.0 } else { 0.0 };
                    let what = format!("{}, via {outlet}, atuada: {on}", case.class);
                    near(&what, b.kpa_in(&tank(n, k)), expected, 6.0);
                }
            }
        }
        if sheet.cases[4].class == "PVWM3" {
            b.release("7V1");
            b.run_ms(500);
            assert!(b.active("5V1") && !b.active("7V1"), "cilindro em casa");
            b.switch("11S1", true);
            b.run_until("o escamoteável", 60, |b| b.active("7V1"));
            assert!(!b.active("5V1"), "a haste já não carrega no rolete");
        }
    }
    assert_eq!(seen, 31);
}
