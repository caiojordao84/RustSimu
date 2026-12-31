//! O que está à volta das peças de controlo: a linha de sinal, o que a verificação do projeto diz, o
//! que se lê e o que vem de um `.ct`.

use super::controle::{drive, out, potential, rig, CARD, PART, SYMMETRIC};
use super::ensaio::{set, FORMATS};
use super::fontes_do_ct::Sheet;
use super::sensores::lay_wire;
use crate::comum::bancada::{near, Bench};
use rustsimu_core::editing::draw_wire;
use rustsimu_core::model::SINAL;
use rustsimu_core::project::checks::{inspect, Kind};
use rustsimu_core::project::numbering;
use rustsimu_core::sim::commands::readings;
use rustsimu_core::symbols::params::{choice, number};
use rustsimu_core::text::i18n::AppLanguage::PtPt as PT;

fn found(b: &Bench) -> Vec<(Kind, String)> {
    let all = inspect(PT, &b.pages);
    all.into_iter().map(|f| (f.kind, f.detail)).collect()
}

fn said(b: &Bench, tag: &str) -> String {
    let all = readings(PT, &b.pages[0].doc, 100);
    all.into_iter().find(|r| r.tag == tag).expect(tag).value
}

/// Dois blocos de um diagrama em anel: a saída de cada um na entrada do outro.
fn ring(first: i32, second: i32) -> Bench {
    let mut b = Bench::new(1);
    b.native(first, "-A1", (300, 300));
    b.native(second, "-A2", (360, 300));
    b.wire(("-A1", "y"), ("-A2", "x"));
    // O zero da folha: uma massa com um voltímetro.
    b.native(3024, "-M1", (450, 300));
    b.native(1119, "-P1", (450, 240));
    b.wire(("-P1", "-"), ("-M1", "0"));
    b.wire(("-P1", "+"), ("-A2", "y"));
    let (from, to) = (b.port("-A2", "y"), b.port("-A1", "x"));
    let around = [from, (from.0, 348), (to.0, 348), to];
    lay_wire(&mut b, &around);
    b
}

#[test]
fn uma_malha_precisa_de_um_atraso() {
    let mut stuck = ring(1146, 1146);
    set(&mut stuck, "-A1", "gain", 2.0);
    let expected = (
        Kind::NoDelay,
        "Junte um atraso à malha: -A1, -A2".to_string(),
    );
    assert_eq!(found(&stuck), [expected]);
    // Com um integrador ou um atraso já não há nada a dizer, e a malha assenta.
    for slow in [1148, 1149, 1150] {
        let mut b = ring(1146, slow);
        assert_eq!(found(&b), [], "{slow}");
        set(&mut b, "-A1", "gain", -1.0);
        b.run(5);
        assert!(!said(&b, "-A2").contains("atraso"), "{}", said(&b, "-A2"));
    }
}

/// Em malha fechada: integrador com ganho 10 e realimentação negativa é um atraso de 0,1 s.
#[test]
fn malha_fechada_com_integrador() {
    for tick in [10, 50, 100] {
        let mut b = Bench::new(1);
        b.native(1151, "-A1", (300, 300));
        b.native(1148, "-A2", (360, 300));
        set(&mut b, "-A2", "gain", 10.0);
        b.wire(("-A1", "y"), ("-A2", "x"));
        let (from, to) = (b.port("-A2", "y"), b.port("-A1", "x"));
        let around = [
            from,
            (from.0 + 12, from.1),
            (from.0 + 12, 348),
            (to.0 - 12, 348),
        ];
        lay_wire(&mut b, &around);
        lay_wire(&mut b, &[(to.0 - 12, 348), (to.0 - 12, to.1), to]);
        potential(&mut b, "-U1", 4.0, (-60, 0), ("-A1", "w"));
        assert_eq!(found(&b), []);
        b.tick_ms = tick;
        b.run_ms(200);
        let (_, id) = b.id_of("-A2");
        let y = b.pages[0].doc.sim.electric.stored[&(id, 64)];
        near("resposta", y, 4.0 * (1.0 - (-2.0f64).exp()), 0.02);
    }
}

#[test]
fn a_verificacao_nao_encontra_nada_nas_pecas() {
    for (tipo, rails, inputs) in [
        (1135, &SYMMETRIC[..], &["x1", "x2", "x3"][..]),
        (1143, &SYMMETRIC, &["x"]),
        (1144, &[], &["x1", "x2"]),
        (1153, &CARD, &["x"]),
        (1154, &CARD, &["w", "x"]),
        (1155, &CARD, &["w", "x"]),
    ] {
        assert_eq!(found(&rig(tipo, rails, inputs)), [], "{tipo}");
    }
    // Uma entrada esquecida diz-se.
    let missing = found(&rig(1154, &CARD, &["w"]));
    assert_eq!(missing.len(), 1);
    assert_eq!(missing[0].0, Kind::OpenPins);
    let mut b = rig(1143, &SYMMETRIC, &["x"]);
    set(&mut b, PART, "input_min", 10.0);
    assert_eq!(found(&b)[0].0, Kind::NoRange);
}

