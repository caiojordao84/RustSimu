//! Peças que se lembram do que se passou: tirístor, TRIAC, DIAC, unijunção e operacional. São os
//! ensaios C31 a C34 e C58 de `Lote-C-criterios.md`, na bancada, e os que faltavam para as peças
//! que o documento não descreve.

use crate::comum::bancada::near;
use crate::ondas::{measure, sine, within};
use rustsimu_core::sim::solver::values::{
    Amplifier, Circuit, Curve, Element::*, Junction, Latch, Rails, Source::Dc, Unijunction, THERMAL,
};
use std::f64::consts::PI;

const STEP: f64 = 1e-3;

/// Uma junção sem queda que se note: o «modelo ideal» do documento.
fn ideal() -> Junction {
    Junction {
        saturation: 1.0,
        slope: 1e-6,
        breakdown: None,
    }
}

fn gate() -> Junction {
    Junction {
        saturation: 1e-12,
        slope: THERMAL,
        breakdown: None,
    }
}

/// IL = 20 mA e IH = 10 mA, como no documento. A porta dispara com 5 mA.
pub fn thyristor(both: bool) -> Latch {
    Latch {
        on: ideal(),
        gate: Some((gate(), 5e-3)),
        latching: 20e-3,
        holding: 10e-3,
        breakover: 600.0,
        both,
    }
}

#[test]
fn c31_tiristor_engata_e_larga() {
    let mut c = Circuit::default();
    let ground = c.node(Some(Dc(0.0)));
    let [anode, gate] = [c.node(None), c.node(None)];
    let main = c.connect(ground, anode, Current(30e-3)).unwrap();
    // Sem tirístor a conduzir, a corrente passa por aqui: 1 MΩ não a deixa subir sem fim.
    c.connect(anode, ground, Resistor(1e3)).unwrap();
    let pulse = c.connect(ground, gate, Current(0.0)).unwrap();
    let t = c
        .device(&[anode, ground, gate], Curve::Latch(thyristor(false)))
        .unwrap();
    let mut at = |main_amps: f64, gate_amps: f64| {
        c.replace(main, Current(main_amps)).unwrap();
        c.replace(pulse, Current(gate_amps)).unwrap();
        c.step(STEP).unwrap();
        (c.is_fired(t), c.entering(t).unwrap()[0])
    };
    let off = |(fired, amps): (bool, f64)| {
        assert!(!fired);
        assert!(amps.abs() < 1e-6, "{amps}");
    };
    let on = |(fired, amps): (bool, f64), expected: f64| {
        assert!(fired);
        near("corrente principal", amps, expected, 1e-6);
    };
    off(at(30e-3, 0.0));
    // Uma porta fraca não dispara.
    off(at(30e-3, 4e-3));
    on(at(30e-3, 6e-3), 30e-3);
    on(at(30e-3, 0.0), 30e-3);
    on(at(15e-3, 0.0), 15e-3);
    off(at(5e-3, 0.0));
    off(at(15e-3, 0.0));
    // Com 15 mA não chega a engatar.
    on(at(15e-3, 6e-3), 15e-3);
    off(at(15e-3, 0.0));
    // Em sentido inverso nunca conduz.
    off(at(-30e-3, 6e-3));
}

#[test]
fn c32_triac_a_90_graus() {
    // Uma volta tem 2000 passos. A porta recebe um impulso curto no meio de cada semiciclo.
    const STEPS: usize = 2000;
    let dt = 0.02 / STEPS as f64;
    let mut c = Circuit::default();
    let line = c.node(Some(sine(10.0, 50.0, 0.0)));
    let ground = c.node(Some(Dc(0.0)));
    let [middle, gate] = [c.node(None), c.node(None)];
    // 10 Ω dão 1,41 A no pico: o fim do semiciclo a menos de 10 mA dura 0,4°.
    let load = c.connect(line, middle, Resistor(10.0)).unwrap();
    let pulse = c.connect(ground, gate, Current(0.0)).unwrap();
    let t = c
        .device(&[middle, ground, gate], Curve::Latch(thyristor(true)))
        .unwrap();
    let (mut sum, mut squares) = (0.0, 0.0);
    for i in 0..2 * STEPS {
        let half = i % (STEPS / 2);
        let fire = (STEPS / 4..STEPS / 4 + 10).contains(&half);
        c.replace(pulse, Current(if fire { 10e-3 } else { 0.0 }))
            .unwrap();
        c.step(dt).unwrap();
        // Bloqueado antes do disparo, e outra vez depois de a corrente passar por zero.
        if half < STEPS / 4 && half > 2 {
            assert!(!c.is_fired(t), "passo {i}");
        }
        if (STEPS / 4 + 1..STEPS / 2 - 10).contains(&half) {
            assert!(c.is_fired(t), "passo {i}");
        }
        if i >= STEPS {
            let volts = c.reading(load).unwrap().volts;
            sum += volts;
            squares += volts * volts;
        }
    }
    near("média", sum / STEPS as f64, 0.0, 0.01);
    within("eficaz", (squares / STEPS as f64).sqrt(), 7.0711, 5e-3);
}

