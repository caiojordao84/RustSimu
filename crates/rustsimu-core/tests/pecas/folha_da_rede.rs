//! A folha de prova da rede com valores: em cada página, o que se deve ler com a simulação a correr.

use super::ensaio::{write_proof, FORMATS};
use super::fontes::{converter, plug, reference};
use crate::comum::bancada::{Bench, LAMP};
use rustsimu_core::editing::properties::Change;
use rustsimu_core::editing::{place_shape, Shape};
use rustsimu_core::model::{ProjectPage, SchematicItem};
use rustsimu_core::sim::commands::readings;
use rustsimu_core::symbols::find_symbol_ref;
use rustsimu_core::text::i18n::AppLanguage;

const SOURCE: i32 = 3021;
const RESISTOR: i32 = 1050;
const COIL: i32 = 9000;
/// As duas linhas de alimentação, em cima e em baixo.
const TOP: i32 = 54;
const BOTTOM: i32 = 150;

/// Uma peça, a coluna e a altura dela, e até onde vai o fio de cada borne.
pub(super) struct Part {
    tipo: i32,
    tag: &'static str,
    value: &'static str,
    at: (i32, i32),
    ends: &'static [i32],
    upside_down: bool,
}

impl Part {
    /// De cabeça para baixo: o primeiro borne fica em `at`, com a peça por cima.
    pub(super) const fn upside_down(self) -> Self {
        Self {
            upside_down: true,
            ..self
        }
    }
}

pub(super) const fn part(
    tipo: i32,
    tag: &'static str,
    value: &'static str,
    at: (i32, i32),
    ends: &'static [i32],
) -> Part {
    Part {
        tipo,
        tag,
        value,
        at,
        ends,
        upside_down: false,
    }
}

/// Monta as peças entre linhas horizontais `(y, x inicial, x final)`.
pub(super) fn ladder(parts: &[Part], lines: &[(i32, i32, i32)]) -> Bench {
    let mut b = Bench::new(1);
    let mut wires: Vec<[i32; 4]> = lines.iter().map(|&(y, a, z)| [a, y, z, y]).collect();
    for p in parts {
        let id = b.native(p.tipo, p.tag, p.at);
        let item = b.doc(0).items.iter_mut().find(|i| i.id == id).unwrap();
        if p.tipo == SOURCE {
            item.params.insert("volts".into(), p.value.into());
        } else {
            item.value = p.value.into();
        }
        if p.upside_down {
            item.orientation = 2;
        }
        let pins = find_symbol_ref(p.tipo).unwrap().world_pins(item);
        for (pin, &end) in pins.iter().zip(p.ends) {
            let (x, y) = pin.2;
            if y != end {
                wires.push([x, y, x, end]);
            }
        }
    }
    let doc = b.doc(0);
    for [x1, y1, x2, y2] in wires {
        let id = doc.next_id();
        doc.items
            .push(SchematicItem::new_wire(id, 4000, x1, y1, x2, y2));
    }
    b
}

/// Uma página: o nome, o circuito, e o que se lê em cada peça.
pub(super) struct Page {
    pub(super) name: &'static str,
    pub(super) bench: Bench,
    /// Os passos ao fim dos quais se lê.
    ticks: usize,
    pub(super) shown: &'static [(&'static str, &'static str)],
}

pub(super) fn page(
    name: &'static str,
    bench: Bench,
    shown: &'static [(&'static str, &'static str)],
) -> Page {
    Page {
        name,
        bench,
        ticks: 3,
        shown,
    }
}

impl Page {
    /// O que se lê só ao fim destes passos.
    pub(super) fn after(self, ticks: usize) -> Self {
        Self { ticks, ..self }
    }
}

pub(super) const BOTH: &[i32] = &[TOP, BOTTOM];

