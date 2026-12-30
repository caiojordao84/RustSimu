//! O osciloscópio (FS309): as escalas, o disparo, os dois canais e a sonda, nos critérios C42 a C45.
//!
//! O que se espera de cada seno sai da amplitude, da frequência e do desfasamento dele.

use std::f64::consts::SQRT_2;

use super::aparelhos::{choose, meter, wired, RESISTOR, SOURCE};
use super::ensaio::set;
use super::passivos::{close, everywhere, text};
use crate::comum::bancada::{near, Bench};
use rustsimu_core::model::instruments::{Measures, Scope};

/// O osciloscópio com um gerador no canal 1.
fn on_generator(volts: f64, offset: f64, hz: f64) -> Bench {
    let mut b = wired(
        &[(3036, "-G1", ""), (1113, "-P1", "")],
        &[("-G1:OUT", "-P1:CH1+"), ("-G1:COM", "-P1:CH1-")],
    );
    set(&mut b, "-G1", "amplitude", volts);
    set(&mut b, "-G1", "offset", offset);
    set(&mut b, "-G1", "hz", hz);
    b
}

fn scope(b: &Bench) -> Scope {
    *meter(b, "-P1").scope.expect("já mediu")
}

fn measures(b: &Bench, channel: usize) -> Measures {
    let scope = scope(b);
    let trace = scope.trace().expect("há um traço");
    trace.measure(&trace.volts[channel])
}

#[test]
fn osciloscopio() {
    // C42: 1 kHz, 2 V de pico e 1 V a mais, com 0,2 ms por divisão.
    let mut b = on_generator(2.0, 1.0, 1000.0);
    choose(&mut b, "-P1", "seconds_div", "0.0002");
    for (coupling, mean, rms) in [("dc", 1.0, 3f64.sqrt()), ("ac", 0.0, SQRT_2)] {
        choose(&mut b, "-P1", "coupling", coupling);
        set(&mut b, "-P1", "level", mean);
        everywhere(&b, 500, |what, b| {
            let m = measures(b, 0);
            close(what, m.peak_to_peak(), 4.0);
            near(what, m.most, mean + 2.0, 0.015);
            near(what, m.least, mean - 2.0, 0.015);
            close(what, m.effective, rms);
            close(what, m.hz.unwrap(), 1000.0);
            let scope = scope(b);
            let trace = scope.trace().unwrap();
            assert!(trace.triggered && !trace.undersampled[0]);
            let screen = trace.step * (trace.volts[0].len() - 1) as f64;
            close("dois períodos", screen * 1000.0, 2.0);
        });
    }
    b.run(5);
    assert!(
        text(&b, "-P1").contains("CH1 4 Vpp 1 kHz"),
        "{}",
        text(&b, "-P1")
    );
    choose(&mut b, "-P1", "coupling", "gnd");
    everywhere(&b, 500, |_, b| {
        close("à massa", measures(b, 0).peak_to_peak(), 0.0)
    });
}

#[test]
fn osciloscopio_bases_de_tempo() {
    // Um seno com cinco períodos por ecrã, em cada base de tempo.
    for (div, seconds) in [
        ("0.00001", 1e-5),
        ("0.0001", 1e-4),
        ("0.001", 1e-3),
        ("0.01", 1e-2),
        ("0.1", 0.1),
        ("1", 1.0),
    ] {
        let hz = 0.5 / seconds;
        let mut b = on_generator(5.0, 0.0, hz);
        choose(&mut b, "-P1", "seconds_div", div);
        b.tick_ms = 100;
        b.run(if seconds < 0.5 { 30 } else { 250 });
        let m = measures(&b, 0);
        near(div, m.peak_to_peak(), 10.0, 0.05);
        close(div, m.hz.unwrap(), hz);
    }
    // A entrada carrega o circuito: 10 V por 1 MΩ.
    let mut b = wired(
        &[
            (SOURCE, "-G1", "10"),
            (RESISTOR, "-R1", "1 MΩ"),
            (1113, "-P1", ""),
        ],
        &[
            ("-G1:+", "-R1:R1"),
            ("-R1:R2", "-P1:CH2+"),
            ("-P1:CH2-", "-G1:-"),
        ],
    );
    choose(&mut b, "-P1", "trigger", "2");
    for megohms in [0.001, 1.0, 10.0] {
        set(&mut b, "-P1", "input_ohms", megohms);
        everywhere(&b, 1000, |what, b| {
            close(what, measures(b, 1).mean, 10.0 * megohms / (1.0 + megohms));
        });
    }
}

