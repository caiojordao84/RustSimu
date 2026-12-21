//! A nossa peça é a soberana: uma peça de outro programa (QElectroTech, FluidSIM) que tem
//! equivalente na nossa biblioteca passa a ser a nossa, no mesmo sítio e com os mesmos fios.
//!
//! A troca liga cada borne ao borne com o mesmo nome (13 com 13, A1 com A1). Numa peça de
//! dois bornes sem nomes, liga pela ordem. Se não houver correspondência segura, a peça fica
//! como estava: mais vale uma peça de outro programa do que um fio no borne errado.

use std::collections::HashMap;

use crate::dictionary::ResolutionConfidence;
use crate::model::{SchematicDocument, SchematicItem};
use crate::sim::graph::item_pin_points;

/// Tipo nativo que substitui esta peça, se houver.
pub fn native_for(item: &SchematicItem) -> Option<i32> {
    if item.tipo != 20000 {
        return None;
    }
    let dict = crate::dictionary::global_concept_dictionary();
    if let Some(class) = item.symbol_id.as_deref() {
        if let Some(t) = dict.get_by_fluidsim_class(class).and_then(|c| c.cade_tipo) {
            return Some(t);
        }
    }
    let qet = item.qet_type.as_deref()?;
    let pins: Vec<String> = item
        .pins
        .iter()
        .filter(|p| !p.is_empty())
        .cloned()
        .collect();
    // Só com correspondência exata: pelo caminho do elemento ou pelo nome do ficheiro.
    let stem = qet
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(qet)
        .trim_end_matches(".elmt");
    [qet, stem]
        .into_iter()
        .filter_map(|key| dict.resolve_external_qet(key, None, &pins))
        .find(|r| r.confidence == ResolutionConfidence::ExactQetAlias)
        .and_then(|r| r.concept.cade_tipo)
}

/// `true` se o elemento do QElectroTech (pelo nome do ficheiro) tem uma peça nossa
/// equivalente: na procura fica só a nossa.
pub fn qet_slug_has_native(slug: &str) -> bool {
    use std::cell::RefCell;
    thread_local! {
        static CACHE: RefCell<HashMap<String, bool>> = RefCell::new(HashMap::new());
    }
    CACHE.with(|c| {
        *c.borrow_mut().entry(slug.to_string()).or_insert_with(|| {
            crate::dictionary::global_concept_dictionary()
                .resolve_external_qet(slug, None, &[])
                .is_some_and(|r| {
                    r.confidence == ResolutionConfidence::ExactQetAlias
                        && r.concept.cade_tipo.is_some()
                })
        })
    })
}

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
    native.concept_id = crate::dictionary::global_concept_dictionary()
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
    crate::wires::straighten(doc);
    n
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bobina_do_fluidsim_vira_a_nossa_e_os_fios_seguem() {
        let dict = crate::dictionary::global_concept_dictionary();
        let concept = dict.get_by_fluidsim_class("E_Y001").unwrap();
        let mut doc = SchematicDocument::default();
        let mut coil = SchematicItem::new_wire(1, 20000, 60, 60, 60, 60);
        coil.symbol_id = Some("E_Y001".into());
        coil.qet_type = Some("E_Y001".into());
        for (i, p) in concept.canonical_pins.iter().enumerate() {
            coil.pins[i] = p.clone();
        }
        coil.tag = "Y1".into();
        let pins = item_pin_points(&coil);
        assert_eq!(pins.len(), 2);
        doc.items.push(coil);
        doc.items.push(SchematicItem::new_wire(
            2,
            4000,
            pins[0].0,
            pins[0].1 - 30,
            pins[0].0,
            pins[0].1,
        ));
        doc.items.push(SchematicItem::new_wire(
            3,
            4000,
            pins[1].0,
            pins[1].1,
            pins[1].0,
            pins[1].1 + 30,
        ));

        assert_eq!(normalize(&mut doc), 1);
        let coil = doc.items.iter().find(|i| i.id == 1).unwrap();
        assert_eq!(coil.tipo, 9003);
        assert_eq!(coil.tag, "Y1");
        let new = item_pin_points(coil);
        for p in new {
            assert!(
                doc.items
                    .iter()
                    .any(|w| w.is_wire() && ((w.x1, w.y1) == p || (w.x2, w.y2) == p)),
                "borne {p:?} sem fio"
            );
        }
        assert!(doc
            .items
            .iter()
            .filter(|i| i.is_wire())
            .all(|w| w.x1 == w.x2 || w.y1 == w.y2));
    }

    #[test]
    fn sem_correspondencia_fica_como_esta() {
        let mut item = SchematicItem::new_wire(1, 20000, 0, 0, 0, 0);
        for (i, p) in ["1", "3", "5"].iter().enumerate() {
            item.pins[i] = (*p).into();
        }
        assert!(pin_map(&item, 3, &["A".into(), "B".into(), "C".into()]).is_none());
        assert_eq!(
            pin_map(&item, 3, &["5".into(), "3".into(), "1".into()]),
            Some(vec![2, 1, 0])
        );
    }
}
