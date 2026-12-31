//! À volta dos proporcionais: a ligação pela TAG entre o amplificador e a válvula, o que a verificação
//! do projeto diz, o que se lê, as alavancas com a simulação a correr e o que vem de um `.ct`.

use super::circuito_oleo::{self as oil, End};
use super::controle::{potential, rig, CARD};
use super::ensaio::{regulate, set, FORMATS, PART};
use super::fontes_do_ct::Sheet;
use super::proporcionais::{amplifier, spool, AMPLIFIER, ASKED};
use super::proporcionais_oleo::levers;
use crate::comum::bancada::{near, Bench};
use rustsimu_core::editing::properties::Change;
use rustsimu_core::model::SchematicItem;
use rustsimu_core::project::checks::{inspect, Kind};
use rustsimu_core::sim::commands::{is_drive_part, readings, DriveView};
use rustsimu_core::sim::fluids::live_reading_in;
use rustsimu_core::symbols::params::number;
use rustsimu_core::symbols::pneu::classe::fluidsim_class_of;
use rustsimu_core::text::i18n::AppLanguage::PtPt as PT;
use End::{Hose, Pump, Tank};

const FOUR: &[(&str, End)] = &[
    ("P", Pump(10.0, 200.0)),
    ("T", Tank),
    ("A", Hose(0.5)),
    ("B", Hose(0.5)),
];

fn item<'a>(b: &'a Bench, tag: &str) -> &'a SchematicItem {
    let (sheet, id) = b.id_of(tag);
    let items = &b.pages[sheet].doc.items;
    items.iter().find(|i| i.id == id).unwrap()
}

fn told(b: &Bench, tag: &str) -> String {
    let (sheet, _) = b.id_of(tag);
    let doc = &b.pages[sheet].doc;
    live_reading_in(PT, item(b, tag), &doc.sim).unwrap_or_default()
}

fn said(b: &Bench, tag: &str) -> String {
    let all = readings(PT, &b.pages[0].doc, 100);
    all.into_iter().find(|r| r.tag == tag).expect(tag).value
}

fn idle(b: &Bench) -> Vec<String> {
    let all = inspect(PT, &b.pages).into_iter();
    all.filter(|f| f.kind == Kind::IdleSolenoid)
        .map(|f| f.detail)
        .collect()
}

fn links(b: &mut Bench, to: [&str; 2]) {
    let (sheet, id) = b.id_of(PART);
    let items = &mut b.doc(sheet).items;
    let item = items.iter_mut().find(|i| i.id == id).unwrap();
    item.set_fluid_links(to[0], to[1]);
}

/// O carretel, em cada formato, com o que está na folha.
#[track_caller]
fn goes(what: &str, b: &Bench, percent: f64) {
    for format in FORMATS {
        let mut b = b.reopened(format);
        b.run_ms(1000);
        near(&format!("{what} ({format})"), spool(&b, PART), percent, 0.2);
    }
}

/// `1Y1` comanda `1V1`; e uma TAG escolhida manda mais do que a que se deduz.
#[test]
fn a_tag_liga_o_amplificador_a_valvula() {
    let mut b = oil::rig("HPR43S", FOUR);
    amplifier(&mut b, 1158, AMPLIFIER, 5.0, (300, 700));
    goes("pela TAG", &b, 50.0);
    assert_eq!(idle(&b), [""; 0]);
    b.change(AMPLIFIER, Change::Tag("7Y3".into()));
    goes("sem par", &b, 0.0);
    assert_eq!(idle(&b), ["Nenhum amplificador com a TAG 1Y1"]);
    links(&mut b, ["7Y3", ""]);
    goes("escolhido", &b, 50.0);
    assert_eq!(idle(&b), [""; 0]);
    // Com o traço à frente é a mesma TAG.
    b.change("7Y3", Change::Tag("-7Y3".into()));
    goes("com traço", &b, 50.0);
}

/// Um de dois canais, ou um para cada solenoide.
#[test]
fn dois_solenoides() {
    let one_each = |left: f64, right: f64| {
        let mut b = oil::rig("HPR43F", FOUR);
        amplifier(&mut b, 1159, "1Y1A", left, (300, 700));
        amplifier(&mut b, 1159, "1Y1B", right, (300, 900));
        b
    };
    goes("só o da esquerda", &one_each(8.0, 0.0), 80.0);
    goes("só o da direita", &one_each(0.0, 8.0), -80.0);
    // Os dois ao mesmo tempo: conta a diferença das forças.
    goes("os dois", &one_each(8.0, 3.0), 50.0);
    assert_eq!(idle(&one_each(8.0, 3.0)), [""; 0]);
    let mut b = oil::rig("HPR43F", FOUR);
    amplifier(&mut b, 1159, "1Y1A", 5.0, (300, 700));
    assert_eq!(idle(&b), ["Nenhum amplificador com a TAG 1Y1B"]);
    let mut b = oil::rig("HPR43F", FOUR);
    amplifier(&mut b, 1160, AMPLIFIER, -5.0, (300, 700));
    goes("um de dois canais", &b, -50.0);
    assert_eq!(idle(&b), [""; 0]);
}

