//! A conta à parte de uma válvula de óleo, e o que se ensaia com ela em todas.
//!
//! A conta não sabe do programa: cada válvula escreve quanto óleo vai de uma via para outra com
//! estas pressões, e procuram-se as pressões em que não sobra óleo em nenhum ponto.

use crate::circuito_oleo::{pumped, reads, rig, settles, Bar, Drawn, End, Out, Read};
use crate::comum::bancada::Bench;
use crate::ensaio::{set, PART};
use rustsimu_core::editing::properties::Change;
use rustsimu_core::symbols::params::{self, Kind};

/// Os ajustes com que a peça está.
pub struct Settings<'a>(pub &'a Bench);

impl Settings<'_> {
    pub fn n(&self, key: &str) -> f64 {
        let items = &self.0.pages[0].doc.items;
        let item = items.iter().find(|i| i.tag == PART).unwrap();
        params::number(item, key).unwrap_or_else(|| panic!("sem o ajuste {key}"))
    }

    /// Uma pressão, que os ajustes têm em MPa, em bar.
    pub fn bar(&self, key: &str) -> f64 {
        self.n(key) * 10.0
    }

    pub fn failed(&self, key: &str) -> bool {
        let items = &self.0.pages[0].doc.items;
        params::has_fault(items.iter().find(|i| i.tag == PART).unwrap(), key)
    }

    pub fn chosen(&self, key: &str) -> &'static str {
        let items = &self.0.pages[0].doc.items;
        params::choice(items.iter().find(|i| i.tag == PART).unwrap(), key).unwrap()
    }
}

/// A pressão em cada via (bar).
pub struct At<'a>(&'a [&'static str], &'a [f64]);

impl At<'_> {
    pub fn p(&self, port: &str) -> f64 {
        let known = self.0.iter().position(|name| *name == port);
        known.map_or(0.0, |k| self.1[k])
    }

    /// O óleo que vai de uma via para a outra, com esta resistência e esta abertura.
    pub fn q(&self, [from, to]: Ways, resistance: f64, opening: f64) -> Flow {
        let drop = self.p(from) - self.p(to);
        let lpm = drop / (resistance * drop.hypot(STILL)).sqrt() * opening;
        (from, to, lpm)
    }

    /// O mesmo, só para a frente.
    pub fn check(&self, ways: Ways, resistance: f64, opening: f64) -> Flow {
        let (from, to, lpm) = self.q(ways, resistance, opening);
        (from, to, lpm.max(0.0))
    }

    /// Uma fuga, em l/min por bar.
    pub fn leak(&self, [from, to]: Ways, rate: f64) -> Flow {
        (from, to, rate * (self.p(from) - self.p(to)))
    }
}

/// Abaixo disto (bar), o óleo quase parado passa em proporção com a pressão.
const STILL: f64 = 1e-4;

pub type Ways = [&'static str; 2];
pub type Flow = (&'static str, &'static str, f64);
pub type Model = fn(&Settings, &At) -> Vec<Flow>;

/// Um circuito, e o estado em que a peça se vê com os ajustes da ficha.
#[derive(Clone, Copy)]
pub struct Case {
    pub what: &'static str,
    pub ends: &'static [(&'static str, End)],
    pub drawn: u32,
    /// Os ajustes que aqui não se levam aos extremos, porque a conta não diz o que acontece.
    pub keeps: &'static [&'static str],
}

impl Case {
    pub const fn keeping(self, keeps: &'static [&'static str]) -> Self {
        Self { keeps, ..self }
    }
}

