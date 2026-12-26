//! A parte da folha que uma seleção ocupa, com as etiquetas.

use crate::model::page::SVG_SCALE;
use crate::model::symbol::SymbolDef;
use crate::model::{transform_offset, transform_offset_f32, SchematicDocument, SchematicItem};
use crate::sheet::labels;
use crate::sheet::sheet_view::drawn_extent;
use crate::symbols::svg_symbol::get_parsed_svg;
use crate::symbols::symbol_of;

/// Um retângulo `[x0, y0, x1, y1]` que cresce com o que se lhe junta.
struct Area([f32; 4]);

impl Area {
    fn add(&mut self, [x0, y0, x1, y1]: [f32; 4]) {
        let [a0, b0, a1, b1] = self.0;
        self.0 = [
            a0.min(x0).min(x1),
            b0.min(y0).min(y1),
            a1.max(x0).max(x1),
            b1.max(y0).max(y1),
        ];
    }

    /// Junta um retângulo à volta da âncora de uma peça.
    fn add_around(&mut self, item: &SchematicItem, before: f32, after: f32) {
        let (x, y) = (item.x1 as f32, item.y1 as f32);
        self.add([x - before, y - before, x + after, y + after]);
    }
}

/// A área da seleção em pixels, `[x, y, largura, altura]`. `None` se não houver nada escolhido.
pub(super) fn of_selection(
    doc: &SchematicDocument,
    ids: &[i32],
    simulation: bool,
) -> Option<[f32; 4]> {
    let chosen: Vec<&SchematicItem> = doc.items.iter().filter(|i| ids.contains(&i.id)).collect();
    if chosen.is_empty() {
        return None;
    }
    let mut area = Area([f32::MAX, f32::MAX, f32::MIN, f32::MIN]);
    for item in &chosen {
        add_body(&mut area, doc, item);
        add_texts(&mut area, doc, item);
    }
    // O que se desenha pode passar da caixa da peça: uma haste avançada, um valor comprido.
    if let Some(drawn) = drawn_extent(doc, &chosen, simulation) {
        area.add(drawn);
    }
    const PAD: f32 = 6.0;
    let [x0, y0, x1, y1] = area.0;
    Some([
        (x0 - PAD).max(0.0) * SVG_SCALE,
        (y0 - PAD).max(0.0) * SVG_SCALE,
        (x1 - x0 + PAD * 2.0).max(30.0) * SVG_SCALE,
        (y1 - y0 + PAD * 2.0).max(25.0) * SVG_SCALE,
    ])
}

fn add_body(area: &mut Area, doc: &SchematicDocument, item: &SchematicItem) {
    let ends = [item.x1, item.y1, item.x2, item.y2].map(|v| v as f32);
    if item.is_wire() {
        area.add(ends);
    } else if let Some(slug) = item.symbol_id_or_slug() {
        add_library_part(area, item, slug);
    } else if let Some(sym) = symbol_of(item) {
        add_catalog_part(area, doc, item, sym);
    } else if item.is_graphic_object() {
        let [x0, y0, x1, y1] = ends;
        area.add([
            x0.min(x1) - 2.0,
            y0.min(y1) - 2.0,
            x0.max(x1) + 2.0,
            y0.max(y1) + 2.0,
        ]);
        if let Some([x0, y0, x1, y1]) = text_area(doc, item) {
            area.add([x0 - 1.0, y0 - 1.0, x1 + 1.0, y1 + 1.0]);
        }
    } else if item.tipo == 8 {
        let (x0, y0, x1, y1) = item.text_world_bounds();
        area.add([x0, y0, x1, y1].map(|v| v as f32));
    } else {
        area.add_around(item, 2.0, 10.0);
    }
}

fn add_library_part(area: &mut Area, item: &SchematicItem, slug: &str) {
    let active = (item.symbol_state == Some('1'))
        .then(|| get_parsed_svg(&format!("{slug}_active")))
        .flatten();
    let Some(parsed) = active.or_else(|| get_parsed_svg(slug)) else {
        return area.add_around(item, 4.0, 10.0);
    };
    let (x, y, w, h) = parsed.view_box;
    let s = parsed.scale_factor();
    let (ax, ay) = transform_offset_f32(x * s, y * s, item.orientation);
    let (bx, by) = transform_offset_f32((x + w) * s, (y + h) * s, item.orientation);
    let (ox, oy) = (item.x1 as f32, item.y1 as f32);
    area.add([ox + ax, oy + ay, ox + bx, oy + by]);
}

fn add_catalog_part(
    area: &mut Area,
    doc: &SchematicDocument,
    item: &SchematicItem,
    sym: &SymbolDef,
) {
    let (x0, y0, x1, y1) = sym.bounds;
    let (ax, ay) = transform_offset(x0 / 5, y0 / 5, item.orientation);
    let (bx, by) = transform_offset(x1 / 5, y1 / 5, item.orientation);
    let corners = [item.x1 + ax, item.y1 + ay, item.x1 + bx, item.y1 + by];
    area.add(corners.map(|v| v as f32));
    for (idx, name, (x, y)) in sym.world_pins(item) {
        let (x, y) = (x as f32, y as f32);
        area.add([x, y, x, y]);
        if doc.settings.show_pin_numbers_flag()
            && item.pin_visibility.get(idx).copied().unwrap_or(1) == 1
        {
            let place = labels::pin_label(sym, item, idx, &name);
            let (x, y) = place.top_left(name.chars().count(), 2.4);
            area.add([x - 1.0, y - 1.0, x + 4.0, y + 3.0]);
        }
    }
}

/// A TAG e o valor, que a exportação escreve também na simulação, quando a folha mostra o estado.
fn add_texts(area: &mut Area, doc: &SchematicDocument, item: &SchematicItem) {
    if doc.settings.show_values_flag()
        && item.show_value == 1
        && !item.value.is_empty()
        && symbol_of(item).is_some()
    {
        const SIZE: f32 = 2.7;
        let (place, text) = labels::value(item);
        let chars = text.chars().count();
        let (x, y) = place.top_left(chars, SIZE);
        area.add([x, y, x + chars as f32 * SIZE * 0.6, y + SIZE * 1.2]);
    }
    if doc.settings.show_tags_flag() && item.show_tag == 1 && !item.tag.is_empty() {
        let chars = item.tag.chars().count();
        let (x, y) = labels::tag(item, &item.tag).top_left(chars, 3.0);
        let width = chars as f32 * crate::sheet::tag::TAG_CHAR_WIDTH;
        area.add([x - 1.0, y - 1.0, x + width + 1.0, y + 4.0]);
    }
}

/// Onde estão os textos de uma tabela ou de um cabo, na folha.
fn text_area(doc: &SchematicDocument, item: &SchematicItem) -> Option<[f32; 4]> {
    let (x, y) = (item.x1 as f32, item.y1 as f32);
    let [x0, y0, x1, y1] = doc.tables.get(item.id)?.text_area()?;
    Some([x + x0, y + y0, x + x1, y + y1])
}
