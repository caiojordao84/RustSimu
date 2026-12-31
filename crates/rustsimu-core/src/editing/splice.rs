//! Intercalar uma peça nos fios: largada em cima deles, corta-os entre os seus bornes e
//! fica em série, em vez de ficar em curto-circuito por baixo do desenho. Apagada, os fios
//! voltam a unir-se.

use std::collections::HashSet;

use crate::model::{SchematicDocument, SchematicItem};
use crate::sim::graph::{item_pin_points, point_on_segment};

type Point = (i32, i32);

/// Bornes que ficam em série quando a peça entra num fio, pelo índice. Uma fila de bornes
/// do mesmo lado (1, 3, 5) não é um par: ali o fio passa e liga-os.
fn series_pairs(item: &SchematicItem, count: usize) -> Vec<(usize, usize)> {
    if crate::project::wires::is_supply(item.tipo) {
        return Vec::new();
    }
    if count == 2 {
        return vec![(0, 1)];
    }
    let labels: Vec<String> = match crate::symbols::symbol_of(item) {
        Some(sym) => sym.world_pins(item).into_iter().map(|p| p.1).collect(),
        None => item.pins.iter().take(count).cloned().collect(),
    };
    let mut pairs = crate::project::wires::pass_through_pairs(&labels);
    let norm: Vec<String> = labels.iter().map(|l| l.trim().to_uppercase()).collect();
    let across = |a: &str, b: &str| {
        // Variadores e arrancadores, bobinas e o lado NA de um inversor (11-14).
        matches!(
            (a, b),
            ("L1", "U" | "U1") | ("L2", "V" | "V1") | ("L3", "W" | "W1") | ("A1", "A2")
        ) || matches!((a.parse::<u32>(), b.parse::<u32>()), (Ok(x), Ok(y))
            if x > 10 && matches!(x % 10, 1 | 5) && y == x + 3)
    };
    for (i, a) in norm.iter().enumerate() {
        for (j, b) in norm.iter().enumerate() {
            if across(a, b) {
                pairs.push((i, j));
            }
        }
    }
    pairs.retain(|&(i, j)| i < count && j < count);
    pairs
}

/// `Some(true)` se o borne é uma via de ar ou óleo, `Some(false)` se é elétrico, `None` se
/// a peça não permite saber.
pub(crate) fn is_fluid_pin(item: &SchematicItem, index: usize) -> Option<bool> {
    let sym = crate::symbols::symbol_of(item)?;
    if let Some(first) = crate::symbols::first_fluid_port(item.tipo) {
        return Some(index >= first);
    }
    Some(sym.category == crate::model::symbol::SymbolCategory::PneumaticActuators)
}

/// Corta os fios que passam por baixo da peça `id`, entre os bornes que ficam em série.
/// Devolve quantos troços abriu. Onde há uma derivação ou outro borne a meio não corta,
/// para não desligar o que lá está.
pub fn splice_part(doc: &mut SchematicDocument, id: i32) -> usize {
    let Some(part) = doc.items.iter().find(|i| i.id == id).cloned() else {
        return 0;
    };
    if part.is_wire() || part.is_junction() || part.is_graphic() {
        return 0;
    }
    let pins = item_pin_points(&part);
    let mut cuts = 0;
    for (i, j) in series_pairs(&part, pins.len()) {
        // Um borne de passagem (o mesmo nome dos dois lados) não muda o número do fio.
        let same_wire = part.pins.get(i) == part.pins.get(j);
        cuts += usize::from(cut_between(
            doc,
            pins[i],
            pins[j],
            is_fluid_pin(&part, i),
            same_wire,
        ));
    }
    if cuts > 0 {
        doc.sim.invalidate_cache();
    }
    cuts
}

/// Como [`splice_part`], para uma peça acabada de largar: se não tocou em nada e há fios a
/// um passo da grelha onde ela encaixa por inteiro, chega-se a eles. Largar com o dedo não é
/// exato, e a um passo do fio a peça parece ligada sem estar.
pub fn settle_part(doc: &mut SchematicDocument, id: i32) -> usize {
    const STEP: i32 = 3;
    let cuts = splice_part(doc, id);
    if cuts > 0 {
        return cuts;
    }
    let Some(part) = doc.items.iter().find(|i| i.id == id) else {
        return 0;
    };
    let pins = item_pin_points(part);
    let wanted = series_pairs(part, pins.len()).len();
    let others: Vec<SchematicItem> = doc.items.iter().filter(|i| i.id != id).cloned().collect();
    let touches = |p: &Point| crate::project::wires::is_connection_point(&others, p.0, p.1);
    if wanted == 0 || pins.iter().any(touches) {
        return 0;
    }
    let alone = crate::editing::drag::DragAttachments::only([id].into());
    for (dx, dy) in [(STEP, 0), (-STEP, 0), (0, STEP), (0, -STEP)] {
        let mut trial = doc.clone();
        alone.translate(&mut trial.items, dx, dy);
        if splice_part(&mut trial, id) == wanted {
            *doc = trial;
            return wanted;
        }
    }
    0
}

