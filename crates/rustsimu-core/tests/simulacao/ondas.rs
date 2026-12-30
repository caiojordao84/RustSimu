//! O que se mede numa onda da bancada: valor médio, eficaz, fase e potência.

use rustsimu_core::sim::solver::values::{Circuit, Reading, Source};
use std::f64::consts::{SQRT_2, TAU};

/// A média de uma grandeza, o valor eficaz e a fase da componente à frequência medida (graus).
#[derive(Debug, Clone, Copy, Default)]
pub struct Wave {
    pub mean: f64,
    pub rms: f64,
    pub degrees: f64,
    pub peak: f64,
}

/// Uma tensão, uma corrente e a potência média de um ramo.
#[derive(Debug, Clone, Copy, Default)]
pub struct Measure {
    pub volts: Wave,
    pub amps: Wave,
    pub watts: f64,
}

pub fn sine(rms: f64, hz: f64, degrees: f64) -> Source {
    Source::Sine {
        rms,
        hz,
        radians: degrees.to_radians(),
    }
}

/// Uma margem relativa com o piso do documento.
pub fn within(what: &str, value: f64, expected: f64, relative: f64) {
    let margin = 1e-5_f64.max(relative * expected.abs());
    crate::comum::bancada::near(what, value, expected, margin);
}

fn wave(samples: &[f64], hz: f64, dt: f64, start: f64) -> Wave {
    let n = samples.len() as f64;
    let (mut sin, mut cos) = (0.0, 0.0);
    for (i, x) in samples.iter().enumerate() {
        let angle = TAU * hz * (start + dt * (i + 1) as f64);
        sin += x * angle.sin() * SQRT_2 / n;
        cos += x * angle.cos() * SQRT_2 / n;
    }
    Wave {
        mean: samples.iter().sum::<f64>() / n,
        rms: (samples.iter().map(|x| x * x).sum::<f64>() / n).sqrt(),
        degrees: cos.atan2(sin).to_degrees(),
        peak: samples.iter().fold(0.0, |a, x| x.abs().max(a)),
    }
}

/// Espera `settle` períodos e mede `cycles` completos, com `steps` passos em cada um.
pub fn measure<const N: usize>(
    c: &mut Circuit,
    hz: f64,
    (settle, cycles, steps): (usize, usize, usize),
    read: impl Fn(&Circuit) -> [Reading; N],
) -> [Measure; N] {
    let dt = 1.0 / hz / steps as f64;
    for _ in 0..settle * steps {
        c.step(dt).unwrap();
    }
    let start = c.seconds();
    let mut samples = Vec::with_capacity(cycles * steps);
    for _ in 0..cycles * steps {
        c.step(dt).unwrap();
        samples.push(read(c).map(|r| (r.volts, r.amps)));
    }
    std::array::from_fn(|k| {
        let volts: Vec<f64> = samples.iter().map(|s| s[k].0).collect();
        let amps: Vec<f64> = samples.iter().map(|s| s[k].1).collect();
        let power: f64 = volts.iter().zip(&amps).map(|(u, i)| u * i).sum();
        Measure {
            volts: wave(&volts, hz, dt, start),
            amps: wave(&amps, hz, dt, start),
            watts: power / samples.len() as f64,
        }
    })
}

/// A diferença entre dois ângulos, de −180° a 180°.
pub fn turn(a: f64, b: f64) -> f64 {
    (a - b + 540.0).rem_euclid(360.0) - 180.0
}
