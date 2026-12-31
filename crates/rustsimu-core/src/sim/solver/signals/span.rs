//! A escala de um sinal: que valor corresponde a que tensão ou corrente.

use super::{Quality, Sample};

/// Fora da gama por menos do que esta parte dela são restos da conta.
const ROUNDING: f64 = 1e-9;

/// Uma reta entre dois pontos. Qualquer dos lados pode estar invertido.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Span {
    from: [f64; 2],
    to: [f64; 2],
}

impl Span {
    /// `from` são os dois valores medidos, e `to` o sinal em cada um deles. Uma gama vazia não tem
    /// escala.
    pub fn new(from: [f64; 2], to: [f64; 2]) -> Option<Self> {
        let usable = |[a, b]: [f64; 2]| a.is_finite() && b.is_finite() && a != b;
        (usable(from) && usable(to)).then_some(Self { from, to })
    }

    /// O sinal que corresponde a um valor. Fora da gama fica no limite dela.
    pub fn signal(&self, value: f64) -> Sample {
        along(value, self.from, self.to, ROUNDING)
    }

    /// O valor que corresponde a um sinal.
    pub fn value(&self, signal: f64) -> Sample {
        self.value_near(signal, ROUNDING)
    }

    /// O mesmo, mas um sinal que só sai da gama por esta parte dela ainda é uma medida: a do
    /// limite.
    pub fn value_near(&self, signal: f64, slack: f64) -> Sample {
        along(signal, self.to, self.from, slack)
    }

    /// O menor sinal da escala.
    pub fn least(&self) -> f64 {
        self.to[0].min(self.to[1])
    }
}

fn along(x: f64, [a, b]: [f64; 2], [low, high]: [f64; 2], slack: f64) -> Sample {
    let part = (x - a) / (b - a);
    let value = low + (high - low) * part.clamp(0.0, 1.0);
    let outside = part < -slack || part > 1.0 + slack;
    let quality = match outside {
        false => Quality::Good,
        true if x < a.min(b) => Quality::Under,
        true => Quality::Over,
    };
    Sample::with(value, quality)
}
