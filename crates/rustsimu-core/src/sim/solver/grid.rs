//! As tensões e as correntes da folha, pelas propriedades das peças.
//!
//! Os nós ligados por fios e contactos fechados são um só ponto. As fontes ligadas entre si dão a
//! tensão umas das outras ([`Trees`]); as resistências e as cargas dão a dos pontos que sobram
//! ([`solve`]).

mod block;
mod chips;
pub(super) mod controls;
pub(in crate::sim) mod machines;
mod parts;
mod rig;
mod solve;
mod timed;

use std::collections::VecDeque;

pub(super) use chips::is_chip;
pub(in crate::sim) use parts::meters;
pub(super) use parts::{is_resistive, lamps, resistive_pairs};
pub(super) use solve::{Drain, Network};
pub(super) use timed::Done;
/// Onde fica guardado quantos graus um termístor está acima do ambiente.
pub(in crate::sim) const HEAT_PART: u8 = timed::bias_part(0, 4);

use super::sources::Signal;
use crate::model::network::Level;
use crate::model::Potential;

/// Diferença abaixo da qual duas tensões são a mesma (V).
const SAME: f64 = 1e-6;
/// As alimentações sem ajustes: 24 V em contínua, 230 V por fase a 50 Hz.
const DC_VOLTS: f64 = 24.0;
pub(super) const PHASE_VOLTS: f64 = 230.0;
pub(super) const HERTZ: f64 = 50.0;

/// Uma tensão imposta a um nó, em relação à referência da folha.
#[derive(Debug, Clone, Copy)]
pub(super) struct Rail {
    pub node: usize,
    pub level: Level,
    /// A frequência. Vazia em contínua, que tem outra referência.
    pub hz: Option<f64>,
    pub item: i32,
}

impl Rail {
    /// A tensão nominal de uma alimentação sem ajustes. A terra de proteção não fixa o zero.
    pub fn nominal(node: usize, pot: Potential, item: i32) -> Option<Self> {
        let (level, hz) = match pot {
            Potential::DcPos => (Level::dc(DC_VOLTS), None),
            Potential::DcNeg => (Level::default(), None),
            Potential::N => (Level::default(), Some(HERTZ)),
            Potential::L1 => (Level::ac(PHASE_VOLTS, 0.0), Some(HERTZ)),
            Potential::L2 => (Level::ac(PHASE_VOLTS, 120.0), Some(HERTZ)),
            Potential::L3 => (Level::ac(PHASE_VOLTS, 240.0), Some(HERTZ)),
            Potential::PE | Potential::None | Potential::ShortCircuit => return None,
        };
        Some(Self {
            node,
            level,
            hz,
            item,
        })
    }
}

/// Uma fonte entre dois nós, sem referência própria: uma bateria.
#[derive(Debug, Clone, Copy)]
pub(super) struct Pair {
    pub plus: usize,
    pub minus: usize,
    pub level: Level,
    pub swing: Swing,
    pub item: i32,
}

/// Como a tensão de uma fonte varia.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Swing {
    None,
    /// Um gerador rápido: o `level` da fonte tem a média e o valor eficaz da onda.
    Fast(Signal),
    /// Um gerador lento: o `level` é o valor neste instante dele (s).
    Slow(Signal, f64),
    /// A saída de um sensor, quando há peças de controlo que a leem.
    Sensor(Ramp),
}

/// O que um sensor mede chega de passo em passo. Uma derivada não pode ver esse degrau: a saída vai a
/// direito do valor do fim do passo anterior ao deste.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Ramp {
    pub from: f64,
    pub to: f64,
}

impl Ramp {
    /// O valor `before` segundos antes do fim (negativo) de um passo de `step` segundos.
    pub fn at(self, before: f64, step: f64) -> f64 {
        match step > 0.0 {
            true => self.to + (self.to - self.from) * (before / step).clamp(-1.0, 0.0),
            false => self.to,
        }
    }
}

impl Pair {
    pub fn signal(&self) -> Option<Signal> {
        match self.swing {
            Swing::Fast(signal) => Some(signal),
            _ => None,
        }
    }
}

