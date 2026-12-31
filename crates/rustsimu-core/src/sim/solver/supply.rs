//! A tensão em cada nó da rede: das alimentações, pelos fios e contactos, e através do que a
//! transforma (transformadores, fontes, variadores e arrancadores).

use crate::base::tables::HashMap;
use std::collections::VecDeque;

use super::grid::{
    meters, Done, Drain, Network, Pair, Points, Rail, Ramp, Reference, Swing, Trees,
};
use super::sources::Signal;
use super::{has_voltage_diff, is_ac_diff, mains, sensors, sources};
use crate::model::network::{ElectricReading, Level, NetworkGraph};
use crate::model::{Potential, SchematicItem, SimState};
use crate::sim::drives::has_three_phases;
use crate::sim::rules::{is_qet_source_dc_pos, is_qet_source_ground};
use crate::symbols::canonical::{kind_of, CanonicalKind};
use crate::symbols::params;
use crate::symbols::params::semiconductors::{DIODE_KIND, OPEN, SHORTED, TVS_BOTH};
use Potential::{DcNeg, DcPos, L1, L2, L3, N};

/// Os díodos (3016) ligados a cada nó: o nó do outro lado e se se passa do ânodo para o cátodo.
pub(super) struct Diodes(HashMap<usize, Vec<(usize, bool)>>);

