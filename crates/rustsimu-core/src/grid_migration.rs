//! Religa os cabos de projetos gravados antes de uma mudança de posição dos bornes.
//!
//! - Versão 1: os símbolos da biblioteca (QElectroTech) passaram a ter os bornes na grade.
//! - Versão 2: os disjuntores 6000, 6003 e 6004 voltaram à altura dos contactos do CADe_SIMU
//!   (bornes de baixo a 12 unidades, como o 6002, os botões e os contactores).
//! - Versão 3: o cilindro de ar de duplo efeito foi redesenhado, com o borne 2 a 15 unidades do 1.
//! - Versão 4: as válvulas direcionais passaram a metade do tamanho (vias a 3 unidades umas das
//!   outras, 9 unidades entre os bornes de cima e os de baixo).
//! - Versão 5: os atuadores com eletroválvula embutida (10500–10509) passaram a ter as vias de ar
//!   por baixo e os bornes dos solenoides por cima do corpo. Os `.cad` do CADe_SIMU têm os bornes
//!   antigos destes atuadores e também passam por aqui.
//! - Versão 6: a bomba, a limitadora, a retenção e as reguladoras de óleo passaram a ter 9 unidades
//!   entre as vias; o conversor de pressão (PEW) tem os bornes elétricos por cima; os vacuostatos
//!   7576/7588 têm `+`, `-` e `Q` por cima e a tomada de vácuo por baixo.
//!
//! Só corre uma vez por folha: `SchematicDocument::pin_grid_version` fica gravado no ficheiro.

use std::collections::{HashMap, HashSet};

use crate::model::{SchematicDocument, SchematicItem, CURRENT_PIN_GRID_VERSION, TUBO};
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

/// Vias das peças de fluidos que mudaram de sítio na versão 6, pelo nome, com a posição antiga.
fn fluid_v5_pins(classe: &str) -> &'static [(&'static str, i32, i32)] {
    use crate::pneu::hidraulica as h;
    match classe {
        h::BOMBA => &[("S", 0, 24)],
        h::LIMITADORA => &[("T", 0, 24)],
        h::RETENCAO | h::REGULADORA => &[("1", 0, 12)],
        h::REGULADORA_RETENCAO => &[("1", 0, 18)],
        "PEW" => &[("A1", -36, -6)],
        _ => &[],
    }
}

/// Bornes que mudaram na versão 6, ligados pelo nome (peças de fluidos) ou pela ordem
/// (vacuostatos nativos).
fn v6_moves(item: &SchematicItem) -> Vec<(Point, Point)> {
    if matches!(item.tipo, 7576 | 7588) {
        let old = crate::pneu::svg_editaveis::VACUOSTATO_V5;
        return old
            .iter()
            .zip(item_pin_points(item))
            .map(|(&(x, y), n)| (terminal_world_point(item, x as f32, y as f32), n))
            .collect();
    }
    if crate::sim::fluids::drawn_from_library(item) {
        return Vec::new();
    }
    let Some(classe) = crate::sim::fluids::fluidsim_class_of(item) else {
        return Vec::new();
    };
    let old = fluid_v5_pins(&classe);
    let Some((_, new)) = crate::pneu::svg_v1_classe(&classe, false).filter(|_| !old.is_empty())
    else {
        return Vec::new();
    };
    old.iter()
        .filter_map(|&(nome, x, y)| {
            let n = new.iter().find(|t| t.nome == nome)?;
            Some((
                terminal_world_point(item, x as f32, y as f32),
                terminal_world_point(item, n.x as f32, n.y as f32),
            ))
        })
        .collect()
}

/// Bornes dos atuadores com eletroválvula embutida até à versão 4, por ordem: `Y1±`, `Y2±` a
/// 12 unidades da âncora e, na ventosa, a via 1 por cima.
fn native_actuator_v4_pins(tipo: i32) -> &'static [Point] {
    match tipo {
        10507 => &[(0, 12), (6, 12), (12, 0)],
        10500 | 10501 | 10506 => &[(0, 12), (6, 12)],
        10502..=10505 | 10508 | 10509 => &[(0, 12), (6, 12), (12, 12), (18, 12)],
        _ => &[],
    }
}

