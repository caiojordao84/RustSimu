//! As partes elétricas dos sensores de medida que não têm uma só peça de que ler.

use std::collections::HashSet;

use super::{Kind, Report};
use crate::model::SchematicItem;
use crate::project::xref::format_grid_ref_doc;
use crate::sim::detectors::ELECTRONIC_AIR_SWITCH;
use crate::sim::fluids::has_drawn_pressure_contact;
use crate::sim::solver::{sensor_pairs, At, Unpaired};

pub(super) fn inspect(out: &mut Report) {
    let pages = out.pages;
    lone_switches(out);
    let find = |(page, id): At| pages[page].doc.items.iter().find(|item| item.id == id);
    let place = |at: &At| {
        let item = find(*at)?;
        let (x, y) = (item.x1 as f32, item.y1 as f32);
        Some(format_grid_ref_doc(at.0, x, y, &pages[at.0].doc))
    };
    for pair in sensor_pairs(pages) {
        let (Err(why), Some(item)) = (&pair.body, find(pair.unit)) else {
            continue;
        };
        let (text, where_) = match why {
            Unpaired::Missing => {
                let text = out.lang.tr("Nenhuma peça que mede tem esta TAG");
                (text.to_string(), Vec::new())
            }
            Unpaired::Ambiguous(all) => {
                let text = "{} peças que medem têm esta TAG";
                (out.lang.format(text, &[&all.len()]), all.clone())
            }
            Unpaired::Unlike(at) => {
                let text = out.lang.tr("A peça com esta TAG mede outra coisa");
                (text.to_string(), vec![*at])
            }
        };
        let places: Vec<String> = where_.iter().filter_map(place).collect();
        let detail = match places.is_empty() {
            true => text,
            false => format!("{text}: {}", places.join(", ")),
        };
        out.add(Kind::LoneSensor, pair.unit.0, item, detail);
    }
}

/// Os pressostatos eletrónicos de ar sem um pressostato de ar com a TAG deles.
fn lone_switches(out: &mut Report) {
    let name = |item: &SchematicItem| item.tag.trim().trim_start_matches('-').to_uppercase();
    let items = |page: usize| out.pages[page].doc.items.iter();
    let every = || (0..out.pages.len()).flat_map(|page| items(page).map(move |item| (page, item)));
    let bodies: HashSet<String> = (every().map(|(_, item)| item))
        .filter(|item| has_drawn_pressure_contact(item))
        .map(name)
        .collect();
    let lone: Vec<_> = every()
        .filter(|(_, item)| item.tipo == ELECTRONIC_AIR_SWITCH && !bodies.contains(&name(item)))
        .collect();
    let text = out.lang.tr("Nenhuma peça que mede tem esta TAG");
    for (page, item) in lone {
        out.add(Kind::LoneSensor, page, item, text.to_string());
    }
}
