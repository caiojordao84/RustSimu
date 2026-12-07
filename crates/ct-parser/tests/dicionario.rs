//! P1 — dicionário ep.kb → concept_id; conjunto v1 com bornes e simular.

use ct_parser::dicionario::{
    catalogo, por_classe, v1, Conceito, Dominio, CONJUNTO_P72, CONJUNTO_V1,
};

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
    assert_eq!(CONJUNTO_V1.len(), 23);
    for classe in CONJUNTO_V1 {
        let c = por_classe(classe).unwrap_or_else(|| panic!("v1 {classe} ausente"));
        assert!(c.simular, "{classe} deveria ter simular=true");
        assert!(
            !c.bornes.is_empty(),
            "{classe} v1 precisa de bornes não vazios"
        );
        assert!(!c.concept_id.is_empty());
        assert!(!c.tag_prefix.is_empty());
    }
    let simular: Vec<_> = v1().map(|c| c.classe).collect();
    for classe in CONJUNTO_V1.iter().chain(CONJUNTO_P72.iter()) {
        assert!(simular.contains(classe), "{classe} falta em v1()");
    }
    assert!(simular.contains(&"pol1"));
    assert!(simular.contains(&"pol2"));
    for classe in ct_parser::dicionario::CONJUNTO_P8_ELETRICO {
        assert!(simular.contains(classe), "{classe} falta em v1()");
    }
}

#[test]
fn conjunto_p72_simular_ligado() {
    for classe in CONJUNTO_P72 {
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
    let paz1 = por_classe("PAZ1").unwrap();
    assert!(!paz1.simular);
}
