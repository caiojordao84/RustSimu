//! Uma folha que veio de um `.qet`, com o que se mudou nela.

use std::collections::HashSet;

use super::super::attributes::{update_conductor, wire_attributes, wire_num, write_group};
use super::super::{QetConductor, QetDiagram, QetElementInstance};
use super::geometry::wire_endpoint_dirs;
use super::wires::{default_wire_color, segments};
use super::{images, make_qet_uuid, Point, JUNCTION};
use crate::model::{SchematicDocument, SchematicItem};

/// Atualiza as posições e tags dos elementos em um `QetDiagram` a partir do `SchematicDocument` editado.
pub fn update_diagram_from_document(diagram: &mut QetDiagram, doc: &SchematicDocument) {
    let block = &doc.title_block;
    for (ours, theirs) in [
        (&block.title, &mut diagram.title),
        (&block.drawn_by, &mut diagram.author),
        (&block.drawn_date, &mut diagram.date),
    ] {
        if !ours.is_empty() {
            theirs.clone_from(ours);
        }
    }
    write_group(&mut diagram.raw_attributes, block);
    diagram.custom = block.extra.clone();

    remove_deleted(diagram, doc);
    // Uma imagem que não se conseguiu ler não está na folha: fica como veio.
    diagram.images.retain(|i| images::read_file(i).is_none());
    let shown = doc.items.iter().filter_map(|i| images::of(i, 1.0));
    diagram.images.extend(shown);
    for item in &doc.items {
        if let Some(uuid) = &item.qet_uuid {
            if let Some(el) = diagram.elements.iter_mut().find(|e| &e.uuid == uuid) {
                let (dx, dy) = doc.qet_anchor_offsets.get(uuid).copied().unwrap_or((0, 0));
                move_element(el, item, (dx, dy));
            }
        } else if item.is_wire() {
            add_wire(diagram, item);
        } else if item.picture.is_none() && !item.is_junction() && !(1..=8).contains(&item.tipo) {
            diagram.elements.push(new_element(item));
        }
    }
}

/// Tira o que veio do ficheiro e já não está na folha: as peças, os fios ligados a elas, os
/// fios apagados e os nós que ficaram sem fios. Os fios que ficam levam o que têm agora.
fn remove_deleted(diagram: &mut QetDiagram, doc: &SchematicDocument) {
    let present: HashSet<&str> = doc
        .items
        .iter()
        .filter_map(|i| i.qet_uuid.as_deref())
        .collect();
    let gone = |uuid: &str| doc.imported_uuids.contains(uuid) && !present.contains(uuid);
    let removed: HashSet<String> = (diagram.elements.iter())
        .filter(|e| gone(&e.uuid))
        .map(|e| e.uuid.clone())
        .collect();
    diagram.elements.retain(|e| !removed.contains(&e.uuid));

    let mut kept = Vec::with_capacity(diagram.conductors.len());
    for (idx, mut cond) in diagram.conductors.drain(..).enumerate() {
        let id = format!("cond_{idx}");
        if removed.contains(&cond.element1) || removed.contains(&cond.element2) || gone(&id) {
            continue;
        }
        let wires: Vec<&SchematicItem> = (doc.items.iter())
            .filter(|i| i.is_wire())
            .filter(|i| {
                let uuid = i.qet_uuid.as_deref().and_then(|u| u.split('#').next());
                uuid == Some(id.as_str())
            })
            .collect();
        update_conductor(&mut cond, &wires);
        kept.push(cond);
    }
    diagram.conductors = kept;

    let connected: HashSet<&str> = (diagram.conductors.iter())
        .flat_map(|c| [&c.element1[..], &c.element2[..]])
        .collect();
    (diagram.elements).retain(|e| !e.uuid.starts_with("node_") || connected.contains(&e.uuid[..]));
}

fn move_element(el: &mut QetElementInstance, item: &SchematicItem, (dx, dy): Point) {
    el.x = (item.x1 + dx) as f32;
    el.y = (item.y1 + dy) as f32;
    el.orientation = item.orientation;
    if !item.tag.is_empty() {
        match el.labels.first_mut() {
            Some(label) => label.clone_from(&item.tag),
            None => el.labels.push(item.tag.clone()),
        }
    }
}

/// Novo fio desenhado pelo usuário no editor, entre dois nós próprios.
fn add_wire(diagram: &mut QetDiagram, item: &SchematicItem) {
    let (from, to) = ((item.x1, item.y1), (item.x2, item.y2));
    let order = diagram.order;
    let [element1, element2] = [(from, 1), (to, 2)].map(|((x, y), end)| {
        let uuid = make_qet_uuid(&format!("diag_{order}_wnode_{}_{end}", item.id));
        diagram.elements.push(QetElementInstance {
            uuid: uuid.clone(),
            element_type: JUNCTION.to_string(),
            x: x as f32,
            y: y as f32,
            ..Default::default()
        });
        uuid
    });
    let (from_side, to_side) = wire_endpoint_dirs(from, to);
    let terminal = |side: &str| make_qet_uuid(&format!("term_{JUNCTION}_dir_{side}"));
    let (across, down) = (to.0 - from.0, to.1 - from.1);
    diagram.conductors.push(QetConductor {
        element1,
        terminal1: terminal(from_side),
        element2,
        terminal2: terminal(to_side),
        color: default_wire_color(item),
        num: wire_num(item),
        formula: wire_num(item),
        segments: if across != 0 && down != 0 {
            segments(across, down, 1.0)
        } else {
            Vec::new()
        },
        raw_attributes: wire_attributes(item),
    });
}

/// Novo elemento adicionado sem UUID QET prévio.
fn new_element(item: &SchematicItem) -> QetElementInstance {
    let element_type = item.qet_type.clone().unwrap_or_else(|| {
        let tipo = crate::symbols::dictionary::global_concept_dictionary()
            .resolve_for_cade_export(item)
            .unwrap_or(item.tipo);
        format!("embed://import/cade_native/type_{tipo}.elmt")
    });
    QetElementInstance {
        uuid: format!("item_{}", item.id),
        element_type,
        x: item.x1 as f32,
        y: item.y1 as f32,
        orientation: item.orientation.rem_euclid(4),
        z: 10,
        labels: if item.tag.is_empty() {
            Vec::new()
        } else {
            vec![item.tag.clone()]
        },
        ..Default::default()
    }
}
