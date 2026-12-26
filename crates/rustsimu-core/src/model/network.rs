//! O que a simulação sabe da rede: os nós elétricos e o ar ou o óleo de cada tubo.

use std::collections::HashMap;

use fluidos::contrato::NoFluido;

/// Grafo elétrico e topológico estático pré-calculado de uma folha de circuito.
/// Armazena todos os pontos mundiais únicos (pontas de fios, nós 4001 e pinos de componentes),
/// mapeamentos de pinos por componente e a matriz de adjacência base formada pelos condutores.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetworkGraph {
    /// Hash criptográfico/numérico dos elementos geométricos e conexões que geraram esta topologia.
    pub topology_hash: u64,
    /// Lista indexada de coordenadas globais únicas `(x, y)` dos nós elétricos.
    pub all_points: Vec<(i32, i32)>,
    /// Mapeamento reverso `(x, y) -> node_index`.
    pub pt_map: HashMap<(i32, i32), usize>,
    /// Índices dos fios: `(item_idx, node1, node2)`.
    pub wire_nodes: Vec<(usize, usize, usize)>,
    /// Mapeamento de pinos por índice de item no vetor `items`: `item_idx -> [node_a, node_b, ...]`.
    pub item_pin_nodes: HashMap<usize, Vec<usize>>,
    /// Lista de adjacência base formada exclusivamente por cabos e derivações de condutores.
    pub base_adj: Vec<Vec<usize>>,
}

impl NetworkGraph {
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.all_points.is_empty()
    }

    #[inline]
    pub fn num_nodes(&self) -> usize {
        self.all_points.len()
    }

    #[inline]
    pub fn node_at(&self, x: i32, y: i32) -> Option<usize> {
        self.pt_map.get(&(x, y)).copied()
    }
}

/// O que a simulação sabe de um tubo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LeituraTubo {
    pub oleo: bool,
    pub estado: NoFluido,
    pub kpa: u32,
    pub vacuo: bool,
    pub misturado: bool,
}
