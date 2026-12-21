//! Religa os cabos de projetos gravados antes de uma mudança de posição dos bornes.
//!
//! - Versão 1: os símbolos da biblioteca (QElectroTech) passaram a ter os bornes na grade.
//! - Versão 2: os disjuntores 6000, 6003 e 6004 voltaram à altura dos contactos do CADe_SIMU
//!   (bornes de baixo a 12 unidades, como o 6002, os botões e os contactores).
//!
//! Só corre uma vez por folha: `SchematicDocument::pin_grid_version` fica gravado no ficheiro.

use std::collections::{HashMap, HashSet};

use crate::model::{SchematicDocument, SchematicItem, CURRENT_PIN_GRID_VERSION};
use crate::sim::graph::{item_pin_points, point_on_segment, terminal_world_point};

type Point = (i32, i32);

/// Bornes das peças nativas que mudaram de sítio na versão 2: `(tipo, [(índice, posição antiga)])`.
const NATIVE_MOVES_V2: &[(i32, &[(usize, Point)])] = &[
    (6000, &[(1, (0, 15))]),
    (6003, &[(3, (0, 21)), (4, (6, 21)), (5, (12, 21))]),
    (
        6004,
        &[(4, (0, 21)), (5, (6, 21)), (6, (12, 21)), (7, (18, 21))],
    ),
];

/// `(posição antiga, posição nova)` de cada borne que mudou de sítio desde a versão `from`.
fn moved_pins(item: &SchematicItem, from: u32) -> Vec<(Point, Point)> {
    if from < 2 {
        if let Some((_, pins)) = NATIVE_MOVES_V2.iter().find(|(t, _)| *t == item.tipo) {
            let new = item_pin_points(item);
            return pins
                .iter()
                .filter_map(|&(idx, (x, y))| {
                    let old = terminal_world_point(item, x as f32, y as f32);
                    new.get(idx).map(|&n| (old, n))
                })
                .collect();
        }
    }
    if from >= 1 || item.tipo != 20000 {
        return Vec::new();
    }
    let new = item_pin_points(item);
    if new.is_empty() {
        return Vec::new();
    }
    let Some(symbol) = item
        .symbol_id_or_slug()
        .and_then(crate::svg_symbol::get_parsed_svg)
    else {
        return Vec::new();
    };
    symbol
        .pre_grid_terminals
        .iter()
        .map(|&(x, y)| terminal_world_point(item, x, y))
        .zip(new)
        .collect()
}

/// Atualiza a folha para a posição atual dos bornes. Devolve quantas peças tinham cabos a religar.
pub fn reconnect_moved_pins(doc: &mut SchematicDocument) -> usize {
    if doc.pin_grid_version >= CURRENT_PIN_GRID_VERSION {
        return 0;
    }
    let from = doc.pin_grid_version;
    doc.pin_grid_version = CURRENT_PIN_GRID_VERSION;

    let moves: Vec<(i32, Vec<(Point, Point)>)> = doc
        .items
        .iter()
        .map(|i| (i.id, moved_pins(i, from)))
        .filter(|(_, pins)| pins.iter().any(|(old, new)| old != new))
        .collect();
    if moves.is_empty() {
        return 0;
    }
    let moved_ids: HashSet<i32> = moves.iter().map(|m| m.0).collect();

    // Tudo o que estava ligado em cada ponto, nas posições antigas.
    let mut fixed: HashSet<Point> = HashSet::new();
    let mut targets: HashMap<Point, Vec<Point>> = HashMap::new();
    for (_, pins) in &moves {
        for &(old, new) in pins {
            let at = targets.entry(old).or_default();
            if !at.contains(&new) {
                at.push(new);
            }
        }
    }
    let mut contacts: HashSet<Point> = targets.keys().copied().collect();
    for item in &doc.items {
        if item.is_graphic() || moved_ids.contains(&item.id) {
            continue;
        }
        if item.is_wire() {
            contacts.extend([(item.x1, item.y1), (item.x2, item.y2)]);
        } else if item.is_junction() {
            contacts.insert((item.x1, item.y1));
        } else {
            fixed.extend(item_pin_points(item));
        }
    }
    contacts.extend(&fixed);

    let wires: Vec<SchematicItem> = doc.items.iter().filter(|i| i.is_wire()).cloned().collect();
    let mut next_id = doc.next_id();
    let mut added: Vec<SchematicItem> = Vec::new();
    let mut reached: HashSet<(Point, Point)> = HashSet::new();
    let mut link = |like: Option<&SchematicItem>, from: Point, to: Point| {
        let mut wire = like
            .cloned()
            .unwrap_or_else(|| SchematicItem::new_wire(next_id, 4000, from.0, from.1, to.0, to.1));
        wire.id = next_id;
        wire.qet_uuid = None;
        (wire.x1, wire.y1) = from;
        (wire.x2, wire.y2) = to;
        next_id += 1;
        added.push(wire);
    };

    // Um ponto só se desfaz se nada fixo (outro borne, ou cabo que passa a direito) lá ficar.
    let stays = |p: Point| {
        fixed.contains(&p)
            || wires.iter().any(|w| {
                (w.x1, w.y1) != p
                    && (w.x2, w.y2) != p
                    && point_on_segment(p.0, p.1, w.x1, w.y1, w.x2, w.y2)
            })
    };

    for item in doc.items.iter_mut() {
        let single = |p: Point| {
            targets
                .get(&p)
                .filter(|t| !stays(p) && t[0] != p)
                .map(|t| t[0])
        };
        if item.is_junction() {
            if let Some(new) = single((item.x1, item.y1)) {
                (item.x1, item.y1) = new;
                (item.x2, item.y2) = new;
            }
        } else if item.is_wire() {
            let ends = [(item.x1, item.y1), (item.x2, item.y2)];
            for (k, &end) in ends.iter().enumerate() {
                let Some(new) = single(end) else { continue };
                reached.insert((end, new));
                let other = ends[1 - k];
                // Derivações a meio do cabo: só o troço até à primeira acompanha o borne.
                let branch = contacts
                    .iter()
                    .copied()
                    .filter(|c| *c != end && *c != other)
                    .filter(|c| point_on_segment(c.0, c.1, end.0, end.1, other.0, other.1))
                    .min_by_key(|c| ((c.0 - end.0).abs() + (c.1 - end.1).abs(), *c));
                let end_now = if let Some(branch) = branch {
                    link(Some(item), branch, new);
                    branch
                } else {
                    new
                };
                if k == 0 {
                    (item.x1, item.y1) = end_now;
                } else {
                    (item.x2, item.y2) = end_now;
                }
            }
        }
    }

    // Bornes que tocavam noutro borne ou num cabo que passa a direito ganham um cabo curto.
    let mut relinked: HashSet<i32> = HashSet::new();
    let mut points: Vec<(&Point, &Vec<Point>)> = targets.iter().collect();
    points.sort();
    for (&old, new) in points {
        let anchor = if stays(old) { old } else { new[0] };
        for &pin in new {
            if pin != anchor {
                link(None, anchor, pin);
                reached.insert((old, pin));
            }
        }
    }
    for (id, pins) in &moves {
        if pins.iter().any(|p| p.0 != p.1 && reached.contains(p)) {
            relinked.insert(*id);
        }
    }
    doc.items.extend(added);
    relinked.len()
}
