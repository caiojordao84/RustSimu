//! Linhas, caixas, textos livres, tabelas e cabos.

use super::items::outline;
use super::tokens::{ink_on_dark, SheetTokens};
use super::SheetView;
use crate::base::scene::{
    Color, Font, Frame, Horizontal, LineDash, Path, Point, Size, Stroke, Text, Vector, Weight,
};
use crate::model::{GraphicLineStyle, SchematicItem};

impl<'a> SheetView<'a> {
    /// A cor que o utilizador deu a uma peça ou a um texto; no tema escuro ganha luz.
    pub fn user_color(&self, rgb: i32) -> Color {
        let rgb = [(rgb >> 16) & 0xFF, (rgb >> 8) & 0xFF, rgb & 0xFF].map(|c| c as u8);
        let [r, g, b] = if self.is_dark { ink_on_dark(rgb) } else { rgb };
        Color::from_rgb8(r, g, b)
    }

    fn resolve_graphic_color(
        &self,
        item: &SchematicItem,
        is_selected: bool,
        focus: Color,
        default: Color,
    ) -> Color {
        if is_selected {
            focus
        } else if item.color != 0 {
            self.user_color(item.color)
        } else {
            default
        }
    }

    fn graphic_stroke(color: Color, item: &SchematicItem, is_selected: bool) -> Stroke<'static> {
        let base_w = item.graphic_stroke_width();
        let width = if is_selected {
            (base_w + 0.7).max(2.0)
        } else {
            base_w
        };
        let segments: &'static [f32] = match item.graphic_line_style() {
            GraphicLineStyle::Solid => &[],
            GraphicLineStyle::Dash => &[6.0, 4.0],
            GraphicLineStyle::Dot => &[2.0, 3.0],
            GraphicLineStyle::DashDot => &[8.0, 3.0, 2.0, 3.0],
        };
        let mut stroke = Stroke::default().with_color(color).with_width(width);
        if !segments.is_empty() {
            stroke.line_dash = LineDash {
                segments,
                offset: 0,
            };
        }
        stroke
    }

    pub(super) fn draw_graphic_handles(
        &self,
        frame: &mut Frame,
        item: &SchematicItem,
        tok: &SheetTokens,
    ) {
        for (hx, hy) in [(item.x1, item.y1), (item.x2, item.y2)] {
            let pt = self.world_to_screen(hx as f32, hy as f32);
            let half = 3.5;
            let tl = Point::new(pt.x - half, pt.y - half);
            let sz = Size::new(half * 2.0, half * 2.0);
            frame.fill_rectangle(tl, sz, tok.sheet);
            frame.stroke(
                &Path::rectangle(tl, sz),
                Stroke::default().with_color(tok.focus).with_width(1.5),
            );
        }
    }

    pub(super) fn draw_graphic_line(
        &self,
        frame: &mut Frame,
        item: &SchematicItem,
        selected: bool,
    ) {
        let tok = self.tokens();
        let a = self.world_to_screen(item.x1 as f32, item.y1 as f32);
        let b = self.world_to_screen(item.x2 as f32, item.y2 as f32);
        let color = self.resolve_graphic_color(item, selected, tok.focus, tok.sheet_line);
        if (item.x1, item.y1) == (item.x2, item.y2) {
            frame.fill(&Path::circle(a, 1.8), color);
        } else {
            let stroke = Self::graphic_stroke(color, item, selected);
            frame.stroke(&Path::line(a, b), stroke);
        }
    }

    /// Enche uma forma fechada, se a peça o pede: os tipos 4 e 5 mais do que os outros.
    fn fill_graphic(&self, frame: &mut Frame, item: &SchematicItem, path: &Path) {
        if !item.graphic_has_fill() {
            return;
        }
        let tok = self.tokens();
        let color = self.resolve_graphic_color(item, false, tok.focus, tok.primary);
        let a = if matches!(item.tipo, 4 | 5) {
            0.30
        } else {
            0.12
        };
        frame.fill(path, Color { a, ..color });
    }

    /// O canto e o tamanho no ecrã de uma forma com pelo menos `least` unidades de lado.
    fn graphic_area(&self, item: &SchematicItem, least: i32) -> (Point, Size) {
        let (x, y) = (item.x1.min(item.x2) as f32, item.y1.min(item.y2) as f32);
        let w = (item.x2 - item.x1).abs().max(least) as f32;
        let h = (item.y2 - item.y1).abs().max(least) as f32;
        (
            self.world_to_screen(x, y),
            Size::new(w * self.zoom, h * self.zoom),
        )
    }

    pub(super) fn draw_graphic_rectangle(
        &self,
        frame: &mut Frame,
        item: &SchematicItem,
        selected: bool,
    ) {
        let tok = self.tokens();
        let (corner, size) = self.graphic_area(item, 2);
        let color = self.resolve_graphic_color(item, selected, tok.focus, tok.sheet_line);
        let path = if item.graphic_rounded_corners() {
            let radius = (4.0 * self.zoom)
                .min(size.width * 0.25)
                .min(size.height * 0.25);
            Path::rounded_rectangle(corner, size, radius)
        } else {
            Path::rectangle(corner, size)
        };
        self.fill_graphic(frame, item, &path);
        frame.stroke(&path, Self::graphic_stroke(color, item, selected));
    }

    pub(super) fn draw_graphic_ellipse(
        &self,
        frame: &mut Frame,
        item: &SchematicItem,
        selected: bool,
    ) {
        let tok = self.tokens();
        let path = self.graphic_ellipse(
            (item.x1 + item.x2) as f32 * 0.5,
            (item.y1 + item.y2) as f32 * 0.5,
            ((item.x2 - item.x1).abs() as f32 * 0.5).max(2.0),
            ((item.y2 - item.y1).abs() as f32 * 0.5).max(2.0),
        );
        self.fill_graphic(frame, item, &path);
        let color = self.resolve_graphic_color(item, selected, tok.focus, tok.sheet_line);
        frame.stroke(&path, Self::graphic_stroke(color, item, selected));
    }

    pub(super) fn draw_graphic_arc(&self, frame: &mut Frame, item: &SchematicItem, selected: bool) {
        let tok = self.tokens();
        let (cx, cy, rx, ry, start, sweep) = crate::model::page::graphic_arc_params(item);
        let path = if sweep.abs() >= 360.0 {
            self.graphic_ellipse(cx, cy, rx, ry)
        } else {
            const STEPS: usize = 32;
            let at = |i: usize| {
                let turn = (start + sweep * (i as f32 / STEPS as f32)).to_radians();
                self.world_to_screen(cx + rx * turn.cos(), cy - ry * turn.sin())
            };
            outline((0..=STEPS).map(at), false)
        };
        let color = self.resolve_graphic_color(item, selected, tok.focus, tok.sheet_line);
        frame.stroke(&path, Self::graphic_stroke(color, item, selected));
    }

    fn graphic_ellipse(&self, cx: f32, cy: f32, rx: f32, ry: f32) -> Path {
        const STEPS: usize = 48;
        let at = |i: usize| {
            let turn = (i as f32 / STEPS as f32) * std::f32::consts::TAU;
            self.world_to_screen(cx + rx * turn.cos(), cy - ry * turn.sin())
        };
        outline((0..STEPS).map(at), true)
    }

    pub(super) fn draw_image(&self, frame: &mut Frame, item: &SchematicItem, selected: bool) {
        let place = item.image_place();
        let picture = item
            .picture
            .as_ref()
            .and_then(|i| i.picture(place.mirrored));
        let Some(picture) = picture else {
            return self.draw_missing_image(frame, item, selected);
        };
        let center = self.world_to_screen(place.center.0, place.center.1);
        let size = Size::new(place.size.0 * self.zoom, place.size.1 * self.zoom);
        frame.with_save(|frame| {
            frame.translate(Vector::new(center.x, center.y));
            if place.turns != 0 {
                frame.rotate(place.turns as f32 * std::f32::consts::FRAC_PI_2);
            }
            frame.image(
                picture,
                Point::new(-size.width / 2.0, -size.height / 2.0),
                size,
            );
        });
        if selected {
            let (corner, size) = self.graphic_area(item, 12);
            let focus = self.tokens().focus;
            frame.stroke(
                &Path::rectangle(corner, size),
                Stroke::default().with_color(focus).with_width(1.5),
            );
        }
    }

    /// O lugar de uma imagem que não veio com o projeto, com o nome do ficheiro.
    fn draw_missing_image(&self, frame: &mut Frame, item: &SchematicItem, selected: bool) {
        let tok = self.tokens();
        let (tl, size) = self.graphic_area(item, 12);
        let border = self.resolve_graphic_color(item, selected, tok.focus, tok.primary);
        frame.fill_rectangle(tl, size, Color { a: 0.10, ..border });
        frame.stroke(
            &Path::rectangle(tl, size),
            Stroke::default()
                .with_color(border)
                .with_width(if selected { 2.0 } else { 1.2 }),
        );
        let br = Point::new(tl.x + size.width, tl.y + size.height);
        let tr = Point::new(tl.x + size.width, tl.y);
        let bl = Point::new(tl.x, tl.y + size.height);
        let faint = Stroke::default()
            .with_color(Color { a: 0.35, ..border })
            .with_width(0.8);
        frame.stroke(&Path::line(tl, br), faint);
        frame.stroke(&Path::line(tr, bl), faint);
        let label = std::path::Path::new(&item.trailing_str)
            .file_name()
            .and_then(|n| n.to_str())
            .filter(|s| !s.is_empty())
            .unwrap_or(self.language.tr("Imagem"));
        let height = (item.y2 - item.y1).abs().max(12) as f32;
        frame.fill_text(Text {
            content: format!("[IMG] {label}"),
            position: self.world_to_screen(
                item.x1.min(item.x2) as f32 + 2.0,
                item.y1.min(item.y2) as f32 + (height * 0.45),
            ),
            color: if selected { tok.focus } else { tok.text },
            size: self.letter(2.6),
            ..Text::default()
        });
    }

    /// Um texto livre ou, com `subvariant` a 1, um campo de texto com moldura.
    pub(super) fn draw_text_field(&self, frame: &mut Frame, item: &SchematicItem, selected: bool) {
        let tok = self.tokens();
        let framed = item.subvariant == 1;
        let (x, y) = if framed {
            (item.x1.min(item.x2), item.y1.min(item.y2))
        } else {
            (item.x1, item.y1)
        };
        let origin = self.world_to_screen(x as f32, y as f32);
        let angle = (item.orientation.rem_euclid(4) as f32) * std::f32::consts::FRAC_PI_2;
        let (w, h) = item.text_local_size();
        let size = Size::new(w as f32 * self.zoom, h as f32 * self.zoom);
        frame.with_save(|frame| {
            frame.translate(Vector::new(origin.x, origin.y));
            if angle != 0.0 {
                frame.rotate(angle);
            }
            let (pad_x, pad_y) = if framed {
                frame.fill_rectangle(Point::ORIGIN, size, Color { a: 0.08, ..tok.s2 });
                frame.stroke(
                    &Path::rectangle(Point::ORIGIN, size),
                    Stroke::default()
                        .with_color(if selected { tok.focus } else { tok.text2 })
                        .with_width(if selected { 1.6 } else { 1.1 }),
                );
                (1.5 * self.zoom, 1.2 * self.zoom)
            } else {
                if selected {
                    let pad = 2.0 * self.zoom * 0.5;
                    let corner = Point::new(-pad, -pad);
                    let around = Size::new(size.width + pad * 2.0, size.height + pad * 2.0);
                    let tint = Color {
                        a: 0.08,
                        ..tok.focus
                    };
                    frame.fill_rectangle(corner, around, tint);
                    frame.stroke(
                        &Path::rectangle(corner, around),
                        Stroke::default().with_color(tok.focus).with_width(1.1),
                    );
                }
                (0.0, 0.0)
            };
            let side = item.text_side();
            let text_x = pad_x + (size.width - 2.0 * pad_x) * side.share();
            let step = item.text_world_height() * 1.32 * self.zoom;
            for (row, line) in item.trailing_str.split('\n').enumerate() {
                if line.is_empty() {
                    continue;
                }
                frame.fill_text(Text {
                    content: line.to_string(),
                    position: Point::new(text_x, pad_y + (row as f32) * step),
                    horizontal_alignment: side.horizontal(),
                    color: self.resolve_graphic_color(item, selected, tok.focus, tok.text),
                    size: item.text_world_height() * self.zoom,
                    font: Font {
                        weight: if item.text_is_bold() {
                            Weight::Bold
                        } else {
                            Weight::Normal
                        },
                        ..Font::UI
                    },
                    ..Text::default()
                });
            }
        });
    }

    /// Uma tabela de peças ou um cabo, com as medidas de [`crate::sheet::parts_table`] e de
    /// [`crate::project::cables`], iguais às da exportação.
    pub(super) fn draw_computed(
        &self,
        frame: &mut Frame,
        item: &SchematicItem,
        is_selected: bool,
        tok: &SheetTokens,
    ) {
        let at = |x: f32, y: f32| self.world_to_screen(item.x1 as f32 + x, item.y1 as f32 + y);
        let (ink, soft) = match is_selected {
            true => (tok.focus, tok.focus),
            false => (tok.text, tok.text2),
        };
        let Some(table) = self.doc.tables.get(item.id) else {
            // Um cabo por desenhar mostra ao menos o traço.
            let end = at((item.x2 - item.x1) as f32, (item.y2 - item.y1) as f32);
            let line = Path::line(at(0.0, 0.0), end);
            frame.stroke(&line, Stroke::default().with_color(ink).with_width(1.1));
            return;
        };
        for &[x0, y0, x1, y1] in &table.heads {
            let size = Size::new((x1 - x0) as f32 * self.zoom, (y1 - y0) as f32 * self.zoom);
            frame.fill_rectangle(at(x0 as f32, y0 as f32), size, Color { a: 0.10, ..soft });
        }
        for &([x0, y0, x1, y1], strong) in &table.rules {
            let (color, width) = match strong {
                true => (ink, 1.1),
                false => (Color { a: 0.45, ..soft }, 0.8),
            };
            let line = Path::line(at(x0 as f32, y0 as f32), at(x1 as f32, y1 as f32));
            frame.stroke(&line, Stroke::default().with_color(color).with_width(width));
        }
        for label in &table.labels {
            frame.fill_text(Text {
                content: label.text.clone(),
                position: at(label.x, label.y),
                color: ink,
                size: label.size * self.zoom,
                horizontal_alignment: match label.right {
                    true => Horizontal::Right,
                    false => Horizontal::Left,
                },
                ..Text::default()
            });
        }
    }
}
