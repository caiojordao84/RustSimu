//! As peças: o SVG de cada uma ou os comandos do catálogo.

use super::writer::{DxfWriter, Ink};
use crate::export::ExportOptions;
use crate::model::symbol::SymbolDef;
use crate::model::{transform_offset_f32, SchematicDocument, SchematicItem};
use crate::sheet::labels;
use crate::symbols::held;
use crate::symbols::svg_symbol::{get_parsed_svg, has_svg, ParsedSvgSymbol, SvgShape};
use crate::symbols::symbols_retired::is_retired_item;
use crate::symbols::{parse_vector_cmd, symbol_of, VectorPrimitive};

/// Onde e com que cor se desenha uma peça.
struct Placed {
    origin: (f32, f32),
    orientation: i32,
    color: u8,
}

impl Placed {
    /// O ponto da folha de um ponto da peça.
    fn at(&self, (x, y): (f32, f32)) -> (f32, f32) {
        let (x, y) = transform_offset_f32(x, y, self.orientation);
        (self.origin.0 + x, self.origin.1 + y)
    }

    /// Os raios de uma elipse, trocados numa peça deitada.
    fn radii(&self, (rx, ry): (f32, f32)) -> (f32, f32) {
        if self.orientation.rem_euclid(2) == 1 {
            (ry, rx)
        } else {
            (rx, ry)
        }
    }

    fn ink(&self) -> Ink<'static> {
        Ink::new("SYMBOLS", self.color)
    }
}

pub(super) fn write(
    dxf: &mut DxfWriter,
    doc: &SchematicDocument,
    item: &SchematicItem,
    color: u8,
    options: ExportOptions,
) {
    let placed = Placed {
        origin: (item.x1 as f32, item.y1 as f32),
        orientation: item.orientation,
        color,
    };
    if let Some(slug) = item.symbol_id_or_slug().filter(|slug| has_svg(slug)) {
        let held = doc.sim.held.contains(&item.id);
        let held = held.then(|| held::valve_drawing(item, slug)).flatten();
        let key = held.unwrap_or_else(|| crate::symbols::pneu::chave_parada(item, slug));
        if let Some(parsed) = get_parsed_svg(&key) {
            write_drawing(dxf, &parsed, &placed, options.show_terminals);
        }
    } else if let Some(sym) = symbol_of(item) {
        write_ours(dxf, doc, item, sym, &placed, options);
    } else if is_retired_item(item) {
        let (x, y) = placed.origin;
        dxf.rect(placed.ink(), (x - 6.0, y - 6.0), (12.0, 12.0));
        let ink = Ink::new("TEXT", color);
        dxf.text(ink, (x - 5.0, y - 2.0), 2.8, &item.tag);
    }
}

/// Uma peça do nosso catálogo, com os bornes e os textos dela.
fn write_ours(
    dxf: &mut DxfWriter,
    doc: &SchematicDocument,
    item: &SchematicItem,
    sym: &SymbolDef,
    placed: &Placed,
    options: ExportOptions,
) {
    // O mesmo desenho da folha; os comandos são só para as peças sem SVG.
    let held = doc.sim.held.contains(&item.id);
    let drawing = (held.then(|| held::contact_drawing(item, sym)).flatten())
        .map(Into::into)
        .or_else(|| sym.svg_for_item(item, false, &Default::default(), false))
        .and_then(|key| get_parsed_svg(&key));
    match drawing {
        Some(parsed) => write_drawing(dxf, &parsed, placed, false),
        None => write_commands(dxf, sym.idle_cmds, placed),
    }
    if options.show_terminals {
        for (_, _, (x, y)) in sym.world_pins(item) {
            dxf.circle(Ink::new("SYMBOLS", 1), (x as f32, y as f32), 0.7);
        }
    }
    if doc.settings.show_tags_flag() && item.show_tag == 1 && !item.tag.is_empty() {
        let (x, y) = labels::tag(item, &item.tag).top_left(item.tag.chars().count(), 2.8);
        let color = if options.monochrome { 7 } else { 1 };
        dxf.text(Ink::new("TEXT", color), (x, y + 3.0), 2.8, &item.tag);
    }
    if item.show_value == 1 && crate::sheet::tag::has_value(item) {
        let (at, text) = labels::value(item);
        let (x, y) = at.top_left(text.chars().count(), 2.5);
        dxf.text(Ink::new("TEXT", 7), (x, y + 3.0), 2.5, &text);
    }
}

