//! O texto XML de um `.qet`.

use std::collections::HashMap;

use super::attributes::{
    own_attributes, FUNCTION, INFO_DATA, LOCATION, PAGES_PROPERTY, PARTS_PROPERTY, REVISION,
    SECTION, SHOW_NUM, SYMBOLS_PROPERTY, TAG_AT, TEMPLATE, TITLE_BLOCKS_PROPERTY, VALUE_AT,
};
use super::our_elements::{build_embedded_collection_xml, dynamic_text};
use super::text::{escape_xml_attr, html_text, to_qet_date};
use super::to_diagram::make_qet_uuid;
use super::{
    PageData, QetConductor, QetDiagram, QetElementInstance, QetImage, QetInput, QetProject,
};
use crate::model::title_block::Template;

/// Serializa um `QetProject` em uma string XML válida do QElectroTech.
pub fn serialize_qet_xml(project: &QetProject) -> String {
    let mut xml = String::with_capacity(64 * 1024);
    xml.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    xml.push_str(&format!(
        "<project title=\"{}\" version=\"{}\">\n",
        escape_xml_attr(&project.title),
        escape_xml_attr(&project.version)
    ));
    write_properties(&mut xml, project);
    for diagram in &project.diagrams {
        write_diagram(&mut xml, diagram);
    }

    // Embute ou estende a coleção (<collection>) com definições completas (.elmt)
    let collection = build_embedded_collection_xml(project);
    xml.push_str(&collection);
    if !collection.ends_with('\n') {
        xml.push('\n');
    }

    xml.push_str("</project>\n");
    xml
}

/// ` nome="valor"`, com o espaço antes.
fn attribute(name: &str, value: &str) -> String {
    format!(" {name}=\"{}\"", escape_xml_attr(value))
}

/// Os atributos `names` que o ficheiro ou a peça tiver, por essa ordem.
fn kept(attributes: &HashMap<String, String>, names: &[&str]) -> String {
    let one = |name: &&str| Some(attribute(name, attributes.get(*name)?));
    names.iter().filter_map(one).collect()
}

/// O que é nosso no projeto, em propriedades, e os modelos de legenda.
fn write_properties(xml: &mut String, project: &QetProject) {
    let pages: Vec<PageData> = (project.diagrams.iter())
        .filter_map(QetDiagram::page_data)
        .collect();
    let used = |name: &String| {
        (project.diagrams.iter()).any(|d| d.raw_attributes.get(TEMPLATE) == Some(name))
    };
    let came = |name: &String| project.raw_title_blocks.iter().any(|(n, _)| n == name);
    let ours: Vec<&Template> = (project.title_blocks.iter())
        .filter(|t| used(&t.name) && !came(&t.name))
        .collect();
    let all = [
        (
            PARTS_PROPERTY,
            (!project.parts.is_empty()).then(|| serde_json::to_string(&project.parts)),
        ),
        (
            PAGES_PROPERTY,
            (!pages.is_empty()).then(|| serde_json::to_string(&pages)),
        ),
        (
            SYMBOLS_PROPERTY,
            (!project.symbols.is_empty()).then(|| serde_json::to_string(&project.symbols)),
        ),
        (
            TITLE_BLOCKS_PROPERTY,
            (!ours.is_empty()).then(|| serde_json::to_string(&ours)),
        ),
    ];
    let properties: String = all
        .into_iter()
        .filter_map(|(name, json)| {
            let json = escape_xml_attr(&json?.ok()?);
            Some(format!(
                "    <property name=\"{name}\" show=\"0\">{json}</property>\n"
            ))
        })
        .collect();
    if properties.is_empty() {
        xml.push_str("  <properties/>\n");
    } else {
        xml.push_str(&format!("  <properties>\n{properties}  </properties>\n"));
    }

    let raw = project.raw_title_blocks.iter().map(|(_, xml)| xml.clone());
    let written = ours
        .iter()
        .map(|t| crate::sheet::title_block::to_titleblock(t));
    let templates: Vec<String> = raw.chain(written).collect();
    if !templates.is_empty() {
        let all = templates.join("\n");
        xml.push_str(&format!(
            "  <titleblocktemplates>\n{all}\n  </titleblocktemplates>\n"
        ));
    }
    xml.push_str("  <newdiagrams/>\n");
}

