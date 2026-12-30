//! Os aparelhos de medida e a sinalização na bancada: C36 a C48 de `Lote-C-criterios.md`.
//!
//! Os valores esperados são os do documento ou os das fórmulas escritas ao lado.

use crate::comum::bancada::near;
use crate::ondas::{measure, sine, within, Wave};
use rustsimu_core::model::network::{BranchReading, Level};
use rustsimu_core::sim::instruments::*;
use rustsimu_core::sim::solver::values::{Circuit, Element, Element::*, Reading, Source::Dc};
use std::f64::consts::{SQRT_2, TAU};

const STILL: f64 = 0.001;
const AC: f64 = 0.005;

/// O que um ensaiador lê entre dois bornes do circuito que `build` monta. Mede-se primeiro sem ele.
fn test(tester: Tester, build: impl Fn(&mut Circuit) -> (usize, usize)) -> (f64, Reading) {
    let mut c = Circuit::default();
    let (a, b) = build(&mut c);
    // Uma entrada de 10 MΩ, para um circuito aberto ter tensão que se leia.
    let input = c.connect(a, b, Resistor(1e7)).unwrap();
    c.step(1e-3).unwrap();
    let before = c.reading(input).unwrap().volts;
    let mut c = Circuit::default();
    let ends = build(&mut c);
    let probe = tester.connect(&mut c, ends).unwrap();
    c.step(1e-3).unwrap();
    (before, probe.reading(&c))
}

fn ohms(tester: Tester, build: impl Fn(&mut Circuit) -> (usize, usize)) -> Shown {
    let (before, reading) = test(tester, build);
    tester.ohms(before, reading)
}

/// Dois bornes livres com estas peças entre eles.
fn between(parts: &[Element]) -> impl Fn(&mut Circuit) -> (usize, usize) + '_ {
    move |c| {
        let ends = (c.node(None), c.node(Some(Dc(0.0))));
        for part in parts {
            c.connect(ends.0, ends.1, *part).unwrap();
        }
        ends
    }
}

fn value(what: &str, shown: Shown, expected: f64, relative: f64) {
    match shown {
        Shown::Value(v) => within(what, v, expected, relative),
        other => panic!("{what}: {other:?}"),
    }
}

const MILLIAMP: Tester = Tester::Current {
    amps: 1e-3,
    limit: 3.0,
};

#[test]
fn c36_o_voltimetro_carrega_o_circuito() {
    let read = |input: Option<f64>| {
        let mut c = Circuit::default();
        let (a, z) = (c.node(Some(Dc(10.0))), c.node(Some(Dc(0.0))));
        let m = c.node(None);
        c.connect(a, m, Resistor(1e7)).unwrap();
        let lower = c.connect(m, z, Resistor(1e7)).unwrap();
        if let Some(ohms) = input {
            c.connect(m, z, Resistor(ohms)).unwrap();
        }
        let mut gauge = Gauge::new(Mode::Mean, 0.1);
        for _ in 0..100 {
            c.step(1e-3).unwrap();
            gauge.add(1e-3, c.reading(lower).unwrap().volts);
        }
        gauge.shown().unwrap()
    };
    within("ideal", read(None), 5.0, STILL);
    within("com 10 MΩ de entrada", read(Some(1e7)), 10.0 / 3.0, STILL);
}

#[test]
fn c37_o_amperimetro_tem_queda() {
    for (shunt, amps) in [(1e-9, 1.0), (0.1, 1.0 / 1.1)] {
        let mut c = Circuit::default();
        let (a, z) = (c.node(Some(Dc(1.0))), c.node(Some(Dc(0.0))));
        let m = c.node(None);
        c.connect(a, m, Resistor(1.0)).unwrap();
        let meter = c.connect(m, z, Resistor(shunt)).unwrap();
        c.step(1e-3).unwrap();
        let r = c.reading(meter).unwrap();
        within("corrente", r.amps, amps, STILL);
        within("queda", r.volts, amps * shunt, STILL);
    }
}

