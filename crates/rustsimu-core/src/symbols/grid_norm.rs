//! Pôr na grelha o que vem de fora: as peças de um `.cad` e as imagens.
//!
//! Garante que símbolos e objetos importados de arquivos `.cad` do CADe_SIMU e imagens
//! inseridas no diagrama alinhem-se ao módulo principal (`6u` = 4 mm) e à sub-grade
//! de precisão (`3u` = 2 mm) preservando a conectividade fio-pino.

use std::collections::HashMap;

use crate::model::{SchematicDocument, SchematicItem};
use crate::symbols::symbol_of;

/// Passo do módulo principal da grade em unidades CAD (6 = 4 mm).
pub const GRID_STEP: i32 = crate::model::GRID_MODULE_UNITS as i32;

/// Passo da sub-grade de precisão em unidades CAD (3 = 2 mm).
pub const SUB_GRID_STEP: i32 = crate::model::SUB_GRID_UNITS as i32;

/// Relatório de ajustes realizados durante a normalização de um documento importado.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GridNormReport {
    pub items_adjusted: usize,
    pub wires_reconnected: usize,
    pub max_delta: i32,
}

/// Arredonda uma coordenada escalar para o múltiplo mais próximo da sub-grade (`3u`).
#[inline]
pub fn snap_to_subgrid(v: i32) -> i32 {
    (v as f32 / SUB_GRID_STEP as f32).round() as i32 * SUB_GRID_STEP
}

/// Arredonda uma coordenada ou dimensão escalar para o múltiplo mais próximo da grade principal (`6u`).
#[inline]
pub fn snap_to_grid(v: i32) -> i32 {
    (v as f32 / GRID_STEP as f32).round() as i32 * GRID_STEP
}

/// Normaliza a origem e as dimensões de uma imagem inserida (`tipo == 9`) para a grade padronizada:
/// origem `(x, y)` alinhada à sub-grade (`3u`) e dimensões `(w, h)` em múltiplos de `GRID_STEP` (`6u`),
/// respeitando o tamanho mínimo de `2 * GRID_STEP` (`12u`).
pub fn normalize_image_bounds_to_grid(x: i32, y: i32, w: i32, h: i32) -> (i32, i32, i32, i32) {
    let min_dim = GRID_STEP * 2;
    let nx = snap_to_subgrid(x);
    let ny = snap_to_subgrid(y);
    let nw = snap_to_grid(w.max(min_dim)).max(min_dim);
    let nh = snap_to_grid(h.max(min_dim)).max(min_dim);
    (nx, ny, nw, nh)
}

impl GridNormReport {
    /// Conta um item que andou `deltas`. Devolve se andou mesmo.
    fn add(&mut self, deltas: [i32; 4]) -> bool {
        let farthest = deltas.into_iter().map(i32::abs).max().unwrap_or(0);
        if farthest > 0 {
            self.items_adjusted += 1;
            self.max_delta = self.max_delta.max(farthest);
        }
        farthest > 0
    }
}

/// Um pino de uma peça: o índice dela e o dele.
type PinAnchor = (usize, usize);

/// Os pinos das peças, no sítio em que estão agora.
fn pin_places(doc: &SchematicDocument) -> Vec<(PinAnchor, (i32, i32))> {
    let parts = doc.items.iter().enumerate();
    parts
        .filter_map(|(idx, item)| Some((idx, item, symbol_of(item)?)))
        .flat_map(|(idx, item, sym)| {
            let pins = sym.world_pins(item).into_iter();
            pins.map(move |(pin, _, at)| ((idx, pin), at))
        })
        .collect()
}

/// O pino mais perto de um ponto, a uma unidade no máximo (tolerância Chebyshev <= 1).
fn find_pin_anchor((px, py): (i32, i32), pins: &[(PinAnchor, (i32, i32))]) -> Option<PinAnchor> {
    let near = pins.iter().filter_map(|&(anchor, (x, y))| {
        let (dx, dy) = ((px - x).abs(), (py - y).abs());
        (dx.max(dy) <= 1).then_some((dx + dy, anchor))
    });
    near.min_by_key(|(distance, _)| *distance)
        .map(|(_, anchor)| anchor)
}

fn snap_point((x, y): (i32, i32)) -> (i32, i32) {
    (snap_to_subgrid(x), snap_to_subgrid(y))
}

