//! O índice e as páginas dos relatórios.

use std::collections::HashSet;

use resvg::usvg::roxmltree::Document;

use super::{motor, page, with};
use crate::export::project_reports::*;
use crate::model::parts_list::ManualLine;
use crate::model::SchematicDocument;

pub(super) fn all(project: &Project) -> Vec<Report> {
    Kind::ALL.iter().map(|k| build(project, *k)).collect()
}

#[test]
fn o_indice_aponta_para_as_paginas_certas() {
    // Muitas folhas, para o próprio índice ocupar mais do que uma página.
    let mut pages = vec![motor()];
    pages.extend((2..=45).map(|n| page(&format!("Folha {n}"), SchematicDocument::default())));
    with(&pages, &PartsList::default(), |p| {
        let reports = all(p);
        let reports: Vec<&Report> = reports.iter().collect();
        for sheets in [true, false] {
            let book = layout(p, &reports, sheets);
            let index: String = (book.iter())
                .filter_map(|b| match b {
                    Page::Report(Kind::Index, svg) => Some(svg.as_str()),
                    _ => None,
                })
                .collect();
            let text = |svg: &str| -> Vec<String> {
                let lines = svg.lines().filter(|l| l.starts_with("<text"));
                lines
                    .map(|l| {
                        let xml = Document::parse(l).unwrap();
                        xml.root_element().text().unwrap_or_default().to_string()
                    })
                    .collect()
            };
            let words = text(&index);
            let entry = |title: &str| -> usize {
                let at = words.iter().rposition(|w| w == title).unwrap();
                let mut after = words[at + 1..].iter();
                after.find_map(|w| w.parse().ok()).unwrap()
            };
            for kind in [Kind::Parts, Kind::Terminals, Kind::Connections] {
                let first = (book.iter())
                    .position(|b| matches!(b, Page::Report(k, _) if *k == kind))
                    .unwrap();
                assert_eq!(entry(p.lang.tr(kind.label())), first + 1, "{kind:?}");
            }
            let first = book.iter().position(|b| *b == Page::Sheet(0));
            assert_eq!(first.is_some(), sheets);
            if let Some(first) = first {
                assert_eq!(first, 3, "capa e duas páginas de índice");
                assert_eq!(entry("Folha 2"), first + 2);
            }
            // Cada página diz o seu número.
            for (i, b) in book.iter().enumerate() {
                if let Page::Report(kind, svg) = b {
                    let number = p.lang.format("Página {} / {}", &[&(i + 1), &book.len()]);
                    assert_eq!(text(svg).contains(&number), *kind != Kind::Cover);
                }
            }
        }
    });
}

#[test]
fn o_indice_mostra_o_local_e_a_funcao_se_houver() {
    let mut pages = vec![motor(), page("Comando", SchematicDocument::default())];
    let titles = |pages: &[ProjectPage]| -> Vec<String> {
        let report = with(pages, &PartsList::default(), |p| build(p, Kind::Index));
        let row = &report.sections[0].rows[1];
        assert_eq!(row.len(), report.columns.len());
        report.columns.into_iter().map(|c| c.title).collect()
    };
    assert_eq!(titles(&pages), ["Folha", "Nome", "Descrição"]);
    pages[1].doc.title_block.function = "Comando".into();
    assert_eq!(titles(&pages), ["Folha", "Função", "Nome", "Descrição"]);
    pages[0].doc.title_block.location = "Quadro".into();
    let grouped = ["Folha", "Local", "Função", "Nome", "Descrição"];
    assert_eq!(titles(&pages), grouped);
    // No PDF, com o número da página ao fim, a tabela ocupa a largura toda e não passa dela.
    with(&pages, &PartsList::default(), |p| {
        let reports = all(p);
        let book = layout(p, &reports.iter().collect::<Vec<_>>(), true);
        let index = book.iter().find_map(|b| match b {
            Page::Report(Kind::Index, svg) => Some(svg),
            _ => None,
        });
        let xml = Document::parse(index.unwrap()).unwrap();
        let ends = xml.descendants().filter_map(|n| n.attribute("x2"));
        let right = ends.map(|x| x.parse::<f32>().unwrap()).fold(0.0, f32::max);
        assert_eq!(right, 1083.0);
        assert!(xml.descendants().any(|n| n.text() == Some("Quadro")));
    });
}

#[test]
fn uma_tabela_longa_continua_na_pagina_seguinte_sem_sair_dela() {
    let mut parts = PartsList::default();
    for n in 0..60 {
        parts.manual.push(ManualLine {
            description: format!("Cabo {n} ") + &"muito comprido e flexível ".repeat(n % 7),
            quantity: "2".into(),
            ..Default::default()
        });
    }
    // Uma linha mais alta do que uma página.
    parts.manual.push(ManualLine {
        description: "x".repeat(5000),
        quantity: "1".into(),
        ..Default::default()
    });
    let pages = [motor()];
    let report = with(&pages, &parts, |p| build(p, Kind::Parts));
    let drawn = parts_pages(AppLanguage::Pt, &report, "Bomba <1> & \"2\"");
    assert!(drawn.len() > 3);
    let mut found = HashSet::new();
    let mut long = 0;
    for svg in &drawn {
        let xml = Document::parse(svg).unwrap();
        let texts = xml.descendants().filter(|n| n.has_tag_name("text"));
        for node in texts {
            let y: f32 = node.attribute("y").unwrap().parse().unwrap();
            assert!((0.0..=758.0).contains(&y), "{y}");
            let text = node.text().unwrap_or_default();
            if let Some(n) = text.strip_prefix("Cabo ") {
                found.insert(n.split(' ').next().unwrap().to_string());
            }
            if text.starts_with("xx") {
                long += text.len();
            }
        }
        assert!(svg.contains(">Descrição</text>"));
    }
    assert_eq!((found.len(), long), (60, 5000));
}

#[test]
fn cada_pagina_do_pdf_ocupa_a_folha_toda() {
    let pages = [motor(), motor()];
    let svgs = with(&pages, &PartsList::default(), |p| {
        let reports = all(p);
        let reports: Vec<&Report> = reports.iter().collect();
        let draw = |page: Page| match page {
            Page::Report(_, svg) => svg,
            Page::Sheet(i) => crate::export::export_to_svg(
                &pages[i].doc,
                None,
                crate::export::ExportOptions::default(),
            ),
        };
        let book = layout(p, &reports, true);
        book.into_iter().map(draw).collect::<Vec<_>>()
    });
    let pdf = crate::export::svgs_to_pdf(&svgs).unwrap();
    // O conteúdo de cada página: a escala e o desenho.
    let find = |from: usize, what: &[u8]| {
        let found = pdf[from..].windows(what.len()).position(|w| w == what);
        found.map(|i| from + i)
    };
    let (mut at, mut placed) = (0, 0);
    while let Some(start) = find(at, b"\nstream\n") {
        at = start + 8;
        let mut text = Vec::new();
        let mut reader = flate2::read::ZlibDecoder::new(&pdf[at..]);
        if std::io::Read::read_to_end(&mut reader, &mut text).is_err() {
            continue;
        }
        let text = String::from_utf8_lossy(&text);
        if !text.contains("/SvgSheet Do") {
            continue;
        }
        let line = text.lines().find(|l| l.ends_with(" cm")).unwrap();
        let numbers: Vec<f32> = line.split(' ').flat_map(str::parse).collect();
        assert!((800.0..843.0).contains(&numbers[0]), "{line}");
        assert!((560.0..596.0).contains(&numbers[3]), "{line}");
        placed += 1;
    }
    assert_eq!(placed, svgs.len());
}
