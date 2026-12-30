//! Escrever as formas de um desenho em SVG.

use std::fmt::Write;

use super::{Point, Sketch, BASE_WIDTH};
use crate::symbols::svg_symbol::{SvgFill, SvgPen, SvgShape};

impl Sketch {
    /// O ficheiro `.svg`, com as medidas e o cabeçalho dos nossos.
    pub fn write(&self) -> String {
        let (x0, y0, x1, y1) = self.area();
        // Um arco lido e escrito outra vez não pode mudar a margem por um resto da conta.
        let clean = |v: f32| (v * 100.0).round() / 100.0;
        let (x0, y0) = (clean(x0 - 8.0).floor(), clean(y0 - 8.0).floor());
        let (w, h) = (clean(x1 + 8.0).ceil() - x0, clean(y1 + 8.0).ceil() - y0);
        let mut out = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" \
             viewBox=\"{x0} {y0} {w} {h}\" data-generator=\"rustsimu-simbolos\" \
             data-standard=\"48px\" data-traco=\"{BASE_WIDTH}\" data-ordem=\"documento\">\n  \
             <g stroke=\"#111827\" stroke-width=\"{BASE_WIDTH}\" fill=\"none\" \
             stroke-linecap=\"round\" stroke-linejoin=\"round\">\n"
        );
        for (shape, pen) in self.shapes.iter().zip(&self.pens) {
            shape_xml(&mut out, shape, *pen);
        }
        out.push_str("  </g>\n</svg>\n");
        out
    }
}

/// Um número com duas casas, sem zeros a mais.
pub(super) fn number(v: f32) -> String {
    let text = format!("{:.2}", v);
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text == "-0" { "0" } else { text }.to_string()
}

fn escaped(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn shape_xml(out: &mut String, shape: &SvgShape, pen: SvgPen) {
    let list = |points: &[Point]| {
        let points: Vec<String> = (points.iter())
            .map(|p| format!("{},{}", number(p.0), number(p.1)))
            .collect();
        points.join(" ")
    };
    let mut style = String::new();
    if let SvgShape::Polygon { fill, .. }
    | SvgShape::Circle { fill, .. }
    | SvgShape::Ellipse { fill, .. }
    | SvgShape::Rect { fill, .. } = shape
    {
        match fill {
            SvgFill::None => {}
            SvgFill::Solid if pen.alert => style.push_str(" fill=\"#dc2626\""),
            SvgFill::Solid => style.push_str(" fill=\"#000000\""),
            SvgFill::White => style.push_str(" fill=\"#ffffff\""),
            SvgFill::Tint => style.push_str(" fill=\"#9ca3af\""),
        }
    }
    let is_text = matches!(shape, SvgShape::Text { .. });
    if pen.width == 0.0 || is_text {
        style.push_str(" stroke=\"none\"");
    } else {
        if pen.alert {
            style.push_str(" stroke=\"#dc2626\"");
        }
        if (pen.width - 1.0).abs() > 0.005 {
            let _ = write!(
                style,
                " stroke-width=\"{}\"",
                number(pen.width * BASE_WIDTH)
            );
        }
    }
    if pen.alert {
        style.push_str(" data-aviso=\"1\"");
    }
    if let SvgShape::Line { dashed: true, .. } | SvgShape::Rect { dashed: true, .. } = shape {
        style.push_str(" stroke-dasharray=\"6 4\"");
    }
    let n = number;
    let body = match shape {
        SvgShape::Line { x1, y1, x2, y2, .. } => format!(
            "line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\"",
            n(*x1),
            n(*y1),
            n(*x2),
            n(*y2)
        ),
        SvgShape::Polyline { points } => format!("polyline points=\"{}\"", list(points)),
        SvgShape::Polygon { points, .. } => format!("polygon points=\"{}\"", list(points)),
        SvgShape::Circle { cx, cy, r, .. } => {
            format!("circle cx=\"{}\" cy=\"{}\" r=\"{}\"", n(*cx), n(*cy), n(*r))
        }
        SvgShape::Ellipse { cx, cy, rx, ry, .. } => format!(
            "ellipse cx=\"{}\" cy=\"{}\" rx=\"{}\" ry=\"{}\"",
            n(*cx),
            n(*cy),
            n(*rx),
            n(*ry)
        ),
        SvgShape::Rect { x, y, w, h, .. } => format!(
            "rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\"",
            n(*x),
            n(*y),
            n(*w),
            n(*h)
        ),
        SvgShape::Text {
            x,
            y,
            text,
            size,
            rotation,
            exata,
        } => {
            let (x, y) = (n(*x), n(*y));
            let turn = match *rotation {
                0.0 => String::new(),
                r => format!(" transform=\"rotate({} {x} {y})\"", n(r)),
            };
            let exact = if *exata { " data-texto=\"exato\"" } else { "" };
            let (size, text) = (n(*size), escaped(text));
            let _ = writeln!(
                out,
                "    <text x=\"{x}\" y=\"{y}\" font-size=\"{size}\" fill=\"#111827\"{turn}{exact}\
                 {style}>{text}</text>"
            );
            return;
        }
    };
    let _ = writeln!(out, "    <{body}{style}/>");
}
