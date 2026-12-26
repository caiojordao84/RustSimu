//! Tamanho da folha: vem do formato, e `custom_width_mm` × `custom_height_mm` (largura ×
//! altura) só contam no formato personalizado. A folha do ecrã é a que se imprime.

use std::path::PathBuf;

use crate::comum::examples;
use rustsimu_core::files::io::load_project;
use rustsimu_core::model::page::sheet_dimensions_cad;
use rustsimu_core::model::{DocumentSettings, PageFormat, SchematicDocument};
use rustsimu_core::project::xref::sheet_dimensions;

fn with_format(fmt: PageFormat) -> SchematicDocument {
    let mut doc = SchematicDocument::default();
    doc.settings.set_page_format(fmt);
    doc
}

#[test]
fn a_a4_deitada_e_sempre_a_mesma_folha() {
    // Os projetos antigos guardam 210 × 279 (largura × altura); os novos, 279 × 210, e os
    // importados do CT, 297 × 210. A A4 deitada é sempre a mesma folha.
    for (w, h) in [(210, 279), (279, 210), (297, 210), (3234, 333)] {
        let mut doc = SchematicDocument::default();
        doc.settings.custom_width_mm = w;
        doc.settings.custom_height_mm = h;
        assert_eq!(doc.settings.page_format(), PageFormat::A4Horizontal);
        let (cw, ch) = sheet_dimensions(&doc);
        assert!(
            (cw - 330.0).abs() < 0.5 && (ch - 233.3).abs() < 0.5,
            "{cw} × {ch}"
        );
    }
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
        assert_eq!(w > h, deitada, "{fmt:?}: {w} × {h}");
        assert_eq!((w, h), sheet_dimensions_cad(&doc), "{fmt:?}: ecrã e papel");
        let ratio = w.max(h) / w.min(h);
        assert!((ratio - 2f32.sqrt()).abs() < 0.01, "{fmt:?}: {ratio}");
    }
}

#[test]
fn o_formato_personalizado_usa_largura_por_altura() {
    let mut doc = with_format(PageFormat::Custom);
    doc.settings.custom_width_mm = 600;
    doc.settings.custom_height_mm = 400;
    let (w, h) = sheet_dimensions(&doc);
    assert!((w / h - 1.5).abs() < 0.01, "{w} × {h}");
    doc.settings.custom_width_mm = 300;
    doc.settings.custom_height_mm = 500;
    let (w, h) = sheet_dimensions(&doc);
    assert!(w < h, "{w} × {h}");
}

#[test]
fn a_folha_a3_deitada_e_o_dobro_da_a4() {
    let (w4, h4) = sheet_dimensions(&with_format(PageFormat::A4Horizontal));
    let (w3, h3) = sheet_dimensions(&with_format(PageFormat::A3Format1));
    assert!(w3 > h3 && (w3 / h3 - w4 / h4).abs() < 0.01, "{w3} × {h3}");
    assert!((w3 * h3 / (w4 * h4) - 2.0).abs() < 0.02, "{w3} × {h3}");
}

#[test]
fn as_pecas_dos_exemplos_cabem_na_folha() {
    let vao_com_o_programa = |p: &PathBuf| p.parent().is_some_and(|d| d.ends_with("Projetos"));
    for path in examples().into_iter().filter(vao_com_o_programa) {
        for page in &load_project(&path).expect("abre o exemplo").pages {
            let (w, h) = sheet_dimensions(&page.doc);
            for item in &page.doc.items {
                let (x, y) = (item.x1.max(item.x2) as f32, item.y1.max(item.y2) as f32);
                assert!(
                    x <= w && y <= h,
                    "{}, {}: {} em {x} × {y}, folha {w} × {h}",
                    path.display(),
                    page.name,
                    item.tag
                );
            }
        }
    }
}

#[test]
fn opcoes_do_que_se_ve_na_folha() {
    let mut s = DocumentSettings::default();
    assert!(s.show_tags_flag());
    assert!(s.show_pin_numbers_flag());
    assert!(s.show_values_flag());
    assert_ne!(s.view_flags[3], 0);
    assert_eq!(s.line_displacement_offset(), 0.0);
    s.view_flags[..4].fill(0);
    s.displace_lines = 1;
    assert!(!s.show_tags_flag());
    assert!(!s.show_pin_numbers_flag());
    assert!(!s.show_values_flag());
    assert!((s.line_displacement_offset() - 1.5).abs() < f32::EPSILON);
}
