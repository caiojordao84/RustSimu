//! As figuras, a tabela de peças e os cabos.

use super::super::attributes::DRAWING;
use super::super::text::escape_xml_attr;
use super::super::QetElementInstance;
use super::{frame, Definition};
use crate::files::qet_drawing::{number, POINTS};
use crate::model::tables::Table;

/// O desenho da tabela de peças ou do cabo, como a definição de um elemento (5 pontos por unidade).
pub(in crate::files::qet) fn parts_table_description(table: &Table, name: &str) -> String {
    let mut out = String::new();
    for ([x0, y0, x1, y1], _) in &table.rules {
        let [x0, y0, x1, y1] = [x0, y0, x1, y1].map(|v| v * 5);
        out.push_str(&format!(
            "              <line x1=\"{x0}\" y1=\"{y0}\" x2=\"{x1}\" y2=\"{y1}\" end1=\"none\" end2=\"none\" length1=\"1.5\" length2=\"1.5\" style=\"line-style:normal;line-weight:thin;filling:none;color:black\" antialias=\"false\"/>\n"
        ));
    }
    let mut named = name.is_empty();
    for label in &table.labels {
        // O nome do cabo é a etiqueta do elemento.
        if !named && label.text == name {
            named = true;
            continue;
        }
        let (x, y) = (label.left() * 5.0, (label.y + label.size * 0.78) * 5.0);
        let points = number(label.size * POINTS);
        out.push_str(&format!(
            "              <text x=\"{x:.1}\" y=\"{y:.1}\" text=\"{}\" font=\"Sans Serif,{points},-1,5,50,0,0,0,0,0\" rotation=\"0\" color=\"#000000\"/>\n",
            escape_xml_attr(&label.text)
        ));
    }
    out
}

/// Uma linha, uma caixa ou uma elipse com as medidas que `el` leva.
pub(super) fn definition(uri: &str, el: &QetElementInstance) -> String {
    let read = |name: &str| el.raw_attributes.get(name)?.parse::<i32>().ok();
    let side = |name: &str| read(name).unwrap_or(0) * 5;
    let (dx, dy) = (
        side("cade_x2") - side("cade_x1"),
        side("cade_y2") - side("cade_y1"),
    );
    let line = match read("cade_extra1") {
        Some(1) => "dashed",
        Some(2) => "dotted",
        Some(3) => "dashdotted",
        _ => "normal",
    };
    let style = format!("style=\"line-style:{line};line-weight:normal;filling:none;color:black\"");
    let (x, y, w, h) = (dx.min(0), dy.min(0), dx.abs().max(2), dy.abs().max(2));
    let drawing = match read("cade_graphic_tipo").unwrap_or(2) {
        _ if el.raw_attributes.contains_key(DRAWING) => el.raw_attributes[DRAWING].clone(),
        crate::model::TABELA_DE_PECAS | crate::model::CABO => String::new(),
        1 => format!(
            "              <line x1=\"0\" y1=\"0\" x2=\"{dx}\" y2=\"{dy}\" end1=\"none\" end2=\"none\" length1=\"1.5\" length2=\"1.5\" {style} antialias=\"false\"/>\n"
        ),
        3 => format!(
            "              <ellipse x=\"{x}\" y=\"{y}\" width=\"{w}\" height=\"{h}\" {style} antialias=\"true\"/>\n"
        ),
        _ => format!(
            "              <rect x=\"{x}\" y=\"{y}\" rx=\"0\" ry=\"0\" width=\"{w}\" height=\"{h}\" {style} antialias=\"false\"/>\n"
        ),
    };
    Definition {
        uri,
        link: "simple",
        size: frame([x, y, dx.max(0), dy.max(0)], 10),
        names: ["Anotacao Vetorial", "Vector Annotation"],
        drawing: &drawing,
    }
    .xml()
}
