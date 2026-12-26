//! Fios com uma ponta solta.

use std::collections::BTreeSet;

use super::sheet::{supplied, Sheet};
use super::{Kind, Report};

/// Pontas de fio que não chegam a nada. Uma barra pode passar da última derivação, e a de uma
/// alimentação pode não ter nenhuma. Devolve os nós das que deram aviso.
pub(super) fn loose_wires(page: usize, sheet: &Sheet, out: &mut Report) -> Vec<usize> {
    let graph = &sheet.list.graph;
    let ends: BTreeSet<usize> = (graph.wire_nodes.iter())
        .filter(|(w, a, b)| a != b && !sheet.items[*w].is_hose_port())
        .flat_map(|&(_, a, b)| [a, b])
        .filter(|&n| sheet.pins[n] == 0 && !sheet.leaves.contains(&n))
        .filter(|&n| sheet.around(n).len() == 1)
        .collect();
    let supplies: BTreeSet<usize> = (0..sheet.items.len())
        .flat_map(|i| supplied(sheet, i))
        .map(|(node, _)| node)
        .collect();
    let mut told = Vec::new();
    for &end in &ends {
        let far = follow(sheet, end);
        if match far {
            Far::Bar => true,
            Far::At(n) => supplies.contains(&n) || (ends.contains(&n) && n < end),
        } {
            continue;
        }
        let touching = |&&(_, a, b): &&(usize, usize, usize)| a == end || b == end;
        let Some(&(wire, _, _)) = graph.wire_nodes.iter().find(touching) else {
            continue;
        };
        let whole = matches!(far, Far::At(n) if ends.contains(&n));
        let detail = if whole {
            "Sem nada em nenhuma ponta"
        } else {
            ""
        };
        let detail = out.lang.tr(detail).to_string();
        let at = graph.all_points[end];
        out.add_at(Kind::LooseWire, page, &sheet.items[wire], at, detail);
        told.push(end);
    }
    told
}

/// O que se encontra ao seguir um fio a partir de uma ponta.
enum Far {
    /// Um borne ou uma derivação de um fio que segue em frente: a ponta é só o que sobra dele.
    Bar,
    At(usize),
}

fn follow(sheet: &Sheet, end: usize) -> Far {
    let points = &sheet.list.graph.all_points;
    let (mut from, mut node) = (end, end);
    loop {
        let mut next = sheet.around(node);
        next.remove(&from);
        let taken = sheet.pins[node] > 0 || sheet.leaves.contains(&node);
        let bend = next.first().filter(|_| next.len() == 1 && !taken);
        if let Some(&only) = bend.filter(|n| **n != end) {
            (from, node) = (node, only);
            continue;
        }
        let straight = |&n: &usize| {
            let ((ax, ay), (bx, by), (cx, cy)) = (points[from], points[node], points[n]);
            let (ux, uy) = (i64::from(bx - ax), i64::from(by - ay));
            let (vx, vy) = (i64::from(cx - bx), i64::from(cy - by));
            ux * vy == uy * vx && ux * vx + uy * vy > 0
        };
        return match next.iter().any(straight) {
            true => Far::Bar,
            false => Far::At(node),
        };
    }
}
