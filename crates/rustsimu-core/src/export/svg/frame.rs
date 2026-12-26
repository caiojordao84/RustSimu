//! A moldura da folha, as referências das zonas e a legenda.

use std::fmt::Write;

use super::{SvgSheet, FONT};
use crate::base::encoding::xml_escape;
use crate::model::title_block::Align;
use crate::project::xref::{CellGrid, MARK_SIZE};
use crate::sheet::title_block;

/// A distância da moldura à beira do papel, em unidades.
const MARGIN: f32 = 6.0;

impl SvgSheet<'_> {
    pub(super) fn write_frame(&mut self, (sheet_w, sheet_h): (f32, f32)) {
        let ink = self.pick("#000000", "#1b2230");
        let mut border = |x: &str, w: f32, h: f32| {
            let _ = writeln!(
                self.out,
                r#"  <rect x="{x}" y="{x}" width="{:.1}" height="{:.1}" fill="none" stroke="{ink}" stroke-width="1.5"/>"#,
                w * self.scale,
                h * self.scale,
            );
        };
        border("0", sheet_w, sheet_h);
        border(
            &format!("{:.1}", MARGIN * self.scale),
            sheet_w - 2.0 * MARGIN,
            sheet_h - 2.0 * MARGIN,
        );

        let cols = self.doc.settings.effective_grid_cols();
        let rows = self.doc.settings.effective_grid_rows();
        let edge = title_block::FRAME / 2.0;
        for col in 0..cols {
            let x = MARGIN + (col as f32 + 0.5) * ((sheet_w - 2.0 * MARGIN) / cols as f32);
            for y in [edge, sheet_h - edge] {
                self.write_mark(x, y, &CellGrid::col_label(col as usize));
            }
        }
        for row in 0..rows {
            let y = MARGIN + (row as f32 + 0.5) * ((sheet_h - 2.0 * MARGIN) / rows as f32);
            for x in [edge, sheet_w - edge] {
                self.write_mark(x, y, &CellGrid::row_label(row as usize));
            }
        }

        let size = (sheet_w, sheet_h);
        if let Some(block) = title_block::of(self.doc, size, self.opts.language) {
            self.write_title_block(&block);
        }
    }

    /// O número de uma coluna ou a letra de uma linha.
    fn write_mark(&mut self, x: f32, y: f32, label: &str) {
        let size = MARK_SIZE * self.scale;
        let at = (x * self.scale, y * self.scale + 0.364 * size);
        let color = self.pick("#475569", "#5c6675");
        self.text(at, r#" text-anchor="middle""#, size, color, label);
    }

    /// A legenda da folha. As medidas vêm de [`title_block::layout`].
    fn write_title_block(&mut self, block: &title_block::Layout) {
        let scale = self.scale;
        let ink = self.pick("#000000", "#1b2230");
        let line = self.pick("#94a3b8", "#cbd5e1");
        let paper = self.pick("#ffffff", "#f8fafc");
        let caption = self.pick("#475569", "#64748b");
        let value = self.pick("#000000", "#0f172a");
        let [x, y, w, h] = block.area.map(|v| v * scale);
        let out = &mut self.out;
        let _ = writeln!(
            out,
            r#"  <rect x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{h:.1}" fill="{paper}"/>"#
        );
        for rule in &block.rules {
            let [x0, y0, x1, y1] = rule.map(|v| v * scale);
            let _ = writeln!(
                out,
                r#"  <line x1="{x0:.1}" y1="{y0:.1}" x2="{x1:.1}" y2="{y1:.1}" stroke="{line}" stroke-width="1.0"/>"#
            );
        }
        let _ = writeln!(
            out,
            r#"  <rect x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{h:.1}" fill="none" stroke="{ink}" stroke-width="1.5"/>"#
        );
        for plate in &block.plates {
            let [x, y, w, h] = plate.area.map(|v| v * scale);
            let _ = writeln!(
                out,
                r#"  <image x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{h:.1}" href="{}"/>"#,
                plate.data
            );
        }
        for label in &block.labels {
            let (x, y) = (label.x * scale, label.baseline() * scale);
            let size = label.size * scale;
            let color = if label.caption { caption } else { value };
            let anchor = match label.align {
                Align::Left => "",
                Align::Center => r#" text-anchor="middle""#,
                Align::Right => r#" text-anchor="end""#,
            };
            let weight = if label.bold {
                r#" font-weight="bold""#
            } else {
                ""
            };
            let _ = writeln!(
                out,
                r#"  <text x="{x:.1}" y="{y:.1}"{anchor} font-size="{size:.2}"{weight} {FONT} fill="{color}">{}</text>"#,
                xml_escape(&label.text)
            );
        }
    }
}