#[test]
fn c38_ohmimetro() {
    let pair = [Resistor(1e3), Resistor(1e3)];
    let (_, reading) = test(MILLIAMP, between(&pair));
    within("tensão de teste", reading.volts, 0.5, STILL);
    value("em paralelo", ohms(MILLIAMP, between(&pair)), 500.0, STILL);
    assert_eq!(ohms(MILLIAMP, between(&[])), Shown::Over);
    // 5 kΩ pediam 5 V.
    assert_eq!(ohms(MILLIAMP, between(&[Resistor(5e3)])), Shown::Over);
    // Com 12 V no circuito através de 1 kΩ, não injeta.
    let live = |c: &mut Circuit| {
        let (a, z) = (c.node(Some(Dc(12.0))), c.node(Some(Dc(0.0))));
        let m = c.node(None);
        c.connect(a, m, Resistor(1e3)).unwrap();
        c.connect(m, z, Resistor(1e3)).unwrap();
        (m, z)
    };
    assert_eq!(ohms(MILLIAMP, live), Shown::Live);
    // Um condensador com carga também não deixa medir.
    let charged = |c: &mut Circuit| {
        let ends = (c.node(None), c.node(Some(Dc(0.0))));
        let cap = c.connect(ends.0, ends.1, Capacitor(1e-5)).unwrap();
        c.charge(cap, 2.0).unwrap();
        ends
    };
    assert_eq!(ohms(MILLIAMP, charged), Shown::Live);
}

/// O da ficha FS308: 9 V com 47 kΩ em série. E as escalas do multímetro, uma por década.
#[test]
fn o_ohmimetro_com_pilha_e_as_escalas() {
    for volts in [0.1, 9.0] {
        for series in [1e3, 47e3, 1e6] {
            let tester = Tester::Battery {
                volts,
                ohms: series,
            };
            for r in [10.0, 1e3, 47e3, 1e6] {
                let what = format!("{volts} V, {series} Ω, {r} Ω");
                value(&what, ohms(tester, between(&[Resistor(r)])), r, STILL);
            }
            assert_eq!(ohms(tester, between(&[])), Shown::Over);
        }
    }
    for (k, amps) in Tester::RANGES.into_iter().enumerate() {
        let tester = Tester::Current { amps, limit: 3.0 };
        let most = 3e3 * 10f64.powi(k as i32);
        let below = ohms(tester, between(&[Resistor(0.9 * most)]));
        value("dentro da escala", below, 0.9 * most, STILL);
        let above = ohms(tester, between(&[Resistor(1.1 * most)]));
        assert_eq!(above, Shown::Over, "{amps} A");
    }
}

#[test]
fn c39_continuidade_e_diodo() {
    let mut buzzer = Continuity::default();
    let mut hear = |r: f64| buzzer.hear(ohms(MILLIAMP, between(&[Resistor(r)])));
    assert_eq!(
        [20.0, 35.0, 50.0, 35.0].map(&mut hear),
        [true, true, false, false]
    );
    let mut c = Continuity::default();
    assert!(!c.hear(Shown::Over) && !c.hear(Shown::Live));
    let diode = |turned: bool| {
        move |c: &mut Circuit| {
            let (a, z) = (c.node(None), c.node(Some(Dc(0.0))));
            let (from, to) = if turned { (z, a) } else { (a, z) };
            let part = Diode {
                threshold: 0.7,
                ohms: 1e-3,
            };
            c.connect(from, to, part).unwrap();
            (a, z)
        }
    };
    let drop = |turned| {
        let (before, reading) = test(MILLIAMP, diode(turned));
        MILLIAMP.drop(before, reading)
    };
    value("direta", drop(false), 0.7, STILL);
    assert_eq!(drop(true), Shown::Over);
}