/// Com a fonte solta, um bloco não tem de onde medir.
#[test]
fn sem_o_zero_da_folha() {
    let mut b = Bench::new(1);
    b.native(3021, "-G1", (240, 309));
    b.native(1146, PART, (300, 300));
    let (plus, to) = (b.port("-G1", "+"), b.port(PART, "x"));
    lay_wire(&mut b, &[plus, to]);
    let zero = |b: &Bench| found(b).iter().any(|f| f.0 == Kind::NoZero);
    assert!(zero(&b));
    let minus = b.port("-G1", "-");
    b.native(3024, "-M1", (minus.0, minus.1 + 24));
    lay_wire(&mut b, &[minus, (minus.0, minus.1 + 24)]);
    assert!(!zero(&b));
}

/// Um traço que chega a um bloco de um diagrama fica uma linha de sinal, sem número de fio, e
/// guarda-se como tal.
#[test]
fn linha_de_sinal() {
    let mut b = rig(1146, &[], &["x"]);
    let (x, y) = b.port(PART, "x");
    b.doc(0)
        .items
        .retain(|i| !i.is_wire() || (i.x2, i.y2) != (x, y));
    let from = (x - 60, y);
    draw_wire(b.doc(0), 4000, from, (x, y), true);
    drive(&mut b, &[3.0]);
    let every = numbering::Options {
        page: None,
        all: true,
        first: 1,
        named: false,
    };
    numbering::number(&mut b.pages, every);
    let line = b.pages[0].doc.items.iter().find(|i| i.is_signal());
    assert_eq!(line.unwrap().tag, "");
    for format in FORMATS {
        let mut b = b.reopened(format);
        let signals = b.pages[0].doc.items.iter().filter(|i| i.is_signal());
        let kinds: Vec<_> = signals.map(|i| (i.tipo, i.is_conductor())).collect();
        assert_eq!(kinds, [(SINAL, false)], "{format}");
        b.run(3);
        near(format, out(&b), 3.0, 0.01);
    }
}

#[test]
fn o_que_se_le() {
    let mut b = rig(1137, &SYMMETRIC, &["x"]);
    drive(&mut b, &[2.5]);
    b.run(3);
    assert_eq!(said(&b, PART), "2.5 V");
    set(&mut b, "-P1", "volts", 1.0);
    b.run(3);
    assert_eq!(said(&b, PART), "sem alimentação");
    let mut b = rig(1153, &CARD, &["x"]);
    for (volts, text) in [(2.0, "desligado"), (7.0, "ligado")] {
        drive(&mut b, &[volts]);
        b.run(3);
        assert_eq!(said(&b, PART), text);
    }
}

/// O comparador e os dois controladores de um `.ct`, com as portas onde o ficheiro as tem.
#[test]
fn as_placas_de_um_ct() {
    let mut s = Sheet::new();
    s.part(
        "Comparator",
        [60, 24, 90, 48],
        "label S K7\nVS F 3.5\nHYST F 1",
        &[(84, 24), (84, 48), (60, 36)],
    );
    let ports = |x: i32| [(x, 24), (x, 42), (x - 15, 30), (x - 15, 36), (x + 15, 33)];
    s.part(
        "LoopController",
        [120, 24, 150, 42],
        "label S A1\nK1 F 1.5\nK2 F 35\nK3 F 0.25\nKG F 10\nKO F 5\nOUTPUT_MODE I 1",
        &ports(135),
    );
    s.part(
        "LoopControllerPID",
        [180, 24, 210, 42],
        "label S A2\nKP F 20\nKI F 6\nKD F 1000\nKO F 0\nOUTPUT_MODE I 0",
        &ports(195),
    );
    let b = s.open(&[]);
    for format in FORMATS {
        let b = b.reopened(format);
        let part = |tag: &str| {
            let (_, id) = b.id_of(tag);
            b.pages[0].doc.items.iter().find(|i| i.id == id).unwrap()
        };
        let [k7, a1, a2] = ["K7", "A1", "A2"].map(part);
        assert_eq!([k7.tipo, a1.tipo, a2.tipo], [1153, 1155, 1154], "{format}");
        let read = |item, key| number(item, key).unwrap();
        assert_eq!((read(k7, "reference"), read(k7, "hysteresis")), (3.5, 1.0));
        let state = ["k_error", "k_speed", "k_acceleration", "k_total", "offset"];
        assert_eq!(state.map(|k| read(a1, k)), [1.5, 35.0, 0.25, 10.0, 5.0]);
        assert_eq!(choice(a1, "mode"), Some("positive"));
        assert_eq!(
            ["kp", "ki", "kd", "offset"].map(|k| read(a2, k)),
            [20.0, 6.0, 1000.0, 0.0]
        );
        assert_eq!(choice(a2, "mode"), Some("both"));
    }
}
