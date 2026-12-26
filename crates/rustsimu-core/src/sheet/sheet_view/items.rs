//! Cada coisa da folha, no ficheiro do que ela é.

use super::SheetView;
use crate::base::scene::{Color, Frame, Path, Point, Size, Stroke};
use crate::model::SchematicItem;
use crate::symbols::symbol_of;

impl<'a> SheetView<'a> {
    pub fn draw_item(&self, frame: &mut Frame, item: &SchematicItem) {
        let selected = self.selected_ids.contains(&item.id) || self.selected_id == Some(item.id);
        if item.is_wire() {
            return self.draw_wire(frame, item, selected);
        }
        if item.is_junction() {
            return self.draw_junction(frame, item);
        }
        let mut has_handles = true;
        match item.tipo {
            8 => return self.draw_text_field(frame, item, selected),
            1 => self.draw_graphic_line(frame, item, selected),
            // RE: 0x00439210
            2 | 4 => self.draw_graphic_rectangle(frame, item, selected),
            // RE: 0x00439290
            3 | 5 => self.draw_graphic_ellipse(frame, item, selected),
            10 => self.draw_graphic_arc(frame, item, selected),
            // RE: 0x004338f0 + Cdib.cpp
            9 => self.draw_image(frame, item, selected),
            _ if item.is_computed() => {
                self.draw_computed(frame, item, selected, &self.tokens());
                has_handles = item.is_cable();
            }
            _ => return self.draw_symbol(frame, item, selected),
        }
        if has_handles && selected && !self.sim_running {
            self.draw_graphic_handles(frame, item, &self.tokens());
        }
    }

    /// Uma peça: das bibliotecas, do catálogo elétrico ou, se já não existir, a caixa dela.
    fn draw_symbol(&self, frame: &mut Frame, item: &SchematicItem, selected: bool) {
        let from_library = item
            .symbol_id_or_slug()
            .filter(|slug| crate::symbols::svg_symbol::has_svg(slug));
        if let Some(slug) = from_library {
            self.draw_library_part(frame, item, slug, selected);
        } else if let Some(sym) = symbol_of(item) {
            self.draw_catalog_part(frame, item, sym, selected);
        } else {
            self.draw_unknown_part(frame, item, selected);
        }
    }

    /// A caixa à volta de uma peça escolhida, dos cantos `from` e `to` na folha.
    pub(super) fn draw_selection_box(&self, frame: &mut Frame, from: (f32, f32), to: (f32, f32)) {
        let focus = self.tokens().focus;
        let corner = self.world_to_screen(from.0, from.1);
        let size = Size::new((to.0 - from.0) * self.zoom, (to.1 - from.1) * self.zoom);
        frame.fill_rectangle(corner, size, Color { a: 0.10, ..focus });
        frame.stroke(
            &Path::rectangle(corner, size),
            Stroke::default().with_color(focus).with_width(1.2),
        );
    }

    /// A marca de um borne, em unidades da folha.
    pub(super) fn draw_terminal(&self, frame: &mut Frame, x: f32, y: f32) {
        let radius = (crate::model::TERMINAL_RADIUS_UNITS * self.zoom).clamp(1.2, 4.0);
        frame.stroke(
            &Path::circle(self.world_to_screen(x, y), radius),
            Stroke::default()
                .with_color(self.tokens().danger)
                .with_width(1.0),
        );
    }
}

/// Um contorno pelos pontos dados, fechado ou aberto.
pub(super) fn outline(points: impl Iterator<Item = Point>, closed: bool) -> Path {
    Path::new(|builder| {
        for (i, point) in points.enumerate() {
            if i == 0 {
                builder.move_to(point);
            } else {
                builder.line_to(point);
            }
        }
        if closed {
            builder.close();
        }
    })
}
