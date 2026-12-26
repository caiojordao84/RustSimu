//! A tensão em cada nó da rede: das alimentações, pelos fios e contactos, e através do que a
//! transforma (transformadores, fontes, variadores e arrancadores).

use std::collections::{HashMap, VecDeque};

use super::{has_voltage_diff, is_ac_diff};
use crate::model::network::NetworkGraph;
use crate::model::{Potential, SchematicItem, SimState};
use crate::sim::drives::has_three_phases;
use crate::sim::rules::{is_qet_source_dc_pos, is_qet_source_ground};
use crate::symbols::canonical::{kind_of, CanonicalKind};
use Potential::{DcNeg, DcPos, L1, L2, L3, N, PE};

/// Os díodos (3016) ligados a cada nó: o nó do outro lado e se se passa do ânodo para o cátodo.
pub(super) struct Diodes(HashMap<usize, Vec<(usize, bool)>>);

impl Diodes {
    pub(super) fn of(items: &[SchematicItem], network: &NetworkGraph) -> Self {
        let mut edges: HashMap<usize, Vec<(usize, bool)>> = HashMap::new();
        for (idx, item) in items.iter().enumerate() {
            if item.tipo != 3016 {
                continue;
            }
            if let Some(&[anode, cathode, ..]) = network.item_pin_nodes.get(&idx).map(Vec::as_slice)
            {
                edges.entry(anode).or_default().push((cathode, true));
                edges.entry(cathode).or_default().push((anode, false));
            }
        }
        Self(edges)
    }

    /// Os nós a que a corrente passa a partir de `node`, com o potencial que ele tem.
    fn from(&self, node: usize, pot: Potential) -> impl Iterator<Item = usize> + '_ {
        let edges = self.0.get(&node).map_or(&[][..], Vec::as_slice);
        let passes = move |forward: bool| {
            if forward {
                matches!(pot, DcPos | L1 | L2 | L3)
            } else {
                matches!(pot, DcNeg | N)
            }
        };
        (edges.iter()).filter_map(move |&(to, forward)| passes(forward).then_some(to))
    }
}

/// O potencial de cada nó, e os nós de onde ainda falta passá-lo aos vizinhos.
pub(in crate::sim) struct Supply {
    pub(in crate::sim) potentials: Vec<Potential>,
    queue: VecDeque<usize>,
}

impl Supply {
    pub(super) fn new(nodes: usize) -> Self {
        Self {
            potentials: vec![Potential::None; nodes],
            queue: VecDeque::new(),
        }
    }

    pub(super) fn is_settled(&self) -> bool {
        self.queue.is_empty()
    }

    /// Põe um potencial num nó. Dois diferentes no mesmo nó são um curto-circuito; a terra não conta.
    pub(in crate::sim) fn inject(&mut self, node: usize, pot: Potential) {
        let there = self.potentials[node];
        if there == Potential::None {
            self.potentials[node] = pot;
            self.queue.push_back(node);
        } else if there != pot
            && there != Potential::ShortCircuit
            && pot != Potential::PE
            && there != Potential::PE
        {
            self.potentials[node] = Potential::ShortCircuit;
            self.queue.push_back(node);
        }
    }

    /// Põe um potencial em cada borne, pela ordem.
    fn feed(&mut self, pins: &[usize], pots: &[Potential]) {
        for (&node, &pot) in pins.iter().zip(pots) {
            self.inject(node, pot);
        }
    }

    /// Passa os potenciais pelos fios, pelos contactos fechados e pelos díodos.
    pub(super) fn spread(&mut self, adj: &[Vec<usize>], diodes: &Diodes) {
        while let Some(node) = self.queue.pop_front() {
            let pot = self.potentials[node];
            for &next in &adj[node] {
                self.inject(next, pot);
            }
            for next in diodes.from(node, pot) {
                self.inject(next, pot);
            }
        }
    }

