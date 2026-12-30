//! Os transístores, o optoacoplador e a fonte de corrente (FS294 a FS299, RS1083, RS1085 e RS1086),
//! com cada ajuste no mínimo, no valor inicial e no máximo.
//!
//! Os valores esperados saem das fórmulas de [`super::contas`], resolvidas à parte.

use super::contas::{drain, Bipolar, Diode};
use super::ensaio::{lead, set};
use super::passivos::{close, everywhere, pole, text};
use super::semicondutores::{faults, state};
use crate::comum::bancada::{near, Bench};
use rustsimu_core::editing::properties::Change;

const SOURCE: i32 = 3021;
const RESISTOR: i32 = 1050;
const CURRENT: i32 = 1083;
const IGBT: i32 = 1085;
const OPTOCOUPLER: i32 = 1086;
const NPN: i32 = 1091;
const PNP: i32 = 1092;
const JFET_N: i32 = 1093;
const JFET_P: i32 = 1094;
const MOSFET_N: i32 = 1095;
const MOSFET_P: i32 = 1096;

/// O transístor com a fonte G1 e R1 no coletor, e a G2 e R2 na base; o emissor é comum. `main` e
/// `drive` dizem se cada fonte tem o positivo para o lado do transístor.
fn stage(tipo: i32, main: bool, drive: bool) -> Bench {
    let mut b = Bench::new(1);
    b.native(SOURCE, "-G1", (60, 60));
    b.native(SOURCE, "-G2", (60, 210));
    b.native(RESISTOR, "-R1", (150, 48));
    b.native(RESISTOR, "-R2", (120, 180));
    b.native(tipo, "-V1", (201, 120));
    let [collector, base, emitter] = match tipo {
        NPN | PNP => ["C", "B", "E"],
        IGBT => ["C", "G", "E"],
        _ => ["D", "G", "S"],
    };
    let ends = |plus: bool| if plus { ["+", "-"] } else { ["-", "+"] };
    let ([hot, back], [push, pull]) = (ends(main), ends(drive));
    lead(&mut b, ("-G1", hot), ("-R1", "R1"), 30);
    lead(&mut b, ("-R1", "R2"), ("-V1", collector), 90);
    lead(&mut b, ("-G1", back), ("-V1", emitter), 150);
    lead(&mut b, ("-G2", push), ("-R2", "R1"), 170);
    lead(&mut b, ("-R2", "R2"), ("-V1", base), 200);
    lead(&mut b, ("-G2", pull), ("-V1", emitter), 204);
    b
}

fn feed(b: &mut Bench, (volts, ohms): (f64, f64), (drive, gate): (f64, f64)) {
    set(b, "-G1", "volts", volts);
    set(b, "-R1", "ohms", ohms);
    set(b, "-G2", "volts", drive);
    set(b, "-R2", "ohms", gate);
}

/// O mesmo com 12 V por 1 kΩ, para as avarias.
fn stage_of_12_v(mut b: Bench) -> Bench {
    feed(&mut b, (12.0, 1000.0), (0.0, 1000.0));
    b
}

/// A corrente do coletor ou do dreno, em cada formato e a cada ritmo. `sign` é −1 num P.
fn carries(what: &str, b: &Bench, sign: f64, amps: f64) {
    everywhere(b, 100, |how, b| {
        let what = format!("{what}, {how}");
        let read = pole(b, "-V1").amps.dc;
        near(&what, read, sign * amps, 1e-7 + 0.005 * amps);
        assert_eq!(b.active("-V1"), amps > 1e-5, "{what}");
    });
}

