//! Energia, tempo e frequência: os ensaios C11 a C20 e C58 de `Lote-C-criterios.md`, na bancada.
//!
//! Os valores esperados são os do documento ou os das fórmulas escritas ao lado. A margem em
//! transitórios e em alternada é de 0,5 %, e de 1° na fase.

use crate::comum::bancada::near;
use crate::ondas::{measure, sine, turn, within};
use rustsimu_core::sim::solver::values::{Circuit, Element::*, Error, Reading, Source::Dc};

const AC: f64 = 0.005;

/// Uma malha: a fonte e os ramos em série, do ponto quente para o zero.
fn series(
    source: rustsimu_core::sim::solver::values::Source,
    parts: &[rustsimu_core::sim::solver::values::Element],
) -> Circuit {
    let mut c = Circuit::default();
    let mut from = c.node(Some(source));
    for (i, part) in parts.iter().enumerate() {
        let to = c.node((i + 1 == parts.len()).then_some(Dc(0.0)));
        c.connect(from, to, *part).unwrap();
        from = to;
    }
    c
}

fn run(c: &mut Circuit, seconds: f64, steps: usize) {
    for _ in 0..steps {
        c.step(seconds / steps as f64).unwrap();
    }
}

fn at(c: &Circuit, branch: usize) -> Reading {
    c.reading(branch).unwrap()
}

#[test]
fn c11_condensadores_em_serie_e_em_paralelo() {
    let mut c = series(
        Dc(12.0),
        &[Resistor(1000.0), Capacitor(10e-6), Capacitor(20e-6)],
    );
    run(&mut c, 0.2, 2000);
    within("10 µF", at(&c, 1).volts, 8.0, AC);
    within("20 µF", at(&c, 2).volts, 4.0, AC);
    near("carga", at(&c, 1).volts * 10e-6, 80e-6, 80e-6 * AC);
    near("carga", at(&c, 2).volts * 20e-6, 80e-6, 80e-6 * AC);
    let mut c = Circuit::default();
    let (a, b, z) = (c.node(Some(Dc(12.0))), c.node(None), c.node(Some(Dc(0.0))));
    c.connect(a, b, Resistor(1000.0)).unwrap();
    c.connect(b, z, Capacitor(10e-6)).unwrap();
    c.connect(b, z, Capacitor(20e-6)).unwrap();
    // A constante de tempo é a dos 30 µF juntos.
    run(&mut c, 0.03, 300);
    within("τ", at(&c, 1).volts, 12.0 * (1.0 - (-1.0_f64).exp()), AC);
    run(&mut c, 0.6, 3000);
    let charge = at(&c, 1).volts * 10e-6 + at(&c, 2).volts * 20e-6;
    near("carga total", charge, 360e-6, 360e-6 * AC);
}

#[test]
fn c12_carga_rc_e_energia() {
    let mut c = series(Dc(10.0), &[Resistor(1000.0), Capacitor(100e-6)]);
    let (mut given, mut lost) = (0.0, 0.0);
    let dt = 0.0005;
    for step in 1..=2000 {
        let before = at(&c, 0).amps;
        c.step(dt).unwrap();
        // A corrente em t = 0 é a inicial, 10 mA, e não a de antes do degrau.
        let mean = (if step == 1 { 0.01 } else { before } + at(&c, 0).amps) / 2.0;
        given += 10.0 * mean * dt;
        lost += 1000.0 * mean * mean * dt;
        match step {
            200 => within("1 τ", at(&c, 1).volts, 6.32121, AC),
            1000 => within("5 τ", at(&c, 1).volts, 9.93262, AC),
            _ => {}
        }
    }
    near("energia", c.stored(), 5e-3, 5e-3 * AC);
    near("conservação", given - lost - c.stored(), 0.0, given * 0.01);
}

