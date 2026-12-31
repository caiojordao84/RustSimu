//! A rede elétrica da folha: que bornes e que fios se tocam.

use crate::base::tables::HashMap;

use crate::model::network::NetworkGraph;
use crate::model::SchematicItem;
use crate::symbols::{shaft_ports, symbol_of, SHAFT_LINK};

/// Verifica se um ponto `(px, py)` está exatamente sobre o segmento de cabo `(x1, y1) - (x2, y2)`.
pub fn point_on_segment(px: i32, py: i32, x1: i32, y1: i32, x2: i32, y2: i32) -> bool {
    if x1 == x2 && px == x1 {
        return py >= y1.min(y2) && py <= y1.max(y2);
    }
    if y1 == y2 && py == y1 {
        return px >= x1.min(x2) && px <= x1.max(x2);
    }
    // Caso diagonal geral (colinear e dentro da caixa delimitadora)
    let min_x = x1.min(x2);
    let max_x = x1.max(x2);
    let min_y = y1.min(y2);
    let max_y = y1.max(y2);
    if px < min_x || px > max_x || py < min_y || py > max_y {
        return false;
    }
    let cross = (px - x1) as i64 * (y2 - y1) as i64 - (py - y1) as i64 * (x2 - x1) as i64;
    cross == 0
}

/// Posição no mundo de um borne de símbolo SVG dado em unidades de folha relativas à origem.
pub(crate) fn terminal_world_point(item: &SchematicItem, lx: f32, ly: f32) -> (i32, i32) {
    let (rx, ry) = crate::model::transform_offset_f32(lx, ly, item.orientation);
    (
        (item.x1 as f32 + rx).round() as i32,
        (item.y1 as f32 + ry).round() as i32,
    )
}

/// Posições no mundo dos bornes de um elemento, ou `None` se não participa da rede.
fn item_pins(item: &SchematicItem) -> Option<Vec<(i32, i32)>> {
    if let Some(sym) = symbol_of(item) {
        return Some(sym.world_pins(item).into_iter().map(|p| p.2).collect());
    }
    let fluidsim_class = crate::symbols::pneu::classe::fluidsim_class_of(item)
        .filter(|_| !crate::symbols::pneu::classe::drawn_from_library(item));
    if let Some(classe) = fluidsim_class {
        crate::symbols::pneu::palette::ensure_svg_registrados();
        let terms = crate::symbols::pneu::classe::bornes_da_peca(item, &classe)?;
        if terms.is_empty() {
            return None;
        }
        return Some(
            terms
                .iter()
                .map(|t| {
                    let (rx, ry) = crate::model::transform_offset(t.x, t.y, item.orientation);
                    (item.x1 + rx, item.y1 + ry)
                })
                .collect(),
        );
    }

    let qet_type = item.symbol_id_or_slug()?;
    // Elementos de montagem visual não cabáveis (kind == "block" ou sem bornes) não participam da simulação.
    if let Some(el) = crate::symbols::canonical::global_dictionary().and_then(|d| d.get(qet_type)) {
        if !el.is_wireable() {
            return None;
        }
    }
    let parsed = crate::symbols::svg_symbol::get_parsed_svg(qet_type)?;
    Some(
        parsed
            .terminals()
            .into_iter()
            .map(|(lx, ly)| terminal_world_point(item, lx, ly))
            .collect(),
    )
}

/// Posições no mundo dos bornes de um elemento (vazio para cabos, nós e gráficos).
pub fn item_pin_points(item: &SchematicItem) -> Vec<(i32, i32)> {
    item_pins(item).unwrap_or_default()
}