/// Uma folha.
fn write_diagram(xml: &mut String, diagram: &QetDiagram) {
    let own = &diagram.raw_attributes;
    let mut extra = kept(own, &["cade_scale"]);
    if own.get("cade_entity").is_some_and(|e| !e.is_empty()) {
        extra.push_str(&kept(own, &["cade_entity"]));
    }
    extra.push_str(&kept(own, &["cade_pin_grid"]));
    let read = |name: &str| own.get(name).map(String::as_str);
    for (name, value) in [
        ("folio", read("folio").unwrap_or("%id/%total")),
        ("uuid", &diagram.uuid),
        (LOCATION, read(LOCATION).unwrap_or_default()),
        (FUNCTION, read(FUNCTION).unwrap_or_default()),
        (REVISION, read(REVISION).unwrap_or_default()),
        (TEMPLATE, read(TEMPLATE).unwrap_or_default()),
    ] {
        if !value.is_empty() {
            extra.push_str(&attribute(name, value));
        }
    }
    xml.push_str(&format!(
        "  <diagram order=\"{}\" title=\"{}\" author=\"{}\" date=\"{}\" filename=\"{}\" rows=\"{}\" cols=\"{}\" rowsize=\"{:.1}\" colsize=\"{:.1}\" height=\"{:.1}\" displayrows=\"true\" displaycols=\"true\"{extra}>\n",
        diagram.order,
        escape_xml_attr(&diagram.title),
        escape_xml_attr(&diagram.author),
        escape_xml_attr(&to_qet_date(&diagram.date)),
        escape_xml_attr(&diagram.filename),
        diagram.rows,
        diagram.cols,
        diagram.rowsize,
        diagram.colsize,
        diagram.height
    ));
    if !diagram.custom.is_empty() {
        xml.push_str("    <properties>\n");
        for (name, value) in &diagram.custom {
            let (name, value) = (escape_xml_attr(name), escape_xml_attr(value));
            xml.push_str(&format!(
                "      <property name=\"{name}\" show=\"1\">{value}</property>\n"
            ));
        }
        xml.push_str("    </properties>\n");
    }
    xml.push_str("    <elements>\n");
    for element in &diagram.elements {
        write_element(xml, element);
    }
    xml.push_str("    </elements>\n");
    xml.push_str("    <conductors>\n");
    for conductor in &diagram.conductors {
        write_conductor(xml, conductor);
    }
    xml.push_str("    </conductors>\n");
    xml.push_str("    <inputs>\n");
    for input in &diagram.inputs {
        write_input(xml, input);
    }
    xml.push_str("    </inputs>\n");
    if !diagram.images.is_empty() {
        xml.push_str("    <images>\n");
        for image in &diagram.images {
            write_image(xml, image);
        }
        xml.push_str("    </images>\n");
    }
    xml.push_str("  </diagram>\n");
}

/// Uma peça, com as informações e os textos dela.
fn write_element(xml: &mut String, el: &QetElementInstance) {
    let own = own_attributes(&el.raw_attributes);
    let prefix = if el.prefix.is_empty() {
        String::new()
    } else {
        attribute("prefix", &el.prefix)
    };
    let extra: String = own.iter().map(|(name, v)| attribute(name, v)).collect();
    xml.push_str(&format!(
        "      <element type=\"{}\" x=\"{:.1}\" y=\"{:.1}\" orientation=\"{}\" uuid=\"{}\" z=\"{}\" freezeLabel=\"false\"{prefix}{extra}>\n",
        escape_xml_attr(&el.element_type),
        el.x,
        el.y,
        el.orientation,
        escape_xml_attr(&el.uuid),
        el.z
    ));

    let label = |i: usize| el.labels.get(i).filter(|l| !l.is_empty());
    let mut infos: Vec<(&str, &str, i32)> = Vec::new();
    if let Some(tag) = label(0) {
        infos.push(("formula", tag, 1));
        infos.push(("label", tag, 1));
        if let Some(value) = label(1) {
            infos.push(("comment", value, 1));
        }
        infos.extend(el.infos.iter().map(|(n, v)| (n.as_str(), v.as_str(), 1)));
    }
    let data = serde_json::to_string(&own).unwrap_or_default();
    if !own.is_empty() {
        infos.push((INFO_DATA, &data, 0));
    }
    if !infos.is_empty() {
        xml.push_str("        <elementInformations>\n");
        for (name, value, show) in infos {
            xml.push_str(&format!(
                "          <elementInformation name=\"{}\" show=\"{show}\">{}</elementInformation>\n",
                escape_xml_attr(name),
                escape_xml_attr(value)
            ));
        }
        xml.push_str("        </elementInformations>\n");
    }

    let texts: String = [(TAG_AT, "label"), (VALUE_AT, "comment")]
        .into_iter()
        .zip(0..)
        .filter_map(|((place, kind), line)| {
            let text = label(line as usize)?;
            let uuid = make_qet_uuid(&format!("dyn_inst_{}_{kind}", el.uuid));
            let place = el.raw_attributes.get(place);
            Some(dynamic_text(&uuid, place, line, kind, text))
        })
        .collect();
    if !texts.is_empty() {
        xml.push_str("        <dynamic_texts>\n");
        xml.push_str(&texts);
        xml.push_str("        </dynamic_texts>\n");
    }
    for label in &el.labels {
        xml.push_str(&format!(
            "        <input text=\"{}\" />\n",
            escape_xml_attr(label)
        ));
    }
    xml.push_str("      </element>\n");
}

