//! Uma folha (`diagram`): as peças, os condutores e os textos.

use std::collections::{BTreeMap, HashMap};
use std::str::FromStr;

use roxmltree::Node;

use super::super::attributes::INFO_DATA;
use super::super::parts::{INFO_BRAND, INFO_MODEL};
use super::super::text::{clean_html_text, html_color};
use super::super::{
    QetConductor, QetConductorSegment, QetDiagram, QetElementInstance, QetImage, QetInput,
};

/// Um atributo que é um número, ou `default`.
fn number<T: FromStr>(node: &Node, name: &str, default: T) -> T {
    let read = node.attribute(name).and_then(|v| v.parse().ok());
    read.unwrap_or(default)
}

fn text(node: &Node, name: &str) -> String {
    node.attribute(name).unwrap_or("").to_string()
}

fn attributes(node: &Node) -> HashMap<String, String> {
    node.attributes()
        .map(|a| (a.name().to_string(), a.value().to_string()))
        .collect()
}

fn named<'a>(node: &Node<'a, 'a>, name: &'static str) -> impl Iterator<Item = Node<'a, 'a>> {
    node.children().filter(move |c| c.tag_name().name() == name)
}

/// Faz o parse de um nó `<diagram>` individual.
pub(super) fn read<'a>(node: &Node<'a, 'a>) -> QetDiagram {
    let cols = number(node, "cols", 6);
    let colsize: f32 = number(node, "colsize", 170.0);
    let mut diagram = QetDiagram {
        order: number(node, "order", 1),
        title: text(node, "title"),
        author: text(node, "author"),
        date: text(node, "date"),
        filename: text(node, "filename"),
        uuid: text(node, "uuid"),
        rows: number(node, "rows", 8),
        cols,
        rowsize: number(node, "rowsize", 80.0),
        colsize,
        height: number(node, "height", 660.0),
        width: cols as f32 * colsize,
        raw_attributes: attributes(node),
        ..Default::default()
    };
    for child in node.children() {
        match child.tag_name().name() {
            "properties" => {
                for property in child.children().filter(|p| p.has_tag_name("property")) {
                    let name = property.attribute("name").unwrap_or("").trim();
                    if !name.is_empty() {
                        let value = property.text().unwrap_or("").trim();
                        diagram.custom.insert(name.to_string(), value.to_string());
                    }
                }
            }
            "elements" => {
                let elements = named(&child, "element").map(|e| element(&e));
                diagram.elements.extend(elements);
            }
            "conductors" => {
                let conductors = named(&child, "conductor").map(|c| conductor(&c));
                diagram.conductors.extend(conductors);
            }
            "inputs" => {
                let inputs = named(&child, "input").map(|i| input(&i));
                diagram.inputs.extend(inputs.filter(|i| !i.text.is_empty()));
            }
            "images" => {
                diagram
                    .images
                    .extend(named(&child, "image").map(|i| image(&i)));
            }
            _ => {}
        }
    }
    diagram
}

/// Uma peça, com a etiqueta, o valor, a marca e o modelo.
fn element<'a>(node: &Node<'a, 'a>) -> QetElementInstance {
    let mut raw_attributes = attributes(node);
    let mut labels = Vec::new();
    let mut infos = Vec::new();
    let mut comment = None;
    let mut add_label = |label: String| {
        if !label.is_empty() && !labels.contains(&label) {
            labels.push(label);
        }
    };
    let blocks = named(node, "elementInformations");
    for info in blocks.flat_map(|b| named(&b, "elementInformation")) {
        let written = info.text().unwrap_or("");
        match info.attribute("name") {
            Some("label") => add_label(clean_html_text(written)),
            Some("comment") => {
                let value = written.trim();
                comment = (!value.is_empty()).then(|| value.to_string());
            }
            Some(INFO_DATA) => {
                let data: BTreeMap<String, String> =
                    serde_json::from_str(written).unwrap_or_default();
                for (name, value) in data {
                    raw_attributes.entry(name).or_insert(value);
                }
            }
            Some(name @ (INFO_BRAND | INFO_MODEL)) => {
                let value = clean_html_text(written);
                if !value.is_empty() {
                    infos.push((name.to_string(), value));
                }
            }
            _ => {}
        }
    }
    for input in named(node, "input") {
        let written = input.text().or_else(|| input.attribute("text"));
        add_label(clean_html_text(written.unwrap_or("")));
    }
    // O valor mudado no outro programa conta mais do que o nosso.
    if let Some(value) = comment.filter(|_| raw_attributes.contains_key("cade_value")) {
        raw_attributes.insert("cade_value".to_string(), value);
    }
    QetElementInstance {
        infos,
        uuid: text(node, "uuid"),
        element_type: text(node, "type"),
        x: number(node, "x", 0.0),
        y: number(node, "y", 0.0),
        orientation: number(node, "orientation", 0),
        z: number(node, "z", 10),
        prefix: text(node, "prefix"),
        labels,
        raw_attributes,
    }
}

fn conductor<'a>(node: &Node<'a, 'a>) -> QetConductor {
    let given = |name: &str| node.attribute(name).map(str::to_string);
    let segments = named(node, "segment").map(|segment| QetConductorSegment {
        orientation: (segment.attribute("orientation").unwrap_or("horizontal")).to_string(),
        length: number(&segment, "length", 0.0),
    });
    QetConductor {
        element1: text(node, "element1"),
        terminal1: text(node, "terminal1"),
        element2: text(node, "element2"),
        terminal2: text(node, "terminal2"),
        color: given("color"),
        num: given("num"),
        formula: given("formula"),
        segments: segments.collect(),
        raw_attributes: attributes(node),
    }
}

/// Um texto livre, que pode vir em HTML.
fn input(node: &Node) -> QetInput {
    let raw = (node.attribute("text"))
        .or_else(|| node.text())
        .unwrap_or("");
    QetInput {
        x: number(node, "x", 0.0),
        y: number(node, "y", 0.0),
        text: clean_html_text(raw),
        font: text(node, "font"),
        rotation: number(node, "rotation", 0),
        color: html_color(raw),
        raw_attributes: attributes(node),
    }
}

fn image(node: &Node) -> QetImage {
    let written = node.text().unwrap_or("");
    QetImage {
        x: number(node, "x", 0.0),
        y: number(node, "y", 0.0),
        rotation: number::<f32>(node, "rotation", 0.0).round() as i32,
        size: number(node, "size", 1.0),
        data: written.split_whitespace().collect(),
        raw_attributes: attributes(node),
    }
}