fn write_drawing(
    dxf: &mut DxfWriter,
    parsed: &ParsedSvgSymbol,
    placed: &Placed,
    show_terminals: bool,
) {
    let ink = placed.ink();
    let at = |x: f32, y: f32| placed.at(parsed.map_point(x, y, 1.0));
    let scale = parsed.scale_factor();
    for shape in &parsed.shapes {
        match shape {
            SvgShape::Line { x1, y1, x2, y2, .. } => dxf.line(ink, at(*x1, *y1), at(*x2, *y2)),
            SvgShape::Polyline { points } | SvgShape::Polygon { points, .. } => {
                let points: Vec<(f32, f32)> = points.iter().map(|&(x, y)| at(x, y)).collect();
                dxf.path(ink, &points, matches!(shape, SvgShape::Polygon { .. }));
            }
            SvgShape::Circle {
                is_terminal: true, ..
            } if !show_terminals => {}
            SvgShape::Circle { cx, cy, r, .. } => {
                dxf.circle(ink, at(*cx, *cy), (*r * scale).max(0.6));
            }
            SvgShape::Ellipse { cx, cy, rx, ry, .. } => {
                let radii = placed.radii((*rx * scale, *ry * scale));
                dxf.ellipse(ink, at(*cx, *cy), radii);
            }
            SvgShape::Rect { x, y, w, h, .. } => {
                let (right, bottom) = (*x + *w, *y + *h);
                let corners = [at(*x, *y), at(right, *y), at(right, bottom), at(*x, bottom)];
                dxf.path(ink, &corners, true);
            }
            SvgShape::Text { x, y, text, .. } => {
                let (x, y) = at(*x, *y);
                dxf.text(Ink::new("TEXT", placed.color), (x, y + 2.0), 2.5, text);
            }
        }
    }
}

/// Os comandos do catálogo, em quintos de unidade.
fn write_commands(dxf: &mut DxfWriter, cmds: &[&str], placed: &Placed) {
    let ink = placed.ink();
    let at = |x: i32, y: i32| placed.at((x as f32 / 5.0, y as f32 / 5.0));
    for prim in cmds.iter().filter_map(|cmd| parse_vector_cmd(cmd)) {
        match prim {
            VectorPrimitive::Line { x1, y1, x2, y2 } => dxf.line(ink, at(x1, y1), at(x2, y2)),
            VectorPrimitive::Ellipse { x1, y1, x2, y2 } => {
                let center = placed.at(((x1 + x2) as f32 / 10.0, (y1 + y2) as f32 / 10.0));
                let radii = placed.radii((
                    ((x2 - x1).abs() as f32 / 10.0).max(0.2),
                    ((y2 - y1).abs() as f32 / 10.0).max(0.2),
                ));
                dxf.ellipse(ink, center, radii);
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
                let start = placed.at((arc.start_x, arc.start_y));
                dxf.line(ink, start, placed.at((arc.end_x, arc.end_y)));
            }
            VectorPrimitive::Polygon { pts } => {
                let points: Vec<(f32, f32)> = pts.iter().map(|&(x, y)| at(x, y)).collect();
                dxf.path(ink, &points, true);
            }
            VectorPrimitive::Text { x, y, text } => {
                let chars = text.chars().count();
                let (cx, cy) = labels::command_text(x, y, chars, placed.orientation);
                let half = chars as f32 * 2.5 * 0.31;
                let start = (placed.origin.0 + cx - half, placed.origin.1 + cy + 1.25);
                dxf.text(Ink::new("TEXT", placed.color), start, 2.5, &text);
            }
        }
    }
}
