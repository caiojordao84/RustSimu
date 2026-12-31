//! Textos, anotações e imagens do diagrama.

use super::super::attributes::{read_common, TEXT_POINTS};
use super::super::text::parse_hex_color;
use super::super::to_diagram::{read_file, written_size, TEXT_BOX};
use super::super::{QetImage, QetInput};
use super::{number, PageReader};
use crate::files::qet_drawing::text_margin;
use crate::model::SchematicItem;

impl PageReader<'_> {
    pub(super) fn read_texts(&mut self) {
        for input in &self.diag.inputs {
            if !input.text.is_empty() {
                let text = self.text(input);
                self.doc.items.push(text);
            }
        }
    }

    fn text(&mut self, input: &QetInput) -> SchematicItem {
        let attributes = &self.diag.raw_attributes;
        let font: Vec<&str> = input.font.split(',').collect();
        let points = font.get(1).and_then(|s| s.trim().parse::<f32>().ok());
        let (dx, dy) = match points {
            Some(points) if attributes.contains_key(TEXT_POINTS) => {
                text_margin(points, input.rotation as f32)
            }
            _ => (0.0, 0.0),
        };
        let (x, y) = self.to_sheet(input.x + dx, input.y + dy);
        let mut item = SchematicItem::new_graphic(self.new_id(), 8, x, y, x, y);
        // Já sem HTML, desde que se leu o ficheiro.
        item.trailing_str = input.text.clone();
        if let Some(points) = points {
            item.set_text_world_height(if self.ours {
                let per_unit: f32 = number(attributes, TEXT_POINTS).unwrap_or(2.2);
                (points / per_unit).clamp(1.0, 16.0)
            } else {
                (points * 0.355).clamp(2.0, 16.0)
            });
        }
        let weight = font.get(4).and_then(|s| s.trim().parse::<i32>().ok());
        let bold = weight.is_some_and(|w| w >= 65) || {
            let name = input.font.to_ascii_lowercase();
            name.contains("bold")
        };
        item.set_text_bold(bold);
        item.color = input.color.as_deref().map_or(0, parse_hex_color);
        item.orientation = (input.rotation.rem_euclid(360) + 45) / 90 % 4;
        super::super::attributes::read_params(&mut item, &input.raw_attributes);
        let frame = input.raw_attributes.get(TEXT_BOX).map(|v| {
            let mut size = v.split(',').filter_map(|n| n.trim().parse::<i32>().ok());
            (size.next().unwrap_or(0), size.next().unwrap_or(0))
        });
        match frame {
            Some((w, h)) => {
                item.subvariant = 1;
                (item.x2, item.y2) = (item.x1 + w, item.y1 + h);
            }
            None => item.sync_text_bounds(),
        }
        item
    }

    pub(super) fn read_images(&mut self) {
        for image in &self.diag.images {
            if let Some(item) = self.image(image) {
                self.doc.items.push(item);
            }
        }
    }

    fn image(&mut self, image: &QetImage) -> Option<SchematicItem> {
        let file = read_file(image)?;
        let attributes = &image.raw_attributes;
        let turns = (image.rotation.rem_euclid(360) + 45) / 90 % 4;
        let (w, h) = written_size(image)?;
        let (cx, cy) = (image.x + w / 2.0, image.y + h / 2.0);
        let (mut half_w, mut half_h) = (w * image.size / 2.0, h * image.size / 2.0);
        if turns % 2 == 1 {
            std::mem::swap(&mut half_w, &mut half_h);
        }
        let (x1, y1) = self.to_sheet(cx - half_w, cy - half_h);
        let (x2, y2) = self.to_sheet(cx + half_w, cy + half_h);
        let id = self.own_id(attributes);
        let mut item = SchematicItem::new_graphic(id, 9, x1, y1, x2, y2);
        read_common(&mut item, attributes);
        // A caixa pode ser maior do que a imagem, quando não têm a mesma proporção.
        let size = attributes.get("cade_box").and_then(|v| {
            let (w, h) = v.split_once(',')?;
            Some((w.parse::<f32>().ok()?, h.parse::<f32>().ok()?))
        });
        if let Some((w, h)) = size {
            let (cx, cy) = (cx / self.scale, cy / self.scale);
            (item.x1, item.y1) = ((cx - w / 2.0).round() as i32, (cy - h / 2.0).round() as i32);
            (item.x2, item.y2) = (item.x1 + w as i32, item.y1 + h as i32);
        }
        item.orientation = match attributes.contains_key("cade_mirrored") {
            true => [4, 6, 5, 7][turns as usize],
            false => turns,
        };
        item.trailing_str = file.name().to_string();
        item.picture = Some(file);
        Some(item)
    }
}
