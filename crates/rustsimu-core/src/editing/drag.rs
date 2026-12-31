//! Arraste de elementos mantendo os cabos ligados a todos os bornes.
//!
//! As ligações são fotografadas uma única vez, no início do arraste. Assim, um borne que passe
//! por cima de um cabo alheio a meio do movimento não o captura.

use std::collections::{HashMap, HashSet};

use crate::model::SchematicItem;
use crate::sim::graph::{item_pin_points, point_on_segment};

/// Pontas de cabo e nós que acompanham os elementos arrastados.
#[derive(Debug, Clone, Default)]
pub struct DragAttachments {
    /// Elementos movidos por inteiro.
    moved: HashSet<i32>,
    /// O único elemento escolhido. Um cilindro leva com ele as réguas, e continua a ser um só.
    alone: Option<i32>,
    /// `id do cabo -> (move P1, move P2)`.
    wire_ends: HashMap<i32, (bool, bool)>,
    /// Nós (`4001`) que assentam num borne movido.
    junctions: HashSet<i32>,
}

impl DragAttachments {
    /// Determina o que está ligado aos elementos `moved` nas posições atuais.
    pub fn capture(items: &[SchematicItem], mut moved: HashSet<i32>) -> Self {
        let alone = (moved.len() == 1).then(|| moved.iter().copied().next());
        moved.extend(crate::project::rulers::of_cylinders(items, &moved));
        let mut device_points: HashSet<(i32, i32)> = HashSet::new();
        let mut wire_points: HashSet<(i32, i32)> = HashSet::new();
        for item in items.iter().filter(|i| moved.contains(&i.id)) {
            if item.is_graphic() {
                continue;
            }
            if item.is_wire() {
                wire_points.insert((item.x1, item.y1));
                wire_points.insert((item.x2, item.y2));
            } else {
                device_points.extend(item_pin_points(item));
                // A origem também conta: é o ponto de ligação dos nós e de símbolos sem bornes.
                device_points.insert((item.x1, item.y1));
            }
        }

        // Puxar um cabo não pode arrancar outros cabos de um aparelho que ficou parado.
        if !wire_points.is_empty() {
            for item in items {
                if !moved.contains(&item.id) && !item.is_wire() && !item.is_graphic() {
                    for p in item_pin_points(item) {
                        wire_points.remove(&p);
                    }
                }
            }
        }

        let anchored =
            |x: i32, y: i32| device_points.contains(&(x, y)) || wire_points.contains(&(x, y));

        let mut wire_ends = HashMap::new();
        for w in items {
            if w.is_wire() && !moved.contains(&w.id) {
                let ends = (anchored(w.x1, w.y1), anchored(w.x2, w.y2));
                if ends.0 || ends.1 {
                    wire_ends.insert(w.id, ends);
                }
            }
        }

        // Um nó a meio de um cabo que fica parado continua a marcar essa derivação.
        let junctions = items
            .iter()
            .filter(|j| j.tipo == 4001 && !moved.contains(&j.id) && anchored(j.x1, j.y1))
            .filter(|j| {
                !items.iter().any(|w| {
                    w.is_wire()
                        && !moved.contains(&w.id)
                        && (w.x1, w.y1) != (j.x1, j.y1)
                        && (w.x2, w.y2) != (j.x1, j.y1)
                        && point_on_segment(j.x1, j.y1, w.x1, w.y1, w.x2, w.y2)
                })
            })
            .map(|j| j.id)
            .collect();

        Self {
            moved,
            alone: alone.flatten(),
            wire_ends,
            junctions,
        }
    }

    /// Só os elementos `moved`, sem levar cabos: uma cópia acabada de fazer (Ctrl +
    /// arrastar) está por cima do original, e os cabos dele não são dela.
    pub fn only(moved: HashSet<i32>) -> Self {
        Self {
            alone: (moved.len() == 1)
                .then(|| moved.iter().copied().next())
                .flatten(),
            moved,
            ..Self::default()
        }
    }

    /// A peça que anda sozinha, sem nada ligado: ao pousar pode intercalar-se num fio
    /// ([`crate::editing::splice::splice_part`]).
    pub fn loose_part(&self) -> Option<i32> {
        self.alone
            .filter(|_| self.wire_ends.is_empty() && self.junctions.is_empty())
    }

    /// Remove os cabos ligados (modo "Desconectar ao mover").
    pub fn disconnect(&mut self, items: &mut Vec<SchematicItem>) {
        items.retain(|i| !self.wire_ends.contains_key(&i.id));
        self.wire_ends.clear();
    }

    /// Desloca os elementos e o que lhes está ligado.
    pub fn translate(&self, items: &mut [SchematicItem], dx: i32, dy: i32) {
        for item in items {
            if self.moved.contains(&item.id) || self.junctions.contains(&item.id) {
                // Símbolos sem envelope próprio guardam (x2, y2) igual à origem ou a zero.
                let point_like = !item.is_wire()
                    && !item.is_graphic()
                    && ((item.x2, item.y2) == (item.x1, item.y1) || (item.x2, item.y2) == (0, 0));
                item.x1 += dx;
                item.y1 += dy;
                if point_like {
                    item.x2 = item.x1;
                    item.y2 = item.y1;
                } else {
                    item.x2 += dx;
                    item.y2 += dy;
                }
            } else if let Some(&(first, second)) = self.wire_ends.get(&item.id) {
                if first {
                    item.x1 += dx;
                    item.y1 += dy;
                }
                if second {
                    item.x2 += dx;
                    item.y2 += dy;
                }
            }
        }
    }
}