    /// As alimentações, as baterias e as peças de fora que fazem de alimentação.
    pub(super) fn feed_sources(
        &mut self,
        items: &[SchematicItem],
        sim: &SimState,
        network: &NetworkGraph,
    ) {
        for (idx, item) in items.iter().enumerate() {
            let Some(p) = network.item_pin_nodes.get(&idx) else {
                continue;
            };
            let pots: &[Potential] = match item.tipo {
                3000 => &[L1],
                3001 => &[N],
                3002 | 3015 => &[PE],
                3003 => &[L1, N],
                3004 => &[L1, L2, L3],
                3005 => &[L1, L2, L3, PE],
                3006 => &[L1, L2, L3, N],
                3007 => &[L1, L2, L3, N, PE],
                3008 => &[DcPos],
                3009 => &[DcNeg],
                3010 | 3019 => &[DcPos, DcNeg],
                3011 => &[L1, N, PE],
                _ => &[],
            };
            if !pots.is_empty() && p.len() >= pots.len() {
                self.feed(p, pots);
            } else {
                self.feed_foreign_source(item, sim, p);
            }
        }
    }

    /// Uma peça de fora que é uma alimentação, pelo que o nome dela diz.
    fn feed_foreign_source(&mut self, item: &SchematicItem, sim: &SimState, p: &[usize]) {
        let Some(slug) = item.symbol_id_or_slug() else {
            return;
        };
        let kind = kind_of(slug);
        if kind == Some(CanonicalKind::Source) || (kind.is_none() && is_qet_source_dc_pos(slug)) {
            let pots: &[Potential] = if p.len() >= 2 {
                &[DcNeg, DcPos]
            } else {
                &[DcPos]
            };
            return self.feed(p, pots);
        }
        if kind.is_some() {
            return;
        }
        // Símbolos antigos, que o catálogo não conhece: pelo nome e, nas setas, pelo sítio.
        let name = slug.to_ascii_lowercase();
        let low = item.y1 >= 600;
        let pot = if is_qet_source_ground(slug) {
            DcNeg
        } else if name.contains("coming_arrow") {
            if low {
                DcNeg
            } else {
                DcPos
            }
        } else if (name.contains("going_arrow") && low)
            || (name.contains("horn_switch") && sim.get(item.id).manual_latched)
        {
            DcNeg
        } else {
            return;
        };
        for &node in p {
            self.inject(node, pot);
        }
    }

    /// Os conectores que continuam noutra folha trazem o potencial de lá.
    pub(super) fn feed_from_other_sheets(
        &mut self,
        items: &[SchematicItem],
        network: &NetworkGraph,
        potentials: &HashMap<String, Potential>,
    ) {
        for item in items {
            if !matches!(item.tipo, 4013 | 4014) {
                continue;
            }
            let tag = item.tag.trim().to_ascii_uppercase();
            let pot = (potentials.get(&tag).copied())
                .filter(|pot| !tag.is_empty() && *pot != Potential::None);
            if let Some((pot, node)) = pot.zip(network.node_at(item.x1, item.y1)) {
                self.inject(node, pot);
            }
        }
    }

    /// Há tensão alternada entre dois nós.
    fn has_ac(&self, a: usize, b: usize) -> bool {
        is_ac_diff(self.potentials[a], self.potentials[b])
    }

    /// Os potenciais dos três primeiros bornes.
    fn first_three(&self, p: &[usize]) -> [Potential; 3] {
        [0, 1, 2].map(|i| self.potentials[p[i]])
    }

    fn has_three_phases(&self, p: &[usize]) -> bool {
        let [a, b, c] = self.first_three(p);
        has_three_phases(a, b, c)
    }

