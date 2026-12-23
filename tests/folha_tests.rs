//! Tamanho da folha: vem do formato, e `custom_width_mm` × `custom_height_mm` (largura ×
//! altura) só contam no formato personalizado. A moldura e a grelha (`xref`) e a exportação
//! (`export`) têm de concordar na orientação.

use std::path::Path;

use cade_simu_rs::export::{drawn_region_bounds, sheet_dimensions_cad};
use cade_simu_rs::io::{load_project, parse_cad_bytes, serialize_cad_str};
use cade_simu_rs::model::{PageFormat, SchematicDocument};
use cade_simu_rs::xref::sheet_dimensions;

fn with_format(fmt: PageFormat) -> SchematicDocument {
    let mut doc = SchematicDocument::default();
    doc.settings.set_page_format(fmt);
    doc
}

#[test]
fn cada_formato_tem_a_orientacao_certa() {
    for (fmt, deitada) in [
        (PageFormat::A4Horizontal, true),
        (PageFormat::A4Vertical, false),
        (PageFormat::A3Format1, true),
        (PageFormat::A3Format2, false),
    ] {
        let doc = with_format(fmt);
        let (w, h) = sheet_dimensions(&doc);
        assert_eq!(w > h, deitada, "{fmt:?}: moldura {w} × {h}");
        let (w, h) = sheet_dimensions_cad(&doc);
        assert_eq!(w > h, deitada, "{fmt:?}: exportação {w} × {h}");
    }
}

#[test]
fn a_a4_deitada_fica_com_a_medida_do_cade_simu() {
    // Os projetos antigos guardam 210 × 279 (largura × altura); os novos, 279 × 210, e os
    // importados do CT, 297 × 210. A A4 deitada é sempre a mesma folha.
    for (w, h) in [(210, 279), (279, 210), (297, 210), (3234, 333)] {
        let mut doc = SchematicDocument::default();
        doc.settings.custom_width_mm = w;
        doc.settings.custom_height_mm = h;
        assert_eq!(doc.settings.page_format(), PageFormat::A4Horizontal);
        assert_eq!(sheet_dimensions(&doc), (324.0, 240.0), "{w} × {h}");
        let (cw, ch) = sheet_dimensions_cad(&doc);
        assert!(
            (cw - 330.0).abs() < 0.5 && (ch - 233.3).abs() < 0.5,
            "{cw} × {ch}"
        );
    }
}

#[test]
fn o_formato_personalizado_usa_largura_por_altura() {
    let mut doc = with_format(PageFormat::Custom);
    doc.settings.custom_width_mm = 600;
    doc.settings.custom_height_mm = 400;
    assert_eq!(sheet_dimensions(&doc), (630.0, 430.0));
    let (w, h) = sheet_dimensions_cad(&doc);
    assert!(w > h);
    doc.settings.custom_width_mm = 300;
    doc.settings.custom_height_mm = 500;
    let (w, h) = sheet_dimensions(&doc);
    assert!(w < h, "{w} × {h}");
}

#[test]
fn a_linha_de_estampagem_cabe_nas_folhas_a3_deitadas() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("Projetos/Linha de estampagem LE01.toml");
    if !path.exists() {
        return;
    }
    let proj = load_project(&path).expect("abre a LE01");
    for page in &proj.pages {
        let doc = &page.doc;
        assert_eq!(doc.settings.page_format(), PageFormat::A3Format1);
        let (w, h) = sheet_dimensions(doc);
        assert!(w > h, "{}: {w} × {h}", page.name);
        if let Some((_, _, max_x, max_y)) = drawn_region_bounds(doc) {
            assert!(
                max_x <= w && max_y <= h,
                "{}: desenho até {max_x} × {max_y}, folha {w} × {h}",
                page.name
            );
        }
    }
}

#[test]
fn o_cad_guarda_a_largura_primeiro_e_volta_igual() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("Projetos/Partida Direta.cad");
    if !path.exists() {
        return;
    }
    let bytes = std::fs::read(&path).unwrap();
    let doc = parse_cad_bytes(&bytes).expect("abre o .cad");
    assert_eq!(
        (doc.settings.custom_width_mm, doc.settings.custom_height_mm),
        (279, 210)
    );
    assert_eq!(sheet_dimensions(&doc), (324.0, 240.0));
    // Os números da folha saem na mesma ordem em que entraram.
    let again = parse_cad_bytes(serialize_cad_str(&doc).as_bytes()).unwrap();
    assert_eq!(again.settings, doc.settings);
}