#[test]
fn c40_valor_eficaz_verdadeiro() {
    // 0 a 10 V, 25 % do período, 100 Hz, dez períodos. Três ritmos, um deles sem número certo de
    // passos por intervalo.
    for dt in [1e-4, 1e-5, 3e-5] {
        let mut gauges =
            [Mode::Mean, Mode::Effective, Mode::Alternating].map(|mode| Gauge::new(mode, 0.1));
        let steps = (0.1003 / dt) as usize;
        for i in 0..steps {
            let t = (i as f64 + 0.5) * dt;
            let volts = if (t * 100.0).fract() < 0.25 {
                10.0
            } else {
                0.0
            };
            gauges.iter_mut().for_each(|g| g.add(dt, volts));
        }
        let expected = [2.5, 5.0, 18.75_f64.sqrt()];
        for (gauge, expected) in gauges.iter().zip(expected) {
            let what = format!("{:?}, {dt} s", gauge.mode);
            within(&what, gauge.shown().unwrap(), expected, AC);
        }
    }
}

/// O valor sai de cada intervalo, seja qual for o passo, e antes do primeiro não há nenhum.
#[test]
fn o_intervalo_do_aparelho_nao_depende_do_passo() {
    for steps in [1, 7, 1000] {
        let mut gauge = Gauge::new(Mode::Mean, 0.5);
        gauge.add(0.25, 8.0);
        assert_eq!(gauge.shown(), None);
        for _ in 0..steps {
            gauge.add(0.25 / f64::from(steps), 4.0);
        }
        near("dois meios", gauge.shown().unwrap(), 6.0, 1e-9);
        for _ in 0..steps {
            gauge.add(10.25 / f64::from(steps), 3.0);
        }
        near("muitos", gauge.shown().unwrap(), 3.0, 1e-9);
    }
    let mut gauge = Gauge::new(Mode::Instant, 100.0);
    gauge.add(0.01, -7.0);
    assert_eq!(gauge.shown(), Some(-7.0));
}

#[test]
fn c41_capacimetro() {
    let test = |leak: Option<f64>| {
        let mut c = Circuit::default();
        let (a, z) = (c.node(None), c.node(Some(Dc(0.0))));
        c.connect(a, z, Capacitor(1e-5)).unwrap();
        if let Some(ohms) = leak {
            c.connect(a, z, Resistor(ohms)).unwrap();
        }
        let tester = Tester::Current {
            amps: 1e-4,
            limit: 3.0,
        };
        let probe = tester.connect(&mut c, (a, z)).unwrap();
        let mut meter = Capacimeter::default();
        while meter.farads(1e-4).is_none() {
            c.step(7e-4).unwrap();
            meter.add(c.seconds(), probe.reading(&c).volts);
            assert!(c.seconds() < 2.0, "nunca chega a 2 V");
        }
        (meter.farads(1e-4).unwrap(), meter.has_other_path())
    };
    let (farads, other) = test(None);
    near("capacidade", farads, 1e-5, 1e-5 * AC);
    assert!(!other);
    // Com 100 kΩ em paralelo, de 1 a 2 V demora RC·ln(9/8) = 117,78 ms.
    let (farads, other) = test(Some(1e5));
    near("com fuga", farads, 1e-4 * (9.0_f64 / 8.0).ln(), 1e-5 * AC);
    assert!(other);
}

const LEVEL: Trigger = Trigger {
    channel: 0,
    level: 0.0,
    edge: Edge::Rising,
    sweep: Sweep::Normal,
    before: 0.0,
};

/// Mostra ao osciloscópio um sinal calculado de `dt` em `dt`.
fn show(scope: &mut Scope, (from, to): (f64, f64), dt: f64, wave: impl Fn(f64) -> [f64; 2]) {
    for i in 0..((to - from) / dt).round() as usize {
        let t = from + i as f64 * dt;
        scope.add(t, wave(t));
    }
}

/// 1 kHz, 2 V de pico e mais 1 V.
fn raised(t: f64) -> [f64; 2] {
    [1.0 + 2.0 * (TAU * 1000.0 * t).sin(), 0.0]
}