/// O representante do conjunto a que `i` pertence.
fn find(root: &mut [usize], mut i: usize) -> usize {
    while root[i] != i {
        root[i] = root[root[i]];
        i = root[i];
    }
    i
}

/// A que ponto pertence cada nó.
pub(super) struct Points {
    of: Vec<usize>,
    count: usize,
}

impl Points {
    pub fn new(adj: &[Vec<usize>], links: &[(usize, usize)]) -> Self {
        let mut extra: Vec<Vec<usize>> = Vec::new();
        if !links.is_empty() {
            extra.resize(adj.len(), Vec::new());
            for &(a, b) in links {
                extra[a].push(b);
                extra[b].push(a);
            }
        }
        let mut of = vec![usize::MAX; adj.len()];
        let mut count = 0;
        let mut stack = Vec::new();
        for start in 0..adj.len() {
            if of[start] != usize::MAX {
                continue;
            }
            of[start] = count;
            stack.push(start);
            while let Some(n) = stack.pop() {
                for &next in adj[n].iter().chain(extra.get(n).into_iter().flatten()) {
                    if of[next] == usize::MAX {
                        of[next] = count;
                        stack.push(next);
                    }
                }
            }
            count += 1;
        }
        Self { of, count }
    }

    /// Mais um ponto, sem borne nenhum. Devolve o nó dele.
    pub fn extra(&mut self) -> usize {
        self.of.push(self.count);
        self.count += 1;
        self.of.len() - 1
    }

    pub fn at(&self, node: usize) -> usize {
        self.of[node]
    }
}

/// Em relação a que se conhece a tensão de um ponto.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Reference {
    /// O zero da contínua.
    Dc,
    /// O neutro.
    Ac,
    /// Só em relação às fontes a que está ligado: o número do grupo.
    Floating(usize),
}

#[derive(Debug, Clone, Copy)]
pub(super) struct Known {
    pub reference: Reference,
    pub level: Level,
}

/// As tensões que as fontes impõem, seguindo as que estão ligadas entre si.
pub(super) struct Trees {
    pub known: Vec<Option<Known>>,
    pub hz: Vec<Option<f64>>,
    /// Os geradores rápidos que contam para a tensão de cada ponto, e o sinal de cada um.
    pub swings: Vec<Vec<(usize, f64)>>,
    /// O mesmo para os geradores lentos.
    pub drifts: Vec<Vec<(usize, f64)>>,
    /// Pontos com duas tensões diferentes.
    pub short: Vec<bool>,
    pub groups: usize,
    pub conflicts: Vec<(i32, i32)>,
    /// Que fonte impôs a tensão de cada ponto.
    by: Vec<i32>,
}

impl Trees {
    pub fn new(points: &Points, rails: &[Rail], pairs: &[Pair]) -> Self {
        let n = points.count;
        let mut t = Self {
            known: vec![None; n],
            hz: vec![None; n],
            swings: vec![Vec::new(); n],
            drifts: vec![Vec::new(); n],
            short: vec![false; n],
            groups: 0,
            conflicts: Vec::new(),
            by: vec![0; n],
        };
        for rail in rails {
            t.place(points.at(rail.node), rail);
        }
        if pairs.is_empty() {
            return t;
        }
        let mut edges: Vec<Vec<Edge>> = vec![Vec::new(); n];
        for (k, p) in pairs.iter().enumerate() {
            // Duas ondas iguais contam como a mesma: em paralelo não estão em conflito.
            let same = |q: &Pair| p.signal().is_some() && q.signal() == p.signal();
            let slow = matches!(p.swing, Swing::Slow(..) | Swing::Sensor(_)).then_some(k);
            let swing = pairs.iter().position(same);
            let (a, b) = (points.at(p.plus), points.at(p.minus));
            for (from, to, sign) in [(a, b, -1.0), (b, a, 1.0)] {
                edges[from].push(Edge {
                    to,
                    rise: p.level.scaled(sign),
                    swing: swing.map(|i| (i, sign)),
                    drift: slow.map(|i| (i, sign)),
                    item: p.item,
                });
            }
        }
        let mut queue: VecDeque<usize> = (0..n).filter(|&i| t.known[i].is_some()).collect();
        t.follow(&edges, &mut queue, &mut Vec::new());
        for pair in pairs {
            let start = points.at(pair.minus);
            if t.known[start].is_some() {
                continue;
            }
            t.known[start] = Some(Known {
                reference: Reference::Floating(t.groups),
                level: Level::default(),
            });
            t.by[start] = pair.item;
            t.groups += 1;
            let mut group = vec![start];
            t.follow(&edges, &mut VecDeque::from([start]), &mut group);
            // O ponto mais baixo do grupo é o zero dele.
            let levels = group.iter().filter_map(|&i| t.known[i]);
            let low = levels.map(|k| k.level.dc).fold(f64::INFINITY, f64::min);
            for i in group {
                if let Some(k) = &mut t.known[i] {
                    k.level.dc -= low;
                }
            }
        }
        t
    }