    /// O que transforma a tensão: dá na saída o que a entrada permite.
    pub(super) fn feed_converters(
        &mut self,
        items: &[SchematicItem],
        sim: &SimState,
        network: &NetworkGraph,
        adj: &[Vec<usize>],
    ) {
        for (idx, item) in items.iter().enumerate() {
            let Some(p) = network.item_pin_nodes.get(&idx) else {
                continue;
            };
            match item.tipo {
                // Transformadores, retificador e fontes.
                3012 if p.len() >= 4 && self.has_ac(p[0], p[1]) => self.feed(&p[2..], &[L1, N]),
                3013 if p.len() >= 4 && self.has_ac(p[0], p[1]) => {
                    self.feed(&p[2..], &[DcPos, DcNeg]);
                }
                3014 if p.len() >= 5 && self.has_ac(p[0], p[1]) => {
                    self.feed(&p[3..], &[DcPos, DcNeg]);
                }
                3017 if p.len() >= 6 && self.has_three_phases(p) => {
                    self.feed(&p[3..], &self.first_three(p));
                }
                3018 if p.len() >= 6 && self.has_three_phases(p) => {
                    self.feed(&p[4..], &[DcPos, DcNeg]);
                }
                // Autotransformador: só com a estrela K-L-M fechada.
                1052 if p.len() >= 9 && self.has_three_phases(p) => {
                    let star = reached_from(adj, p[6]);
                    if star[p[7]] && star[p[8]] {
                        self.feed(&p[3..], &self.first_three(p));
                    }
                }
                1053..=1067 => self.feed_from_drive(item, sim, p),
                _ => {}
            }
        }
    }

    /// Arrancador suave, variadores e controladores de motor de passo.
    fn feed_from_drive(&mut self, item: &SchematicItem, sim: &SimState, p: &[usize]) {
        let st = sim.get(item.id);
        match item.tipo {
            1053 if p.len() >= 6 && self.has_three_phases(p) && st.drive_level_tenths > 0 => {
                self.feed(&p[3..], &self.first_three(p));
            }
            1054 | 1055 if p.len() >= 6 => {
                let powered = if item.tipo == 1054 {
                    self.has_ac(p[0], p[1])
                } else {
                    self.has_three_phases(p)
                };
                if powered && st.drive_level_tenths > 0 && st.motor_dir != 0 {
                    let forward = st.motor_dir > 0;
                    let phases = if forward { [L1, L2, L3] } else { [L1, L3, L2] };
                    self.feed(&p[3..], &phases);
                }
            }
            // Corrente contínua: o campo tem tensão sempre, a armadura só com a velocidade pedida.
            1057..=1060 if p.len() >= 6 => {
                let three_phase = matches!(item.tipo, 1059 | 1060);
                let powered = if three_phase {
                    self.has_three_phases(p)
                } else {
                    self.has_ac(p[0], p[1])
                };
                let out = &p[if three_phase { 3 } else { 2 }..];
                if powered && out.len() >= 4 {
                    self.feed(&out[2..], &[DcPos, DcNeg]);
                    match st.drive_level_tenths {
                        1.. => self.feed(out, &[DcPos, DcNeg]),
                        0 => {}
                        _ => self.feed(out, &[DcNeg, DcPos]),
                    }
                }
            }
            1065..=1067
                if p.len() >= 8
                    && has_voltage_diff(self.potentials[p[0]], self.potentials[p[1]]) =>
            {
                let phase = (st.stepper_phase % 4) as usize;
                if item.tipo == 1065 {
                    self.inject(p[4 + phase], DcPos);
                } else {
                    // Uma bobina de cada vez, primeiro num sentido e depois no outro.
                    let coil = &p[4 + 2 * (phase % 2)..];
                    let forward = phase < 2;
                    self.feed(
                        coil,
                        if forward {
                            &[DcPos, DcNeg]
                        } else {
                            &[DcNeg, DcPos]
                        },
                    );
                }
            }
            _ => {}
        }
    }
}

/// Os nós a que se chega a partir de um, pelos fios e contactos fechados.
fn reached_from(adj: &[Vec<usize>], start: usize) -> Vec<bool> {
    let mut seen = vec![false; adj.len()];
    seen[start] = true;
    let mut queue = VecDeque::from([start]);
    while let Some(node) = queue.pop_front() {
        for &next in &adj[node] {
            if !seen[next] {
                seen[next] = true;
                queue.push_back(next);
            }
        }
    }
    seen
}
