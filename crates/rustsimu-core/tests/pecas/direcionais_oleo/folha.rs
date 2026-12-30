//! A folha de prova das direcionais de óleo: cada uma com a sua unidade, uma mangueira e um
//! manómetro em cada saída, e quem a comanda, para as experimentar no programa.

use super::circuito::links;
use crate::comum::bancada::{near, Bench, SOLENOID, SWITCH};
use crate::ensaio::{fluid, lay, set};
use rustsimu_core::editing::{place_shape, Shape};
use rustsimu_core::library::LibraryPart;
use rustsimu_core::model::{ProjectPage, SchematicItem};
use rustsimu_core::symbols::params::oil_supply::{PUMP_FLOW, RESISTANCE};
use rustsimu_core::text::i18n::AppLanguage;

type Point = (i32, i32);
type Ways = &'static [&'static str];

/// O óleo de cada unidade (l/min) e a mangueira de cada saída: 6² × 1 = 36 bar.
const FLOW: f64 = 6.0;
const LOAD: f64 = 1.0;
const FED_BAR: f64 = 36.0;

struct Case {
    class: &'static str,
    /// As saídas com pressão em repouso, e com cada um dos comandos atuado.
    rest: Ways,
    moved: &'static [Ways],
}

const fn case(class: &'static str, rest: Ways, moved: &'static [Ways]) -> Case {
    Case { class, rest, moved }
}

const A: Ways = &["A"];
const B: Ways = &["B"];
const TO_A: &[Ways] = &[A];
const TO_B: &[Ways] = &[B];
const A_THEN_B: &[Ways] = &[A, B];
const B_THEN_A: &[Ways] = &[B, A];

struct Sheet {
    title: &'static str,
    step: Point,
    cases: &'static [Case],
}

const SHEETS: [Sheet; 3] = [
    Sheet {
        title: "à mão e com apalpador",
        step: (78, 63),
        cases: &[
            case("HV22F", &[], TO_A),
            case("HV22A", A, &[&[]]),
            case("HV32M", &[], TO_A),
            case("HV42M", B, TO_A),
            case("HV42MI", A, TO_B),
            case("HM43F", &[], A_THEN_B),
            case("HM43FI", &[], B_THEN_A),
            case("HM43L", &[], A_THEN_B),
            case("HM43LI", &[], B_THEN_A),
            case("HM43C", &[], A_THEN_B),
            case("HM43CI", &[], B_THEN_A),
        ],
    },
    Sheet {
        title: "eletroválvulas",
        step: (78, 60),
        cases: &[
            case("HV42E", B, TO_A),
            case("HV42EI", A, TO_B),
            case("HV43F", &[], A_THEN_B),
            case("HV43FI", &[], B_THEN_A),
            case("HV43L", &[], A_THEN_B),
            case("HV43LI", &[], B_THEN_A),
            case("HV43C", &[], A_THEN_B),
            case("HV43CI", &[], B_THEN_A),
        ],
    },
    Sheet {
        title: "configuráveis",
        step: (78, 78),
        cases: &[
            case("VALV:M=OL;V=2;C=1-2/X;I=1;E=EL:SOL;D=MOLA;Q=20", &[], TO_A),
            case(
                "VALV:M=OL;V=3;C=1-2/2-3;I=1;E=EL:SOL;D=MOLA;Q=20",
                &[],
                TO_A,
            ),
            case(
                "VALV:M=OL;V=4;C=1-4.2-3/1-2.4-3;I=1;E=EL:SOL;D=MOLA;Q=20",
                B,
                TO_A,
            ),
            case(
                "VALV:M=OL;V=4;C=1-4.2-3/X/1-2.4-3;I=1;E=MOLA+EL:SOL;D=MOLA+EL:SOL;Q=20",
                &[],
                A_THEN_B,
            ),
            case(
                "VALV:M=OL;V=5;C=1-4.2-3/1-2.4-5;I=1;E=EL:SOL;D=MOLA;Q=20",
                &["2"],
                &[&["4"]],
            ),
            case(
                "VALV:M=OL;V=6;C=1-2.3-4.5-6/1-4.3-2.5-6;I=1;E=EL:SOL;D=MOLA;Q=20",
                &[],
                &[],
            ),
            case(
                "VALV:M=OL;V=8;C=1-2.3-4.5-6.7-8/1-4.3-2.5-8.7-6;I=1;E=EL:SOL;D=MOLA;Q=20",
                &[],
                &[],
            ),
        ],
    },
];

