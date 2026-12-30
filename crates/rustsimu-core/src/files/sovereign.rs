//! A nossa peça é a soberana: uma peça de outro programa (QElectroTech, FluidSIM) que tem
//! equivalente na nossa biblioteca passa a ser a nossa, no mesmo sítio e com os mesmos fios.
//!
//! A troca liga cada borne ao borne com o mesmo nome (13 com 13, A1 com A1). Numa peça de
//! dois bornes sem nomes, liga pela ordem. Se não houver correspondência segura, a peça fica
//! como estava: mais vale uma peça de outro programa do que um fio no borne errado.

use std::collections::HashMap;

use crate::model::{SchematicDocument, SchematicItem};
use crate::sim::graph::item_pin_points;
use crate::symbols::dictionary::native_for;

fn norm(label: &str) -> String {
    label.trim().to_uppercase()
}

/// Para cada borne da peça antiga, o borne da nova. `None` se não houver troca segura.
fn pin_map(old: &SchematicItem, old_count: usize, new_labels: &[String]) -> Option<Vec<usize>> {
    let old_labels: Vec<String> = (0..old_count).map(|i| norm(&old.pins[i])).collect();
    let mut map = Vec::with_capacity(old_count);
    let mut used = vec![false; new_labels.len()];
    let by_name = old_labels.iter().all(|l| !l.is_empty())
        && old_labels.iter().all(|l| {
            new_labels
                .iter()
                .enumerate()
                .any(|(j, n)| norm(n) == *l && !used[j])
        });
    if by_name {
        for l in &old_labels {
            let j = new_labels
                .iter()
                .enumerate()
                .position(|(j, n)| norm(n) == *l && !used[j])?;
            used[j] = true;
            map.push(j);
        }
        return Some(map);
    }
    if old_count == 2 && new_labels.len() == 2 {
        return Some(vec![0, 1]);
    }
    // Um detetor de um `.ct` importado até à 0.0.3: os três fios vêm pela mesma ordem, mas só dois
    // traziam nome, e errado.
    let detector = ["E_B001", "E_B002", "E_B003", "E_B008"];
    let from_ct = (old.symbol_id_or_slug()).is_some_and(|class| detector.contains(&class));
    if from_ct && old_count == 3 && new_labels.len() == 3 {
        return Some(vec![0, 1, 2]);
    }
    None
}

/// Troca a peça `idx` pela nativa `tipo`. Devolve `false` se não houver troca segura.
fn replace(doc: &mut SchematicDocument, idx: usize, tipo: i32) -> bool {
    let Some(sym) = crate::symbols::find_symbol(tipo) else {
        return false;
    };
    let old = doc.items[idx].clone();
    let old_pins = item_pin_points(&old);
    let mut native = sym.instantiate(old.id, 0, 0, old.orientation);
    let local = item_pin_points(&native);
    let new_labels: Vec<String> = native.pins.iter().take(local.len()).cloned().collect();
    let Some(map) = pin_map(&old, old_pins.len(), &new_labels) else {
        return false;
    };
    let Some((&first_old, &first_new)) = old_pins.first().zip(map.first()) else {
        return false;
    };
    let (ax, ay) = (
        first_old.0 - local[first_new].0,
        first_old.1 - local[first_new].1,
    );
    native.x1 += ax;
    native.y1 += ay;
    native.x2 += ax;
    native.y2 += ay;
    native.tag = old.tag.clone();
    native.show_tag = old.show_tag;
    if !old.value.trim().is_empty() {
        native.value = old.value.clone();
        native.show_value = old.show_value;
    }
    native.color = old.color;
    native.qet_uuid = old.qet_uuid.clone();
    native.group_id = old.group_id;
    native.function = old.function.clone();
    native.concept_id = crate::symbols::dictionary::global_concept_dictionary()
        .get_by_cade_tipo(tipo)
        .map(|c| c.concept_id.clone())
        .or(old.concept_id.clone());

    let new_pins = item_pin_points(&native);
    let moved: HashMap<(i32, i32), (i32, i32)> = old_pins
        .iter()
        .zip(&map)
        .map(|(&p, &j)| (p, new_pins[j]))
        .filter(|(a, b)| a != b)
        .collect();
    if let Some(uuid) = &old.qet_uuid {
        // Ao gravar de volta no mesmo .qet, o elemento original fica onde estava.
        doc.qet_anchor_offsets
            .insert(uuid.clone(), (old.x1 - native.x1, old.y1 - native.y1));
    }
    doc.items[idx] = native;
    for item in doc.items.iter_mut() {
        if item.is_wire() {
            if let Some(&p) = moved.get(&(item.x1, item.y1)) {
                (item.x1, item.y1) = p;
            }
            if let Some(&p) = moved.get(&(item.x2, item.y2)) {
                (item.x2, item.y2) = p;
            }
        } else if item.is_junction() {
            if let Some(&p) = moved.get(&(item.x1, item.y1)) {
                (item.x1, item.y1) = p;
            }
        }
    }
    true
}

/// Troca pelas nossas as peças de outros programas que têm equivalente. Devolve quantas.
pub fn convert(doc: &mut SchematicDocument) -> usize {
    let mut count = 0;
    for idx in 0..doc.items.len() {
        if let Some(tipo) = native_for(&doc.items[idx]) {
            if replace(doc, idx, tipo) {
                count += 1;
            }
        }
    }
    if count > 0 {
        doc.sim.invalidate_cache();
    }
    count
}

/// O que se faz a qualquer folha que chega de fora: peças nossas e fios a 90°.
pub fn normalize(doc: &mut SchematicDocument) -> usize {
    let n = convert(doc);
    crate::project::wires::straighten(doc);
    n
}

#[cfg(test)]
mod tests;
