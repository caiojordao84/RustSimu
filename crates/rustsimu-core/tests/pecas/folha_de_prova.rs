//! As folhas de prova: cada peça com uma alavanca em cada entrada e um manómetro em cada saída, para
//! as experimentar no programa. Aqui, o bloqueio, o caudal e a pressão; em `folha_de_blocos.rs`, o
//! vácuo e os blocos de válvulas, e em `folha_de_atuadores.rs`, os atuadores e os medidores.

use crate::comum::bancada::{near, Bench, LAMP};
use crate::ensaio::{fluid, lay, set};
use rustsimu_core::editing::{place_shape, Shape};
use rustsimu_core::library::LibraryPart;
use rustsimu_core::model::{ProjectPage, SchematicItem};
use rustsimu_core::symbols::params::supply::PRESSURE;
use rustsimu_core::text::i18n::AppLanguage;
use End::{Button, Cup, Gauge, Lever, Nozzle, Out};

/// O que se liga a uma via. O tubo vai a direito até à altura `lane`, por ela até à coluna `x`, e
/// daí ao fim; as medidas são a partir da peça.
pub enum End {
    /// Uma alavanca e uma fonte com esta pressão (kPa).
    Lever(f64),
    /// Um botão, com 6 bar.
    Button,
    /// Um manómetro e um depósito de um litro, que com tudo ligado chegam a esta pressão.
    Out(f64),
    /// Uma ventosa com uma peça à frente e um manómetro.
    Cup,
    /// Só um manómetro, à altura `lane`.
    Gauge,
    /// Um bocal a soprar para a sala, à altura `lane`.
    Nozzle,
}

pub struct Way {
    pub port: &'static str,
    x: i32,
    lane: i32,
    pub end: End,
    /// Quanto a alavanca ou o botão fica abaixo da peça.
    hands: i32,
}

pub const fn way(port: &'static str, x: i32, lane: i32, end: End) -> Way {
    Way {
        port,
        x,
        lane,
        end,
        hands: 21,
    }
}

impl Way {
    /// Com a alavanca mais abaixo, para as peças mais altas.
    pub const fn below(self, hands: i32) -> Way {
        Way { hands, ..self }
    }
}

pub struct Case {
    pub class: &'static str,
    pub ways: &'static [Way],
}

pub const fn case(class: &'static str, ways: &'static [Way]) -> Case {
    Case { class, ways }
}

impl Case {
    /// A TAG da alavanca ou do botão de uma via. Nas que têm muitas, traz o nome dela.
    pub fn hand(&self, n: usize, port: &str) -> String {
        if matches!(self.class, "PG1" | "PG2" | "PSEQ") {
            return format!("{n}{port}");
        }
        let way = self.ways.iter().position(|w| w.port == port);
        format!("{n}S{}", way.expect("uma via da peça") + 1)
    }

    /// A TAG da peça: um atuador, um motor, um medidor ou uma válvula.
    pub fn part(&self, n: usize) -> String {
        let letter = match self.class {
            "PAR2" | "PAR3" => 'M',
            "152841" | "PMAND" | "PIND" | "PVAZ" | "PVAZD" => 'P',
            c if c.starts_with("PAL") || c.starts_with("PARO") || c.starts_with("PMUS") => 'A',
            _ => 'V',
        };
        format!("{n}{letter}1")
    }

    /// As que têm ligações compridas para um lado chegam-se para o outro.
    fn aside(&self) -> i32 {
        match self.class {
            "PCNT" => 12,
            "PVS4D" => -12,
            _ => 0,
        }
    }
}

/// Em linha, com a via 1 à esquerda e a 2 à direita.
const INLINE: &[Way] = &[way("1", -12, 0, Lever(600.0)), way("2", 18, 0, Out(600.0))];
const SPRING: &[Way] = &[way("1", -12, 0, Lever(600.0)), way("2", 18, 0, Out(500.0))];
/// Com a via 1 por baixo e a 2 por cima.
const UPRIGHT: &[Way] = &[way("1", 0, 15, Lever(600.0)), way("2", 0, -6, Out(400.0))];
/// Um compensador, com uma alavanca em cada pilotagem.
const COMPENSATOR: &[Way] = &[
    way("1", 0, 15, Lever(600.0)),
    way("2", 0, -6, Out(600.0)),
    way("3", -24, 6, Lever(500.0)),
    way("4", 24, 6, Lever(300.0)),
];
const COMPENSATOR_OPEN: &[Way] = &[
    way("1", 0, 15, Lever(600.0)),
    way("2", 0, -6, Out(600.0)),
    way("3", -24, 6, Lever(600.0)),
    way("4", 24, 6, Lever(100.0)),
];

