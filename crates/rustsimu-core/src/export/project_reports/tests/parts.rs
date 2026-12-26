//! A lista de peças com fotografias, endereços e fornecedores.

use resvg::usvg::roxmltree::Document;

use super::sheets::unzip;
use crate::export::project_reports::*;
use crate::model::parts_list::ManualLine;

/// Uma lista com fotografia, unidade e ficha técnica em algumas linhas.
fn dressed() -> (PartsList, Photos) {
    let line = |name: &str, data| ManualLine {
        description: name.into(),
        quantity: "3".into(),
        data,
    };
    let part = |model: &str| crate::model::parts_list::PartData {
        model: model.into(),
        brand: "ACME".into(),
        price: "2,50".into(),
        ..Default::default()
    };
    let link = "https://www.acme.example/ficha/A-1.pdf?lang=pt".to_string();
    let parts = PartsList {
        currency: "€".into(),
        manual: vec![
            line(
                "Calha",
                crate::model::parts_list::PartData {
                    unit: "m".into(),
                    ..part("B-2")
                },
            ),
            line(
                "Botão",
                crate::model::parts_list::PartData {
                    link,
                    ..part("A-1")
                },
            ),
            line(
                "Tampa",
                crate::model::parts_list::PartData {
                    link: "catálogo da página 3".into(),
                    ..part("C-3")
                },
            ),
        ],
        ..Default::default()
    };
    let mut jpeg = Vec::new();
    let encoder = image::codecs::jpeg::JpegEncoder::new(&mut jpeg);
    let photo = image::RgbImage::from_pixel(40, 20, image::Rgb([20, 120, 200]));
    photo.write_with_encoder(encoder).unwrap();
    let photos = Photos::from([("ACME|A-1".to_string(), std::sync::Arc::new(jpeg))]);
    (parts, photos)
}

#[test]
fn a_lista_ganha_colunas_so_quando_ha_o_que_la_por() {
    let (parts, photos) = dressed();
    let rows = crate::project::parts::build_rows_in(AppLanguage::Pt, &[], &parts);
    let titles =
        |r: &Report| -> Vec<String> { r.columns.iter().map(|c| c.title.clone()).collect() };
    let plain = parts_list(AppLanguage::Pt, &rows[2..], "€");
    assert_eq!(plain.columns.len(), 8, "{:?}", titles(&plain));
    let full = parts_list_with(AppLanguage::Pt, &rows, "€", &photos);
    assert_eq!(
        titles(&full),
        [
            "TAG",
            "Foto",
            "Descrição",
            "Quantidade",
            "Unidade",
            "Modelo",
            "Marca",
            "Preço unitário (€)",
            "Subtotal (€)",
            "Ficha técnica"
        ]
    );
    for report in [&plain, &full] {
        let width: f32 = report.columns.iter().map(|c| c.width).sum();
        assert!((width - 1043.0).abs() < 0.1, "{width}");
    }
    let rows = &full.sections[0].rows;
    let has_photo = |row: &[Cell]| matches!(row[1], Cell::Photo(Some(_)));
    assert_eq!(
        rows.iter().map(|r| has_photo(r)).collect::<Vec<_>>(),
        [false, true, false]
    );
    assert!(matches!(&rows[1][9], Cell::Link(a) if a.starts_with("https://")));
    // O que não é um endereço continua a ser texto.
    assert!(matches!(&rows[2][9], Cell::Text(t) if t == "catálogo da página 3"));
}

#[test]
fn a_fotografia_e_o_qr_code_cabem_na_linha() {
    let (parts, photos) = dressed();
    let rows = crate::project::parts::build_rows_in(AppLanguage::Pt, &[], &parts);
    let report = parts_list_with(AppLanguage::Pt, &rows, "€", &photos);
    let pages = parts_pages(AppLanguage::Pt, &report, "Quadro");
    assert_eq!(pages.len(), 1);
    let doc = Document::parse(&pages[0]).unwrap();
    let count = |tag: &str| {
        doc.descendants()
            .filter(|n| n.tag_name().name() == tag)
            .count()
    };
    assert_eq!((count("image"), count("path")), (1, 1));
    // Um endereço que não cabe num QR code não enche a página.
    let mut long = parts.clone();
    long.manual[1].data.link = format!("https://www.acme.example/{}", "a".repeat(3000));
    let rows = crate::project::parts::build_rows_in(AppLanguage::Pt, &[], &long);
    let report = parts_list_with(AppLanguage::Pt, &rows, "€", &photos);
    let pages_of_long = parts_pages(AppLanguage::Pt, &report, "Quadro");
    assert_eq!(pages_of_long.len(), 1);
    assert!(pages_of_long[0].contains("example/…"));
    // Vê-se no PDF, que é feito deste SVG.
    let pdf = crate::export::svgs_to_pdf(&pages).unwrap();
    assert!(pdf.len() > 1000);
}

#[test]
fn as_folhas_de_calculo_levam_o_endereco_e_nao_a_fotografia() {
    let (parts, photos) = dressed();
    let rows = crate::project::parts::build_rows_in(AppLanguage::Pt, &[], &parts);
    let report = parts_list_with(AppLanguage::Pt, &rows, "€", &photos);
    let csv = to_csv(AppLanguage::Pt, &report);
    let lines: Vec<&str> = csv.trim_start_matches('\u{feff}').lines().collect();
    assert!(!lines[0].contains("Foto"));
    assert!(lines[2].ends_with("ACME;2,50;7,50;https://www.acme.example/ficha/A-1.pdf?lang=pt"));
    assert_eq!(lines[4], ";;;;;;Total;22,50;");

    let files = unzip(&to_xlsx(AppLanguage::Pt, &[&report]).unwrap());
    let get = |name: &str| &files.iter().find(|f| f.0 == name).unwrap().1;
    let sheet = Document::parse(get("xl/worksheets/sheet1.xml")).unwrap();
    let formulas: Vec<_> = (sheet.descendants())
        .filter(|n| n.tag_name().name() == "f")
        .filter_map(|n| n.text())
        .collect();
    assert!(formulas.contains(&"IF(G3=\"\",\"\",C3*G3)"), "{formulas:?}");
    assert!(formulas.contains(&"SUM(H2:H4)"));
    let link = "HYPERLINK(\"https://www.acme.example/ficha/A-1.pdf?lang=pt\")";
    assert!(formulas.contains(&link));
    let styles = Document::parse(get("xl/styles.xml")).unwrap();
    let formats = (styles.descendants()).find(|n| n.tag_name().name() == "cellXfs");
    assert_eq!(formats.unwrap().children().count(), 11);
}
