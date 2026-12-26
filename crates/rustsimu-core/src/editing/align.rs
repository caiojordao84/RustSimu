//! Ligar bornes alinhados: uma peça pousada em linha com outra fica logo ligada a ela, sem
//! se traçarem os fios um a um.
//!
//! Só se ligam bornes livres, virados um para o outro e sem nada pelo meio. Entre duas peças
//! de vários polos ligam-se todos ou nenhum: um passo ao lado, as fases ficavam trocadas.

use std::collections::HashSet;

use crate::editing::splice::{is_fluid_pin, splice_part};
use crate::model::{SchematicDocument, SchematicItem};
use crate::project::wires::{is_connection_point, is_supply, Conductor};
use crate::sim::graph::item_pin_points;
use crate::symbols::identity::item_bounds;

type Point = (i32, i32);

/// Até onde se liga outra peça, em unidades da folha: dez módulos. Mais longe, já costuma ser
/// outro circuito na mesma coluna. Dois bornes da mesma linha (a terra da alimentação e a do
/// motor) não têm limite.
pub const REACH: i32 = 60;
/// Passo da grelha.
const STEP: i32 = 3;

/// Um fio a traçar entre dois bornes, com o tipo de condutor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Link {
    pub tipo: i32,
    pub from: Point,
    pub to: Point,
}

/// Um borne elétrico: onde está, para que lado sai o condutor e a linha que o nome indica.
struct Pin {
    at: Point,
    out: Point,
    line: Option<Conductor>,
}

fn is_part(item: &SchematicItem) -> bool {
    !item.is_wire() && !item.is_junction() && !item.is_graphic()
}

/// Os bornes elétricos de uma peça. As vias de ar e óleo ficam de fora: o tubo depende do
/// fluido, e juntar duas vias à pressa pode ligar a pressão ao escape.
fn electric_pins(item: &SchematicItem) -> Vec<Pin> {
    let points = item_pin_points(item);
    let labels: Vec<String> = match crate::symbols::symbol_of(item) {
        Some(sym) => sym.world_pins(item).into_iter().map(|p| p.1).collect(),
        None => item.pins.to_vec(),
    };
    let imported = || {
        let id = item.symbol_id_or_slug()?;
        let element = crate::symbols::canonical::global_dictionary()?.get(id)?;
        Some(element.family == "electric")
    };
    let electric = |i: usize| match is_fluid_pin(item, i) {
        Some(fluid) => !fluid,
        None => imported() == Some(true),
    };
    let sides = crate::sheet::labels::pin_directions(item);
    (points.into_iter().enumerate())
        .filter(|(i, _)| electric(*i))
        .filter_map(|(i, at)| {
            let out = sides.iter().find(|s| s.0 == at)?.1;
            // Só numa alimentação o nome diz a linha; o N e o PE dizem-na em qualquer peça.
            let line = (labels.get(i))
                .and_then(|l| Conductor::from_supply_pin(l.trim()))
                .filter(|c| is_supply(item.tipo) || matches!(c, Conductor::N | Conductor::PE));
            Some(Pin { at, out, line })
        })
        .collect()
}

/// Distância de `a` a `b` se estão virados um para o outro, na mesma linha.
fn facing(a: &Pin, b: &Pin) -> Option<i32> {
    let (dx, dy) = (b.at.0 - a.at.0, b.at.1 - a.at.1);
    let gap = dx.abs() + dy.abs();
    let straight = (dx == 0 || dy == 0) && (dx.signum(), dy.signum()) == a.out;
    (straight && gap > 0 && b.out == (-a.out.0, -a.out.1)).then_some(gap)
}

/// `true` se entre os bornes `a` e `b` não há fio, nó, borne nem corpo de outra peça.
/// Um fio que atravesse também conta: não se sabe se era para o ligar.
fn is_clear(items: &[SchematicItem], a: Point, b: Point, ends: [i32; 2]) -> bool {
    let (x0, x1) = (a.0.min(b.0), a.0.max(b.0));
    let (y0, y1) = (a.1.min(b.1), a.1.max(b.1));
    let on_path = |p: Point| p.0 >= x0 && p.0 <= x1 && p.1 >= y0 && p.1 <= y1;
    !items.iter().any(|item| {
        if item.is_graphic() {
            return false;
        }
        if item.is_wire() {
            return item.x1.min(item.x2) <= x1
                && item.x1.max(item.x2) >= x0
                && item.y1.min(item.y2) <= y1
                && item.y1.max(item.y2) >= y0;
        }
        if item.is_junction() {
            return on_path((item.x1, item.y1));
        }
        if (item_pin_points(item).into_iter()).any(|p| p != a && p != b && on_path(p)) {
            return true;
        }
        // A caixa da peça traz 2 u de folga à volta, mas as medidas vêm arredondadas.
        let (l, t, r, d) = item_bounds(item);
        let (l, t, r, d) = (l + 1, t + 1, r - 1, d - 1);
        let across = if x0 == x1 {
            l < x0 && r > x0 && t < y1 && d > y0
        } else {
            t < y0 && d > y0 && l < x1 && r > x0
        };
        across && !ends.contains(&item.id)
    })
}

/// Tipo do fio pela linha dos bornes: neutro, terra, corrente contínua ou fase.
fn wire_type(a: &Pin, b: &Pin) -> i32 {
    match a.line.or(b.line) {
        Some(Conductor::PE) => 4010,
        Some(Conductor::N) => 4009,
        Some(Conductor::DcPos) => 4003,
        Some(Conductor::DcNeg) => 4004,
        _ => 4000,
    }
}