const CASES: [Case; 31] = [
    case(
        "PVS1",
        &[
            way("1", -12, 0, Lever(600.0)),
            way("2", 24, 0, Lever(300.0)),
            way("3", 6, -6, Out(600.0)),
        ],
    ),
    case(
        "PVS3",
        &[
            way("1", -12, 0, Lever(600.0)),
            way("2", 24, 0, Lever(300.0)),
            way("3", 6, -6, Out(300.0)),
        ],
    ),
    case(
        "PVS2",
        &[way("1", -12, 0, Lever(600.0)), way("2", 6, -6, Out(600.0))],
    ),
    case("PRET", INLINE),
    case("PRETM", SPRING),
    case("PBOC", INLINE),
    case(
        "PRETA",
        &[
            way("1", -12, 0, Lever(600.0)),
            way("12", 12, 12, Lever(600.0)),
            way("2", 24, 0, Out(600.0)),
        ],
    ),
    case(
        "PRETAM",
        &[
            way("1", -12, 0, Lever(600.0)),
            way("12", 12, 12, Lever(600.0)),
            way("2", 24, 0, Out(600.0)),
        ],
    ),
    case(
        "PRETF",
        &[
            way("1", -12, 0, Lever(600.0)),
            way("10", 12, 12, Lever(100.0)),
            way("2", 24, 0, Out(270.0)),
        ],
    ),
    case(
        "PRETFM",
        &[
            way("1", -12, 0, Lever(600.0)),
            way("10", 12, 12, Lever(100.0)),
            way("2", 24, 0, Out(170.0)),
        ],
    ),
    case("PEST", INLINE),
    case("PORI", INLINE),
    case("PORV", INLINE),
    case("PVS4", INLINE),
    case(
        "PVS4D",
        &[
            way("1.1", -30, 0, Lever(600.0)),
            way("1.2", -9, 9, Lever(300.0)),
            way("2.1", 15, 0, Out(600.0)),
            way("2.2", 42, 9, Out(300.0)),
        ],
    ),
    case(
        "PCNT",
        &[
            way("1", 0, 15, Lever(600.0)),
            way("12", -42, 3, Button),
            way("10", -24, 6, Button),
            way("2", 0, -6, Out(600.0)),
        ],
    ),
    case(
        "PTNF",
        &[way("1", 0, 15, Lever(600.0)), way("2", 0, -6, Out(600.0))],
    ),
    case(
        "PTNA",
        &[
            way("1", 0, 15, Lever(600.0)),
            way("10", -24, 12, Lever(600.0)),
            way("2", 0, -6, Out(0.0)),
        ],
    ),
    case(
        "PANE",
        &[way("1", 0, 15, Lever(100.0)), way("2", 18, 12, Out(1.3))],
    ),
    case("PVR2F", UPRIGHT),
    case("PVR2", UPRIGHT),
    case("PVRM", UPRIGHT),
    case("PVR3F", UPRIGHT),
    case("PVP1", UPRIGHT),
    case("PCOF", COMPENSATOR),
    case("PCOFV", COMPENSATOR),
    case("PCOA", COMPENSATOR_OPEN),
    case("PCOAV", COMPENSATOR_OPEN),
    case("PSW1", &[way("1", 0, 15, Lever(600.0))]),
    case("PVCS", &[way("1", 0, 15, Lever(-60.0))]),
    case(
        "PEW",
        &[
            way("1", -12, 9, Lever(600.0)),
            way("2", 15, 9, Lever(200.0)),
        ],
    ),
];

/// Uma lâmpada no contacto 13–14 ou A1–A2 da peça.
fn lamp(b: &mut Bench, n: usize, [from, to]: [&str; 2]) {
    let (tag, bulb) = (format!("{n}V1"), format!("{n}H1"));
    let (a, z) = (b.port(&tag, from), b.port(&tag, to));
    let (x, y) = (z.0 + 12, z.1 - 15);
    b.native(3008, "+24V", (a.0 - 12, y));
    b.native(LAMP, &bulb, (x, y));
    b.native(3009, "0V", (x + 15, y + 6));
    for (from, lane, to) in [
        (a, a.1 - 3, (a.0 - 12, y)),
        ((z.0, z.1), z.1 - 3, (x, y + 12)),
        ((x, y), y - 3, (x + 15, y + 6)),
    ] {
        let points = [from, (from.0, lane), (to.0, lane), to];
        for p in points.windows(2).filter(|p| p[0] != p[1]) {
            let doc = b.doc(0);
            let id = doc.next_id();
            let wire = SchematicItem::new_wire(id, 4000, p[0].0, p[0].1, p[1].0, p[1].1);
            doc.items.push(wire);
        }
    }
}

