//! A ligação pela TAG entre as duas partes de um sensor, na folha: sem par, com dois, com o errado,
//! copiada, com outro nome e entre folhas de locais diferentes.

use super::ensaio::{self, set, End, PART};
use super::fontes_do_ct::Sheet;
use super::passivos::pole;
use super::sensores::{cylinder, gives, join, sensor, unit, REST, UNIT};
use crate::comum::bancada::{near, Bench};
use rustsimu_core::editing::selection::{copy, paste, Paste};
use rustsimu_core::model::sensors::Trouble;
use rustsimu_core::project::checks::{inspect, Kind};
use rustsimu_core::sim::commands::readings;
use rustsimu_core::sim::solver::{follow, followers};
use rustsimu_core::symbols::params::{number, sensors as p};
use rustsimu_core::text::i18n::AppLanguage;

const PT: AppLanguage = AppLanguage::Pt;

/// Um sensor de ar a `bar`, com a TAG `PART`.
fn air(bar: f64) -> Bench {
    ensaio::rig("PSAN", &[("1", End::Air(bar * 100.0))])
}

fn trouble(b: &Bench) -> Option<Trouble> {
    let (sheet, id) = b.id_of(UNIT);
    b.pages[sheet].doc.sim.sensors[&id].trouble.clone()
}

/// O que a verificação do projeto diz dos sensores.
fn findings(b: &Bench) -> Vec<String> {
    let all = inspect(PT, &b.pages);
    let mine = all.into_iter().filter(|f| f.kind == Kind::LoneSensor);
    mine.map(|f| f.detail).collect()
}

/// O que o painel da simulação diz da peça `tag`.
fn said(b: &Bench, tag: &str) -> String {
    let all = readings(PT, &b.pages[0].doc, 100);
    all.into_iter().find(|r| r.tag == tag).expect(tag).value
}

/// E01: a 60 % da escala, 4 a 20 mA dão 13,6 mA.
#[test]
fn a_leitura_chega_pela_tag() {
    let mut b = sensor(1133, &["U", "I"], cylinder(60.0));
    gives("60 %", &b, REST, &[("U", 6.8), ("I", 13.6)]);
    assert_eq!(findings(&b), [""; 0]);
    b.run_ms(300);
    assert_eq!(said(&b, UNIT), "6.8 V · 13.6 mA");
    let mut b = sensor(1125, &["U"], air(6.0));
    b.run_ms(1000);
    assert_eq!(said(&b, PART), "6 bar");
}

/// E03: sem a peça que mede não há leitura, e a falta diz a TAG. A saída fica solta, e não a zero.
#[test]
fn sem_a_peca_que_mede() {
    let mut b = unit(1127, &["U", "Q1", "Q2"]);
    gives(
        "sem peça",
        &b,
        24.0 / 750.0,
        &[("U", 0.0), ("Q1", 0.0), ("Q2", 0.0)],
    );
    b.run_ms(300);
    assert_eq!(trouble(&b), Some(Trouble::Missing("-1V1".into())));
    assert_eq!(findings(&b), ["Nenhuma peça que mede tem esta TAG"]);
    assert_eq!(said(&b, UNIT), "Nenhuma peça que mede tem esta TAG");
    let (sheet, id) = b.id_of(UNIT);
    assert_eq!(b.pages[sheet].doc.sim.sensors[&id].volts, None);
}

/// E04: com duas não se escolhe nenhuma, seja qual for a ordem.
#[test]
fn com_duas_pecas_da_mesma_tag() {
    for (first, second) in [(2.0, 6.0), (6.0, 2.0)] {
        let mut b = sensor(1125, &["U"], air(first));
        join(&mut b, air(second));
        gives("duas", &b, 24.0 / 750.0, &[("U", 0.0)]);
        b.run_ms(300);
        assert_eq!(trouble(&b), Some(Trouble::Ambiguous(2)));
        let [text] = &findings(&b)[..] else {
            panic!("um só aviso");
        };
        let places = text.strip_prefix("2 peças que medem têm esta TAG: ");
        assert_eq!(places.unwrap().split(", ").count(), 2, "{text}");
    }
}

