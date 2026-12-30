//! A prova das centrais com sensor de carga e das direções (FS133 a FS136).
//!
//! As contas são as de `circuito_oleo.rs`: a bomba da central dá o que a carga pede, e o doseador da
//! direção dá o óleo que o volante manda.

use crate::circuito_oleo::{
    attach, balance, bridge, end_of, needs_its_motor, opening, pumped, read, reads, rig, root,
    settles, through, value, with, Bar, Drawn, End, Out, Setting,
};
use crate::comum::bancada::{near, Bench};
use crate::ensaio::{regulate, set, PART};
use rustsimu_core::symbols::params::actuators as act;
use rustsimu_core::symbols::params::flow::{CRACKING_PRESSURE, PRESSURE_BAND};
use rustsimu_core::symbols::params::oil_supply as p;
use rustsimu_core::symbols::pneu::alimentacao_oleo::estado_da_central;
use std::f64::consts::TAU;
use End::{Hose, Pump, Shut, Tank};

/// O que uma central tem na ficha.
struct Pack {
    class: &'static str,
    rpm: f64,
    /// A cilindrada e a fuga de P1 e de P2.
    first: [f64; 2],
    second: [f64; 2],
    spring: f64,
}

const WITH_CUTOFF: Pack = Pack {
    class: "HCLS2",
    rpm: 950.0,
    first: [5.3684, 0.0075],
    second: [4.7368, 0.01375],
    spring: 1.05,
};
const LIMITED: Pack = Pack {
    class: "HCLS1",
    rpm: 910.0,
    first: [5.6044, 0.028_333],
    second: [4.5055, 0.003_333],
    spring: 1.17,
};
const VALVE: f64 = 0.5;

/// O que se deve medir com uma válvula e uma carga em P1, e outra carga em P2.
struct Expected {
    p1: f64,
    load: f64,
    flow: f64,
    p2: f64,
    state: u64,
}

impl Pack {
    /// P1 passa por uma válvula, com o sinal de carga logo a seguir a ela.
    fn rig(&self, load: End, second: f64) -> Bench {
        let mut b = rig(self.class, &[("LS", load), ("P2", Hose(second))]);
        bridge(&mut b, "P1", "LS", "8Z1", VALVE, 4);
        b
    }

    /// `load` é a resistência da carga; `None` se estiver parada.
    fn expected(&self, changes: &[Setting], load: Option<f64>, second: f64) -> Expected {
        let v = |key, sheet| value(changes, key, sheet);
        let rpm = v(p::ROTATION, self.rpm);
        let lpm = rpm * v(act::DISPLACEMENT, self.first[0]) / 1000.0;
        let leak = v(act::LEAKAGE, self.first[1]);
        let spring = v(p::SPRING, self.spring) * 10.0;
        let cutoff = self.class == "HCLS2";
        // Sem corte, a bomba tem uma faixa só dela.
        let band = if cutoff {
            v(PRESSURE_BAND, 0.1) * 10.0
        } else {
            1.0
        };
        let max = v(p::MAX_PRESSURE, 6.0) * 10.0;
        let limit = v(p::LOAD_LIMIT, 5.0) * 10.0;
        let part = |p1: f64, signal: f64| {
            let wanted = opening(signal - p1 + spring, band);
            if cutoff {
                wanted.min(opening(max - p1, band))
            } else {
                wanted
            }
        };
        let relief = |bar: f64, opens: f64| opening(bar - opens, 1.0) * through(bar, 0.0, 0.001);
        let [p1, at_load, signal] = balance(|&[p1, at, signal], k| {
            let valve = through(p1, at, VALVE);
            let sensed = through(at, signal, 100.0);
            match k {
                0 => lpm * part(p1, signal) - leak * p1 - valve,
                1 => valve - sensed - load.map_or(0.0, |r| through(at, 0.0, r)),
                _ if cutoff => sensed - 0.0005 * signal,
                _ => sensed - 0.0005 * signal - relief(signal, limit),
            }
        });
        let fixed = rpm * v(p::SECOND_DISPLACEMENT, self.second[0]) / 1000.0;
        let fixed_leak = v(p::SECOND_LEAKAGE, self.second[1]);
        let opens = v(CRACKING_PRESSURE, 5.0) * 10.0;
        let [p2] = balance(|&[p2], _| {
            fixed - fixed_leak * p2 - relief(p2, opens) - through(p2, 0.0, second)
        });
        Expected {
            p1,
            load: at_load,
            flow: through(p1, at_load, VALVE),
            p2,
            state: estado_da_central(part(p1, signal) < 0.98, p2 > opens),
        }
    }

