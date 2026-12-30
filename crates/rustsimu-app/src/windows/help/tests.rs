use super::*;

#[test]
fn no_tablet_comeca_pelo_toque_e_tira_o_rato() {
    let lang = AppLanguage::Pt;
    let desktop = rows(lang, true, false, About::Sheet);
    assert!(desktop.iter().any(|r| r.keys == "F1"));
    assert!(desktop.iter().any(|r| r.keys == "Ctrl + F"));
    assert!(desktop.iter().any(|r| r.keys == "Alt + clique"));
    assert!(desktop.iter().any(|r| r.keys == "Ctrl + clique"));
    let tablet = rows(lang, false, false, About::Sheet);
    assert!(tablet[0].heading, "começa pelo toque");
    assert_eq!(tablet[1].keys, lang.tr(TOUCH.items[0].keys));
    let mouse = lang.tr("Mouse").to_uppercase();
    assert!(!tablet.iter().any(|r| r.heading && r.text == mouse.as_str()));
}

#[test]
fn o_editor_de_simbolos_mostra_os_atalhos_dele() {
    let desktop = rows(AppLanguage::Pt, true, false, About::Symbol);
    assert!(desktop.iter().any(|r| r.keys == "1 a 8"));
    assert!(!desktop
        .iter()
        .any(|r| r.keys == "F5" || r.keys == "Ctrl + F"));
    let tablet = rows(AppLanguage::Pt, false, false, About::Symbol);
    assert_eq!(tablet[1].keys, DRAWING_TOUCH.items[0].keys);
}

#[test]
fn as_colunas_da_ajuda_comecam_por_um_grupo() {
    for about in [About::Sheet, About::Symbol, About::TitleBlock] {
        for desktop in [true, false] {
            let all = rows(AppLanguage::Pt, desktop, false, about);
            let (first, second) = columns(all.clone());
            assert!(first[0].heading && second[0].heading);
            assert_eq!([first, second].concat(), all);
        }
    }
}

/// O navegador fica com `Ctrl + N`, `Ctrl + W` e outros: a lista tem de dizer os que lá servem.
#[test]
fn numa_pagina_a_ajuda_mostra_os_atalhos_que_la_servem() {
    let list = |browser| rows(AppLanguage::Pt, true, browser, About::Sheet);
    let has = |browser, keys: &str| list(browser).iter().any(|r| r.keys == keys);
    let taken = [
        "Ctrl + N / Ctrl + O",
        "Ctrl + T",
        "Ctrl + W",
        "Ctrl + PgDn / Ctrl + PgUp",
        "Ctrl + Tab / Ctrl + Shift + Tab",
    ];
    for keys in taken {
        assert!(has(false, keys) && !has(true, keys), "{keys}");
    }
    assert!(has(true, "Alt + W") && has(true, "Ctrl + D"));
    assert_eq!(list(true).len(), list(false).len());
}
