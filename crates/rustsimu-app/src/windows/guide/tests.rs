use super::*;

#[test]
fn os_textos_cabem_nas_paginas_em_todas_as_linguas() {
    for lang in AppLanguage::ALL {
        let (pages, spilled) = draw_pages(lang);
        assert_eq!(pages.len(), PAGES.len());
        assert!(spilled.is_empty(), "{}: {spilled:#?}", lang.code());
    }
}

#[test]
fn as_paginas_sao_svg_bem_formado() {
    let (pages, _) = draw_pages(AppLanguage::En);
    let options = resvg::usvg::Options::default();
    for (i, page) in pages.iter().enumerate() {
        if let Err(e) = resvg::usvg::Tree::from_str(page, &options) {
            panic!("página {}: {e}", i + 1);
        }
    }
}

#[test]
#[ignore = "escreve em Docs/utilizador/ os PDFs do guia, um por língua"]
fn escreve_o_guia_em_docs() {
    let docs = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Docs/utilizador");
    let names = [
        (AppLanguage::PtPt, ""),
        (AppLanguage::Pt, ".pt-BR"),
        (AppLanguage::Es, ".es"),
        (AppLanguage::En, ".en"),
    ];
    for (lang, suffix) in names {
        let path = docs.join(format!("Guia-Editor-de-Simbolos{suffix}.pdf"));
        std::fs::write(path, pdf(lang).unwrap()).unwrap();
    }
}