fn cut_between(
    doc: &mut SchematicDocument,
    a: Point,
    b: Point,
    fluid: Option<bool>,
    same_wire: bool,
) -> bool {
    let vertical = a.0 == b.0;
    if a == b || (!vertical && a.1 != b.1) {
        return false;
    }
    let along = |p: Point| if vertical { p.1 } else { p.0 };
    let on_line = |p: Point| if vertical { p.0 == a.0 } else { p.1 == a.1 };
    let (lo, hi) = (along(a).min(along(b)), along(a).max(along(b)));
    let inside = |p: Point| on_line(p) && along(p) > lo && along(p) < hi;

    // Os fios por baixo, com o troço que cada um ocupa.
    let mut under: Vec<(usize, i32, i32)> = Vec::new();
    for (k, w) in doc.items.iter().enumerate() {
        if !is_conductor(w) || fluid.is_some_and(|f| f != w.is_tube()) {
            continue;
        }
        let (p, q) = ((w.x1, w.y1), (w.x2, w.y2));
        if on_line(p) && on_line(q) {
            let (s, e) = (along(p).min(along(q)), along(p).max(along(q)));
            if s < hi && e > lo {
                under.push((k, s, e));
            }
        }
    }
    // Só corta se o fio vai mesmo de um borne ao outro.
    under.sort_by_key(|u| u.1);
    let mut reached = lo;
    for &(_, s, e) in &under {
        if s <= reached {
            reached = reached.max(e);
        }
    }
    if under.is_empty() || reached < hi {
        return false;
    }
    let branch = doc.items.iter().enumerate().any(|(k, item)| {
        if under.iter().any(|u| u.0 == k) || item.is_graphic() {
            return false;
        }
        if item.is_wire() {
            return inside((item.x1, item.y1)) || inside((item.x2, item.y2));
        }
        if item.is_junction() {
            // Um nó 4001 só conta se outro fio passa ali; as referências contam sempre.
            let at = (item.x1, item.y1);
            return inside(at)
                && (item.tipo != 4001
                    || doc.items.iter().enumerate().any(|(n, w)| {
                        w.is_wire()
                            && !under.iter().any(|u| u.0 == n)
                            && point_on_segment(at.0, at.1, w.x1, w.y1, w.x2, w.y2)
                    }));
        }
        item_pin_points(item).into_iter().any(inside)
    });
    if branch {
        return false;
    }

    // Quem escreve o número do lado de baixo é a numeração automática: aqui só se tira.
    detach_from_source(doc, &under.iter().map(|u| u.0).collect::<Vec<_>>());
    let point = |v: i32| if vertical { (a.0, v) } else { (v, a.1) };
    let mut gone: Vec<i32> = Vec::new();
    for &(k, s, e) in &under {
        let forward = along((doc.items[k].x1, doc.items[k].y1)) == s;
        let set = |w: &mut SchematicItem, from: i32, to: i32| {
            let (p, q) = if forward { (from, to) } else { (to, from) };
            ((w.x1, w.y1), (w.x2, w.y2)) = (point(p), point(q));
        };
        match (s < lo, e > hi) {
            (true, true) => {
                let mut tail = doc.items[k].clone();
                tail.id = doc.next_id();
                if !same_wire {
                    tail.tag.clear();
                }
                tail.show_tag = 0;
                tail.show_value = 0;
                set(&mut tail, hi, e);
                set(&mut doc.items[k], s, lo);
                crate::project::numbering::share_length(&mut doc.items[k], &mut tail);
                doc.items.push(tail);
            }
            (true, false) => set(&mut doc.items[k], s, lo),
            (false, true) => set(&mut doc.items[k], hi, e),
            (false, false) => gone.push(doc.items[k].id),
        }
    }
    doc.items
        .retain(|i| !gone.contains(&i.id) && !(i.tipo == 4001 && inside((i.x1, i.y1))));
    true
}

/// Apaga os elementos `ids`. Com `close_wires`, o fio onde uma peça estava intercalada
/// fecha-se. Devolve quantos troços fechou.
pub fn remove_items(doc: &mut SchematicDocument, ids: &HashSet<i32>, close_wires: bool) -> usize {
    let parts: Vec<SchematicItem> = doc
        .items
        .iter()
        .filter(|i| close_wires && ids.contains(&i.id) && lets_current_through(i))
        .cloned()
        .collect();
    crate::project::rulers::give_back(&mut doc.items, ids);
    doc.items.retain(|i| !ids.contains(&i.id));
    let closed = parts.iter().map(|part| close_gap(doc, part)).sum();
    doc.sim.invalidate_cache();
    closed
}

