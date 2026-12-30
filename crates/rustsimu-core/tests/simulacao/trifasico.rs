//! Trifásico: os ensaios C49 a C55 de `Lote-C-criterios.md`, na bancada.

use crate::comum::bancada::near;
use crate::ondas::{measure, sine, turn, within, Measure};
use rustsimu_core::sim::solver::values::{Circuit, Element::*, Reading, Source::Dc};

const AC: f64 = 0.005;
const PHASE: f64 = 400.0 / 1.732_050_807_568_877_2;
const TIMES: (usize, usize, usize) = (2, 10, 120);

/// Três fases pela ordem pedida, em graus.
fn supply(rms: f64, degrees: [f64; 3]) -> (Circuit, [usize; 3]) {
    let mut c = Circuit::default();
    let nodes = degrees.map(|d| c.node(Some(sine(rms, 50.0, d))));
    (c, nodes)
}

const ABC: [f64; 3] = [0.0, -120.0, 120.0];

fn star(rms: f64, order: [f64; 3], ohms: [f64; 3], neutral: bool) -> [Measure; 4] {
    let (mut c, lines) = supply(rms, order);
    let zero = c.node(Some(Dc(0.0)));
    let center = c.node(None);
    for (line, r) in lines.into_iter().zip(ohms) {
        c.connect(line, center, Resistor(r)).unwrap();
    }
    let wire = if neutral { 1e-6 } else { 1e12 };
    c.connect(center, zero, Resistor(wire)).unwrap();
    measure(&mut c, 50.0, TIMES, |c| {
        [0, 1, 2, 3].map(|i| c.reading(i).unwrap())
    })
}

/// Cada lado, e a corrente da primeira linha.
fn delta(rms: f64, ohms: f64) -> [Measure; 4] {
    let (mut c, [a, b, d]) = supply(rms, ABC);
    for (from, to) in [(a, b), (b, d), (d, a)] {
        c.connect(from, to, Resistor(ohms)).unwrap();
    }
    measure(&mut c, 50.0, TIMES, |c| {
        let [x, y, z] = [0, 1, 2].map(|i| c.reading(i).unwrap());
        let line = Reading {
            volts: x.volts,
            amps: x.amps - z.amps,
        };
        [x, y, z, line]
    })
}

fn total(m: &[Measure]) -> f64 {
    m[..3].iter().map(|m| m.watts).sum()
}

#[test]
fn c49_c50_estrela_e_triangulo() {
    let y = star(PHASE, ABC, [40.0; 3], true);
    for branch in &y[..3] {
        within("fase", branch.volts.rms, 230.940, AC);
        within("linha", branch.amps.rms, 5.7735, AC);
    }
    near("neutro", y[3].amps.rms, 0.0, 1e-5);
    within("estrela", total(&y), 4000.0, AC);
    let d = delta(PHASE, 40.0);
    within("lado", d[0].volts.rms, 400.0, AC);
    within("corrente do lado", d[0].amps.rms, 10.0, AC);
    within("linha", d[3].amps.rms, 17.3205, AC);
    within("triângulo", total(&d), 12000.0, AC);
    within("razão", total(&d) / total(&y), 3.0, AC);
}

#[test]
fn c51_estrela_e_triangulo_equivalentes() {
    within(
        "400 V",
        total(&star(PHASE, ABC, [40.0; 3], false)),
        4000.0,
        AC,
    );
    within("400 V", total(&delta(PHASE, 120.0)), 4000.0, AC);
    // Entre dois terminais, com o terceiro solto: 1 A de 80 V.
    for star in [true, false] {
        let mut c = Circuit::default();
        let (a, b) = (c.node(Some(Dc(80.0))), c.node(Some(Dc(0.0))));
        let (free, center) = (c.node(None), c.node(None));
        let ends = match star {
            true => [(a, center), (b, center), (free, center)],
            false => [(a, b), (b, free), (free, a)],
        };
        let r = if star { 40.0 } else { 120.0 };
        for (from, to) in ends {
            c.connect(from, to, Resistor(r)).unwrap();
        }
        if !star {
            c.connect(center, b, Resistor(1.0)).unwrap();
        }
        c.step(0.001).unwrap();
        let amps = |i| c.reading(i).unwrap().amps;
        let drawn = if star { amps(0) } else { amps(0) - amps(2) };
        within("80 Ω", drawn, 1.0, 0.001);
    }
}

