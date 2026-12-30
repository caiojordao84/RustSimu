//! Os aparelhos que dão a sua própria corrente: ohmímetro, continuidade, ensaio de díodos e
//! capacímetro. O que eles mostram está em [`model::instruments`](crate::model::instruments).

use crate::model::instruments::{Shown, LIVE};
use crate::sim::solver::values::{Circuit, CurrentSource, Element, Error, Reading, Source};

/// Parte do limite de tensão a partir da qual a fonte de corrente já não dá a corrente toda.
const AT_LIMIT: f64 = 0.999;
/// Parte da corrente de curto-circuito abaixo da qual o circuito está aberto.
const OPEN: f64 = 1e-4;

/// Como o aparelho ensaia o que está entre as pontas.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Tester {
    /// Uma corrente certa (A) que não passa de uma tensão (V).
    Current { amps: f64, limit: f64 },
    /// Uma pilha (V) com uma resistência em série (Ω).
    Battery { volts: f64, ohms: f64 },
}

/// O aparelho ligado a um circuito.
#[derive(Debug, Clone, Copy)]
pub struct Probe {
    tester: Tester,
    ends: (usize, usize),
    source: Option<CurrentSource>,
}

impl Tester {
    /// As escalas da corrente de teste, da maior para a menor (A). Com 3 V, vão de 3 kΩ a 30 MΩ.
    pub const RANGES: [f64; 5] = [1e-3, 1e-4, 1e-5, 1e-6, 1e-7];

    /// Liga as pontas: a corrente sai pela primeira.
    pub fn connect(
        self,
        circuit: &mut Circuit,
        (plus, minus): (usize, usize),
    ) -> Result<Probe, Error> {
        let source = match self {
            Self::Current { amps, limit } => {
                Some(circuit.current_source((plus, minus), amps, limit)?)
            }
            Self::Battery { volts, ohms } => {
                let inner = circuit.node(None);
                circuit.connect(inner, minus, Element::Voltage(Source::Dc(volts)))?;
                circuit.connect(inner, plus, Element::Resistor(ohms))?;
                None
            }
        };
        Ok(Probe {
            tester: self,
            ends: (plus, minus),
            source,
        })
    }

    /// Se a tensão que já lá estava, medida sem a corrente de teste, deixa medir.
    pub fn is_safe(before: f64) -> bool {
        before.abs() <= LIVE
    }

    /// Se a peça nem deixa passar a corrente que se quer medir.
    fn is_over(&self, reading: Reading) -> bool {
        match *self {
            Self::Current { limit, .. } => reading.volts >= AT_LIMIT * limit,
            Self::Battery { volts, ohms } => reading.amps < OPEN * volts / ohms,
        }
    }

    /// A resistência entre as pontas (Ω), com `before` a tensão sem a corrente de teste.
    pub fn ohms(&self, before: f64, reading: Reading) -> Shown {
        self.show(before, reading, reading.volts / reading.amps)
    }

    /// A queda de tensão num díodo (V).
    pub fn drop(&self, before: f64, reading: Reading) -> Shown {
        self.show(before, reading, reading.volts)
    }

    fn show(&self, before: f64, reading: Reading, value: f64) -> Shown {
        if !Self::is_safe(before) {
            Shown::Live
        } else if self.is_over(reading) {
            Shown::Over
        } else {
            Shown::Value(value)
        }
    }
}

impl Probe {
    /// A tensão entre as pontas, e a corrente que o aparelho dá.
    pub fn reading(&self, circuit: &Circuit) -> Reading {
        let volts = circuit.volts(self.ends.0) - circuit.volts(self.ends.1);
        let amps = match (self.source, self.tester) {
            (Some(source), _) => source.amps(circuit),
            (None, Tester::Battery { volts: own, ohms }) => (own - volts) / ohms,
            (None, Tester::Current { .. }) => 0.0,
        };
        Reading { volts, amps }
    }
}
