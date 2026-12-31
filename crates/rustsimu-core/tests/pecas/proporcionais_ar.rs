//! A 5/3 proporcional e a reguladora comandada por tensão (FS094 e FS095).
//!
//! Os tempos vêm de uma conta feita aqui: o caudal da ISO 6358, com b = 0,3, a encher ou a esvaziar um
//! volume, em passos de 0,1 ms.

use crate::comum::bancada::{near, Bench};
use crate::controle::potential;
use crate::ensaio::{rig, set, settles, takes, End, FORMATS, PART, TANK};
use crate::proporcionais::{amplifier, spool, AMPLIFIER, ASKED};
use rustsimu_core::editing::properties::Change;
use rustsimu_core::symbols::params::air::NOMINAL_FLOW;
use rustsimu_core::symbols::params::flow::PRESSURE_BAND;
use rustsimu_core::symbols::params::proportional as p;
use rustsimu_core::symbols::pneu::proporcionais::{Mostra, SINAL};
use End::{Air, Empty, Out};

const ATMOSPHERE: f64 = 100.0;
/// O que a fonte dá no máximo (l/min).
const SOURCE: f64 = 5000.0;
const CRITICAL: f64 = 0.3;

/// O ar que passa (l/min normais) entre duas pressões, com um caudal nominal medido de 7 para 6 bar
/// absolutos.
fn passes(nominal: f64, from: f64, to: f64) -> f64 {
    let part = |ratio: f64| match ratio <= CRITICAL {
        true => 1.0,
        false => (1.0 - ((ratio - CRITICAL) / (1.0 - CRITICAL)).powi(2))
            .max(0.0)
            .sqrt(),
    };
    let (from, to) = (from + ATMOSPHERE, to + ATMOSPHERE);
    nominal / (700.0 * part(600.0 / 700.0)) * from * part(to / from)
}

/// A entrada de um reservatório, e o ar que cabe no tubo dele (l).
const INLET: f64 = 5000.0;
const PIPE: f64 = 0.01;

/// O mesmo por várias passagens seguidas: o que sai de uma entra na outra.
fn along(nominals: &[f64], from: f64, to: f64) -> f64 {
    let (first, rest) = nominals.split_first().unwrap();
    if rest.is_empty() {
        return passes(*first, from, to);
    }
    let (mut low, mut high) = (to, from);
    for _ in 0..24 {
        let middle = (low + high) / 2.0;
        match passes(*first, from, middle) > along(rest, middle, to) {
            true => low = middle,
            false => high = middle,
        }
    }
    passes(*first, from, (low + high) / 2.0)
}

/// Os segundos até `litres` passarem de `start` para `end` (kPa), a receber `flow` da pressão que têm.
fn seconds(litres: f64, start: f64, end: f64, flow: impl Fn(f64) -> f64) -> f64 {
    const STEP: f64 = 1e-4;
    let up = end > start;
    let mut bar = start;
    let mut steps = 0;
    while (bar < end) == up && steps < 1_000_000 {
        bar += flow(bar) / 60.0 * STEP / (litres + PIPE) * 100.0;
        steps += 1;
    }
    f64::from(steps) * STEP
}

fn valve(ends: &[(&str, End)], volts: f64) -> Bench {
    let mut b = rig("PVPR", ends);
    amplifier(&mut b, 1158, AMPLIFIER, volts, (300, 700));
    b
}

