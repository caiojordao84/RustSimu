//! As formas de uma peça: o SVG dela ou os comandos do catálogo.

use super::items::outline;
use super::{SheetTokens, SheetView};
use crate::base::scene::{
    Color, Frame, Horizontal, LineDash, Path, Point, Stroke, Text, Vector, Vertical,
};
use crate::model::{transform_offset_f32, SchematicItem};
use crate::sheet::labels;
use crate::symbols::svg_symbol::{SvgFill, SvgPen, SvgShape};
use crate::symbols::{parse_vector_cmd, VectorPrimitive};

/// Com que tinta se desenha o SVG de uma peça.
#[derive(Clone, Copy)]
pub(super) struct SymbolInk {
    pub color: Color,
    pub width: f32,
    /// A cor do corpo; `None` deixa ver a folha.
    pub fill: Option<Color>,
    /// A altura da peça em unidades, para os desenhos que não vêm à nossa escala.
    pub span: f32,
}

/// As letras de um SVG, já com a tinta escolhida.
struct SvgText<'t> {
    text: &'t str,
    /// O sítio no ecrã e quanto o texto sobe dele.
    at: Point,
    offset_y: f32,
    size: f32,
    /// Em graus, no desenho.
    rotation: f32,
    /// Letras exatas ficam a meia altura das maiúsculas, como na exportação e nas peças rodadas.
    exact: bool,
    color: Color,
}

impl<'a> SheetView<'a> {
    /// Desenha uma peça pelos comandos do catálogo (`LINE,…`, `POLI,…`).
    pub(super) fn draw_symbol_primitives(
        &self,
        frame: &mut Frame,
        item: &SchematicItem,
        cmds: &[&str],
        color: Color,
        fill: Option<Color>,
    ) {
        let stroke = Stroke::default().with_color(color).with_width(1.6);
        let (ox, oy) = (item.x1 as f32, item.y1 as f32);
        let at = |x: f32, y: f32| {
            let (rx, ry) = transform_offset_f32(x, y, item.orientation);
            self.world_to_screen(ox + rx, oy + ry)
        };
        for prim in cmds.iter().filter_map(|cmd| parse_vector_cmd(cmd)) {
            let (path, closed) = match prim {
                VectorPrimitive::Line { x1, y1, x2, y2 } => {
                    let a = at(x1 as f32 / 5.0, y1 as f32 / 5.0);
                    let b = at(x2 as f32 / 5.0, y2 as f32 / 5.0);
                    (Path::line(a, b), false)
                }
                VectorPrimitive::Ellipse { x1, y1, x2, y2 } => {
                    const STEPS: usize = 48;
                    let cx = (x1 + x2) as f32 / 10.0;
                    let cy = (y1 + y2) as f32 / 10.0;
                    let rx = ((x2 - x1).abs() as f32 / 10.0).max(0.05);
                    let ry = ((y2 - y1).abs() as f32 / 10.0).max(0.05);
                    let points = (0..STEPS).map(|i| {
                        let turn = (i as f32 / STEPS as f32) * std::f32::consts::TAU;
                        at(cx + rx * turn.cos(), cy + ry * turn.sin())
                    });
                    (outline(points, true), true)
                }
                VectorPrimitive::Arc {
                    x1,
                    y1,
                    x2,
                    y2,
                    x3,
                    y3,
                    x4,
                    y4,
                } => {
                    const STEPS: usize = 24;
                    let arc = VectorPrimitive::arc_geometry(x1, y1, x2, y2, x3, y3, x4, y4);
                    let points = (0..=STEPS).map(|i| {
                        let turn = arc.start_angle - i as f32 / STEPS as f32 * arc.sweep_angle;
                        at(arc.cx + arc.rx * turn.cos(), arc.cy + arc.ry * turn.sin())
                    });
                    (outline(points, false), false)
                }
                VectorPrimitive::Polygon { pts } => {
                    let points = pts.iter().map(|&(x, y)| at(x as f32 / 5.0, y as f32 / 5.0));
                    (outline(points, true), true)
                }
                VectorPrimitive::Text { x, y, text } => {
                    let chars = text.chars().count();
                    let (cx, cy) = labels::command_text(x, y, chars, item.orientation);
                    frame.fill_text(Text {
                        content: text,
                        position: self.world_to_screen(ox + cx, oy + cy),
                        color,
                        size: labels::COMMAND_TEXT * self.zoom,
                        horizontal_alignment: Horizontal::Center,
                        vertical_alignment: Vertical::Center,
                        ..Text::default()
                    });
                    continue;
                }
            };
            if let Some(fill) = fill.filter(|_| closed) {
                frame.fill(&path, fill);
            }
            frame.stroke(&path, stroke);
        }
    }