/// E05: a peça com a TAG mede outra coisa.
#[test]
fn com_uma_peca_que_mede_outra_coisa() {
    for tipo in [1126, 1128, 1124, 1131] {
        let mut b = sensor(tipo, &["U"], air(6.0));
        b.run_ms(1000);
        assert_eq!(trouble(&b), Some(Trouble::Unlike(PART.into())), "{tipo}");
        near("sem leitura", pole(&b, "-RU").volts.dc, 0.0, 0.002);
        let text = &findings(&b)[0];
        assert!(
            text.starts_with("A peça com esta TAG mede outra coisa: 1."),
            "{text}"
        );
    }
}

/// E06: uma cópia do par é outro sensor, e mexer nela não mexe no original.
#[test]
fn uma_copia_do_par_e_outro_sensor() {
    let mut b = sensor(1125, &["U"], air(6.0));
    let all = b.pages[0].doc.items.iter().map(|i| i.id).collect();
    let pieces = copy(&b.pages[0].doc.items, &all);
    let new = paste(&mut b.pages, 0, pieces, Paste::Shifted(3000));
    let tag_of = |b: &Bench, id: i32| {
        let items = &b.pages[0].doc.items;
        items.iter().find(|i| i.id == id).unwrap().tag.clone()
    };
    let same = |b: &Bench, tag: &str| b.id_of(tag).1;
    let copied = |b: &Bench, name: &str| -> i32 {
        let old = same(b, name);
        let items = &b.pages[0].doc.items;
        let at = items.iter().find(|i| i.id == old).unwrap();
        let (x, y) = (at.x1 + 3000, at.y1 + 3000);
        let found = |i: &&&rustsimu_core::model::SchematicItem| {
            (i.x1, i.y1, i.tipo) == (x, y, at.tipo) && !i.is_wire()
        };
        let mut all = new
            .iter()
            .filter_map(|id| items.iter().find(|i| i.id == *id));
        all.by_ref()
            .filter(|i| found(&i))
            .map(|i| i.id)
            .next()
            .unwrap()
    };
    let (body, half) = (copied(&b, PART), copied(&b, UNIT));
    let name = tag_of(&b, body);
    assert_ne!(name, PART);
    assert_eq!(tag_of(&b, half), format!("-{name}"));
    assert_eq!(followers(&b.pages, 0, body).len(), 1);
    assert_eq!(followers(&b.pages, 0, body)[0].0, (0, half));
    assert_eq!(followers(&b.pages, 0, same(&b, PART)).len(), 1);
    assert_eq!(findings(&b), [""; 0]);
    // A cópia com outra escala.
    set(&mut b, &name, p::HIGHEST_PRESSURE, 1.2);
    b.run_ms(1000);
    let volts = |b: &Bench, id: i32| b.pages[0].doc.sim.sensors[&id].volts.unwrap();
    near("original", volts(&b, same(&b, UNIT)), 6.0, 0.01);
    near("cópia", volts(&b, half), 5.0, 0.01);
    // Só a parte elétrica: continua a ler do original.
    let one = [half].into_iter().collect();
    let pieces = copy(&b.pages[0].doc.items, &one);
    paste(&mut b.pages, 0, pieces, Paste::Shifted(60));
    assert_eq!(followers(&b.pages, 0, body).len(), 2);
}

/// E06: a mesma TAG em dois locais são dois sensores. Um de outro local escreve-se inteiro.
#[test]
fn cada_local_tem_os_seus_sensores() {
    let first = sensor(1125, &["U"], air(6.0));
    let second = sensor(1125, &["U"], air(2.0));
    let mut b = Bench::of(vec![
        first.pages.into_iter().next().unwrap(),
        second.pages.into_iter().next().unwrap(),
    ]);
    let volts = |b: &Bench, sheet: usize| {
        let doc = &b.pages[sheet].doc;
        let unit = doc.items.iter().find(|i| i.tipo == 1125).unwrap();
        doc.sim.sensors[&unit.id].volts
    };
    b.run_ms(1000);
    assert_eq!((volts(&b, 0), volts(&b, 1)), (None, None), "o mesmo local");
    assert_eq!(findings(&b).len(), 2);
    b.doc(0).title_block.function = "A1".into();
    b.doc(1).title_block.function = "A2".into();
    for format in ensaio::FORMATS {
        let mut b = b.reopened(format);
        b.run_ms(1000);
        assert_eq!(findings(&b), [""; 0], "{format}");
        near("A1", volts(&b, 0).unwrap(), 6.0, 0.01);
        near("A2", volts(&b, 1).unwrap(), 2.0, 0.01);
        let unit = b.doc(0).items.iter_mut().find(|i| i.tipo == 1125);
        unit.unwrap().tag = "=A2-1V1".into();
        b.run_ms(1000);
        near("de A1 a ler de A2", volts(&b, 0).unwrap(), 2.0, 0.01);
        // O nome muda também na que está escrita inteira, e o local fica.
        let (_, id) = (1, b.doc(1).items.iter().find(|i| i.tag == PART).unwrap().id);
        let units = followers(&b.pages, 1, id);
        assert_eq!(units.len(), 2);
        let body = b.doc(1).items.iter_mut().find(|i| i.id == id);
        body.unwrap().tag = "7V7".into();
        follow(&mut b.pages, &units, "7V7");
        let tag = |b: &Bench, sheet: usize| {
            let items = &b.pages[sheet].doc.items;
            items.iter().find(|i| i.tipo == 1125).unwrap().tag.clone()
        };
        assert_eq!((tag(&b, 0), tag(&b, 1)), ("=A2-7V7".into(), "-7V7".into()));
        assert_eq!(findings(&b), [""; 0], "{format}");
    }
}

