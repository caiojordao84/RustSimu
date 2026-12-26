//! A janela "Exportar": cada formato e alcance dá um ficheiro com o cabeçalho certo, e o
//! nome sugerido vem do projeto e da folha.

use std::path::Path;

use crate::comum::parse_cad_bytes;
use rustsimu_core::export::{
    export_doc_to_pdf, export_drawn_region_to_bmp, export_drawn_region_to_png,
    export_drawn_region_to_svg, export_to_svg, ExportFormat, ExportJob, ExportOptions, ExportScope,
};
use rustsimu_core::files::io::load_project;
use rustsimu_core::files::starter::build_dol_starter_preset;
use rustsimu_core::model::{
    CajetinStyle, PageFormat, ProjectPage, SchematicDocument, SchematicItem,
};
use rustsimu_core::text::i18n::AppLanguage;

fn pages() -> Vec<ProjectPage> {
    let path = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
        .join("Projetos/Partida Direta.toml");
    load_project(&path).expect("exemplo").pages
}

fn job<'a>(pages: &'a [ProjectPage], format: ExportFormat, scope: ExportScope) -> ExportJob<'a> {
    ExportJob {
        pages,
        page: 0,
        format,
        scope,
        options: ExportOptions::default(),
        selection: &[],
        parts_pages: &[],
    }
}

#[test]
fn cada_formato_tem_o_seu_cabecalho() {
    let pages = pages();
    for (format, head) in [
        (ExportFormat::Png, &b"\x89PNG"[..]),
        (ExportFormat::Jpg, b"\xFF\xD8"),
        (ExportFormat::Bmp, b"BM"),
        (ExportFormat::Svg, b"<svg"),
        (ExportFormat::Pdf, b"%PDF"),
        (ExportFormat::Dxf, b"0"),
    ] {
        let bytes = job(&pages, format, ExportScope::Page).render().unwrap();
        let start = String::from_utf8_lossy(&bytes[..bytes.len().min(200)]).to_string();
        let found = bytes.starts_with(head) || start.contains(&*String::from_utf8_lossy(head));
        assert!(found, "{format:?}: {start:?}");
    }
    let cad = job(&pages, ExportFormat::Cad, ExportScope::Page)
        .render()
        .unwrap();
    assert!(!cad.is_empty());
    let region = job(&pages, ExportFormat::Png, ExportScope::DrawnRegion).render();
    assert!(region.unwrap().starts_with(b"\x89PNG"));
}

#[test]
fn a_selecao_vazia_nao_se_exporta() {
    let pages = pages();
    assert!(job(&pages, ExportFormat::Svg, ExportScope::Selection)
        .render()
        .is_err());
    let one = [pages[0].doc.items[0].id];
    let svg = ExportJob {
        selection: &one,
        ..job(&pages, ExportFormat::Svg, ExportScope::Selection)
    };
    let svg = String::from_utf8(svg.render().unwrap()).unwrap();
    assert!(svg.contains("<svg"), "{}", &svg[..svg.len().min(120)]);
}

#[test]
fn nome_sugerido() {
    let mut pages = pages();
    let lang = AppLanguage::Pt;
    let one = job(&pages, ExportFormat::Pdf, ExportScope::Page);
    assert_eq!(one.file_name(lang, "motor"), "motor.pdf");
    pages.push(ProjectPage::new(2, "Comando / 24 V", Default::default()));
    let many = ExportJob {
        page: 1,
        ..job(&pages, ExportFormat::Png, ExportScope::Page)
    };
    assert_eq!(many.file_name(lang, "motor"), "motor_Comando___24_V.png");
    let all = job(&pages, ExportFormat::Pdf, ExportScope::Project);
    assert!(all.file_name(lang, "motor").ends_with(".pdf"));
    assert!(all.render().unwrap().starts_with(b"%PDF"));
}