/// Constrói o grafo topológico elétrico a partir da lista de elementos do circuito.
/// Mapeia todas as pontas de fios, junções (4001), pinos de símbolos nativos e pinos de símbolos QET.
/// Em seguida, subdivide cada condutor em todos os nós colineares interceptados (`point_on_segment`).
pub fn build_network_graph(items: &[SchematicItem], topology_hash: u64) -> NetworkGraph {
    let mut all_points: Vec<(i32, i32)> = Vec::new();
    let mut pt_map: HashMap<(i32, i32), usize> = HashMap::default();
    let mut add_unique_pt = |pt: (i32, i32)| -> usize {
        if let Some(&idx) = pt_map.get(&pt) {
            idx
        } else {
            let idx = all_points.len();
            all_points.push(pt);
            pt_map.insert(pt, idx);
            idx
        }
    };

    // 1. Registra pontas de cabos e pontos de conexão (empalmes 4001) e portas de mangueira multipolar
    let mut wire_nodes: Vec<(usize, usize, usize)> = Vec::new(); // (item_idx, n1, n2)
    for (idx, item) in items.iter().enumerate() {
        if item.is_hose_trunk() {
            // Linha tronco visual de mangueira (4002 subvariant=1) não cria curto entre condutores internos.
            continue;
        } else if item.is_hose_port() {
            add_unique_pt((item.x1, item.y1));
        } else if item.is_wire() {
            let n1 = add_unique_pt((item.x1, item.y1));
            let n2 = add_unique_pt((item.x2, item.y2));
            wire_nodes.push((idx, n1, n2));
        } else if item.is_junction() {
            add_unique_pt((item.x1, item.y1));
        }
    }

    // 2. Registra os pinos de todos os símbolos
    let mut item_pin_nodes: HashMap<usize, Vec<usize>> = HashMap::default();
    for (idx, item) in items.iter().enumerate() {
        if let Some(points) = item_pins(item) {
            let p_nodes = points.into_iter().map(&mut add_unique_pt).collect();
            item_pin_nodes.insert(idx, p_nodes);
        }
    }

    let num_nodes = all_points.len();
    let mut base_adj: Vec<Vec<usize>> = vec![Vec::new(); num_nodes];
    if num_nodes > 0 {
        // 3. Constrói adjacência estática dos cabos subdividindo cada segmento pelos pontos especiais (pinos, pontas e nós 4001)
        for &(_w_idx, n1, n2) in &wire_nodes {
            let (x1, y1) = all_points[n1];
            let (x2, y2) = all_points[n2];
            let mut on_seg: Vec<usize> = (0..num_nodes)
                .filter(|&u| {
                    let (px, py) = all_points[u];
                    point_on_segment(px, py, x1, y1, x2, y2)
                })
                .collect();
            on_seg.sort_by_key(|&u| all_points[u]);
            for pair in on_seg.windows(2) {
                let u = pair[0];
                let v = pair[1];
                if u != v {
                    base_adj[u].push(v);
                    base_adj[v].push(u);
                }
            }
        }

        // 4. Interliga referências cruzadas de fio (4013/4014) com a mesma tag na mesma folha
        let mut cross_refs: HashMap<String, Vec<usize>> = HashMap::default();
        for item in items {
            if matches!(item.tipo, 4013 | 4014) {
                let tag = item.tag.trim().to_ascii_uppercase();
                if !tag.is_empty() {
                    if let Some(&node) = pt_map.get(&(item.x1, item.y1)) {
                        cross_refs.entry(tag).or_default().push(node);
                    }
                }
            }
        }
        for nodes in cross_refs.into_values() {
            for pair in nodes.windows(2) {
                let u = pair[0];
                let v = pair[1];
                if u != v {
                    base_adj[u].push(v);
                    base_adj[v].push(u);
                }
            }
        }

        // 5. Interliga portas de entrada/saída de mangueira multipolar (4003/4004 subvariant=1) por (tag_mangueira, canal)
        let mut hose_channels: HashMap<(String, String), Vec<usize>> = HashMap::default();
        for item in items {
            if item.is_hose_port() {
                let hose_tag = item.tag.trim().to_ascii_uppercase();
                let wire_ch = item.value.trim().to_ascii_uppercase();
                if !hose_tag.is_empty() && !wire_ch.is_empty() {
                    if let Some(&node) = pt_map.get(&(item.x1, item.y1)) {
                        hose_channels
                            .entry((hose_tag, wire_ch))
                            .or_default()
                            .push(node);
                    }
                }
            }
        }
        for nodes in hose_channels.into_values() {
            for pair in nodes.windows(2) {
                let u = pair[0];
                let v = pair[1];
                if u != v {
                    base_adj[u].push(v);
                    base_adj[v].push(u);
                }
            }
        }
    }

    NetworkGraph {
        topology_hash,
        all_points,
        pt_map,
        wire_nodes,
        item_pin_nodes,
        base_adj,
        shafts: shafts(items),
    }
}

/// Os veios da folha. Os encaixes no mesmo ponto são um só veio, e uma ligação mecânica une os
/// dois dela. Um fio que passe por cima não lhes toca.
fn shafts(items: &[SchematicItem]) -> HashMap<usize, Vec<usize>> {
    let mut at: HashMap<(i32, i32), usize> = HashMap::default();
    let mut root: Vec<usize> = Vec::new();
    let mut ports: HashMap<usize, Vec<usize>> = HashMap::default();
    for (idx, item) in items.iter().enumerate() {
        let own = shaft_ports(item);
        if own.is_empty() {
            continue;
        }
        let mine = own.iter().map(|&(x, y)| {
            let (rx, ry) = crate::model::transform_offset(x, y, item.orientation);
            *at.entry((item.x1 + rx, item.y1 + ry)).or_insert_with(|| {
                root.push(root.len());
                root.len() - 1
            })
        });
        ports.insert(idx, mine.collect());
    }
    let find = |root: &[usize], mut i: usize| {
        while root[i] != i {
            i = root[i];
        }
        i
    };
    for (idx, mine) in &ports {
        if let (SHAFT_LINK, &[a, b]) = (items[*idx].tipo, mine.as_slice()) {
            let (a, b) = (find(&root, a), find(&root, b));
            // O mais baixo manda, para a ordem das peças não contar.
            root[a.max(b)] = a.min(b);
        }
    }
    for mine in ports.values_mut() {
        mine.iter_mut()
            .for_each(|shaft| *shaft = find(&root, *shaft));
    }
    ports
}

#[cfg(test)]
mod tests;