#[test]
fn c13_descarga_rc_sem_salto() {
    let mut c = Circuit::default();
    let (a, b) = (c.node(None), c.node(None));
    let r = c.connect(a, b, Resistor(1000.0)).unwrap();
    let cap = c.connect(a, b, Capacitor(100e-6)).unwrap();
    c.charge(cap, 10.0).unwrap();
    c.step(1e-6).unwrap();
    within("sem salto", at(&c, cap).volts, 10.0, 1e-4);
    within("corrente inicial", at(&c, cap).amps, -0.01, 1e-4);
    run(&mut c, 0.1 - 1e-6, 100);
    within("1 τ", at(&c, r).volts, 3.67879, AC);
    assert_eq!(c.charge(r, 1.0), Err(Error::InvalidValue));
}

#[test]
fn c14_carga_rl() {
    let mut c = series(Dc(10.0), &[Resistor(100.0), Inductor(0.1)]);
    run(&mut c, 0.001, 100);
    within("1 τ", at(&c, 1).amps, 0.063212, AC);
    run(&mut c, 0.01, 1000);
    within("limite", at(&c, 1).amps, 0.1, AC);
    near("energia", c.stored(), 0.5e-3, 0.5e-3 * AC);
}

#[test]
fn c15_bobinas_em_serie_e_em_paralelo() {
    let mut c = series(Dc(1.0), &[Inductor(0.01), Inductor(0.02)]);
    c.step(1e-4).unwrap();
    within("30 mH", at(&c, 0).amps, 1e-4 / 0.03, AC);
    let mut c = Circuit::default();
    let (a, z) = (c.node(Some(Dc(1.0))), c.node(Some(Dc(0.0))));
    c.connect(a, z, Inductor(0.01)).unwrap();
    c.connect(a, z, Inductor(0.02)).unwrap();
    c.step(1e-4).unwrap();
    let total = at(&c, 0).amps + at(&c, 1).amps;
    within("6,6667 mH", total, 1e-4 / (0.02 / 3.0), AC);
}

#[test]
fn c16_filtro_rc() {
    let mut c = series(
        sine(1.0, 159.155, 0.0),
        &[Resistor(1000.0), Capacitor(1e-6)],
    );
    let [r, cap] = measure(&mut c, 159.155, (10, 10, 100), |c| [at(c, 0), at(c, 1)]);
    for (wave, degrees) in [(cap.volts, -45.0), (r.volts, 45.0)] {
        within("ganho", wave.rms, 0.5_f64.sqrt(), AC);
        near("fase", wave.degrees, degrees, 1.0);
        near("dB", 20.0 * wave.rms.log10(), -3.0103, 0.05);
    }
}

#[test]
fn c17_ressonancia_em_serie() {
    let parts = [Resistor(10.0), Inductor(0.1), Capacitor(10e-6)];
    let amps = |hz: f64| {
        let mut c = series(sine(1.0, hz, 0.0), &parts);
        measure(&mut c, hz, (40, 10, 100), |c| {
            [at(c, 0), at(c, 1), at(c, 2)]
        })
    };
    let [r, l, cap] = amps(159.155);
    within("corrente", r.amps.rms, 0.1, AC);
    near("fase", r.amps.degrees, 0.0, 1.0);
    within("bobina", l.volts.rms, 10.0, AC);
    within("condensador", cap.volts.rms, 10.0, AC);
    let opposed = turn(l.volts.degrees, cap.volts.degrees).abs();
    near("oposição", opposed, 180.0, 1.0);
    // Varrimento: |Z| = √(R² + (ωL − 1/ωC)²).
    for hz in [100.0, 140.0, 150.0, 170.0, 200.0, 250.0] {
        let w = std::f64::consts::TAU * hz;
        let expected = 1.0 / 10.0_f64.hypot(w * 0.1 - 1.0 / (w * 10e-6));
        within(&format!("{hz} Hz"), amps(hz)[0].amps.rms, expected, AC);
    }
}

