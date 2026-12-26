//! O desenho dos cabos na folha: o traço, o nome e os condutores.

use std::collections::BTreeMap;

use crate::base::letters::rough_width;
use crate::model::tables::{Label, Table};
use crate::model::{ProjectPage, SchematicDocument, SchematicItem};
use crate::project::cables::{collect, is_flat, Core};
use crate::project::numbering::length_text;
use crate::text::i18n::AppLanguage;

const NAME_TEXT: f32 = 2.3;

const DETAIL_TEXT: f32 = 1.8;

const CORE_TEXT: f32 = 1.6;

/// Do traço ao nome.
pub(crate) const GAP: f32 = 1.2;

/// Da borda da folha ao nome.
pub(crate) const EDGE: f32 = 8.0;

/// O desenho de cada traço, por folha: o traço, um risco em cada fio com a marca do condutor, e
/// o nome, o tipo e o comprimento na ponta onde o traço começa.
pub(crate) fn drawings(lang: AppLanguage, pages: &[ProjectPage]) -> Vec<BTreeMap<i32, Table>> {
    let mut out = vec![BTreeMap::new(); pages.len()];
    for cable in collect(pages) {
        let length = (cable.length_cm).map(|cm| format!("{} m", length_text(lang, cm)));
        let details = [cable.kind.clone(), length.unwrap_or_default()];
        for &(page, id) in &cable.lines {
            let doc = &pages[page].doc;
            let Some(line) = doc.items.iter().find(|i| i.id == id) else {
                continue;
            };
            let (dx, dy) = (line.x2 - line.x1, line.y2 - line.y1);
            let mut drawing = Table {
                rules: vec![([0, 0, dx, dy], true)],
                labels: caption(doc, line, &cable.name, &details),
                ..Default::default()
            };
            let own = |c: &&Core| (c.page, c.line) == (page, id);
            for core in cable.cores.iter().filter(own) {
                let (x, y) = (core.at.0 - line.x1, core.at.1 - line.y1);
                drawing.rules.push(([x - 1, y + 1, x + 1, y - 1], true));
                drawing.labels.push(Label {
                    text: core.mark.clone(),
                    x: x as f32 + 0.7,
                    y: y as f32 + 0.5,
                    size: CORE_TEXT,
                    right: false,
                });
            }
            out[page].insert(id, drawing);
        }
    }
    out
}

/// O nome e o resto por baixo, encostados à ponta onde o traço começa; se aí não couberem na
/// folha, à outra.
pub(crate) fn caption(
    doc: &SchematicDocument,
    line: &SchematicItem,
    name: &str,
    details: &[String],
) -> Vec<Label> {
    let texts: Vec<(&str, f32)> = std::iter::once((name, NAME_TEXT))
        .chain(details.iter().map(|d| (d.as_str(), DETAIL_TEXT)))
        .filter(|(text, _)| !text.is_empty())
        .collect();
    let widths = texts.iter().map(|(text, size)| rough_width(text, *size));
    let width = widths.fold(0.0, f32::max);
    let height: f32 = texts.iter().map(|(_, size)| size * 1.25).sum();
    let (right, bottom) = crate::sheet::parts_table::limits(doc);
    let flat = is_flat(line);
    let (start, end) = match flat {
        true => (line.x1, line.x2),
        false => (line.y1, line.y2),
    };
    let (room, limit) = match flat {
        true => (width, right as f32),
        false => (height, bottom as f32),
    };
    // Antes da ponta de menor coordenada, ou depois da outra.
    let before = |at: i32| at as f32 - GAP - room >= EDGE;
    let after = |at: i32| at as f32 + GAP + room <= limit;
    let first = match start <= end {
        true => before(start) || !after(end),
        false => !after(start) && before(end),
    };
    let at_start = first == (start <= end);
    let (x, y) = match at_start {
        true => (0.0, 0.0),
        false => ((line.x2 - line.x1) as f32, (line.y2 - line.y1) as f32),
    };
    let mut top = match (flat, first) {
        (true, _) => y - height / 2.0,
        (false, true) => y - GAP - height,
        (false, false) => y + GAP,
    };
    let mut labels = Vec::new();
    for (text, size) in texts {
        labels.push(Label {
            text: text.to_string(),
            x: match (flat, first) {
                (true, true) => x - GAP,
                (true, false) => x + GAP,
                (false, _) => x - rough_width(text, size) / 2.0,
            },
            y: top,
            size,
            right: flat && first,
        });
        top += size * 1.25;
    }
    labels
}
