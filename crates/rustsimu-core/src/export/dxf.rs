//! A folha em DXF.

mod graphics;
mod parts;
mod writer;

use super::ExportOptions;
use crate::model::page::sheet_dimensions_cad;
use crate::model::SchematicDocument;
use writer::{DxfWriter, Ink};

/// Exporta uma folha ou seleção em formato AutoCAD DXF R12 ASCII vetorial.
pub fn export_to_dxf(
    doc: &SchematicDocument,
    items_filter: Option<&[i32]>,
    options: ExportOptions,
) -> Vec<u8> {
    let sheet = sheet_dimensions_cad(doc);
    let mut dxf = DxfWriter::new(sheet.1);
    if items_filter.is_none() && options.include_cajetin {
        write_frame(&mut dxf, doc, sheet, options);
    }
    let wanted = |id: i32| items_filter.is_none_or(|filter| filter.contains(&id));
    for item in doc.items.iter().filter(|item| wanted(item.id)) {
        let color = color_index(item.tipo, item.color, options.monochrome);
        let start = (item.x1 as f32, item.y1 as f32);
        if item.is_wire() {
            let end = (item.x2 as f32, item.y2 as f32);
            dxf.line(Ink::new("WIRES", color), start, end);
        } else if item.is_junction() {
            dxf.circle(Ink::new("WIRES", color), start, 0.9);
        } else if !graphics::write(&mut dxf, doc, item, color) {
            parts::write(&mut dxf, doc, item, color, options);
        }
    }
    if doc.settings.show_tags_flag() {
        write_wire_labels(&mut dxf, doc, wanted);
    }
    dxf.finish()
}

/// A moldura e a legenda.
fn write_frame(
    dxf: &mut DxfWriter,
    doc: &SchematicDocument,
    sheet: (f32, f32),
    options: ExportOptions,
) {
    let border = Ink::new("BORDER", 7);
    dxf.rect(border, (0.0, 0.0), sheet);
    dxf.rect(border, (6.0, 6.0), (sheet.0 - 12.0, sheet.1 - 12.0));
    let Some(block) = crate::sheet::title_block::of(doc, sheet, options.language) else {
        return;
    };
    let [x, y, w, h] = block.area;
    dxf.rect(border, (x, y), (w, h));
    for [x0, y0, x1, y1] in block.rules {
        dxf.line(border, (x0, y0), (x1, y1));
    }
    for label in &block.labels {
        // A altura de um texto no DXF é a das maiúsculas.
        let at = (label.left(), label.baseline());
        dxf.text(Ink::new("TEXT", 7), at, label.size * 0.73, &label.text);
    }
}

/// Os números dos fios.
fn write_wire_labels(dxf: &mut DxfWriter, doc: &SchematicDocument, wanted: impl Fn(i32) -> bool) {
    const SIZE: f32 = 2.2;
    let ink = Ink::new("TEXT", 7);
    for (k, label) in crate::project::numbering::labels(&doc.items) {
        if !wanted(doc.items[k].id) {
            continue;
        }
        let (at, chars) = (label.place, label.text.chars().count());
        if label.turned {
            let start = (at.x, at.y + chars as f32 * SIZE * 0.31);
            dxf.text_rotated(ink, start, SIZE, 90.0, &label.text);
        } else {
            let (x, y) = at.top_left(chars, SIZE);
            dxf.text(ink, (x, y + SIZE), SIZE, &label.text);
        }
    }
}

/// O índice de cor do AutoCAD mais perto da cor de um item.
fn color_index(tipo: i32, color: i32, monochrome: bool) -> u8 {
    if monochrome {
        return 7;
    }
    if color != 0 {
        let r = (color >> 16) & 0xFF;
        let g = (color >> 8) & 0xFF;
        let b = color & 0xFF;
        if r > 170 && g < 90 && b < 90 {
            return 1;
        }
        if g > 140 && r < 90 && b < 90 {
            return 3;
        }
        if b > 150 && r < 90 {
            return 5;
        }
        if r > 170 && g > 140 && b < 90 {
            return 2;
        }
    }
    match tipo {
        40..=49 => 3,
        50..=59 => 5,
        60..=69 => 2,
        70..=79 => 1,
        80..=89 => 4,
        4003 => 1,
        4004 => 5,
        4005 => 7,
        crate::model::SINAL => 6,
        _ => 7,
    }
}
