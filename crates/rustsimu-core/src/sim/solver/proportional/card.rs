//! O cartão de valores pedidos: escolhe um de vários, e chega lá por uma rampa.

use crate::sim::solver::signals::{Quality, Sample};

/// Quando o cartão passa ao valor seguinte.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Next {
    /// Ao fim destes segundos em cada um, com a rampa incluída.
    After(f64),
    /// Assim que lá chega.
    OnArrival,
    /// São as entradas que o escolhem.
    ByInputs,
}

/// Onde o cartão vai.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Place {
    /// O que está na saída (V).
    pub out: f64,
    /// O valor escolhido, a contar do zero, e há quanto tempo (s).
    pub chosen: usize,
    pub elapsed: f64,
}

/// O que falta de tempo e já não conta (s).
const NOTHING: f64 = 1e-9;

#[derive(Debug, Clone, PartialEq)]
pub struct SetpointCard {
    /// Os valores que se podem escolher (V).
    pub values: Vec<f64>,
    /// Quanto demora a andar um volt (s/V): a subir acima de zero, a descer acima dele, a descer
    /// abaixo e a subir abaixo. Zero é ir logo.
    pub ramps: [f64; 4],
    pub next: Next,
    pub least_supply: f64,
    pub place: Place,
}

impl SetpointCard {
    /// Um cartão em que são as entradas que escolhem.
    pub fn new(values: Vec<f64>, ramps: [f64; 4], least_supply: f64) -> Self {
        Self {
            values,
            ramps,
            next: Next::ByInputs,
            least_supply,
            place: Place::default(),
        }
    }

    /// Passaram `dt` segundos com esta escolha das entradas e esta alimentação. Sem ela, a saída cai
    /// a zero e o cartão recomeça do primeiro valor.
    pub fn follow(&mut self, chosen: usize, supply: f64, dt: f64) -> Sample {
        if supply < self.least_supply {
            self.place = Place::default();
            return Sample::with(0.0, Quality::NoSupply);
        }
        if self.next == Next::ByInputs {
            if chosen >= self.values.len() {
                return Sample::with(self.place.out, Quality::Unlinked);
            }
            self.place.chosen = chosen;
        }
        self.advance(dt);
        Sample::good(self.place.out)
    }

    fn advance(&mut self, mut left: f64) {
        // Quantos valores seguidos não demoraram nada: uma volta inteira assim não acaba.
        let mut at_once = 0;
        while left > NOTHING && at_once < self.values.len() {
            let Some(&target) = self.values.get(self.place.chosen) else {
                return;
            };
            let slice = match self.next {
                Next::After(seconds) => (seconds - self.place.elapsed).clamp(0.0, left),
                _ => left,
            };
            let spare = self.go(target, slice);
            let done = match self.next {
                Next::After(seconds) => {
                    self.place.elapsed += slice;
                    left -= slice;
                    self.place.elapsed >= seconds - NOTHING
                }
                Next::OnArrival => {
                    at_once = if spare < left { 0 } else { at_once + 1 };
                    left = spare;
                    left > NOTHING
                }
                Next::ByInputs => return,
            };
            if done {
                self.place.chosen = (self.place.chosen + 1) % self.values.len();
                self.place.elapsed = 0.0;
            }
        }
    }

    /// Anda até ao valor, no máximo durante `left` segundos, e devolve os que sobraram.
    fn go(&mut self, target: f64, mut left: f64) -> f64 {
        let [up, down, down_below, up_below] = self.ramps;
        while self.place.out != target {
            let from = self.place.out;
            // Até ao zero com uma rampa, e daí para diante com a outra.
            let crosses = from * target < 0.0;
            let to = if crosses { 0.0 } else { target };
            let slope = match (to > from, from.min(to) < 0.0) {
                (true, false) => up,
                (false, false) => down,
                (false, true) => down_below,
                (true, true) => up_below,
            };
            let seconds = (to - from).abs() * slope;
            if seconds > left {
                self.place.out += (to - from) * left / seconds;
                return 0.0;
            }
            left -= seconds;
            self.place.out = to;
        }
        left
    }
}