/// O operacional do C33: ±12 V, com a saída a chegar a ±11 V.
fn amplifier() -> Amplifier {
    Amplifier {
        gain: 1e7,
        input_ohms: 1e9,
        output_ohms: 1.0,
        offset: 0.0,
        rails: Rails::Inside(12.0, -12.0),
        limits: Some([11.0 / 12.0; 2]),
        slew: 1e9,
    }
}

#[test]
fn c33_operacional_inversor() {
    for pins in [false, true] {
        let mut c = Circuit::default();
        let ground = c.node(Some(Dc(0.0)));
        let input = c.node(None);
        let source = c.connect(input, ground, Voltage(Dc(0.0))).unwrap();
        let [minus, out] = [c.node(None), c.node(None)];
        c.connect(input, minus, Resistor(10e3)).unwrap();
        let back = c.connect(out, minus, Resistor(100e3)).unwrap();
        let load = c.connect(out, ground, Resistor(10e3)).unwrap();
        if pins {
            let [plus, less] = [12.0, -12.0].map(|v| c.node(Some(Dc(v))));
            let part = Amplifier {
                rails: Rails::Pins,
                ..amplifier()
            };
            c.device(&[minus, ground, out, plus, less], Curve::Amplifier(part))
                .unwrap();
        } else {
            c.device(&[minus, ground, out, ground], Curve::Amplifier(amplifier()))
                .unwrap();
        }
        for (volts, expected) in [
            (0.2, -2.0),
            (2.0, -11.0),
            (0.2, -2.0),
            (-0.5, 5.0),
            (-3.0, 11.0),
            (0.0, 0.0),
        ] {
            c.replace(source, Voltage(Dc(volts))).unwrap();
            c.step(STEP).unwrap();
            let read = c.reading(load).unwrap().volts;
            // Encostada ao limite, 1 Ω na saída tira-lhe 1,2 mV.
            near("saída", read, expected, 2e-3 * expected.abs().max(0.01));
            // Pela realimentação e pela entrada passa a mesma corrente, no linear e no limite.
            let amps = c.reading(back).unwrap().amps;
            near("realimentação", amps, (expected - volts) / 110e3, 3e-7);
        }
    }
}

#[test]
fn c34_seguidor_e_comparador() {
    let mut c = Circuit::default();
    let ground = c.node(Some(Dc(0.0)));
    let input = c.node(Some(Dc(2.0)));
    let out = c.node(None);
    let load = c.connect(out, ground, Resistor(1e3)).unwrap();
    c.device(&[out, input, out, ground], Curve::Amplifier(amplifier()))
        .unwrap();
    c.step(STEP).unwrap();
    near("seguidor", c.reading(load).unwrap().amps, 2e-3, 1e-7);

    // Saída de 0 a 10 V. A entrada chega por 1 kΩ e a saída por 10 kΩ à entrada +, e a referência é
    // 20/11 V: os limiares são 2 V a subir e 1 V a descer.
    let mut c = Circuit::default();
    let ground = c.node(Some(Dc(0.0)));
    let input = c.node(None);
    let source = c.connect(input, ground, Voltage(Dc(0.0))).unwrap();
    let reference = c.node(Some(Dc(20.0 / 11.0)));
    let [plus, out] = [c.node(None), c.node(None)];
    c.connect(input, plus, Resistor(1e3)).unwrap();
    c.connect(out, plus, Resistor(10e3)).unwrap();
    let load = c.connect(out, ground, Resistor(10e3)).unwrap();
    let part = Amplifier {
        rails: Rails::Inside(10.0, 0.0),
        limits: Some([1.0; 2]),
        ..amplifier()
    };
    c.device(&[reference, plus, out, ground], Curve::Amplifier(part))
        .unwrap();
    for (volts, high) in [
        (0.0, false),
        (1.99, false),
        (2.1, true),
        (1.5, true),
        (1.01, true),
        (0.9, false),
        (1.5, false),
    ] {
        c.replace(source, Voltage(Dc(volts))).unwrap();
        c.step(STEP).unwrap();
        let read = c.reading(load).unwrap().volts;
        near("saída", read, if high { 10.0 } else { 0.0 }, 0.01);
    }
}

