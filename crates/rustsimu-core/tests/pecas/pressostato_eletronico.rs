//! O pressostato eletrónico de ar (RS7577): a parte elétrica de um pressostato de ar com a mesma
//! TAG. A pressão de comutação e a histerese são as da peça que mede.

use super::aparelhos::{wired, RESISTOR, SOURCE};
use super::ensaio::{self, end_of, fluid, lay, set, End, PART};
use super::folha_da_rede::{page, proof, Page};
use super::sensores::{gives, join, join_at, lay_wire, UNIT};
use crate::comum::bancada::Bench;
use rustsimu_core::editing::properties::Change;
use rustsimu_core::model::ProjectPage;
use rustsimu_core::project::checks::{inspect, Kind};
use rustsimu_core::symbols::config::DetectorWiringMode;
use rustsimu_core::symbols::params::flow::{HYSTERESIS, SWITCH_PRESSURE};
use rustsimu_core::symbols::params::supply::PRESSURE;

const SWITCH: i32 = 7577;
const LAMP: i32 = 9008;
/// O que os 24 V dão a 1 kΩ.
const ON: f64 = 24.0;

/// Um pressostato de ar ligado a uma fonte a `kpa`.
fn air(kpa: f64) -> Bench {
    ensaio::rig("PSW1", &[("1", End::Air(kpa))])
}

/// A parte elétrica, com 24 V e 1 kΩ entre a saída e o menos.
fn unit() -> Bench {
    wired(
        &[
            (SOURCE, "-G1", "24"),
            (SWITCH, UNIT, ""),
            (RESISTOR, "-RQ", "1 kΩ"),
        ],
        &[
            ("-G1:+", "-1V1:+"),
            ("-1V1:Q", "-RQ:R1"),
            ("-RQ:R2", "-1V1:-"),
            ("-1V1:-", "-G1:-"),
        ],
    )
}

fn at(kpa: f64) -> Bench {
    let mut b = unit();
    join(&mut b, air(kpa));
    b
}

fn lone(pages: &[ProjectPage]) -> Vec<String> {
    let all = inspect(Default::default(), pages).into_iter();
    all.filter(|f| f.kind == Kind::LoneSensor)
        .map(|f| f.detail)
        .collect()
}

/// A saída a subir e a descer, em cada ajuste da peça que mede.
#[test]
fn pressostato_eletronico_de_ar() {
    for (kpa, volts) in [(0.0, 0.0), (297.0, 0.0), (303.0, ON), (1000.0, ON)] {
        gives(&format!("{kpa} kPa"), &at(kpa), 0.0, &[("Q", volts)]);
    }
    for (mpa, kpa, volts) in [(2.0, 1990.0, 0.0), (2.0, 2010.0, ON), (-0.1, 0.0, ON)] {
        let mut b = at(kpa);
        set(&mut b, PART, SWITCH_PRESSURE, mpa);
        gives(
            &format!("{kpa} kPa, ajuste {mpa}"),
            &b,
            0.0,
            &[("Q", volts)],
        );
    }
    // Com 0,1 MPa de histerese só abre abaixo de 0,2.
    let mut b = at(0.0);
    set(&mut b, PART, HYSTERESIS, 0.1);
    for (kpa, on) in [(297.0, false), (303.0, true), (203.0, true), (197.0, false)] {
        set(&mut b, &end_of("1"), PRESSURE, kpa / 1000.0);
        b.run_ms(1000);
        assert_eq!(b.active(UNIT), on, "{kpa} kPa");
    }
}

/// Sem os dois polos, ou com eles trocados, a saída fica solta com qualquer pressão.
#[test]
fn sem_alimentacao_nao_ha_saida() {
    for cut in ["+", "-"] {
        let mut b = at(600.0);
        let at = b.port(UNIT, cut);
        (b.doc(0).items).retain(|i| !i.is_wire() || ((i.x1, i.y1) != at && (i.x2, i.y2) != at));
        gives(&format!("sem {cut}"), &b, 0.0, &[("Q", 0.0)]);
    }
    let mut b = at(600.0);
    set(&mut b, "-G1", "volts", 0.0);
    gives("fonte a zero", &b, 0.0, &[("Q", 0.0)]);
    // Os polos trocados: o mais da fonte no `-` da peça.
    let mut b = wired(
        &[
            (SOURCE, "-G1", "24"),
            (SWITCH, UNIT, ""),
            (RESISTOR, "-RQ", "1 kΩ"),
        ],
        &[
            ("-G1:-", "-1V1:+"),
            ("-1V1:Q", "-RQ:R1"),
            ("-RQ:R2", "-G1:+"),
            ("-1V1:-", "-G1:+"),
        ],
    );
    join(&mut b, air(600.0));
    gives("polos trocados", &b, 0.0, &[("Q", 0.0)]);
}

/// A carga entre `Q` e `-` na PNP e entre `+` e `Q` na NPN; em dois fios, a peça é o contacto em
/// série com ela.
#[test]
fn os_tres_tipos_de_saida() {
    for (kpa, on) in [(200.0, false), (400.0, true)] {
        for (mode, value) in [
            (DetectorWiringMode::Pnp, "PNP"),
            (DetectorWiringMode::Npn, "NPN"),
            (DetectorWiringMode::TwoWire, "2F"),
        ] {
            let mut b = with_lamp(mode);
            join(&mut b, air(kpa));
            assert_eq!(DetectorWiringMode::from_item(part(&mut b)).code(), value);
            for format in ensaio::FORMATS {
                let mut b = b.reopened(format);
                b.run_ms(1500);
                assert_eq!(b.active("-H1"), on, "{value}, {kpa} kPa, {format}");
            }
        }
    }
}

