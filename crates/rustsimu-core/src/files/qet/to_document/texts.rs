//! Textos e anotações do diagrama.

use super::super::attributes::TEXT_POINTS;
use super::super::text::parse_hex_color;
use super::super::QetInput;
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
        item.sync_text_bounds();
        item
    }
}
