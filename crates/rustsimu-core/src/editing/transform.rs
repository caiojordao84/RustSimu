//! Rodar e espelhar à volta do centro: de uma peça, ou do conjunto selecionado.
//!
//! A peça fica no mesmo sítio, só muda de orientação. Os fios ligados aos bornes que
//! não estão selecionados seguem os bornes e voltam a ficar a 90°.

use std::collections::{HashMap, HashSet};

use crate::model::{transform_offset_f32, SchematicDocument, SchematicItem};
use crate::symbols::identity::item_bounds;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    /// Rodar 90° no sentido dos ponteiros do relógio.
    RotateCw,
    RotateCcw,
    /// Espelhar da esquerda para a direita.
    MirrorH,
    /// Espelhar de cima para baixo.
    MirrorV,
}

impl Op {
    /// A orientação (`0..=7`) que aplica esta operação a um vetor.
    fn as_orientation(self) -> i32 {
        match self {
            Op::RotateCw => 1,
            Op::RotateCcw => 3,
            Op::MirrorH => 4,
            Op::MirrorV => 5,
        }
    }
}

/// Orientação de uma peça depois de lhe aplicar `op`.
pub fn compose(op: Op, orientation: i32) -> i32 {
    let o = op.as_orientation();
    let apply = |k: i32, v: (f32, f32)| transform_offset_f32(v.0, v.1, k);
    (0..8)
        .find(|&k| {
            [(1.0, 0.0), (0.0, 1.0)]
                .iter()
                .all(|&v| apply(k, v) == apply(o, apply(orientation, v)))
        })
        .unwrap_or(orientation)
}

fn apply_point(op: Op, p: (f32, f32), c: (f32, f32)) -> (f32, f32) {
    let (dx, dy) = transform_offset_f32(p.0 - c.0, p.1 - c.1, op.as_orientation());
    (c.0 + dx, c.1 + dy)
}

fn round_pt(p: (f32, f32)) -> (i32, i32) {
    (p.0.round() as i32, p.1.round() as i32)
}

/// Centro da operação, perto de `c`, escolhido para os pontos inteiros da grelha irem
/// para pontos inteiros da grelha, e para a operação contrária voltar ao mesmo sítio.
///
/// Rodar 90° à volta de um ponto da grelha, ou do centro de uma casa, leva a grelha nela
/// própria; espelhar precisa só de um eixo num múltiplo de meio passo.
fn pivot(op: Op, c: (f32, f32), step: i32) -> (f32, f32) {
    let s = step.max(1) as f32;
    let half = |v: f32| (v / (s / 2.0)).round() * (s / 2.0);
    match op {
        Op::MirrorH => (half(c.0), c.1),
        Op::MirrorV => (c.0, half(c.1)),
        Op::RotateCw | Op::RotateCcw => {
            let grid = ((c.0 / s).round() * s, (c.1 / s).round() * s);
            let cell = (((c.0 / s).floor() + 0.5) * s, ((c.1 / s).floor() + 0.5) * s);
            let d = |p: (f32, f32)| (p.0 - c.0).hypot(p.1 - c.1);
            if d(cell) < d(grid) {
                cell
            } else {
                grid
            }
        }
    }
}

/// Peças com dois pontos que se transformam ponto a ponto (fios, linhas, retângulos).
fn is_two_point(item: &SchematicItem) -> bool {
    item.is_wire() || item.is_graphic_object()
}

fn bounds_center(item: &SchematicItem) -> (f32, f32) {
    let (x1, y1, x2, y2) = item_bounds(item);
    ((x1 + x2) as f32 / 2.0, (y1 + y2) as f32 / 2.0)
}

/// O arco guarda o ângulo inicial e a varredura (graus, sentido anti-horário).
fn turn_arc(item: &mut SchematicItem, op: Op) {
    if item.aux_coords[1] == 0 {
        item.aux_coords[1] = 90;
    }
    let (start, sweep) = (item.aux_coords[0], item.aux_coords[1]);
    item.aux_coords[0] = match op {
        Op::RotateCw => start - 90,
        Op::RotateCcw => start + 90,
        Op::MirrorH => 180 - start - sweep,
        Op::MirrorV => -start - sweep,
    }
    .rem_euclid(360);
}

