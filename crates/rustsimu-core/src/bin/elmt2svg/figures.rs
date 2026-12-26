//! As figuras e os textos de um `.elmt`, uma etiqueta de SVG por cada.

use roxmltree::Node;

/// O valor de um atributo, ou o que vale na falta dele.
pub fn attribute<'a>(node: &Node<'a, '_>, name: &str, default: &'a str) -> &'a str {
    node.attribute(name).unwrap_or(default)
}

pub fn number(node: &Node, name: &str) -> f64 {
    attribute(node, name, "0").parse().unwrap_or(0.0)
}

pub fn escape_xml(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// `None` num borne e no que não se desenha.
pub fn to_svg(node: &Node, scale: f64) -> Option<String> {
    let style = Style::parse(attribute(node, "style", ""));
    let Style { stroke, fill, dash } = &style;
    let paint = format!("stroke=\"{stroke}\" fill=\"{fill}\"{dash} />");
    let at = |name: &str| number(node, name) * scale;
    Some(match node.tag_name().name() {
        "line" => format!(
            "<line x1=\"{:.2}\" y1=\"{:.2}\" x2=\"{:.2}\" y2=\"{:.2}\" {paint}",
            at("x1"),
            at("y1"),
            at("x2"),
            at("y2")
        ),
        "rect" => format!(
            "<rect x=\"{:.2}\" y=\"{:.2}\" width=\"{:.2}\" height=\"{:.2}\" {paint}",
            at("x"),
            at("y"),
            at("width"),
            at("height")
        ),
        "ellipse" => {
            let (rx, ry) = (at("width") / 2.0, at("height") / 2.0);
            format!(
                "<ellipse cx=\"{:.2}\" cy=\"{:.2}\" rx=\"{rx:.2}\" ry=\"{ry:.2}\" {paint}",
                at("x") + rx,
                at("y") + ry
            )
        }
        "circle" => {
            let r = at("diameter") / 2.0;
            format!(
                "<circle cx=\"{:.2}\" cy=\"{:.2}\" r=\"{r:.2}\" {paint}",
                at("x") + r,
                at("y") + r
            )
        }
        "polygon" => {
            let points: Vec<String> = (1..)
                .map_while(|i| {
                    node.attribute(format!("x{i}").as_str())?;
                    node.attribute(format!("y{i}").as_str())?;
                    Some(format!(
                        "{:.2},{:.2}",
                        at(&format!("x{i}")),
                        at(&format!("y{i}"))
                    ))
                })
                .collect();
            let closed = attribute(node, "closed", "true") == "true";
            let tag = if closed { "polygon" } else { "polyline" };
            if points.is_empty() {
                return None;
            }
            format!("<{tag} points=\"{}\" {paint}", points.join(" "))
        }
        "arc" => {
            let area = [at("x"), at("y"), at("width"), at("height")];
            let [x, y, w, h] = area;
            let (start, angle) = (number(node, "start"), number(node, "angle"));
            format!(
                "<path d=\"{}\" data-arc=\"{x:.2},{y:.2},{w:.2},{h:.2},{start:.2},{angle:.2}\" stroke=\"{stroke}\" fill=\"none\"{dash} />",
                arc_path(area, start, angle)
            )
        }
        "dynamic_text" | "text" => return text(node, scale),
        _ => return None,
    })
}

fn text(node: &Node, scale: f64) -> Option<String> {
    let mut text = attribute(node, "text", "").to_string();
    if text.is_empty() {
        let inner = node.children().find(|c| c.has_tag_name("text"));
        let written = inner.as_ref().unwrap_or(node).text().unwrap_or("");
        text = written.trim().to_string();
    }
    if text.is_empty() || text == "_" {
        return None;
    }
    let (x, y) = (number(node, "x") * scale, number(node, "y") * scale);
    let given = |value: Option<&str>| value.and_then(|v| v.trim().parse::<f64>().ok());
    let in_font = || given(node.attribute("font").and_then(|f| f.split(',').nth(1)));
    let size = (node.attribute("size").and_then(|v| v.parse().ok()))
        .or_else(in_font)
        .unwrap_or(7.0)
        * scale;
    let rotation = number(node, "rotation");
    let turn = if rotation.abs() > 0.001 {
        format!(" transform=\"rotate({rotation:.1} {x:.2} {y:.2})\"")
    } else {
        String::new()
    };
    Some(format!(
        "<text x=\"{x:.2}\" y=\"{y:.2}\" font-size=\"{:.1}\" font-family=\"sans-serif\" fill=\"black\" stroke=\"none\"{turn}>{}</text>",
        size.min(20.0),
        escape_xml(&text)
    ))
}

/// O traço e o enchimento de uma figura, já em SVG.
struct Style {
    stroke: String,
    fill: String,
    /// O atributo do tracejado, com o espaço antes; vazio num traço contínuo.
    dash: &'static str,
}

impl Style {
    fn parse(text: &str) -> Self {
        let mut style = Self {
            stroke: "black".to_string(),
            fill: "none".to_string(),
            dash: "",
        };
        for part in text.split(';') {
            match part.trim().split_once(':') {
                Some(("color", value)) => style.stroke = stroke_color(value).to_string(),
                Some(("filling", value)) => style.fill = fill_color(value).to_string(),
                Some(("line-style", "dashed")) => style.dash = " stroke-dasharray=\"4,3\"",
                Some(("line-style", "dotted")) => style.dash = " stroke-dasharray=\"1.5,2\"",
                Some(("line-style", "dashdotted")) => {
                    style.dash = " stroke-dasharray=\"4,2,1.5,2\"";
                }
                _ => {}
            }
        }
        style
    }
}

fn stroke_color(name: &str) -> &str {
    match name {
        "blue" => "#0055d4",
        "red" => "#d40000",
        "gray" => "#888888",
        other => other,
    }
}

fn fill_color(name: &str) -> &str {
    match name {
        "blue" => "#0055d4",
        "red" => "#d40000",
        "green" => "#00aa00",
        "lightgray" | "HTMLGrayGainsboro" => "#dcdcdc",
        "HTMLBlueDeepSkyBlue" => "#00bfff",
        "HTMLOrangeTomato" => "#ff6347",
        other => other,
    }
}

/// O arco de uma elipse, a começar em `start` graus e com `angle` graus de abertura.
fn arc_path([x, y, width, height]: [f64; 4], start: f64, angle: f64) -> String {
    let (rx, ry) = (width / 2.0, height / 2.0);
    let (cx, cy) = (x + rx, y + ry);
    let point = |degrees: f64| {
        let radians = -degrees * (std::f64::consts::PI / 180.0);
        (cx + rx * radians.cos(), cy + ry * radians.sin())
    };
    let ((x1, y1), (x2, y2)) = (point(start), point(start + angle));
    let large = i32::from(angle.abs() > 180.0);
    let sweep = i32::from(angle < 0.0);
    format!("M {x1:.2} {y1:.2} A {rx:.2} {ry:.2} 0 {large} {sweep} {x2:.2} {y2:.2}")
}
