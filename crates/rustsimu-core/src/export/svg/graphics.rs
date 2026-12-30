//! Linhas, formas, imagens, textos livres, tabelas e cabos.

use std::fmt::Write;

use super::{SvgSheet, FONT};
use crate::base::encoding::{encode_base64, xml_escape};
use crate::model::page::graphic_arc_params;
use crate::model::{GraphicLineStyle, SchematicItem};

impl SvgSheet<'_> {
    pub(super) fn write_graphic(&mut self, item: &SchematicItem) {
        if item.tipo == 9 {
            return self.write_image(item);
        }
        let scale = self.scale;
        let color = self.ink(item.color, "#1b2230");
        let stroke = stroke_attrs(item, &color);
        let fill = self.fill_attrs(item, &color);
        let _ = match item.tipo {
            1 => {
                let [ax, ay, bx, by] =
                    [item.x1, item.y1, item.x2, item.y2].map(|v| v as f32 * scale);
                writeln!(
                    self.out,
                    r#"  <line x1="{ax:.1}" y1="{ay:.1}" x2="{bx:.1}" y2="{by:.1}" {stroke}/>"#
                )
            }
            2 | 4 => {
                let [x, y, w, h] = self.graphic_area(item, 2);
                let corners = if item.graphic_rounded_corners() {
                    let radius = (4.0 * scale).min(w * 0.25).min(h * 0.25);
                    format!(r#" rx="{radius:.1}""#)
                } else {
                    String::new()
                };
                writeln!(
                    self.out,
                    r#"  <rect x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{h:.1}"{corners} {stroke} {fill}/>"#
                )
            }
            3 | 5 => {
                let cx = ((item.x1 + item.x2) as f32 * 0.5) * scale;
                let cy = ((item.y1 + item.y2) as f32 * 0.5) * scale;
                let rx = ((item.x2 - item.x1).abs() as f32 * 0.5).max(2.0) * scale;
                let ry = ((item.y2 - item.y1).abs() as f32 * 0.5).max(2.0) * scale;
                if (rx - ry).abs() < 0.05 {
                    writeln!(
                        self.out,
                        r#"  <circle cx="{cx:.1}" cy="{cy:.1}" r="{rx:.1}" {stroke} {fill}/>"#
                    )
                } else {
                    writeln!(
                        self.out,
                        r#"  <ellipse cx="{cx:.1}" cy="{cy:.1}" rx="{rx:.1}" ry="{ry:.1}" {stroke} {fill}/>"#
                    )
                }
            }
            10 => {
                let arc = arc(item, scale);
                writeln!(self.out, "  {arc} {stroke} fill=\"none\"/>")
            }
            _ => Ok(()),
        };
    }

    /// O canto e o tamanho em pixels de uma forma com pelo menos `least` unidades de lado.
    fn graphic_area(&self, item: &SchematicItem, least: i32) -> [f32; 4] {
        [
            item.x1.min(item.x2),
            item.y1.min(item.y2),
            (item.x2 - item.x1).abs().max(least),
            (item.y2 - item.y1).abs().max(least),
        ]
        .map(|v| v as f32 * self.scale)
    }

    fn fill_attrs(&self, item: &SchematicItem, stroke: &str) -> String {
        if !item.graphic_has_fill() {
            return r#"fill="none""#.to_string();
        }
        let color = if item.color != 0 || self.opts.monochrome {
            stroke
        } else {
            "#2563eb"
        };
        let opacity = if matches!(item.tipo, 4 | 5) {
            "0.35"
        } else {
            "0.12"
        };
        format!(r#"fill="{color}" fill-opacity="{opacity}""#)
    }

    /// Uma imagem, dentro do próprio SVG. Se o ficheiro não se lê, uma caixa com o nome dele.
    fn write_image(&mut self, item: &SchematicItem) {
        let [x, y, w, h] = self.graphic_area(item, 12);
        if let Some(data) = image_data_uri(&item.trailing_str) {
            let _ = writeln!(
                self.out,
                r#"  <image x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{h:.1}" href="{data}" preserveAspectRatio="none"/>"#
            );
            return;
        }
        let color = self.ink(item.color, "#64748b");
        let _ = writeln!(
            self.out,
            r##"  <rect x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{h:.1}" fill="#f1f5f9" stroke="{color}" stroke-width="1.0" stroke-dasharray="4,3"/>"##
        );
        let name = std::path::Path::new(&item.trailing_str)
            .file_name()
            .and_then(|n| n.to_str())
            .filter(|s| !s.is_empty())
            .unwrap_or("Imagem");
        let size = 2.6 * self.scale;
        self.text(
            (x + w * 0.5, y + h * 0.5 + size * 0.35),
            r#" text-anchor="middle""#,
            size,
            &color,
            &format!("[IMG: {}]", shortened(name, 24)),
        );
    }

    /// Uma tabela de peças ou um cabo, com as mesmas medidas do ecrã (`SheetView::draw_computed`).
    pub(super) fn write_computed(&mut self, item: &SchematicItem) {
        let Some(table) = self.doc.tables.get(item.id) else {
            return;
        };
        let scale = self.scale;
        let ink = self.pick("#000000", "#1b2230");
        let soft = self.pick("#000000", "#64748b");
        let x = |v: f32| (item.x1 as f32 + v) * scale;
        let y = |v: f32| (item.y1 as f32 + v) * scale;
        for &[x0, y0, x1, y1] in &table.heads {
            let (w, h) = ((x1 - x0) as f32 * scale, (y1 - y0) as f32 * scale);
            let _ = writeln!(
                self.out,
                r#"  <rect x="{:.1}" y="{:.1}" width="{w:.1}" height="{h:.1}" fill="{soft}" fill-opacity="0.10"/>"#,
                x(x0 as f32),
                y(y0 as f32),
            );
        }
        for &([x0, y0, x1, y1], strong) in &table.rules {
            let paint = match strong {
                true => format!(r#"stroke="{ink}" stroke-width="1.1""#),
                false => format!(r#"stroke="{soft}" stroke-opacity="0.45" stroke-width="0.8""#),
            };
            let _ = writeln!(
                self.out,
                r#"  <line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" {paint}/>"#,
                x(x0 as f32),
                y(y0 as f32),
                x(x1 as f32),
                y(y1 as f32),
            );
        }
        for label in &table.labels {
            let size = label.size * scale;
            let anchor = match label.right {
                true => r#" text-anchor="end""#,
                false => "",
            };
            let _ = writeln!(
                self.out,
                r#"  <text x="{:.1}" y="{:.1}" font-size="{size:.1}" {FONT}{anchor} fill="{ink}">{}</text>"#,
                x(label.x),
                y(label.y) + size * 0.78,
                xml_escape(&label.text),
            );
        }
    }

    /// Um texto livre ou, com `subvariant` a 1, um campo de texto com moldura.
    pub(super) fn write_text_field(&mut self, item: &SchematicItem) {
        let scale = self.scale;
        let framed = item.subvariant == 1;
        let (x, y) = if framed {
            (item.x1.min(item.x2), item.y1.min(item.y2))
        } else {
            (item.x1, item.y1)
        };
        let (x, y) = (x as f32 * scale, y as f32 * scale);
        let turned = item.orientation.rem_euclid(4) * 90;
        if turned != 0 {
            let _ = writeln!(
                self.out,
                r#"  <g transform="rotate({turned} {x:.1} {y:.1})">"#
            );
        }
        let (mut text_x, mut text_y) = (x, y);
        if framed {
            let (w, h) = item.text_local_size();
            let (w, h) = (w as f32 * scale, h as f32 * scale);
            let border = self.ink(item.color, "#475569");
            let paper = self.pick("#ffffff", "#f8fafc");
            let _ = writeln!(
                self.out,
                r#"  <rect x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{h:.1}" rx="2" fill="{paper}" stroke="{border}" stroke-width="1.0"/>"#
            );
            text_x += 1.5 * scale;
            text_y += 1.2 * scale;
        }
        if !item.trailing_str.is_empty() {
            let size = item.text_world_height() * scale;
            self.write_lines(item, text_x, text_y + size * 0.78, size);
        }
        if turned != 0 {
            self.out.push_str("  </g>\n");
        }
    }

    fn write_lines(&mut self, item: &SchematicItem, x: f32, baseline: f32, size: f32) {
        let color = self.ink(item.color, "#0f141c");
        let weight = if item.text_is_bold() {
            r#" font-weight="700""#
        } else {
            ""
        };
        let step = size * 1.32;
        for (row, line) in item.trailing_str.split('\n').enumerate() {
            let line = xml_escape(line.trim_end_matches('\r'));
            let _ = if row == 0 {
                write!(
                    self.out,
                    r#"  <text x="{x:.1}" y="{baseline:.1}" font-size="{size:.1}" {FONT}{weight} fill="{color}">{line}"#
                )
            } else {
                write!(
                    self.out,
                    r#"<tspan x="{x:.1}" dy="{step:.1}">{line}</tspan>"#
                )
            };
        }
        self.out.push_str("</text>\n");
    }
}

fn stroke_attrs(item: &SchematicItem, color: &str) -> String {
    let width = item.graphic_stroke_width();
    let dash = match item.graphic_line_style() {
        GraphicLineStyle::Solid => "",
        GraphicLineStyle::Dash => r#" stroke-dasharray="6,4""#,
        GraphicLineStyle::Dot => r#" stroke-dasharray="2,3""#,
        GraphicLineStyle::DashDot => r#" stroke-dasharray="8,3,2,3""#,
    };
    format!(r#"stroke="{color}" stroke-width="{width:.2}" stroke-linecap="round"{dash}"#)
}

/// O elemento de um arco, por fechar: um `path` ou, com a volta toda, uma elipse.
fn arc(item: &SchematicItem, scale: f32) -> String {
    let (cx, cy, rx, ry, start, sweep) = graphic_arc_params(item);
    let (rad_x, rad_y) = (rx * scale, ry * scale);
    if sweep.abs() >= 360.0 {
        let (x, y) = (cx * scale, cy * scale);
        return format!(r#"<ellipse cx="{x:.1}" cy="{y:.1}" rx="{rad_x:.1}" ry="{rad_y:.1}""#);
    }
    let at = |degrees: f32| {
        let turn = degrees.to_radians();
        (
            (cx + rx * turn.cos()) * scale,
            (cy - ry * turn.sin()) * scale,
        )
    };
    let ((sx, sy), (ex, ey)) = (at(start), at(start + sweep));
    let large = i32::from(sweep.abs() > 180.0);
    let clockwise = i32::from(sweep < 0.0);
    format!(
        r#"<path d="M {sx:.2} {sy:.2} A {rad_x:.2} {rad_y:.2} 0 {large} {clockwise} {ex:.2} {ey:.2}""#
    )
}

/// Um texto cortado com reticências, para não sair da caixa.
fn shortened(text: &str, longest: usize) -> String {
    if text.chars().count() <= longest {
        return text.to_string();
    }
    let start: String = text.chars().take(longest.saturating_sub(3)).collect();
    format!("{start}...")
}

/// A imagem em base64. PNG, JPEG e SVG vão como estão; as outras passam a PNG.
fn image_data_uri(path: &str) -> Option<String> {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return None;
    }
    if trimmed.starts_with("data:image/") {
        return Some(trimmed.to_string());
    }
    let path = std::path::Path::new(trimmed);
    let bytes = crate::base::disk::read(path).ok()?;
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let (kind, bytes) = match ext.as_str() {
        "png" => ("png", bytes),
        "jpg" | "jpeg" => ("jpeg", bytes),
        "svg" => ("svg+xml", bytes),
        _ => {
            let mut png = std::io::Cursor::new(Vec::new());
            image::load_from_memory(&bytes)
                .ok()?
                .write_to(&mut png, image::ImageFormat::Png)
                .ok()?;
            ("png", png.into_inner())
        }
    };
    Some(format!(
        "data:image/{kind};base64,{}",
        encode_base64(&bytes)
    ))
}