#[test]
fn c52_neutro_interrompido() {
    let ohms = [23.0, 46.0, 46.0];
    let with = star(230.0, ABC, ohms, true);
    within("corrente do neutro", with[3].amps.rms, 5.0, AC);
    let without = star(230.0, ABC, ohms, false);
    within("ponto da estrela", without[3].volts.rms, 57.5, AC);
    near("fase", without[3].volts.degrees, 0.0, 1.0);
    for (branch, volts) in without.iter().zip([172.5, 263.498, 263.498]) {
        within("ramo", branch.volts.rms, volts, AC);
    }
}

#[test]
fn c53_sequencia_de_fases() {
    for (order, turns) in [(ABC, 120.0), ([0.0, 120.0, -120.0], 240.0)] {
        let y = star(PHASE, order, [40.0; 3], true);
        // Quanto L2 vem depois de L1: um terço do período, ou dois se a ordem estiver trocada.
        let lag = turn(y[0].volts.degrees, y[1].volts.degrees).rem_euclid(360.0);
        near(
            "intervalo (ms)",
            lag / 360.0 * 20.0,
            turns / 360.0 * 20.0,
            0.0556,
        );
        within("potência", total(&y), 4000.0, AC);
    }
}

#[test]
fn c54_dois_wattimetros() {
    // 10 A de linha: |Z| = Vf / 10, com o ângulo do fator de potência.
    for power_factor in [1.0, 0.4_f64] {
        let (mut c, lines) = supply(PHASE, ABC);
        let center = c.node(None);
        let z = PHASE / 10.0;
        let reactance = z * (1.0 - power_factor * power_factor).sqrt();
        for line in lines {
            let middle = c.node(None);
            c.connect(line, middle, Resistor(z * power_factor)).unwrap();
            let coil = reactance / (std::f64::consts::TAU * 50.0);
            // Sem reatância, a segunda metade é um fio.
            let rest = if coil > 0.0 {
                Inductor(coil)
            } else {
                Resistor(1e-9)
            };
            c.connect(middle, center, rest).unwrap();
        }
        let line = |c: &Circuit, i: usize| {
            let (r, l) = (c.reading(2 * i).unwrap(), c.reading(2 * i + 1).unwrap());
            (r.volts + l.volts, r.amps)
        };
        let [w1, w3] = measure(&mut c, 50.0, (20, 10, 120), |c| {
            let common = line(c, 1).0;
            [line(c, 0), line(c, 2)].map(|(volts, amps)| Reading {
                volts: volts - common,
                amps,
            })
        });
        let angle = power_factor.acos().to_degrees();
        let expected = |shift: f64| 4000.0 * (angle + shift).to_radians().cos();
        let mut read = [w1.watts, w3.watts];
        read.sort_by(f64::total_cmp);
        near("menor", read[0], expected(30.0), 4000.0 * AC);
        near("maior", read[1], expected(-30.0), 4000.0 * AC);
        within("soma", read[0] + read[1], 6928.20 * power_factor, AC);
        assert_eq!(read[0] < 0.0, power_factor < 0.5);
    }
}

#[test]
fn c55_ponte_trifasica() {
    let (mut c, lines) = supply(PHASE, ABC);
    let (p, n) = (c.node(None), c.node(None));
    let ideal = Diode {
        threshold: 0.0,
        ohms: 1e-6,
    };
    for line in lines {
        c.connect(line, p, ideal).unwrap();
        c.connect(n, line, ideal).unwrap();
    }
    let load = c.connect(p, n, Resistor(100.0)).unwrap();
    let steps = 1200;
    let [out] = measure(&mut c, 50.0, (1, 2, steps), |c| [c.reading(load).unwrap()]);
    within("média", out.volts.mean, 540.19, AC);
    within("pico", out.volts.peak, 400.0 * 2.0_f64.sqrt(), AC);
    // Os máximos num período.
    let mut last = [0.0; 2];
    let mut pulses = 0;
    for _ in 0..steps {
        c.step(0.02 / steps as f64).unwrap();
        let v = c.reading(load).unwrap().volts;
        pulses += usize::from(last[1] > last[0] + 1e-9 && last[1] > v + 1e-9);
        last = [last[1], v];
    }
    assert_eq!(pulses, 6);
}