/// Aplica `op` aos itens `targets` de `doc`. `step` é o passo da grelha.
/// Devolve `false` se não havia nada para transformar.
pub fn transform_selection(
    doc: &mut SchematicDocument,
    targets: &HashSet<i32>,
    op: Op,
    step: i32,
) -> bool {
    let chosen: Vec<usize> = doc
        .items
        .iter()
        .enumerate()
        .filter(|(_, i)| targets.contains(&i.id))
        .map(|(k, _)| k)
        .collect();
    if chosen.is_empty() {
        return false;
    }

    // Uma tabela lê-se sempre na horizontal: sozinha, não há nada para rodar.
    if chosen.iter().all(|&k| doc.items[k].is_parts_table()) {
        return false;
    }

    // Centro: o da peça, ou o do retângulo que envolve o conjunto; na grelha.
    let (mut x1, mut y1, mut x2, mut y2) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
    for &k in &chosen {
        let (a, b, c, d) = item_bounds(&doc.items[k]);
        x1 = x1.min(a);
        y1 = y1.min(b);
        x2 = x2.max(c);
        y2 = y2.max(d);
    }
    let raw_center = ((x1 + x2) as f32 / 2.0, (y1 + y2) as f32 / 2.0);
    let center = pivot(op, raw_center, step);

    // Para onde vai cada ponto de ligação dos itens transformados.
    let mut moved_points: HashMap<(i32, i32), (i32, i32)> = HashMap::new();

    for &k in &chosen {
        let item = &doc.items[k];
        if item.is_parts_table() {
            // Vai com o conjunto, sem rodar: só o centro muda de sítio.
            let old = bounds_center(item);
            let new = apply_point(op, old, center);
            let (dx, dy) = round_pt((new.0 - old.0, new.1 - old.1));
            let item = &mut doc.items[k];
            (item.x1, item.y1) = (item.x1 + dx, item.y1 + dy);
            (item.x2, item.y2) = (item.x2 + dx, item.y2 + dy);
            continue;
        }
        if is_two_point(item) {
            let a = round_pt(apply_point(op, (item.x1 as f32, item.y1 as f32), center));
            let b = round_pt(apply_point(op, (item.x2 as f32, item.y2 as f32), center));
            if item.is_wire() {
                moved_points.insert((item.x1, item.y1), a);
                moved_points.insert((item.x2, item.y2), b);
            }
            let item = &mut doc.items[k];
            (item.x1, item.y1) = a;
            (item.x2, item.y2) = b;
            if item.tipo == 10 {
                turn_arc(item, op);
            }
            if item.is_image() {
                item.orientation = compose(op, item.orientation);
                let (x, y) = (item.x1.min(item.x2), item.y1.min(item.y2));
                (item.x2, item.y2) = (item.x1.max(item.x2), item.y1.max(item.y2));
                (item.x1, item.y1) = (x, y);
            }
            if item.is_vector_graphic() {
                item.orientation = match op {
                    Op::RotateCw => (item.orientation + 1).rem_euclid(4),
                    Op::RotateCcw => (item.orientation + 3).rem_euclid(4),
                    _ => item.orientation,
                };
            }
            continue;
        }
        if item.is_junction() || item.tipo == 8 {
            let a = round_pt(apply_point(op, (item.x1 as f32, item.y1 as f32), center));
            moved_points.insert((item.x1, item.y1), a);
            let item = &mut doc.items[k];
            let (dx, dy) = (a.0 - item.x1, a.1 - item.y1);
            item.x1 += dx;
            item.y1 += dy;
            if item.tipo == 8 {
                item.x2 += dx;
                item.y2 += dy;
            }
            continue;
        }

        // Peça: o primeiro borne vai exatamente para a sua imagem e a orientação compõe-se;
        // sem bornes, usa-se o centro do desenho.
        let old_pins = crate::sim::graph::item_pin_points(item);
        let new_orientation = compose(op, item.orientation);
        let mut probe = item.clone();
        probe.orientation = new_orientation;
        (probe.x1, probe.y1) = (0, 0);
        let anchor = match (
            old_pins.first(),
            crate::sim::graph::item_pin_points(&probe).first(),
        ) {
            (Some(&p0), Some(&local)) => {
                let target = round_pt(apply_point(op, (p0.0 as f32, p0.1 as f32), center));
                (target.0 - local.0, target.1 - local.1)
            }
            _ => {
                let target = apply_point(op, bounds_center(item), center);
                let local = bounds_center(&probe);
                round_pt((target.0 - local.0, target.1 - local.1))
            }
        };
        let item = &mut doc.items[k];
        item.x2 += anchor.0 - item.x1;
        item.y2 += anchor.1 - item.y1;
        (item.x1, item.y1) = anchor;
        item.orientation = new_orientation;
        let new_pins = crate::sim::graph::item_pin_points(item);
        for (old, new) in old_pins.into_iter().zip(new_pins) {
            moved_points.insert(old, new);
        }
    }

    // Fios de fora da seleção: a ponta que estava num borne ou fio transformado vai com ele.
    for item in doc.items.iter_mut().filter(|i| !targets.contains(&i.id)) {
        if item.is_wire() {
            if let Some(&p) = moved_points.get(&(item.x1, item.y1)) {
                (item.x1, item.y1) = p;
            }
            if let Some(&p) = moved_points.get(&(item.x2, item.y2)) {
                (item.x2, item.y2) = p;
            }
        } else if item.is_junction() {
            if let Some(&p) = moved_points.get(&(item.x1, item.y1)) {
                (item.x1, item.y1) = p;
            }
        }
    }
    crate::project::wires::straighten(doc);
    doc.sim.invalidate_cache();
    true
}

#[cfg(test)]
mod tests;
