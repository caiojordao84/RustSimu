//! A eliminação de Gauss, com a escolha do maior pivô.

use super::Error;

/// Uma matriz pronta a resolver: L e U no mesmo sítio, com a troca de linhas de cada passo.
#[derive(Debug, Clone)]
pub(super) struct Factors {
    m: Vec<Vec<f64>>,
    swaps: Vec<usize>,
}

impl Factors {
    pub fn new(mut m: Vec<Vec<f64>>) -> Result<Self, Error> {
        let n = m.len();
        let mut swaps = Vec::with_capacity(n);
        for k in 0..n {
            let pivot = (k..n)
                .max_by(|&a, &b| m[a][k].abs().total_cmp(&m[b][k].abs()))
                .expect("há pelo menos a linha k");
            m.swap(k, pivot);
            swaps.push(pivot);
            let (head, tail) = m.split_at_mut(k + 1);
            let row = &head[k];
            if row[k] == 0.0 || !row[k].is_finite() {
                return Err(Error::Singular);
            }
            for other in tail {
                if other[k] == 0.0 {
                    continue;
                }
                let factor = other[k] / row[k];
                other[k] = factor;
                for (to, from) in other[k + 1..].iter_mut().zip(&row[k + 1..]) {
                    *to -= factor * from;
                }
            }
        }
        Ok(Self { m, swaps })
    }

    pub fn size(&self) -> usize {
        self.m.len()
    }

    pub fn solve(&self, x: &mut [f64]) {
        for (k, &pivot) in self.swaps.iter().enumerate() {
            x.swap(k, pivot);
        }
        for k in 0..x.len() {
            let sum: f64 = self.m[k][..k].iter().zip(&*x).map(|(l, x)| l * x).sum();
            x[k] -= sum;
        }
        for k in (0..x.len()).rev() {
            let row = &self.m[k];
            let sum: f64 = row[k + 1..]
                .iter()
                .zip(&x[k + 1..])
                .map(|(u, x)| u * x)
                .sum();
            x[k] = (x[k] - sum) / row[k];
        }
    }
}