#[test]
fn a_saida_de_um_operacional_nao_salta() {
    // 0,5 V/µs: um salto de 5 V na entrada demora 10 µs a passar.
    let mut c = Circuit::default();
    let ground = c.node(Some(Dc(0.0)));
    let input = c.node(None);
    let source = c.connect(input, ground, Voltage(Dc(0.0))).unwrap();
    let out = c.node(None);
    let load = c.connect(out, ground, Resistor(1e4)).unwrap();
    let part = Amplifier {
        slew: 0.5e6,
        ..amplifier()
    };
    c.device(&[out, input, out, ground], Curve::Amplifier(part))
        .unwrap();
    c.step(1e-6).unwrap();
    for (volts, way) in [(5.0, 1.0), (0.0, -1.0)] {
        let start = c.reading(load).unwrap().volts;
        c.replace(source, Voltage(Dc(volts))).unwrap();
        for i in 1..=12 {
            c.step(1e-6).unwrap();
            let expected = start + way * (0.5 * f64::from(i)).min(5.0);
            near("saída", c.reading(load).unwrap().volts, expected, 2e-3);
        }
    }
}

#[test]
fn diac_dispara_nos_dois_sentidos() {
    let part = Latch {
        on: ideal(),
        gate: None,
        latching: 1e-3,
        holding: 0.5e-3,
        breakover: 32.0,
        both: true,
    };
    for side in [1.0, -1.0] {
        let mut c = Circuit::default();
        let ground = c.node(Some(Dc(0.0)));
        let [input, middle] = [c.node(None), c.node(None)];
        let source = c.connect(input, ground, Voltage(Dc(0.0))).unwrap();
        c.connect(input, middle, Resistor(1e3)).unwrap();
        let d = c.device(&[middle, ground], Curve::Latch(part)).unwrap();
        for (volts, fired) in [
            (31.0, false),
            (33.0, true),
            (5.0, true),
            (0.4, false),
            (31.0, false),
        ] {
            c.replace(source, Voltage(Dc(side * volts))).unwrap();
            c.step(STEP).unwrap();
            assert_eq!(c.is_fired(d), fired, "{volts} V");
            let expected = if fired { side * volts / 1e3 } else { 0.0 };
            near("corrente", c.entering(d).unwrap()[0], expected, 1e-7);
        }
    }
}

/// O oscilador de relaxação de um unijunção: 100 kΩ carregam 100 nF até ao ponto de pico.
#[test]
fn unijuncao_oscila_com_o_periodo_da_carga() {
    const OHMS: f64 = 100e3;
    const FARADS: f64 = 100e-9;
    let emitter = Junction {
        saturation: 1e-12,
        slope: THERMAL,
        breakdown: None,
    };
    // Barra de 7 kΩ com 60 % até à base 1.
    let part = Unijunction {
        emitter,
        ohms: [4.2e3, 50.0],
        peak: 5e-6,
        valley: 4e-3,
    };
    let mut c = Circuit::default();
    let ground = c.node(Some(Dc(0.0)));
    let plus = c.node(Some(Dc(20.0)));
    let [e, inner] = [c.node(None), c.node(None)];
    c.connect(plus, e, Resistor(OHMS)).unwrap();
    let charge = c.connect(e, ground, Capacitor(FARADS)).unwrap();
    c.connect(plus, inner, Resistor(2.8e3)).unwrap();
    let u = c
        .device(&[e, inner, ground], Curve::Unijunction(part))
        .unwrap();
    // O pico: os 5 µA do emissor passam na barra e na junção.
    let bar = 2.8e3 * 4.2e3 / 7e3;
    let peak = 20.0 * 0.6 + 5e-6 * bar + THERMAL * (5e-6_f64 / 1e-12).ln_1p();
    let dt = 5e-6;
    let (mut fired, mut starts, mut low, mut high) = (false, vec![], f64::MAX, 0.0_f64);
    for _ in 0..12_000 {
        c.step(dt).unwrap();
        let volts = c.reading(charge).unwrap().volts;
        high = high.max(volts);
        if c.is_fired(u) != fired {
            fired = !fired;
            if fired {
                starts.push(c.seconds());
            } else {
                low = low.min(volts);
            }
        }
    }
    within("pico", high, peak, 5e-3);
    assert!(starts.len() >= 4, "{starts:?}");
    // Carga de `low` a `peak` por 100 kΩ. Perto do pico, a corrente do emissor atrasa um pouco.
    let period = OHMS * FARADS * ((20.0 - low) / (20.0 - peak)).ln();
    let n = starts.len();
    let measured = (starts[n - 1] - starts[1]) / (n - 2) as f64;
    within("período", measured, period, 0.03);
}

