//! Ondas na folha: geradores rápidos, díodos em alternada, duas frequências e cargas trifásicas.
//!
//! Os valores esperados saem de integrais feitos aqui ou das contas de `Lote-C-criterios.md`.

use crate::comum::bancada::{near, LAMP};
use crate::ondas::within;
use crate::rede::Net;
use rustsimu_core::model::{Potential, SchematicItem};
use std::f64::consts::{SQRT_2, TAU};

const PWM: i32 = 3032;
const GENERATOR: i32 = 3035;
const RESISTOR: i32 = 1050;
const COIL: i32 = 9000;
const DIODE: i32 = 3016;
const PHASE: i32 = 3027;
const THREE_PHASES: i32 = 3025;
const AC: f64 = 0.005;

fn adjust(net: &mut Net, tag: &str, changes: &[(&'static str, &str)]) {
    for (key, value) in changes {
        net.set(tag, key, value);
    }
}

/// A média e o valor eficaz de uma onda num período, por soma de muitos instantes.
fn integral(wave: impl Fn(f64) -> f64) -> (f64, f64) {
    let n = 200_000;
    let samples = (0..n).map(|i| wave((f64::from(i) + 0.5) / f64::from(n)));
    let (mean, square) = samples.fold((0.0, 0.0), |(a, b), v| (a + v, b + v * v));
    (mean / f64::from(n), (square / f64::from(n)).sqrt())
}

fn short(net: &Net) -> bool {
    let doc = &net.0.pages[0].doc;
    let is_short = |i: &SchematicItem| doc.sim.get(i.id).potential == Potential::ShortCircuit;
    doc.items.iter().any(is_short)
}

#[test]
fn um_pwm_mais_rapido_do_que_o_passo_mostra_o_valor_eficaz() {
    for hz in ["10", "50", "10000"] {
        for ms in [10, 50, 100, 250] {
            let mut net = Net::new(&[
                (PWM, "-G1", "", &[1, 0]),
                (RESISTOR, "-R1", "100", &[1, 0]),
                (LAMP, "-H1", "24 V", &[1, 0]),
                (COIL, "-K1", "24 V", &[1, 0]),
            ]);
            net.0.tick_ms = ms;
            adjust(&mut net, "-G1", &[("amplitude", "24"), ("hz", hz)]);
            for (duty, coil) in [("25", false), ("50", true), ("100", true), ("40", false)] {
                net.set("-G1", "duty", duty);
                let part: f64 = duty.parse::<f64>().unwrap() / 100.0;
                let r = net.pole("-R1");
                within("média", r.volts.dc, 24.0 * part, AC);
                within("eficaz", r.shown_volts(), 24.0 * part.sqrt(), AC);
                within("potência", r.watts(), 5.76 * part, AC);
                assert!(net.0.active("-H1"));
                assert_eq!(net.0.active("-K1"), coil, "{duty} % a {hz} Hz e {ms} ms");
            }
            net.set("-G1", "duty", "0");
            assert!(!net.0.active("-H1") && !net.0.active("-G1"));
        }
    }
}

#[test]
fn um_gerador_lento_continua_a_piscar() {
    let mut net = Net::new(&[(PWM, "-G1", "", &[1, 0]), (LAMP, "-H1", "24 V", &[1, 0])]);
    net.0.tick_ms = 100;
    adjust(&mut net, "-G1", &[("amplitude", "24"), ("hz", "1")]);
    let mut seen = Vec::new();
    for _ in 0..20 {
        net.0.run(1);
        seen.push(net.0.active("-H1"));
    }
    assert_eq!(seen.iter().filter(|on| **on).count(), 10);
}

#[test]
fn meia_onda() {
    let net = Net::new(&[
        (PHASE, "-L1", "", &[1]),
        (3001, "-N1", "", &[0]),
        (DIODE, "-D1", "", &[1, 2]),
        (RESISTOR, "-R1", "100", &[2, 0]),
    ]);
    let wave = |t: f64| (230.0 * SQRT_2 * (TAU * t).sin() - 0.7).max(0.0);
    let (mean, rms) = integral(wave);
    let r = net.pole("-R1");
    within("média", r.volts.dc, mean, AC);
    within("eficaz", r.shown_volts(), rms, AC);
    within("corrente", r.shown_amps(), rms / 100.0, AC);
    within("potência", r.watts(), rms * rms / 100.0, AC);
    assert!(!short(&net));
}

#[test]
fn c26_ponte_de_quatro_diodos() {
    let net = Net::new(&[
        (PHASE, "-L1", "", &[1]),
        (3001, "-N1", "", &[0]),
        (DIODE, "-D1", "", &[1, 2]),
        (DIODE, "-D2", "", &[0, 2]),
        (DIODE, "-D3", "", &[3, 1]),
        (DIODE, "-D4", "", &[3, 0]),
        (RESISTOR, "-R1", "100", &[2, 3]),
        (LAMP, "-H1", "230 V", &[2, 3]),
    ]);
    let wave = |t: f64| ((230.0 * SQRT_2 * (TAU * t).sin()).abs() - 1.4).max(0.0);
    let (mean, rms) = integral(wave);
    let r = net.pole("-R1");
    within("média", r.volts.dc, mean, AC);
    within("eficaz", r.shown_volts(), rms, AC);
    assert!(net.0.active("-H1") && !short(&net));
    // Cada par de díodos conduz metade do tempo.
    let all = net.pole("-R1").amps.dc + net.pole("-H1").amps.dc;
    within("díodo", net.pole("-D1").amps.dc, all / 2.0, AC);
}

#[test]
fn c55_ponte_trifasica_na_folha() {
    let net = Net::new(&[
        (THREE_PHASES, "-G1", "", &[1, 2, 3]),
        (DIODE, "-D1", "", &[1, 4]),
        (DIODE, "-D2", "", &[2, 4]),
        (DIODE, "-D3", "", &[3, 4]),
        (DIODE, "-D4", "", &[5, 1]),
        (DIODE, "-D5", "", &[5, 2]),
        (DIODE, "-D6", "", &[5, 3]),
        (RESISTOR, "-R1", "100", &[4, 5]),
    ]);
    let mut net = net;
    net.set("-G1", "rms", "230.940107675850");
    // 540,19 V dos díodos ideais, menos a queda dos dois que conduzem.
    within("média", net.pole("-R1").volts.dc, 540.19 - 1.4, AC);
    assert!(!short(&net));
}

#[test]
fn duas_frequencias_no_mesmo_circuito() {
    // Em série: os quadrados dos valores eficazes somam-se.
    let mut net = Net::new(&[
        (GENERATOR, "-G1", "", &[1, 2]),
        (GENERATOR, "-G2", "", &[2, 0]),
        (RESISTOR, "-R1", "50", &[1, 3]),
        (RESISTOR, "-R2", "50", &[3, 0]),
    ]);
    adjust(&mut net, "-G1", &[("amplitude", "30"), ("hz", "50")]);
    adjust(&mut net, "-G2", &[("amplitude", "40"), ("hz", "60")]);
    let expected = 50.0 / SQRT_2 / 2.0;
    within("eficaz", net.pole("-R2").shown_volts(), expected, AC);
    within(
        "potência",
        net.pole("-R2").watts(),
        expected.powi(2) / 50.0,
        AC,
    );
    // À mesma frequência e em fase, somam-se os valores.
    net.set("-G2", "hz", "50");
    let expected = 70.0 / SQRT_2 / 2.0;
    within("em fase", net.pole("-R2").shown_volts(), expected, AC);
    // Um limite corta o seno, e a conta segue a forma da onda.
    net.set("-G1", "high", "10");
    let sine = |t: f64| (TAU * t).sin();
    let (mean, rms) = integral(|t| ((30.0 * sine(t)).min(10.0) + 40.0 * sine(t)) / 2.0);
    within("cortada", net.pole("-R2").shown_volts(), rms, AC);
    within("média", net.pole("-R2").volts.dc, mean, AC);
}

#[test]
fn duas_ondas_iguais_em_paralelo_nao_estao_em_conflito() {
    let mut net = Net::new(&[
        (GENERATOR, "-G1", "", &[1, 0]),
        (GENERATOR, "-G2", "", &[1, 0]),
        (RESISTOR, "-R1", "50", &[1, 0]),
    ]);
    for tag in ["-G1", "-G2"] {
        adjust(&mut net, tag, &[("amplitude", "10"), ("hz", "50")]);
    }
    assert!(net.0.pages[0].doc.sim.electric.conflicts.is_empty());
    within("eficaz", net.pole("-R1").shown_volts(), 10.0 / SQRT_2, AC);
    net.set("-G2", "wave", "square");
    assert_eq!(net.0.pages[0].doc.sim.electric.conflicts.len(), 1);
}

#[test]
fn c49_c50_c52_cargas_trifasicas() {
    let phase = "230.940107675850";
    let mut star = Net::new(&[
        (THREE_PHASES, "-G1", "", &[1, 2, 3]),
        (1051, "-R1", "40", &[1, 2, 3, 0, 0, 0]),
        (3001, "-N1", "", &[0]),
    ]);
    star.set("-G1", "rms", phase);
    within("estrela", star.pole("-R1").shown_volts(), 230.940, AC);
    within("linha", star.pole("-R1").shown_amps(), 5.7735, AC);
    let mut delta = Net::new(&[
        (THREE_PHASES, "-G1", "", &[1, 2, 3]),
        (1051, "-R1", "40", &[1, 2, 3, 2, 3, 1]),
    ]);
    delta.set("-G1", "rms", phase);
    within("triângulo", delta.pole("-R1").shown_volts(), 400.0, AC);
    within("lado", delta.pole("-R1").shown_amps(), 10.0, AC);
    let ratio = delta.pole("-R1").watts() / star.pole("-R1").watts();
    within("Δ/Y", ratio, 3.0, AC);
    let mut open = Net::new(&[
        (THREE_PHASES, "-G1", "", &[1, 2, 3]),
        (RESISTOR, "-R1", "23", &[1, 4]),
        (RESISTOR, "-R2", "46", &[2, 4]),
        (RESISTOR, "-R3", "46", &[3, 4]),
        (RESISTOR, "-R4", "1M", &[4, 0]),
        (3001, "-N1", "", &[0]),
    ]);
    open.set("-G1", "rms", "230");
    for (tag, volts) in [
        ("-R1", 172.5),
        ("-R2", 263.498),
        ("-R3", 263.498),
        ("-R4", 57.5),
    ] {
        within(tag, open.pole(tag).shown_volts(), volts, AC);
    }
    near("fase", open.pole("-R4").volts.im, 0.0, 0.5);
}
