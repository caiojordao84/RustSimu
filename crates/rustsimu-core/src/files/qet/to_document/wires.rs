//! Condutores (cabos elétricos).

use std::collections::HashMap;

use super::super::attributes::{describe_wire, read_common, read_strokes};
use super::super::text::parse_hex_color;
use super::super::{QetConductor, QetElementInstance};
use super::{number, PageReader};
use crate::model::{transform_offset_f32, SchematicItem};

impl PageReader<'_> {
    pub(super) fn read_wires(&mut self) {
        let diag = self.diag;
        let elements: HashMap<&str, &QetElementInstance> =
            diag.elements.iter().map(|e| (&e.uuid[..], e)).collect();
        for (idx, cond) in diag.conductors.iter().enumerate() {
            let ends = (
                elements.get(&cond.element1[..]),
                elements.get(&cond.element2[..]),
            );
            let (Some(first), Some(second)) = ends else {
                continue;
            };
            let from = self.terminal_place(first, &cond.terminal1);
            let to = self.terminal_place(second, &cond.terminal2);
            let mut wires = self.route(cond, from, to);

            let uuid = format!("cond_{idx}");
            self.doc.imported_uuids.insert(uuid.clone());
            let color = cond.color.as_deref().map_or(0, parse_hex_color);
            for wire in &mut wires {
                wire.color = if self.ours { 0 } else { color };
                wire.qet_uuid = Some(uuid.clone());
                read_common(wire, &cond.raw_attributes);
                read_strokes(wire, &cond.raw_attributes);
            }
            describe_wire(&mut wires, cond);
            self.doc.items.append(&mut wires);
        }
    }

    /// Onde fica um borne, em pontos do ficheiro.
    fn terminal_place(&self, el: &QetElementInstance, terminal: &str) -> (f32, f32) {
        let key = (el.element_type.clone(), terminal.to_string());
        let (x, y) = (self.project.terminal_coords.get(&key).copied()).unwrap_or((0.0, 0.0));
        let (dx, dy) = transform_offset_f32(x, y, el.orientation);
        (el.x + dx, el.y + dy)
    }

    /// Os troços de um condutor.
    fn route(
        &mut self,
        cond: &QetConductor,
        from: (f32, f32),
        to: (f32, f32),
    ) -> Vec<SchematicItem> {
        let tipo = self.wire_type(cond);
        let (start, end) = (self.to_sheet(from.0, from.1), self.to_sheet(to.0, to.1));
        let mut points = vec![start];
        if !cond.segments.is_empty() {
            let (mut x, mut y) = (from.0 / self.scale, from.1 / self.scale);
            for segment in &cond.segments {
                if segment.orientation == "horizontal" {
                    x += segment.length / self.scale;
                } else {
                    y += segment.length / self.scale;
                }
                points.push((x.round() as i32, y.round() as i32));
            }
            // Segmento final de alinhamento com terminal 2 se houver pequeno arredondamento
            points.push(end);
            points.dedup();
        } else if start.0 == end.0 || start.1 == end.1 {
            // Reta única direta
            let id = number(&cond.raw_attributes, "cade_id").unwrap_or_else(|| self.new_id());
            let wire = SchematicItem::new_wire(id, tipo, start.0, start.1, end.0, end.1);
            return vec![wire];
        } else {
            // Rota ortogonal padrão em L (Manhattan)
            points.extend([(end.0, start.1), end]);
        }
        let pieces = points.windows(2).map(|ends| {
            let ((x1, y1), (x2, y2)) = (ends[0], ends[1]);
            SchematicItem::new_wire(self.new_id(), tipo, x1, y1, x2, y2)
        });
        pieces.collect()
    }

    /// O tipo de um fio: o que lhe demos ou o que a cor dele indica.
    fn wire_type(&self, cond: &QetConductor) -> i32 {
        if let Some(tipo) = number(&cond.raw_attributes, "cade_tipo") {
            return tipo;
        }
        match cond.color.as_deref().map_or(0, parse_hex_color) {
            0xFF0000 => 4003,              // DC+ (Vermelho)
            0x010101 | 0xAA5500 => 4004,   // DC- / Terra / Marrom automotivo
            0x0000FF if self.ours => 4009, // Neutro
            0x00AA00 if self.ours => 4010, // PE
            _ => 4000,
        }
    }
}