/// Um condutor, com os troços dele.
fn write_conductor(xml: &mut String, cond: &QetConductor) {
    let raw = &cond.raw_attributes;
    let mut extra = String::new();
    if let Some(color) = &cond.color {
        extra.push_str(&attribute("color", color));
    }
    if let Some(num) = &cond.num {
        extra.push_str(&attribute("num", num));
        extra.push_str(&attribute("formula", num));
    }
    let first = ["cade_tipo", "cade_id"];
    extra.push_str(&kept(raw, &first));
    extra.push_str(&kept(raw, &["style"]));
    for (name, value) in own_attributes(raw) {
        if !first.contains(&name.as_str()) {
            extra.push_str(&attribute(&name, &value));
        }
    }
    extra.push_str(&kept(
        raw,
        &[SECTION, "cable", "bicolor", "color2", "dash-size"],
    ));
    let numsize = escape_xml_attr(raw.get("numsize").map_or("6", |n| n.as_str()));
    let show_num = i32::from(raw.get(SHOW_NUM).is_none_or(|shown| shown != "0"));
    xml.push_str(&format!(
        "      <conductor element1=\"{}\" terminal1=\"{}\" element2=\"{}\" terminal2=\"{}\" type=\"multi\" condsize=\"1\" x=\"0\" y=\"0\" displaytext=\"{show_num}\" onetextperfolio=\"0\" numsize=\"{numsize}\" vertirotatetext=\"270\" horizrotatetext=\"0\"{extra}>\n",
        escape_xml_attr(&cond.element1),
        escape_xml_attr(&cond.terminal1),
        escape_xml_attr(&cond.element2),
        escape_xml_attr(&cond.terminal2),
    ));
    for segment in &cond.segments {
        xml.push_str(&format!(
            "        <segment orientation=\"{}\" length=\"{:.4}\"/>\n",
            escape_xml_attr(&segment.orientation),
            segment.length
        ));
    }
    xml.push_str("        <sequentialNumbers/>\n");
    xml.push_str("      </conductor>\n");
}

/// Um texto livre.
fn write_input(xml: &mut String, input: &QetInput) {
    let font = if input.font.is_empty() {
        String::new()
    } else {
        attribute("font", &input.font)
    };
    let own = own_attributes(&input.raw_attributes);
    let extra: String = own.iter().map(|(name, v)| attribute(name, v)).collect();
    xml.push_str(&format!(
        "      <input x=\"{:.1}\" y=\"{:.1}\" text=\"{}\"{font} rotation=\"{}\"{extra}/>\n",
        input.x,
        input.y,
        escape_xml_attr(&html_text(&input.text, input.color.as_deref())),
        input.rotation
    ));
}

fn write_image(xml: &mut String, image: &QetImage) {
    let own = own_attributes(&image.raw_attributes);
    let extra: String = own.iter().map(|(name, v)| attribute(name, v)).collect();
    xml.push_str(&format!(
        "      <image x=\"{:.3}\" y=\"{:.3}\" z=\"0\" rotation=\"{}\" size=\"{}\" is_movable=\"1\"{extra}>{}</image>\n",
        image.x, image.y, image.rotation, image.size, image.data
    ));
}
