//! Fontes ideais que não podem valer ao mesmo tempo: duas tensões no mesmo par de nós, ou duas
//! velocidades no mesmo veio.

use super::super::Element;
use super::Circuit;

/// O que impõe uma tensão ou uma velocidade, ou obriga duas a andar juntas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Imposes {
    /// Um nó com fonte.
    Node(usize),
    /// Uma fonte de dois bornes.
    Branch(usize),
    /// Enrolamentos no mesmo ferro.
    Coupling(usize),
    /// Um transformador ideal ou um redutor.
    Transformer(usize),
}

/// O que se despreza numa soma de pesos (parte do maior).
const NOTHING: f64 = 1e-9;

/// Uma condição já escrita sem o que as anteriores dizem, e as condições de onde veio.
struct Known {
    pivot: usize,
    weights: Vec<f64>,
    from: Vec<f64>,
}

fn take(to: &mut [f64], times: f64, other: &[f64]) {
    for (to, other) in to.iter_mut().zip(other) {
        *to -= times * other;
    }
}

impl Circuit {
    /// Cada conjunto de peças que impõem a mesma coisa duas vezes. Mesmo que concordem não serve:
    /// ficava por saber quanto dá cada uma. Tirar uma peça qualquer do conjunto chega para o resolver.
    pub fn conflicts(&self) -> Vec<Vec<Imposes>> {
        let branches = (self.branches.iter().enumerate())
            .filter(|(_, b)| matches!(b.element, Element::Voltage(_)))
            .map(|(i, _)| Imposes::Branch(i));
        let names = branches
            .chain((0..self.couplings.len()).map(Imposes::Coupling))
            .chain((0..self.transformers.len()).map(Imposes::Transformer));
        let rules: Vec<_> = names.zip(self.constraints()).collect();
        // Só interessam os nós em que alguma destas peças toca.
        let mut nodes: Vec<usize> = (rules.iter())
            .flat_map(|(_, ends)| ends.iter().map(|&(n, _)| n))
            .collect();
        nodes.sort_unstable();
        nodes.dedup();
        let fixed = (nodes.iter())
            .filter(|&&n| self.sources[n].is_some())
            .map(|&n| (Imposes::Node(n), vec![(n, 1.0)]));
        let rules: Vec<_> = fixed.chain(rules).collect();

        let (mut known, mut found): (Vec<Known>, Vec<Vec<Imposes>>) = (vec![], vec![]);
        for (i, (_, ends)) in rules.iter().enumerate() {
            let mut weights = vec![0.0; nodes.len()];
            for &(node, weight) in ends {
                weights[nodes.binary_search(&node).expect("o nó está na lista")] += weight;
            }
            let largest = |w: &[f64]| w.iter().fold(0.0_f64, |most, w| most.max(w.abs()));
            let least = NOTHING * largest(&weights);
            let mut from = vec![0.0; rules.len()];
            from[i] = 1.0;
            for k in &known {
                let times = weights[k.pivot] / k.weights[k.pivot];
                take(&mut weights, times, &k.weights);
                take(&mut from, times, &k.from);
            }
            if largest(&weights) <= least {
                let least = NOTHING * largest(&from);
                let parts = rules.iter().zip(&from).filter(|(_, f)| f.abs() > least);
                found.push(parts.map(|((name, _), _)| *name).collect());
                continue;
            }
            let pivot = (0..weights.len())
                .max_by(|&a, &b| weights[a].abs().total_cmp(&weights[b].abs()))
                .expect("há pelo menos um nó");
            known.push(Known {
                pivot,
                weights,
                from,
            });
        }
        found
    }
}