#[test]
fn c42_osciloscopio() {
    for (coupling, mean, effective) in [
        (Coupling::Direct, 1.0, 3.0_f64.sqrt()),
        (Coupling::Alternating, 0.0, SQRT_2),
        (Coupling::Ground, 0.0, 0.0),
    ] {
        let channel = Channel {
            coupling,
            probe: 1.0,
        };
        let auto = Trigger {
            sweep: Sweep::Auto,
            level: mean,
            ..LEVEL
        };
        // 0,2 ms por divisão, dez divisões.
        let mut scope = Scope::new([channel, Channel::default()], auto, 2e-3, 250e3);
        show(&mut scope, (0.0, 0.02), 1.7e-6, raised);
        let trace = scope.trace().unwrap();
        let m = trace.measure(&trace.volts[0]);
        near("média", m.mean, mean, 0.005);
        near("eficaz", m.effective, effective, 0.005 * SQRT_2);
        if coupling == Coupling::Ground {
            assert!(!trace.triggered && m.peak_to_peak() == 0.0);
            continue;
        }
        assert!(trace.triggered);
        within("pico a pico", m.peak_to_peak(), 4.0, AC);
        near("máximo", m.most, mean + 2.0, 0.01);
        near("mínimo", m.least, mean - 2.0, 0.01);
        within("frequência", m.hz.unwrap(), 1000.0, AC);
        // Dois períodos no ecrã.
        let screen = trace.step * (trace.volts[0].len() - 1) as f64;
        within("ecrã", screen * m.hz.unwrap(), 2.0, AC);
    }
}

#[test]
fn c43_disparo_e_memoria() {
    let mut scope = Scope::new(Default::default(), LEVEL, 2e-3, 100e3);
    let at_one = Trigger {
        level: 1.0,
        ..LEVEL
    };
    scope.arm(at_one);
    // Um traço parado: o disparo cai sempre no mesmo ponto da onda.
    let mut seen = 0;
    let mut last = None;
    for i in 0..60_000 {
        let t = i as f64 * 1e-6;
        scope.add(t, raised(t));
        if scope.trace() != last.as_ref() {
            last = scope.trace().cloned();
            let trace = last.as_ref().unwrap();
            for quarter in [0.0, 0.25e-3, 0.75e-3, 1.5e-3] {
                let expected = raised(quarter)[0];
                near("no ecrã", trace.at(0, quarter).unwrap(), expected, 0.01);
            }
            seen += 1;
        }
    }
    assert!(seen > 10, "{seen} traços");
    // A +4 V nunca dispara: fica o traço que havia, e nada se inventa.
    let before = scope.trace().cloned();
    scope.arm(Trigger {
        level: 4.0,
        ..LEVEL
    });
    show(&mut scope, (0.06, 0.12), 1e-6, raised);
    assert!(scope.is_waiting());
    assert_eq!(scope.trace().cloned(), before);
    // Uma captura única, com um quarto do ecrã antes do disparo.
    scope.arm(Trigger {
        sweep: Sweep::Single,
        before: 0.25,
        ..at_one
    });
    assert!(scope.is_waiting());
    show(&mut scope, (0.12, 0.13), 1e-6, raised);
    assert!(scope.is_held() && !scope.is_waiting());
    let one = scope.trace().cloned().unwrap();
    near("antes do disparo", one.start, -0.5e-3, one.step);
    let after = one.seconds(one.volts[0].len() - 1);
    near("depois do disparo", after, 1.5e-3, one.step);
    near("no disparo", one.at(0, 0.0).unwrap(), 1.0, 0.01);
    show(&mut scope, (0.13, 0.2), 1e-6, |_| [0.0; 2]);
    assert_eq!(scope.trace(), Some(&one));
}

#[test]
fn c44_dois_canais() {
    let two = |t: f64| [0.0, 250e-6].map(|late| (TAU * 1000.0 * (t - late)).sin());
    let mut scope = Scope::new(Default::default(), LEVEL, 3e-3, 200e3);
    show(&mut scope, (0.0, 0.02), 1.1e-6, two);
    let trace = scope.trace().unwrap();
    near("fase", trace.lead().unwrap(), -90.0, 1.0);
    let difference = trace.measure(&trace.difference());
    within("A − B", difference.most, SQRT_2, AC);
    within("A − B", difference.least, -SQRT_2, AC);
    // Dois cursores nas subidas dos dois canais.
    let cursors = [0.0, 250e-6].map(|t| trace.at(0, t).unwrap() - trace.at(1, t).unwrap());
    near("cursor 1", cursors[0], 1.0, 0.01);
    near("cursor 2", cursors[1], 1.0, 0.01);
    // Com a massa em comum, as duas referências têm de estar no mesmo potencial.
    assert!(Scope::shares_ground(Some(0.0)) && Scope::shares_ground(None));
    assert!(!Scope::shares_ground(Some(5.0)));
}

