//! Seleção de várias peças e o que se faz com ela: grupos, copiar, colar, duplicar,
//! agrupar e alinhar.

use std::collections::{HashMap, HashSet};

use crate::editing::tags::{self, Filling};
use crate::model::{ProjectPage, SchematicDocument, SchematicItem};
use crate::symbols::{
    classify_apparatus_role, detect_contact_kind, extract_tag_prefix,
    find_occupied_sequences_for_tag, next_sequential_tag_for_role, symbol_of, ApparatusRole,
};

/// Peças do grupo de `id` (só ela, se não tiver grupo).
pub fn group_of(items: &[SchematicItem], id: i32) -> Vec<i32> {
    match items.iter().find(|i| i.id == id).and_then(|i| i.group_id) {
        Some(gid) => items
            .iter()
            .filter(|i| i.group_id == Some(gid))
            .map(|i| i.id)
            .collect(),
        None => vec![id],
    }
}

/// Junta a `ids` os outros membros dos grupos de cada uma: um grupo seleciona-se inteiro.
pub fn with_groups(items: &[SchematicItem], ids: impl IntoIterator<Item = i32>) -> HashSet<i32> {
    let mut chosen: HashSet<i32> = ids.into_iter().collect();
    let groups: HashSet<u32> = items
        .iter()
        .filter(|i| chosen.contains(&i.id))
        .filter_map(|i| i.group_id)
        .collect();
    if !groups.is_empty() {
        chosen.extend(
            items
                .iter()
                .filter(|i| i.group_id.is_some_and(|g| groups.contains(&g)))
                .map(|i| i.id),
        );
    }
    chosen
}

/// Põe ou tira `id` (com o seu grupo) da seleção, como um Ctrl + clique.
pub fn toggle(items: &[SchematicItem], chosen: &mut HashSet<i32>, id: i32) {
    let remove = chosen.contains(&id);
    for member in group_of(items, id) {
        if remove {
            chosen.remove(&member);
        } else {
            chosen.insert(member);
        }
    }
}

/// Peças que tocam o retângulo de `(x1, y1)` a `(x2, y2)`, por qualquer ordem dos cantos.
pub fn touching_rect(items: &[SchematicItem], a: (i32, i32), b: (i32, i32)) -> Vec<i32> {
    let (min_x, max_x) = (a.0.min(b.0), a.0.max(b.0));
    let (min_y, max_y) = (a.1.min(b.1), a.1.max(b.1));
    items
        .iter()
        .filter(|item| {
            let (x1, y1, x2, y2) = crate::symbols::identity::item_bounds(item);
            x1 <= max_x && x2 >= min_x && y1 <= max_y && y2 >= min_y
        })
        .map(|item| item.id)
        .collect()
}

/// Cópias das peças escolhidas, pela ordem da folha.
pub fn copy(items: &[SchematicItem], chosen: &HashSet<i32>) -> Vec<SchematicItem> {
    items
        .iter()
        .filter(|i| chosen.contains(&i.id))
        .cloned()
        .collect()
}

/// Como colar as peças.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Paste {
    /// Colar: deslocadas `offset` unidades.
    Shifted(i32),
    /// Colar na mesma posição.
    InPlace,
    /// Duplicar: como colar deslocado, e um contacto que continua na mesma bobina recebe os
    /// bornes da sequência livre seguinte dela.
    Duplicate(i32),
}

/// Junta `pieces` à folha `page` com números novos e grupos novos, e devolve os números.
///
/// Um aparelho que o projeto já tenha recebe uma TAG que ainda ninguém usa, e os contactos e as
/// válvulas que vêm com ele passam a obedecer-lhe. Um contacto sem a bobina continua na dele.
pub fn paste(
    pages: &mut [ProjectPage],
    page: usize,
    pieces: Vec<SchematicItem>,
    how: Paste,
) -> Vec<i32> {
    let filling = Filling::for_copies(&pieces, pages);
    // As ligações que se deduzem das TAGs (`1V1` com `1Y1`) têm de continuar as mesmas.
    let alone = SchematicDocument {
        items: pieces,
        ..Default::default()
    };
    let alone = [ProjectPage::new(1, "", alone)];
    let inside = tags::deduced(&alone, 0);
    let mut wanted = tags::deduced(pages, page);
    let [ProjectPage { doc: alone, .. }] = alone;
    let olds: Vec<i32> = alone.items.iter().map(|i| i.id).collect();
    let Some(target) = pages.get_mut(page) else {
        return Vec::new();
    };
    let new_ids = add(&mut target.doc, alone.items, how, &filling);
    for (old, new) in olds.iter().zip(&new_ids) {
        if let Some(links) = inside.get(old) {
            wanted.insert(*new, links.clone().map(|tags| filling.renamed(tags)));
        }
    }
    tags::keep(pages, page, &wanted);
    new_ids
}