#[test]
fn c18_ressonancia_em_paralelo() {
    let mut c = Circuit::default();
    let hz = 159.155;
    let a = c.node(Some(sine(1.0, hz, 0.0)));
    let z = c.node(Some(Dc(0.0)));
    for part in [Resistor(1000.0), Inductor(0.1), Capacitor(10e-6)] {
        c.connect(a, z, part).unwrap();
    }
    // Uma bobina ideal ligada quando a tensão passa por zero guarda para sempre a corrente
    // contínua do arranque. Começa-se em regime: no zero da tensão, a corrente está no mínimo.
    c.charge(1, -0.01 * 2.0_f64.sqrt()).unwrap();
    let total = |c: &Circuit| Reading {
        volts: at(c, 0).volts,
        amps: (0..3).map(|i| at(c, i).amps).sum(),
    };
    let [l, cap, all] = measure(&mut c, hz, (10, 10, 100), |c| {
        [at(c, 1), at(c, 2), total(c)]
    });
    within("bobina", l.amps.rms, 0.01, AC);
    within("condensador", cap.amps.rms, 0.01, AC);
    within("fonte", all.amps.rms, 0.001, AC);
}

#[test]
fn c19_amortecimento() {
    let w0 = 1000.0_f64;
    for r in [20.0, 200.0, 400.0] {
        let mut c = series(Dc(1.0), &[Resistor(r), Inductor(0.1), Capacitor(10e-6)]);
        let (mut peak, dt) = (0.0_f64, 1e-5);
        for step in 1..=2000 {
            c.step(dt).unwrap();
            let (t, volts) = (dt * f64::from(step), at(&c, 2).volts);
            let alpha = r / 0.2;
            let expected = if r == 200.0 {
                1.0 - (-w0 * t).exp() * (1.0 + w0 * t)
            } else if r < 200.0 {
                let w = (w0 * w0 - alpha * alpha).sqrt();
                1.0 - (-alpha * t).exp() * ((w * t).cos() + alpha / w * (w * t).sin())
            } else {
                let s = (alpha * alpha - w0 * w0).sqrt();
                let (p, q) = (alpha - s, alpha + s);
                1.0 - (q * (-p * t).exp() - p * (-q * t).exp()) / (q - p)
            };
            near(&format!("{r} Ω aos {t:.5} s"), volts, expected, 0.005);
            peak = peak.max(volts);
        }
        assert_eq!(peak > 1.001, r < 200.0, "{r} Ω: pico de {peak} V");
    }
}

#[test]
fn c20_transformador_ideal() {
    for (swapped, degrees) in [(false, 0.0), (true, 180.0)] {
        let mut c = Circuit::default();
        let a = c.node(Some(sine(120.0, 50.0, 0.0)));
        let z = c.node(Some(Dc(0.0)));
        let (p, q) = (c.node(None), c.node(None));
        let secondary = if swapped { (q, p) } else { (p, q) };
        let t = c.transformer((a, z), secondary, 10.0).unwrap();
        let load = c.connect(p, q, Resistor(12.0)).unwrap();
        let [first, load] = measure(&mut c, 50.0, (1, 10, 100), |c| {
            [c.windings(t).unwrap()[0], at(c, load)]
        });
        within("secundário", load.volts.rms, 12.0, AC);
        within("carga", load.amps.rms, 1.0, AC);
        within("primário", first.amps.rms, 0.1, AC);
        near("fase", turn(load.volts.degrees, degrees), 0.0, 1.0);
        within("potência", first.watts, load.watts, 1e-9);
    }
}