fn sources() -> Vec<Page> {
    let mut opened = reference(3023, 3024);
    opened.change("-G1", Change::Param("enabled", "0".into()));
    vec![
        page(
            "FS259 · uma fonte de 12 V e duas cargas",
            ladder(
                &[
                    part(SOURCE, "-G1", "12", (72, 90), BOTH),
                    part(LAMP, "-H1", "", (132, 90), BOTH),
                    part(RESISTOR, "-R1", "48 Ω", (192, 90), BOTH),
                ],
                &[(TOP, 72, 192), (BOTTOM, 78, 192)],
            ),
            &[
                ("-G1", "12.00 V · 375 mA"),
                ("-H1", "acesa · 12 V · 125 mA · 1.5 W"),
                ("-R1", "12 V · 250 mA · 3 W"),
            ],
        ),
        page(
            "FS259 · duas fontes de 12 V em série",
            ladder(
                &[
                    part(SOURCE, "-G1", "12", (72, 69), &[TOP, 96]),
                    part(SOURCE, "-G2", "12", (72, 111), BOTH_BELOW),
                    part(LAMP, "-H1", "", (132, 90), BOTH),
                ],
                &[(TOP, 72, 132), (96, 72, 78), (BOTTOM, 78, 132)],
            ),
            &[("-H1", "acesa · 24 V · 250 mA · 6 W")],
        ),
        page(
            "FS259 · 5 V e 12 V no mesmo ponto",
            ladder(
                &[
                    part(SOURCE, "-G1", "5", (72, 90), BOTH),
                    part(SOURCE, "-G2", "12", (132, 90), BOTH),
                    part(LAMP, "-H1", "", (192, 90), BOTH),
                ],
                &[(TOP, 72, 192), (BOTTOM, 78, 192)],
            ),
            &[
                ("-G1", "Tensões diferentes no mesmo ponto: -G2"),
                ("-G2", "Tensões diferentes no mesmo ponto: -G1"),
                ("-H1", "apagada"),
            ],
        ),
        page(
            "FS260 · entre 24 V e 5 V há 19 V",
            reference(3034, 3022),
            &[("-H1", "acesa · 19 V · 197.9 mA · 3.76 W")],
        ),
        page(
            "FS261 · ligado como potencial de 12 V",
            reference(3023, 3024),
            &[("-H1", "acesa · 12 V · 125 mA · 1.5 W")],
        ),
        page(
            "FS261 · desligado nas propriedades",
            opened,
            &[("-H1", "apagada")],
        ),
    ]
}

/// A segunda fonte de uma série: a linha do meio está acima dela.
const BOTH_BELOW: &[i32] = &[96, BOTTOM];

fn converters() -> Vec<Page> {
    let mut poor = converter(true);
    poor.change("-G1", Change::Param("efficiency", "0.5".into()));
    let mut weak = converter(false);
    weak.change("-V1", Change::Param("volts", "0.5".into()));
    let socket = |ohms: &str| {
        let mut b = plug();
        b.change("-X1", Change::Fault("changed", true));
        b.change("-X1", Change::Param("fault_ohms", ohms.into()));
        b
    };
    vec![
        page(
            "FS265 · fonte CA/CC com rendimento de 0,9",
            converter(true),
            &[(
                "-G1",
                "12.00 V · 125 mA · entrada: 230 V · 7.246 mA · 1.667 W",
            )],
        ),
        page(
            "FS265 · a mesma, com rendimento de 0,5",
            poor,
            &[("-G1", "12.00 V · 125 mA · entrada: 230 V · 13.04 mA · 3 W")],
        ),
        page(
            "FS271 · 10 kΩ em cada condutor",
            socket("10000"),
            &[("-H1", "acesa · 70.37 V · 7.981 mA · 561.7 mW")],
        ),
        page(
            "FS271 · 100 MΩ em cada condutor",
            socket("100000000"),
            &[("-H1", "apagada · 10.14 mV · 1.15 µA · 11.66 nW")],
        ),
        page(
            "FS273 · de 24 V para 5 V",
            converter(false),
            &[(
                "-G1",
                "5.00 V · 52.08 mA · entrada: 24 V · 10.85 mA · 260.4 mW",
            )],
        ),
        page(
            "FS273 · com 0,5 V à entrada não arranca",
            weak,
            &[("-H1", "apagada")],
        ),
    ]
}