/// Um tirístor com carga RL e disparo a 60°: a corrente começa no disparo e apaga-se na extinção.
/// Devolve a tensão média na carga e os instantes em que ligou e desligou.
fn phase_control(steps: usize) -> (f64, Vec<(bool, f64)>) {
    let mut c = Circuit::default();
    let line = c.node(Some(sine(24.0, 50.0, 0.0)));
    let ground = c.node(Some(Dc(0.0)));
    let [cathode, middle, gate] = [c.node(None), c.node(None), c.node(None)];
    let r = c.connect(cathode, middle, Resistor(10.0)).unwrap();
    c.connect(middle, ground, Inductor(20e-3)).unwrap();
    let pulse = c.connect(cathode, gate, Current(0.0)).unwrap();
    let t = c
        .device(&[line, cathode, gate], Curve::Latch(thyristor(false)))
        .unwrap();
    let dt = 0.02 / steps as f64;
    let (mut sum, mut fired, mut events) = (0.0, false, vec![]);
    for i in 0..2 * steps {
        // O impulso dura 1/24 de volta, para a corrente ter tempo de engatar.
        let fire = (steps / 6..steps / 6 + steps / 24).contains(&(i % steps));
        c.replace(pulse, Current(if fire { 10e-3 } else { 0.0 }))
            .unwrap();
        c.step(dt).unwrap();
        if i >= steps {
            sum += c.reading(r).unwrap().amps;
        }
        if c.is_fired(t) != fired {
            fired = !fired;
            events.push((fired, c.seconds()));
        }
    }
    (sum / steps as f64, events)
}

#[test]
fn c58_convergencia_temporal() {
    // O tirístor: a corrente média por integração à parte, i = Î[sen(θ−φ) − sen(α−φ)e^(−(θ−α)/tgφ)].
    let reactance = 2.0 * PI * 50.0 * 20e-3;
    let (impedance, phase) = (10.0_f64.hypot(reactance), (reactance / 10.0).atan());
    let (fire, n) = (PI / 3.0, 200_000);
    let step = (2.0 * PI - fire) / f64::from(n);
    let mut expected = 0.0;
    for i in 1..n {
        let angle = fire + f64::from(i) * step;
        let decay = (-(angle - fire) / phase.tan()).exp();
        let amps = (angle - phase).sin() - (fire - phase).sin() * decay;
        if amps <= 0.0 {
            break;
        }
        expected += amps * step;
    }
    expected *= 24.0 * 2.0_f64.sqrt() / impedance / (2.0 * PI);
    let runs = [480, 960, 1920].map(phase_control);
    for (mean, events) in &runs[1..] {
        within("corrente média", *mean, expected, 5e-3);
        let kinds = |events: &[(bool, f64)]| events.iter().map(|e| e.0).collect::<Vec<_>>();
        assert_eq!(kinds(events), kinds(&runs[0].1));
        assert_eq!(kinds(events), [true, false, true, false]);
        for (a, b) in events.iter().zip(&runs[0].1) {
            near("instante", a.1, b.1, 0.02 / 480.0 * 1.01);
        }
    }

    // RC de 1 ms a carregar de 10 V.
    for (k, dt) in [2e-4, 1e-4, 0.5e-4].into_iter().enumerate() {
        let mut c = Circuit::default();
        let plus = c.node(Some(Dc(10.0)));
        let ground = c.node(Some(Dc(0.0)));
        let middle = c.node(None);
        c.connect(plus, middle, Resistor(1e3)).unwrap();
        let charge = c.connect(middle, ground, Capacitor(1e-6)).unwrap();
        for _ in 0..5 << k {
            c.step(dt).unwrap();
        }
        let volts = c.reading(charge).unwrap().volts;
        within("carga", volts, 10.0 * (1.0 - (-1.0_f64).exp()), 5e-3);
    }

    // Uma ponte com filtro: os dois passos mais finos dão a mesma tensão média.
    let bridge = |steps: usize| {
        let mut c = Circuit::default();
        let [a, b] = [0.0, 180.0].map(|d| c.node(Some(sine(6.0, 50.0, d))));
        let [plus, minus] = [c.node(None), c.node(None)];
        for (from, to) in [(a, plus), (b, plus), (minus, a), (minus, b)] {
            let diode = Diode {
                threshold: 0.7,
                ohms: 0.05,
            };
            c.connect(from, to, diode).unwrap();
        }
        c.connect(plus, minus, Capacitor(1e-3)).unwrap();
        let load = c.connect(plus, minus, Resistor(100.0)).unwrap();
        let [m] = measure(&mut c, 50.0, (20, 5, steps), |c| [c.reading(load).unwrap()]);
        m.volts.mean
    };
    let [_, half, quarter] = [240, 480, 960].map(bridge);
    within("ponte", half, quarter, 5e-3);
}