    fn proves(&self, cases: &[(&[Setting], Option<f64>, f64)]) {
        for &(changes, load, second) in cases {
            let mut b = self.rig(load.map_or(Shut, Hose), second);
            with(&mut b, changes);
            let e = self.expected(changes, load, second);
            let what = format!("{} {changes:?}, cargas {load:?} e {second}", self.class);
            let expected = [
                (Bar("P1"), e.p1),
                (Bar("LS"), e.load),
                (Out("P1"), e.flow),
                (Bar("P2"), e.p2),
                (Drawn, e.state as f64),
            ];
            settles(&what, &b, 4000, &expected);
        }
        self.standby_and_returns();
        needs_its_motor(self.class, &[("P2", Hose(1.0))], Out("P2"));
    }

    /// Sem sinal de carga, fica à espera com a pressão da mola; e o óleo dos retornos vai para o
    /// reservatório sem fazer pressão.
    fn standby_and_returns(&self) {
        let mut b = rig(self.class, &[("P1", Hose(1000.0))]);
        for (k, port) in (1..).zip(["T1", "T2", "L1", "L2", "LA1", "LA2"]) {
            attach(&mut b, port, &end_of(port), Pump(3.0, 60.0), k);
        }
        b.run_ms(3000);
        let spring = self.spring * 10.0;
        let waiting = read(&b, Bar("P1"));
        assert!(
            waiting < spring && waiting > spring - 1.1,
            "{}: à espera com {waiting} bar",
            self.class
        );
        for port in ["T1", "T2", "L1", "L2", "LA1", "LA2"] {
            near(port, b.lpm_at(&end_of(port), "P"), -3.0, 0.03);
            reads(self.class, &b, &[(Bar(port), 0.0)]);
        }
    }
}

/// O que é igual nas duas: a rotação, as cilindradas, as fugas, a mola e a bomba de P2.
fn shared_settings() -> Vec<(&'static [Setting], Option<f64>, f64)> {
    let light = Some(0.5);
    vec![
        (&[], light, 1.0),
        (&[], light, 1000.0),
        // A carga pede mais do que a bomba tem, e a carga parada.
        (&[(p::SPRING, 10.0)], light, 1.0),
        (&[(p::SPRING, 0.1)], light, 1.0),
        (&[], None, 1.0),
        (&[(p::ROTATION, 0.0)], light, 1.0),
        (&[(p::ROTATION, 5000.0)], light, 0.05),
        (&[(act::DISPLACEMENT, 0.0)], light, 1.0),
        (&[(act::DISPLACEMENT, 10_000.0)], light, 1.0),
        (&[(act::LEAKAGE, 0.0001)], light, 1.0),
        (&[(act::LEAKAGE, 10.0)], light, 1.0),
        (&[(p::SECOND_DISPLACEMENT, 0.0)], light, 1.0),
        (
            &[(p::SECOND_DISPLACEMENT, 10_000.0), (p::ROTATION, 10.0)],
            light,
            0.001,
        ),
        (&[(p::SECOND_LEAKAGE, 0.0001)], light, 1.0),
        (&[(p::SECOND_LEAKAGE, 10.0)], light, 1.0),
        (&[(CRACKING_PRESSURE, 0.0)], light, 1000.0),
        (&[(CRACKING_PRESSURE, 40.0)], light, 1000.0),
    ]
}

