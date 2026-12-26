//! O papel, a grelha, a moldura e a legenda.

use super::SheetView;
use crate::base::scene::{
    Color, Font, Frame, Horizontal, LineDash, Path, Point, Size, Stroke, Text, Vertical, Weight,
};
use crate::model::title_block::Align;
use crate::model::{GRID_MODULE_UNITS, SUB_GRID_UNITS};
use crate::project::xref::{sheet_dimensions, CellGrid, MARK_SIZE};
use crate::sheet::title_block;

impl<'a> SheetView<'a> {
    pub fn draw_sheet_and_cajetin(&self, frame: &mut Frame) {
        // Folha A4 na escala nativa `.cad` (ex: 330 x 240) ou dimensões personalizadas / QET
        let sheet = sheet_dimensions(self.doc);
        self.draw_paper(frame, sheet);
        if self.show_grid {
            self.draw_grid(frame, sheet);
        }
        if self.show_text_grid {
            self.draw_text_grid(frame, sheet);
        }
        // Moldura externa e interna da folha A4
        let border = Stroke::default()
            .with_color(self.tokens().sheet_line)
            .with_width(1.5);
        for (margin, (w, h)) in [(0.0, sheet), (6.0, (sheet.0 - 12.0, sheet.1 - 12.0))] {
            let size = Size::new(w * self.zoom, h * self.zoom);
            let corner = self.world_to_screen(margin, margin);
            frame.stroke(&Path::rectangle(corner, size), border);
        }
        self.draw_cells(frame, sheet);
        if self.show_cajetin {
            if let Some(block) = title_block::of(self.doc, sheet, self.language) {
                self.draw_title_block(frame, &block, border);
            }
        }
    }

    /// A folha, com a sombra dela.
    fn draw_paper(&self, frame: &mut Frame, (sheet_w, sheet_h): (f32, f32)) {
        let p0 = self.world_to_screen(0.0, 0.0);
        let size = Size::new(sheet_w * self.zoom, sheet_h * self.zoom);
        let chosen = self.doc.settings.sheet_bg_color.map(|c| {
            let channel = |shift: u32| ((c >> shift) & 0xFF) as u8;
            Color::from_rgb8(channel(16), channel(8), channel(0))
        });
        frame.fill_rectangle(
            Point::new(p0.x + 4.0, p0.y + 4.0),
            size,
            Color::from_rgba(0.0, 0.0, 0.0, 0.22),
        );
        frame.fill_rectangle(p0, size, chosen.unwrap_or(self.tokens().sheet));
    }

    /// Uma linha de cima a baixo da moldura.
    fn stroke_down(&self, frame: &mut Frame, x: f32, sheet_h: f32, stroke: Stroke<'_>) {
        let (a, b) = (
            self.world_to_screen(x, 6.0),
            self.world_to_screen(x, sheet_h - 6.0),
        );
        frame.stroke(&Path::line(a, b), stroke);
    }

    /// Uma linha de um lado ao outro da moldura.
    fn stroke_across(&self, frame: &mut Frame, y: f32, sheet_w: f32, stroke: Stroke<'_>) {
        let (a, b) = (
            self.world_to_screen(6.0, y),
            self.world_to_screen(sheet_w - 6.0, y),
        );
        frame.stroke(&Path::line(a, b), stroke);
    }

    /// Grade de linhas suaves conforme densidade selecionada (Módulo 4 mm / Meio Módulo 2 mm)
    fn draw_grid(&self, frame: &mut Frame, (sheet_w, sheet_h): (f32, f32)) {
        let color = self.tokens().grid;
        let step = self.grid_density.step();
        let half = SUB_GRID_UNITS as i32;
        // As peças encaixam de 3 em 3 unidades em qualquer densidade: com espaço no ecrã, as
        // linhas intermédias também se veem, senão uma peça encaixada parece desalinhada.
        let spacing = if half as f32 * self.zoom >= 7.0 {
            half
        } else {
            step
        };
        let stroke_at = |v: i32| {
            let (alpha, width) = if v % step != 0 {
                (0.3, 0.6)
            } else if v % (GRID_MODULE_UNITS as i32) == 0 {
                (1.0, 1.0)
            } else {
                (0.45, 0.7)
            };
            let a = color.a * alpha;
            Stroke::default()
                .with_color(Color { a, ..color })
                .with_width(width)
        };
        let lines = |limit: f32| {
            (spacing..)
                .step_by(spacing as usize)
                .take_while(move |v| (*v as f32) < limit)
        };
        for x in lines(sheet_w - 6.0) {
            self.stroke_down(frame, x as f32, sheet_h, stroke_at(x));
        }
        for y in lines(sheet_h - 6.0) {
            self.stroke_across(frame, y as f32, sheet_w, stroke_at(y));
        }
    }