#[test]
fn imprimir_a_folha_ou_o_projeto() {
    let mut pages = pages();
    let parts = vec![String::from(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"10\" height=\"10\"/>",
    )];
    let options = ExportOptions {
        show_terminals: true,
        ..Default::default()
    };
    // Uma folha só: imprime-se o projeto, com a lista de peças.
    let one = ExportJob::print(&pages, 0, false, options, &parts);
    assert_eq!(one.scope, ExportScope::Project);
    assert_eq!(one.parts_pages.len(), 1);
    assert!(!one.options.show_terminals);
    pages.push(ProjectPage::new(2, "Comando", Default::default()));
    let page = ExportJob::print(&pages, 1, false, options, &parts);
    assert_eq!(
        (page.scope, page.page, page.parts_pages.len()),
        (ExportScope::Page, 1, 0)
    );
    let all = ExportJob::print(&pages, 1, true, options, &parts);
    assert_eq!(all.scope, ExportScope::Project);
    assert!(all.render().unwrap().starts_with(b"%PDF"));
}

#[test]
fn cada_formato_de_exportacao_sai_bem() {
    let mut doc = build_dol_starter_preset();
    doc.title_block.title = "Potência Trifásica".into();
    let mut text = SchematicItem::new_graphic(901, 8, 24, 24, 60, 32);
    text.trailing_str = "Motor 3F".into();
    let mut arc = SchematicItem::new_graphic(905, 10, 130, 50, 160, 80);
    arc.aux_coords = [0, 180, 0, 0];
    doc.items.extend([
        text,
        SchematicItem::new_graphic(902, 1, 20, 40, 80, 40),
        SchematicItem::new_graphic(903, 2, 20, 50, 70, 70),
        SchematicItem::new_graphic(904, 3, 90, 50, 120, 80),
        arc,
    ]);
    let pages = [ProjectPage::new(1, "Potência", doc)];
    let render = |format, scope, selection: &[i32], include_cajetin| {
        ExportJob {
            pages: &pages,
            page: 0,
            format,
            scope,
            options: ExportOptions {
                include_cajetin,
                ..Default::default()
            },
            selection,
            parts_pages: &[],
        }
        .render()
    };
    for format in ExportFormat::ALL {
        let bytes = render(format, ExportScope::Page, &[], true).unwrap();
        let text = || String::from_utf8_lossy(&bytes).into_owned();
        match format {
            ExportFormat::Png => assert!(bytes.starts_with(b"\x89PNG\r\n\x1a\n")),
            ExportFormat::Jpg => assert!(bytes.starts_with(&[0xFF, 0xD8, 0xFF])),
            ExportFormat::Bmp => assert!(bytes.starts_with(b"BM")),
            ExportFormat::Pdf => assert!(bytes.starts_with(b"%PDF-")),
            ExportFormat::Svg => {
                for part in ["<svg", "Motor 3F", ">Entidade<", "Potência Trifásica"] {
                    assert!(text().contains(part), "{part}");
                }
            }
            ExportFormat::Dxf => {
                for part in ["ENTITIES", "LINE", "CIRCLE", "ARC"] {
                    assert!(text().contains(part), "{part}");
                }
            }
            ExportFormat::Cad => {
                let back = parse_cad_bytes(&bytes).expect("lê o .cad");
                assert_eq!(back.title_block.title, "Potência Trifásica");
                assert!(!back.items.is_empty());
            }
        }
    }
    // Sem o carimbo, e só o que está escolhido.
    let svg = |scope, selection: &[i32]| {
        String::from_utf8(render(ExportFormat::Svg, scope, selection, false).unwrap()).unwrap()
    };
    let plain = svg(ExportScope::Page, &[]);
    assert!(plain.contains("-Q1") && !plain.contains("Entidade:"));
    let q1 = pages[0].doc.items.iter().find(|i| i.tag == "-Q1").unwrap();
    let only = svg(ExportScope::Selection, &[q1.id]);
    assert!(only.contains("-Q1") && !only.contains("-KM1"));
    assert!(render(ExportFormat::Svg, ExportScope::Selection, &[], false).is_err());
}