/// As vias das que trocam entradas em vez de as mandar ao tanque.
struct Crossed {
    /// Cada entrada e o óleo que recebe (l/min).
    inlets: &'static [(&'static str, f64)],
    /// Cada saída e o óleo que por lá sai, em repouso e atuada.
    outlets: &'static [(&'static str, [f64; 2])],
}

const SIX: Crossed = Crossed {
    inlets: &[("1", 6.0), ("3", 4.0), ("5", 2.0)],
    outlets: &[("2", [4.0, 6.0]), ("4", [6.0, 4.0]), ("6", [2.0, 2.0])],
};
const EIGHT: Crossed = Crossed {
    inlets: &[("1", 6.0), ("3", 4.0), ("5", 5.0), ("7", 2.0)],
    outlets: &[
        ("2", [4.0, 6.0]),
        ("4", [6.0, 4.0]),
        ("6", [2.0, 5.0]),
        ("8", [5.0, 2.0]),
    ],
};

impl Case {
    fn crossed(&self) -> Option<&'static Crossed> {
        match self.class {
            c if c.contains("V=6") => Some(&SIX),
            c if c.contains("V=8") => Some(&EIGHT),
            _ => None,
        }
    }

    /// As saídas com carga, da esquerda para a direita, a alimentação e os retornos.
    fn ways(&self) -> (Ways, &'static str, Ways) {
        match self.class {
            c if c.contains("V=5") => (&["4", "2"], "1", &["5", "3"]),
            c if c.starts_with("HV22") || c.contains("V=2") => (A, "P", &[]),
            c if c.starts_with("HV32") || c.contains("V=3") => (A, "P", &["T"]),
            _ => (&["A", "B"], "P", &["T"]),
        }
    }

    fn coils(&self) -> usize {
        match self.class {
            c if c.starts_with("HV43") || c.contains("/X/") => 2,
            c if c.starts_with("HV42E") || c.starts_with("VALV") => 1,
            _ => 0,
        }
    }
}

fn hidden(b: &mut Bench, class: &str, tag: &str, at: Point) {
    fluid(b, class, tag, at);
    b.doc(0).items.last_mut().unwrap().show_tag = 0;
}

fn dot(b: &mut Bench, (x, y): Point) {
    let id = b.doc(0).next_id();
    b.doc(0).items.push(SchematicItem::new_junction(id, x, y));
}

/// A saída `k`, por cima da válvula: um manómetro e uma mangueira que se solta com o rato.
fn outlet(b: &mut Bench, n: usize, k: usize, port: Point, right: bool, up: i32) {
    let (x, y) = port;
    let lane = y - up;
    let side = if right { 1 } else { -1 };
    let gauge = (x + 6 * side, lane);
    let near_end = x + 12 * side;
    let hose = if right { near_end } else { near_end - 18 };
    let far_end = near_end + 18 * side;
    let tank = (far_end, lane + 3);
    lay(b, &[port, (x, lane), gauge]);
    dot(b, gauge);
    lay(b, &[gauge, (near_end, lane)]);
    lay(b, &[gauge, (gauge.0, lane - 3)]);
    hidden(b, "HMANO", &format!("{n}M{}", k + 1), (gauge.0, lane - 3));
    let tag = format!("{n}Z{}", 5 + k);
    hidden(b, "HMANG", &tag, (hose, lane));
    set(b, &tag, RESISTANCE, LOAD);
    lay(b, &[(far_end, lane), tank]);
    hidden(b, "HTANQ", &format!("{n}T{}", 5 + k), tank);
}

fn source(b: &mut Bench, tag: &str, at: Point, lpm: f64) {
    hidden(b, "HUNIS", tag, at);
    set(b, tag, PUMP_FLOW, lpm);
}

/// As entradas espalham-se por baixo sem os tubos se cruzarem. Devolve onde fica cada ponta.
fn spread(b: &mut Bench, ports: &[Point]) -> Vec<Point> {
    let count = ports.len() as i32;
    let middle = (ports[0].0 + ports[ports.len() - 1].0) / 2 / 3 * 3;
    let ends = (0..).zip(ports).map(|(i, &(x, y))| {
        let at = middle + (2 * i - (count - 1)) * 9;
        let inner = i.min(count - 1 - i);
        let lane = y + 3 + 3 * inner;
        lay(b, &[(x, y), (x, lane), (at, lane), (at, y + 12)]);
        (at, y + 12)
    });
    ends.collect()
}