/// FS094. Com 5 V está ao centro; até 10 V enche 4 e esvazia 2, e até 0 V o contrário.
#[test]
fn direcional() {
    for (volts, part) in [(10.0, 1.0), (7.5, 0.5), (6.0, 0.2), (0.0, 1.0), (4.0, 0.2)] {
        let (fills, empties, out) = match volts > 5.0 {
            true => ("4", "2", "3"),
            false => ("2", "4", "5"),
        };
        for nominal in [773.0, 5000.0, 100.0] {
            let open = nominal * part;
            let litres = open / 300.0;
            let what = format!("{volts} V, {nominal} l/min");
            let mut b = valve(&[("1", Air(600.0)), (fills, Out(litres, 0.0))], volts);
            set(&mut b, PART, NOMINAL_FLOW, nominal);
            let time = seconds(litres, 0.0, 300.0, |bar| {
                along(&[open, INLET], 600.0, bar).min(SOURCE)
            });
            takes(&format!("{what}, a encher {fills}"), &b, 300.0, time);
            let ends = [
                ("1", Air(600.0)),
                (empties, Out(litres, 600.0)),
                (out, Empty),
            ];
            let mut b = valve(&ends, volts);
            set(&mut b, PART, NOMINAL_FLOW, nominal);
            // O tubo começa vazio, e o reservatório enche-o logo.
            let time = seconds(litres, 600.0 * litres / (litres + PIPE), 300.0, |bar| {
                -along(&[INLET, open, INLET], bar, 0.0)
            });
            takes(&format!("{what}, a esvaziar {empties}"), &b, 300.0, time);
        }
    }
    // Com 0,1 l/min, em três segundos quase não entra nada.
    let mut b = valve(&[("1", Air(600.0)), ("4", Out(0.001, 0.0))], 10.0);
    set(&mut b, PART, NOMINAL_FLOW, 0.1);
    let time = seconds(0.001, 0.0, 100.0, |bar| passes(0.1, 600.0, bar));
    takes("caudal mínimo", &b, 100.0, time);
}

#[test]
fn direcional_ao_centro_travada_e_sem_alimentacao() {
    let ends = [("1", Air(600.0)), ("4", Out(1.0, 0.0))];
    for format in FORMATS {
        let mut b = valve(&ends, 5.0).reopened(format);
        b.run_ms(3000);
        near("ao centro", b.kpa_in(TANK), 0.0, 0.01);
        near("ao centro", spool(&b, PART), 0.0, 0.01);
        // Um pedido de 0 V leva-a a um dos fins; sem alimentação, a mola tem-na ao centro.
        set(&mut b, ASKED, "volts", 0.0);
        b.run_ms(300);
        near("0 V", spool(&b, PART), -100.0, 0.1);
        near("marca", Mostra::do_numero(b.stroke(PART)).marca, -1.0, 0.03);
        set(&mut b, "-P9", "volts", 0.0);
        b.run_ms(300);
        near("sem alimentação", spool(&b, PART), 0.0, 0.1);
        set(&mut b, "-P9", "volts", 24.0);
        set(&mut b, ASKED, "volts", 8.0);
        b.run_ms(300);
        b.change(PART, Change::Fault(p::STUCK, true));
        set(&mut b, ASKED, "volts", 5.0);
        b.run_ms(300);
        near("travada", spool(&b, PART), 60.0, 0.1);
        b.change(PART, Change::Fault(p::STUCK, false));
        b.run_ms(300);
        near("destravada", spool(&b, PART), 0.0, 0.1);
    }
}

fn regulator(supply: f64, litres: f64, start: f64, volts: f64) -> Bench {
    let mut b = rig("PREGE", &[("1", Air(supply)), ("2", Out(litres, start))]);
    potential(&mut b, ASKED, volts, (-60, 0), (PART, SINAL));
    b.native(3024, "-M1", (300, 900));
    b
}

