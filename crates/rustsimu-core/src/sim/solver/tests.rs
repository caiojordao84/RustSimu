use super::*;

#[test]
fn simular_so_a_folha_a_vista() {
    assert_eq!(simulated_pages(3, 1, true), 0..3);
    assert_eq!(simulated_pages(3, 1, false), 1..2);
    assert_eq!(simulated_pages(3, 9, false), 2..3);
    assert_eq!(simulated_pages(1, 0, false), 0..1);
    assert_eq!(simulated_pages(0, 0, false), 0..0);

    let doc = crate::files::starter::build_dol_starter_preset();
    let page = |id| crate::model::ProjectPage::new(id, "folha", doc.clone());
    let mut pages = vec![page(1), page(2)];
    step_project(&mut pages, 1, false, 50);
    assert!(
        pages[0].doc.sim.network_cache.is_none(),
        "a outra folha não corre"
    );
    assert!(pages[1].doc.sim.network_cache.is_some());
    step_project(&mut pages, 1, true, 50);
    assert!(pages[0].doc.sim.network_cache.is_some());
}

#[test]
fn test_has_voltage_diff_rules() {
    // Fase x Neutro
    assert!(has_voltage_diff(Potential::L1, Potential::N));
    assert!(has_voltage_diff(Potential::N, Potential::L3));

    // Fase x Fase
    assert!(has_voltage_diff(Potential::L1, Potential::L2));
    assert!(has_voltage_diff(Potential::L2, Potential::L3));

    // DC Pos x DC Neg
    assert!(has_voltage_diff(Potential::DcPos, Potential::DcNeg));
    assert!(has_voltage_diff(Potential::DcNeg, Potential::DcPos));

    // Mesma fase / potencial
    assert!(!has_voltage_diff(Potential::L1, Potential::L1));
    assert!(!has_voltage_diff(Potential::DcPos, Potential::DcPos));

    // Terra PE ou sem potencial
    assert!(!has_voltage_diff(Potential::L1, Potential::PE));
    assert!(!has_voltage_diff(Potential::L1, Potential::None));
    assert!(!has_voltage_diff(Potential::ShortCircuit, Potential::L1));
}
