use super::*;

#[test]
fn a_lingua_do_sistema_escolhe_a_nossa() {
    for (tag, lang) in [
        ("pt-BR", AppLanguage::Pt),
        ("pt_BR.UTF-8", AppLanguage::Pt),
        ("pt", AppLanguage::Pt),
        ("pt-PT", AppLanguage::PtPt),
        ("es_AR.UTF-8", AppLanguage::Es),
        ("en-GB", AppLanguage::En),
        ("de-DE", AppLanguage::En),
        ("C.UTF-8", AppLanguage::Pt),
    ] {
        assert_eq!(AppLanguage::from_locale(tag), lang, "{tag}");
    }
}
use crate::model::symbol::SymbolCategory;
use crate::symbols::{find_symbol_ref, symbol_catalog};

#[test]
fn catalogos_sem_duplicatas_lacunas_ou_perda_de_argumentos() {
    assert_eq!(
        MESSAGES.len(),
        catalog::MESSAGES.len() + components::NAMES.len()
    );
    for (key, row) in MESSAGES.iter() {
        for label in *row {
            assert!(!label.trim().is_empty(), "{key}");
            assert_eq!(
                key.matches("{}").count(),
                label.matches("{}").count(),
                "{key}: {label}"
            );
        }
    }
    let check = |key: &str| assert!(MESSAGES.contains_key(key), "sem tradução: {key}");
    for category in SymbolCategory::ALL {
        check(category.title());
    }
    for symbol in symbol_catalog() {
        check(symbol.name);
    }
    for item in crate::symbols::pneu::palette::entradas_v1() {
        check(&item.name_pt);
    }
}

#[test]
fn contatos_e_vazao_usam_a_convencao_regional() {
    let labels = |tipo| {
        let name = find_symbol_ref(tipo).unwrap().name;
        AppLanguage::ALL.map(|lang| lang.tr(name))
    };
    assert_eq!(
        labels(7000),
        [
            "Contato auxiliar NA",
            "Contacto auxiliar NA",
            "Contacto auxiliar NA",
            "Auxiliary contact NO"
        ]
    );
    assert_eq!(
        labels(7001),
        [
            "Contato auxiliar NF",
            "Contacto auxiliar NF",
            "Contacto auxiliar NC",
            "Auxiliary contact NC"
        ]
    );
    assert_eq!(
        AppLanguage::ALL.map(|lang| lang.tr("Vazão nominal (L/min)")),
        [
            "Vazão nominal (L/min)",
            "Caudal nominal (L/min)",
            "Caudal nominal (L/min)",
            "Rated flow (L/min)"
        ]
    );
    assert_eq!(
        AppLanguage::En.format("Entidade: {} · Data: {}", &[&"Linha {}-1", &"2026"]),
        "Company: Linha {}-1 · Date: 2026"
    );
}

#[test]
fn cada_lingua_tem_o_seu_codigo() {
    for (lang, code) in AppLanguage::ALL
        .into_iter()
        .zip(["pt-BR", "pt-PT", "es-419", "en-US"])
    {
        assert_eq!(lang.code(), code);
        assert_eq!(serde_json::to_value(lang).unwrap(), code);
        let back: AppLanguage = serde_json::from_value(code.into()).unwrap();
        assert_eq!(back, lang);
    }
}
