//! As folhas de cálculo: Excel e CSV.

use std::collections::HashSet;

use resvg::usvg::roxmltree::Document;

use super::cables::cable;
use super::pages::all;
use super::{motor, with};
use crate::export::project_reports::*;
use crate::model::parts_list::ManualLine;

/// Os ficheiros de texto dentro de um zip.
pub(super) fn unzip(zip: &[u8]) -> Vec<(String, String)> {
    let files = crate::base::archive::unzip(zip).unwrap().into_iter();
    files
        .map(|(name, bytes)| (name, String::from_utf8(bytes).unwrap()))
        .collect()
}

#[test]
fn o_excel_tem_uma_folha_por_relatorio_e_o_total_em_formula() {
    let pages = [motor()];
    let mut parts = PartsList {
        currency: "€".into(),
        ..Default::default()
    };
    parts.manual.push(ManualLine {
        description: "Cabo <3G> & \"terminais\"\u{1}".into(),
        quantity: "25".into(),
        data: crate::model::parts_list::PartData {
            price: "0,80".into(),
            ..Default::default()
        },
    });
    let bytes = with(&pages, &parts, |p| {
        let reports = all(p);
        let reports: Vec<&Report> = reports.iter().collect();
        to_xlsx(AppLanguage::Pt, &reports).unwrap()
    });
    let files = unzip(&bytes);
    let get = |name: &str| &files.iter().find(|f| f.0 == name).unwrap().1;
    for (name, text) in &files {
        Document::parse(text).unwrap_or_else(|e| panic!("{name}: {e}"));
    }
    let book = Document::parse(get("xl/workbook.xml")).unwrap();
    let names: Vec<_> = (book.descendants())
        .filter(|n| n.has_tag_name("sheet") || n.tag_name().name() == "sheet")
        .map(|n| n.attribute("name").unwrap())
        .collect();
    assert_eq!(names.len(), Kind::ALL.len());
    assert_eq!(names[2], "Lista de peças");
    assert!(names.iter().all(|n| n.chars().count() <= 31));

    let strings = Document::parse(get("xl/sharedStrings.xml")).unwrap();
    let strings: Vec<_> = (strings.descendants())
        .filter(|n| n.tag_name().name() == "t")
        .map(|n| n.text().unwrap_or_default().to_string())
        .collect();
    assert!(strings.contains(&"Cabo <3G> & \"terminais\"".to_string()));
    let unique: HashSet<_> = strings.iter().collect();
    assert_eq!(unique.len(), strings.len());

    let xml = get("xl/worksheets/sheet3.xml");
    let sheet = Document::parse(xml).unwrap();
    let cell = |at: &str| {
        let found = sheet.descendants().find(|n| n.attribute("r") == Some(at));
        let found = found.unwrap_or_else(|| panic!("{at}: {xml}"));
        let child = |tag: &str| {
            let node = found.children().find(|n| n.tag_name().name() == tag)?;
            node.text().map(str::to_string)
        };
        (child("f"), child("v"))
    };
    let rows = crate::project::parts::build_rows_in(AppLanguage::Pt, &pages, &parts).len();
    let last = rows + 1;
    let (formula, value) = cell(&format!("G{last}"));
    assert_eq!(
        formula,
        Some(format!("IF(F{last}=\"\",\"\",C{last}*F{last})"))
    );
    assert_eq!(value.as_deref(), Some("20.00"));
    assert_eq!(cell(&format!("C{last}")).1.as_deref(), Some("25"));
    let total = cell(&format!("G{}", last + 1));
    assert_eq!(total.0, Some(format!("SUM(G2:G{last})")));
    assert_eq!(total.1.as_deref(), Some("20.00"));
}

#[test]
fn o_csv_junta_a_seccao_a_cada_linha() {
    let pages = [motor()];
    let csv = with(&pages, &PartsList::default(), |p| {
        to_csv(AppLanguage::Pt, &build(p, Kind::Terminals))
    });
    let lines: Vec<&str> = csv.lines().collect();
    assert_eq!(lines.len(), 4);
    let columns = lines[0].split(';').count();
    assert_eq!(columns, 7);
    for line in &lines[1..] {
        assert!(line.starts_with("-X1;-KM1:"), "{line}");
        assert_eq!(line.split(';').count(), columns);
    }
}

/// Os comprimentos são metros: não levam a moeda dos preços, nem na soma.
#[test]
fn no_excel_os_comprimentos_nao_sao_dinheiro_e_os_titulos_cabem() {
    let mut pages = [motor()];
    let id = cable(&mut pages[0].doc, "-W1", (54, 135), (90, 135));
    let item = pages[0].doc.items.iter_mut().find(|i| i.id == id).unwrap();
    item.length_cm = Some(1850);
    let parts = PartsList {
        currency: "€".into(),
        ..Default::default()
    };
    let bytes = with(&pages, &parts, |p| {
        let reports = [build(p, Kind::Cover), build(p, Kind::Cables)];
        to_xlsx(AppLanguage::Pt, &reports.iter().collect::<Vec<_>>()).unwrap()
    });
    let files = unzip(&bytes);
    let get = |name: &str| &files.iter().find(|f| f.0 == name).unwrap().1;
    let styles = Document::parse(get("xl/styles.xml")).unwrap();
    let formats = (styles.descendants()).find(|n| n.tag_name().name() == "cellXfs");
    let formats: Vec<_> = (formats.unwrap().children())
        .map(|n| n.attribute("numFmtId").unwrap())
        .collect();
    let sheet = Document::parse(get("xl/worksheets/sheet2.xml")).unwrap();
    let lengths: Vec<_> = (sheet.descendants())
        .filter(|n| n.tag_name().name() == "v" && n.text() == Some("18.50"))
        .map(|n| n.parent().unwrap().attribute("s").unwrap())
        .map(|style| formats[style.parse::<usize>().unwrap()])
        .collect();
    assert_eq!(lengths, ["4", "4"], "o cabo e o total");

    let cables = with(&pages, &parts, |p| build(p, Kind::Cables));
    let widths = sheet.descendants().filter(|n| n.tag_name().name() == "col");
    for (col, column) in widths.zip(&cables.columns) {
        let width: f32 = col.attribute("width").unwrap().parse().unwrap();
        let words = column.title.split_whitespace();
        let longest = words.map(|w| w.chars().count()).max().unwrap_or(0);
        assert!(width >= longest as f32 + 4.0, "{}", column.title);
    }

    // O número de folhas é um número.
    let cover = Document::parse(get("xl/worksheets/sheet1.xml")).unwrap();
    let mut cells = cover.descendants().filter(|n| n.tag_name().name() == "c");
    let number = cells.find(|n| n.attribute("s") == Some("9")).unwrap();
    assert_eq!(number.attribute("t"), None);
    assert_eq!(number.first_child().unwrap().text(), Some("1"));
}