fn bipolar(tipo: i32, gain: f64) {
    let n = tipo == NPN;
    let sign = if n { 1.0 } else { -1.0 };
    let mut b = stage(tipo, n, n);
    let start = Bipolar {
        gain,
        reverse: 1.0,
        saturation: 8.81138e-14,
        early: 64.0,
    };
    let mut check = |what: &str, t: Bipolar| {
        for (key, value) in [
            ("gain", t.gain),
            ("reverse_gain", t.reverse),
            ("saturation", t.saturation),
            ("early", t.early),
        ] {
            set(&mut b, "-V1", key, value);
        }
        // Na zona ativa, em saturação e com a base sem tensão.
        for (drive, rb) in [(5.0, 1e6), (5.0, 1e4), (0.0, 1e4)] {
            let (main, base) = ((12.0, 1000.0), (drive, rb));
            feed(&mut b, main, base);
            let amps = t.collector(main, base);
            carries(&format!("{what}, {drive} V por {rb} Ω"), &b, sign, amps);
        }
    };
    check("inicial", start);
    for gain in [0.1, 1000.0] {
        check("ganho", Bipolar { gain, ..start });
    }
    for reverse in [0.1, 1000.0] {
        check("ganho inverso", Bipolar { reverse, ..start });
    }
    for saturation in [1e-16, 1e-3] {
        check(
            "saturação",
            Bipolar {
                saturation,
                ..start
            },
        );
    }
    for early in [1.0, 1000.0] {
        check("Early", Bipolar { early, ..start });
    }
    faults(&stage_of_12_v(stage(tipo, n, n)), 12.0 / 1000.0);
}

#[test]
fn transistor_npn() {
    bipolar(NPN, 120.0);
}

#[test]
fn transistor_pnp() {
    bipolar(PNP, 230.0);
}

/// `gate` é a tensão inversa na porta, sem sinal.
fn jfet(tipo: i32, start: (f64, f64, f64), thresholds: [f64; 3]) {
    let n = tipo == JFET_N;
    let sign = if n { 1.0 } else { -1.0 };
    let mut b = stage(tipo, n, !n);
    let mut check = |(threshold, beta, lambda): (f64, f64, f64)| {
        set(&mut b, "-V1", "threshold", threshold);
        set(&mut b, "-V1", "beta", beta);
        set(&mut b, "-V1", "lambda", lambda);
        for gate in [0.0, 1.0, 5.0] {
            let main = (24.0, 1000.0);
            feed(&mut b, main, (gate, 1000.0));
            let amps = drain(beta, threshold.abs() - gate, lambda, main);
            let what = format!("Vth {threshold}, β {beta}, λ {lambda}, porta {gate}");
            carries(&what, &b, sign, amps);
        }
    };
    let (_, beta, lambda) = start;
    check(start);
    thresholds
        .into_iter()
        .for_each(|threshold| check((threshold, beta, lambda)));
    [1e-6, 1e-1]
        .into_iter()
        .for_each(|beta| check((start.0, beta, lambda)));
    [1e-6, 1e-1]
        .into_iter()
        .for_each(|lambda| check((start.0, beta, lambda)));
    faults(&stage_of_12_v(stage(tipo, n, !n)), 12.0 / 1000.0);
}

#[test]
fn jfet_canal_n() {
    jfet(JFET_N, (-3.0, 1.304e-3, 2.25e-3), [-20.0, -3.0, 0.0]);
}

#[test]
fn jfet_canal_p() {
    jfet(JFET_P, (2.5, 1.271e-3, 0.04), [0.0, 2.5, 20.0]);
}

fn mosfet(tipo: i32, start: (f64, f64)) {
    let n = tipo == MOSFET_N;
    let sign = if n { 1.0 } else { -1.0 };
    let mut b = stage(tipo, n, n);
    let mut check = |threshold: f64, ohms: f64, gate: f64| {
        set(&mut b, "-V1", "threshold", threshold);
        set(&mut b, "-V1", "on_ohms", ohms);
        set(&mut b, "-V1", "gate_volts", gate);
        let over = gate.max(threshold + 0.5) - threshold;
        let beta = 1.0 / (ohms * over);
        for drive in [0.0, threshold - 0.1, threshold + over / 4.0, gate, 20.0] {
            let main = (24.0, 100.0);
            feed(&mut b, main, (drive, 1000.0));
            let amps = drain(beta / 2.0, drive - threshold, 0.0, main);
            let what = format!("Vth {threshold}, {ohms} Ω a {gate} V, porta {drive}");
            carries(&what, &b, sign, amps);
        }
    };
    let (threshold, ohms) = start;
    check(threshold, ohms, 10.0);
    [0.5, 10.0]
        .into_iter()
        .for_each(|threshold| check(threshold, ohms, 10.0));
    [0.001, 100.0]
        .into_iter()
        .for_each(|ohms| check(threshold, ohms, 10.0));
    [1.0, 20.0]
        .into_iter()
        .for_each(|gate| check(threshold, ohms, gate));
    faults(&stage_of_12_v(stage(tipo, n, n)), 12.0 / 1000.0);
    // Ao contrário, conduz o díodo de corpo, mesmo com a porta fechada.
    let mut b = stage(tipo, !n, n);
    feed(&mut b, (24.0, 1000.0), (0.0, 1000.0));
    let body = Diode {
        volts: 0.9,
        amps: 1.0,
        saturation: 1e-12,
        ohms: 0.0,
    };
    carries("díodo de corpo", &b, -sign, body.through(24.0, 1000.0));
}

