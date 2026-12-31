//! Um bloco da rede: as incógnitas que dependem umas das outras, e a conta delas com fasores.

use super::chips::Kind;
use super::solve::{Parts, Place};
use super::{find, Reference};
use crate::model::network::Level;

/// Quais das peças da folha: os ramos, os transformadores e os semicondutores.
#[derive(Debug, Default, Clone)]
pub(super) struct Members {
    pub branches: Vec<usize>,
    pub couples: Vec<usize>,
    pub chips: Vec<usize>,
}

impl Members {
    /// Os bornes de todas, em pontos da rede.
    pub fn points<'a>(&'a self, parts: &'a Parts) -> impl Iterator<Item = usize> + 'a {
        let branches = (self.branches.iter()).map(|&i| &parts.branches[i]);
        let couples = self.couples.iter().flat_map(|&i| parts.couples[i].pins);
        let chips = (self.chips.iter()).flat_map(|&i| parts.chips[i].pins.iter().copied());
        branches
            .flat_map(|b| [b.a, b.b])
            .chain(couples)
            .chain(chips)
    }
}

/// Incógnitas ligadas entre si sem passar por um ponto de tensão conhecida.
#[derive(Default)]
pub(super) struct Block {
    pub unknowns: Vec<usize>,
    pub members: Members,
}

/// Junta as peças que ainda lá não estão, e diz quais.
fn join(all: &mut Vec<usize>, new: &[usize]) -> Vec<usize> {
    let mut added = Vec::new();
    for &i in new {
        if !all.contains(&i) {
            all.push(i);
            added.push(i);
        }
    }
    added
}

impl Block {
    /// Segue as ligações a partir de uma incógnita. `block_of` fica com o lugar de cada uma, e
    /// `touching` diz as peças ligadas a cada incógnita.
    pub fn around(
        first: usize,
        parts: &Parts,
        places: &[Place],
        touching: &[Members],
        block_of: &mut [usize],
    ) -> Self {
        let mut block = Self::default();
        let mut stack = vec![first];
        block_of[first] = 0;
        while let Some(u) = stack.pop() {
            block_of[u] = block.unknowns.len();
            block.unknowns.push(u);
            let (all, near) = (&mut block.members, &touching[u]);
            let new = Members {
                branches: join(&mut all.branches, &near.branches),
                couples: join(&mut all.couples, &near.couples),
                chips: join(&mut all.chips, &near.chips),
            };
            for p in new.points(parts) {
                if let Place::Free(v, _) = places[p] {
                    if block_of[v] == usize::MAX {
                        block_of[v] = 0;
                        stack.push(v);
                    }
                }
            }
        }
        block
    }

    /// Se alguma peça guarda energia.
    pub fn stores(&self, parts: &Parts) -> bool {
        let stores = |&i: &usize| parts.branches[i].element.stores();
        // Um bloco de controlo também passa um estado de um passo para o outro.
        let turns = |&i: &usize| matches!(parts.chips[i].kind, Kind::Turning(_) | Kind::Control(_));
        !self.members.couples.is_empty()
            || self.members.branches.iter().any(stores)
            || self.members.chips.iter().any(turns)
    }

    /// Se há alguma coisa que dê energia: uma tensão conhecida, um grupo de fontes, energia
    /// guardada ou uma fonte de corrente.
    pub fn is_fed(&self, parts: &Parts, places: &[Place], groups: usize) -> bool {
        let still = Members {
            chips: Vec::new(),
            ..self.members.clone()
        };
        let mut chips = self.members.chips.iter().map(|&i| &parts.chips[i]);
        let fixed = |p: usize| matches!(places[p], Place::Fixed(..));
        let stores = |&i: &usize| parts.branches[i].element.stores();
        !still.couples.is_empty()
            || still.branches.iter().any(stores)
            || self.unknowns.iter().any(|&u| u < groups)
            || still.points(parts).any(fixed)
            || chips.any(|c| c.kind.feeds() || c.inlets().iter().any(|&p| fixed(p)))
    }