pub const fn case(what: &'static str, ends: &'static [(&'static str, End)], drawn: u32) -> Case {
    Case {
        what,
        ends,
        drawn,
        keeps: &[],
    }
}

/// O que se monta na folha além da válvula.
pub type Besides = Box<dyn Fn(&mut Bench)>;

pub struct Valve {
    pub class: &'static str,
    pub model: Model,
    /// Os pontos de dentro da peça, que não são vias.
    pub inside: &'static [&'static str],
    /// O que se junta à folha: numa proporcional, o amplificador que a comanda.
    pub besides: Option<Besides>,
    pub cases: Vec<Case>,
}

/// Uma peça sem pontos de dentro.
pub fn valve(class: &'static str, model: Model, cases: &[Case]) -> Valve {
    Valve {
        class,
        model,
        inside: &[],
        besides: None,
        cases: cases.to_vec(),
    }
}

impl Valve {
    pub fn rig(&self, ends: &[(&'static str, End)]) -> Bench {
        let mut b = rig(self.class, ends);
        self.besides.iter().for_each(|more| more(&mut b));
        b
    }

    /// O que se mede em cada via, pela conta.
    pub fn expected(&self, b: &Bench, ends: &[(&'static str, End)]) -> Vec<(Read, f64)> {
        let settings = Settings(b);
        let open = |end: &End| !matches!(end, End::Tank);
        let mut names: Vec<&'static str> = Vec::new();
        names.extend(ends.iter().filter(|(_, end)| open(end)).map(|e| e.0));
        names.extend(self.inside);
        let fed = |port: &str, bar: f64| match ends.iter().find(|e| e.0 == port) {
            Some((_, End::Pump(lpm, max))) => pumped(*lpm, bar, *max),
            Some((_, End::Hose(resistance))) => -bar / (resistance * bar.hypot(STILL)).sqrt(),
            _ => 0.0,
        };
        // O óleo que sobra em cada ponto.
        let net = |bar: &[f64]| -> Vec<f64> {
            let flows = (self.model)(&settings, &At(&names, bar));
            let left = names.iter().zip(bar).map(|(name, bar)| {
                let through = flows.iter().map(|&(from, to, lpm)| {
                    let share = |port| f64::from(u8::from(port == *name));
                    lpm * (share(to) - share(from))
                });
                fed(name, *bar) + through.sum::<f64>()
            });
            left.collect()
        };
        let bar = solve(names.len(), net);
        let at = At(&names, &bar);
        let flows = (self.model)(&settings, &at);
        let mut expected = Vec::new();
        for &(port, _) in ends {
            let leaves = flows.iter().map(|&(from, to, lpm)| match () {
                () if to == port => lpm,
                () if from == port => -lpm,
                () => 0.0,
            });
            expected.push((Bar(port), at.p(port)));
            expected.push((Out(port), leaves.sum()));
        }
        expected
    }

    /// Em cada circuito: o que a conta diz, em cada formato e a cada velocidade, e com cada ajuste
    /// no mínimo e no máximo.
    pub fn prove(&self) {
        for case in &self.cases {
            let b = self.rig(case.ends);
            let what = format!("{}, {}", self.class, case.what);
            let mut expected = self.expected(&b, case.ends);
            // Uma proporcional tem o desenho dela provado à parte.
            if self.besides.is_none() {
                expected.push((Drawn, f64::from(case.drawn)));
            }
            settles(&what, &b, 2000, &expected);
            let items = &b.pages[0].doc.items;
            let part = items.iter().find(|i| i.tag == PART).unwrap();
            for param in params::of(part).unwrap().params {
                let Kind::Number { min, max, .. } = param.kind else {
                    continue;
                };
                if case.keeps.contains(&param.key) {
                    continue;
                }
                for value in [min, max] {
                    let changed = format!("{what}, {} a {value}", param.key);
                    self.measure(&changed, case.ends, &[(param.key, value)]);
                }
            }
        }
    }

    /// Um circuito com estes ajustes e estas avarias, contra a conta.
    #[track_caller]
    pub fn measure(
        &self,
        what: &str,
        ends: &'static [(&'static str, End)],
        changes: &[(&'static str, f64)],
    ) -> Bench {
        let mut b = self.rig(ends);
        for &(key, value) in changes {
            let items = &b.pages[0].doc.items;
            let part = params::of(items.iter().find(|i| i.tag == PART).unwrap()).unwrap();
            match part.fault(key) {
                Some(_) => b.change(PART, Change::Fault(key, true)),
                None => set(&mut b, PART, key, value),
            }
        }
        let expected = self.expected(&b, ends);
        b.run_ms(2000);
        reads(what, &b, &expected);
        b
    }
}

/// As pressões em que nada sobra, a encher de zero: cada ponto sobe com o que lá sobra, em passos
/// cada vez maiores. Assim, onde houver mais do que uma resposta, fica a que o óleo encontra.
fn solve(count: usize, net: impl Fn(&[f64]) -> Vec<f64>) -> Vec<f64> {
    let mut bar = vec![0.0; count];
    let mut step = 1e-3;
    while step < 1e9 {
        match advance(&bar, step, &net) {
            Some(next) => {
                bar = next;
                step *= 1.5;
            }
            None => step /= 4.0,
        }
        assert!(step > 1e-12, "a conta não acaba em {bar:?}");
    }
    let left = net(&bar);
    assert!(left.iter().all(|lpm| lpm.abs() < 1e-4), "sobra {left:?}");
    bar
}

/// Um passo, com as pressões do fim dele: o que cada ponto subiu é o que lá sobrou.
fn advance(from: &[f64], step: f64, net: &impl Fn(&[f64]) -> Vec<f64>) -> Option<Vec<f64>> {
    const NUDGE: f64 = 1e-7;
    let count = from.len();
    let error = |bar: &[f64]| -> Vec<f64> {
        let left = net(bar);
        (0..count)
            .map(|k| (bar[k] - from[k]) / step - left[k])
            .collect()
    };
    let size = |error: &[f64]| error.iter().fold(0.0_f64, |most, e| most.max(e.abs()));
    let mut bar = from.to_vec();
    for _ in 0..40 {
        let now = error(&bar);
        if size(&now) < 1e-7 {
            return Some(bar);
        }
        let mut rows: Vec<Vec<f64>> = vec![vec![0.0; count + 1]; count];
        for column in 0..count {
            let mut moved = bar.clone();
            moved[column] += NUDGE;
            let changed = error(&moved);
            for (row, value) in rows.iter_mut().zip(changed.iter().zip(&now)) {
                row[column] = (value.0 - value.1) / NUDGE;
            }
        }
        rows.iter_mut()
            .zip(&now)
            .for_each(|(row, e)| row[count] = -e);
        let change = eliminate(rows)?;
        // Um passo inteiro ou uma parte dele: o que mais aproximar.
        let part = [1.0, 0.5, 0.2, 0.05, 0.01].into_iter().find(|part| {
            let tried: Vec<f64> = bar.iter().zip(&change).map(|(b, c)| b + part * c).collect();
            size(&error(&tried)) < size(&now)
        })?;
        bar.iter_mut()
            .zip(&change)
            .for_each(|(b, c)| *b += part * c);
    }
    None
}

/// Resolve um sistema de equações; a última coluna é o segundo membro.
fn eliminate(mut rows: Vec<Vec<f64>>) -> Option<Vec<f64>> {
    let count = rows.len();
    for k in 0..count {
        let largest = (k..count).max_by(|&a, &b| rows[a][k].abs().total_cmp(&rows[b][k].abs()))?;
        rows.swap(k, largest);
        let pivot = rows[k].clone();
        if pivot[k] == 0.0 {
            return None;
        }
        for (_, row) in rows.iter_mut().enumerate().filter(|(other, _)| *other != k) {
            let share = row[k] / pivot[k];
            row.iter_mut()
                .zip(&pivot)
                .for_each(|(value, p)| *value -= share * p);
        }
    }
    Some((0..count).map(|k| rows[k][count] / rows[k][k]).collect())
}