/// Distância entre os bornes do cilindro de ar de duplo efeito até à versão 2.
const OLD_AIR_CYLINDER_SPAN: i32 = 30;

fn is_air_cylinder(item: &SchematicItem) -> bool {
    item.symbol_id_or_slug() == Some(crate::pneu::cilindro::DUPLO)
}

/// Meio de uma válvula direcional (`0` ar, `1` óleo), para o tubo que liga um borne que mudou.
fn valve_medium(item: &SchematicItem) -> Option<i32> {
    if crate::sim::fluids::drawn_from_library(item) {
        return None;
    }
    let classe = crate::sim::fluids::fluidsim_class_of(item)?;
    crate::pneu::bornes_v3::bornes(&classe)?;
    let oleo = match crate::pneu::valvula::ConfigValvula::de_codigo(&classe) {
        Some(c) => c.meio == crate::pneu::valvula::Meio::Oleo,
        None => classe.starts_with('H'),
    };
    Some(i32::from(oleo))
}

/// Bornes de uma válvula direcional que mudaram com a versão 4, ligados pelo nome. As válvulas
/// desenhadas com um símbolo da biblioteca (QElectroTech) não mudaram.
fn valve_moves(item: &SchematicItem) -> Option<Vec<(Point, Point)>> {
    if crate::sim::fluids::drawn_from_library(item) {
        return None;
    }
    let classe = crate::sim::fluids::fluidsim_class_of(item)?;
    let old = crate::pneu::bornes_v3::bornes(&classe)?;
    let (_, new) = crate::pneu::svg_v1_classe(&classe, false)?;
    Some(
        old.iter()
            .filter_map(|(nome, x, y)| {
                let n = new.iter().find(|t| &t.nome == nome)?;
                Some((
                    terminal_world_point(item, *x as f32, *y as f32),
                    terminal_world_point(item, n.x as f32, n.y as f32),
                ))
            })
            .collect(),
    )
}

/// `(posição antiga, posição nova)` de cada borne que mudou de sítio desde a versão `from`.
fn moved_pins(item: &SchematicItem, from: u32) -> Vec<(Point, Point)> {
    if from < 6 {
        let moves = v6_moves(item);
        if !moves.is_empty() {
            return moves;
        }
    }
    if from < 5 {
        let old = native_actuator_v4_pins(item.tipo);
        if !old.is_empty() {
            let new = item_pin_points(item);
            return old
                .iter()
                .zip(new)
                .map(|(&(x, y), n)| (terminal_world_point(item, x as f32, y as f32), n))
                .collect();
        }
    }
    if from < 4 {
        if let Some(moves) = valve_moves(item) {
            return moves;
        }
    }
    if from < 3 && is_air_cylinder(item) {
        let old = terminal_world_point(item, OLD_AIR_CYLINDER_SPAN as f32, 0.0);
        let new = item_pin_points(item);
        return new.get(1).map(|&n| (old, n)).into_iter().collect();
    }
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
    // Entre bornes de ar ou de óleo o cabo de ligação é um tubo; o valor é o meio.
    let fluid_pins: HashMap<Point, i32> = doc
        .items
        .iter()
        .filter_map(|i| {
            let meio = if is_air_cylinder(i) {
                0
            } else {
                valve_medium(i)?
            };
            Some(item_pin_points(i).into_iter().map(move |p| (p, meio)))
        })
        .flatten()
        .collect();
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
        let mut wire = like.cloned().unwrap_or_else(|| match fluid_pins.get(&to) {
            Some(&meio) => {
                let mut tubo = SchematicItem::new_wire(next_id, TUBO, from.0, from.1, to.0, to.1);
                tubo.subvariant = meio;
                tubo
            }
            None => SchematicItem::new_wire(next_id, 4000, from.0, from.1, to.0, to.1),
        });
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

    let mut extended: HashSet<(Point, Point)> = HashSet::new();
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
                // Um cabo a direito fica como está, e um troço curto vai até ao borne: assim a
                // folha não ganha diagonais.
                let straight = |a: Point, b: Point| a.0 == b.0 || a.1 == b.1;
                if straight(end, other) && straight(end, new) && !straight(new, other) {
                    if extended.insert((end, new)) {
                        link(Some(item), end, new);
                    }
                    continue;
                }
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