/// Redimensiona/alinha itens importados de `.cad` para a sub-grade padronizada (`3u`),
/// preservando integralmente a conectividade elétrica entre pontas de cabos, nós e pinos de símbolos.
pub fn normalize_imported_cad_to_grid(doc: &mut SchematicDocument) -> GridNormReport {
    let mut report = GridNormReport::default();
    // 1. As pontas dos cabos e os nós que estão num pino, antes de mover qualquer símbolo.
    let pins = pin_places(doc);
    let anchors: Vec<[Option<PinAnchor>; 2]> = (doc.items.iter())
        .map(|item| {
            if item.is_wire() {
                [(item.x1, item.y1), (item.x2, item.y2)].map(|at| find_pin_anchor(at, &pins))
            } else if item.is_junction() {
                [find_pin_anchor((item.x1, item.y1), &pins), None]
            } else {
                [None, None]
            }
        })
        .collect();

    // 2. Ajustar os símbolos à sub-grade.
    for item in &mut doc.items {
        if !(item.is_wire() || item.is_junction() || item.is_graphic()) {
            snap_part(item, &mut report);
        }
    }

    // 3. Levar os cabos e os nós aos pinos onde estavam e alinhar o resto.
    let moved: HashMap<PinAnchor, (i32, i32)> = pin_places(doc).into_iter().collect();
    for (item, anchors) in doc.items.iter_mut().zip(anchors) {
        let place = |anchor: Option<PinAnchor>, at| {
            let pin = anchor.and_then(|a| moved.get(&a).copied());
            pin.unwrap_or_else(|| snap_point(at))
        };
        if item.is_wire() {
            let (x1, y1) = place(anchors[0], (item.x1, item.y1));
            let (x2, y2) = place(anchors[1], (item.x2, item.y2));
            let deltas = [x1 - item.x1, y1 - item.y1, x2 - item.x2, y2 - item.y2];
            (item.x1, item.y1, item.x2, item.y2) = (x1, y1, x2, y2);
            report.add(deltas);
            let reconnected = |end: usize| {
                anchors[end].is_some() && deltas[end * 2..end * 2 + 2].iter().any(|d| *d != 0)
            };
            report.wires_reconnected += usize::from(reconnected(0) || reconnected(1));
        } else if item.is_junction() {
            let (x, y) = place(anchors[0], (item.x1, item.y1));
            if report.add([x - item.x1, y - item.y1, 0, 0]) {
                (item.x1, item.y1, item.x2, item.y2) = (x, y, x, y);
            }
        } else if item.is_graphic() {
            snap_graphic(item, &mut report);
        }
    }
    report
}

/// Leva uma peça à sub-grade, com a caixa dela atrás.
fn snap_part(item: &mut SchematicItem, report: &mut GridNormReport) {
    let old = (item.x1, item.y1);
    let (x, y) = snap_point(old);
    let (dx, dy) = (x - old.0, y - old.1);
    if report.add([dx, dy, 0, 0]) {
        (item.x1, item.y1) = (x, y);
        (item.x2, item.y2) = (item.x2 + dx, item.y2 + dy);
    }
    // G-01 / G-03: Para detectores (7500..=7600), peças retiradas (10200..=10220) e atuadores nativos
    // (10500..=10509, 10550) com envelope explícito (x2 != x1 ou y2 != y1), alinhar dimensões a 6u.
    if matches!(item.tipo, 7500..=7600 | 10200..=10220 | 10500..=10509 | 10550) {
        let side = |span: i32| match span {
            0 => 0,
            _ => snap_to_grid(span.abs()).max(GRID_STEP) * span.signum(),
        };
        let x2 = item.x1 + side(item.x2 - item.x1);
        let y2 = item.y1 + side(item.y2 - item.y1);
        report.add([x2 - item.x2, y2 - item.y2, 0, 0]);
        (item.x2, item.y2) = (x2, y2);
    }
}

/// Leva uma figura à sub-grade, sem a deixar sem largura ou sem altura.
fn snap_graphic(item: &mut SchematicItem, report: &mut GridNormReport) {
    let (x1, y1) = snap_point((item.x1, item.y1));
    let (dx, dy) = (x1 - item.x1, y1 - item.y1);
    if item.tipo == 8 {
        // Textos (`tipo == 8`) ancoram em `(x1, y1)` e usam `(x2, y2)` como largura/altura computada da caixa.
        report.add([dx, dy, 0, 0]);
        (item.x1, item.y1) = (x1, y1);
        (item.x2, item.y2) = (item.x2 + dx, item.y2 + dy);
        return;
    }
    let (mut x2, mut y2) = snap_point((item.x2, item.y2));
    if matches!(item.tipo, 2..=5 | 9 | 10) {
        if (x2 - x1).abs() < SUB_GRID_STEP {
            x2 = x1 + SUB_GRID_STEP;
        }
        if (y2 - y1).abs() < SUB_GRID_STEP {
            y2 = y1 + SUB_GRID_STEP;
        }
    }
    report.add([dx, dy, x2 - item.x2, y2 - item.y2]);
    (item.x1, item.y1, item.x2, item.y2) = (x1, y1, x2, y2);
}
