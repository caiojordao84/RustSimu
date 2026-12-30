//! O que se manda e o que se lê, com a simulação a correr, nas válvulas de pressão do óleo.

use crate::circuito_oleo::{opening, reads, rig, root, Bar, End};
use crate::comum::bancada::Bench;
use crate::ensaio::{regulate, PART};
use rustsimu_core::sim::fluids::live_reading_in;
use rustsimu_core::sim::set_drive_direction;
use rustsimu_core::text::i18n::AppLanguage;
use End::{Hose, Pump, Shut, Tank};

/// A pressão a que uma limitadora deixa passar 6 l/min: abre a `opens` e está toda aberta `band`
/// depois.
fn relieved(opens: f64, band: f64, resistance: f64) -> f64 {
    let left = |p: f64| 6.0 - opening(p - opens, band) * (p / resistance).sqrt();
    root([0.0, 500.0], left)
}

fn side(b: &mut Bench, mode: u8) {
    let (sheet, id) = b.id_of(PART);
    set_drive_direction(&mut b.pages[sheet].doc, id, mode);
}

fn told(b: &Bench) -> String {
    let (sheet, id) = b.id_of(PART);
    let doc = &b.pages[sheet].doc;
    let item = doc.items.iter().find(|i| i.id == id).unwrap();
    live_reading_in(AppLanguage::PtPt, item, &doc.sim).unwrap_or_default()
}

#[test]
fn o_cursor_aperta_a_mola_de_uma_limitadora() {
    let mut b = rig("HLIMP", &[("P", Pump(6.0, 500.0)), ("T", Tank)]);
    for mpa in [3.0, 0.0, 12.5, 30.0, 3.0] {
        regulate(&mut b, mpa);
        b.run_ms(2000);
        let expected = relieved(mpa * 10.0, 38.0, 0.17);
        reads(&format!("a {mpa} MPa"), &b, &[(Bar("P"), expected)]);
    }
    assert_eq!(told(&b), "A descarregar · P: 44 bar");
}

#[test]
fn o_cursor_escolhe_a_pressao_de_uma_redutora() {
    // A saída tapada fica na pressão de regulação, a menos da fuga.
    let mut b = rig("HRP2", &[("P", Pump(6.0, 100.0)), ("A", Hose(1000.0))]);
    for mpa in [1.0, 4.0, 2.5] {
        regulate(&mut b, mpa);
        b.run_ms(2000);
        reads(&format!("a {mpa} MPa"), &b, &[(Bar("A"), mpa * 10.0)]);
    }
}

/// Cada mola de uma antichoque regula-se sem mexer na outra.
#[test]
fn o_cursor_regula_um_ramal_de_cada_vez() {
    let ends = [
        ("A1", Pump(6.0, 500.0)),
        ("B1", Pump(6.0, 500.0)),
        ("T", Tank),
        ("A2", Shut),
        ("B2", Shut),
    ];
    let mut b = rig("HCHOQ", &ends);
    let now = |b: &Bench, a: f64, other: f64| {
        let bar = |mpa: f64| relieved(mpa * 10.0, 38.0, 0.08);
        let expected = [(Bar("A1"), bar(a)), (Bar("B1"), bar(other))];
        reads(&format!("A a {a} e B a {other} MPa"), b, &expected);
    };
    b.run_ms(2000);
    now(&b, 3.0, 3.0);
    regulate(&mut b, 10.0);
    b.run_ms(2000);
    now(&b, 10.0, 3.0);
    side(&mut b, 1);
    regulate(&mut b, 20.0);
    b.run_ms(2000);
    now(&b, 10.0, 20.0);
}

/// Cada alavanca dá pressão a uma saída de cada vez, na proporção da inclinação: 15 bar a fundo.
#[test]
fn as_alavancas_do_comando_manual_nao_se_misturam() {
    let ends = [
        ("P", Pump(6.0, 60.0)),
        ("T", Tank),
        ("X11", Shut),
        ("X12", Shut),
        ("X21", Shut),
        ("X22", Shut),
    ];
    let mut b = rig("HJOY", &ends);
    regulate(&mut b, 50.0);
    side(&mut b, 1);
    regulate(&mut b, -100.0);
    b.run_ms(3000);
    let outs = |[a, b, c, d]: [f64; 4]| {
        [
            (Bar("X11"), a),
            (Bar("X12"), b),
            (Bar("X21"), c),
            (Bar("X22"), d),
        ]
    };
    reads(
        "uma a meio e outra a fundo",
        &b,
        &outs([0.0, 7.5, 15.0, 0.0]),
    );
    side(&mut b, 0);
    regulate(&mut b, -20.0);
    b.run_ms(3000);
    reads("a primeira ao contrário", &b, &outs([3.0, 0.0, 15.0, 0.0]));
}

#[test]
fn a_leitura_diz_o_estado_e_a_pressao_de_cada_via() {
    type Ends = &'static [(&'static str, End)];
    let read = |class: &str, ends: Ends| {
        let mut b = rig(class, ends);
        b.run_ms(2000);
        told(&b)
    };
    let cases: [(&str, Ends, &str); 3] = [
        (
            "HRETN",
            &[("1", Pump(6.0, 60.0)), ("2", Hose(1.0))],
            "Aberta · 1: 39 bar · 2: 36 bar",
        ),
        (
            "HCB1",
            &[("P", Pump(6.0, 25.0)), ("T", Tank), ("X", Tank)],
            "Fechada · P: 25 bar",
        ),
        (
            "HALT",
            &[
                ("A1", Pump(6.0, 60.0)),
                ("A2", Pump(1.0, 10.0)),
                ("B", Hose(1.0)),
            ],
            "B: 36 bar",
        ),
    ];
    for (class, ends, expected) in cases {
        assert_eq!(read(class, ends), expected, "{class}");
    }
}