/// C43: o disparo normal fica à espera, e o único faz uma só captura.
#[test]
fn osciloscopio_disparo() {
    let mut b = on_generator(2.0, 1.0, 1000.0);
    choose(&mut b, "-P1", "seconds_div", "0.0002");
    choose(&mut b, "-P1", "sweep", "normal");
    for (slope, sign) in [("rising", 1.0), ("falling", -1.0)] {
        choose(&mut b, "-P1", "slope", slope);
        for before in [0.0, 25.0, 100.0] {
            set(&mut b, "-P1", "before", before);
            set(&mut b, "-P1", "level", 1.0);
            let mut b = b.reopened("toml");
            b.run(5);
            let trace = scope(&b).trace().unwrap().clone();
            let at = (before / 100.0 * (trace.volts[0].len() - 1) as f64).round() as usize;
            near("no nível", trace.volts[0][at], 1.0, 0.03);
            let next = if at == 0 { 1 } else { at - 1 };
            let rise = trace.volts[0][next] - trace.volts[0][at];
            let forward = if at == 0 { 1.0 } else { -1.0 };
            assert!(rise * forward * sign > 0.0, "{slope}, {before} %");
        }
    }
    let mut b = b.reopened("toml");
    choose(&mut b, "-P1", "slope", "rising");
    set(&mut b, "-P1", "before", 25.0);
    b.run(5);
    assert!(!scope(&b).is_waiting());
    // O sinal nunca chega a 4 V: não há traço novo, e o painel di-lo.
    set(&mut b, "-P1", "level", 4.0);
    b.run(5);
    assert!(scope(&b).is_waiting());
    assert!(
        text(&b, "-P1").contains("à espera do disparo"),
        "{}",
        text(&b, "-P1")
    );

    choose(&mut b, "-P1", "sweep", "single");
    set(&mut b, "-P1", "level", 1.0);
    b.run(5);
    assert!(scope(&b).is_held());
    let first = scope(&b).trace().unwrap().clone();
    b.run(5);
    assert_eq!(scope(&b).trace(), Some(&first), "uma só captura");
}

/// C44: dois canais, o segundo atrasado um quarto de período.
#[test]
fn osciloscopio_dois_canais() {
    let mut b = wired(
        &[
            (3027, "-G1", ""),
            (3028, "-G2", ""),
            (3001, "-N1", ""),
            (1113, "-P1", ""),
        ],
        &[
            ("-G1:L1", "-P1:CH1+"),
            ("-G2:L2", "-P1:CH2+"),
            ("-N1:N", "-P1:CH1-"),
            ("-N1:N", "-P1:CH2-"),
        ],
    );
    for (tag, degrees) in [("-G1", 0.0), ("-G2", 90.0)] {
        set(&mut b, tag, "rms", 1.0 / SQRT_2);
        set(&mut b, tag, "hz", 100.0);
        set(&mut b, tag, "phase", degrees);
    }
    choose(&mut b, "-P1", "seconds_div", "0.002");
    everywhere(&b, 500, |what, b| {
        let scope = scope(b);
        let trace = scope.trace().unwrap();
        let lead = trace.lead().unwrap();
        near(what, lead, -90.0, 1.0);
        let difference = trace.measure(&trace.difference());
        close(what, difference.most, SQRT_2);
        assert!(!scope.grounds_differ);
    });
    // Com a massa comum, as duas referências têm de estar no mesmo ponto.
    choose(&mut b, "-P1", "common", "1");
    b.run(5);
    assert!(!scope(&b).grounds_differ);
    let mut b = wired(
        &[
            (SOURCE, "-G1", "10"),
            (RESISTOR, "-R1", "1 kΩ"),
            (RESISTOR, "-R2", "1 kΩ"),
            (1113, "-P1", ""),
        ],
        &[
            ("-G1:+", "-R1:R1"),
            ("-R1:R2", "-R2:R1"),
            ("-R2:R2", "-G1:-"),
            ("-P1:CH1+", "-R1:R1"),
            ("-P1:CH1-", "-R1:R2"),
            ("-P1:CH2+", "-R2:R1"),
            ("-P1:CH2-", "-R2:R2"),
        ],
    );
    for (common, differ) in [("0", false), ("1", true)] {
        choose(&mut b, "-P1", "common", common);
        everywhere(&b, 1000, |what, b| {
            assert_eq!(scope(b).grounds_differ, differ, "{what}");
            close(what, measures(b, 0).mean, 5.0);
            close(what, measures(b, 1).mean, 5.0);
        });
    }
    b.run(5);
    let warned = text(&b, "-P1").contains("as referências têm tensões diferentes");
    assert!(warned, "{}", text(&b, "-P1"));
}