fn crossed(b: &mut Bench, n: usize, valve: &str, ways: &Crossed) {
    let count = ways.outlets.len();
    for (k, (way, _)) in ways.outlets.iter().enumerate() {
        // As do meio passam por cima das de fora.
        let up = if k == 0 || k == count - 1 { 6 } else { 21 };
        let port = b.port(valve, way);
        outlet(b, n, k, port, k > 1, up);
    }
    let ports: Vec<Point> = ways.inlets.iter().map(|i| b.port(valve, i.0)).collect();
    for ((k, at), (_, lpm)) in (1..).zip(spread(b, &ports)).zip(ways.inlets) {
        source(b, &format!("{n}P{k}"), at, *lpm);
    }
}

/// Uma coluna de 24 V por bobina, por baixo das válvulas.
fn coils(b: &mut Bench, case: &Case, n: usize, valve: &str, column: &mut i32) {
    let tags: Vec<String> = (1..=case.coils()).map(|k| format!("{n}Y{k}")).collect();
    for (k, coil) in tags.iter().enumerate() {
        let x = 27 + 21 * *column;
        *column += 1;
        b.native(3008, "+24V", (x, 156));
        b.native(SWITCH, &format!("{n}S{}", k + 1), (x, 162));
        b.native(SOLENOID, coil, (x, 180));
        b.native(3009, "0V", (x, 198));
        b.doc(0).items.last_mut().unwrap().orientation = 2;
        for (from, to) in [(156, 162), (174, 180), (192, 198)] {
            let id = b.doc(0).next_id();
            let wire = SchematicItem::new_wire(id, 4000, x, from, x, to);
            b.doc(0).items.push(wire);
        }
    }
    let tag = |k: usize| tags.get(k).map_or("", |t| t.as_str());
    links(b, valve, [tag(0), tag(1)]);
}

fn cell(b: &mut Bench, case: &Case, n: usize, at: Point, column: &mut i32) {
    let valve = format!("{n}V1");
    fluid(b, case.class, &valve, at);
    let top = if case.crossed().is_some() { 48 } else { 33 };
    // Os nomes compridos partem-se numa vírgula.
    let name = LibraryPart::Fluid(case.class.into()).name(AppLanguage::PtPt);
    let name = match name.rsplit_once(", ") {
        Some((first, rest)) if name.len() > 40 => format!("{first},\n{rest}"),
        _ => name,
    };
    let (from, to) = ((at.0 - 33, at.1 - top), (at.0 + 39, at.1 - top + 12));
    place_shape(b.doc(0), AppLanguage::PtPt, Shape::TextField, from, to);
    b.doc(0).items.last_mut().unwrap().trailing_str = name;
    if let Some(ways) = case.crossed() {
        crossed(b, n, &valve, ways);
    } else {
        let (outlets, feed, returns) = case.ways();
        for (k, way) in outlets.iter().enumerate() {
            let port = b.port(&valve, way);
            outlet(b, n, k, port, k == 1, 6);
        }
        let (x, y) = b.port(&valve, feed);
        lay(b, &[(x, y), (x, y + 12)]);
        source(b, &format!("{n}P1"), (x, y + 12), FLOW);
        for (k, way) in returns.iter().enumerate() {
            let (px, py) = b.port(&valve, way);
            let to = if px < x { px - 9 } else { px + 9 };
            lay(b, &[(px, py), (px, py + 3), (to, py + 3), (to, py + 6)]);
            hidden(b, "HTANQ", &format!("{n}T{}", 1 + k), (to, py + 6));
        }
    }
    if case.coils() > 0 {
        coils(b, case, n, &valve, column);
    }
}

/// O cilindro que carrega nos dois apalpadores, um em cada ponta do curso.
fn cylinder(b: &mut Bench, at: Point) {
    fluid(b, "HV42M", "12V1", at);
    let [feed, back, a, c] = ["P", "T", "A", "B"].map(|way| b.port("12V1", way));
    lay(b, &[feed, (feed.0, feed.1 + 12)]);
    source(b, "12P1", (feed.0, feed.1 + 12), FLOW);
    let to = back.0 + 9;
    let down = back.1 + 3;
    lay(b, &[back, (back.0, down), (to, down), (to, down + 3)]);
    hidden(b, "HTANQ", "12T1", (to, down + 3));
    fluid(b, "HCILD", "12A1", (a.0 - 12, a.1 - 9));
    let [head, rod] = ["A", "B"].map(|way| b.port("12A1", way));
    // Sem tocar no comando, a haste está recuada: o óleo entra por B.
    lay(b, &[a, (a.0, a.1 - 3), (head.0, a.1 - 3), head]);
    lay(b, &[c, (c.0, c.1 - 3), (rod.0, c.1 - 3), rod]);
    links(b, "12A1", ["1V1", "2V1"]);
}