/// O que comanda e o que é comandado em folhas diferentes.
#[test]
fn entre_folhas() {
    let mut b = oil::rig("HPR43S", FOUR);
    let mut other = Bench::new(1);
    amplifier(&mut other, 1158, AMPLIFIER, -5.0, (300, 700));
    let mut page = other.pages.remove(0);
    page.id = 2;
    page.name = "Folha 2".into();
    b.pages.push(page);
    goes("noutra folha", &b, -50.0);
    assert_eq!(idle(&b), [""; 0]);
}

/// Uma que compara a posição quer o amplificador que a mede, e as outras não.
#[test]
fn o_amplificador_errado() {
    for (class, tipo) in [
        ("HPR43S", 1159),
        ("HPR43S", 1160),
        ("HPR43F", 1158),
        ("HPRE", 1158),
    ] {
        let ends = if class == "HPRE" {
            &[("A", Pump(10.0, 200.0)), ("B", Tank)][..]
        } else {
            FOUR
        };
        let mut b = oil::rig(class, ends);
        amplifier(&mut b, tipo, AMPLIFIER, 5.0, (300, 700));
        let expected = "O amplificador 1Y1 não serve para esta válvula";
        assert_eq!(idle(&b), [expected], "{class} com {tipo}");
        goes(&format!("{class} com {tipo}"), &b, 0.0);
    }
}

/// Montadas como deve ser, nenhuma dá avisos; uma entrada esquecida diz-se.
#[test]
fn a_verificacao_nao_encontra_nada() {
    let clean = |what: &str, b: &Bench| {
        let found: Vec<_> = inspect(PT, &b.pages)
            .into_iter()
            .map(|f| (f.kind, f.detail))
            .collect();
        assert_eq!(found, [], "{what}");
    };
    let cards = rig(1156, &CARD, &[]);
    clean("cartão por tempo", &cards);
    let mut b = rig(1156, &CARD, &["I1", "I2", "I3"]);
    b.change("-A1", Change::Param("card_mode", "inputs".into()));
    clean("cartão com entradas", &b);
    let mut b = rig(1156, &CARD, &["I1"]);
    b.change("-A1", Change::Param("card_mode", "inputs".into()));
    let missing = inspect(PT, &b.pages);
    assert_eq!(missing[0].kind, Kind::OpenPins);
    // Um amplificador com a alimentação e sem pedido.
    let mut b = oil::rig("HPRE", &[("A", Pump(10.0, 200.0)), ("B", Tank)]);
    amplifier(&mut b, 1159, AMPLIFIER, 5.0, (300, 700));
    let found = |b: &Bench| {
        inspect(PT, &b.pages)
            .iter()
            .any(|f| f.kind == Kind::OpenPins)
    };
    assert!(!found(&b));
    let end = b.port(AMPLIFIER, "w");
    b.doc(0)
        .items
        .retain(|i| !i.is_wire() || ((i.x1, i.y1) != end && (i.x2, i.y2) != end));
    assert!(found(&b));
}

#[test]
fn o_que_se_le() {
    let mut b = oil::rig("HPR43S", FOUR);
    amplifier(&mut b, 1158, AMPLIFIER, 5.0, (300, 700));
    b.run_ms(1000);
    assert_eq!(told(&b, PART), "Gaveta: 50%");
    assert_eq!(said(&b, AMPLIFIER), "Comando: 50%");
    set(&mut b, "-P9", "volts", 5.0);
    b.run_ms(1000);
    assert_eq!(said(&b, AMPLIFIER), "sem alimentação");
    assert_eq!(told(&b, PART), "Gaveta: 0%");

    let mut b = oil::rig("HPRL", &[("P", Pump(10.0, 300.0)), ("T", Tank)]);
    amplifier(&mut b, 1159, AMPLIFIER, 5.0, (300, 700));
    b.run_ms(1000);
    assert_eq!(told(&b, PART), "Ajuste: 50.0 bar");

    let mut b = oil::rig("HBPR", &[("P", Hose(0.5)), ("S", Tank)]);
    amplifier(&mut b, 1159, AMPLIFIER, 5.0, (300, 700));
    links(&mut b, [AMPLIFIER, ""]);
    b.run_ms(1000);
    assert_eq!(told(&b, PART), "1.06 l/min");

    let mut b = rig(1156, &CARD, &[]);
    set(&mut b, "-A1", "value_1", 2.5);
    b.run_ms(300);
    assert_eq!(said(&b, "-A1"), "W1 · 2.5 V");

    let mut b = Bench::new(1);
    b.native(1157, "-Y1", (300, 300));
    potential(&mut b, ASKED, 6.0, (0, -24), ("-Y1", "A1"));
    let (x, y) = b.port("-Y1", "A2");
    b.native(3024, "-M1", (x, y + 24));
    b.wire(("-Y1", "A2"), ("-M1", "0"));
    b.run_ms(300);
    assert!(said(&b, "-Y1").contains("50%"), "{}", said(&b, "-Y1"));
}

