use super::*;
use crate::symbols::symbol_catalog;

#[test]
fn test_all_legacy_cade_symbols_resolve_deterministically() {
    let dict = ConceptDictionary::build_builtin();
    let catalog = symbol_catalog();
    assert!(!catalog.is_empty());
    for def in catalog {
        let resolved = dict.get_by_cade_tipo(def.tipo).unwrap_or_else(|| {
            panic!(
                "Símbolo CADe_SIMU tipo={} ({}) sem conceito canônico",
                def.tipo, def.name
            )
        });
        assert_eq!(resolved.cade_tipo, Some(def.tipo));
    }
}

#[test]
fn test_pushbutton_no_convergence_across_cade_qet_and_canonical() {
    let dict = ConceptDictionary::build_builtin();

    // 1. CADe_SIMU legado (tipo = 8000)
    let cade_item = SchematicItem::new_symbol(1, 8000, 50, 50, "-S1");
    let r_cade = dict.resolve_item(&cade_item).expect("CADe 8000");
    assert_eq!(r_cade.concept.concept_id, "el.act.pb.no");
    assert_eq!(r_cade.confidence, ResolutionConfidence::ExactCadeTipo);

    // 2. Biblioteca canônica (symbol_id = 00021)
    let mut canon_item = SchematicItem::new_symbol(2, 20000, 60, 50, "-S2");
    canon_item.symbol_id = Some("00021".to_string());
    canon_item.pins[0] = "13".to_string();
    canon_item.pins[1] = "14".to_string();
    let r_canon = dict.resolve_item(&canon_item).expect("Canônico 00021");
    assert_eq!(r_canon.concept.concept_id, "el.act.pb.no");
    assert_eq!(r_canon.confidence, ResolutionConfidence::ExactSymbolId);

    // 3. Variantes QElectroTech em EN / FR / DE com pinos genéricos ["1", "2"]
    for qet_path in [
        "embed://import/electric/10_allpole/380_signaling_operating/20_push_buttons/push-button.elmt",
        "embed://import/electric/10_allpole/380_signaling_operating/20_push_buttons/push-button_2.elmt",
        "buttons/pushbutton_green.elmt",
        "commandes/bouton_poussoir.elmt",
        "bedienung/drucktaster_rot.elmt",
    ] {
        let mut qet_item = SchematicItem::new_symbol(3, 20000, 70, 50, "-S3");
        qet_item.qet_type = Some(qet_path.to_string());
        qet_item.pins[0] = "1".to_string();
        qet_item.pins[1] = "2".to_string();
        let r_qet = dict
            .resolve_item(&qet_item)
            .unwrap_or_else(|| panic!("Deveria resolver alias QET {qet_path}"));
        assert_eq!(r_qet.concept.concept_id, "el.act.pb.no");
        assert_eq!(r_qet.concept.cade_tipo, Some(8000));
        assert_eq!(
            r_qet.pin_remap,
            vec![(0, "13".to_string()), (1, "14".to_string())]
        );
        assert_eq!(dict.resolve_for_cade_export(&qet_item), Some(8000));
    }

    // 4. Botão NF nunca deve colapsar para NA
    let mut qet_nc = SchematicItem::new_symbol(4, 20000, 80, 50, "-S0");
    qet_nc.qet_type = Some("embed://import/electric/10_allpole/380_signaling_operating/20_push_buttons/push-button__nc.elmt".to_string());
    let r_nc = dict.resolve_item(&qet_nc).expect("QET NC");
    assert_eq!(r_nc.concept.concept_id, "el.act.pb.nc");
    assert_eq!(r_nc.concept.contact_form, Some(ContactForm::Nc));
    assert_eq!(dict.resolve_for_cade_export(&qet_nc), Some(8001));
}

#[test]
fn test_multidomain_semantic_parser_and_export_compat() {
    let dict = ConceptDictionary::build_builtin();

    let pneu = dict
        .resolve_external_qet(
            "pneumatic/5010_compressed_air/valves/5_2_monostable_valve.elmt",
            Some("5/2 Directional Valve"),
            &["1".into(), "2".into(), "3".into(), "4".into(), "5".into()],
        )
        .expect("Válvula pneumática");
    assert_eq!(pneu.concept.domain, SimulationDomain::Pneumatic);
    assert_eq!(pneu.concept.concept_id, "pneu.valve.5_2");
    assert_eq!(pneu.concept.kind, CanonicalKind::DirectionalValve);
    assert_eq!(pneu.concept.cade_tipo, None);

    let fs = dict.get_by_fluidsim_class("PVWE4").expect("PVWE4");
    assert_eq!(fs.concept_id, "pneu.valve.5_2.solenoid");
    assert!(fs.simular);
    assert!(dict.get_by_fluidsim_class("PPE1").is_some());
    assert!(dict.get_by_fluidsim_class("E_S011").is_some());
    let pneumatic = |kind| {
        use crate::symbols::canonical::CanonicalKind as Kind;
        matches!(
            kind,
            Kind::DirectionalValve
                | Kind::PneumaticCylinder
                | Kind::PneumaticSource
                | Kind::PneumaticExhaust
                | Kind::PressureLogicValve
                | Kind::PressureSwitch
        )
    };
    assert_eq!(
        dict.concepts()
            .iter()
            .filter(|c| c.domain != SimulationDomain::Hydraulic)
            .filter(|c| c.simular && pneumatic(c.kind) && c.cade_tipo.is_none())
            .count(),
        102 // v1 pneumáticos (20) + direcionais que vieram depois (14) + P7.2 (PVG2/PVG3/PVS4/PAV1) + PPE2 + tratamento do ar (14)
            // + bloqueio, caudal e pressão (24) + vácuo e blocos (11) + atuadores (14); PAR2=Motor fora da família
    );
    assert_eq!(
        dict.concepts()
            .iter()
            .filter(|c| c.domain != SimulationDomain::Hydraulic)
            .filter(|c| c.simular && pneumatic(c.kind))
            .count(),
        114 // 102 FluidSIM + 7577 + 11 nativos Fase 3 (7576/7588 vacuostatos + 10500..=10508 atuadores)
    );
}