/// Contactos, proteções, botões e bornes: no lugar deles pode ficar um fio. No lugar de uma
/// bobina, lâmpada ou motor, o fio era um curto-circuito.
fn lets_current_through(item: &SchematicItem) -> bool {
    use crate::symbols::ApparatusRole as R;
    if item.is_wire() || item.is_junction() || item.is_graphic() {
        return false;
    }
    matches!(
        crate::symbols::classify_item_role(item),
        R::ThermalRelay
            | R::Breaker
            | R::Fuse
            | R::SwitchOrButton
            | R::PowerContactorPoles
            | R::AuxiliaryContact
            | R::TimedContact
            | R::ThermalAuxContact
            | R::Terminal
    )
}

/// Um polo da peça apagada, com o fio que chega a cada lado (índices em `items`).
struct Gap {
    a: Point,
    b: Point,
    wire_a: usize,
    wire_b: usize,
}

/// Une os fios que chegavam em linha aos dois lados de `part`, já fora da folha. Ou fecha
/// todos os polos que pode, ou nenhum, se fechar um deles ligar o que a peça separava de
/// outra maneira (ver [`would_bypass`]).
fn close_gap(doc: &mut SchematicDocument, part: &SchematicItem) -> usize {
    let pins = item_pin_points(part);
    let mut gaps = Vec::new();
    for (i, j) in series_pairs(part, pins.len()) {
        if is_fluid_pin(part, i) == Some(true) {
            continue;
        }
        let (a, b) = (pins[i], pins[j]);
        if a == b || (a.0 != b.0 && a.1 != b.1) {
            continue;
        }
        if let (Some(wire_a), Some(wire_b)) =
            (incoming(&doc.items, a, b), incoming(&doc.items, b, a))
        {
            gaps.push(Gap {
                a,
                b,
                wire_a,
                wire_b,
            });
        }
    }
    if gaps.is_empty() || would_bypass(&doc.items, &gaps) {
        return 0;
    }
    let ids: Vec<(i32, i32)> = gaps
        .iter()
        .map(|g| (doc.items[g.wire_a].id, doc.items[g.wire_b].id))
        .collect();
    for (gap, ids) in gaps.iter().zip(ids) {
        join_wires(doc, (gap.a, gap.b), ids);
    }
    gaps.len()
}

/// O fio que acaba em `at` e vem do lado contrário a `other`, em linha com os dois.
fn incoming(items: &[SchematicItem], at: Point, other: Point) -> Option<usize> {
    let away = |far: Point| {
        let (dx, dy) = ((at.0 - other.0).signum(), (at.1 - other.1).signum());
        let (ex, ey) = (far.0 - at.0, far.1 - at.1);
        (ex, ey) != (0, 0) && (ex.signum(), ey.signum()) == (dx, dy)
    };
    items.iter().position(|w| {
        let (p, q) = ((w.x1, w.y1), (w.x2, w.y2));
        is_conductor(w) && !w.is_tube() && ((p == at && away(q)) || (q == at && away(p)))
    })
}

/// `true` se um fio no lugar da peça estragava o resto do circuito:
/// - outro contacto ou aparelho está em paralelo com ela (o de selo de um botão) e ficava
///   em curto;
/// - os polos juntam-se de um lado (o contactor da estrela) e as fases ficavam unidas;
/// - há alguma coisa ligada a meio do troço.
fn would_bypass(items: &[SchematicItem], gaps: &[Gap]) -> bool {
    let between = |p: Point, g: &Gap| {
        p != g.a && p != g.b && point_on_segment(p.0, p.1, g.a.0, g.a.1, g.b.0, g.b.1)
    };
    let graph = crate::sim::graph::build_network_graph(items, 0);
    if (graph.all_points.iter()).any(|&p| gaps.iter().any(|g| between(p, g))) {
        return true;
    }
    let mut nets = crate::project::xref::compute_connected_components(&graph);
    let ends: Vec<(usize, usize)> = gaps
        .iter()
        .filter_map(|g| Some((graph.node_at(g.a.0, g.a.1)?, graph.node_at(g.b.0, g.b.1)?)))
        .collect();
    let one_side_shared = ends.iter().enumerate().any(|(n, &(a, b))| {
        (ends[..n].iter()).any(|&(c, d)| (nets[a] == nets[c]) != (nets[b] == nets[d]))
    });
    if one_side_shared {
        return true;
    }
    // Como ficava com os fios: nenhuma peça pode ter dois bornes que passem a ser o mesmo.
    let mut closed = nets.clone();
    for &(a, b) in &ends {
        if !merge(&mut closed, a, b) {
            return true;
        }
    }
    let shorted = graph.item_pin_nodes.values().any(|pins| {
        pins.iter().enumerate().any(|(n, &p)| {
            (pins[..n].iter()).any(|&q| nets[p] != nets[q] && closed[p] == closed[q])
        })
    });
    if shorted {
        return true;
    }
    // Um caminho por vários contactos seguidos também é um paralelo.
    for (k, pins) in &graph.item_pin_nodes {
        if lets_current_through(&items[*k]) {
            for (i, j) in series_pairs(&items[*k], pins.len()) {
                merge(&mut nets, pins[i], pins[j]);
            }
        }
    }
    ends.iter().any(|&(a, b)| !merge(&mut nets, a, b))
}