    /// Grelha fina adicional para alinhamento de textos e legendas
    fn draw_text_grid(&self, frame: &mut Frame, (sheet_w, sheet_h): (f32, f32)) {
        let color = Color {
            a: 0.16,
            ..self.tokens().primary
        };
        let stroke = Stroke::default().with_color(color).with_width(0.6);
        let lines = |limit: f32| {
            std::iter::successors(Some(8.0_f32), |v| Some(v + 2.0)).take_while(move |v| *v < limit)
        };
        for x in lines(sheet_w - 6.0) {
            self.stroke_down(frame, x, sheet_h, stroke);
        }
        for y in lines(sheet_h - 6.0) {
            self.stroke_across(frame, y, sheet_w, stroke);
        }
    }

    /// Referências dinâmicas de colunas (1..cols) e linhas (A..rows)
    fn draw_cells(&self, frame: &mut Frame, (sheet_w, sheet_h): (f32, f32)) {
        let tok = self.tokens();
        let cells = CellGrid::of(self.doc);
        if self.show_cell_bounds {
            let color = Color {
                a: 0.28,
                ..tok.sheet_line
            };
            let mut stroke = Stroke::default().with_color(color).with_width(0.8);
            stroke.line_dash = LineDash {
                segments: &[3.0, 3.0],
                offset: 0,
            };
            for col in 1..cells.cols {
                self.stroke_down(frame, cells.col_edge(col), sheet_h, stroke);
            }
            for row in 1..cells.rows {
                self.stroke_across(frame, cells.row_edge(row), sheet_w, stroke);
            }
        }
        // Os números e as letras ao meio das margens, dos dois lados, como na folha impressa.
        let mut mark = |content: String, x: f32, y: f32| {
            frame.fill_text(Text {
                content,
                position: self.world_to_screen(x, y),
                color: tok.text2,
                size: MARK_SIZE * self.zoom,
                horizontal_alignment: Horizontal::Center,
                vertical_alignment: Vertical::Center,
                ..Text::default()
            });
        };
        let margin = title_block::FRAME / 2.0;
        for col in 0..cells.cols {
            for y in [margin, sheet_h - margin] {
                mark(CellGrid::col_label(col), cells.col_center(col), y);
            }
        }
        for row in 0..cells.rows {
            for x in [margin, sheet_w - margin] {
                mark(CellGrid::row_label(row), x, cells.row_center(row));
            }
        }
    }

    /// A legenda. Está medida em unidades da folha: aqui só se multiplica pela escala, para as
    /// letras ocuparem sempre a mesma parte das caixas.
    fn draw_title_block(&self, frame: &mut Frame, block: &title_block::Layout, border: Stroke<'_>) {
        let tok = self.tokens();
        let sized = |w: f32, h: f32| Size::new(w * self.zoom, h * self.zoom);
        let [x, y, w, h] = block.area;
        let corner = self.world_to_screen(x, y);
        frame.fill_rectangle(corner, sized(w, h), tok.s1);
        let thin = border.with_width(1.0);
        for [x0, y0, x1, y1] in &block.rules {
            let (a, b) = (
                self.world_to_screen(*x0, *y0),
                self.world_to_screen(*x1, *y1),
            );
            frame.stroke(&Path::line(a, b), thin);
        }
        frame.stroke(&Path::rectangle(corner, sized(w, h)), border);
        for plate in &block.plates {
            let [x, y, w, h] = plate.area;
            let at = self.world_to_screen(x, y);
            frame.image(plate.picture.clone(), at, sized(w, h));
        }
        for label in &block.labels {
            frame.fill_text(Text {
                content: label.text.clone(),
                position: self.world_to_screen(label.x, label.y),
                color: if label.caption { tok.text2 } else { tok.text },
                size: label.size * self.zoom,
                font: Font {
                    weight: if label.bold {
                        Weight::Bold
                    } else {
                        Weight::Normal
                    },
                    ..Font::default()
                },
                horizontal_alignment: match label.align {
                    Align::Left => Horizontal::Left,
                    Align::Center => Horizontal::Center,
                    Align::Right => Horizontal::Right,
                },
                vertical_alignment: Vertical::Center,
            });
        }
    }
}