#[test]
fn a_cor_da_peca_sai_no_svg() {
    let mut doc = SchematicDocument::default();
    doc.items.clear();

    let mut wire = SchematicItem::new_wire(1, 4000, 10, 10, 20, 10);
    wire.color = 0x00E53935; // Vermelho
    doc.items.push(wire);

    let mut sym = SchematicItem::new_symbol(2, 9000, 30, 30, "-KM1");
    sym.color = 0x001E88E5; // Azul
    doc.items.push(sym);

    let opts = ExportOptions {
        language: Default::default(),
        monochrome: false,
        simulation: false,
        wires: Default::default(),
        show_terminals: false,
        include_cajetin: false,
    };
    let svg = export_to_svg(&doc, None, opts);
    assert!(svg.contains(r##"stroke="#e53935""##));
    assert!(svg.contains(r##"stroke="#1e88e5""##));

    // Modo monocromático deve forçar preto #000000
    let mono_opts = ExportOptions {
        language: Default::default(),
        monochrome: true,
        simulation: false,
        wires: Default::default(),
        show_terminals: false,
        include_cajetin: false,
    };
    let mono_svg = export_to_svg(&doc, None, mono_opts);
    assert!(!mono_svg.contains(r##"stroke="#e53935""##));
    assert!(!mono_svg.contains(r##"stroke="#1e88e5""##));
}

#[test]
fn formatos_legendas_e_recorte_da_area_desenhada() {
    let mut doc = build_dol_starter_preset();
    doc.title_block.checked_by = "Inspetor QA".to_string();
    doc.title_block.signature = "RUB-01".to_string();

    // Formatos A4 Vertical / Horizontal / A3 Formato 1 e PDF 300 DPI
    doc.settings.set_page_format(PageFormat::A4Vertical);
    let svg_a4v = export_to_svg(&doc, None, ExportOptions::default());
    doc.settings.set_page_format(PageFormat::A4Horizontal);
    let svg_a4h = export_to_svg(&doc, None, ExportOptions::default());
    doc.settings.set_page_format(PageFormat::A3Format1);
    let svg_a3 = export_to_svg(&doc, None, ExportOptions::default());

    assert_ne!(svg_a4v, svg_a4h);
    assert_ne!(svg_a3, svg_a4h);
    let pdf_a3 = export_doc_to_pdf(&doc, None, ExportOptions::default()).expect("PDF A3 300 DPI");
    assert!(pdf_a3.starts_with(b"%PDF-"));

    // Estilos de Cajetín: Nenhum / Cajetín 1 / Cajetín 2
    doc.settings.set_page_format(PageFormat::A4Horizontal);
    doc.settings.set_cajetin_style(CajetinStyle::None);
    let svg_none = export_to_svg(&doc, None, ExportOptions::default());
    assert!(!svg_none.contains(">Título<"));
    assert!(!svg_none.contains("Inspetor QA"));

    doc.settings.set_cajetin_style(CajetinStyle::Cajetin1);
    let svg_c1 = export_to_svg(&doc, None, ExportOptions::default());
    assert!(svg_c1.contains(">Título<"));

    doc.settings.set_cajetin_style(CajetinStyle::Cajetin2);
    let svg_c2 = export_to_svg(&doc, None, ExportOptions::default());
    assert!(svg_c2.contains("Inspetor QA"));
    assert!(svg_c2.contains("RUB-01"));

    // Exportar região desenhada (0x8111): recorte menor que a folha inteira + PNG/BMP válidos
    let region_svg =
        export_drawn_region_to_svg(&doc, ExportOptions::default()).expect("Region SVG");
    assert!(!region_svg.contains("Inspetor QA"));
    assert!(region_svg.contains("-Q1"));
    let region_png =
        export_drawn_region_to_png(&doc, ExportOptions::default(), 0.5).expect("Region PNG");
    assert_eq!(&region_png[0..8], b"\x89PNG\r\n\x1a\n");
    let region_bmp =
        export_drawn_region_to_bmp(&doc, ExportOptions::default(), 0.5).expect("Region BMP");
    assert_eq!(&region_bmp[0..2], b"BM");
}
