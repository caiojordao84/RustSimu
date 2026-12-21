//! Normalização e padronização geométrica para a grade elétrica oficial do RustSimu.
//!
//! Garante que símbolos e objetos importados de arquivos `.cad` do CADe_SIMU e imagens
//! inseridas no diagrama alinhem-se ao módulo principal (`6u` = 4 mm) e à sub-grade
//! de precisão (`3u` = 2 mm) preservando a conectividade fio-pino.

use std::collections::HashMap;

use crate::model::SchematicDocument;
use crate::symbols::find_symbol_ref;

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

fn find_pin_anchor(
    px: i32,
    py: i32,
    orig_pins: &[(usize, usize, i32, i32)],
) -> Option<(usize, usize)> {
    let mut best: Option<(i32, usize, usize)> = None;
    for &(item_idx, pin_idx, wx, wy) in orig_pins {
        let dx = (px - wx).abs();
        let dy = (py - wy).abs();
        let cheb = dx.max(dy);
        if cheb <= 1 {
            let manhattan = dx + dy;
            if best.is_none_or(|(b_dist, _, _)| manhattan < b_dist) {
                best = Some((manhattan, item_idx, pin_idx));
            }
        }
    }
    best.map(|(_, item_idx, pin_idx)| (item_idx, pin_idx))
}

