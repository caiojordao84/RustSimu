//! As peças, com os bornes.

use std::collections::HashMap;

use super::super::attributes::{caption_place, common_attributes, DRAWING, TAG_AT, VALUE_AT};
use super::super::our_elements::DrawnPart;
use super::super::QetElementInstance;
use super::geometry::{pin_local_dir, rotate_dir};
use super::{make_qet_uuid, PageWriter, PinEnd};
use crate::model::SchematicItem;

/// O elemento de uma peça e como ela fica rodada.
struct Shape {
    uri: String,
    /// Quartos de volta que o outro programa lhe dá.
    turns: i32,
    /// A orientação que já vai no desenho.
    drawn: i32,
}

impl PageWriter<'_> {
    pub(super) fn add_part(&mut self, item: &SchematicItem) {
        let tipo = crate::symbols::dictionary::global_concept_dictionary()
            .resolve_for_cade_export(item)
            .unwrap_or(item.tipo);
        let foreign = item
            .qet_type
            .as_ref()
            .filter(|t| item.tipo == 20000 && tipo == 20000 && t.starts_with("embed://"));
        let drawn = (!self.foreign_scale && foreign.is_none())
            .then(|| DrawnPart::new(item, tipo, &self.ends.sides));
        let orientation = item.orientation.rem_euclid(8);
        let (uri, turns, in_drawing) = if let Some(uri) = foreign {
            (uri.clone(), item.orientation.rem_euclid(4), 0)
        } else if let Some(drawn) = &drawn {
            // Desenhada já rodada ou espelhada, para os textos ficarem direitos.
            (drawn.uri.clone(), 0, orientation)
        } else if orientation >= 4 {
            let uri = format!("embed://import/cade_native/type_{tipo}_m{orientation}.elmt");
            (uri, 0, orientation)
        } else {
            let uri = format!("embed://import/cade_native/type_{tipo}.elmt");
            (uri, orientation, 0)
        };
        let shape = Shape {
            uri,
            turns,
            drawn: in_drawing,
        };
        let uuid = item
            .qet_uuid
            .as_deref()
            .filter(|u| u.starts_with('{') && u.ends_with('}'))
            .map(|u| u.to_string())
            .unwrap_or_else(|| make_qet_uuid(&format!("diag_{}_elem_{}", self.order, item.id)));
        self.register_pins(item, tipo, &uuid, &shape, drawn.as_ref());

        let mut labels = Vec::new();
        if !item.tag.is_empty() {
            labels.push(item.tag.clone());
        }
        if !item.value.is_empty() && item.show_value != 0 {
            if labels.is_empty() {
                labels.push(String::new());
            }
            labels.push(item.value.clone());
        }
        self.diagram.elements.push(QetElementInstance {
            infos: Vec::new(),
            uuid,
            element_type: shape.uri,
            x: item.x1 as f32 * self.scale,
            y: item.y1 as f32 * self.scale,
            orientation: shape.turns,
            z: 10,
            prefix: String::new(),
            labels,
            raw_attributes: part_attributes(item, tipo, drawn),
        });
    }

    /// Guarda os bornes da peça, para os fios se ligarem a eles.
    fn register_pins(
        &mut self,
        item: &SchematicItem,
        tipo: i32,
        uuid: &str,
        shape: &Shape,
        drawn: Option<&DrawnPart>,
    ) {
        let end = |pin: usize, side| PinEnd {
            element: uuid.to_string(),
            terminal: make_qet_uuid(&format!("term_{}_pin_{pin}", shape.uri)),
            side,
        };
        if let Some(drawn) = drawn {
            for (i, pin) in drawn.pins.iter().enumerate() {
                self.pins.entry(pin.at).or_default().push(end(i, pin.side));
            }
        } else if let Some(sym) = crate::symbols::find_symbol(tipo) {
            let mut as_drawn = item.clone();
            as_drawn.tipo = tipo;
            for (i, _, at) in sym.world_pins(&as_drawn) {
                let side = pin_local_dir(&sym, sym.pins[i].conn_pos, shape.drawn);
                let side = rotate_dir(side, shape.turns);
                self.pins.entry(at).or_default().push(end(i, side));
            }
        }
    }
}

/// O que é nosso numa peça e o formato não prevê.
fn part_attributes(
    item: &SchematicItem,
    tipo: i32,
    drawn: Option<DrawnPart>,
) -> HashMap<String, String> {
    let mut attributes = common_attributes(item);
    let mut put = |name: &str, value: String| {
        attributes.insert(name.to_string(), value);
    };
    if let Some(drawn) = drawn {
        for (name, caption) in [
            (TAG_AT, &drawn.drawing.tag),
            (VALUE_AT, &drawn.drawing.value),
        ] {
            let at = caption.as_ref().map(|c| {
                let at = caption_place(c.at, c.points);
                format!("{at} {}", c.text)
            });
            put(name, at.unwrap_or_default());
        }
        put(DRAWING, drawn.definition());
    }
    put("cade_id", item.id.to_string());
    // Peça da biblioteca sem equivalente nativo: sem isto a identidade perdia-se ao gravar.
    if tipo == 20000 {
        if let Some(id) = &item.symbol_id {
            put("cade_symbol_id", id.clone());
        }
        if let Some(state) = item.symbol_state {
            put("cade_symbol_state", state.to_string());
        }
        let slug = item.qet_type.as_ref();
        if let Some(slug) = slug.filter(|t| !t.starts_with("embed://")) {
            put("cade_symbol_slug", slug.clone());
        }
    }
    put("cade_value", item.value.clone());
    put("cade_show_tag", item.show_tag.to_string());
    put("cade_show_value", item.show_value.to_string());
    for (name, value) in [
        ("cade_subvariant", item.subvariant),
        ("cade_color", item.color),
        ("cade_extra1", item.extra_int1),
        ("cade_extra2", item.extra_int2),
    ] {
        if value != 0 {
            put(name, value.to_string());
        }
    }
    put("cade_pins", item.pins.join("|"));
    if item.pin_visibility.iter().any(|&v| v != 1) {
        let shown: Vec<String> = item.pin_visibility.iter().map(|v| v.to_string()).collect();
        put("cade_pin_vis", shown.join(","));
    }
    attributes
}
