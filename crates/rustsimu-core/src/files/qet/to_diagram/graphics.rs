//! Os textos, as figuras, a tabela de peças e os cabos.

use super::super::attributes::{
    caption_place, common_attributes, CABLE_KIND, CABLE_LENGTH, CABLE_NAME, DRAWING, TAG_AT,
};
use super::super::our_elements::parts_table_description;
use super::super::text::format_hex_color;
use super::super::{QetElementInstance, QetInput};
use super::{images, make_qet_uuid, PageWriter};
use crate::files::qet_drawing::{self, POINTS, SCALE};
use crate::model::SchematicItem;

impl PageWriter<'_> {
    pub(super) fn add_text(&mut self, item: &SchematicItem) {
        let turn = item.orientation.rem_euclid(4) * 90;
        let (points, (dx, dy)) = if self.foreign_scale {
            let points = (item.text_world_height() / 0.355).round().clamp(6.0, 48.0);
            (points, (0.0, 0.0))
        } else {
            let points = item.text_world_height() * POINTS;
            (points, qet_drawing::text_margin(points, turn as f32))
        };
        let points = qet_drawing::number(points);
        let weight = if item.text_is_bold() { 75 } else { 50 };
        self.diagram.inputs.push(QetInput {
            x: item.x1 as f32 * self.scale - dx,
            y: item.y1 as f32 * self.scale - dy,
            text: item.trailing_str.clone(),
            font: format!("Sans Serif,{points},-1,5,{weight},0,0,0,0,0"),
            rotation: turn,
            color: (item.color != 0).then(|| format_hex_color(item.color)),
            raw_attributes: images::text_attributes(item),
        });
    }

    pub(super) fn add_graphic(&mut self, item: &SchematicItem) {
        let order = self.order;
        let table = item
            .is_computed()
            .then(|| self.doc.tables.get(item.id))
            .flatten();
        let drawing = match table {
            Some(table) => Some(parts_table_description(table, &item.tag)),
            None if item.is_vector_graphic() => Some(qet_drawing::of(item).xml),
            None => None,
        };
        // O desenho muda com o que se edita: cada um tem a sua definição, para não ficar a
        // do ficheiro que se abriu.
        let version = drawing.as_ref().map_or(String::new(), |d| {
            format!("_{}", make_qet_uuid(d).trim_matches(['{', '}']))
        });
        let mut attributes = common_attributes(item);
        let mut put = |name: &str, value: String| attributes.insert(name.to_string(), value);
        for (name, value) in [
            ("cade_id", item.id),
            ("cade_graphic_tipo", item.tipo),
            ("cade_x1", item.x1),
            ("cade_y1", item.y1),
            ("cade_x2", item.x2),
            ("cade_y2", item.y2),
            ("cade_color", item.color),
            ("cade_subvariant", item.subvariant),
            ("cade_extra1", item.extra_int1),
            ("cade_extra2", item.extra_int2),
            ("cade_show_value", item.show_value),
        ] {
            put(name, value.to_string());
        }
        put("cade_aux", item.aux_coords.map(|v| v.to_string()).join(","));
        if let Some(drawing) = drawing {
            put(DRAWING, drawing);
        }
        if item.is_cable() {
            // O nome é um texto do elemento, que se pode mudar no outro programa.
            let name = table.and_then(|t| t.labels.iter().find(|l| l.text == item.tag));
            let at = name.map(|l| caption_place((l.left() * SCALE, l.y * SCALE), l.size * POINTS));
            put(TAG_AT, at.unwrap_or_default());
            put(CABLE_NAME, item.tag.clone());
            put(CABLE_KIND, item.value.clone());
            if let Some(cm) = item.length_cm {
                put(CABLE_LENGTH, cm.to_string());
            }
        }
        // O nome do cabo leva também a marca e o modelo da lista de peças.
        let name = item.is_cable().then(|| item.tag.clone());
        self.diagram.elements.push(QetElementInstance {
            infos: Vec::new(),
            uuid: make_qet_uuid(&format!("diag_{order}_graphic_{}", item.id)),
            element_type: format!(
                "embed://import/cade_native/graphic_{order}_{}{version}.elmt",
                item.id
            ),
            x: item.x1 as f32 * self.scale,
            y: item.y1 as f32 * self.scale,
            orientation: 0,
            z: 1,
            prefix: String::new(),
            labels: name.into_iter().collect(),
            raw_attributes: attributes,
        });
    }
}
