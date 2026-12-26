//! Ler o desenho de um elemento da coleção (`definition`).

use roxmltree::Node;

use super::{QetDefinition, QetTerminalDef};
use crate::symbols::svg_symbol::{
    calculate_normalized_scale, inward, terminal_stubs, ParsedSvgSymbol, SvgFill, SvgShape,
    STUB_REACH,
};

/// Converte um arco elíptico QET em polilinha suave (16 passos).
fn arc_to_polyline(
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    start_deg: f32,
    angle_deg: f32,
) -> Vec<(f32, f32)> {
    let rx = w / 2.0;
    let ry = h / 2.0;
    let cx = x + rx;
    let cy = y + ry;

    let steps = 16;
    let mut points = Vec::with_capacity(steps + 1);
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let deg = start_deg + angle_deg * t;
        let rad = -deg * std::f32::consts::PI / 180.0;
        points.push((cx + rx * rad.cos(), cy + ry * rad.sin()));
    }
    points
}

/// Analisa estilo QET `style="..."` retornando `(dashed, fill)`.
fn parse_qet_style(style_str: &str) -> (bool, SvgFill) {
    let mut dashed = false;
    let mut fill = SvgFill::None;

    for part in style_str.split(';') {
        let part = part.trim();
        if let Some(val) = part.strip_prefix("line-style:") {
            if val == "dashed" || val == "dotted" || val == "dashdotted" {
                dashed = true;
            }
        } else if let Some(val) = part.strip_prefix("filling:") {
            let v = val.trim().to_ascii_lowercase();
            if v.is_empty() || v == "none" {
                fill = SvgFill::None;
            } else if v == "black" {
                fill = SvgFill::Solid;
            } else if v == "white" || v.contains("white") || v.contains("ivory") {
                fill = SvgFill::White;
            } else {
                fill = SvgFill::Tint;
            }
        }
    }

    (dashed, fill)
}

/// Um atributo que é um número, ou `default`.
fn number(node: &Node, name: &str, default: f32) -> f32 {
    let read = node.attribute(name).and_then(|v| v.parse().ok());
    read.unwrap_or(default)
}

/// Faz o parse de uma `<definition>` e constrói um `ParsedSvgSymbol` nativo.
pub(super) fn parse_definition_node(node: &Node, name: &str) -> (QetDefinition, ParsedSvgSymbol) {
    let (width, height) = (number(node, "width", 40.0), number(node, "height", 40.0));
    let hotspot_x = number(node, "hotspot_x", 20.0);
    let hotspot_y = number(node, "hotspot_y", 20.0);

    let mut terminals: Vec<QetTerminalDef> = Vec::new();
    let mut shapes = Vec::new();
    let description = (node.children()).find(|c| c.tag_name().name() == "description");
    for child in description.iter().flat_map(|d| d.children()) {
        if child.tag_name().name() == "terminal" {
            let terminal = terminal(&child);
            // Ponto do borne terminal
            shapes.push(SvgShape::Circle {
                cx: terminal.x,
                cy: terminal.y,
                r: 1.8,
                is_terminal: true,
                fill: SvgFill::Solid,
            });
            terminals.push(terminal);
        } else if child.is_element() {
            shapes.extend(shape(&child));
        }
    }
    shapes.sort_by_key(layer);

    // Neste formato o módulo tem 20 px.
    let inwards: Vec<_> = terminals.iter().map(|t| inward(&t.orientation)).collect();
    let stubs = terminal_stubs(&shapes, &inwards, STUB_REACH * 20.0);
    shapes.extend(stubs);

    let points: Vec<(f32, f32)> = terminals.iter().map(|t| (t.x, t.y)).collect();
    let (min_term_x, max_term_x) = extent(points.iter().map(|p| p.0), width);
    let (term_top_y, term_bottom_y) = extent(points.iter().map(|p| p.1), height);
    let symbol = ParsedSvgSymbol {
        view_box: (-hotspot_x, -hotspot_y, width, height),
        shapes,
        pens: Vec::new(),
        term_top_y,
        term_bottom_y,
        min_term_x,
        max_term_x,
        is_cade_svg: false,
        is_qet_native: true,
        normalized_scale: calculate_normalized_scale(&points, false),
        pre_grid_terminals: Vec::new(),
    };
    let definition = QetDefinition {
        name: name.to_string(),
        width,
        height,
        hotspot_x,
        hotspot_y,
        terminals,
    };
    (definition, symbol)
}