#[test]
fn c45_ponta_de_prova_e_ritmo_de_amostras() {
    let probe = Channel {
        coupling: Coupling::Direct,
        probe: 10.0,
    };
    near("entrada", probe.input(10.0), 1.0, 1e-12);
    let wave = |t: f64| [10.0 * (TAU * 900.0 * t).sin(), 0.0];
    for (rate, hz, warns) in [(1e3, 100.0, true), (20e3, 900.0, false)] {
        let mut scope = Scope::new([probe, Channel::default()], LEVEL, 0.1, rate);
        show(&mut scope, (0.0, 0.5), 1e-5, wave);
        let trace = scope.trace().unwrap();
        let m = trace.measure(&trace.volts[0]);
        within("frequência que se vê", m.hz.unwrap(), hz, 0.01);
        assert_eq!(trace.undersampled, [warns, false], "{rate}");
        if !warns {
            within("visor", m.most, 10.0, AC);
        }
    }
}

/// Uma medida da bancada como a folha a guarda.
fn branch(volts: Wave, amps: Wave, watts: f64) -> BranchReading {
    let level = |w: Wave| Level {
        dc: w.mean,
        ..Level::ac(w.rms, -w.degrees)
    };
    let reading = BranchReading {
        volts: level(volts),
        amps: level(amps),
        wave: None,
    };
    within("potência pelas amostras", reading.watts(), watts, AC);
    reading
}

#[test]
fn c46_wattimetro() {
    // 100 V e 2 A atrasados de 60°: 25 Ω e 43,30 Ω de reatância a 50 Hz.
    let mut c = Circuit::default();
    let (a, m) = (c.node(Some(sine(100.0, 50.0, 0.0))), c.node(None));
    let z = c.node(Some(Dc(0.0)));
    let load = c.connect(a, m, Resistor(25.0)).unwrap();
    let reactance = 50.0 * (60.0_f64).to_radians().sin();
    c.connect(m, z, Inductor(reactance / (TAU * 50.0))).unwrap();
    let whole = c.connect(a, z, Resistor(1e9)).unwrap();
    let [found] = measure(&mut c, 50.0, (20, 10, 400), |c| {
        let volts = c.reading(whole).unwrap().volts;
        let amps = c.reading(load).unwrap().amps;
        [Reading { volts, amps }]
    });
    let reading = branch(found.volts, found.amps, found.watts);
    let power = Power::of(&reading);
    within("P", power.watts, 100.0, AC);
    within("S", power.apparent, 200.0, AC);
    within("Q", power.reactive, 173.205, AC);
    near("FP", power.factor().unwrap(), 0.5, 0.005);
    let turned = Power::of(&BranchReading {
        amps: reading.amps.scaled(-1.0),
        ..reading
    });
    within("P com a corrente trocada", turned.watts, -100.0, AC);
    near(
        "FP com a corrente trocada",
        turned.factor().unwrap(),
        -0.5,
        0.005,
    );
    assert_eq!(Power::default().factor(), None);
    let three = Power::sum(&[power; 3]);
    within("três fases", three.watts, 300.0, AC);
    near("FP das três", three.factor().unwrap(), 0.5, 0.005);
}

#[test]
fn c47_energia_e_cronometro() {
    // Uma pausa não dá passos, e outro ritmo muda só o tamanho deles.
    for step in [0.02, 0.1, 0.3] {
        let (mut energy, mut watch) = (Energy::default(), Stopwatch::default());
        watch.step(step, [true, false, false]);
        for _ in 0..(120.0 / step).round() as usize - 1 {
            energy.add(step, 60.0);
            watch.step(step, [false; 3]);
        }
        energy.add(step, 60.0);
        watch.step(step, [false, true, false]);
        within("J", energy.joules, 7200.0, STILL);
        within("Wh", energy.watt_hours(), 2.0, STILL);
        near("cronómetro", watch.seconds, 120.0, 1e-9);
        watch.step(step, [false, true, false]);
        near("parado", watch.seconds, 120.0, 1e-9);
    }
}