/// FS133. Dá o que a carga pede, e corta à pressão máxima.
#[test]
fn central_com_corte() {
    let mut cases = shared_settings();
    let light = Some(0.5);
    cases.extend::<[(&[Setting], Option<f64>, f64); 6]>([
        (&[(p::MAX_PRESSURE, 0.1)], light, 1.0),
        (&[(p::MAX_PRESSURE, 40.0)], None, 1.0),
        (&[(PRESSURE_BAND, 0.01)], light, 1.0),
        (&[(PRESSURE_BAND, 10.0)], light, 1.0),
        (&[(p::MAX_PRESSURE, 1.5)], light, 1.0),
        (&[(p::TIME, 0.001)], light, 1.0),
    ]);
    WITH_CUTOFF.proves(&cases);
    // Solta-se uma das duas válvulas: a bomba encolhe com a constante de tempo.
    for (time, tick) in [(0.02, 10), (1.0, 10), (10.0, 100)] {
        let mut b = WITH_CUTOFF.rig(Hose(0.1), 1.0);
        set(&mut b, "8Z1", p::RESISTANCE, 8.0);
        bridge(&mut b, "P1", "LS", "8Z2", 1.0, 6);
        // Com a mola e a faixa no máximo, a bomba responde devagar ao que perde na válvula.
        let changes = [
            (p::SPRING, 10.0),
            (PRESSURE_BAND, 10.0),
            (act::LEAKAGE, 0.0001),
        ];
        with(&mut b, &changes);
        with(&mut b, &[(p::TIME, time), (p::MAX_PRESSURE, 40.0)]);
        b.tick_ms = 100;
        b.run_ms((time * 12_000.0) as u64 + 1000);
        b.tick_ms = tick;
        b.switch("8Z2", true);
        b.run_ms((time * 1000.0) as u64);
        let full = 950.0 * 5.3684 / 1000.0;
        let both = (1.0 / (1.0 + 1.0 / 8f64.sqrt())).powi(2);
        let wants = |part: f64, valve: f64| opening(100.0 - valve * (part * full).powi(2), 100.0);
        let after = |seconds: f64| {
            let mut part = root([0.0, 1.0], |part| wants(part, both) - part);
            for _ in 0..10_000 {
                part += (wants(part, 8.0) - part) * seconds / time * 1e-4;
            }
            part * full
        };
        let late = after(time - tick as f64 / 1000.0) - after(time);
        let measured = read(&b, Out("P1"));
        let margin = late.abs() * 1.2 + 0.05;
        near(
            &format!("ao fim de {time} s"),
            measured,
            after(time),
            margin,
        );
    }
}

/// FS134. Como a outra, mas quem limita a pressão é o sinal de carga.
#[test]
fn central_com_sensor_de_carga() {
    let mut cases = shared_settings();
    cases.extend::<[(&[Setting], Option<f64>, f64); 3]>([
        (&[(p::LOAD_LIMIT, 0.0)], None, 1.0),
        (&[(p::LOAD_LIMIT, 40.0)], None, 1.0),
        (&[(p::LOAD_LIMIT, 1.0)], Some(20.0), 1.0),
    ]);
    LIMITED.proves(&cases);
}

/// O caudal, a pressão em P e o sinal de carga de uma direção, com `supply` l/min em P até 100 bar
/// e uma mangueira entre L e R.
fn steered(changes: &[Setting], supply: f64, load: f64) -> [f64; 3] {
    let v = |key, sheet| value(changes, key, sheet);
    let torque = v(act::EXTERNAL_TORQUE, 0.0).abs();
    let opens = opening(torque - 0.2, 1.8);
    if opens == 0.0 {
        return [0.0, 100.0, 0.0];
    }
    let valve = v(p::RESISTANCE, 0.1) / (opens * opens);
    let cm3 = v(act::DISPLACEMENT, 32.0);
    // Um bar num centímetro cúbico, por volta.
    let per_bar = 0.1 * cm3 / TAU;
    let lpm = |speed: f64| speed * cm3 / TAU * 60.0 / 1000.0;
    // A velocidade com que o binário do volante e o do óleo dão certo, se à entrada do doseador
    // houver esta pressão.
    let turns = |enters: &dyn Fn(f64) -> f64| {
        root([0.0, 1000.0], |speed| {
            let leaves = (2.0 * valve + load) * lpm(speed).powi(2);
            torque + (enters(lpm(speed)) - leaves) * per_bar - 0.2 * speed
        })
    };
    // O que a bomba não dá vem do reservatório, pela retenção.
    let from_tank = |flow: f64| -0.2 - 0.001 * (flow - supply).powi(2);
    let by_hand = lpm(turns(&from_tank));
    if by_hand > supply {
        let signal = from_tank(by_hand);
        return [by_hand, signal + valve * supply * supply, signal];
    }
    let flow = |p: f64| lpm(turns(&|flow| p - valve * flow * flow));
    let p = root([-1.0, 100.0], |p| pumped(supply, p, 100.0) - flow(p));
    [flow(p), p, p - valve * flow(p).powi(2)]
}

