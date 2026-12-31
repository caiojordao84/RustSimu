//! As peças, as figuras e os nós.

use super::super::attributes::{read_common, turned, CABLE_KIND, CABLE_LENGTH, CABLE_NAME};
use super::super::to_diagram::parse_cade_native_elmt_uri;
use super::super::QetElementInstance;
use super::{number, PageReader};
use crate::model::SchematicItem;
use crate::symbols::dictionary::global_concept_dictionary;

impl PageReader<'_> {
    pub(super) fn read_elements(&mut self) {
        for el in &self.diag.elements {
            let uri = &el.element_type;
            if el.uuid.starts_with("node_") || uri == "junction" || uri.ends_with("/corner.elmt") {
                continue;
            }
            let item = if uri.ends_with("/junction.elmt") {
                self.junction(el)
            } else if uri.contains("cade_native/graphic_") {
                self.graphic(el)
            } else {
                self.doc.imported_uuids.insert(el.uuid.clone());
                Some(match parse_cade_native_elmt_uri(uri) {
                    Some((tipo, drawn)) => self.own_part(el, tipo, drawn),
                    None => self.foreign_part(el),
                })
            };
            if let Some(mut item) = item {
                item.qet_uuid = Some(el.uuid.clone());
                self.doc.items.push(item);
            }
        }
    }

    /// Um nó que o utilizador pôs; os outros saem dos fios.
    fn junction(&mut self, el: &QetElementInstance) -> Option<SchematicItem> {
        let explicit = el.raw_attributes.get("cade_junction");
        if el.prefix != "junction_4001" && explicit.is_none_or(|v| v != "1") {
            return None;
        }
        let (x, y) = self.to_sheet(el.x, el.y);
        Some(SchematicItem::new_junction(self.new_id(), x, y))
    }

    /// Uma figura, uma tabela ou um cabo.
    fn graphic(&mut self, el: &QetElementInstance) -> Option<SchematicItem> {
        let attributes = &el.raw_attributes;
        let number = |name: &str| number::<i32>(attributes, name);
        let tipo = number("cade_graphic_tipo")?;
        let (x1, y1) = self.to_sheet(el.x, el.y);
        let x2 = number("cade_x2").unwrap_or(x1);
        let y2 = number("cade_y2").unwrap_or(y1);
        // Arrastada no outro programa, a figura anda inteira.
        let dx = x1 - number("cade_x1").unwrap_or(x1);
        let dy = y1 - number("cade_y1").unwrap_or(y1);
        let id = self.own_id(attributes);
        let mut item = SchematicItem::new_graphic(id, tipo, x1, y1, x2 + dx, y2 + dy);
        read_common(&mut item, attributes);
        if let Some(aux) = attributes.get("cade_aux") {
            read_list(aux, ',', &mut item.aux_coords);
        }
        item.color = number("cade_color").unwrap_or(0);
        item.subvariant = number("cade_subvariant").unwrap_or(0);
        item.extra_int1 = number("cade_extra1").unwrap_or(0);
        item.extra_int2 = number("cade_extra2").unwrap_or(0);
        // O preenchimento.
        item.show_value = number("cade_show_value").unwrap_or(item.show_value);
        if item.is_cable() {
            let text = |name| attributes.get(name).cloned().unwrap_or_default();
            item.tag = (el.labels.first().cloned()).unwrap_or(text(CABLE_NAME));
            item.value = text(CABLE_KIND);
            item.length_cm = text(CABLE_LENGTH).parse().ok();
        }
        Some(item)
    }

    /// Uma peça que gravámos: o tipo dela e a orientação com que foi desenhada.
    fn own_part(&mut self, el: &QetElementInstance, tipo: i32, drawn: i32) -> SchematicItem {
        let attributes = &el.raw_attributes;
        let number = |name: &str| number::<i32>(attributes, name);
        let (x, y) = self.to_sheet(el.x, el.y);
        let orientation = turned(drawn, el.orientation);
        let id = self.own_id(attributes);
        let mut item = match crate::symbols::find_symbol(tipo) {
            Some(sym) => sym.instantiate(id, x, y, orientation),
            None => SchematicItem::new_wire(id, tipo, x, y, x, y),
        };
        item.orientation = orientation;
        if tipo == 20000 {
            item.symbol_id = attributes.get("cade_symbol_id").cloned();
            let state = attributes.get("cade_symbol_state");
            item.symbol_state = state.and_then(|s| s.chars().next());
            item.qet_type = attributes.get("cade_symbol_slug").cloned();
        }
        item.tag = el.labels.first().cloned().unwrap_or_default();
        read_common(&mut item, attributes);
        let shown = i32::from(!item.tag.is_empty());
        item.show_tag = number("cade_show_tag").unwrap_or(shown);
        if let Some(value) = attributes.get("cade_value").or_else(|| el.labels.get(1)) {
            item.value = value.clone();
        }
        let shown = i32::from(!item.value.is_empty());
        item.show_value = number("cade_show_value").unwrap_or(shown);
        for (name, field) in [
            ("cade_subvariant", &mut item.subvariant),
            ("cade_color", &mut item.color),
            ("cade_extra1", &mut item.extra_int1),
            ("cade_extra2", &mut item.extra_int2),
        ] {
            if let Some(read) = number(name) {
                *field = read;
            }
        }
        if let Some(names) = attributes.get("cade_pins") {
            for (pin, name) in item.pins.iter_mut().zip(names.split('|')) {
                *pin = name.to_string();
            }
            item.pin_visibility = [1; 9];
        }
        if let Some(shown) = attributes.get("cade_pin_vis") {
            read_list(shown, ',', &mut item.pin_visibility);
        }
        if let Some(concept) = global_concept_dictionary().get_by_cade_tipo(tipo) {
            item.concept_id = Some(concept.concept_id.clone());
        }
        item
    }

    /// Uma peça do QElectroTech, com o elemento que o ficheiro traz.
    fn foreign_part(&mut self, el: &QetElementInstance) -> SchematicItem {
        let (x, y) = self.to_sheet(el.x, el.y);
        let mut item = SchematicItem::new_wire(self.new_id(), 20000, x, y, x, y);
        item.qet_type = Some(el.element_type.clone());
        item.orientation = el.orientation;
        item.show_tag = i32::from(!el.labels.is_empty());
        item.tag = el.labels.first().cloned().unwrap_or_default();
        let definition = self.project.element_definitions.get(&el.element_type);
        if let Some(definition) = definition {
            for (i, terminal) in definition.terminals.iter().enumerate().take(9) {
                item.pins[i] = terminal.name.clone();
                item.pin_visibility[i] = 1;
            }
        }
        let name = definition.map(|d| d.name.as_str());
        let resolved =
            global_concept_dictionary().resolve_external_qet(&el.element_type, name, &item.pins);
        if let Some(resolved) = resolved {
            item.concept_id = Some(resolved.concept.concept_id.clone());
        }
        item
    }
}

/// Lê uma lista de números. Os que não se leem ficam como estavam.
fn read_list(list: &str, separator: char, out: &mut [i32]) {
    for (value, read) in out.iter_mut().zip(list.split(separator)) {
        if let Ok(read) = read.parse() {
            *value = read;
        }
    }
}