/// Malhas ao acaso com tirístores, TRIAC, DIAC, unijunções e operacionais: todas têm de ter conta.
#[test]
fn malhas_ao_acaso_com_memoria_assentam() {
    let mut seed = 0x9e37_79b9_7f4a_7c15_u64;
    let mut pick = move |n: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed >> 20) as usize % n
    };
    let mut failed = Vec::new();
    for circuit in 0..200 {
        let mut c = Circuit::default();
        let ground = c.node(Some(Dc(0.0)));
        let volts = [5.0, 12.0, 24.0][pick(3)];
        let line = match pick(3) {
            0 => c.node(Some(sine(volts, 50.0, 0.0))),
            _ => c.node(Some(Dc(volts))),
        };
        let mut nodes = vec![line, ground];
        nodes.extend((0..5).map(|_| c.node(None)));
        for i in 2..nodes.len() {
            for to in [nodes[pick(i)], nodes[pick(nodes.len())]] {
                if to != nodes[i] {
                    let element = match pick(8) {
                        0 => Capacitor(1e-6),
                        1 => Inductor(10e-3),
                        k => Resistor([47.0, 1e3, 1e4][k % 3]),
                    };
                    c.connect(nodes[i], to, element).unwrap();
                }
            }
        }
        for _ in 0..3 {
            // Cada borne tem o seu fio, senão uma junção podia ficar presa a uma fonte ideal.
            let mut pin = || {
                let inner = c.node(None);
                c.connect(nodes[pick(7)], inner, Resistor(1.0)).unwrap();
                inner
            };
            let pins = [pin(), pin(), pin()];
            let real = Junction {
                saturation: 1e-9,
                slope: 0.05,
                breakdown: None,
            };
            let latch = Latch {
                on: real,
                ..thyristor(pick(2) == 1)
            };
            match pick(4) {
                0 => c.device(&pins, Curve::Latch(latch)),
                1 => {
                    let diac = Latch {
                        gate: None,
                        breakover: 8.0,
                        ..latch
                    };
                    c.device(&pins[..2], Curve::Latch(diac))
                }
                2 => {
                    let part = Unijunction {
                        emitter: gate(),
                        ohms: [4.2e3, 50.0],
                        peak: 5e-6,
                        valley: 4e-3,
                    };
                    c.device(&pins, Curve::Unijunction(part))
                }
                _ => {
                    let part = Amplifier {
                        gain: 2e5,
                        input_ohms: 6.3e6,
                        output_ohms: 10.0,
                        slew: 0.5e6,
                        ..amplifier()
                    };
                    c.device(&[pins[0], pins[1], pins[2], ground], Curve::Amplifier(part))
                }
            }
            .unwrap();
        }
        for step in 0..12 {
            if let Err(e) = c.step(STEP) {
                failed.push((circuit, step, e));
                break;
            }
        }
    }
    assert!(failed.is_empty(), "{} sem conta: {failed:?}", failed.len());
}

/// Com todos os bornes presos a fontes não há incógnitas, e a peça continua a ter conta.
#[test]
fn operacional_entre_fontes() {
    let mut c = Circuit::default();
    let [ground, minus, out] = [0.0, 1e-6, 3.0].map(|v| c.node(Some(Dc(v))));
    let part = Curve::Amplifier(amplifier());
    let device = c.device(&[minus, ground, out, ground], part).unwrap();
    for _ in 0..3 {
        c.step(1e-3).unwrap();
        let given = -c.entering(device).unwrap()[2];
        let inner = -1e-6 * amplifier().gain;
        let expected = (inner - 3.0) / amplifier().output_ohms;
        near("corrente", given, expected, 1e-6 + 1e-6 * expected.abs());
    }
}
