//! O que fica da conta para as leituras: cada polo, cada fonte e o que os aparelhos seguem.

use super::*;
use crate::model::network::{ElectricReading, Pole, Wave};

impl Network {
    /// A leitura de um polo, pelos lugares dos bornes na peça.
    pub fn pole(&self, item: i32, (a, b): (usize, usize)) -> Option<BranchReading> {
        let ends = (a as u8, b as u8);
        let mut mine = self.parts.branches.iter();
        if let Some(branch) = mine.find(|br| br.item == item && br.ends == ends) {
            return branch.reading;
        }
        let chip = self.parts.chips.iter().find(|c| c.item == item)?;
        let port = chip.kind.poles().iter().position(|&port| port == (a, b))?;
        chip.reading.get(port).copied()
    }

    /// A leitura de cada polo.
    fn poles(&self) -> HashMap<Pole, BranchReading> {
        let mut all = HashMap::default();
        for c in &self.parts.chips {
            for ((a, b), reading) in c.kind.poles().into_iter().zip(&c.reading) {
                all.insert((c.item, a as u8, b as u8), *reading);
            }
        }
        for (i, b) in self.parts.branches.iter().enumerate() {
            if let Some(reading) = b.reading {
                // Uma corrente de ensaio vale mais do que a entrada desligada do mesmo aparelho.
                all.entry(self.pole_of(i)).or_insert(reading);
            }
        }
        all
    }

    fn pole_of(&self, branch: usize) -> Pole {
        let b = &self.parts.branches[branch];
        (b.item, b.ends.0, b.ends.1)
    }

    /// A corrente de cada wattímetro com a tensão da outra bobina. Medida em conjunto, ou pela
    /// parte contínua e pela frequência principal de cada uma.
    fn wattmeters(&self) -> HashMap<Pole, BranchReading> {
        let of = |(i, b): (usize, &Branch)| {
            let volts = self.parts.branches[b.partner?].reading?;
            let amps = b.reading?;
            let apart = || {
                let mut both = steady(volts.volts, amps.amps);
                if volts.wave.is_some() || amps.wave.is_some() {
                    both.wave = Some(Wave {
                        volts: volts.shown_volts().abs(),
                        amps: amps.shown_amps().abs(),
                        watts: both.watts(),
                    });
                }
                both
            };
            let reading = self.powers.get(&i).copied().unwrap_or_else(apart);
            Some((self.pole_of(i), reading))
        };
        self.parts
            .branches
            .iter()
            .enumerate()
            .filter_map(of)
            .collect()
    }

    /// A corrente que cada fonte de dois bornes fornece. Duas em paralelo não têm uma só resposta.
    pub fn source_amps(&self, pairs: &[Pair]) -> Vec<Option<Level>> {
        let ends: Vec<_> = (pairs.iter())
            .map(|p| (self.points.at(p.plus), self.points.at(p.minus)))
            .collect();
        let side = |skip: usize, from: usize| -> Option<Level> {
            let mut seen = HashSet::from_iter([from]);
            let mut stack = vec![from];
            let mut sum = Level::default();
            while let Some(p) = stack.pop() {
                if self.railed[p] {
                    return None;
                }
                sum = sum + self.outflow[p];
                for (i, &(a, b)) in ends.iter().enumerate() {
                    let next = match p {
                        _ if i == skip => continue,
                        p if p == a => b,
                        p if p == b => a,
                        _ => continue,
                    };
                    if seen.insert(next) {
                        stack.push(next);
                    }
                }
            }
            let (a, b) = ends[skip];
            let other = if from == a { b } else { a };
            (!seen.contains(&other)).then_some(sum)
        };
        (ends.iter().enumerate())
            .map(|(i, &(a, b))| side(i, a).or_else(|| side(i, b).map(|s| s.scaled(-1.0))))
            .collect()
    }

    /// O que fica guardado para as leituras.
    pub fn into_reading(self, pairs: &[Pair]) -> ElectricReading {
        let (poles, powers) = (self.poles(), self.wattmeters());
        let tracks = (self.tracks.iter())
            .map(|(&i, track)| (self.pole_of(i), track.clone()))
            .collect();
        let metered = (self.during.iter()).filter(|(&i, _)| self.parts.branches[i].meter);
        let during = metered.map(|(&i, r)| (self.pole_of(i), *r)).collect();
        let mut sources = HashMap::default();
        for (pair, amps) in pairs.iter().zip(self.source_amps(pairs)) {
            let waved = [pair.plus, pair.minus].map(|n| self.waved[self.points.at(n)]);
            if let Some(amps) = amps.filter(|_| waved == [false; 2]) {
                sources.insert(pair.item, steady(pair.level, amps));
            }
        }
        let mut branches: HashMap<i32, Vec<BranchReading>> = HashMap::default();
        for b in &self.parts.branches {
            if let Some(reading) = b.reading {
                branches.entry(b.item).or_default().push(reading);
            }
        }
        for c in &self.parts.couples {
            if let Some([primary, secondary]) = c.reading {
                branches.entry(c.item).or_default().push(primary);
                sources.entry(c.item).or_insert(secondary);
            }
        }
        for c in &self.parts.chips {
            let ports = c.reading.iter().take(c.kind.ports().len());
            branches.entry(c.item).or_default().extend(ports);
        }
        let nodes = self.points.of.iter().map(|&p| self.levels[p]).collect();
        ElectricReading {
            nodes,
            branches,
            sources,
            stored: self.stored,
            conflicts: self.conflicts,
            poles,
            powers,
            tracks,
            during,
            untested: HashMap::default(),
        }
    }
}