    fn place(&mut self, point: usize, rail: &Rail) {
        let reference = match rail.hz {
            Some(_) => Reference::Ac,
            None => Reference::Dc,
        };
        match self.known[point] {
            None => {
                self.known[point] = Some(Known {
                    reference,
                    level: rail.level,
                });
                self.by[point] = rail.item;
            }
            Some(k) if k.reference != reference || differ(k.level, rail.level) => {
                self.clash(point, rail.item);
            }
            _ => {}
        }
        if rail.level.is_ac() {
            self.hz[point] = rail.hz;
        }
    }

    fn follow(
        &mut self,
        edges: &[Vec<Edge>],
        queue: &mut VecDeque<usize>,
        reached: &mut Vec<usize>,
    ) {
        while let Some(i) = queue.pop_front() {
            let Some(here) = self.known[i] else { continue };
            for &Edge {
                to: next,
                rise,
                swing,
                drift,
                item,
            } in &edges[i]
            {
                let mut swings = self.swings[i].clone();
                add_swing(&mut swings, swing);
                let there = Known {
                    level: here.level + rise,
                    ..here
                };
                match self.known[next] {
                    None => {
                        self.known[next] = Some(there);
                        self.hz[next] = self.hz[i];
                        self.swings[next] = swings;
                        self.drifts[next] = self.drifts[i].clone();
                        add_swing(&mut self.drifts[next], drift);
                        self.by[next] = item;
                        reached.push(next);
                        queue.push_back(next);
                    }
                    Some(k)
                        if k.reference != here.reference
                            || differ(k.level, there.level)
                            || self.swings[next] != swings =>
                    {
                        self.short[i] = true;
                        self.clash(next, item);
                    }
                    _ => {}
                }
            }
        }
    }

    fn clash(&mut self, point: usize, item: i32) {
        self.short[point] = true;
        let pair = (self.by[point].min(item), self.by[point].max(item));
        if !self.conflicts.contains(&pair) {
            self.conflicts.push(pair);
        }
    }
}

/// Uma fonte de dois bornes, vista de um deles.
#[derive(Clone, Copy)]
struct Edge {
    to: usize,
    rise: Level,
    swing: Option<(usize, f64)>,
    drift: Option<(usize, f64)>,
    item: i32,
}

/// Junta um gerador aos que já contam. O mesmo ao contrário anula-se.
fn add_swing(swings: &mut Vec<(usize, f64)>, new: Option<(usize, f64)>) {
    let Some((i, sign)) = new else { return };
    match swings.iter().position(|&(k, _)| k == i) {
        Some(at) => {
            swings.remove(at);
        }
        None => {
            swings.push((i, sign));
            swings.sort_by_key(|&(k, _)| k);
        }
    }
}

fn differ(a: Level, b: Level) -> bool {
    let d = a - b;
    d.dc.abs() > SAME || d.alternating() > SAME
}

#[cfg(test)]
mod tests;
