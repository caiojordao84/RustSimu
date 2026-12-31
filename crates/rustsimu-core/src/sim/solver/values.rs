//! Tensões e correntes instantâneas nos ramos da folha e na bancada.
//!
//! O [`Circuit`] resolve a rede no tempo. O [`Meter`] monta-a a partir de uma folha: nós unidos por
//! fios e contactos fechados contam uma vez, e as fontes fixam a tensão neles.

mod circuit;
mod curves;
mod devices;
mod factors;
mod heat;
mod memory;
mod shaft;
mod windings;

pub(super) use circuit::{Bias, POINTS};
pub use circuit::{Circuit, Imposes};
pub use curves::{Curve, Junction, THERMAL};
pub use devices::{CurrentSource, Igbt, IgbtCurves, Mosfet, Optocoupler};
pub use heat::{LightOhms, Thermistor, Varistor};
pub use memory::{Amplifier, Filament, Latch, Lit, Rails, Unijunction};
pub use shaft::{efficiency, Displacement, Field, Load, Machine, Rotor, Running};
pub use windings::{
    mains, slip, synchronous_rpm, three_phase, Cage, Centrifugal, Magnet, Motor, Steady, Stepper,
    Synchronism, Winding,
};

use super::{paths::paths_except, supply::Supply};
use crate::base::tables::{HashMap, HashSet};
use crate::model::{Potential, SchematicDocument};
use crate::sim::NetworkCache;
use crate::symbols::params::{has_fault, number};
use std::f64::consts::{SQRT_2, TAU};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Source {
    Dc(f64),
    Sine {
        rms: f64,
        hz: f64,
        radians: f64,
    },
    /// Os valores nos dois instantes em que se faz a conta do passo seguinte.
    Step([f64; 2]),
}

impl Source {
    pub fn at(self, seconds: f64) -> f64 {
        match self {
            Self::Dc(v) => v,
            Self::Sine { rms, hz, radians } => rms * SQRT_2 * (TAU * hz * seconds + radians).sin(),
            Self::Step([_, end]) => end,
        }
    }

    /// O valor numa das duas contas de um passo, que é feita no instante `seconds`.
    fn during(self, stage: usize, seconds: f64) -> f64 {
        match self {
            Self::Step(values) => values[stage],
            _ => self.at(seconds),
        }
    }

    fn nominal(p: Potential) -> Result<Option<Self>, Error> {
        use Potential::*;
        Ok(Some(match p {
            Potential::None | PE => return Ok(Option::None),
            ShortCircuit => return Err(Error::Conflict),
            DcPos => Self::Dc(24.0),
            N | DcNeg => Self::Dc(0.0),
            L1 | L2 | L3 => Self::Sine {
                rms: 230.0,
                hz: 50.0,
                radians: match p {
                    L2 => -TAU / 3.0,
                    L3 => TAU / 3.0,
                    _ => 0.0,
                },
            },
        }))
    }
}

/// Unidades SI. No díodo por troços, queda no limiar e resistência incremental em condução.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Element {
    /// Fonte ideal entre dois nós, mesmo sem referência à massa.
    Voltage(Source),
    /// Corrente imposta do primeiro nó para o segundo (A).
    Current(f64),
    Resistor(f64),
    Capacitor(f64),
    Inductor(f64),
    Diode {
        threshold: f64,
        ohms: f64,
    },
}

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Reading {
    pub volts: f64,
    pub amps: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    InvalidValue,
    MissingPin,
    Conflict,
    Singular,
    NoConvergence,
}

/// Identifica um ramo mesmo depois de uma manobra mudar a numeração dos nós.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Terminals {
    pub id: i32,
    pub from: usize,
    pub to: usize,
}

/// Medição de uma folha. A bancada fornece as impedâncias, sem alterar o projeto.
/// Uma peça com vários polos precisa de um ramo por polo.
#[derive(Default, Debug)]
pub struct Meter {
    seconds: f64,
    history: HashMap<Terminals, (Element, Reading)>,
}