    /// A referência em relação à qual se mede cada incógnita: um transformador e um
    /// optoacoplador separam os dois lados. Vazia num lado com duas referências sem ligação conhecida, ou sem fonte nem energia.
    pub fn frames(
        &self,
        parts: &Parts,
        places: &[Place],
        groups: usize,
    ) -> Vec<(usize, Option<usize>)> {
        // As duas referências fixas vêm a seguir às incógnitas.
        let n = self.unknowns.len();
        let (dc, ac) = (n, n + 1);
        let row = |p: usize| match places[p] {
            Place::Fixed(Reference::Ac, _) => ac,
            Place::Fixed(..) => dc,
            Place::Free(u, _) => {
                let known = self.unknowns.iter().position(|&v| v == u);
                known.expect("a incógnita é do bloco")
            }
        };
        let mut root: Vec<usize> = (0..n + 2).collect();
        let members = &self.members;
        let branches =
            (members.branches.iter()).map(|&i| (parts.branches[i].a, parts.branches[i].b));
        let couples = (members.couples.iter()).flat_map(|&i| parts.couples[i].sides());
        let chips = (members.chips.iter()).flat_map(|&i| parts.chips[i].ends());
        let joined = branches.chain(couples).chain(chips);
        for (a, b) in joined {
            let (a, b) = (find(&mut root, row(a)), find(&mut root, row(b)));
            root[a] = b;
        }
        // Com energia guardada ou um semicondutor, um lado solto também se calcula.
        let floats = self.stores(parts) || !members.chips.is_empty();
        let (dc, ac) = (find(&mut root, dc), find(&mut root, ac));
        let sides: Vec<usize> = (0..n).map(|i| find(&mut root, i)).collect();
        let frame = |side: usize| match (side == dc, side == ac) {
            (true, true) => None,
            (true, _) => Some(0),
            (_, true) => Some(1),
            _ => {
                let mut mine = (self.unknowns.iter().zip(&sides)).filter(|(_, s)| **s == side);
                let fed = floats || mine.clone().any(|(&u, _)| u < groups);
                mine.next().filter(|_| fed).map(|(&u, _)| 2 + u)
            }
        };
        (self.unknowns.iter().zip(&sides))
            .map(|(&u, &side)| (u, frame(side)))
            .collect()
    }

    /// Com fasores, para o que tem uma só frequência.
    pub fn solve(
        &self,
        parts: &Parts,
        places: &[Place],
        row_of: &[usize],
        frame: usize,
        values: &mut [Option<(usize, Level)>],
    ) {
        let n = self.unknowns.len();
        let mut g = vec![vec![0.0; n]; n];
        let mut out = vec![Level::default(); n];
        for &i in &self.members.branches {
            let b = &parts.branches[i];
            for (here, there) in [(b.a, b.b), (b.b, b.a)] {
                let Place::Free(u, offset) = places[here] else {
                    continue;
                };
                let row = row_of[u];
                g[row][row] += b.siemens;
                // A corrente que as tensões conhecidas trazem ao ponto.
                let mut known = Level::default() - offset;
                match places[there] {
                    Place::Fixed(_, level) => known = known + level,
                    Place::Free(v, offset) => {
                        known = known + offset;
                        g[row][row_of[v]] -= b.siemens;
                    }
                }
                out[row] = out[row] + known.scaled(b.siemens);
            }
        }
        // Sem referência, a primeira incógnita é o zero.
        if frame > 1 {
            g[0].fill(0.0);
            g[0][0] = 1.0;
            out[0] = Level::default();
        }
        for (&u, level) in self
            .unknowns
            .iter()
            .zip(eliminate(g, out).unwrap_or_default())
        {
            values[u] = Some((frame, level));
        }
    }
}

/// Eliminação com escolha do maior pivô. Vazia se a rede não tiver uma só resposta.
fn eliminate(mut g: Vec<Vec<f64>>, mut x: Vec<Level>) -> Option<Vec<Level>> {
    let n = x.len();
    for k in 0..n {
        let pivot = (k..n).max_by(|&a, &b| g[a][k].abs().total_cmp(&g[b][k].abs()))?;
        g.swap(k, pivot);
        x.swap(k, pivot);
        if g[k][k].abs() < 1e-15 {
            return None;
        }
        let (head, tail) = g.split_at_mut(k + 1);
        let row = &head[k];
        for (i, other) in tail.iter_mut().enumerate() {
            let factor = other[k] / row[k];
            if factor != 0.0 {
                for (to, from) in other[k..].iter_mut().zip(&row[k..]) {
                    *to -= factor * from;
                }
                x[k + 1 + i] = x[k + 1 + i] - x[k].scaled(factor);
            }
        }
    }
    for k in (0..n).rev() {
        let sum = (k + 1..n).fold(x[k], |sum, j| sum - x[j].scaled(g[k][j]));
        x[k] = sum.scaled(1.0 / g[k][k]);
    }
    Some(x)
}