fn loads() -> Vec<Page> {
    let series = |ohms: &'static str| {
        ladder(
            &[
                part(SOURCE, "-G1", "24", (72, 90), BOTH),
                part(RESISTOR, "-R1", ohms, (132, 66), &[TOP, 102]),
                part(LAMP, "-H1", "", (132, 108), &[102, BOTTOM]),
            ],
            &[(TOP, 72, 132), (BOTTOM, 78, 132)],
        )
    };
    let mut open = series("96 Ω");
    open.change("-R1", Change::Fault("open", true));
    vec![
        page(
            "FS275 · a corrente divide-se por dois ramos",
            ladder(
                &[
                    part(SOURCE, "-G1", "12", (72, 90), BOTH),
                    part(RESISTOR, "-R1", "1 kΩ", (132, 66), &[TOP, 102]),
                    part(RESISTOR, "-R2", "2 kΩ", (132, 108), &[102, BOTTOM]),
                    part(RESISTOR, "-R3", "2 kΩ", (192, 108), &[102, BOTTOM]),
                ],
                &[(TOP, 72, 132), (102, 132, 192), (BOTTOM, 78, 192)],
            ),
            &[
                ("-R1", "6 V · 6 mA · 36 mW"),
                ("-R2", "6 V · 3 mA · 18 mW"),
                ("-R3", "6 V · 3 mA · 18 mW"),
            ],
        ),
        page(
            "FS275 · 96 Ω em série com a lâmpada",
            series("96 Ω"),
            &[("-H1", "acesa · 12 V · 125 mA · 1.5 W")],
        ),
        page(
            "FS275 · 1 MΩ em série com a lâmpada",
            series("1 MΩ"),
            &[
                ("-R1", "24 V · 24 µA · 575.9 µW"),
                ("-H1", "apagada · 2.304 mV · 24 µA · 55.29 nW"),
            ],
        ),
        page(
            "FS275 · resistência interrompida",
            open,
            &[("-H1", "apagada")],
        ),
        page(
            "Uma lâmpada e uma bobina a 10 V",
            ladder(
                &[
                    part(SOURCE, "-G1", "10", (72, 90), BOTH),
                    part(LAMP, "-H1", "24 V", (132, 90), BOTH),
                    part(COIL, "-K1", "24 V", (192, 90), BOTH),
                ],
                &[(TOP, 72, 192), (BOTTOM, 78, 192)],
            ),
            &[
                ("-H1", "acesa · 10 V · 104.2 mA · 1.042 W"),
                ("-K1", "desligado · 10 V · 52.08 mA · 520.8 mW"),
            ],
        ),
    ]
}

fn all() -> Vec<Page> {
    let mut all = sources();
    all.extend(converters());
    all.extend(loads());
    all
}

/// Cada página lê o que diz, depois de guardada em cada formato.
pub(super) fn check(pages: Vec<Page>) {
    for page in pages {
        for format in FORMATS {
            let mut b = page.bench.reopened(format);
            b.run(page.ticks);
            let read = readings(AppLanguage::PtPt, &b.pages[0].doc, 100);
            for (tag, expected) in page.shown {
                let value = read
                    .iter()
                    .find(|r| r.tag == *tag)
                    .map(|r| r.value.as_str());
                assert_eq!(value, Some(*expected), "{} {format} {tag}", page.name);
            }
        }
    }
}

#[test]
fn cada_pagina_le_o_que_diz() {
    check(all());
}

/// Uma folha por circuito, com o que se deve ler escrito em cima.
pub(super) fn proof(title: &str, file: &str, all: Vec<Page>) -> Vec<ProjectPage> {
    let mut pages = Vec::new();
    for (n, mut page) in all.into_iter().enumerate() {
        let mut doc = page.bench.pages.remove(0).doc;
        let block = &mut doc.title_block;
        block.title = title.into();
        block.subtitle = page.name.into();
        block.file_ref = file.into();
        block.drawn_date.clear();
        block.checked_date.clear();
        block.checked_by.clear();
        let shown = page
            .shown
            .iter()
            .map(|(tag, text)| format!("{tag}: {text}"));
        let texts = std::iter::once(page.name.to_string()).chain(shown);
        for (row, text) in texts.enumerate() {
            let y = 9 + 9 * row as i32;
            place_shape(
                &mut doc,
                AppLanguage::Pt,
                Shape::TextField,
                (30, y),
                (300, y + 9),
            );
            doc.items.last_mut().unwrap().trailing_str = text;
        }
        pages.push(ProjectPage::new(n + 1, page.name, doc));
    }
    rustsimu_core::model::title_block::stamp(&mut pages, Some(file));
    pages
}

#[test]
#[ignore = "só a pedido: grava a folha de prova"]
fn escreve_a_folha_da_rede() {
    let file = "Prova rede com valores.toml";
    write_proof("rede com valores", &proof("Rede com valores", file, all()));
}
