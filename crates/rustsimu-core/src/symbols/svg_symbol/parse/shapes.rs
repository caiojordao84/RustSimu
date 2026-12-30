//! Cada elemento de um SVG passado a uma forma.

use roxmltree::Node;

use super::paths::{parse_points, parse_svg_path_d, qet_arc_to_polyline};
use crate::symbols::svg_symbol::{SvgFill, SvgLight, SvgPen, SvgShape};

/// O traço de um elemento. `base`: a espessura de base, se o desenho a declara.
pub(super) fn pen_of(node: Node, base: Option<f32>) -> SvgPen {
    let Some(base) = base else {
        return SvgPen::default();
    };
    SvgPen {
        width: match (node.attribute("stroke"), node.attribute("stroke-width")) {
            (Some("none"), _) => 0.0,
            (_, Some(w)) => w.parse().map_or(1.0, |w: f32| w / base),
            _ => 1.0,
        },
        alert: node.attribute("data-aviso").is_some(),
        light: light_of(node),
    }
}

/// A luz de uma forma de um LED: a cor é a do ficheiro.
fn light_of(node: Node) -> Option<SvgLight> {
    let channel = node.attribute("data-luz")?.parse().ok()?;
    let colour = [node.attribute("stroke"), node.attribute("fill")];
    let hex = colour.into_iter().flatten().find_map(|c| {
        let c = c.strip_prefix('#').filter(|c| c.len() == 6)?;
        u32::from_str_radix(c, 16).ok()
    });
    let [_, r, g, b] = hex.unwrap_or(0).to_be_bytes();
    Some(SvgLight {
        channel,
        rgb: [r, g, b],
        glow: 4,
    })
}

/// `None` num elemento que não se desenha, ou sem pontos que cheguem.
pub(super) fn shape_of(node: Node, fill: SvgFill) -> Option<SvgShape> {
    let number = |name: &str, default: f32| {
        let value = node.attribute(name).and_then(|v| v.parse().ok());
        value.unwrap_or(default)
    };
    let dashed = node.attribute("stroke-dasharray").is_some();
    let points = || {
        let points = parse_points(node.attribute("points")?);
        (!points.is_empty()).then_some(points)
    };
    Some(match node.tag_name().name() {
        "line" => SvgShape::Line {
            x1: number("x1", 0.0),
            y1: number("y1", 0.0),
            x2: number("x2", 0.0),
            y2: number("y2", 0.0),
            dashed,
        },
        "path" => {
            let points = path_points(node)?;
            if points.len() < 2 {
                return None;
            }
            SvgShape::Polyline { points }
        }
        "polyline" => SvgShape::Polyline { points: points()? },
        "polygon" => SvgShape::Polygon {
            points: points()?,
            fill,
        },
        "circle" => SvgShape::Circle {
            cx: number("cx", 0.0),
            cy: number("cy", 0.0),
            r: number("r", 1.5),
            is_terminal: (node.attribute("class")).is_some_and(|c| c.contains("qet-terminal")),
            fill,
        },
        "ellipse" => SvgShape::Ellipse {
            cx: number("cx", 0.0),
            cy: number("cy", 0.0),
            rx: number("rx", 5.0),
            ry: number("ry", 5.0),
            fill,
        },
        "rect" => SvgShape::Rect {
            x: number("x", 0.0),
            y: number("y", 0.0),
            w: number("width", 0.0),
            h: number("height", 0.0),
            dashed,
            fill,
        },
        "text" => {
            let text = node.text().unwrap_or("").trim();
            if text.is_empty() {
                return None;
            }
            SvgShape::Text {
                x: number("x", 0.0),
                y: number("y", 0.0),
                text: text.to_string(),
                size: number("font-size", 10.0),
                rotation: node
                    .attribute("transform")
                    .and_then(rotation)
                    .unwrap_or(0.0),
                exata: node.attribute("data-texto") == Some("exato"),
            }
        }
        _ => return None,
    })
}

fn path_points(node: Node) -> Option<Vec<(f32, f32)>> {
    let Some(arc) = node.attribute("data-arc") else {
        return node.attribute("d").map(parse_svg_path_d);
    };
    let numbers: Vec<f32> = (arc.split(','))
        .filter_map(|s| s.trim().parse().ok())
        .collect();
    let [x, y, w, h, start, angle] = numbers.try_into().ok()?;
    Some(qet_arc_to_polyline(x, y, w, h, start, angle))
}

/// Os graus de `rotate(…)`.
fn rotation(transform: &str) -> Option<f32> {
    let (_, rest) = transform.split_once("rotate(")?;
    rest.split([' ', ')', ',']).next()?.parse().ok()
}

/// Por omissão, fundos primeiro, depois traços e por fim cheios e textos.
pub(super) fn paint_layer(shape: &SvgShape) -> u8 {
    match shape {
        SvgShape::Rect { dashed: true, .. } => 0,
        SvgShape::Line { .. } | SvgShape::Polyline { .. } => 2,
        SvgShape::Circle { fill, .. }
        | SvgShape::Ellipse { fill, .. }
        | SvgShape::Rect { fill, .. }
        | SvgShape::Polygon { fill, .. } => match fill {
            SvgFill::White => 1,
            SvgFill::None | SvgFill::Tint => 3,
            SvgFill::Solid => 4,
        },
        SvgShape::Text { .. } => 5,
    }
}