#[test]
fn mosfet_canal_n() {
    mosfet(MOSFET_N, (3.0, 0.07));
}

#[test]
fn mosfet_canal_p() {
    mosfet(MOSFET_P, (3.0, 10.0));
}

#[test]
fn igbt() {
    let mut b = stage(IGBT, true, true);
    // Com a corrente nominal e a porta toda aberta, a queda é a da ficha.
    let mut check = |threshold: f64, volts: f64, amps: f64, gate: f64| {
        set(&mut b, "-V1", "threshold", threshold);
        set(&mut b, "-V1", "on_volts", volts);
        set(&mut b, "-V1", "on_amps", amps);
        set(&mut b, "-V1", "gate_volts", gate);
        let open = gate.max(threshold + volts + 0.5);
        let what = format!("Vth {threshold}, {volts} V a {amps} A, porta {gate}");
        feed(&mut b, (24.0, (24.0 - volts) / amps), (open, 1000.0));
        carries(&what, &b, 1.0, amps);
        everywhere(&b, 100, |how, b| close(how, pole(b, "-V1").volts.dc, volts));
        feed(&mut b, (24.0, 1000.0), (threshold - 0.1, 1000.0));
        carries(&format!("{what}, fechado"), &b, 1.0, 0.0);
    };
    check(5.5, 1.8, 20.0, 15.0);
    [0.5, 10.0]
        .into_iter()
        .for_each(|threshold| check(threshold, 1.8, 20.0, 15.0));
    [0.5, 5.0]
        .into_iter()
        .for_each(|volts| check(5.5, volts, 20.0, 15.0));
    [0.1, 1000.0]
        .into_iter()
        .for_each(|amps| check(5.5, 1.8, amps, 15.0));
    [5.0, 20.0]
        .into_iter()
        .for_each(|gate| check(5.5, 1.8, 20.0, gate));
    faults(&stage_of_12_v(stage(IGBT, true, true)), 12.0 / 1000.0);
    // Ao contrário só conduz com o díodo.
    let mut b = stage(IGBT, false, true);
    feed(&mut b, (24.0, 1000.0), (0.0, 1000.0));
    carries("sem díodo", &b, 1.0, 0.0);
    set(&mut b, "-V1", "diode", 1.0);
    let body = Diode {
        volts: 0.9,
        amps: 1.0,
        saturation: 1e-12,
        ohms: 0.0,
    };
    carries("com díodo", &b, -1.0, body.through(24.0, 1000.0));
    b.run(3);
    assert!(state(&b, "-V1").glow[0] > 0);
}

/// Os dois lados, cada um com a sua fonte e sem nada em comum.
fn isolated() -> Bench {
    let mut b = Bench::new(1);
    b.native(SOURCE, "-G1", (60, 60));
    b.native(SOURCE, "-G2", (240, 60));
    b.native(RESISTOR, "-R1", (90, 30));
    b.native(RESISTOR, "-R2", (210, 30));
    b.native(OPTOCOUPLER, "-V1", (150, 90));
    lead(&mut b, ("-G1", "+"), ("-R1", "R1"), 18);
    lead(&mut b, ("-R1", "R2"), ("-V1", "A"), 70);
    lead(&mut b, ("-G1", "-"), ("-V1", "K"), 120);
    lead(&mut b, ("-G2", "+"), ("-R2", "R1"), 18);
    lead(&mut b, ("-R2", "R2"), ("-V1", "C"), 76);
    lead(&mut b, ("-G2", "-"), ("-V1", "E"), 126);
    b
}

