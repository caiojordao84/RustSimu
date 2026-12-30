//! As formas de uma peça: o SVG dela ou os comandos do catálogo, com as mesmas transformações da
//! folha (`sheet_view::parts`).

use std::borrow::Cow;
use std::fmt::Write;

use super::FONT;
use crate::base::encoding::xml_escape;
use crate::model::{transform_offset_f32, SchematicItem};
use crate::sheet::labels;
use crate::symbols::svg_symbol::{get_parsed_svg, SvgFill, SvgPen, SvgShape};
use crate::symbols::{parse_vector_cmd, VectorPrimitive};

/// Com que tinta se escreve o SVG de uma peça.
#[derive(Clone, Copy)]
pub(super) struct SymbolInk<'c> {
    pub color: &'c str,
    pub width: f32,
    /// A cor do corpo, numa lâmpada acesa.
    pub fill: Option<&'c str>,
    pub monochrome: bool,
    /// A altura da peça em unidades, para os desenhos que não vêm à nossa escala.
    pub span: f32,
}

const DASH_LINE: &str = r#" stroke-dasharray="4,3""#;
const DASH_BOX: &str = r#" stroke-dasharray="3,2""#;

/// Os pontos de um `polygon` ou `polyline`.
fn points(points: impl Iterator<Item = (f32, f32)>) -> String {
    let written: Vec<String> = points.map(|(x, y)| format!("{x:.2},{y:.2}")).collect();
    written.join(" ")
}

/// Os dois raios de uma elipse, trocados numa peça deitada.
fn turned_radii(rx: f32, ry: f32, orientation: i32) -> (f32, f32) {
    if orientation.rem_euclid(2) == 1 {
        (ry, rx)
    } else {
        (rx, ry)
    }
}

/// A cor do traço de uma forma e, no corpo aceso de um LED, a de dentro. O vínculo mecânico é mais
/// fino e o aviso é vermelho, como na folha.
fn colours_of<'a>(
    shape: &SvgShape,
    pen: SvgPen,
    ink: SymbolInk<'a>,
) -> (Cow<'a, str>, Option<String>) {
    let light = pen.light.filter(|_| !ink.monochrome);
    let body = light.map(|light| light.on_paper(light.opacity()));
    let color = match light {
        _ if pen.alert && !ink.monochrome => "#d32f2f".into(),
        // As setas têm a cor da luz.
        Some(light) if !matches!(shape, SvgShape::Polygon { .. }) => light.on_paper(1.0).into(),
        _ => ink.color.into(),
    };
    (color, body)
}