#[test]
fn o_cronometro_conta_a_subida_dos_sinais() {
    let mut watch = Stopwatch::default();
    let mut run = |inputs| {
        watch.step(1.0, inputs);
        (watch.running, watch.seconds)
    };
    const START: [bool; 3] = [true, false, false];
    const NONE: [bool; 3] = [false; 3];
    assert_eq!(run(START), (true, 0.0));
    assert_eq!(run(START), (true, 1.0));
    // Com o início ainda ligado, a paragem para.
    assert_eq!(run([true, true, false]), (false, 2.0));
    assert_eq!(run(START), (false, 2.0));
    assert_eq!(run(NONE), (false, 2.0));
    // Outro início continua de onde estava.
    assert_eq!(run(START), (true, 2.0));
    assert_eq!(run([true, false, true]), (false, 0.0));
    assert_eq!(run(NONE), (false, 0.0));
    assert_eq!(run([true, true, false]), (false, 0.0));
}

#[test]
fn c48_lampada_e_falha() {
    // 24 V e 6 W são 96 Ω.
    let lamp = 24.0_f64.powi(2) / 6.0;
    near("resistência", lamp, 96.0, 1e-12);
    for (volts, part, watts) in [(24.0, lamp, 6.0), (12.0, lamp, 1.5), (24.0, 1e12, 0.0)] {
        let mut c = Circuit::default();
        let (a, z) = (c.node(Some(Dc(volts))), c.node(Some(Dc(0.0))));
        let filament = c.connect(a, z, Resistor(part)).unwrap();
        c.step(1e-3).unwrap();
        let r = c.reading(filament).unwrap();
        within("tensão", r.volts, volts, STILL);
        near("potência", r.volts * r.amps, watts, 6.0 * STILL);
        assert!(part == lamp || r.amps < 1e-8, "aberta: {} A", r.amps);
    }
}

#[test]
fn sensor_de_forca() {
    // Os valores iniciais da ficha: 900 kΩ sem força e 11,1 kΩ a 1 N.
    let part = ForceSensor {
        least: (0.0, 900e3),
        most: (1.0, 11.1e3),
    };
    for (newtons, ohms) in [
        (0.0, 900e3),
        // A média das condutâncias: 2/(1/900k + 1/11,1k).
        (0.5, 21_929.53),
        (1.0, 11.1e3),
        (5.0, 11.1e3),
        (-1.0, 900e3),
    ] {
        within("força", part.ohms(newtons), ohms, 1e-5);
    }
}

#[test]
fn roda_do_sensor_hall() {
    let wheel = |rpm, degrees| ToothedWheel { rpm, degrees };
    // Parada: dentes de 22,5° com o meio em 0°, 45°, 90°…
    for (degrees, tooth) in [
        (0.0, true),
        (11.0, true),
        (12.0, false),
        (22.5, false),
        (34.0, true),
        (45.0, true),
        (349.0, true),
        (348.0, false),
    ] {
        assert_eq!(wheel(0.0, degrees).has_tooth(3.0), tooth, "{degrees}°");
    }
    // A 60 rotações por minuto passam oito dentes por segundo, meio tempo cada um.
    for rpm in [60.0, -60.0] {
        let wheel = wheel(rpm, 0.0);
        near("dentes por segundo", wheel.hz(), 8.0, 1e-12);
        let seen: Vec<bool> = (0..10_000)
            .map(|i| wheel.has_tooth((f64::from(i) + 0.5) * 1e-4))
            .collect();
        let rises = seen.windows(2).filter(|w| !w[0] && w[1]).count();
        let on = seen.iter().filter(|&&s| s).count();
        assert_eq!(rises, 8);
        // Um passo de margem em cada um dos 16 flancos.
        near("tempo com dente", on as f64, 5000.0, 16.0);
    }
    near("posição", wheel(-10.0, 30.0).at(1.0), 330.0, 1e-9);
}