#[test]
fn optoacoplador() {
    let start = isolated();
    let check = |volts: f64, milliamps: f64, transfer: f64| {
        let mut b = start.reopened("toml");
        set(&mut b, "-V1", "ref_volts", volts);
        set(&mut b, "-V1", "ref_amps", milliamps);
        set(&mut b, "-V1", "transfer", transfer);
        // O LED no ponto da ficha, e a saída com metade da tensão.
        let amps = milliamps / 1e3;
        let out = amps * transfer / 100.0;
        feed(&mut b, (2.0 * volts, volts / amps), (24.0, 12.0 / out));
        everywhere(&b, 100, |how, b| {
            let what = format!("{volts} V, {milliamps} mA, {transfer} %, {how}");
            close(&what, pole(b, "-R1").amps.dc, amps);
            close(&what, pole(b, "-V1").amps.dc, out);
            close(&what, pole(b, "-V1").volts.dc, 12.0);
            assert!(state(b, "-V1").glow[0] > 0 && b.active("-V1"));
        });
    };
    check(1.2, 10.0, 100.0);
    [0.1, 100.0]
        .into_iter()
        .for_each(|volts| check(volts, 10.0, 100.0));
    [1.0, 10_000.0]
        .into_iter()
        .for_each(|amps| check(1.2, amps, 100.0));
    [1.0, 1000.0]
        .into_iter()
        .for_each(|transfer| check(1.2, 10.0, transfer));

    // Sem luz, a saída está aberta, e com ela em curto-circuito o LED continua a acender.
    let mut b = start.reopened("toml");
    feed(&mut b, (0.0, 380.0), (24.0, 1000.0));
    b.run(3);
    near("às escuras", pole(&b, "-R2").amps.dc, 0.0, 1e-6);
    feed(&mut b, (5.0, 380.0), (24.0, 1000.0));
    for (fault, led, out) in [("open", 0.0, 0.0), ("shorted", 10e-3, 24e-3)] {
        let mut b = b.reopened("toml");
        b.change("-V1", Change::Fault(fault, true));
        everywhere(&b, 100, |how, b| {
            let what = format!("{fault}, {how}");
            near(&what, pole(b, "-R1").amps.dc, led, 1e-6 + 0.005 * led);
            near(&what, pole(b, "-R2").amps.dc, out, 1e-6 + 0.005 * out);
        });
    }
}

#[test]
fn fonte_de_corrente() {
    let mut b = Bench::new(1);
    b.native(CURRENT, "-G1", (60, 60));
    b.native(RESISTOR, "-R1", (120, 60));
    b.wire(("-G1", "+"), ("-R1", "R1"));
    b.wire(("-G1", "−"), ("-R1", "R2"));
    let mut check = |milliamps: f64, limit: f64, ohms: f64| {
        set(&mut b, "-G1", "amps", milliamps);
        set(&mut b, "-G1", "limit", limit);
        set(&mut b, "-R1", "ohms", ohms);
        let wanted = milliamps / 1e3 * ohms;
        let volts = wanted.clamp(-limit, limit);
        everywhere(&b, 100, |how, b| {
            let what = format!("{milliamps} mA, {limit} V, {ohms} Ω, {how}");
            close(&what, pole(b, "-R1").volts.dc, volts);
            close(&what, pole(b, "-R1").amps.dc, volts / ohms);
            let warned = text(b, "-G1").contains("limite de tensão atingido");
            assert_eq!(warned, wanted.abs() > limit, "{what}");
        });
    };
    check(10.0, 24.0, 1000.0);
    check(10.0, 24.0, 10_000.0);
    check(-10_000.0, 24.0, 1.0);
    check(10_000.0, 24.0, 1.0);
    check(10.0, 0.1, 1000.0);
    check(1000.0, 400.0, 1000.0);
    check(0.0, 24.0, 1000.0);
    b.run(3);
    set(&mut b, "-G1", "amps", 10.0);
    set(&mut b, "-G1", "limit", 24.0);
    b.change("-G1", Change::Fault("wrong_current", true));
    for wrong in [-10_000.0, 0.0, 10_000.0] {
        set(&mut b, "-G1", "fault_amps", wrong);
        set(&mut b, "-R1", "ohms", 1.0);
        everywhere(&b, 100, |how, b| {
            close(how, pole(b, "-R1").amps.dc, wrong / 1e3)
        });
    }
    b.change("-G1", Change::Fault("open", true));
    everywhere(&b, 100, |how, b| close(how, pole(b, "-R1").amps.dc, 0.0));
    b.change("-G1", Change::Fault("open", false));
    set(&mut b, "-G1", "enabled", 0.0);
    everywhere(&b, 100, |how, b| close(how, pole(b, "-R1").amps.dc, 0.0));
}
