//! A cor dos fios depois de uma resistência, de uma carga ou de um semicondutor.

use super::*;
use std::collections::VecDeque;

impl Network {
    /// A cor dos fios depois de uma resistência ou entre cargas em série, a partir dos que já a
    /// têm. Não muda os outros. Diz se pôs alguma.
    pub fn colour(&self, potentials: &mut [Potential], soft: &mut [bool]) -> bool {
        let mut of_point = vec![Potential::None; self.points.count];
        for (node, &pot) in potentials.iter().enumerate() {
            if pot != Potential::None {
                of_point[self.points.at(node)] = pot;
            }
        }
        let mut next: Vec<Vec<usize>> = vec![Vec::new(); self.points.count];
        let flows = |r: BranchReading| r.shown_amps().abs() > FLOWS;
        let branches = (self.parts.branches.iter())
            .filter(|b| b.resistive || b.reading.is_some_and(flows))
            .map(|b| (b.a, b.b));
        let chips = (self.parts.chips.iter())
            .flat_map(|c| c.ends().zip(&c.reading))
            .filter(|(_, reading)| flows(**reading))
            .map(|(ends, _)| ends);
        for (a, b) in branches.chain(chips).filter(|(a, b)| a != b) {
            next[a].push(b);
            next[b].push(a);
        }
        // Primeiro as fases e o positivo: entre duas cargas, o fio está sob tensão.
        let returns = |p: Potential| matches!(p, Potential::N | Potential::DcNeg);
        let mut start: Vec<usize> = (0..of_point.len())
            .filter(|&p| !next[p].is_empty() && of_point[p] != Potential::None)
            .filter(|&p| !matches!(of_point[p], Potential::PE | Potential::ShortCircuit))
            .collect();
        start.sort_by_key(|&p| returns(of_point[p]));
        let mut queue = VecDeque::from(start);
        let mut changed = vec![false; of_point.len()];
        // A saída de um operacional tem a tensão que ele lhe dá, passe ou não corrente.
        let works = |c: &&Chip| !is_control(c) || controls::works(&self.stored, c.item);
        for p in (self.parts.chips.iter().filter(works)).filter_map(Chip::output) {
            if let (Potential::None, Some((_, level))) = (of_point[p], self.levels[p]) {
                let high = level.dc > SAME || level.dc.abs() < level.alternating();
                of_point[p] = if high {
                    Potential::DcPos
                } else {
                    Potential::DcNeg
                };
                changed[p] = true;
                queue.push_back(p);
            }
        }
        self.colour_charged(&mut of_point, &mut changed);
        while let Some(p) = queue.pop_front() {
            for &q in &next[p] {
                if of_point[q] != Potential::None {
                    continue;
                }
                of_point[q] = match self.levels[q] {
                    Some((frame, level)) if frame != 1 && level.dc > SAME => Potential::DcPos,
                    Some((frame, _)) if frame != 1 => Potential::DcNeg,
                    // Depois de um díodo, a parte contínua diz de que lado se está.
                    Some((_, level)) if level.dc.abs() > level.alternating() => {
                        if level.dc > 0.0 {
                            Potential::DcPos
                        } else {
                            Potential::DcNeg
                        }
                    }
                    _ => of_point[p],
                };
                changed[q] = true;
                queue.push_back(q);
            }
        }
        for (node, pot) in potentials.iter_mut().enumerate() {
            let p = self.points.at(node);
            if changed[p] {
                *pot = of_point[p];
                soft[node] = true;
            }
        }
        changed.contains(&true)
    }

    /// Um circuito que só tem a energia de um condensador ou de uma bobina: o fio mais baixo é o
    /// negativo.
    fn colour_charged(&self, of_point: &mut [Potential], changed: &mut [bool]) {
        let level = |p: usize| self.levels[p].filter(|(frame, _)| self.charged.contains(frame));
        let mut high: HashMap<usize, f64> = HashMap::default();
        for (frame, level) in (0..of_point.len()).filter_map(level) {
            let most = high.entry(frame).or_default();
            *most = most.max(level.dc);
        }
        for p in 0..of_point.len() {
            let Some((_, level)) = level(p).filter(|(frame, _)| high[frame] > CHARGED) else {
                continue;
            };
            if of_point[p] == Potential::None {
                of_point[p] = if level.dc > SAME {
                    Potential::DcPos
                } else {
                    Potential::DcNeg
                };
                changed[p] = true;
            }
        }
    }
}