/// O menor e o maior valor; sem nenhum, de 0 a `size`.
fn extent(values: impl Iterator<Item = f32>, size: f32) -> (f32, f32) {
    values
        .map(|v| (v, v))
        .reduce(|(a, b), (v, _)| (a.min(v), b.max(v)))
        .unwrap_or((0.0, size))
}

fn terminal(node: &Node) -> QetTerminalDef {
    let text = |name: &str, default: &str| node.attribute(name).unwrap_or(default).to_string();
    QetTerminalDef {
        uuid: text("uuid", ""),
        name: text("name", ""),
        x: number(node, "x", 0.0),
        y: number(node, "y", 0.0),
        orientation: text("orientation", "n"),
    }
}

/// Uma forma do desenho. `None` se não se conhece ou não mostra nada.
fn shape(node: &Node) -> Option<SvgShape> {
    let (dashed, fill) = parse_qet_style(node.attribute("style").unwrap_or(""));
    let read = |name: &str| number(node, name, 0.0);
    let (x, y, w, h) = (read("x"), read("y"), read("width"), read("height"));
    Some(match node.tag_name().name() {
        "line" => SvgShape::Line {
            x1: read("x1"),
            y1: read("y1"),
            x2: read("x2"),
            y2: read("y2"),
            dashed,
        },
        "rect" => SvgShape::Rect {
            x,
            y,
            w,
            h,
            dashed,
            fill,
        },
        "circle" => {
            let r = read("diameter") / 2.0;
            SvgShape::Circle {
                cx: x + r,
                cy: y + r,
                r,
                is_terminal: false,
                fill,
            }
        }
        "ellipse" => SvgShape::Ellipse {
            cx: x + w / 2.0,
            cy: y + h / 2.0,
            rx: w / 2.0,
            ry: h / 2.0,
            fill,
        },
        "polygon" => return polygon(node, fill),
        "arc" => SvgShape::Polyline {
            points: arc_to_polyline(x, y, w, h, read("start"), read("angle")),
        },
        "dynamic_text" | "text" => return text(node),
        _ => return None,
    })
}

/// Os pontos `x1`, `y1`, `x2`, `y2`… até faltar um.
fn polygon(node: &Node, fill: SvgFill) -> Option<SvgShape> {
    let point = |i: usize| {
        let x = node.attribute(format!("x{i}").as_str())?;
        let y = node.attribute(format!("y{i}").as_str())?;
        Some((x.parse::<f32>(), y.parse::<f32>()))
    };
    let points: Vec<(f32, f32)> = (1..)
        .map_while(point)
        .filter_map(|(x, y)| Some((x.ok()?, y.ok()?)))
        .collect();
    if points.is_empty() {
        return None;
    }
    Some(if node.attribute("closed").unwrap_or("true") == "true" {
        SvgShape::Polygon { points, fill }
    } else {
        SvgShape::Polyline { points }
    })
}

fn text(node: &Node) -> Option<SvgShape> {
    let of_font = || {
        node.attribute("font")?
            .split(',')
            .nth(1)?
            .trim()
            .parse()
            .ok()
    };
    let size = node.attribute("size").and_then(|v| v.parse().ok());
    let mut text = node.attribute("text").unwrap_or("").to_string();
    if text.is_empty() {
        let inside = node.children().find(|c| c.tag_name().name() == "text");
        let written = match inside {
            Some(inside) => inside.text(),
            None => node.text(),
        };
        text = written.unwrap_or("").trim().to_string();
    }
    (!text.is_empty() && text != "_").then(|| SvgShape::Text {
        x: number(node, "x", 0.0),
        y: number(node, "y", 0.0),
        text,
        size: size.or_else(of_font).unwrap_or(7.0),
        rotation: number(node, "rotation", 0.0),
        exata: false,
    })
}

/// A ordem em que se desenham as formas: os fundos primeiro e os textos no fim.
fn layer(shape: &SvgShape) -> i32 {
    match shape {
        SvgShape::Rect { dashed: true, .. } => 0,
        SvgShape::Line { .. } | SvgShape::Polyline { .. } => 2,
        SvgShape::Text { .. } => 5,
        SvgShape::Circle { fill, .. }
        | SvgShape::Ellipse { fill, .. }
        | SvgShape::Rect { fill, .. }
        | SvgShape::Polygon { fill, .. } => match fill {
            SvgFill::White => 1,
            SvgFill::Solid => 4,
            _ => 3,
        },
    }
}