fn part(b: &mut Bench) -> &rustsimu_core::model::SchematicItem {
    let found = b.doc(0).items.iter().find(|i| i.tipo == SWITCH);
    found.unwrap()
}

/// O pressostato entre duas alimentações, com a lâmpada onde a saída `mode` a pede.
fn with_lamp(mode: DetectorWiringMode) -> Bench {
    let mut b = Bench::new(1);
    b.native(SWITCH, UNIT, (300, 600));
    b.native(LAMP, "-H1", (348, 600));
    b.native(3008, "-G1", (300, 570));
    b.native(3009, "-M1", (282, 624));
    b.change(UNIT, Change::Detector(mode as i32));
    let first = |b: &mut Bench, tag: &str| {
        let item = b.doc(0).items.iter().find(|i| i.tag == tag).unwrap();
        rustsimu_core::sim::graph::item_pin_points(item)[0]
    };
    let (plus, minus) = (first(&mut b, "-G1"), first(&mut b, "-M1"));
    let [p, m, q] = ["+", "-", "Q"].map(|pin| b.port(UNIT, pin));
    let [x1, x2] = ["X1", "X2"].map(|pin| b.port("-H1", pin));
    let below = minus.1 + 9;
    lay_wire(&mut b, &[plus, p]);
    match mode {
        // A lâmpada em série, entre a peça e o menos.
        DetectorWiringMode::TwoWire => {
            lay_wire(&mut b, &[m, (330, m.1), (330, x1.1), x1]);
            lay_wire(&mut b, &[x2, (x2.0, below), (minus.0, below), minus]);
        }
        DetectorWiringMode::Pnp => {
            lay_wire(&mut b, &[minus, (minus.0, below), (m.0, below), m]);
            lay_wire(&mut b, &[q, (330, q.1), (330, x1.1), x1]);
            lay_wire(&mut b, &[x2, (x2.0, x2.1 + 9), (m.0, x2.1 + 9)]);
        }
        DetectorWiringMode::Npn => {
            lay_wire(&mut b, &[minus, (minus.0, below), (m.0, below), m]);
            lay_wire(&mut b, &[p, (p.0, p.1 - 6), (x1.0, p.1 - 6), x1]);
            lay_wire(&mut b, &[q, (330, q.1), (330, x2.1), x2]);
        }
    }
    b
}

/// Só a peça com a mesma TAG o comuta, nesta folha ou noutra, e a verificação avisa da falta.
#[test]
fn a_tag_liga_as_duas_partes() {
    let b = at(600.0);
    assert_eq!(lone(&b.pages), [""; 0]);
    let mut other = at(600.0);
    let item = other.doc(0).items.iter_mut().find(|i| i.tag == PART);
    item.unwrap().tag = "7B7".into();
    gives("outra TAG", &other, 0.0, &[("Q", 0.0)]);
    let missing = "Nenhuma peça que mede tem esta TAG";
    assert_eq!(lone(&other.pages), [missing]);

    let mut two = Bench::new(2);
    join(&mut two, unit());
    assert_eq!(lone(&two.pages), [missing]);
    two.pages[1].doc = air(600.0).pages.remove(0).doc;
    assert_eq!(lone(&two.pages), [""; 0]);
    two.run_ms(1500);
    assert!(two.active(UNIT), "o ar está na outra folha");
}

/// O ar à esquerda e o circuito à direita, com o pressostato regulado para 3 bar.
fn sheet(mode: DetectorWiringMode, bar: f64) -> Bench {
    let mut b = Bench::new(1);
    join_at(&mut b, with_lamp(mode), (-120, -492));
    fluid(&mut b, "PSW1", PART, (78, 105));
    fluid(&mut b, "PPE1", "0Z1", (48, 141));
    set(&mut b, "0Z1", PRESSURE, bar / 10.0);
    let (from, to) = (b.port("0Z1", "1"), b.port(PART, "1"));
    lay(&mut b, &[from, (from.0, to.1 + 9), (to.0, to.1 + 9), to]);
    b
}

fn all() -> Vec<Page> {
    use DetectorWiringMode::{Npn, Pnp, TwoWire};
    let pages = [
        page("PNP · 4 bar: a lâmpada acende", sheet(Pnp, 4.0), &[]),
        page("PNP · 2 bar: a lâmpada fica apagada", sheet(Pnp, 2.0), &[]),
        page("NPN · 4 bar: a lâmpada acende", sheet(Npn, 4.0), &[]),
        page(
            "Dois fios · 4 bar: a lâmpada acende",
            sheet(TwoWire, 4.0),
            &[],
        ),
    ];
    // Um contacto segue a TAG dele em todas as folhas: cada uma tem os seus aparelhos.
    (1..)
        .zip(pages)
        .map(|(n, mut page)| {
            for item in &mut page.bench.doc(0).items {
                item.tag = item.tag.replace('1', &n.to_string());
            }
            page
        })
        .collect()
}

#[test]
fn cada_pagina_le_o_que_diz() {
    let mut b = Bench::of(proof("", "", all()));
    b.run_ms(1500);
    for (tag, on) in ["-H1", "-H2", "-H3", "-H4"]
        .into_iter()
        .zip([true, false, true, true])
    {
        assert_eq!(b.active(tag), on, "{tag}");
    }
}

/// Abre-se no programa sem nada por ligar.
#[test]
fn a_verificacao_nao_encontra_nada() {
    let found = inspect(Default::default(), &proof("", "", all()));
    assert!(found.is_empty(), "{found:?}");
}

#[test]
#[ignore = "só a pedido: grava a folha de prova"]
fn escreve_a_folha_do_pressostato() {
    let file = "Prova pressostato eletrónico de ar.toml";
    let pages = proof("Pressostato eletrónico de ar", file, all());
    ensaio::write_proof("pressostato eletrónico de ar", &pages);
}