/// Escreve uma peça pelo SVG `drawing`. Devolve se havia desenho.
pub(super) fn write_drawing(
    out: &mut String,
    item: &SchematicItem,
    drawing: &str,
    ink: SymbolInk,
    scale: f32,
) -> bool {
    let Some(parsed) = get_parsed_svg(drawing) else {
        return false;
    };
    if parsed.shapes.is_empty() {
        return false;
    }
    let orientation = item.orientation;
    let at = |x: f32, y: f32| {
        let (lx, ly) = parsed.map_point(x, y, ink.span);
        let (rx, ry) = transform_offset_f32(lx, ly, orientation);
        ((item.x1 as f32 + rx) * scale, (item.y1 as f32 + ry) * scale)
    };
    for (shape, pen) in parsed.shapes_with_pens() {
        let (color, body) = colours_of(shape, pen, ink);
        let color = color.as_ref();
        let stroke = format!(
            r#"stroke="{color}" stroke-width="{:.2}""#,
            ink.width * pen.width
        );
        let fill_of = |fill: &SvgFill| match fill {
            SvgFill::Solid => body.as_deref().unwrap_or(color),
            SvgFill::White => ink.fill.unwrap_or("#ffffff"),
            SvgFill::Tint => ink.fill.unwrap_or("#f1f5f9"),
            SvgFill::None if parsed.is_qet_native => "none",
            SvgFill::None => ink.fill.unwrap_or("none"),
        };
        let _ = match shape {
            SvgShape::Line {
                x1,
                y1,
                x2,
                y2,
                dashed,
            } => {
                let ((ax, ay), (bx, by)) = (at(*x1, *y1), at(*x2, *y2));
                let dash = if *dashed { DASH_LINE } else { "" };
                writeln!(
                    out,
                    r#"  <line x1="{ax:.2}" y1="{ay:.2}" x2="{bx:.2}" y2="{by:.2}" {stroke}{dash}/>"#
                )
            }
            SvgShape::Polyline { points: line } if line.len() >= 2 => {
                let line = points(line.iter().map(|&(x, y)| at(x, y)));
                writeln!(out, r#"  <polyline points="{line}" {stroke} fill="none"/>"#)
            }
            SvgShape::Polygon {
                points: outline,
                fill,
            } if !outline.is_empty() => {
                let outline = points(outline.iter().map(|&(x, y)| at(x, y)));
                let fill = fill_of(fill);
                writeln!(
                    out,
                    r#"  <polygon points="{outline}" {stroke} fill="{fill}"/>"#
                )
            }
            SvgShape::Circle {
                cx,
                cy,
                r,
                is_terminal: false,
                fill,
            } => {
                let (x, y) = at(*cx, *cy);
                let radius = (*r * parsed.length_scale(ink.span) * scale).max(1.2);
                let fill = fill_of(fill);
                writeln!(
                    out,
                    r#"  <circle cx="{x:.2}" cy="{y:.2}" r="{radius:.2}" {stroke} fill="{fill}"/>"#
                )
            }
            SvgShape::Ellipse {
                cx,
                cy,
                rx,
                ry,
                fill,
            } => {
                let (x, y) = at(*cx, *cy);
                let k = parsed.length_scale(ink.span) * scale;
                let (rx, ry) = turned_radii(*rx * k, *ry * k, orientation);
                let fill = fill_of(fill);
                writeln!(
                    out,
                    r#"  <ellipse cx="{x:.2}" cy="{y:.2}" rx="{rx:.2}" ry="{ry:.2}" {stroke} fill="{fill}"/>"#
                )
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
                let corners = points(corners.into_iter());
                // A caixa tracejada à volta de um conjunto não se enche, como na folha.
                let around = *dashed && *fill == SvgFill::None;
                let fill = if around { "none" } else { fill_of(fill) };
                let dash = if *dashed { DASH_BOX } else { "" };
                writeln!(
                    out,
                    r#"  <polygon points="{corners}" {stroke} fill="{fill}"{dash}/>"#
                )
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
                let size = units * scale;
                let text = SymbolText {
                    text,
                    at: at(*x, *y),
                    offset_y: -size * top,
                    size,
                    rotation: *rotation,
                    color,
                };
                text.write(out, orientation, !parsed.is_qet_native)
            }
            _ => Ok(()),
        };
    }
    true
}

/// As letras de um SVG, já com a tinta escolhida.
struct SymbolText<'t> {
    text: &'t str,
    /// O sítio em pixels e quanto o texto sobe dele.
    at: (f32, f32),
    offset_y: f32,
    size: f32,
    /// Em graus, no desenho.
    rotation: f32,
    color: &'t str,
}

impl SymbolText<'_> {
    /// Numa peça nossa rodada, as letras continuam a ler-se a direito.
    fn write(&self, out: &mut String, orientation: i32, ours: bool) -> std::fmt::Result {
        let (size, color) = (self.size, self.color);
        let text = xml_escape(self.text);
        if orientation.rem_euclid(8) != 0 && ours {
            let ((x, y), angle) = labels::symbol_text(
                self.at,
                self.offset_y,
                size,
                self.text.chars().count(),
                self.rotation,
                orientation,
            );
            return writeln!(
                out,
                r#"  <text transform="translate({x:.2}, {y:.2}) rotate({angle:.1})" y="{:.2}" text-anchor="middle" font-size="{size:.1}" {FONT} fill="{color}">{text}</text>"#,
                size * 0.36,
            );
        }
        let (x, y) = self.at;
        let turned = self.rotation + 90.0 * orientation.rem_euclid(4) as f32;
        let baseline = size * 0.78;
        if turned.abs() > 0.1 {
            writeln!(
                out,
                r#"  <text transform="translate({x:.2}, {y:.2}) rotate({turned:.1})" y="{:.2}" font-size="{size:.1}" {FONT} fill="{color}">{text}</text>"#,
                self.offset_y + baseline,
            )
        } else {
            writeln!(
                out,
                r#"  <text x="{x:.2}" y="{:.2}" font-size="{size:.1}" {FONT} fill="{color}">{text}</text>"#,
                y + self.offset_y + baseline,
            )
        }
    }
}

