//! A janela "Exportar": cada formato e alcance dá um ficheiro com o cabeçalho certo, e o
//! nome sugerido vem do projeto e da folha. As regras (`ExportJob`) estão no núcleo e
//! servem o Iced e a aplicação Slint.

use std::path::Path;

use cade_simu_rs::export::{ExportFormat, ExportJob, ExportOptions, ExportScope};
use cade_simu_rs::i18n::AppLanguage;
use cade_simu_rs::io::load_project;
use cade_simu_rs::model::ProjectPage;

fn pages() -> Vec<ProjectPage> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("Projetos/Partida Direta.toml");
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
