//! As tensões das fontes da folha e a amostra dos geradores no instante pedido.

use super::values::Source;
use crate::model::network::Level;
use crate::model::{ItemSimState, SchematicItem, SimState};
use crate::symbols::params::{choice, has_fault, is_on, number, written_volts};
use std::f64::consts::TAU;

/// Uma bateria sem valor escrito (V).
const BATTERY_VOLTS: f64 = 12.0;

pub(super) fn voltage(item: &SchematicItem) -> f64 {
    if item.tipo == 3019 {
        return written_volts(item).unwrap_or(BATTERY_VOLTS);
    }
    let key = if has_fault(item, "wrong_voltage") {
        "fault_volts"
    } else {
        "volts"
    };
    number(item, key).unwrap_or_default()
}

pub(super) fn connected(item: &SchematicItem) -> bool {
    is_on(item, "supply") && is_on(item, "enabled")
}

/// A partir desta frequência, um gerador mede-se ao longo do período. Abaixo dela, vê-se piscar.
const FAST: f64 = 10.0;
/// Instantes em que se mede uma onda para lhe tirar o valor médio e o eficaz.
const SAMPLES: usize = 720;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Shape {
    Sine,
    Square,
    Triangle,
    Flat,
    /// Perfil de ensaio trapezoidal, com rampas de um quarto do período.
    Profile,
    /// Ligado nesta parte do período.
    Pulse(f64),
}

/// O que um gerador dá ao longo do tempo.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Signal {
    shape: Shape,
    hz: f64,
    amplitude: f64,
    offset: f64,
    low: f64,
    high: f64,
}

impl Signal {
    pub fn of(item: &SchematicItem) -> Self {
        let read = |key| number(item, key).unwrap_or_default();
        let (hz, amplitude) = (read("hz"), read("amplitude"));
        if item.tipo == 3032 {
            return Self {
                shape: Shape::Pulse(read("duty") / 100.0),
                hz,
                amplitude,
                offset: 0.0,
                low: 0.0,
                high: amplitude,
            };
        }
        let (a, b) = (read("low"), read("high"));
        Self {
            shape: match choice(item, "wave") {
                Some("square") => Shape::Square,
                Some("triangle") => Shape::Triangle,
                Some("dc") => Shape::Flat,
                Some("profile") => Shape::Profile,
                _ => Shape::Sine,
            },
            hz,
            amplitude,
            offset: read("offset"),
            low: a.min(b),
            high: a.max(b),
        }
    }

    pub fn hz(self) -> f64 {
        self.hz
    }

    pub fn at(self, seconds: f64) -> f64 {
        let cycle = (seconds * self.hz).rem_euclid(1.);
        let level = match self.shape {
            Shape::Pulse(duty) => f64::from(cycle < duty),
            Shape::Square if cycle < 0.5 => 1.,
            Shape::Square => -1.,
            Shape::Triangle => 1. - 4. * (cycle - 0.5).abs(),
            Shape::Flat => 1.,
            Shape::Profile => (2. - 8. * (cycle - 0.5).abs()).clamp(0., 1.),
            Shape::Sine => (cycle * TAU).sin(),
        };
        (self.amplitude * level + self.offset).clamp(self.low, self.high)
    }

    /// Um seno inteiro, sem os limites a cortá-lo.
    pub fn is_sine(self) -> bool {
        self.shape == Shape::Sine
            && self.offset + self.amplitude.abs() <= self.high
            && self.offset - self.amplitude.abs() >= self.low
    }

    /// O valor médio e, na parte alternada, o eficaz do resto. Vazio se for lento ou contínuo.
    pub fn fast(self) -> Option<Level> {
        if self.hz < FAST {
            return None;
        }
        let (mean, square) = match self.shape {
            Shape::Pulse(duty) => (self.amplitude * duty, self.amplitude.powi(2) * duty),
            _ => {
                let mut sums = (0.0, 0.0);
                for i in 0..SAMPLES {
                    let v = self.at((i as f64 + 0.5) / SAMPLES as f64 / self.hz);
                    sums = (sums.0 + v, sums.1 + v * v);
                }
                (sums.0 / SAMPLES as f64, sums.1 / SAMPLES as f64)
            }
        };
        let rest = (square - mean * mean).max(0.0).sqrt();
        (rest > 1e-6).then_some(Level {
            dc: mean,
            re: rest,
            im: 0.0,
        })
    }
}

pub(in crate::sim) fn reading(item: &SchematicItem, state: &ItemSimState) -> Option<String> {
    let volts = match item.tipo {
        3019 | 3021 | 3022 | 3033 | 3034 => voltage(item),
        3023 if connected(item) => voltage(item),
        3024 => 0.,
        3025 | 3027..=3029 => {
            return Some(format!(
                "{} V · {} Hz",
                number(item, "rms")?,
                number(item, "hz")?
            ))
        }
        3003 | 3005 | 3007 | 3011 => return super::mains::reading(item),
        3014 | 3018 | 3031 if state.active => voltage(item),
        3032 | 3035 | 3036 => {
            let signal = Signal::of(item);
            if let Some(level) = signal.fast() {
                return Some(format!("{:.2} V · {} Hz", level.shown(), signal.hz()));
            }
            signal.at(state.timer_elapsed_ms as f64 / 1000.)
        }
        _ => return None,
    };
    Some(format!("{volts:.2} V"))
}

pub(super) fn advance(items: &[SchematicItem], sim: &mut SimState, dt_ms: u64) {
    for item in items
        .iter()
        .filter(|i| matches!(i.tipo, 3032 | 3035 | 3036))
    {
        let s = sim.get_mut(item.id);
        s.timer_elapsed_ms = s.timer_elapsed_ms.saturating_add(dt_ms);
        let signal = Signal::of(item);
        s.active =
            signal.fast().is_some() || signal.at(s.timer_elapsed_ms as f64 / 1000.).abs() > 1e-9;
    }
}

/// A saída positiva e a referência de cada fonte. O sinal de uma fase é atrasado em relação a L1.
pub(super) fn outputs(item: &SchematicItem, state: ItemSimState, t: f64) -> Vec<(usize, Source)> {
    let dc = |v| vec![(0, Source::Dc(v))];
    let pair = |v| vec![(0, Source::Dc(v)), (1, Source::Dc(0.))];
    let phase = |deg: f64| Source::Sine {
        rms: number(item, "rms").unwrap_or_default(),
        hz: number(item, "hz").unwrap_or_default(),
        radians: -deg.to_radians(),
    };
    match item.tipo {
        3019 | 3021 => pair(voltage(item)),
        3022 | 3033 | 3034 => dc(voltage(item)),
        3023 if connected(item) => dc(voltage(item)),
        3024 => dc(0.),
        3025 => vec![(0, phase(0.)), (1, phase(120.)), (2, phase(240.))],
        3027..=3029 => vec![(0, phase(number(item, "phase").unwrap_or_default()))],
        3032 | 3035 | 3036 => pair(Signal::of(item).at(t)),
        3003 | 3005 | 3007 | 3011 => super::mains::whole(item)
            .filter_map(|(pin, pot)| match pot {
                crate::model::Potential::PE => None,
                crate::model::Potential::N => Some((pin, Source::Dc(0.))),
                _ => Some((pin, phase(super::mains::lag(pot)))),
            })
            .collect(),
        3014 | 3018 | 3031 if state.active => {
            let first = match item.tipo {
                3014 => 3,
                3018 => 4,
                _ => 2,
            };
            vec![
                (first, Source::Dc(voltage(item))),
                (first + 1, Source::Dc(0.)),
            ]
        }
        _ => vec![],
    }
}