/// Escreve uma peça pelos comandos do catálogo (`LINE,…`, `POLI,…`), com a âncora em `origin`.
pub(in crate::export) fn write_primitives(
    out: &mut String,
    origin: (i32, i32),
    orientation: i32,
    cmds: &[&str],
    color: &str,
    scale: f32,
) {
    let (ox, oy) = (origin.0 as f32, origin.1 as f32);
    let at = |x: f32, y: f32| {
        let (rx, ry) = transform_offset_f32(x, y, orientation);
        ((ox + rx) * scale, (oy + ry) * scale)
    };
    let stroke = format!(r#"stroke="{color}" stroke-width="1.6""#);
    for prim in cmds.iter().filter_map(|cmd| parse_vector_cmd(cmd)) {
        let _ = match prim {
            VectorPrimitive::Line { x1, y1, x2, y2 } => {
                let (ax, ay) = at(x1 as f32 / 5.0, y1 as f32 / 5.0);
                let (bx, by) = at(x2 as f32 / 5.0, y2 as f32 / 5.0);
                writeln!(
                    out,
                    r#"  <line x1="{ax:.2}" y1="{ay:.2}" x2="{bx:.2}" y2="{by:.2}" {stroke}/>"#
                )
            }
            VectorPrimitive::Ellipse { x1, y1, x2, y2 } => {
                let (x, y) = at((x1 + x2) as f32 / 10.0, (y1 + y2) as f32 / 10.0);
                let rx = ((x2 - x1).abs() as f32 / 10.0).max(0.05);
                let ry = ((y2 - y1).abs() as f32 / 10.0).max(0.05);
                let (rx, ry) = turned_radii(rx, ry, orientation);
                writeln!(
                    out,
                    r#"  <ellipse cx="{x:.2}" cy="{y:.2}" rx="{:.2}" ry="{:.2}" {stroke} fill="none"/>"#,
                    rx * scale,
                    ry * scale,
                )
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
                let arc = VectorPrimitive::arc_geometry(x1, y1, x2, y2, x3, y3, x4, y4);
                let (sx, sy) = at(arc.start_x, arc.start_y);
                let (ex, ey) = at(arc.end_x, arc.end_y);
                let (rx, ry) = turned_radii(arc.rx, arc.ry, orientation);
                // Uma peça espelhada percorre o arco ao contrário.
                let mirrored = i32::from(orientation.rem_euclid(8) >= 4);
                writeln!(
                    out,
                    r#"  <path d="M {sx:.2} {sy:.2} A {:.2} {:.2} 0 {} {mirrored} {ex:.2} {ey:.2}" {stroke} fill="none"/>"#,
                    rx * scale,
                    ry * scale,
                    i32::from(arc.large_arc),
                )
            }
            VectorPrimitive::Polygon { pts } => {
                let outline = points(pts.iter().map(|&(x, y)| at(x as f32 / 5.0, y as f32 / 5.0)));
                writeln!(
                    out,
                    r#"  <polygon points="{outline}" {stroke} fill="none"/>"#
                )
            }
            VectorPrimitive::Text { x, y, text } => {
                let size = labels::COMMAND_TEXT * scale;
                let (cx, cy) = labels::command_text(x, y, text.chars().count(), orientation);
                writeln!(
                    out,
                    r#"  <text x="{:.2}" y="{:.2}" text-anchor="middle" font-size="{size:.1}" {FONT} fill="{color}">{}</text>"#,
                    (ox + cx) * scale,
                    (oy + cy) * scale + size * 0.36,
                    xml_escape(&text),
                )
            }
        };
    }
}
