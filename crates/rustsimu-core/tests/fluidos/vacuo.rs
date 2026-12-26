//! Geradores de vácuo, ventosas e vacuostatos.

use crate::bancada::Bench;
use fluidos::contrato::NoFluido;
use rustsimu_core::symbols::dictionary::global_concept_dictionary;
use rustsimu_core::symbols::pneu::pressao::{pintura, texto};

#[test]
fn gerador_de_vacuo_depende_da_alimentacao_na_via_1() {
    let gerador = global_concept_dictionary()
        .get_by_fluidsim_class("PAV1")
        .unwrap();
    assert_eq!(gerador.canonical_pins, ["1", "2"]);
    let mut b = Bench::new(1);
    b.part("PPE1", "F1", (0, 300));
    b.part("PVWM1", "S1", (60, 200));
    b.part("PAV1", "V1", (120, 120));
    b.part("PVWM1", "S2", (180, 200));
    b.tube(("F1", "1"), ("S1", "1"), false);
    let entrada = b.tube(("S1", "2"), ("V1", "1"), false);
    // A via 1 de S2 fica fechada em repouso, vedando o tubo de sucção.
    let succao = b.tube(("V1", "2"), ("S2", "1"), false);
    b.run(3);
    let leitura = |b: &Bench, id| b.pages[0].doc.sim.tube_reading(id).unwrap();
    assert!(!leitura(&b, entrada).vacuo);
    assert!(!leitura(&b, succao).vacuo);

    b.switch("S1", true);
    b.run(3);
    assert_eq!(texto(leitura(&b, entrada)), "6,0 bar");
    assert_eq!(texto(leitura(&b, succao)), "Vácuo");
    assert_ne!(pintura(leitura(&b, entrada)), pintura(leitura(&b, succao)));

    b.switch("S1", false);
    b.run(3);
    assert_eq!(leitura(&b, entrada).kpa, 0);
    assert!(!leitura(&b, succao).vacuo);
}

#[test]
fn ventosa_faz_vacuo_com_ar_na_via_1_e_comuta_o_vacuostato_no_mesmo_passo() {
    let mut b = Bench::new(1);
    b.part("PPE1", "F1", (60, 150));
    b.part("PVWM1", "S1", (60, 90));
    let cup = b.native(10507, "A1", (78, 111));
    assert_eq!(b.port("A1", "Y1+"), (84, 105));
    assert_eq!(b.port("A1", "Y1-"), (90, 105));
    assert_eq!(b.port("A1", "1"), (81, 120));
    assert_eq!(b.port("A1", "3"), (96, 120));
    // O solenoide do ejetor fica sempre ligado; o ar chega pela válvula S1.
    b.native(3008, "+24V", b.port("A1", "Y1+"));
    b.native(3009, "0V", b.port("A1", "Y1-"));
    b.tube(("F1", "1"), ("S1", "1"), false);
    let tube = b.tube(("S1", "2"), ("A1", "1"), false);
    let detector = b.native(7576, "A1", (156, 90));
    for on in [false, true, false] {
        b.switch("S1", on);
        b.run(1);
        let sim = &b.pages[0].doc.sim;
        assert_eq!(sim.get(cup).vacuum_active, on);
        assert_eq!(sim.get(cup).active, on);
        assert_eq!(sim.get(detector).sensor_triggered, on);
    }

    // Óleo na via 1 não alimenta o ejetor.
    b.doc(0)
        .items
        .iter_mut()
        .find(|i| i.id == tube)
        .unwrap()
        .subvariant = 1;
    b.switch("S1", true);
    b.run(1);
    let sim = &b.pages[0].doc.sim;
    assert!(sim.mixed_fluid_wires.contains(&tube));
    assert!(!sim.get(cup).vacuum_active);
}

#[test]
fn ventosa_sem_ar_na_via_1_nao_faz_vacuo_so_com_o_solenoide() {
    let mut b = Bench::new(1);
    b.part("PPE1", "F1", (90, 150));
    let cup = b.native(10507, "A1", (78, 111));
    b.native(3008, "+24V", b.port("A1", "Y1+"));
    b.native(3009, "0V", b.port("A1", "Y1-"));
    b.run(2);
    assert!(!b.pages[0].doc.sim.get(cup).vacuum_active);
    let tube = b.tube(("F1", "1"), ("A1", "1"), false);
    b.run(2);
    let sim = &b.pages[0].doc.sim;
    assert_eq!(sim.tube_reading(tube).unwrap().estado, NoFluido::Suprimento);
    assert!(sim.get(cup).vacuum_active);
}

#[test]
fn ventosa_simples_agarra_com_o_vacuo_da_via_2_do_gerador() {
    let mut b = Bench::new(1);
    b.part("PPE1", "F1", (60, 120));
    b.part("PVWM1", "S1", (60, 90));
    b.part("PAV1", "V1", (84, 90));
    b.part("PAV1S", "A1", (90, 111));
    let cup = b.doc(0).items.iter().find(|i| i.tag == "A1").unwrap().id;
    assert_eq!(b.port("A1", "1"), (90, 111));
    b.tube(("F1", "1"), ("S1", "1"), false);
    b.tube(("S1", "2"), ("V1", "1"), false);
    let tube = b.tube(("V1", "2"), ("A1", "1"), false);
    for on in [false, true, false] {
        b.switch("S1", on);
        b.run(1);
        let sim = &b.pages[0].doc.sim;
        assert_eq!(sim.tube_reading(tube).unwrap().vacuo, on);
        assert_eq!(sim.get(cup).vacuum_active, on);
        assert_eq!(sim.get(cup).active, on);
    }
}

#[test]
fn vacuostatos_vigiam_a_ventosa_simples_e_o_gerador_pela_tag() {
    let mut b = Bench::new(1);
    b.part("PPE1", "F1", (60, 120));
    b.part("PVWM1", "S1", (60, 90));
    b.part("PAV1", "V1", (84, 90));
    b.part("PAV1S", "A1", (90, 111));
    b.tube(("F1", "1"), ("S1", "1"), false);
    b.tube(("S1", "2"), ("V1", "1"), false);
    b.tube(("V1", "2"), ("A1", "1"), false);
    let na_ventosa = b.native(7576, "A1", (156, 90));
    let no_gerador = b.native(7588, "V1", (204, 90));
    // Com a TAG de origem, vigia a única ventosa da folha.
    let sem_tag = b.native(7576, "-P", (252, 90));
    let outro = b.native(7576, "B9", (300, 90));
    for on in [false, true, false] {
        b.switch("S1", on);
        b.run(1);
        let sim = &b.pages[0].doc.sim;
        assert_eq!(sim.get(na_ventosa).sensor_triggered, on);
        assert_eq!(sim.get(no_gerador).sensor_triggered, on);
        assert_eq!(sim.get(sem_tag).sensor_triggered, on);
        assert!(!sim.get(outro).sensor_triggered);
    }
}
