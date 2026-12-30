//! O que a bancada mede, contra contas feitas à mão, para os outros ensaios se poderem fiar nela.
//!
//! A tensão em volts e a corrente ainda não se medem: a simulação não as calcula. Cada uma entra na
//! bancada com o seu cálculo (partes 5 e 6 do plano).

use crate::comum::bancada::{near, Bench};
use rustsimu_core::editing::properties::Change;
use rustsimu_core::library::LibraryPart;
use rustsimu_core::model::{PneuPressureUnit, Potential};

/// Fonte de ar, válvula 3/2 de comando manual e cilindro de simples ação.
fn cylinder_with_valve(orientation: i32) -> Bench {
    let mut b = cylinder(orientation);
    let doc = b.doc(0);
    doc.items.pop();
    let valve = LibraryPart::Fluid("PVWM1".into());
    b.put(&valve, "-V1", (90, 150), 0);
    b.tube(("-F1", "1"), ("-V1", "1"), false);
    b.tube(("-V1", "2"), ("-A1", "1"), false);
    b
}

/// Uma fonte de ar ligada a um cilindro de simples ação, na orientação dada.
fn cylinder(orientation: i32) -> Bench {
    let mut b = Bench::new(1);
    let part = |class: &str| LibraryPart::Fluid(class.into());
    b.put(&part("PPE1"), "-F1", (90, 210), 0);
    b.put(&part("PAL1"), "-A1", (90, 90), orientation);
    b.tube(("-F1", "1"), ("-A1", "1"), false);
    b
}

#[test]
fn a_pressao_e_a_da_fonte_em_qualquer_unidade() {
    // 1 bar são 100 kPa, e 1 psi são 6,894757 kPa.
    for (unit, text, kpa) in [
        (PneuPressureUnit::Bar, "6", 600.0),
        (PneuPressureUnit::Bar, "3,5", 350.0),
        (PneuPressureUnit::MPa, "0.8", 800.0),
        (PneuPressureUnit::Psi, "87", 599.84),
    ] {
        let mut b = cylinder(0);
        b.change("-F1", Change::PressureUnit(unit));
        b.change("-F1", Change::Pressure(text.into()));
        near("parado", b.kpa_at("-A1", "1"), 0.0, 0.0);
        b.run_ms(2000);
        near(text, b.kpa_at("-A1", "1"), kpa, 0.5);
    }
}

#[test]
fn a_haste_avanca_com_ar_e_volta_pela_mola() {
    for orientation in 0..8 {
        let mut b = cylinder_with_valve(orientation);
        b.run_ms(500);
        near("recolhida", b.position("-A1"), 0.0, 0.0);
        b.switch("-V1", true);
        b.run_until("avançar", 200, |b| b.position("-A1") == 1.0);
        b.switch("-V1", false);
        b.run_until("recolher", 200, |b| b.position("-A1") == 0.0);
    }
}

#[test]
fn a_alimentacao_e_a_do_fio() {
    let mut b = Bench::new(1);
    b.put(&LibraryPart::Native(3008), "-V1", (90, 60), 0);
    b.put(&LibraryPart::Native(9008), "-H1", (90, 120), 0);
    b.wire(("-V1", "+"), ("-H1", "X1"));
    assert_eq!(b.supply_at("-H1", "X1"), Potential::None, "parado");
    b.run_ms(100);
    assert_eq!(b.supply_at("-H1", "X1"), Potential::DcPos);
    assert!(!b.active("-H1"), "sem retorno não acende");
}

#[test]
fn o_caudal_e_o_mesmo_a_entrada_e_a_saida_da_peca() {
    // Um motor de 0,1 l por volta e 3 N·m·s/rad, a 6 bar: 600 kPa × 0,1 l / 2π são 9,549 N·m, que o
    // atrito gasta a 3,183 rad/s = 0,5066 voltas/s. Leva 0,1 l de ar a 7 bar absolutos por volta:
    // 21,28 l/min.
    let part = |class: &str| LibraryPart::Fluid(class.into());
    for orientation in 0..4 {
        let mut b = Bench::new(1);
        b.put(&part("PPE1"), "-F1", (150, 240), 0);
        b.put(&part("PAR2"), "-M1", (90, 90), orientation);
        b.tube(("-F1", "1"), ("-M1", "1"), false);
        b.run_ms(1000);
        near("entra no motor", b.lpm_at("-M1", "1"), 21.28, 0.02);
        near("sai do motor", b.lpm_at("-M1", "2"), -21.28, 0.02);
        near("sai da fonte", b.lpm_at("-F1", "1"), -21.28, 0.02);
    }
}
