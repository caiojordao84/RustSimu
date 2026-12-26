//! Os diagramas de cabos.

use resvg::usvg::roxmltree::Document;

use super::{motor, page, put, texts, with};
use crate::editing::draw_wire;
use crate::export::project_reports::*;
use crate::model::{SchematicDocument, SchematicItem};

/// Traça um cabo de `from` a `to` e devolve o número dele.
pub(super) fn cable(
    doc: &mut SchematicDocument,
    tag: &str,
    from: (i32, i32),
    to: (i32, i32),
) -> i32 {
    let id = doc.next_id();
    let tipo = crate::model::CABO;
    let mut item = SchematicItem::new_graphic(id, tipo, from.0, from.1, to.0, to.1);
    item.tag = tag.into();
    doc.items.push(item);
    id
}

#[test]
fn o_diagrama_diz_a_que_bornes_vai_cada_condutor() {
    use crate::project::cables::{change, CableChange, Marking};
    let mut pages = [motor()];
    // Um para cada lado: a régua fica em cima nos dois.
    let id = cable(&mut pages[0].doc, "-W1", (54, 135), (90, 135));
    cable(&mut pages[0].doc, "-W2", (90, 105), (54, 105));
    change(
        &mut pages,
        0,
        id,
        &CableChange::Kind("H07RV-F 4G2,5".into()),
    );
    change(&mut pages, 0, id, &CableChange::Length(Some(1850)));
    change(&mut pages, 0, id, &CableChange::Marking(Marking::Power));
    let report = with(&pages, &PartsList::default(), |p| {
        build(p, Kind::CableDiagrams)
    });
    assert_eq!(report.sections.len(), 2);
    assert_eq!(report.sections[0].title, "-W1 · H07RV-F 4G2,5 · 18,5 m");
    let rows = |n: usize| -> Vec<_> { report.sections[n].rows.iter().map(|r| texts(r)).collect() };
    let first = rows(0);
    let cores: Vec<_> = (first.iter().take(3))
        .map(|r| [0, 1, 3, 4, 7, 8].map(|c| r[c].as_str()))
        .collect();
    assert_eq!(
        cores,
        [
            ["-X1", "1", "BN", "Marrom", "-M1", "U1"],
            ["-X1", "2", "BK", "Preto", "-M1", "V1"],
            ["-X1", "3", "GY", "Cinza", "-M1", "W1"],
        ],
        "{first:#?}"
    );
    let second = rows(1);
    assert_eq!((&*second[0][0], &*second[0][7]), ("-KM1", "-X1"));

    let summary = with(&pages, &PartsList::default(), |p| build(p, Kind::Cables));
    let row = texts(&summary.sections[0].rows[0]);
    assert_eq!([&row[0], &row[1]], ["-W1", "H07RV-F 4G2,5"]);
    assert_eq!(row[3], "-M1");
    let total = summary.total.unwrap();
    assert_eq!((total.column, total.cents), (6, 1850));
    assert!(total.note.ends_with(": 1"), "{}", total.note);
}

/// O terra de dois motores vai à alimentação: o outro motor está para lá do cabo dele.
#[test]
fn o_que_esta_para_la_de_outro_cabo_nao_conta() {
    let mut doc = SchematicDocument::default();
    put(&mut doc, 3005, (30, 30), "");
    let supply = &doc.items[0];
    let earth = *crate::sim::graph::item_pin_points(supply).last().unwrap();
    let motors = [120, 180].map(|x| put(&mut doc, 1000, (x, 120), ""));
    for id in motors {
        let motor = doc.items.iter().find(|i| i.id == id).unwrap();
        let (x, y) = *crate::sim::graph::item_pin_points(motor).last().unwrap();
        draw_wire(&mut doc, 4010, earth, (x + 12, earth.1), true);
        draw_wire(&mut doc, 4010, (x + 12, earth.1), (x + 12, y), true);
        draw_wire(&mut doc, 4010, (x + 12, y), (x, y), true);
        cable(&mut doc, "", (x + 6, 90), (x + 18, 90));
    }
    let mut pages = [page("Potência", doc)];
    let ends = |pages: &[ProjectPage]| -> Vec<[String; 2]> {
        let report = with(pages, &PartsList::default(), |p| {
            build(p, Kind::CableDiagrams)
        });
        let rows = report.sections.iter().flat_map(|s| &s.rows);
        rows.map(|r| texts(r))
            .map(|r| [r[0].clone(), r[7].clone()])
            .collect()
    };
    let of = |id: i32| {
        let items = &pages[0].doc.items;
        items.iter().find(|i| i.id == id).unwrap().tag.clone()
    };
    let names = motors.map(of);
    let supply = pages[0].doc.items[0].tag.clone();
    let expected = names.clone().map(|m| [supply.clone(), m]);
    assert_eq!(ends(&pages), expected);
    // Sem alimentação, vai ao outro motor; sozinho, fica por ligar.
    pages[0].doc.items.remove(0);
    let [a, b] = names;
    assert_eq!(ends(&pages), [[b.clone(), a.clone()], [a.clone(), b]]);
    pages[0].doc.items.retain(|i| i.id != motors[1]);
    assert_eq!(ends(&pages), [["".into(), a.clone()], [a, "".into()]]);
}

#[test]
fn um_cabo_comprido_continua_na_pagina_seguinte() {
    let mut doc = SchematicDocument::default();
    for n in 0..50 {
        let x = 12 + 6 * n;
        let id = doc.next_id();
        doc.items
            .push(SchematicItem::new_wire(id, 4000, x, 30, x, 90));
    }
    cable(&mut doc, "-W1", (9, 60), (309, 60));
    cable(&mut doc, "-W2", (9, 75), (21, 75));
    let pages = [page("Sinais", doc)];
    with(&pages, &PartsList::default(), |p| {
        let report = build(p, Kind::CableDiagrams);
        assert_eq!(report.len(), 52);
        let book = layout(p, &[&report], false);
        assert_eq!(book.len(), 3);
        for page in &book {
            let Page::Report(_, svg) = page else {
                panic!("só há relatórios");
            };
            let xml = Document::parse(svg).unwrap();
            let bottoms = xml.descendants().filter(|n| n.has_tag_name("rect"));
            for n in bottoms {
                let of = |name: &str| n.attribute(name).and_then(|v| v.parse::<f32>().ok());
                let end = of("y").unwrap_or(0.0) + of("height").unwrap_or(0.0);
                assert!(end <= 794.0, "{end}");
            }
        }
    });
}