/// Um transformador com fugas é o ideal com duas bobinas: a de fugas, em série, e a de
/// magnetização, em paralelo. Conferido com os fasores de V = jωL₁I₁ + jωM·I₂.
#[test]
fn transformador_com_acoplamento_de_90_por_cento() {
    let (l1, k, ratio, load) = (0.595, 0.9_f64, 3.0, 50.0);
    let mut c = Circuit::default();
    let a = c.node(Some(sine(120.0, 50.0, 90.0)));
    let z = c.node(Some(Dc(0.0)));
    let (m, p, q) = (c.node(None), c.node(None), c.node(None));
    c.connect(a, m, Inductor(l1 * (1.0 - k * k))).unwrap();
    c.connect(m, z, Inductor(l1 * k * k)).unwrap();
    c.transformer((m, z), (p, q), k * ratio).unwrap();
    let r = c.connect(p, q, Resistor(load)).unwrap();
    let [out] = measure(&mut c, 50.0, (60, 5, 200), |c| [at(c, r)]);
    let w = std::f64::consts::TAU * 50.0;
    // Thévenin do secundário: k·V/n e a reatância de fugas ωL₂(1 − k²).
    let leak = w * l1 / (ratio * ratio) * (1.0 - k * k);
    within(
        "secundário",
        out.volts.rms,
        k * 120.0 / ratio * load / load.hypot(leak),
        AC,
    );
}

#[test]
fn c58_o_resultado_estabiliza_ao_reduzir_o_passo() {
    let bridge = |steps: usize| {
        let mut c = Circuit::default();
        let (a, z) = (c.node(None), c.node(None));
        let (p, n) = (c.node(None), c.node(Some(Dc(0.0))));
        c.connect(a, z, Voltage(sine(12.0, 50.0, 0.0))).unwrap();
        let diode = Diode {
            threshold: 0.7,
            ohms: 0.1,
        };
        for (from, to) in [(a, p), (z, p), (n, a), (n, z)] {
            c.connect(from, to, diode).unwrap();
        }
        c.connect(p, n, Capacitor(470e-6)).unwrap();
        c.connect(p, n, Resistor(100.0)).unwrap();
        // A ordem em que os díodos passam a conduzir.
        let (mut events, mut on) = (Vec::new(), [false; 4]);
        let dt = 0.1 / steps as f64;
        for _ in 0..steps {
            c.step(dt).unwrap();
            for (i, on) in on.iter_mut().enumerate() {
                let now = at(&c, i + 1).amps > 1e-6;
                if now != *on {
                    events.push((i, now));
                }
                *on = now;
            }
        }
        (at(&c, 6).volts, events)
    };
    let [_, half, quarter] = [500, 1000, 2000].map(bridge);
    within("ponte filtrada", half.0, quarter.0, AC);
    assert_eq!(half.1, quarter.1);
    assert!(quarter.1.len() > 10);
}

#[test]
fn uma_troca_a_meio_guarda_a_energia() {
    // Uma bobina a 100 mA, com o interruptor a abrir: a corrente segue pelo díodo.
    let mut c = Circuit::default();
    let (a, b, z) = (c.node(Some(Dc(10.0))), c.node(None), c.node(Some(Dc(0.0))));
    let switch = c.connect(a, b, Resistor(1e-3)).unwrap();
    let m = c.node(None);
    c.connect(b, m, Resistor(100.0)).unwrap();
    let coil = c.connect(m, z, Inductor(0.1)).unwrap();
    let diode = c
        .connect(
            z,
            b,
            Diode {
                threshold: 0.7,
                ohms: 1e-3,
            },
        )
        .unwrap();
    run(&mut c, 0.02, 200);
    c.replace(switch, Resistor(1e9)).unwrap();
    c.step(1e-6).unwrap();
    within("não salta", at(&c, coil).amps, 0.1, AC);
    within("pelo díodo", at(&c, diode).amps, 0.1, AC);
    near("sem pico", at(&c, switch).volts, 10.7, 0.01);
    run(&mut c, 0.001, 100);
    // i = (I₀ + 0,7/R) e^(−t/τ) − 0,7/R.
    within(
        "decai",
        at(&c, coil).amps,
        0.107 * (-1.0_f64).exp() - 0.007,
        AC,
    );
}
