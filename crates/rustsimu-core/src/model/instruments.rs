//! O que cada aparelho de medida guarda durante a simulação: o valor que mostra, a energia que já
//! contou, o tempo e o traço.
//!
//! Recebem leituras com o tempo da simulação, por isso uma pausa ou outro ritmo não mudam o que
//! mostram. Quem lhes dá as leituras é `sim::instruments`.

mod counters;
mod gauge;
mod ohms;
mod scope;

use std::collections::VecDeque;

pub use counters::{Energy, Stopwatch};
pub use gauge::{Gauge, Mode, Power};
pub use ohms::{Capacimeter, Continuity, Ohms, Phase, Shown, LIVE};
pub use scope::{Channel, Coupling, Edge, Measures, Scope, Sweep, Trace, Trigger};

/// Quanto tempo se guarda para o gráfico (s), e em quantos pontos no máximo.
const KEPT: f64 = 60.0;
const MOST_POINTS: usize = 6000;

/// Um aparelho da folha.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Meter {
    /// Os ajustes com que começou: com outros, começa de novo.
    pub setup: String,
    /// Um por grandeza. Num wattímetro, a potência ativa, a aparente e a reativa.
    pub gauges: Vec<Gauge>,
    pub energy: Energy,
    pub watch: Stopwatch,
    pub scope: Option<Box<Scope>>,
    pub ohms: Ohms,
    /// A posição da roda de um sensor Hall (graus).
    pub degrees: f64,
    pub history: History,
}

/// O que um aparelho mostrou nos últimos segundos.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct History {
    points: VecDeque<(f64, f64)>,
}

impl History {
    /// O valor no visor no instante `seconds` da simulação.
    pub fn add(&mut self, seconds: f64, value: f64) {
        self.points.push_back((seconds, value));
        let old = |points: &VecDeque<(f64, f64)>| {
            points.len() > MOST_POINTS
                || (points.front()).is_some_and(|&(at, _)| at < seconds - KEPT)
        };
        while old(&self.points) {
            self.points.pop_front();
        }
    }

    pub fn clear(&mut self) {
        self.points.clear();
    }

    /// Os pontos dos últimos `seconds`, com o tempo contado do último para trás.
    pub fn last(&self, seconds: f64) -> Vec<(f64, f64)> {
        let end = self.points.back().map_or(0.0, |p| p.0);
        (self.points.iter())
            .map(|&(at, value)| (at - end, value))
            .filter(|&(at, _)| at >= -seconds)
            .collect()
    }
}