/// E07: outro nome, guardar e reabrir: uma só ligação, com a escala e a orientação de antes.
#[test]
fn outro_nome_para_o_par() {
    let mut b = sensor(1125, &["U"], air(6.0));
    set(&mut b, PART, p::HIGHEST_PRESSURE, 1.2);
    set(&mut b, PART, "lowest_volts", 10.0);
    set(&mut b, PART, "highest_volts", 0.0);
    let (_, id) = b.id_of(PART);
    let units = followers(&b.pages, 0, id);
    let body = b.doc(0).items.iter_mut().find(|i| i.id == id);
    body.unwrap().tag = "PT10".into();
    follow(&mut b.pages, &units, "PT10");
    for format in ensaio::FORMATS {
        let b = b.reopened(format);
        assert_eq!(followers(&b.pages, 0, b.id_of("PT10").1).len(), 1);
        assert_eq!(b.id_of("-PT10").0, 0);
        assert_eq!(findings(&b), [""; 0], "{format}");
    }
    gives("PT10", &b, REST, &[("U", 5.0)]);
}

/// Os sensores de um `.ct`: a parte de ar e a elétrica juntas pela etiqueta, com a escala do
/// ficheiro, e a posição pela etiqueta do cilindro.
#[test]
fn os_sensores_de_um_ct() {
    const ENDS: [(i32, i32); 3] = [(69, 90), (69, 114), (84, 102)];
    let mut s = Sheet::new();
    let scale = "label S P\nPMIN F 2\nPMAX F 7";
    s.part("PressSenseProp", [200, 90, 215, 102], scale, &[(200, 96)]);
    let one = s.part("ESenseProp", [50, 90, 84, 114], "label S P", &ENDS);
    let volts = "label S X\nPOT_MIN F 10\nPOT_MAX F -10";
    s.part(
        "DispEncProp",
        [150, 90, 174, 114],
        volts,
        &[(159, 90), (159, 114), (174, 102)],
    );
    let zero = s.part("pol1", [80, 128, 89, 134], "", &[(69, 131)]);
    let b = s.open(&[(one + 1, zero)]);
    for format in ensaio::FORMATS {
        let b = b.reopened(format);
        let items = &b.pages[0].doc.items;
        let find = |tipo: i32| items.iter().find(|i| i.tipo == tipo).unwrap();
        let (unit, encoder) = (find(1125), find(1124));
        assert_eq!((&unit.tag[..], &encoder.tag[..]), ("P", "X"), "{format}");
        assert_eq!(&unit.pins[..3], ["+", "-", "U"]);
        let body = items
            .iter()
            .find(|i| i.symbol_id_or_slug() == Some("PSAN"))
            .unwrap();
        assert_eq!(number(body, p::LOWEST_PRESSURE), Some(0.2));
        assert_eq!(number(body, p::HIGHEST_PRESSURE), Some(0.7));
        assert_eq!(number(encoder, "lowest_volts"), Some(10.0));
        assert_eq!(number(encoder, "highest_volts"), Some(-10.0));
        assert_eq!(
            followers(&b.pages, 0, body.id),
            [((0, unit.id), "P".into())]
        );
        // O fio do ficheiro chega ao borne certo: o de baixo é o `−`.
        let minus = rustsimu_core::sim::graph::item_pin_points(unit)[1];
        assert!(items
            .iter()
            .any(|w| w.is_wire() && [(w.x1, w.y1), (w.x2, w.y2)].contains(&minus)));
    }
}
