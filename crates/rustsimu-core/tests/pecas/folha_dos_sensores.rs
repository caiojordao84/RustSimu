//! A folha de prova dos sensores de medida (FS117, FS118, FS121 a FS124, FS254, FS255, FS258 e
//! FS428 a FS438): em cada folha, a peça que mede, a parte elétrica dela e uma carga em cada saída.

use super::aparelhos::choose;
use super::ensaio::{fluid, lay, set, write_proof};
use super::folha_da_rede::{check, page, proof, Page};
use super::sensores::{converter, join_at, unit};
use crate::comum::bancada::Bench;
use rustsimu_core::editing::properties::Change;
use rustsimu_core::sim::commands::readings;
use rustsimu_core::symbols::params::air::{NOMINAL_FLOW, PISTON_POSITION};
use rustsimu_core::symbols::params::oil_supply::{MAX_PRESSURE, PUMP_FLOW};
use rustsimu_core::symbols::params::sensors as p;
use rustsimu_core::symbols::params::supply::PRESSURE;
use rustsimu_core::text::i18n::AppLanguage;

const BODY: &str = "1B1";
const SIGNAL_LAMP: i32 = 9008;

/// A parte elétrica à direita da folha, com lâmpadas nas saídas de comutação.
fn on_the_right(mut b: Bench) -> Bench {
    for item in &mut b.doc(0).items {
        let Some(n) = item.tag.strip_prefix("-RQ") else {
            continue;
        };
        item.tag = format!("-H{}", if n.is_empty() { "1" } else { n });
        item.tipo = SIGNAL_LAMP;
        item.value.clear();
        item.pins = Default::default();
        (item.pins[0], item.pins[1]) = ("X1".into(), "X2".into());
    }
    if let Some(item) = b.doc(0).items.iter_mut().find(|i| i.tag == "-1V1") {
        item.tag = format!("-{BODY}");
    }
    b.doc(0)
        .items
        .retain(|i| !i.is_wire() || (i.x1, i.y1) != (i.x2, i.y2));
    let mut out = Bench::new(1);
    join_at(&mut out, b, (-110, -492));
    out
}

fn electric(tipo: i32, outputs: &[&str]) -> Bench {
    on_the_right(unit(tipo, outputs))
}

/// A fonte de ar na via `port`, por baixo e à esquerda da peça.
fn air(b: &mut Bench, port: &str, tag: &str, (x, y): (i32, i32), bar: f64) {
    fluid(b, "PPE1", tag, (x, y));
    set(b, tag, PRESSURE, bar / 10.0);
    let (from, to) = (b.port(tag, "1"), b.port(BODY, port));
    lay(b, &[from, (from.0, to.1 + 9), (to.0, to.1 + 9), to]);
}

/// Um sensor de pressão de ar com a fonte dele.
fn pressure(class: &str, tipo: i32, outputs: &[&str], bar: f64) -> Bench {
    let mut b = electric(tipo, outputs);
    fluid(&mut b, class, BODY, (60, 100));
    air(&mut b, "1", "0Z1", (45, 130), bar);
    b
}

/// Um medidor de vazão de ar, com um bocal à saída para a sala.
fn flow(class: &str, tipo: i32, outputs: &[&str]) -> Bench {
    let mut b = electric(tipo, outputs);
    fluid(&mut b, class, BODY, (60, 105));
    let (one, two) = (b.port(BODY, "1"), b.port(BODY, "2"));
    fluid(&mut b, "PPE1", "0Z1", (one.0 - 12, 135));
    let from = b.port("0Z1", "1");
    lay(&mut b, &[from, (from.0, one.1), one]);
    fluid(&mut b, "PBOC", "1R1", (two.0 + 12, two.1));
    let to = b.port("1R1", "1");
    lay(&mut b, &[two, to]);
    b
}

/// Uma peça de óleo com a bomba dela, e o reservatório na via 2 se a tiver.
fn oil(class: &str, tipo: i32, outputs: &[&str], (lpm, bar): (f64, f64)) -> Bench {
    let mut b = electric(tipo, outputs);
    fluid(&mut b, class, BODY, (69, 105));
    let one = b.port(BODY, "1");
    fluid(&mut b, "HUNIS", "0P1", (one.0 - 21, 135));
    set(&mut b, "0P1", PUMP_FLOW, lpm);
    set(&mut b, "0P1", MAX_PRESSURE, bar / 10.0);
    let from = b.port("0P1", "P");
    lay(
        &mut b,
        &[from, (from.0, one.1 + 9), (one.0, one.1 + 9), one],
    );
    if class == "HVAZA" {
        let two = b.port(BODY, "2");
        fluid(&mut b, "HTANQ", "0Z1", (two.0 + 12, two.1 + 15));
        let to = b.port("0Z1", "T");
        lay(&mut b, &[two, (to.0, two.1), to]);
    }
    b
}

/// Um cilindro parado a 60 % do curso, com uma alavanca para avançar e outra para recuar.
fn position(tipo: i32, outputs: &[&str]) -> Bench {
    let mut b = electric(tipo, outputs);
    fluid(&mut b, "PAL2", BODY, (45, 84));
    for (port, x) in [("1", 39), ("2", 78)] {
        let (hand, source) = (format!("1S{port}"), format!("0Z{port}"));
        fluid(&mut b, "PVWM9", &hand, (x, 114));
        fluid(&mut b, "PPE1", &source, (x, 138));
        let (from, to) = (b.port(BODY, port), b.port(&hand, "2"));
        lay(
            &mut b,
            &[from, (from.0, from.1 + 9), (to.0, from.1 + 9), to],
        );
        let (from, to) = (b.port(&hand, "1"), b.port(&source, "1"));
        lay(&mut b, &[from, to]);
    }
    set(&mut b, BODY, "stroke", 100.0);
    set(&mut b, BODY, PISTON_POSITION, 60.0);
    b
}

