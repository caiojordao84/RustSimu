//! O arranque direto e o estrela–triângulo, comparados com o Modelica.
//!
//! A referência são os exemplos IMC_DOL e IMC_YD da biblioteca Modelica 4.1.0, corridos no
//! OpenModelica; os valores e as condições estão em `tests/fixtures/modelica`. Compara-se o que o
//! documento pede: corrente eficaz do primeiro ciclo, pico, binário médio por ciclo, tempo até 90 %
//! da rotação final e rotação em regime. As margens são as dele: 2 %, e 5 % no pico.

use crate::comum::bancada::near;
use crate::veios::shaft;
use rustsimu_core::sim::solver::values::{
    mains, three_phase, Cage, Circuit, Curve, Element::*, Load, Motor,
};
use std::f64::consts::{SQRT_2, TAU};
use std::path::Path;

const CLOSED: f64 = 1e-5;
const OPEN: f64 = 1e5;
/// O passo dos resultados de referência.
const DT: f64 = 1e-4;

/// Um instante: rotação, binário, corrente em L1 e corrente eficaz equivalente das três.
#[derive(Debug, Clone, Copy)]
struct Sample {
    seconds: f64,
    speed: f64,
    torque: f64,
    line: f64,
    rms: f64,
}

struct Bench {
    c: Circuit,
    motor: Motor,
    lines: [usize; 3],
    star: [usize; 3],
    delta: [usize; 3],
}

impl Bench {
    /// O motor e a carga dos dois exemplos, com todos os contactos abertos.
    fn new() -> Self {
        let mut c = Circuit::default();
        let omega = TAU * 50.0;
        // Os valores de origem da máquina: 0,03 Ω e 0,04 Ω, com 3 Ω de reatância total.
        let leakage = 3.0 * (1.0 - 0.0667_f64).sqrt().mul_add(-1.0, 1.0) / omega;
        let magnetizing = 3.0 * (1.0 - 0.0667_f64).sqrt() / omega;
        near("fugas", leakage, 0.000_323_964_362_55, 1e-12);
        near("magnetização", magnetizing, 0.009_225_332_222_96, 1e-12);
        let cage = Cage {
            magnetizing,
            leakage,
            ohms: 0.04,
            pairs: 2,
        };
        let ends = shaft(&mut c, 0.29 + 0.29);
        let fan = Load {
            square: 161.4 / (1440.45 * TAU / 60.0_f64).powi(2),
            ..Load::default()
        };
        c.device(&ends, Curve::Load(fan)).unwrap();
        let supply = mains(100.0 / 3.0_f64.sqrt(), 50.0).map(|s| c.node(Some(s)));
        let (from, to) = ([0; 3].map(|_| c.node(None)), [0; 3].map(|_| c.node(None)));
        let middle = c.node(None);
        let lines = [0, 1, 2].map(|i| c.connect(supply[i], from[i], Resistor(OPEN)).unwrap());
        let star = [0, 1, 2].map(|i| c.connect(to[i], middle, Resistor(OPEN)).unwrap());
        let delta = [0, 1, 2].map(|i| c.connect(to[i], from[(i + 1) % 3], Resistor(OPEN)).unwrap());
        let phases = three_phase(0.03, leakage);
        let windings = [0, 1, 2].map(|i| (phases[i], [from[i], to[i]]));
        let motor = Motor::wire(&mut c, &windings, cage, None, ends).unwrap();
        Self {
            c,
            motor,
            lines,
            star,
            delta,
        }
    }

    fn switch(&mut self, contacts: [usize; 3], ohms: f64) {
        for contact in contacts {
            self.c.replace(contact, Resistor(ohms)).unwrap();
        }
    }

    fn run(&mut self, until: f64) -> Vec<Sample> {
        let mut samples = Vec::new();
        for _ in 0..((until - self.c.seconds()) / DT).round() as usize {
            self.c.step(DT).unwrap();
            let [a, b, d] = self.lines.map(|l| self.c.reading(l).unwrap().amps);
            // O módulo do vetor das três correntes, como no medidor do exemplo.
            let vector = ((2.0 * a - b - d) / 3.0).hypot((b - d) / 3.0_f64.sqrt());
            samples.push(Sample {
                seconds: self.c.seconds(),
                speed: self.motor.speed(&self.c),
                torque: self.motor.torque(&self.c),
                line: a,
                rms: vector / SQRT_2,
            });
        }
        samples
    }
}

fn reference(name: &str) -> Vec<Sample> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/modelica");
    let text = std::fs::read_to_string(folder.join(name)).expect(name);
    let rows = text.lines().skip(1).map(|line| {
        let v: Vec<f64> = line.split(',').map(|x| x.parse().unwrap()).collect();
        Sample {
            seconds: v[0],
            speed: v[1],
            torque: v[2],
            line: v[3],
            rms: v[4],
        }
    });
    rows.collect()
}

fn cycle(samples: &[Sample], start: f64) -> &[Sample] {
    let at = |t: f64| samples.partition_point(|s| s.seconds < t + DT / 2.0);
    &samples[at(start)..at(start + 0.02)]
}

