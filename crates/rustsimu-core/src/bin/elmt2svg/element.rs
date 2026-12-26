//! Um `.elmt` do QElectroTech passado a SVG, com os bornes a 48 px uns dos outros.

use std::fs;
use std::path::Path;

use roxmltree::Node;
use rustsimu_core::symbols::canonical::CanonicalKind;

use crate::bornes::{normalize_canonical_terminals, Terminal};
use crate::figures::{self, attribute, escape_xml, number};
use crate::kind::classify_element_kind;
use crate::Failure;

/// Um `.elmt` já convertido.
pub struct Converted {
    pub slug: String,
    pub name_en: String,
    pub name_pt: Option<String>,
    pub kind: CanonicalKind,
    pub terminals: Vec<Terminal>,
    pub svg: String,
}

pub fn convert(path: &Path, category: &str) -> Result<Converted, Failure> {
    let xml = fs::read_to_string(path)?;
    let doc = roxmltree::Document::parse(&xml)?;
    let root = doc.root_element();
    if !root.has_tag_name("definition") {
        return Err("Not a valid QET definition".into());
    }
    let (name_en, name_pt) = names(root);
    let name_en = name_en.unwrap_or_else(|| {
        let stem = path.file_stem().and_then(|s| s.to_str());
        stem.unwrap_or("symbol").replace('_', " ")
    });
    let slug = sanitize_filename(&name_en);

    let description = root.children().find(|n| n.has_tag_name("description"));
    let parts: Vec<Node> = (description.into_iter())
        .flat_map(|d| d.children())
        .filter(Node::is_element)
        .collect();
    let mut terminals: Vec<Terminal> = (parts.iter())
        .filter(|n| n.has_tag_name("terminal"))
        .map(|n| Terminal {
            name: attribute(n, "name", "").to_string(),
            x: number(n, "x"),
            y: number(n, "y"),
            orientation: attribute(n, "orientation", "n").to_string(),
        })
        .collect();
    let scale = scale_to_grid(&terminals);
    for terminal in &mut terminals {
        terminal.x *= scale;
        terminal.y *= scale;
    }
    // Normaliza nomes de bornes conforme IEC 60947-1 / EN 50005 (P3-#17)
    let kind = classify_element_kind(&slug, category, &name_en, terminals.len());
    let pt = name_pt.as_deref().unwrap_or("");
    normalize_canonical_terminals(kind, &slug, pt, &name_en, &mut terminals);

    let side = |name: &str, default: f64| {
        let value = root.attribute(name).unwrap_or_default();
        value.parse().unwrap_or(default) * scale
    };
    let (width, height) = (side("width", 60.0), side("height", 60.0));
    let title = escape_xml(&name_en);
    let mut svg = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    svg += &format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width:.1}\" height=\"{height:.1}\" viewBox=\"{:.1} {:.1} {width:.1} {height:.1}\" data-name=\"{title}\" data-standard=\"48px\">\n",
        -side("hotspot_x", 30.0),
        -side("hotspot_y", 30.0),
    );
    svg += &format!("  <title>{title}</title>\n");
    svg += "  <g stroke=\"black\" stroke-width=\"2.4\" fill=\"none\" stroke-linecap=\"round\" stroke-linejoin=\"round\">\n";
    for part in &parts {
        if let Some(figure) = figures::to_svg(part, scale) {
            svg += &format!("    {figure}\n");
        }
    }
    for t in &terminals {
        svg += &format!(
            "    <circle class=\"qet-terminal\" cx=\"{:.2}\" cy=\"{:.2}\" r=\"4.0\" fill=\"red\" stroke=\"none\" data-name=\"{}\" data-orientation=\"{}\" />\n",
            t.x, t.y, t.name, t.orientation
        );
    }
    svg += "  </g>\n</svg>\n";

    Ok(Converted {
        slug,
        name_en,
        name_pt,
        kind,
        terminals,
        svg,
    })
}

/// O nome em inglês (o último) e em português (o primeiro, de Portugal ou do Brasil).
fn names(root: Node) -> (Option<String>, Option<String>) {
    let (mut en, mut pt) = (None, None);
    let names = root.children().find(|n| n.has_tag_name("names"));
    let names = names.into_iter().flat_map(|n| n.children());
    for name in names.filter(|n| n.has_tag_name("name")) {
        let text = name.text().unwrap_or("").trim();
        if text.is_empty() {
            continue;
        }
        match name.attribute("lang") {
            Some("en") => en = Some(text.to_string()),
            Some("pt" | "pt_BR") => pt = pt.or_else(|| Some(text.to_string())),
            _ => {}
        }
    }
    (en, pt)
}

/// Determina o fator de escala para padronizar com a grade rígida de 48 px (4 mm a 300 DPI)
fn scale_to_grid(terminals: &[Terminal]) -> f64 {
    // A menor distância entre dois bornes da mesma linha, ou da mesma coluna.
    let closest = |along: fn(&Terminal) -> f64, across: fn(&Terminal) -> f64, least: f64| {
        let pairs = (terminals.iter().enumerate())
            .flat_map(|(i, a)| terminals[i + 1..].iter().map(move |b| (a, b)));
        pairs
            .filter(|(a, b)| (across(a) - across(b)).abs() <= 2.5)
            .map(|(a, b)| (along(a) - along(b)).abs())
            .filter(|distance| *distance >= least)
            .fold(f64::MAX, f64::min)
    };
    let dx = closest(|t| t.x, |t| t.y, 5.0);
    if (15.0..1e7).contains(&dx) {
        return 48.0 / dx;
    }
    let dy = closest(|t| t.y, |t| t.x, 8.0);
    let near = |length: f64| (dy - length).abs() <= 3.0;
    if near(20.0) || near(60.0) {
        48.0 / 20.0
    } else if near(40.0) || near(80.0) {
        48.0 / 40.0
    } else if (15.0..1e7).contains(&dy) {
        48.0 / dy
    } else {
        2.4 // Escala padrão QET (20 px * 2.4 = 48 px a 300 DPI)
    }
}

pub fn sanitize_filename(name: &str) -> String {
    let keep = |c: char| c.is_alphanumeric() || c == '_' || c == '-';
    let clean = name.replace(|c| !keep(c), "_");
    match clean.trim_matches('_') {
        "" => "symbol".to_string(),
        name => name.to_lowercase(),
    }
}