/// O volante escolhe o lado e quanto passa; sem óleo em P, vira-se à força de braços.
fn steering(class: &str) {
    let bench = |supply: End| {
        let mut b = rig(class, &[("T", Tank), ("LS", Shut)]);
        attach(&mut b, "P", "9ZP", supply, 2);
        bridge(&mut b, "L", "R", "8Z1", 1.0, 4);
        b
    };
    let torque = |t: f64| (act::EXTERNAL_TORQUE, t);
    let cases: &[&[Setting]] = &[
        &[],
        &[torque(0.1)],
        &[torque(1.0)],
        &[torque(10.0)],
        &[torque(-10.0)],
        &[torque(5.0), (act::DISPLACEMENT, 0.0)],
        &[torque(5.0), (act::DISPLACEMENT, 1000.0)],
        &[torque(5.0), (act::DISPLACEMENT, 10_000.0)],
        &[torque(5.0), (p::RESISTANCE, 1e-6)],
        &[torque(5.0), (p::RESISTANCE, 1000.0)],
    ];
    let expected = |changes: &[Setting], supply: f64| {
        let turned = value(changes, act::EXTERNAL_TORQUE, 0.0);
        let [lpm, bar, signal] = steered(changes, supply, 1.0);
        let (to, state) = match turned {
            t if t.abs() <= 0.2 => ("R", 0.0),
            t if t < 0.0 => ("L", 1.0),
            _ => ("R", 2.0),
        };
        let p = if supply > 0.0 { bar } else { signal };
        [
            (Out(to), lpm),
            (Bar("P"), p),
            (Bar("LS"), signal),
            (Drawn, state),
        ]
    };
    for &changes in cases {
        let mut b = bench(Pump(6.0, 100.0));
        with(&mut b, changes);
        settles(
            &format!("{class} {changes:?}"),
            &b,
            2000,
            &expected(changes, 6.0),
        );
        // Sem óleo em P, o que há é a força no volante.
        let mut b = bench(Shut);
        with(&mut b, changes);
        let [flow, _, _, state] = expected(changes, 0.0);
        settles(
            &format!("{class} à mão {changes:?}"),
            &b,
            2000,
            &[flow, state],
        );
    }
    for turned in [-10.0, 0.0, 3.5, 10.0] {
        let mut b = bench(Pump(6.0, 100.0));
        b.run_ms(500);
        regulate(&mut b, turned);
        b.run_ms(2000);
        let what = format!("{class}, volante com {turned} N·m");
        let expected = expected(&[torque(turned)], 6.0);
        reads(&what, &b, &expected);
        // O que o volante mostra: as voltas que esse óleo pede.
        let rpm = expected[0].1 * 1000.0 / 32.0;
        let shown = b.pages[0].doc.sim.get(b.id_of(PART).1).drive_level_tenths;
        near(&what, f64::from(shown.abs()) / 10.0, rpm, rpm * 0.01 + 0.6);
    }
}

/// FS135.
#[test]
fn direcao_detalhada() {
    steering("HDIRD");
}

/// FS136.
#[test]
fn direcao() {
    steering("HDIRS");
}
