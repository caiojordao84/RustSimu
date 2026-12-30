//! O que se liga a um circuito: ramos, transformadores, enrolamentos no mesmo ferro e peças de curvas.

use super::super::curves::{Controls, Curve, Flow};
use super::super::memory::State;
use super::super::{Element, Reading};
use super::{Pair2, LEAK, SLOPES, WEIGHTS};

#[derive(Debug, Clone)]
pub(super) struct Branch {
    pub(super) a: usize,
    pub(super) b: usize,
    pub(super) element: Element,
    pub(super) last: Reading,
}

impl Branch {
    pub(super) fn is_source(&self) -> bool {
        matches!(self.element, Element::Voltage(_))
    }

    /// Se um díodo conduzia no fim do último passo. A corrente não serve para o dizer: cortado, com
    /// uma tensão a favor abaixo do limiar, ainda passa a da fuga.
    pub(super) fn was_on(&self) -> bool {
        matches!(self.element, Element::Diode { threshold, .. } if self.last.volts > threshold)
    }

    pub(super) fn stores(&self) -> bool {
        matches!(self.element, Element::Capacitor(_) | Element::Inductor(_))
    }

    /// I = G U + j, com uma linha por conta do passo. Só a energia guardada liga as contas.
    pub(super) fn linear(&self, dt: f64, on: [bool; 2]) -> (Pair2, [f64; 2]) {
        let scaled = |m: Pair2, by: f64| m.map(|row| row.map(|x| x * by));
        let alone = |g: [f64; 2]| [[g[0], 0.0], [0.0, g[1]]];
        match self.element {
            Element::Voltage(_) => unreachable!("a corrente da fonte é uma incógnita"),
            Element::Resistor(r) => (alone([1.0 / r; 2]), [0.0; 2]),
            Element::Current(amps) => (alone([0.0; 2]), [amps; 2]),
            Element::Capacitor(c) => {
                let g = scaled(SLOPES, c / dt);
                (g, g.map(|row| -(row[0] + row[1]) * self.last.volts))
            }
            Element::Inductor(l) => (scaled(WEIGHTS, dt / l), [self.last.amps; 2]),
            Element::Diode { threshold, ohms } => {
                let g = on.map(|on| if on { 1.0 / ohms } else { LEAK });
                let drop = |i: usize| if on[i] { -threshold / ohms } else { 0.0 };
                (alone(g), [drop(0), drop(1)])
            }
        }
    }
}

/// Dois enrolamentos sem fugas: a tensão do primeiro é `ratio` vezes a do segundo. Um redutor é o
/// mesmo, com velocidades e binários, e pode ter perdas.
#[derive(Debug, Clone)]
pub(super) struct Transformer {
    pub(super) primary: (usize, usize),
    pub(super) secondary: (usize, usize),
    pub(super) ratio: f64,
    pub(super) efficiency: f64,
    pub(super) last: [Reading; 2],
}

/// Uma peça de curvas e o ponto em que ela está.
#[derive(Debug, Clone)]
pub(super) struct Device {
    pub(super) pins: Vec<usize>,
    pub(super) curve: Curve,
    pub(super) at: Controls,
    pub(super) state: State,
    /// Entre que valores pode ficar a saída de um operacional, em cada conta do passo.
    pub(super) window: [[f64; 2]; 2],
    /// O que entra em cada borne (A).
    pub(super) last: Vec<f64>,
}

impl Device {
    pub(super) fn across(&self, volts: &[f64]) -> Controls {
        let mut u = Controls::default();
        for (u, &(p, q)) in u.iter_mut().zip(self.curve.controls()) {
            *u = volts[self.pins[p]] - volts[self.pins[q]];
        }
        u
    }

    pub(super) fn flows(&self, stage: usize, at: Controls) -> Vec<Flow> {
        self.curve.flows(at, self.state, self.window[stage])
    }

    /// As retas que tocam na curva: a corrente que cada uma traz ao zero, e os declives.
    pub(super) fn tangents(&self, stage: usize, at: Controls, help: f64) -> Vec<Flow> {
        let mut flows = self.flows(stage, at);
        for f in &mut flows {
            f.amps -= f.slopes.iter().zip(at).map(|(g, u)| g * u).sum::<f64>();
        }
        if help > 0.0 {
            for (i, &(from, to)) in self.curve.controls().iter().enumerate() {
                let mut slopes = Controls::default();
                slopes[i] = help;
                flows.push(Flow {
                    from,
                    to,
                    amps: -help * at[i],
                    slopes,
                });
            }
        }
        flows
    }
}

/// Vários enrolamentos no mesmo ferro: a soma das tensões, cada uma vezes o peso dela, é zero. A
/// corrente é uma só, e entra em cada par conforme o peso.
#[derive(Debug, Clone)]
pub(super) struct Coupling {
    pub(super) pairs: Vec<((usize, usize), f64)>,
}