/// Redimensiona/alinha itens importados de `.cad` para a sub-grade padronizada (`3u`),
/// preservando integralmente a conectividade elétrica entre pontas de cabos, nós e pinos de símbolos.
pub fn normalize_imported_cad_to_grid(doc: &mut SchematicDocument) -> GridNormReport {
    let mut report = GridNormReport::default();
    if doc.items.is_empty() {
        return report;
    }

    // 1. Registrar posições originais dos pinos no mundo antes de mover qualquer símbolo.
    let mut orig_pins: Vec<(usize, usize, i32, i32)> = Vec::new();
    for (idx, item) in doc.items.iter().enumerate() {
        if let Some(sym) = find_symbol_ref(item.tipo) {
            for (pin_idx, _, (wx, wy)) in sym.world_pins(item) {
                orig_pins.push((idx, pin_idx, wx, wy));
            }
        }
    }

    type PinAnchor = (usize, usize);

    // 2. Mapear pontas de cabos e junções que estavam conectadas a pinos (tolerância Chebyshev <= 1).
    let mut wire_anchors: HashMap<usize, (Option<PinAnchor>, Option<PinAnchor>)> = HashMap::new();
    let mut junc_anchors: HashMap<usize, Option<PinAnchor>> = HashMap::new();
    for (idx, item) in doc.items.iter().enumerate() {
        if item.is_wire() {
            let a1 = find_pin_anchor(item.x1, item.y1, &orig_pins);
            let a2 = find_pin_anchor(item.x2, item.y2, &orig_pins);
            wire_anchors.insert(idx, (a1, a2));
        } else if item.is_junction() {
            let a = find_pin_anchor(item.x1, item.y1, &orig_pins);
            junc_anchors.insert(idx, a);
        }
    }

    // 3. Ajustar origem dos símbolos para a sub-grade (3u).
    for item in &mut doc.items {
        if item.is_wire() || item.is_junction() || item.is_graphic() {
            continue;
        }
        let old_x1 = item.x1;
        let old_y1 = item.y1;
        let new_x1 = snap_to_subgrid(old_x1);
        let new_y1 = snap_to_subgrid(old_y1);
        let dx = new_x1 - old_x1;
        let dy = new_y1 - old_y1;
        if dx != 0 || dy != 0 {
            item.x1 = new_x1;
            item.y1 = new_y1;
            if item.x2 == old_x1 && item.y2 == old_y1 {
                item.x2 = new_x1;
                item.y2 = new_y1;
            } else {
                item.x2 += dx;
                item.y2 += dy;
            }
            report.items_adjusted += 1;
            report.max_delta = report.max_delta.max(dx.abs()).max(dy.abs());
        }

        // G-01 / G-03: Para detectores (7500..=7600), peças retiradas (10200..=10220) e atuadores nativos
        // (10500..=10509, 10550) com envelope explícito (x2 != x1 ou y2 != y1), alinhar dimensões a 6u.
        if matches!(item.tipo, 7500..=7600 | 10200..=10220 | 10500..=10509 | 10550)
            && (item.x2 != item.x1 || item.y2 != item.y1)
        {
            let span_w = item.x2 - item.x1;
            let span_h = item.y2 - item.y1;
            let snapped_w = if span_w != 0 {
                let s = snap_to_grid(span_w.abs()).max(GRID_STEP);
                if span_w < 0 {
                    -s
                } else {
                    s
                }
            } else {
                0
            };
            let snapped_h = if span_h != 0 {
                let s = snap_to_grid(span_h.abs()).max(GRID_STEP);
                if span_h < 0 {
                    -s
                } else {
                    s
                }
            } else {
                0
            };
            let target_x2 = item.x1 + snapped_w;
            let target_y2 = item.y1 + snapped_h;
            let dw = (target_x2 - item.x2).abs();
            let dh = (target_y2 - item.y2).abs();
            if dw > 0 || dh > 0 {
                item.x2 = target_x2;
                item.y2 = target_y2;
                report.items_adjusted += 1;
                report.max_delta = report.max_delta.max(dw).max(dh);
            }
        }
    }

    // 4. Recalcular posições novas dos pinos dos símbolos já normalizados.
    let mut new_pin_map: HashMap<(usize, usize), (i32, i32)> = HashMap::new();
    for (idx, item) in doc.items.iter().enumerate() {
        if let Some(sym) = find_symbol_ref(item.tipo) {
            for (pin_idx, _, (wx, wy)) in sym.world_pins(item) {
                new_pin_map.insert((idx, pin_idx), (wx, wy));
            }
        }
    }

    // 5. Reconectar cabos/junções ancorados exatamente aos novos pinos e alinhar o restante à sub-grade.
    for (idx, item) in doc.items.iter_mut().enumerate() {
        if item.is_wire() {
            let (a1, a2) = wire_anchors.get(&idx).copied().unwrap_or((None, None));
            let old_x1 = item.x1;
            let old_y1 = item.y1;
            let old_x2 = item.x2;
            let old_y2 = item.y2;

            let (nx1, ny1) = if let Some(anchor) = a1 {
                new_pin_map
                    .get(&anchor)
                    .copied()
                    .unwrap_or_else(|| (snap_to_subgrid(old_x1), snap_to_subgrid(old_y1)))
            } else {
                (snap_to_subgrid(old_x1), snap_to_subgrid(old_y1))
            };

            let (nx2, ny2) = if let Some(anchor) = a2 {
                new_pin_map
                    .get(&anchor)
                    .copied()
                    .unwrap_or_else(|| (snap_to_subgrid(old_x2), snap_to_subgrid(old_y2)))
            } else {
                (snap_to_subgrid(old_x2), snap_to_subgrid(old_y2))
            };

            let d1x = (nx1 - old_x1).abs();
            let d1y = (ny1 - old_y1).abs();
            let d2x = (nx2 - old_x2).abs();
            let d2y = (ny2 - old_y2).abs();
            if d1x != 0 || d1y != 0 || d2x != 0 || d2y != 0 {
                item.x1 = nx1;
                item.y1 = ny1;
                item.x2 = nx2;
                item.y2 = ny2;
                report.items_adjusted += 1;
                report.max_delta = report.max_delta.max(d1x).max(d1y).max(d2x).max(d2y);
                if (a1.is_some() && (d1x != 0 || d1y != 0))
                    || (a2.is_some() && (d2x != 0 || d2y != 0))
                {
                    report.wires_reconnected += 1;
                }
            }
        } else if item.is_junction() {
            let anchor = junc_anchors.get(&idx).copied().flatten();
            let old_x1 = item.x1;
            let old_y1 = item.y1;
            let (nx1, ny1) = if let Some(anc) = anchor {
                new_pin_map
                    .get(&anc)
                    .copied()
                    .unwrap_or_else(|| (snap_to_subgrid(old_x1), snap_to_subgrid(old_y1)))
            } else {
                (snap_to_subgrid(old_x1), snap_to_subgrid(old_y1))
            };
            let dx = (nx1 - old_x1).abs();
            let dy = (ny1 - old_y1).abs();
            if dx != 0 || dy != 0 {
                item.x1 = nx1;
                item.y1 = ny1;
                item.x2 = nx1;
                item.y2 = ny1;
                report.items_adjusted += 1;
                report.max_delta = report.max_delta.max(dx).max(dy);
            }
        } else if item.is_graphic() {
            let old_x1 = item.x1;
            let old_y1 = item.y1;
            let old_x2 = item.x2;
            let old_y2 = item.y2;
            let nx1 = snap_to_subgrid(old_x1);
            let ny1 = snap_to_subgrid(old_y1);

            if item.tipo == 8 {
                // Textos (`tipo == 8`) ancoram em `(x1, y1)` e usam `(x2, y2)` como largura/altura computada da caixa.
                let dx = nx1 - old_x1;
                let dy = ny1 - old_y1;
                if dx != 0 || dy != 0 {
                    item.x1 = nx1;
                    item.y1 = ny1;
                    item.x2 += dx;
                    item.y2 += dy;
                    report.items_adjusted += 1;
                    report.max_delta = report.max_delta.max(dx.abs()).max(dy.abs());
                }
            } else {
                let mut nx2 = snap_to_subgrid(old_x2);
                let mut ny2 = snap_to_subgrid(old_y2);

                if matches!(item.tipo, 2..=5 | 9 | 10) {
                    if (nx2 - nx1).abs() < SUB_GRID_STEP {
                        nx2 = nx1 + SUB_GRID_STEP;
                    }
                    if (ny2 - ny1).abs() < SUB_GRID_STEP {
                        ny2 = ny1 + SUB_GRID_STEP;
                    }
                }

                let dx1 = (nx1 - old_x1).abs();
                let dy1 = (ny1 - old_y1).abs();
                let dx2 = (nx2 - old_x2).abs();
                let dy2 = (ny2 - old_y2).abs();
                if dx1 != 0 || dy1 != 0 || dx2 != 0 || dy2 != 0 {
                    item.x1 = nx1;
                    item.y1 = ny1;
                    item.x2 = nx2;
                    item.y2 = ny2;
                    report.items_adjusted += 1;
                    report.max_delta = report.max_delta.max(dx1).max(dy1).max(dx2).max(dy2);
                }
            }
        }
    }

    report
}
