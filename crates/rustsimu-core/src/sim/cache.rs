//! A rede da folha guardada entre passos: só se refaz quando um fio ou uma peça muda.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::sync::Arc;

use crate::model::network::NetworkGraph;
use crate::model::{SchematicItem, SimState};
use crate::sim::graph::build_network_graph;

/// Gerenciador e utilitários de cache para a rede topológica do circuito.
/// Evita a reconstrução custosa $O(N^2)$ de colinearidade (`point_on_segment`) e
/// deduplicação de pontos a cada tick (dt_ms) da simulação.
pub struct NetworkCache;

impl NetworkCache {
    /// Calcula uma assinatura hash rápida de 64 bits baseada na geometria e topologia física dos elementos.
    /// Considera quantidade de itens, identificadores, tipos, coordenadas espaciais, orientação e arquivo QET.
    pub fn compute_topology_hash(items: &[SchematicItem]) -> u64 {
        let mut hasher = DefaultHasher::new();
        items.len().hash(&mut hasher);
        for item in items {
            item.id.hash(&mut hasher);
            item.tipo.hash(&mut hasher);
            item.x1.hash(&mut hasher);
            item.y1.hash(&mut hasher);
            item.x2.hash(&mut hasher);
            item.y2.hash(&mut hasher);
            item.orientation.hash(&mut hasher);
            if let Some(ref qet) = item.qet_type {
                qet.hash(&mut hasher);
            }
            if let Some(ref sym_id) = item.symbol_id {
                sym_id.hash(&mut hasher);
            }
            if let Some(st) = item.symbol_state {
                st.hash(&mut hasher);
            }
            if let Some(link) = &item.library {
                link.hash(&mut hasher);
            }
        }
        hasher.finish()
    }

    /// Obtém o grafo topológico pré-calculado do `SimState` ou reconstrói e armazena no cache se
    /// for a primeira execução ou se a geometria do circuito tiver sofrido mutação.
    pub fn get_or_build(items: &[SchematicItem], sim: &mut SimState) -> Arc<NetworkGraph> {
        let current_hash = Self::compute_topology_hash(items);
        let is_hit = match &sim.network_cache {
            Some(cached) => cached.topology_hash == current_hash,
            None => false,
        };

        if !is_hit {
            let graph = build_network_graph(items, current_hash);
            sim.network_cache = Some(Arc::new(graph));
        }

        sim.network_cache
            .as_ref()
            .expect("network_cache must be populated")
            .clone()
    }
}

#[cfg(test)]
mod tests;
