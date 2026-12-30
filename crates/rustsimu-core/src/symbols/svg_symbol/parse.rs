//! Ler um SVG: formas, caminhos, arcos e bornes.

mod paths;
mod shapes;

use super::terminals::{
    calculate_normalized_scale, inward, join_terminals, terminal_coords, terminal_stubs,
    STUB_REACH, TERMINAL_REACH,
};
use super::{ParsedSvgSymbol, SvgFill, SvgPen, SvgShape};
use crate::model::GRID_MODULE_UNITS;
use crate::symbols::grid_fit::fit_to_grid;

pub use paths::qet_arc_to_polyline;

/// Faz o parse do XML de um SVG gerado pelo conversor QET.
pub fn parse_svg_content(xml: &str) -> Result<ParsedSvgSymbol, String> {
    let doc = roxmltree::Document::parse(xml).map_err(|e| e.to_string())?;
    let root = doc.root_element();
    let mut view_box = root
        .attribute("viewBox")
        .and_then(view_box_of)
        .unwrap_or((0.0, 0.0, 100.0, 100.0));
    // Desenhos nossos (convertidos do CADe_SIMU ou feitos com a skill simbolos-rustsimu):
    // a origem é a âncora e 1 unidade = 8 px, sem normalizar como os símbolos externos.
    let is_cade_svg = matches!(
        root.attribute("data-generator"),
        Some("cade2svg" | "rustsimu-simbolos")
    );
    let standard_module = root.attribute("data-standard") == Some("48px");
    let base_width: Option<f32> = root.attribute("data-traco").and_then(|v| v.parse().ok());

    let mut drawn: Vec<(SvgShape, SvgPen)> = Vec::new();
    let mut terminal_points = Vec::new();
    let mut inwards = Vec::new();
    for node in root.descendants().filter(|n| n.is_element()) {
        let pen = shapes::pen_of(node, base_width);
        let mut fill = parse_svg_fill_attr(node.attribute("fill"));
        if (pen.alert || pen.light.is_some()) && fill == SvgFill::Tint {
            fill = SvgFill::Solid;
        }
        let Some(shape) = shapes::shape_of(node, fill) else {
            continue;
        };
        if let SvgShape::Circle {
            cx,
            cy,
            is_terminal: true,
            ..
        } = shape
        {
            terminal_points.push((cx, cy));
            inwards.push(inward(node.attribute("data-orientation").unwrap_or("")));
        }
        drawn.push((shape, pen));
    }
    // Um desenho com `data-ordem="documento"` (a haste à frente da mola) desenha-se pela ordem
    // em que está.
    if root.attribute("data-ordem") != Some("documento") {
        drawn.sort_by_key(|(shape, _)| shapes::paint_layer(shape));
    }
    let (mut shapes, mut pens): (Vec<_>, Vec<_>) = drawn.into_iter().unzip();
    if base_width.is_none() {
        pens.clear();
    }

    let legacy_scale = calculate_normalized_scale(&terminal_points, is_cade_svg);
    let mut normalized_scale = legacy_scale;
    let mut pre_grid_terminals = Vec::new();
    if !is_cade_svg {
        // Com menos de dois bornes não há passo a medir: vale o padrão declarado no ficheiro
        // (48 px por módulo), e não o dos elementos QET originais (20 px).
        if terminal_points.len() < 2 && standard_module {
            normalized_scale = GRID_MODULE_UNITS / 48.0;
        }
        let before = terminal_coords(&shapes);
        let fitted = fit_to_grid(&mut shapes, &mut view_box, normalized_scale);
        normalized_scale = fitted.unwrap_or(normalized_scale);
        if fitted.is_some() || normalized_scale != legacy_scale {
            pre_grid_terminals = (before.into_iter())
                .map(|(x, y)| (x * legacy_scale, y * legacy_scale))
                .collect();
        }
    }

    join_terminals(&mut shapes, TERMINAL_REACH / normalized_scale);
    if !is_cade_svg {
        let module = if standard_module { 48.0 } else { 20.0 };
        let stubs = terminal_stubs(&shapes, &inwards, STUB_REACH * module);
        shapes.extend(stubs);
    }

    let terminals = terminal_coords(&shapes);
    let (min_term_x, max_term_x) = range(terminals.iter().map(|p| p.0)).unwrap_or((0.0, 0.0));
    let (term_top_y, term_bottom_y) = range(terminals.iter().map(|p| p.1))
        .filter(|_| terminals.len() >= 2)
        .unwrap_or((view_box.1 + 9.0, view_box.1 + view_box.3 - 9.0));

    Ok(ParsedSvgSymbol {
        view_box,
        shapes,
        pens,
        term_top_y,
        term_bottom_y,
        min_term_x,
        max_term_x,
        is_cade_svg,
        is_qet_native: false,
        normalized_scale,
        pre_grid_terminals,
    })
}

fn view_box_of(text: &str) -> Option<(f32, f32, f32, f32)> {
    let numbers: Vec<f32> = (text.split_whitespace())
        .filter_map(|s| s.parse().ok())
        .collect();
    let [x, y, w, h] = numbers.try_into().ok()?;
    Some((x, y, w, h))
}

/// O menor e o maior de uns números.
fn range(numbers: impl Iterator<Item = f32>) -> Option<(f32, f32)> {
    numbers
        .map(|v| (v, v))
        .reduce(|(low, high), (v, _)| (low.min(v), high.max(v)))
}

pub fn parse_svg_fill_attr(fill_opt: Option<&str>) -> SvgFill {
    let Some(f) = fill_opt else {
        return SvgFill::None;
    };
    let f = f.trim().to_ascii_lowercase();
    if f.is_empty() || f == "none" {
        SvgFill::None
    } else if f == "black" || f == "#000000" || f == "#000" {
        SvgFill::Solid
    } else if f == "white"
        || f == "#ffffff"
        || f == "#fff"
        || f.contains("white")
        || f.contains("ivory")
    {
        SvgFill::White
    } else {
        SvgFill::Tint
    }
}
