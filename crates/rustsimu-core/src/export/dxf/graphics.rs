//! As figuras, os textos, as imagens e as tabelas da folha.

use super::writer::{on_ellipse, DxfWriter, Ink};
use crate::model::page::graphic_arc_params;
use crate::model::{
    transform_offset_f32, GraphicLineStyle, SchematicDocument, SchematicItem, CABO, TABELA_DE_PECAS,
};

/// Escreve um item que não é uma peça. Devolve `false` se for uma peça.
pub(super) fn write(
    dxf: &mut DxfWriter,
    doc: &SchematicDocument,
    item: &SchematicItem,
    color: u8,
) -> bool {
    let plain = Ink::new("GRAPHICS", color);
    let ink = Ink {
        line: match item.graphic_line_style() {
            GraphicLineStyle::Solid => "CONTINUOUS",
            GraphicLineStyle::Dash => "DASHED",
            GraphicLineStyle::Dot => "DOTTED",
            GraphicLineStyle::DashDot => "DASHDOT",
        },
        ..plain
    };
    let corner = (item.x1.min(item.x2) as f32, item.y1.min(item.y2) as f32);
    let (w, h) = ((item.x2 - item.x1).abs(), (item.y2 - item.y1).abs());
    match item.tipo {
        1 => {
            let end = (item.x2 as f32, item.y2 as f32);
            dxf.line(ink, (item.x1 as f32, item.y1 as f32), end);
        }
        2 | 4 => dxf.rect(ink, corner, (w.max(2) as f32, h.max(2) as f32)),
        3 | 5 => {
            let center = (
                (item.x1 + item.x2) as f32 * 0.5,
                (item.y1 + item.y2) as f32 * 0.5,
            );
            let radii = ((w as f32 * 0.5).max(2.0), (h as f32 * 0.5).max(2.0));
            dxf.ellipse(ink, center, radii);
        }
        8 => write_text(dxf, item, color),
        9 => {
            let (w, h) = (w.max(12) as f32, h.max(12) as f32);
            dxf.rect(plain, corner, (w, h));
            let at = (corner.0 + 2.0, corner.1 + h * 0.5);
            dxf.text(Ink::new("TEXT", color), at, 2.5, &item.trailing_str);
        }
        10 => write_arc(dxf, item, ink),
        TABELA_DE_PECAS | CABO => write_table(dxf, doc, item, color),
        _ => return false,
    }
    true
}

fn write_arc(dxf: &mut DxfWriter, item: &SchematicItem, ink: Ink) {
    let (cx, cy, rx, ry, start, sweep) = graphic_arc_params(item);
    if (rx - ry).abs() < 0.05 && sweep.abs() < 360.0 {
        let ends = if sweep >= 0.0 {
            (start, start + sweep)
        } else {
            (start + sweep, start)
        };
        dxf.arc(ink, (cx, cy), rx, ends);
        return;
    }
    let points: Vec<(f32, f32)> = (0..=16)
        .map(|i| (start + sweep * (i as f32 / 16.0)).to_radians())
        .map(|angle| on_ellipse((cx, cy), (rx, ry), angle))
        .collect();
    dxf.path(ink, &points, false);
}

fn write_table(dxf: &mut DxfWriter, doc: &SchematicDocument, item: &SchematicItem, color: u8) {
    let Some(table) = doc.tables.get(item.id) else {
        return;
    };
    let (x, y) = (item.x1 as f32, item.y1 as f32);
    for ([x0, y0, x1, y1], _) in &table.rules {
        let [x0, y0, x1, y1] = [x0, y0, x1, y1].map(|v| *v as f32);
        let ink = Ink::new("GRAPHICS", color);
        dxf.line(ink, (x + x0, y + y0), (x + x1, y + y1));
    }
    for label in &table.labels {
        let at = (x + label.left(), y + label.y + label.size * 0.78);
        dxf.text(Ink::new("TEXT", color), at, label.size * 0.72, &label.text);
    }
}

/// Um texto solto ou, com `subvariant` 1, dentro de uma caixa.
fn write_text(dxf: &mut DxfWriter, item: &SchematicItem, color: u8) {
    let boxed = item.subvariant == 1;
    let turn = item.orientation.rem_euclid(4);
    let degrees = match turn {
        1 => 270.0,
        2 => 180.0,
        3 => 90.0,
        _ => 0.0,
    };
    let height = item.text_world_height();
    let (ox, oy) = if boxed {
        (item.x1.min(item.x2) as f32, item.y1.min(item.y2) as f32)
    } else {
        (item.x1 as f32, item.y1 as f32)
    };
    let at = |x: f32, y: f32| {
        let (dx, dy) = transform_offset_f32(x, y, turn);
        (ox + dx, oy + dy)
    };
    let mut pad = (0.0, height);
    if boxed {
        let (w, h) = item.text_local_size();
        let (w, h) = (w as f32, h as f32);
        let corners = [at(0.0, 0.0), at(w, 0.0), at(w, h), at(0.0, h)];
        dxf.path(Ink::new("GRAPHICS", color), &corners, true);
        pad = (1.5, 1.2 + height);
    }
    let side = item.text_side();
    let width = item.text_local_size().0 as f32;
    pad.0 += (width - 2.0 * pad.0) * side.share();
    let line_step = height * 1.32;
    for (idx, line) in item.trailing_str.split('\n').enumerate() {
        let start = at(pad.0, pad.1 + (idx as f32) * line_step);
        dxf.text_aligned(Ink::new("TEXT", color), start, height, degrees, side, line);
    }
}