fn add(
    doc: &mut SchematicDocument,
    pieces: Vec<SchematicItem>,
    how: Paste,
    filling: &Filling,
) -> Vec<i32> {
    let offset = match how {
        Paste::Shifted(o) | Paste::Duplicate(o) => o,
        Paste::InPlace => 0,
    };
    let mut next_gid = doc
        .items
        .iter()
        .filter_map(|i| i.group_id)
        .max()
        .unwrap_or(0)
        + 1;
    let mut gids: HashMap<u32, u32> = HashMap::new();
    let mut new_ids = Vec::new();
    for (new_id, mut item) in (doc.next_id()..).zip(pieces) {
        item.id = new_id;
        item.x1 += offset;
        item.y1 += offset;
        item.x2 += offset;
        item.y2 += offset;
        if let Some(old) = item.group_id {
            item.group_id = Some(*gids.entry(old).or_insert_with(|| {
                next_gid += 1;
                next_gid - 1
            }));
        }
        // Com a numeração automática, uma cópia de um fio é outro potencial.
        if doc.settings.auto_number != 0 && item.is_conductor() && item.tag.parse::<u32>().is_ok() {
            item.tag.clear();
        }
        // Uma cópia de um cabo é outro cabo: ver `cables::name_new`.
        if item.is_cable() {
            item.tag.clear();
        }
        let role = classify_apparatus_role(item.tipo);
        if role == ApparatusRole::Terminal {
            let prefix = extract_tag_prefix(&item.tag);
            item.tag = next_sequential_tag_for_role(&doc.items, role, prefix);
        } else if !filling.rename(&mut item)
            && !role.is_independent_apparatus()
            && matches!(how, Paste::Duplicate(_))
        {
            if let Some(sym) = symbol_of(&item) {
                if let Some(kind) = detect_contact_kind(item.tipo, &sym.pins) {
                    let occupied = find_occupied_sequences_for_tag(&doc.items, &item.tag, None);
                    let next_seq = (1..=9).find(|d| !occupied.contains(d)).unwrap_or(1);
                    for (slot, pin) in item.pins.iter_mut().zip(kind.generate_pins(next_seq)) {
                        *slot = pin;
                    }
                }
            }
        }
        doc.items.push(item);
        new_ids.push(new_id);
    }
    new_ids
}

/// Faz das peças escolhidas um grupo novo e devolve o seu número; precisa de duas.
pub fn group(doc: &mut SchematicDocument, chosen: &HashSet<i32>) -> Option<u32> {
    if chosen.len() < 2 {
        return None;
    }
    let gid = doc
        .items
        .iter()
        .filter_map(|i| i.group_id)
        .max()
        .unwrap_or(0)
        + 1;
    for item in doc.items.iter_mut().filter(|i| chosen.contains(&i.id)) {
        item.group_id = Some(gid);
    }
    Some(gid)
}

/// Desfaz os grupos das peças escolhidas; devolve quantas peças ficaram soltas.
pub fn ungroup(doc: &mut SchematicDocument, chosen: &HashSet<i32>) -> usize {
    let groups: HashSet<u32> = doc
        .items
        .iter()
        .filter(|i| chosen.contains(&i.id))
        .filter_map(|i| i.group_id)
        .collect();
    let mut count = 0;
    for item in &mut doc.items {
        if item.group_id.is_some_and(|g| groups.contains(&g)) {
            item.group_id = None;
            count += 1;
        }
    }
    count
}

/// Quanto o conjunto anda para ficar na grelha de `step`, alinhado pela primeira peça.
pub fn grid_offset(
    items: &[SchematicItem],
    chosen: &HashSet<i32>,
    step: i32,
) -> Option<(i32, i32)> {
    let snap = |v: i32| ((v as f32 / step as f32).round() as i32) * step;
    items
        .iter()
        .find(|i| chosen.contains(&i.id))
        .map(|i| (snap(i.x1) - i.x1, snap(i.y1) - i.y1))
}

#[cfg(test)]
mod tests;