/// O cursor manda na alavanca com a simulação a correr, e o ajuste é onde ela começa.
#[test]
fn a_alavanca_das_seis_vias() {
    let ends = [
        ("P1", Pump(8.0, 200.0)),
        ("T1", Tank),
        ("P2", Pump(10.0, 200.0)),
        ("T2", Tank),
        ("A", Hose(0.5)),
        ("B", Hose(0.5)),
    ];
    let mut b = oil::rig("HPRM", &ends);
    set(&mut b, PART, "lever", 50.0);
    assert!(is_drive_part(item(&b, PART)));
    b.run_ms(1000);
    oil::reads("ajuste", &b, &[(oil::Out("A"), 10.0), (oil::Out("B"), 0.0)]);
    for (percent, a, other) in [(-50.0, 0.0, 10.0), (0.0, 0.0, 0.0), (80.0, 10.0, 0.0)] {
        regulate(&mut b, percent);
        b.run_ms(2000);
        let what = format!("cursor a {percent}%");
        oil::reads(&what, &b, &[(oil::Out("A"), a), (oil::Out("B"), other)]);
        assert_eq!(told(&b, PART), format!("Gaveta: {percent}%"));
    }
}

/// Cada alavanca do bloco mexe só na secção dela.
#[test]
fn as_alavancas_do_bloco() {
    let ends = [
        ("P", Pump(60.0, 200.0)),
        ("T", Tank),
        ("LS", End::Shut),
        ("A1", Hose(0.2)),
        ("B1", Hose(0.2)),
        ("A2", Hose(0.2)),
        ("B2", Hose(0.2)),
    ];
    let mut b = oil::rig("HPRLS", &ends);
    for (at, flows) in [
        ([50, 0], [5.0, 0.0, 0.0, 0.0]),
        ([50, -100], [5.0, 0.0, 0.0, 10.0]),
        ([-20, -100], [0.0, 2.0, 0.0, 10.0]),
        ([0, 0], [0.0; 4]),
    ] {
        levers(&mut b, at);
        b.run_ms(2000);
        for (port, lpm) in ["A1", "B1", "A2", "B2"].into_iter().zip(flows) {
            let what = format!("alavancas {at:?}, {port}");
            near(&what, -b.lpm_at(PART, port), lpm, lpm * 0.05 + 0.02);
        }
        assert_eq!(told(&b, PART), format!("Gaveta: {}% / {}%", at[0], at[1]));
    }
    let view = DriveView::of(item(&b, PART), &b.pages[0].doc.sim.get(b.id_of(PART).1));
    assert!(view.tenths(100.0) != view.tenths(-100.0));
}

/// A válvula e o amplificador de um `.ct`, com o solenoide que o ficheiro diz.
#[test]
fn a_valvula_e_o_amplificador_de_um_ct() {
    let mut s = Sheet::new();
    s.part(
        "VSolProp",
        [60, 24, 90, 48],
        "label S 1Y1",
        &[(84, 24), (84, 48), (60, 36)],
    );
    s.part(
        "PropValve",
        [120, 24, 168, 40],
        "label S 1V1\nNN_FLOW F 350",
        &[
            (139, 24),
            (147, 24),
            (139, 40),
            (143, 40),
            (147, 40),
            (168, 32),
        ],
    );
    let b = s.open(&[]);
    for format in FORMATS {
        let b = b.reopened(format);
        assert_eq!(fluidsim_class_of(item(&b, PART)).as_deref(), Some("PVPR"));
        assert_eq!(item(&b, PART).fluid_links()[0], AMPLIFIER);
        assert_eq!(number(item(&b, PART), "nominal_flow"), Some(350.0));
        assert_eq!(idle(&b), [""; 0]);
        assert_eq!(item(&b, AMPLIFIER).tipo, 1158, "{format}");
        assert_eq!(number(item(&b, AMPLIFIER), "supply_ohms"), Some(128.0));
        assert_eq!(fluidsim_class_of(item(&b, AMPLIFIER)), None);
    }
}