impl Meter {
    /// Lê a topologia depois de assentar o comando. Devolve as leituras pela ordem de entrada.
    /// Usar um medidor por folha e passos positivos em segundos. A amostra é instantânea.
    pub fn measure(
        &mut self,
        doc: &mut SchematicDocument,
        loads: &[(Terminals, Element)],
        dt: f64,
    ) -> Result<Vec<Reading>, Error> {
        let graph = NetworkCache::get_or_build(&doc.items, &mut doc.sim);
        let mut ids: HashSet<_> = loads.iter().map(|(pins, _)| pins.id).collect();
        let mut series = Vec::new();
        for (i, item) in doc.items.iter().enumerate() {
            if item.tipo == 3030
                && doc.sim.get(item.id).active
                && has_fault(item, "changed")
                && ids.insert(item.id)
            {
                let pins = graph.item_pin_nodes.get(&i).ok_or(Error::MissingPin)?;
                let resistance = number(item, "fault_ohms").ok_or(Error::InvalidValue)?;
                for pole in 0..3 {
                    series.push((pins[pole], pins[pole + 3], resistance));
                }
            }
        }
        let adj = paths_except(&doc.items, &doc.sim, &graph, |item| {
            ids.contains(&item.id) || item.tipo == 3030 && has_fault(item, "changed")
        });
        let mut supply = Supply::new(graph.num_nodes());
        // Cada fonte ajustável impõe o valor real uma só vez. Preservar a tensão de
        // qualquer fonte antiga no mesmo nó para detectar dois valores incompatíveis.
        let mut excluded = ids.clone();
        excluded.extend(
            doc.items
                .iter()
                .filter(|item| {
                    matches!(item.tipo,
                        3003 | 3005 | 3007 | 3011 | 3014 | 3018 | 3019 | 3021..=3025 | 3027..=3029 | 3031..=3036
                    )
                })
                .map(|item| item.id),
        );
        supply.feed_sources_except(&doc.items, &doc.sim, &graph, |id| excluded.contains(&id));
        let mut fixed = Vec::with_capacity(graph.num_nodes());
        for pot in supply.potentials {
            fixed.push(Source::nominal(pot));
        }
        for (i, item) in doc.items.iter().enumerate() {
            if !matches!(
                item.tipo,
                3003 | 3005 | 3007 | 3011 | 3014 | 3018 | 3019 | 3021..=3037
            ) || ids.contains(&item.id)
            {
                continue;
            }
            let Some(pins) = graph.item_pin_nodes.get(&i) else {
                continue;
            };
            for (pin, source) in
                super::sources::outputs(item, doc.sim.get(item.id), self.seconds + dt)
            {
                let n = *pins.get(pin).ok_or(Error::MissingPin)?;
                if fixed[n]?.is_some_and(|s| s != source) {
                    return Err(Error::Conflict);
                }
                fixed[n] = Ok(Some(source));
            }
        }
        let mut circuit = Circuit::starting_at(self.seconds);
        let mut nodes = vec![None; graph.num_nodes()];
        let mut node = |start: usize| -> Result<usize, Error> {
            if let Some(n) = nodes[start] {
                return Ok(n);
            }
            let index = circuit.node(None);
            let mut stack = vec![start];
            while let Some(n) = stack.pop() {
                if nodes[n].is_some() {
                    continue;
                }
                nodes[n] = Some(index);
                if let Some(source) = fixed[n]? {
                    let old = circuit.fix(index, source);
                    if old.is_some_and(|s| s != source) {
                        return Err(Error::Conflict);
                    }
                }
                stack.extend(&adj[n]);
            }
            Ok(index)
        };
        let mut pins = HashMap::default();
        for (i, item) in doc.items.iter().enumerate() {
            if ids.contains(&item.id) {
                pins.insert(
                    item.id,
                    graph.item_pin_nodes.get(&i).ok_or(Error::MissingPin)?,
                );
            }
        }
        let mut pairs = Vec::new();
        for &(key, _) in loads {
            let p = pins.get(&key.id).ok_or(Error::MissingPin)?;
            let a = node(*p.get(key.from).ok_or(Error::MissingPin)?)?;
            let b = node(*p.get(key.to).ok_or(Error::MissingPin)?)?;
            pairs.push((a, b));
        }
        let mut contact_nodes = Vec::new();
        for (a, b, r) in series {
            contact_nodes.push((node(a)?, node(b)?, r));
        }
        let mut unique = HashSet::default();
        for (&(key, element), (a, b)) in loads.iter().zip(pairs) {
            if !unique.insert(key) {
                return Err(Error::Conflict);
            }
            let i = circuit.connect(a, b, element)?;
            if let Some(&(previous, last)) = self.history.get(&key) {
                if previous == element {
                    circuit.start_from(i, last);
                }
            }
        }
        for (a, b, r) in contact_nodes {
            circuit.connect(a, b, Element::Resistor(r))?;
        }
        circuit.step(dt)?;
        self.seconds = circuit.seconds();
        self.history.clear();
        Ok(loads
            .iter()
            .zip(circuit.readings())
            .map(|(&(key, element), last)| {
                self.history.insert(key, (element, last));
                last
            })
            .collect())
    }
}
