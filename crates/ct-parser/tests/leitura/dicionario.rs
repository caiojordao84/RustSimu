//! O dicionário: que peça nossa é cada classe do FluidSIM, com os bornes e se trabalha.

use ct_parser::dicionario::{catalogo, por_classe, Conceito, Dominio};

/// As primeiras classes que passaram a trabalhar na simulação.
pub const PRIMEIRAS: &[&str] = &[
    "PPE1", "PRV", "PVP1", "PAL1", "PAL2", "PVWM1", "PVWM3", "PVWM8", "PSG1", "PVWP1", "PVWP3",
    "PVWP4", "PVWE1", "PVWE3", "PVWE4", "PVS1", "PVS3", "PVS2", "E_Y001", "E_S011", "E_S031",
    "PSW1", "PEW",
];

/// As de ar que vieram a seguir.
const SEGUINTES: &[&str] = &["PVG2", "PVG3", "PVS4", "PAV1", "PAR2"];

/// As elétricas de medida e de regulação dos `TP111` analógicos.
const ANALOGICAS: &[&str] = &[
    "Generator",
    "VMeter",
    "LoopController",
    "LoopControllerPID",
    "Comparator",
    "PressSenseProp",
    "ESenseProp",
    "DispEncProp",
    "VSolProp",
    "PropValve",
];

/// Classes `OCO(...)` do `analise/decifrados/ep.kb.txt` (ordem do arquivo).
const OCO_EP_KB: &[&str] = &[
    "PVP1", "PRV", "PPE2", "PPE1", "PAL1", "PAL2", "PAL3", "R_SCHALT", "PVWM1", "PVWM2", "PVWM6",
    "PVWM8", "PSG1", "PVWM3", "PVWM4", "PVWM5", "PVWM7", "PVWP1", "PVWP2", "PVWP3", "PVWP5",
    "PVWP4", "PVWPV", "PVWE2", "PVWE5", "PVWE1", "PVWE4", "PVWE3", "PVS1", "PVS3", "PVS2", "PVS4",
    "PVG1", "PVG1V", "PVG2", "PVG3", "PG2", "PG1", "PAZ1", "PAV1", "PVS5", "PSG2", "152841",
    "PAV1S", "PAR2", "PEW", "PAR1b", "PSW1", "lampe", "hupe", "pol1", "pol2", "E_S031", "E_S032",
    "E_S033", "E_Y001", "E_S011", "E_S012", "E_S013", "text", "ELW", "E_S001", "E_S002", "E_S003",
    "E_P010", "E_K001", "E_K007", "E_K008", "E_B002", "E_B003", "E_B008", "E_B001",
];

#[test]
fn todas_as_classes_do_ep_kb_tem_linha() {
    assert_eq!(OCO_EP_KB.len(), 72);
    assert_eq!(catalogo().len(), 72);
    for classe in OCO_EP_KB {
        assert!(
            por_classe(classe).is_some(),
            "classe {classe} ausente no dicionário"
        );
    }
    for c in catalogo() {
        assert!(
            OCO_EP_KB.contains(&c.classe),
            "conceito {} não está no ep.kb",
            c.classe
        );
    }
}

#[test]
fn conjunto_v1_completo_com_bornes() {
    assert_eq!(PRIMEIRAS.len(), 23);
    for classe in PRIMEIRAS {
        let c = por_classe(classe).unwrap_or_else(|| panic!("v1 {classe} ausente"));
        assert!(c.simular, "{classe} deveria ter simular=true");
        assert!(
            !c.bornes.is_empty(),
            "{classe} v1 precisa de bornes não vazios"
        );
        assert!(!c.concept_id.is_empty());
        assert!(!c.tag_prefix.is_empty());
    }
    for classe in SEGUINTES.iter().chain(ANALOGICAS).chain(&["pol1", "pol2"]) {
        assert!(por_classe(classe).is_some_and(|c| c.simular), "{classe}");
    }
}

#[test]
fn conjunto_p72_simular_ligado() {
    for classe in SEGUINTES {
        let c = por_classe(classe).unwrap_or_else(|| panic!("p72 {classe} ausente"));
        assert!(c.simular, "{classe} deveria ter simular=true");
        assert!(!c.bornes.is_empty());
    }
}

#[test]
fn sementes_rustsimu_reaproveitadas() {
    assert_eq!(por_classe("PPE1").unwrap().concept_id, "pneu.source.air");
    assert_eq!(
        por_classe("PAL1").unwrap().concept_id,
        "pneu.cylinder.single"
    );
    assert_eq!(
        por_classe("PAL2").unwrap().concept_id,
        "pneu.cylinder.double"
    );
    assert_eq!(por_classe("PVWM1").unwrap().concept_id, "pneu.valve.3_2");
    assert_eq!(por_classe("PVWM8").unwrap().concept_id, "pneu.valve.5_2");
}

#[test]
fn bornes_iso_e_solenoide() {
    assert_eq!(por_classe("PVWM1").unwrap().bornes, &["1", "2", "3"]);
    assert_eq!(
        por_classe("PVWM8").unwrap().bornes,
        &["1", "2", "3", "4", "5"]
    );
    assert_eq!(por_classe("PAL1").unwrap().bornes, &["1"]);
    assert_eq!(por_classe("PAL2").unwrap().bornes, &["1", "2"]);
    assert_eq!(por_classe("E_Y001").unwrap().bornes, &["A1", "A2"]);
    let sol: &Conceito = por_classe("PVWE4").unwrap();
    assert!(sol.bornes.contains(&"1") && sol.bornes.contains(&"5"));
    assert_eq!(sol.dominio, Dominio::Electropneumatic);
}

#[test]
fn fora_do_v1_nao_simula() {
    let pal3 = por_classe("PAL3").unwrap();
    assert!(!pal3.simular);
    let sensor = por_classe("PSG2").unwrap();
    assert!(!sensor.simular);
}