impl Diodes {
    pub(super) fn of(items: &[SchematicItem], network: &NetworkGraph) -> Self {
        let mut edges: HashMap<usize, Vec<(usize, bool)>> = HashMap::default();
        for (idx, item) in items.iter().enumerate() {
            let one_way = params::choice(item, DIODE_KIND) != Some(TVS_BOTH);
            let works = !params::has_fault(item, OPEN) && !params::has_fault(item, SHORTED);
            if item.tipo != 3016 || !one_way || !works {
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

/// Com menos do que isto à entrada, um conversor CC/CC não arranca (V).
pub(super) const LEAST_INPUT_VOLTS: f64 = 1.0;
/// Voltas ao fim das quais o consumo dos conversores se dá por assente.
/// A tensão que um variador de contínua dá ao campo de um motor (V).
const DRIVE_FIELD_VOLTS: f64 = 220.0;

const MOST_DRAIN_TURNS: usize = 20;

/// O potencial de cada nó, e os nós de onde ainda falta passá-lo aos vizinhos.
pub(in crate::sim) struct Supply {
    pub(in crate::sim) potentials: Vec<Potential>,
    queue: VecDeque<usize>,
    /// Os nós que só receberam a cor pela conta: uma fonte que lá chegue manda.
    soft: Vec<bool>,
    /// Os nós a que a tensão chegou por um díodo.
    rectified: Vec<bool>,
    rails: Vec<Rail>,
    pairs: Vec<Pair>,
    /// Saídas ligadas à alimentação da própria peça, como as dos detetores.
    links: Vec<(usize, usize)>,
    /// Fontes com ajustes, com a cor que dão.
    marks: Vec<(usize, Potential)>,
    /// Chegou uma fonte de dois bornes: as tensões voltam ao princípio.
    stale: bool,
    /// A peça que está a alimentar.
    item: i32,
}

/// O gerador compacto dá a saída contra 0 V: a referência só se liga quando é outra.
const COMPACT_GENERATOR: i32 = 3036;

/// Se neste nó só está um borne, sem fio nem outra peça encostada.
fn is_loose(network: &NetworkGraph, node: usize) -> bool {
    let mut pins = network.item_pin_nodes.values().flatten();
    network.base_adj[node].is_empty() && pins.by_ref().filter(|n| **n == node).nth(1).is_none()
}

/// Se alguma peça desta folha dá uma tensão em relação ao zero.
pub fn has_zero(items: &[SchematicItem]) -> bool {
    let network = crate::sim::graph::build_network_graph(items, 0);
    let mut supply = Supply::new(network.num_nodes());
    supply.feed_sources(items, &SimState::default(), &network);
    !supply.rails.is_empty()
}

impl Supply {
    pub(super) fn new(nodes: usize) -> Self {
        Self {
            potentials: vec![Potential::None; nodes],
            queue: VecDeque::new(),
            soft: vec![false; nodes],
            rectified: vec![false; nodes],
            rails: Vec::new(),
            pairs: Vec::new(),
            links: Vec::new(),
            marks: Vec::new(),
            stale: true,
            item: 0,
        }
    }

    pub(super) fn is_settled(&self) -> bool {
        self.queue.is_empty() && !self.stale
    }

    /// Põe um potencial num nó. Dois diferentes no mesmo nó são um curto-circuito; a terra não conta.
    fn mark(&mut self, node: usize, pot: Potential) {
        let there = self.potentials[node];
        if there == Potential::None || self.soft[node] {
            self.soft[node] = false;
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

    /// Uma alimentação sem ajustes, com a tensão nominal.
    pub(super) fn inject(&mut self, node: usize, pot: Potential) {
        if self.marks.contains(&(node, pot)) {
            return;
        }
        self.marks.push((node, pot));
        self.rails.extend(Rail::nominal(node, pot, self.item));
        self.mark(node, pot);
    }

    /// Se nenhuma alimentação deu a cor a este nó.
    pub(super) fn is_uncoloured(&self, node: usize) -> bool {
        self.potentials[node] == Potential::None || self.soft[node]
    }

    /// Só a cor de um fio, cuja tensão vem da conta.
    pub(super) fn tint(&mut self, node: usize, pot: Potential) {
        if !self.marks.contains(&(node, pot)) {
            self.marks.push((node, pot));
            self.mark(node, pot);
        }
    }

    /// As cores de um secundário. A ponta que já tem uma linha, como a que se liga ao neutro ou à
    /// terra, fica com ela, e a outra com a contrária. Unidas por um fio, são uma só.
    fn tint_secondary(&mut self, first: usize, second: usize, shorted: bool) {
        let there =
            |n: usize| Some(self.potentials[n]).filter(|&p| p != Potential::None && !self.soft[n]);
        let against = |pot| match pot {
            N | Potential::PE | DcNeg => L1,
            _ => N,
        };
        match (there(first), there(second)) {
            (None, None) if shorted => self.tint(first, L1),
            (None, None) => {
                self.tint(first, L1);
                self.tint(second, N);
            }
            (None, Some(pot)) => self.tint(first, against(pot)),
            (Some(pot), None) => self.tint(second, against(pot)),
            _ => {}
        }
    }

    /// Uma alimentação com a tensão que os ajustes dizem.
    pub(super) fn set_rail(&mut self, node: usize, pot: Potential, level: Level, hz: Option<f64>) {
        let item = self.item;
        self.rails.push(Rail {
            node,
            level,
            hz,
            item,
        });
        self.marks.push((node, pot));
        self.mark(node, pot);
    }

    /// Liga a saída de uma peça a um dos bornes por onde ela é alimentada.
    pub(in crate::sim) fn link(&mut self, out: usize, from: usize) {
        if !self.links.contains(&(out, from)) {
            self.links.push((out, from));
            self.stale |= !self.pairs.is_empty();
        }
        self.mark(out, self.potentials[from]);
    }

    /// Uma fonte entre dois nós. Repetida, não muda nada.
    fn pair(&mut self, plus: usize, minus: usize, volts: f64) {
        self.pair_of(plus, minus, Level::dc(volts), Swing::None);
    }

    /// A saída em tensão de um sensor.
    pub(super) fn output(&mut self, item: i32, (out, zero): (usize, usize), ramp: Ramp) {
        self.item = item;
        let swing = match ramp.from == ramp.to {
            true => Swing::None,
            false => Swing::Sensor(ramp),
        };
        self.pair_of(out, zero, Level::dc(ramp.to), swing);
    }

    /// A saída em tensão de um cartão. Muda-se se as entradas dele mudaram nesta volta.
    pub(super) fn set_output(&mut self, item: i32, ends: (usize, usize), ramp: Ramp) {
        let before = self.pairs.iter().position(|pair| pair.item == item);
        if let Some(at) = before {
            let same = match self.pairs[at].swing {
                Swing::Sensor(old) => (old.from, old.to) == (ramp.from, ramp.to),
                _ => ramp.from == ramp.to && self.pairs[at].level.dc == ramp.to,
            };
            if same {
                return;
            }
            self.pairs.remove(at);
        }
        self.output(item, ends, ramp);
    }

    /// A tensão contínua entre dois nós (V): a da conta ou, onde ela não chega, a nominal.
    pub(super) fn direct(&self, grid: &Network, plus: usize, minus: usize) -> f64 {
        let nominal = || match (self.potentials[plus], self.potentials[minus]) {
            (DcPos, DcNeg) => f64::from(super::nominal_volts(DcPos, DcNeg)),
            _ => 0.0,
        };
        grid.between(plus, minus)
            .map_or_else(nominal, |volts| volts.dc)
    }

    /// Uma peça começou a trabalhar: é precisa outra volta.
    pub(super) fn again(&mut self) {
        self.stale = true;
    }

    fn pair_of(&mut self, plus: usize, minus: usize, level: Level, swing: Swing) {
        let item = self.item;
        if self.pairs.iter().all(|p| p.item != item) {
            self.pairs.push(Pair {
                plus,
                minus,
                level,
                swing,
                item,
            });
            self.stale = true;
        }
    }

    /// Põe um potencial em cada borne, pela ordem.
    fn feed(&mut self, pins: &[usize], pots: &[Potential]) {
        for (&node, &pot) in pins.iter().zip(pots) {
            self.inject(node, pot);
        }
    }

    /// Recomeça das fontes, com a cor que as de dois bornes têm depois de ligadas umas às outras.
    pub(super) fn restart(&mut self, adj: &[Vec<usize>]) {
        if !std::mem::take(&mut self.stale) {
            return;
        }
        if self.pairs.is_empty() && self.rails.is_empty() {
            return;
        }
        let points = Points::new(adj, &self.links);
        let trees = Trees::new(&points, &self.rails, &self.pairs);
        self.queue.clear();
        self.potentials.fill(Potential::None);
        self.soft.fill(false);
        self.rectified.fill(false);
        let ends: Vec<usize> = (self.pairs.iter())
            .filter(|p| p.level.shown() != 0.0)
            .flat_map(|p| [p.plus, p.minus])
            .collect();
        for node in ends {
            let point = points.at(node);
            // Uma bateria ligada a uma fase ou ao neutro: o fio já tem a cor deles.
            let pot = match trees.known[point] {
                _ if trees.short[point] => Potential::ShortCircuit,
                Some(k) if k.reference == Reference::Ac => continue,
                Some(k) if k.level.dc > 1e-9 || k.level.is_ac() => DcPos,
                _ => DcNeg,
            };
            if self.potentials[node] != pot {
                self.mark(node, pot);
            }
        }
        for rail in &self.rails {
            if trees.short[points.at(rail.node)] {
                self.potentials[rail.node] = Potential::ShortCircuit;
                self.queue.push_back(rail.node);
            }
        }
        for (node, pot) in self.marks.clone() {
            // O zero de uma alimentação levantado por uma bateria não existe: é um curto, já visto.
            if self.potentials[node] != Potential::ShortCircuit {
                self.mark(node, pot);
            }
        }
    }

    /// Faz a conta da rede e dá a cor aos fios que só ela conhece.
    pub(super) fn solve(
        &mut self,
        items: &[SchematicItem],
        sim: &SimState,
        network: &NetworkGraph,
        adj: &[Vec<usize>],
        done: &Done,
    ) -> Network {
        let mut drains: Vec<Drain> = Vec::new();
        // O que um conversor consome depende do que entrega, e a queda na linha muda com isso.
        let mut turns = 0..MOST_DRAIN_TURNS;
        let grid = loop {
            let grid = self.network(items, sim, network, (adj, &drains), done);
            let mut next = mains::drains(items, &self.pairs, network, &grid);
            next.extend(sensors::drains(items, &self.pairs, network, &grid));
            let same = next.len() == drains.len()
                && (next.iter().zip(&drains))
                    .all(|(a, b)| (a.siemens - b.siemens).abs() <= 1e-9 * a.siemens);
            if same || turns.next().is_none() {
                break grid;
            }
            drains = next;
        };
        grid.colour(&mut self.potentials, &mut self.soft);
        grid
    }

    /// A tensão que cada aparelho de ensaio encontraria entre as pontas se nenhum desse corrente, e
    /// sem contar com a energia guardada: a do condensador que se mede foi ele que lá a pôs.
    pub(super) fn untested(
        &self,
        items: &[SchematicItem],
        sim: &SimState,
        network: &NetworkGraph,
        adj: &[Vec<usize>],
    ) -> HashMap<i32, f64> {
        let testers: Vec<_> = (items.iter().enumerate())
            .filter(|(_, item)| meters::is_tester(item))
            .collect();
        if testers.is_empty() {
            return HashMap::default();
        }
        let mut quiet = SimState {
            items: sim.items.clone(),
            ..SimState::default()
        };
        (quiet.energy.seconds, quiet.energy.step) = (sim.energy.seconds, sim.energy.step);
        let stores = sim.energy.start.keys().chain(sim.electric.stored.keys());
        quiet.energy.start = stores.map(|&key| (key, 0.0)).collect();
        let grid = self.network(items, &quiet, network, (adj, &[]), &Done::default());
        let volts = |(idx, item): (usize, &SchematicItem)| {
            let pins = network.item_pin_nodes.get(&idx)?;
            let (a, b) = meters::test_ends(item);
            let volts = grid.between(*pins.get(a)?, *pins.get(b)?)?;
            Some((item.id, volts.shown()))
        };
        testers.into_iter().filter_map(volts).collect()
    }

    fn network(
        &self,
        items: &[SchematicItem],
        sim: &SimState,
        network: &NetworkGraph,
        (adj, drains): (&[Vec<usize>], &[Drain]),
        done: &Done,
    ) -> Network {
        let points = Points::new(adj, &self.links);
        let fed = (&self.rails[..], &self.pairs[..], drains);
        Network::new(items, (sim, done), network, points, fed, &self.potentials)
    }

    /// As leituras para guardar.
    pub(super) fn reading(&self, grid: Network) -> ElectricReading {
        grid.into_reading(&self.pairs)
    }

    /// Passa os potenciais pelos fios, pelos contactos fechados e pelos díodos.
    pub(super) fn spread(&mut self, adj: &[Vec<usize>], diodes: &Diodes) {
        while let Some(node) = self.queue.pop_front() {
            let pot = self.potentials[node];
            let rectified = self.rectified[node];
            for &next in &adj[node] {
                self.pass(next, pot, rectified);
            }
            for next in diodes.from(node, pot) {
                self.pass(next, pot, true);
            }
        }
    }

    /// Leva um potencial a um nó vizinho. Várias fases que chegam por díodos ao mesmo ponto são um
    /// retificador, e não um curto-circuito.
    fn pass(&mut self, node: usize, pot: Potential, rectified: bool) {
        let phase = |p: Potential| matches!(p, L1 | L2 | L3);
        let there = self.potentials[node];
        if rectified && self.rectified[node] && phase(there) && phase(pot) {
            return;
        }
        if there == Potential::None || self.soft[node] {
            self.rectified[node] = rectified;
        }
        self.mark(node, pot);
    }

    /// As alimentações, as baterias e as peças de fora que fazem de alimentação.
    pub(super) fn feed_sources(
        &mut self,
        items: &[SchematicItem],
        sim: &SimState,
        network: &NetworkGraph,
    ) {
        self.feed_sources_except(items, sim, network, |_| false);
    }

    /// Uma fonte medida como ramo já impõe a sua tensão entre os dois bornes.
    pub(super) fn feed_sources_except(
        &mut self,
        items: &[SchematicItem],
        sim: &SimState,
        network: &NetworkGraph,
        exclude: impl Fn(i32) -> bool,
    ) {
        for (idx, item) in items.iter().enumerate() {
            if exclude(item.id) {
                continue;
            }
            let Some(p) = network.item_pin_nodes.get(&idx) else {
                continue;
            };
            self.item = item.id;
            if self.feed_adjustable(item, sim, p) {
                if item.tipo == COMPACT_GENERATOR && is_loose(network, p[1]) {
                    self.set_rail(p[1], DcNeg, Level::dc(0.0), None);
                }
                continue;
            }
            if self.feed_mains(item, p) {
                continue;
            }
            let pots = mains::conductors(item.tipo);
            if !pots.is_empty() && p.len() >= pots.len() {
                self.feed(p, pots);
            } else {
                self.feed_foreign_source(item, sim, p);
            }
        }
    }

    /// As fontes com ajustes e a bateria. Diz se a peça é uma delas.
    fn feed_adjustable(&mut self, item: &SchematicItem, sim: &SimState, p: &[usize]) -> bool {
        use crate::symbols::params::{has_fault, number};
        let state = sim.get(item.id);
        let read = |key| number(item, key).unwrap_or_default();
        let dc = |s: &mut Self, volts: f64| {
            let pot = if volts > 0.0 { DcPos } else { DcNeg };
            s.set_rail(p[0], pot, Level::dc(volts), None);
        };
        let phase = |s: &mut Self, pin: usize, pot: Potential, degrees: f64| {
            let (rms, hz) = (read("rms"), read("hz"));
            if rms > 0.0 {
                s.set_rail(p[pin], pot, Level::ac(rms, degrees), Some(hz));
            }
        };
        match item.tipo {
            3019 | 3021 => self.pair(p[0], p[1], sources::voltage(item)),
            3022 | 3033 | 3034 => dc(self, sources::voltage(item)),
            3023 if sources::connected(item) => dc(self, sources::voltage(item)),
            3024 => dc(self, 0.0),
            3025 => {
                for (pin, pot, degrees) in [(0, L1, 0.0), (1, L2, 120.0), (2, L3, 240.0)] {
                    phase(self, pin, pot, degrees);
                }
            }
            3027 => phase(self, 0, L1, read("phase")),
            3028 => phase(self, 0, L2, read("phase")),
            3029 => phase(self, 0, L3, read("phase")),
            3030 if state.active && has_fault(item, "grounded") => dc(self, 0.0),
            3032 | 3035 | 3036 => {
                let seconds = state.timer_elapsed_ms as f64 / 1000.0;
                let signal = Signal::of(item);
                match signal.fast() {
                    Some(level) => self.pair_of(p[0], p[1], level, Swing::Fast(signal)),
                    None => {
                        let level = Level::dc(signal.at(seconds));
                        self.pair_of(p[0], p[1], level, Swing::Slow(signal, seconds));
                    }
                }
            }
            3026 | 3030 | 3031 | 3037 | 3023 => {}
            _ => return false,
        }
        true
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
        volts: &HashMap<String, Level>,
    ) {
        for item in items {
            if !matches!(item.tipo, 4013 | 4014) {
                continue;
            }
            let tag = item.tag.trim().to_ascii_uppercase();
            let pot = (potentials.get(&tag).copied())
                .filter(|pot| !tag.is_empty() && *pot != Potential::None);
            let Some((pot, node)) = pot.zip(network.node_at(item.x1, item.y1)) else {
                continue;
            };
            self.item = item.id;
            match volts.get(&tag) {
                Some(&level) if matches!(pot, DcPos | DcNeg) => {
                    self.set_rail(node, pot, level, None);
                }
                _ => self.inject(node, pot),
            }
        }
    }

    /// Há tensão alternada entre dois nós.
    fn has_ac(&self, a: usize, b: usize) -> bool {
        is_ac_diff(self.potentials[a], self.potentials[b])
    }

    /// Há contínua entre dois nós, com o positivo no primeiro, mesmo com ondulação.
    fn has_direct(&self, grid: &Network, a: usize, b: usize) -> bool {
        match grid.between(a, b) {
            Some(volts) => volts.dc >= LEAST_INPUT_VOLTS && volts.dc > volts.alternating(),
            None => self.potentials[a] == DcPos && self.potentials[b] == DcNeg,
        }
    }

    /// Os potenciais dos três primeiros bornes.
    pub(super) fn first_three(&self, p: &[usize]) -> [Potential; 3] {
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
        grid: &Network,
    ) {
        for (idx, item) in items.iter().enumerate() {
            let Some(p) = network.item_pin_nodes.get(&idx) else {
                continue;
            };
            self.item = item.id;
            match item.tipo {
                3031 if p.len() >= 4 && self.has_direct(grid, p[0], p[1]) => {
                    self.pair(p[2], p[3], sources::voltage(item));
                }
                // Transformadores, retificador e fontes.
                // A tensão do secundário vem da conta; aqui só se dá a cor aos fios.
                3012 if p.len() >= 4 && self.has_ac(p[0], p[1]) => {
                    let points = Points::new(adj, &self.links);
                    let shorted = points.at(p[2]) == points.at(p[3]);
                    self.tint_secondary(p[2], p[3], shorted);
                }
                3013 if p.len() >= 4 => {
                    self.tint_bridge(p, &Points::new(adj, &self.links), grid);
                }
                3014 if p.len() >= 5
                    && self.has_ac(p[0], p[1])
                    && mains::ac_ready(
                        items,
                        item,
                        sim,
                        network,
                        (adj, grid),
                        &self.potentials,
                    ) =>
                {
                    self.pair(p[3], p[4], sources::voltage(item));
                }
                3017 if p.len() >= 6 && self.has_three_phases(p) => {
                    self.tint_three(p, &Points::new(adj, &self.links));
                }
                3018 if p.len() >= 6
                    && self.has_three_phases(p)
                    && mains::ac_ready(
                        items,
                        item,
                        sim,
                        network,
                        (adj, grid),
                        &self.potentials,
                    ) =>
                {
                    self.pair(p[4], p[5], sources::voltage(item));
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

    /// Dois bornes com esta tensão contínua entre eles, negativa ao contrário. A zero, nada.
    fn feed_direct(&mut self, out: &[usize], volts: f64) {
        let (plus, minus) = if volts < 0.0 {
            (out[1], out[0])
        } else {
            (out[0], out[1])
        };
        for (node, pot, level) in [(plus, DcPos, volts.abs()), (minus, DcNeg, 0.0)] {
            if volts != 0.0 && !self.marks.contains(&(node, pot)) {
                self.set_rail(node, pot, Level::dc(level), None);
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
                    self.feed_direct(&out[2..], DRIVE_FIELD_VOLTS);
                    self.feed_direct(out, f64::from(st.drive_level_tenths) / 10.0);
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
pub(super) fn reached_from(adj: &[Vec<usize>], start: usize) -> Vec<bool> {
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