/// FS095. A pressão da saída pelo pedido, com cada ajuste no mínimo, no inicial e no máximo.
#[test]
fn reguladora() {
    type Settings = &'static [(&'static str, f64)];
    // Os ajustes, a alimentação (bar), o pedido (V) e a pressão que fica (bar).
    let table: &[(Settings, f64, f64, f64)] = &[
        (&[], 9.0, 0.0, 0.0),
        (&[], 9.0, 5.0, 3.0),
        (&[], 9.0, 10.0, 6.0),
        (&[], 9.0, 12.0, 6.0),
        (&[], 9.0, -3.0, 0.0),
        // De 0 a 8 bar, 7,5 V pedem 6: com 9 à entrada lá chega, e com 4 não.
        (&[(p::SET[1], 8.0)], 9.0, 7.5, 6.0),
        (&[(p::SET[1], 8.0)], 4.0, 7.5, 4.0),
        (&[(p::SET[1], 0.0)], 9.0, 10.0, 0.0),
        (&[(p::SET[1], 20.0)], 20.0, 5.0, 10.0),
        (&[(p::SET[0], 2.0)], 9.0, 0.0, 2.0),
        (&[(p::SET[0], 20.0)], 20.0, 0.0, 20.0),
        // Ao contrário: menos pressão com mais tensão.
        (&[(p::SET[0], 6.0), (p::SET[1], 1.0)], 9.0, 5.0, 3.5),
        (&[(p::SIGNAL[0], 2.0)], 9.0, 6.0, 3.0),
        (&[(p::SIGNAL[0], 2.0)], 9.0, 1.0, 0.0),
        (&[(p::SIGNAL[0], 100.0)], 9.0, 5.0, 0.0),
        (&[(p::SIGNAL[1], 100.0)], 9.0, 50.0, 3.0),
        (&[(p::SIGNAL[1], 0.1)], 9.0, 0.05, 3.0),
    ];
    for &(settings, supply, volts, bar) in table {
        for start in [0.0, 800.0] {
            // Com a saída cheia, o que está a mais sai pelo escape.
            let mut b = regulator(supply * 100.0, 0.5, start, volts);
            for &(key, value) in settings {
                set(&mut b, PART, key, value);
            }
            let what = format!("{settings:?}, {supply} bar, {volts} V, desde {start} kPa");
            // Abaixo do pedido, o que já lá estava não volta para trás.
            let expected = match bar * 100.0 == supply * 100.0 {
                true => (bar * 100.0).max(start.min(if volts == 7.5 { 600.0 } else { 2000.0 })),
                false => bar * 100.0,
            };
            settles(&what, &b, expected);
        }
    }
}

/// O caudal e a faixa: quanto mais perto do pedido, menos abre.
#[test]
fn reguladora_a_encher() {
    for (nominal, band) in [
        (850.0, 0.15),
        (0.1, 0.15),
        (5000.0, 0.15),
        (850.0, 0.01),
        (850.0, 10.0),
    ] {
        let litres = f64::max(nominal / 300.0, 0.001);
        let mut b = regulator(900.0, litres, 0.0, 10.0);
        set(&mut b, PART, NOMINAL_FLOW, nominal);
        set(&mut b, PART, PRESSURE_BAND, band);
        let flow = |bar: f64| {
            let open = ((600.0 - bar) / (band * 100.0)).clamp(0.0, 1.0);
            along(&[nominal * open, INLET], 900.0, bar).min(SOURCE)
        };
        // Com o caudal mínimo, 4 bar demoravam mais do que o ensaio espera.
        let end = if nominal < 1.0 { 100.0 } else { 400.0 };
        let time = seconds(litres, 0.0, end, flow);
        takes(
            &format!("{nominal} l/min, faixa de {band} bar"),
            &b,
            end,
            time,
        );
    }
}

/// O pedido a subir e a descer, com a peça a encher, a segurar e a esvaziar.
#[test]
fn reguladora_a_seguir_o_pedido() {
    for tick in [10, 50, 100] {
        let mut b = regulator(900.0, 5.0, 0.0, 10.0);
        b.tick_ms = tick;
        b.run_ms(100);
        let house = |b: &Bench| Mostra::do_numero(b.stroke(PART)).casa;
        assert_eq!(house(&b), 2, "a encher");
        b.run_ms(9000);
        near("cheio", b.kpa_in(TANK), 600.0, 2.0);
        for (volts, kpa) in [(4.0, 240.0), (8.0, 480.0), (0.0, 0.0)] {
            set(&mut b, ASKED, "volts", volts);
            b.run_ms(100);
            let moving = if volts == 4.0 || volts == 0.0 { 0 } else { 2 };
            assert_eq!(house(&b), moving, "{volts} V");
            b.run_ms(9000);
            near(&format!("{volts} V a {tick} ms"), b.kpa_in(TANK), kpa, 2.0);
            assert_eq!(house(&b), u8::from(volts > 0.0), "a segurar {volts} V");
        }
    }
}