pub fn cell(b: &mut Bench, case: &Case, n: usize, (x, y): (i32, i32)) {
    let part = case.part(n);
    let aside = case.aside();
    fluid(b, case.class, &part, (x, y));
    let name = LibraryPart::Fluid(case.class.into()).name(AppLanguage::PtPt);
    let up = if case.class == "PSEQ" { 60 } else { 42 };
    let (from, to) = ((x - 39 - aside, y - up), (x + 51 - aside, y - up + 9));
    place_shape(b.doc(0), AppLanguage::PtPt, Shape::TextField, from, to);
    b.doc(0).items.last_mut().unwrap().trailing_str = name;
    for (k, way) in (1..).zip(case.ways) {
        let port = b.port(&part, way.port);
        let (at, lane) = (x + way.x, y + way.lane);
        let to = |b: &mut Bench, end: (i32, i32)| {
            lay(b, &[port, (port.0, lane), (at, lane), end]);
        };
        let (class, kpa) = match way.end {
            Lever(kpa) => ("PVWM9", kpa),
            Button => ("PVWM1", 600.0),
            Gauge => {
                to(b, (at, lane));
                fluid(b, "152841", &format!("{n}P{k}"), (at, lane));
                b.doc(0).items.last_mut().unwrap().show_tag = 0;
                continue;
            }
            Nozzle => {
                to(b, (at, lane));
                fluid(b, "PBOC", &format!("{n}Z{k}"), (at, lane));
                continue;
            }
            Cup => {
                let level = y + way.lane;
                to(b, (at, level));
                lay(b, &[(at, level), (at + 18, level), (at + 18, level - 3)]);
                let id = b.doc(0).next_id();
                let dot = SchematicItem::new_junction(id, at, level);
                b.doc(0).items.push(dot);
                lay(b, &[(at, level), (at, level + 6)]);
                fluid(b, "PAV1S", &format!("{n}U{k}"), (at, level + 6));
                fluid(b, "152841", &format!("{n}P{k}"), (at + 18, level - 3));
                continue;
            }
            Out(_) => {
                let level = y - 9;
                to(b, (at, level));
                lay(b, &[(at, level), (at, level - 3)]);
                lay(b, &[(at, level), (at + 15, level), (at + 15, level - 3)]);
                let id = b.doc(0).next_id();
                let dot = SchematicItem::new_junction(id, at, level);
                b.doc(0).items.push(dot);
                fluid(b, "152841", &format!("{n}P{k}"), (at, level - 3));
                fluid(b, "ADEP1", &format!("{n}Z{k}"), (at + 15, level - 3));
                continue;
            }
        };
        let (hand, source) = (case.hand(n, way.port), format!("{n}Z{k}"));
        fluid(b, class, &hand, (at, y + way.hands));
        fluid(b, "PPE1", &source, (at, y + way.hands + 21));
        b.doc(0).items.last_mut().unwrap().show_tag = 0;
        set(b, &source, PRESSURE, kpa / 1000.0);
        to(b, (at, y + way.hands));
        lay(b, &[(at, y + way.hands + 9), (at, y + way.hands + 21)]);
    }
    match case.class {
        "PSW1" | "PVCS" => lamp(b, n, ["13", "14"]),
        "PEW" => lamp(b, n, ["A1", "A2"]),
        _ => {}
    }
}

/// Seis peças por folha.
fn proof_sheets() -> Vec<ProjectPage> {
    let mut pages = Vec::new();
    for (sheet, cases) in CASES.chunks(6).enumerate() {
        let mut b = Bench::new(1);
        for (i, case) in cases.iter().enumerate() {
            let (column, row) = (i as i32 % 3, i as i32 / 3);
            let at = (54 + 105 * column + case.aside(), 51 + 99 * row);
            cell(&mut b, case, 6 * sheet + i + 1, at);
        }
        let mut page = b.pages.remove(0);
        page.id = sheet + 1;
        page.name = format!("Folha {}", sheet + 1);
        let block = &mut page.doc.title_block;
        block.title = "Bloqueio, caudal e pressão".into();
        block.subtitle = "FS048 a FS078".into();
        block.file_ref = String::new();
        pages.push(page);
    }
    pages
}

/// Grava a folha em `.provas/`, para a abrir no programa.
#[test]
#[ignore = "só a pedido: grava a folha de prova"]
fn escreve_a_folha_de_prova() {
    crate::ensaio::write_proof("bloqueio, caudal e pressão", &proof_sheets());
}

#[test]
fn a_folha_de_prova_da_ar_as_31_pecas() {
    for (sheet, page) in proof_sheets().into_iter().enumerate() {
        let mut b = Bench::of(vec![page]);
        let cases = || (6 * sheet + 1..).zip(&CASES[6 * sheet..]).take(6);
        for (n, case) in cases() {
            for (k, way) in (1..).zip(case.ways) {
                if let Lever(_) = way.end {
                    b.switch(&format!("{n}S{k}"), true);
                }
            }
        }
        b.run_ms(1000);
        for (n, _) in cases().filter(|(_, c)| c.class == "PCNT") {
            for _ in 0..3 {
                b.press(&format!("{n}S2"));
                b.run_ms(500);
                b.release(&format!("{n}S2"));
                b.run_ms(500);
            }
        }
        b.run_ms(12_000);
        for (n, case) in cases() {
            for (k, way) in (1..).zip(case.ways) {
                if let Out(kpa) = way.end {
                    let what = format!("{}, via {}", case.class, way.port);
                    near(&what, b.kpa_in(&format!("{n}Z{k}")), kpa, 6.0);
                }
            }
            if matches!(case.class, "PSW1" | "PVCS" | "PEW") {
                assert!(b.active(&format!("{n}H1")), "{}", case.class);
            }
        }
    }
}