fn all() -> Vec<Page> {
    let mut two = pressure("PSWD", 1130, &["Q1", "Q2"], 5.0);
    air(&mut two, "2", "0Z2", (84, 130), 2.0);
    let mut limits = oil("HPRESE", 1127, &["U", "Q1", "Q2"], (5.0, 40.0));
    set(&mut limits, BODY, p::FIRST[1], 50.0);
    let mut volume = flow("PVAZS", 1132, &["U", "Q1", "Q2"]);
    set(&mut volume, BODY, NOMINAL_FLOW, 30.0);
    set(&mut volume, BODY, p::FIRST_VOLUME[1], 5.0);
    volume.change(BODY, Change::Param(p::BY_VOLUME[1], "1".into()));
    let mut window = pressure("PSWA", 1131, &["U", "Q"], 6.0);
    choose(&mut window, BODY, p::SWITCHING[0], p::WINDOW);
    let pages = vec![
        page(
            "FS117 e FS429 · 6 bar numa escala de 0 a 10 bar",
            pressure("PSAN", 1125, &["U"], 6.0),
            &[("1B1", "6 bar"), ("-1B1", "6 V")],
        ),
        page(
            "FS118 e FS429 · o mesmo, com o ponteiro",
            pressure("PSANI", 1125, &["U"], 2.5),
            &[("1B1", "2.5 bar"), ("-1B1", "2.5 V")],
        ),
        page(
            "FS254 e FS430 · 40 bar de óleo numa escala até 100 bar",
            oil("HSAN", 1126, &["U"], (5.0, 40.0)),
            &[("1B1", "40 bar"), ("-1B1", "4 V")],
        ),
        page(
            "FS255 e FS431 · 40 bar de óleo, com limites de 30 e de 50 bar",
            limits,
            &[("-1B1", "4 V · Q1: ligado · Q2: desligado")],
        ),
        page(
            "FS121 e FS432 · vazão de ar por um bocal",
            flow("PVAZA", 1128, &["U"]),
            &[],
        ),
        page(
            "FS258 e FS433 · 4 l/min de óleo numa escala até 10",
            oil("HVAZA", 1129, &["U"], (4.0, 60.0)),
            &[("1B1", "4 l/min"), ("-1B1", "4 V")],
        ),
        page(
            "FS122 e FS434 · 5 bar na via 1 e 2 bar na via 2, limites de 3 bar",
            two,
            &[
                ("1B1", "5 bar · 2 bar"),
                ("-1B1", "Q1: ligado · Q2: desligado"),
            ],
        ),
        page(
            "FS123 e FS435 · a saída Q liga entre 3 e 10 bar",
            window,
            &[("1B1", "6 bar"), ("-1B1", "6 V · Q: ligado")],
        ),
        page(
            "FS124 e FS436 · Q1 pela vazão, Q2 ao fim de 5 litros",
            volume,
            &[],
        ),
        page(
            "FS428 · cilindro a 60 % do curso",
            position(1124, &["U"]),
            &[("-1B1", "6 V")],
        ),
        page(
            "FS437 · o mesmo cilindro: 2 a 10 V e 4 a 20 mA",
            position(1133, &["U", "I"]),
            &[("-1B1", "6.8 V · 13.6 mA")],
        ),
        page(
            "FS438 · 5 V na entrada, limite de 1 V",
            on_the_right(converter(5.0, None)),
            &[("-1B1", "Q1: ligado · Q2: ligado")],
        ),
    ];
    // Cada folha é uma função: a TAG repete-se e cada sensor lê a peça da folha dele.
    (1..)
        .zip(pages)
        .map(|(n, mut page)| {
            page.bench.doc(0).title_block.function = format!("S{n:02}");
            page.after(30)
        })
        .collect()
}

#[test]
fn cada_pagina_le_o_que_diz() {
    check(all());
}

/// O projeto inteiro, como se abre no programa: nada por ligar e nenhum sensor sem leitura.
#[test]
fn a_verificacao_nao_encontra_nada() {
    let pages = proof("Sensores de medida", "", all());
    let found = rustsimu_core::project::checks::inspect(Default::default(), &pages);
    assert!(found.is_empty(), "{found:?}");
}

/// As doze folhas a correr juntas: cada carga recebe a tensão do sensor da folha dela.
#[test]
fn as_folhas_juntas_leem_o_mesmo() {
    let all = all();
    let expected: Vec<_> = all.iter().map(|page| page.shown).collect();
    let mut b = Bench::of(proof("Sensores de medida", "", all));
    b.run(30);
    for (page, shown) in b.pages.iter().zip(expected) {
        let read = readings(AppLanguage::PtPt, &page.doc, 100);
        for (tag, text) in shown {
            let found = read.iter().find(|r| r.tag == *tag);
            let found = found.map(|r| r.value.as_str());
            assert_eq!(found, Some(*text), "{} {tag}", page.name);
        }
    }
}

#[test]
#[ignore = "só a pedido: grava a folha de prova"]
fn escreve_a_folha_dos_sensores() {
    let file = "Prova sensores de medida.toml";
    let pages = proof("Sensores de medida", file, all());
    write_proof("sensores de medida", &pages);
}