/// Junta as redes dos nós `a` e `b`; `false` se já eram a mesma.
fn merge(nets: &mut [usize], a: usize, b: usize) -> bool {
    let (from, to) = (nets[a], nets[b]);
    for net in nets.iter_mut().filter(|n| **n == from) {
        *net = to;
    }
    from != to
}

/// Une os dois fios num só, o mais antigo, que fica com o número. Se são de tipos
/// diferentes ficam os dois, encostados.
fn join_wires(doc: &mut SchematicDocument, (a, b): (Point, Point), (id_a, id_b): (i32, i32)) {
    let at = |doc: &SchematicDocument, id: i32| doc.items.iter().position(|i| i.id == id);
    let (Some(ka), Some(kb)) = (at(doc, id_a), at(doc, id_b)) else {
        return;
    };
    detach_from_source(doc, &[ka, kb]);
    let (keep, gone, near_keep, near_gone) = if id_a < id_b {
        (ka, kb, a, b)
    } else {
        (kb, ka, b, a)
    };
    let other = doc.items[gone].clone();
    let kept = &mut doc.items[keep];
    // Duas secções diferentes também são dois fios.
    let sections = (&kept.section, &other.section);
    let same = (kept.tipo, kept.subvariant, kept.color)
        == (other.tipo, other.subvariant, other.color)
        && !matches!(sections, (Some(a), Some(b)) if a != b);
    let target = match same {
        true if (other.x1, other.y1) == near_gone => (other.x2, other.y2),
        true => (other.x1, other.y1),
        false => near_gone,
    };
    if (kept.x1, kept.y1) == near_keep {
        (kept.x1, kept.y1) = target;
    } else {
        (kept.x2, kept.y2) = target;
    }
    if same {
        if kept.tag.trim().is_empty() {
            kept.tag = other.tag;
            kept.show_tag = other.show_tag;
        }
        if kept.section.is_none() {
            kept.section = other.section;
            kept.show_value = other.show_value;
        }
        kept.length_cm = match (kept.length_cm, other.length_cm) {
            (Some(a), Some(b)) => Some(a + b),
            (a, b) => a.or(b),
        };
        doc.items.remove(gone);
    }

    // Onde estava um borne só fica um nó se outro fio também ali chega.
    for p in [a, b] {
        let branch = doc.items.iter().any(|w| {
            is_conductor(w)
                && w.id != id_a
                && w.id != id_b
                && point_on_segment(p.0, p.1, w.x1, w.y1, w.x2, w.y2)
        });
        let node = |i: &SchematicItem| i.tipo == 4001 && (i.x1, i.y1) == p;
        if !branch {
            doc.items.retain(|i| !node(i));
        } else if !doc.items.iter().any(node) {
            crate::editing::place_junction(doc, p);
        }
    }
}

fn is_conductor(item: &SchematicItem) -> bool {
    item.is_wire() && !item.is_hose_trunk() && !item.is_hose_port()
}

/// Um condutor importado de um `.qet` grava-se lá tal como veio. Depois de cortado já não é
/// o mesmo: todos os seus troços passam a fios novos.
fn detach_from_source(doc: &mut SchematicDocument, wires: &[usize]) {
    let base = |i: &SchematicItem| {
        let uuid = i.qet_uuid.as_deref()?;
        Some(uuid.split('#').next().unwrap_or(uuid).to_string())
    };
    let sources: Vec<String> = wires.iter().filter_map(|&k| base(&doc.items[k])).collect();
    if sources.is_empty() {
        return;
    }
    for item in doc.items.iter_mut().filter(|i| i.is_wire()) {
        if base(item).is_some_and(|b| sources.contains(&b)) {
            item.qet_uuid = None;
        }
    }
}

#[cfg(test)]
mod tests;
