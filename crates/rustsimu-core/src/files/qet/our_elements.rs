//! Os desenhos das nossas peças como elementos do `.qet`, na coleção que vai dentro do projeto.

mod catalog;
mod drawn;
mod figures;

use std::collections::HashSet;

use super::attributes::DRAWING;
use super::text::escape_xml_attr;
use super::to_diagram::{make_qet_uuid, parse_cade_native_elmt_uri};
use super::{QetElementInstance, QetProject};

pub(super) use drawn::{dynamic_text, DrawnPart};
pub(super) use figures::parts_table_description;

/// Constrói o bloco `<collection>` contendo as definições `.elmt` de todos os símbolos `cade_native`
/// utilizados nos diagramas do projeto.
pub(super) fn build_embedded_collection_xml(project: &QetProject) -> String {
    let mut needed_uris: Vec<(String, Option<QetElementInstance>)> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();

    for diag in &project.diagrams {
        for el in &diag.elements {
            if el.element_type.contains("cade_native/")
                && !project.element_definitions.contains_key(&el.element_type)
                && seen.insert(el.element_type.clone())
            {
                let sample = if el.raw_attributes.contains_key(DRAWING)
                    || el.element_type.contains("graphic_")
                {
                    Some(el.clone())
                } else {
                    None
                };
                needed_uris.push((el.element_type.clone(), sample));
            }
        }
    }

    if needed_uris.is_empty() {
        if let Some(ref raw_coll) = project.raw_collection {
            return raw_coll.clone();
        }
        return "  <collection/>\n".to_string();
    }

    let mut elements_xml = String::new();
    for (uri, sample) in &needed_uris {
        let name = uri.rsplit('/').next().unwrap_or_default();
        if name == "junction.elmt" || name == "corner.elmt" {
            elements_xml.push_str(&node_definition(uri, name == "junction.elmt"));
        } else if let (Some(el), true) = (sample, name.starts_with("type_")) {
            elements_xml.push_str(&el.raw_attributes[DRAWING]);
        } else if let Some((tipo, turned)) = parse_cade_native_elmt_uri(uri) {
            elements_xml.push_str(&catalog::definition(tipo, turned, uri));
        } else if let Some(el) = sample {
            elements_xml.push_str(&figures::definition(uri, el));
        }
    }

    if let Some(ref raw_coll) = project.raw_collection {
        if let Some(pos) = raw_coll.rfind("</collection>") {
            let mut merged = String::with_capacity(raw_coll.len() + elements_xml.len() + 256);
            merged.push_str(&raw_coll[..pos]);
            merged.push_str("    <category name=\"import\">\n");
            merged.push_str("      <category name=\"cade_native\">\n");
            merged.push_str(&elements_xml);
            merged.push_str("      </category>\n");
            merged.push_str("    </category>\n");
            merged.push_str(&raw_coll[pos..]);
            return merged;
        }
    }

    let mut out = String::with_capacity(elements_xml.len() + 512);
    out.push_str("  <collection>\n");
    out.push_str("    <category name=\"import\">\n");
    out.push_str("      <names>\n");
    out.push_str("        <name lang=\"pt\">Elementos Importados</name>\n");
    out.push_str("        <name lang=\"en\">Imported elements</name>\n");
    out.push_str("      </names>\n");
    out.push_str("      <category name=\"cade_native\">\n");
    out.push_str("        <names>\n");
    out.push_str("          <name lang=\"pt\">RustSimu / CADe Nativo</name>\n");
    out.push_str("          <name lang=\"en\">RustSimu / CADe Native</name>\n");
    out.push_str("        </names>\n");
    out.push_str(&elements_xml);
    out.push_str("      </category>\n");
    out.push_str("    </category>\n");
    out.push_str("  </collection>\n");
    out
}

/// Um elemento da coleção, com o desenho já em XML.
struct Definition<'a> {
    uri: &'a str,
    /// `terminal` nos nós e nos cantos, `simple` nas peças.
    link: &'a str,
    /// Largura, altura e o ponto de encaixe.
    size: [i32; 4],
    /// O nome em português e em inglês.
    names: [&'a str; 2],
    drawing: &'a str,
}

impl Definition<'_> {
    fn xml(&self) -> String {
        let [width, height, hotspot_x, hotspot_y] = self.size;
        let file = escape_xml_attr(self.uri.rsplit('/').next().unwrap_or_default());
        let uuid = make_qet_uuid(&format!("def_{}", self.uri));
        let [pt, en] = self.names.map(escape_xml_attr);
        let (link, drawing) = (self.link, self.drawing);
        format!(
            r#"        <element name="{file}">
          <definition version="0.80" type="element" link_type="{link}" width="{width}" height="{height}" hotspot_x="{hotspot_x}" hotspot_y="{hotspot_y}">
            <uuid uuid="{uuid}"/>
            <names>
              <name lang="pt">{pt}</name>
              <name lang="en">{en}</name>
            </names>
            <elementInformations/>
            <informations/>
            <description>
{drawing}            </description>
          </definition>
        </element>
"#
        )
    }
}

/// O tamanho de um elemento, em dezenas, com `margin` à volta do que ele ocupa.
fn frame([x0, y0, x1, y1]: [i32; 4], margin: i32) -> [i32; 4] {
    let tens = |v: i32| (v + 9) / 10 * 10;
    let hotspot_x = tens((margin - x0).max(10));
    let hotspot_y = tens((margin - y0).max(10));
    let width = tens((x1 + margin + hotspot_x).max(20));
    let height = tens((y1 + margin + hotspot_y).max(20));
    [width, height, hotspot_x, hotspot_y]
}

/// Um nó, com o ponto à vista, ou o canto de um fio.
fn node_definition(uri: &str, visible: bool) -> String {
    let mut drawing = String::new();
    if visible {
        drawing.push_str("              <circle x=\"-2\" y=\"-2\" diameter=\"4\" antialias=\"true\" style=\"line-style:normal;line-weight:normal;filling:black;color:black\"/>\n");
    }
    for side in ["n", "e", "s", "w"] {
        let uuid = make_qet_uuid(&format!("term_{uri}_dir_{side}"));
        drawing.push_str(&format!(
            "              <terminal uuid=\"{uuid}\" name=\"\" x=\"0\" y=\"0\" orientation=\"{side}\" type=\"Generic\"/>\n"
        ));
    }
    Definition {
        uri,
        link: "terminal",
        size: [10, 10, 5, 5],
        names: if visible {
            ["Juncao / Empalme", "Junction"]
        } else {
            ["Canto de Condutor", "Wire Corner"]
        },
        drawing: &drawing,
    }
    .xml()
}
