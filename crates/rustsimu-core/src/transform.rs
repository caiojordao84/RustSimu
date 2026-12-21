//! Rodar e espelhar à volta do centro: de uma peça, ou do conjunto selecionado.
//!
//! A peça fica no mesmo sítio, só muda de orientação. Os fios ligados aos bornes que
//! não estão selecionados seguem os bornes e voltam a ficar a 90°.

use std::collections::{HashMap, HashSet};

use crate::model::{transform_offset_f32, SchematicDocument, SchematicItem};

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
    crate::wires::straighten(doc);
    doc.sim.invalidate_cache();
    true
}

/// Caixa que uma peça, fio ou texto ocupa na folha: `(x1, y1, x2, y2)` com folga.
pub fn item_bounds(item: &crate::model::SchematicItem) -> (i32, i32, i32, i32) {
    if item.is_wire() {
        let min_x = item.x1.min(item.x2) - 2;
        let max_x = item.x1.max(item.x2) + 2;
        let min_y = item.y1.min(item.y2) - 2;
        let max_y = item.y1.max(item.y2) + 2;
        (min_x, min_y, max_x, max_y)
    } else if item.is_graphic_object() {
        let min_x = item.x1.min(item.x2) - 2;
        let max_x = item.x1.max(item.x2).max(min_x + 4) + 2;
        let min_y = item.y1.min(item.y2) - 2;
        let max_y = item.y1.max(item.y2).max(min_y + 4) + 2;
        (min_x, min_y, max_x, max_y)
    } else if item.tipo == 8 {
        item.text_world_bounds()
    } else if let Some(sym) = crate::symbols::find_symbol_ref(item.tipo) {
        let (bx1, by1, bx2, by2) = (
            sym.bounds.0 / 5,
            sym.bounds.1 / 5,
            sym.bounds.2 / 5,
            sym.bounds.3 / 5,
        );
        let (p1x, p1y) = crate::model::transform_offset(bx1, by1, item.orientation);
        let (p2x, p2y) = crate::model::transform_offset(bx2, by2, item.orientation);
        let min_x = item.x1 + p1x.min(p2x) - 2;
        let max_x = item.x1 + p1x.max(p2x) + 2;
        let min_y = item.y1 + p1y.min(p2y) - 2;
        let max_y = item.y1 + p1y.max(p2y) + 2;
        (min_x, min_y, max_x, max_y)
    } else if let Some(qet_type) = item.symbol_id_or_slug() {
        crate::pneu::palette::ensure_svg_registrados();
        if let Some(parsed) = crate::svg_symbol::get_parsed_svg(qet_type) {
            let (vx, vy, vw, vh) = parsed.view_box;
            let s = parsed.scale_factor();
            let (scale_vx, scale_vy, scale_vw, scale_vh) = (vx * s, vy * s, vw * s, vh * s);
            let (p1x, p1y) =
                crate::model::transform_offset_f32(scale_vx, scale_vy, item.orientation);
            let (p2x, p2y) = crate::model::transform_offset_f32(
                scale_vx + scale_vw,
                scale_vy + scale_vh,
                item.orientation,
            );
            let min_x = item.x1 + p1x.min(p2x).round() as i32 - 3;
            let max_x = item.x1 + p1x.max(p2x).round() as i32 + 3;
            let min_y = item.y1 + p1y.min(p2y).round() as i32 - 3;
            let max_y = item.y1 + p1y.max(p2y).round() as i32 + 3;
            (min_x, min_y, max_x, max_y)
        } else {
            (item.x1 - 6, item.y1 - 6, item.x1 + 6, item.y1 + 6)
        }
    } else if item.is_junction() {
        (item.x1 - 3, item.y1 - 3, item.x1 + 3, item.y1 + 3)
    } else {
        (item.x1 - 6, item.y1 - 6, item.x1 + 6, item.y1 + 6)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn composicao_das_orientacoes() {
        // Quatro rotações voltam ao início, em qualquer orientação.
        for o in 0..8 {
            let mut k = o;
            for _ in 0..4 {
                k = compose(Op::RotateCw, k);
            }
            assert_eq!(k, o);
            assert_eq!(compose(Op::RotateCcw, compose(Op::RotateCw, o)), o);
            assert_eq!(compose(Op::MirrorH, compose(Op::MirrorH, o)), o);
            assert_eq!(compose(Op::MirrorV, compose(Op::MirrorV, o)), o);
        }
        assert_eq!(compose(Op::RotateCw, 0), 1);
        assert_eq!(compose(Op::MirrorH, 0), 4);
        assert_eq!(compose(Op::MirrorV, 0), 5);
    }
}