fn line_rms(samples: &[Sample], start: f64) -> f64 {
    let all = cycle(samples, start);
    (all.iter().map(|s| s.line * s.line).sum::<f64>() / all.len() as f64).sqrt()
}

fn mean_torque(samples: &[Sample], start: f64) -> f64 {
    let all = cycle(samples, start);
    all.iter().map(|s| s.torque).sum::<f64>() / all.len() as f64
}

fn peak(samples: &[Sample], of: impl Fn(&Sample) -> f64) -> f64 {
    samples.iter().map(of).fold(0.0, |a, x| x.abs().max(a))
}

/// A média de dois passos vizinhos do instante em que se chega a uma velocidade.
fn seconds_to(samples: &[Sample], speed: f64) -> f64 {
    let at = samples.partition_point(|s| s.speed < speed);
    samples[at].seconds - DT / 2.0
}

#[track_caller]
fn part(what: &str, value: f64, expected: f64, part: f64) {
    println!(
        "{what}: {value:.4} ({expected}) {:+.3} %",
        100.0 * (value / expected - 1.0)
    );
    near(what, value, expected, part * expected.abs());
}

/// Cada instante da referência, com as quatro grandezas. A margem é 0,1 % do maior valor de cada uma:
/// muito menos do que o documento deixa, para se dar por qualquer mudança na conta.
fn follow(samples: &[Sample], reference: &[Sample]) {
    type Read = fn(&Sample) -> f64;
    let all: [(&str, Read); 4] = [
        ("rotação", |s| s.speed),
        ("binário", |s| s.torque),
        ("corrente em L1", |s| s.line),
        ("corrente eficaz", |s| s.rms),
    ];
    for (what, read) in all {
        let most = peak(reference, read);
        let mut worst = (0.0, 0.0);
        // No instante em que o motor passa a triângulo, a corrente salta: não há um só valor.
        for r in reference.iter().filter(|r| r.seconds != 2.0) {
            let at = samples.partition_point(|s| s.seconds < r.seconds - DT / 2.0);
            let off = (read(&samples[at]) - read(r)).abs() / most;
            if off > worst.0 {
                worst = (off, r.seconds);
            }
        }
        println!(
            "{what}: pior desvio {:.3} % aos {} s",
            100.0 * worst.0,
            worst.1
        );
        near(what, worst.0, 0.0, 0.001);
    }
}

#[test]
fn arranque_direto_igual_ao_imc_dol() {
    let mut b = Bench::new();
    b.switch(b.delta, CLOSED);
    let mut samples = b.run(0.1);
    b.switch(b.lines, CLOSED);
    samples.extend(b.run(1.02));
    part(
        "corrente do primeiro ciclo",
        line_rms(&samples, 0.1),
        975.699,
        0.02,
    );
    part(
        "pico da corrente",
        peak(&samples, |s| s.line),
        1598.018,
        0.05,
    );
    part(
        "pico do binário",
        peak(&samples, |s| s.torque),
        586.279,
        0.05,
    );
    for (start, torque) in [
        (0.1, 273.635),
        (0.2, 106.367),
        (0.3, 226.332),
        (0.5, 345.750),
    ] {
        part("binário médio", mean_torque(&samples, start), torque, 0.02);
    }
    part(
        "tempo até 90 %",
        seconds_to(&samples, 0.9 * 150.84378) - 0.1,
        0.412_521,
        0.02,
    );
    part("rotação", samples.last().unwrap().speed, 150.84378, 0.02);
    part("corrente em regime", line_rms(&samples, 1.0), 173.208, 0.02);
    follow(&samples, &reference("imc_dol.csv"));
}

#[test]
fn estrela_triangulo_igual_ao_imc_yd() {
    let mut b = Bench::new();
    b.switch(b.star, CLOSED);
    let mut samples = b.run(0.1);
    b.switch(b.lines, CLOSED);
    samples.extend(b.run(2.0));
    let wye = samples.len();
    b.switch(b.star, OPEN);
    b.switch(b.delta, CLOSED);
    samples.extend(b.run(2.5));
    part(
        "primeiro ciclo em Y",
        line_rms(&samples, 0.1),
        325.668,
        0.02,
    );
    part(
        "primeiro ciclo em Δ",
        line_rms(&samples, 2.0),
        731.457,
        0.02,
    );
    part(
        "pico em Y",
        peak(&samples[..wye], |s| s.line),
        532.898,
        0.05,
    );
    part(
        "pico em Δ",
        peak(&samples[wye + 1..], |s| s.line),
        1282.234,
        0.05,
    );
    part(
        "binário médio em Y",
        mean_torque(&samples, 0.1),
        91.1739,
        0.02,
    );
    part(
        "binário médio em Δ",
        mean_torque(&samples, 2.0),
        172.409,
        0.02,
    );
    part(
        "tempo até 90 %",
        seconds_to(&samples, 0.9 * 150.84366) - 0.1,
        1.932_333,
        0.02,
    );
    part("rotação", samples.last().unwrap().speed, 150.84366, 0.02);
    follow(&samples, &reference("imc_yd.csv"));
}