/// Linhas diferentes frente a frente (fase e neutro), ou a terra virada para o que não é
/// terra nem um borne de régua: as peças estão um polo ao lado.
fn mismatched(a: (&SchematicItem, &Pin), b: (&SchematicItem, &Pin)) -> bool {
    use crate::symbols::{classify_item_role, ApparatusRole};
    let terminal = |i| classify_item_role(i) == ApparatusRole::Terminal;
    match (a.1.line, b.1.line) {
        (Some(x), Some(y)) => x != y,
        (Some(Conductor::PE), None) => !terminal(b.0),
        (None, Some(Conductor::PE)) => !terminal(a.0),
        _ => false,
    }
}

/// Os fios que faltam para ligar a peça `id` às que estão em linha com ela.
pub fn links(items: &[SchematicItem], id: i32) -> Vec<Link> {
    let Some(part) = items.iter().find(|i| i.id == id && is_part(i)) else {
        return Vec::new();
    };
    let own = electric_pins(part);
    if own.is_empty() {
        return Vec::new();
    }
    let free = |p: Point, of: i32| {
        // Dois bornes da mesma peça no mesmo ponto não são uma ligação.
        !items
            .iter()
            .filter(|i| i.id != of)
            .any(|i| is_connection_point(std::slice::from_ref(i), p.0, p.1))
    };
    let mut out: Vec<Link> = Vec::new();
    for other in items.iter().filter(|i| i.id != id && is_part(i)) {
        // Duas alimentações ligadas uma à outra são um curto-circuito.
        if is_supply(part.tipo) && is_supply(other.tipo) {
            continue;
        }
        let (l, t, r, d) = item_bounds(other);
        let near = own.iter().any(|p| {
            let (x, y) = p.at;
            (x >= l && x <= r) || (y >= t && y <= d)
        });
        if !near {
            continue;
        }
        let theirs = electric_pins(other);
        for side in [(0, -1), (0, 1), (-1, 0), (1, 0)] {
            let back = (-side.0, -side.1);
            let pairs: Vec<(usize, &Pin)> = (own.iter().enumerate())
                .filter(|(_, p)| p.out == side)
                .filter_map(|(i, p)| {
                    let to = (theirs.iter())
                        .filter_map(|q| Some((facing(p, q)?, q)))
                        .min_by_key(|m| m.0)?;
                    Some((i, to.1))
                })
                .collect();
            let count = |pins: &[Pin], out: Point| pins.iter().filter(|p| p.out == out).count();
            if pairs.is_empty() || pairs.len() < count(&own, side).min(count(&theirs, back)) {
                continue;
            }
            if pairs
                .iter()
                .any(|(i, q)| mismatched((part, &own[*i]), (other, q)))
            {
                continue;
            }
            let in_reach = |p: &Pin, q: &Pin| {
                facing(p, q).is_some_and(|gap| gap <= REACH)
                    || (p.line.is_some() && p.line == q.line)
            };
            let wanted: Vec<_> = (pairs.into_iter())
                .filter(|(i, q)| in_reach(&own[*i], q))
                .filter(|(i, q)| free(own[*i].at, id) && free(q.at, other.id))
                .collect();
            if (wanted.iter()).all(|(i, q)| is_clear(items, own[*i].at, q.at, [id, other.id])) {
                out.extend(wanted.into_iter().map(|(i, q)| Link {
                    tipo: wire_type(&own[i], q),
                    from: own[i].at.min(q.at),
                    to: own[i].at.max(q.at),
                }));
            }
        }
    }
    out.sort_by_key(|l| (l.from, l.to));
    out.dedup();
    out
}

/// Liga a peça `id` às que estão em linha com ela. Devolve os fios que traçou.
pub fn link_part(doc: &mut SchematicDocument, id: i32) -> Vec<Link> {
    let wires = links(&doc.items, id);
    for w in &wires {
        crate::editing::draw_wire(doc, w.tipo, w.from, w.to, true);
    }
    wires
}

/// Para uma peça acabada de colocar (com [`crate::editing::place_part_wired`]): liga-a às que
/// estão em linha. Se falhou por um passo da grelha, chega-se ao sítio certo.
pub fn settle_placed(doc: &mut SchematicDocument, id: i32) -> Vec<Link> {
    let wires = link_part(doc, id);
    if !wires.is_empty() {
        return wires;
    }
    let Some(part) = doc.items.iter().find(|i| i.id == id) else {
        return wires;
    };
    let others: Vec<SchematicItem> = doc.items.iter().filter(|i| i.id != id).cloned().collect();
    let touches = |part: &SchematicItem| {
        (item_pin_points(part).iter()).any(|p| is_connection_point(&others, p.0, p.1))
    };
    if touches(part) {
        return wires;
    }
    let alone = crate::editing::drag::DragAttachments::only(HashSet::from([id]));
    for (dx, dy) in [(STEP, 0), (-STEP, 0), (0, STEP), (0, -STEP)] {
        let mut items = doc.items.clone();
        alone.translate(&mut items, dx, dy);
        // Só de lado: afastar ou aproximar não alinha nada.
        let straight = |l: &Link| {
            if dx != 0 {
                l.from.0 == l.to.0
            } else {
                l.from.1 == l.to.1
            }
        };
        let found = links(&items, id);
        let clear = !items.iter().any(|i| i.id == id && touches(i));
        if clear && !found.is_empty() && found.iter().all(straight) {
            doc.items = items;
            return link_part(doc, id);
        }
    }
    wires
}

/// Para uma peça que se acabou de arrastar. `loose`: andava sozinha, sem fios, e pode
/// intercalar-se noutro.
pub fn settle_moved(doc: &mut SchematicDocument, id: i32, loose: bool) -> Vec<Link> {
    if loose {
        splice_part(doc, id);
    }
    link_part(doc, id)
}

#[cfg(test)]
mod tests;