/// C45: a sonda ×10 e o ritmo das amostras.
#[test]
fn osciloscopio_sonda_e_amostras() {
    let mut b = on_generator(10.0, 0.0, 1000.0);
    choose(&mut b, "-P1", "seconds_div", "0.0002");
    for (tip, times) in [("1", 1.0), ("10", 10.0), ("100", 100.0)] {
        choose(&mut b, "-P1", "probe", tip);
        everywhere(&b, 300, |what, b| {
            near(what, measures(b, 0).most, 10.0, 0.05);
            let channel = scope(b).channels[0];
            close(what, channel.input(10.0), 10.0 / times);
        });
    }
    let mut b = on_generator(1.0, 0.0, 900.0);
    choose(&mut b, "-P1", "seconds_div", "0.01");
    for (rate, looks, few) in [(1000.0, 100.0, true), (20_000.0, 900.0, false)] {
        set(&mut b, "-P1", "rate", rate);
        everywhere(&b, 1000, |what, b| {
            let hz = measures(b, 0).hz.unwrap();
            near(
                &format!("{rate} amostras/s, {what}"),
                hz,
                looks,
                0.01 * looks,
            );
            assert_eq!(scope(b).trace().unwrap().undersampled[0], few, "{what}");
        });
        let mut copy = b.reopened("toml");
        copy.run(10);
        let warned = text(&copy, "-P1").contains("poucas amostras para este sinal");
        assert_eq!(warned, few, "{}", text(&copy, "-P1"));
    }
}

/// A escala e a posição só mudam o desenho, nunca o que se mediu.
#[test]
fn osciloscopio_ecra() {
    use rustsimu_core::sim::instruments::settings::volts_per_division;
    let mut b = on_generator(2.0, 1.0, 1000.0);
    choose(&mut b, "-P1", "seconds_div", "0.0002");
    set(&mut b, "-P1", "level", 1.0);
    for (scale, volts) in [("0.001", 0.001), ("1", 1.0), ("200", 200.0)] {
        for shift in [-4.0, 0.0, 4.0] {
            choose(&mut b, "-P1", "volts_div", scale);
            choose(&mut b, "-P1", "volts_div_2", scale);
            set(&mut b, "-P1", "shift", shift);
            set(&mut b, "-P1", "shift_2", shift);
            let mut copy = b.reopened("qet");
            copy.run(3);
            close(scale, measures(&copy, 0).peak_to_peak(), 4.0);
            let item = copy.pages[0].doc.items.iter().find(|i| i.tag == "-P1");
            close(scale, volts_per_division(item.unwrap(), 0), volts);
            close(scale, volts_per_division(item.unwrap(), 1), volts);
        }
    }
}