    /// Desenha uma peça pelo SVG `drawing`. Devolve se havia desenho.
    pub(super) fn draw_svg_symbol(
        &self,
        frame: &mut Frame,
        item: &SchematicItem,
        drawing: &str,
        ink: SymbolInk,
    ) -> bool {
        let Some(parsed) = crate::symbols::svg_symbol::get_parsed_svg(drawing) else {
            return false;
        };
        if parsed.shapes.is_empty() {
            return false;
        }
        let tok = self.tokens();
        let at = |x: f32, y: f32| {
            let (lx, ly) = parsed.map_point(x, y, ink.span);
            let (rx, ry) = transform_offset_f32(lx, ly, item.orientation);
            self.world_to_screen(item.x1 as f32 + rx, item.y1 as f32 + ry)
        };
        for (shape, pen) in parsed.shapes_with_pens() {
            let (color, body) = pen_colours(tok, shape, pen, ink.color);
            let stroke = |width: f32, segments: &'static [f32]| Stroke {
                line_dash: LineDash {
                    segments,
                    offset: 0,
                },
                ..Stroke::default()
                    .with_color(color)
                    .with_width(width * pen.width)
            };
            let regular = stroke(ink.width, &[]);
            let dashes = stroke(ink.width, &[4.0, 3.0]);
            let fill_of = |fill: &SvgFill| match fill {
                SvgFill::Solid => Some(body),
                SvgFill::White => Some(ink.fill.unwrap_or(tok.sheet)),
                SvgFill::Tint => Some(ink.fill.unwrap_or(Color { a: 0.08, ..tok.ink })),
                SvgFill::None => ink.fill.filter(|_| !parsed.is_qet_native),
            };
            let (path, fill, stroke) = match shape {
                SvgShape::Line {
                    x1,
                    y1,
                    x2,
                    y2,
                    dashed,
                } => {
                    let path = Path::line(at(*x1, *y1), at(*x2, *y2));
                    (path, None, if *dashed { dashes } else { regular })
                }
                SvgShape::Polyline { points } if points.len() >= 2 => {
                    let path = outline(points.iter().map(|&(x, y)| at(x, y)), false);
                    (path, None, regular)
                }
                SvgShape::Polygon { points, fill } if !points.is_empty() => {
                    let path = outline(points.iter().map(|&(x, y)| at(x, y)), true);
                    (path, fill_of(fill), regular)
                }
                SvgShape::Circle {
                    cx,
                    cy,
                    r,
                    is_terminal: false,
                    fill,
                } => {
                    let radius = r * parsed.length_scale(ink.span) * self.zoom;
                    let path = Path::circle(at(*cx, *cy), radius.max(1.2));
                    (path, fill_of(fill), regular)
                }
                SvgShape::Ellipse {
                    cx,
                    cy,
                    rx,
                    ry,
                    fill,
                } => {
                    const STEPS: usize = 64;
                    let points = (0..STEPS).map(|i| {
                        let turn = (i as f32 / STEPS as f32) * std::f32::consts::TAU;
                        at(cx + rx * turn.cos(), cy + ry * turn.sin())
                    });
                    (outline(points, true), fill_of(fill), regular)
                }
                SvgShape::Rect {
                    x,
                    y,
                    w,
                    h,
                    dashed,
                    fill,
                } => {
                    let corners = [
                        at(*x, *y),
                        at(*x + *w, *y),
                        at(*x + *w, *y + *h),
                        at(*x, *y + *h),
                    ];
                    let stroke = match (*dashed, parsed.is_qet_native) {
                        // A caixa à volta de um aparelho importado, mais fina.
                        (true, true) => stroke((ink.width * 0.65).max(0.8), &[2.5, 2.5]),
                        (true, false) => dashes,
                        (false, _) => regular,
                    };
                    // A caixa tracejada à volta de um conjunto não se enche: tapava o que lá está.
                    let around = *dashed && *fill == SvgFill::None;
                    let fill = fill_of(fill).filter(|_| !around);
                    (outline(corners.into_iter(), true), fill, stroke)
                }
                SvgShape::Text {
                    x,
                    y,
                    text,
                    size,
                    rotation,
                    exata,
                } => {
                    let (units, top) = parsed.text_size(*size, *exata);
                    let size = units * self.zoom;
                    let text = SvgText {
                        text,
                        at: at(*x, *y),
                        offset_y: -size * top,
                        size,
                        rotation: *rotation,
                        exact: *exata,
                        color,
                    };
                    let ours = !parsed.is_qet_native;
                    self.draw_svg_text(frame, text, item.orientation, ours);
                    continue;
                }
                _ => continue,
            };
            if let Some(fill) = fill {
                frame.fill(&path, fill);
            }
            frame.stroke(&path, stroke);
        }
        true
    }

    /// Letras que fazem parte de um desenho. Numa peça nossa rodada continuam a ler-se a direito.
    fn draw_svg_text(&self, frame: &mut Frame, t: SvgText, orientation: i32, ours: bool) {
        let text = Text {
            content: t.text.to_string(),
            color: t.color,
            size: t.size,
            ..Text::default()
        };
        if orientation.rem_euclid(8) != 0 && ours {
            let ((x, y), angle) = labels::symbol_text(
                (t.at.x, t.at.y),
                t.offset_y,
                t.size,
                t.text.chars().count(),
                t.rotation,
                orientation,
            );
            frame.with_save(|f| {
                f.translate(Vector::new(x, y));
                f.rotate(angle.to_radians());
                f.fill_text(Text {
                    position: Point::ORIGIN,
                    horizontal_alignment: Horizontal::Center,
                    vertical_alignment: Vertical::Center,
                    ..text
                });
            });
            return;
        }
        let (offset_y, vertical_alignment) = if t.exact {
            (t.offset_y + 0.42 * t.size, Vertical::Center)
        } else {
            (t.offset_y, Vertical::Top)
        };
        let turned = t.rotation + 90.0 * orientation.rem_euclid(4) as f32;
        if turned.abs() > 0.1 {
            frame.with_save(|f| {
                f.translate(Vector::new(t.at.x, t.at.y));
                f.rotate(turned.to_radians());
                f.fill_text(Text {
                    position: Point::new(0.0, offset_y),
                    vertical_alignment,
                    ..text
                });
            });
        } else {
            frame.fill_text(Text {
                position: Point::new(t.at.x, t.at.y + offset_y),
                vertical_alignment,
                ..text
            });
        }
    }
}

/// A cor do traço de uma forma e a de um corpo cheio. O vínculo mecânico é mais fino e o aviso é
/// vermelho; num LED, as setas têm a cor da luz e o corpo tem-na por dentro.
fn pen_colours(tok: SheetTokens, shape: &SvgShape, pen: SvgPen, ink: Color) -> (Color, Color) {
    let line = if pen.alert { tok.danger } else { ink };
    let Some(light) = pen.light else {
        return (line, line);
    };
    let [r, g, b] = light.rgb;
    let colour = Color::from_rgb8(r, g, b);
    let body = Color {
        a: light.opacity(),
        ..colour
    };
    match shape {
        SvgShape::Polygon { .. } => (line, body),
        _ => (colour, colour),
    }
}