fn proof_sheets() -> Vec<ProjectPage> {
    let mut pages = Vec::new();
    for (number, sheet) in (1..).zip(&SHEETS) {
        let mut b = Bench::new(1);
        let mut column = 0;
        let place = |i: i32| {
            let (dx, dy) = sheet.step;
            (42 + (i % 4) * dx, 45 + (i / 4) * dy)
        };
        for (i, case) in (0..).zip(sheet.cases) {
            cell(&mut b, case, i as usize + 1, place(i), &mut column);
        }
        if number == 1 {
            cylinder(&mut b, place(11));
        }
        let mut page = b.pages.remove(0);
        page.id = number;
        page.name = format!("Folha {number}");
        let block = &mut page.doc.title_block;
        block.title = format!("Direcionais de óleo: {}", sheet.title);
        block.subtitle = "FS152 a FS176".into();
        block.file_ref = String::new();
        pages.push(page);
    }
    pages
}

/// Grava a folha em `.provas/`, para a abrir no programa.
#[test]
#[ignore = "só a pedido: grava a folha de prova"]
fn escreve_a_folha_de_prova() {
    crate::ensaio::write_proof("direcionais de óleo", &proof_sheets());
}

/// O que os manómetros de uma válvula têm de mostrar, com o comando `moved` atuado ou em repouso.
fn check(b: &Bench, case: &Case, n: usize, moved: Option<usize>) {
    let what = format!("{} atuada {moved:?}", case.class);
    if let Some(ways) = case.crossed() {
        for (k, (way, lpm)) in (1..).zip(ways.outlets) {
            let expected = lpm[usize::from(moved.is_some())].powi(2) * LOAD;
            let read = b.oil_bar(&format!("{n}M{k}"), "1");
            near(&format!("{what}, via {way}"), read, expected, 0.5);
        }
        return;
    }
    let fed = moved.map_or(case.rest, |side| case.moved[side]);
    for (k, way) in (1..).zip(case.ways().0) {
        let expected = if fed.contains(way) { FED_BAR } else { 0.0 };
        let read = b.oil_bar(&format!("{n}M{k}"), "1");
        near(&format!("{what}, via {way}"), read, expected, 0.5);
    }
}

#[test]
fn a_folha_de_prova_muda_as_25_valvulas() {
    let mut classes = std::collections::HashSet::new();
    for (sheet, page) in SHEETS.iter().zip(proof_sheets()) {
        let mut b = Bench::of(vec![page]);
        let numbered = || (1..).zip(sheet.cases);
        // Uma alavanca de entalhes vai à esquerda, volta ao centro e vai à direita.
        let touches = |b: &mut Bench, tag: &str| {
            let (at, id) = b.id_of(tag);
            let on = b.pages[at].doc.sim.is_latched(id);
            b.switch(tag, !on);
            b.run(1);
        };
        for (turn, step) in [None, Some(0), None, Some(1), None].into_iter().enumerate() {
            for (n, case) in numbered() {
                let valve = format!("{n}V1");
                let sides = case.moved.len().max(1);
                let side = step.filter(|s| *s < sides);
                match case.class {
                    // O cilindro recuado toca no primeiro apalpador.
                    "HV22F" | "HV22A" => {}
                    c if c.starts_with("HM43") => {
                        (0..turn.min(1)).for_each(|_| touches(&mut b, &valve))
                    }
                    "HV32M" | "HV42M" | "HV42MI" => b.switch(&valve, side.is_some()),
                    _ => (0..case.coils())
                        .for_each(|k| b.switch(&format!("{n}S{}", k + 1), side == Some(k))),
                }
                classes.insert(case.class);
            }
            let out = sheet.cases[0].class == "HV22F" && step.is_some();
            if sheet.cases[0].class == "HV22F" {
                b.switch("12V1", out);
            }
            b.run_ms(4000);
            for (n, case) in numbered() {
                let side = step.filter(|s| *s < case.moved.len().max(1));
                match case.class {
                    "HV22F" => check(&b, case, n, (!out).then_some(0)),
                    "HV22A" => check(&b, case, n, out.then_some(0)),
                    _ => check(&b, case, n, side),
                }
            }
        }
    }
    // A configurável de quatro vias aparece com duas e com três posições.
    assert_eq!(classes.len(), 26);
}
