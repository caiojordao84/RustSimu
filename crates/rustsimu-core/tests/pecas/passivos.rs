//! O condensador, o condensador polarizado, a bobina e o transformador (FS284 a FS287), com cada
//! ajuste no mínimo, no valor inicial e no máximo.
//!
//! Os valores esperados saem das fórmulas da carga, da descarga e do circuito equivalente.

use super::ensaio::{set, FORMATS};
use super::folha_da_rede::{ladder, part, BOTH};
use crate::comum::bancada::{near, Bench};
use rustsimu_core::model::network::BranchReading;
use rustsimu_core::sim::commands::readings;
use rustsimu_core::text::i18n::AppLanguage;
use std::f64::consts::TAU;

const SOURCE: i32 = 3021;
const RESISTOR: i32 = 1050;
const CAPACITOR: i32 = 1080;
const POLARIZED: i32 = 1081;
const COIL: i32 = 1082;
const TRANSFORMER: i32 = 3012;
const PHASE: i32 = 3027;
const NEUTRAL: i32 = 3001;
const TOP: i32 = 54;
const BOTTOM: i32 = 150;

/// 24 V, uma resistência e a peça em série.
fn series(tipo: i32, tag: &'static str, ohms: &'static str) -> Bench {
    ladder(
        &[
            part(SOURCE, "-G1", "24", (72, 90), BOTH),
            part(RESISTOR, "-R1", ohms, (132, 66), &[TOP, 102]),
            part(tipo, tag, "", (132, 108), &[102, BOTTOM]),
        ],
        &[(TOP, 72, 132), (BOTTOM, 78, 132)],
    )
}

pub(super) fn pole(b: &Bench, tag: &str) -> BranchReading {
    let (sheet, id) = b.id_of(tag);
    let branches = &b.pages[sheet].doc.sim.electric.branches;
    branches.get(&id).map(|r| r[0]).unwrap_or_default()
}

pub(super) fn text(b: &Bench, tag: &str) -> String {
    let all = readings(AppLanguage::PtPt, &b.pages[0].doc, 100);
    let mine = all.into_iter().find(|r| r.tag == tag);
    mine.map(|r| r.value).unwrap_or_default()
}

/// O circuito reaberto em cada formato e corrido `ms` desde o princípio, a três ritmos.
pub(super) fn everywhere(b: &Bench, ms: u64, check: impl Fn(&str, &Bench)) {
    for format in FORMATS {
        for tick in [10, 50, 100] {
            let mut copy = b.reopened(format);
            copy.tick_ms = tick;
            copy.run((ms / tick) as usize);
            check(&format!("{format} a {tick} ms"), &copy);
        }
    }
}

pub(super) fn close(what: &str, value: f64, expected: f64) {
    near(what, value, expected, (expected.abs() * 0.005).max(1e-6));
}

/// O que um condensador de 24 V, com 1 kΩ em série, tem ao fim de `t` segundos.
fn charged(farads: f64, start: f64, t: f64) -> f64 {
    24.0 + (start - 24.0) * (-t / (1000.0 * farads)).exp()
}

fn capacitor_of(tipo: i32) {
    let b = series(tipo, "-C1", "1 kΩ");
    for uf in [1e-4, 1.0, 100.0, 1e7] {
        let mut b = b.reopened("toml");
        set(&mut b, "-C1", "farads", uf);
        everywhere(&b, 200, |what, b| {
            close(what, pole(b, "-C1").volts.dc, charged(uf / 1e6, 0.0, 0.2));
        });
    }
    let mut b = b;
    set(&mut b, "-C1", "farads", 100.0);
    for start in [-400.0, 0.0, 400.0] {
        set(&mut b, "-C1", "start_volts", start);
        everywhere(&b, 100, |what, b| {
            let volts = charged(100e-6, start, 0.1);
            close(what, pole(b, "-C1").volts.dc, volts);
            let amps = (24.0 - volts) / 1000.0;
            close(what, pole(b, "-C1").amps.dc, amps);
        });
    }
    set(&mut b, "-C1", "start_volts", 0.0);
    // Com fuga, a resistência em série e a de fuga dividem a tensão.
    for (leak, volts) in [(1000.0, 12.0), (1e12, 24.0)] {
        set(&mut b, "-C1", "leak_ohms", leak);
        everywhere(&b, 2000, |what, b| {
            close(what, pole(b, "-C1").volts.dc, volts);
        });
    }
    // Com 1 kΩ dentro do condensador, carrega em metade da velocidade.
    for ohms in [0.0, 1000.0] {
        set(&mut b, "-C1", "series_ohms", ohms);
        everywhere(&b, 100, |what, b| {
            let amps = 24.0 / (1000.0 + ohms) * (-0.1 / ((1000.0 + ohms) * 100e-6)).exp();
            close(what, pole(b, "-C1").amps.dc, amps);
        });
    }
    set(&mut b, "-C1", "series_ohms", 0.0);
    for (rated, over) in [(1.0, true), (400.0, false), (10_000.0, false)] {
        set(&mut b, "-C1", "rated_volts", rated);
        everywhere(&b, 1000, |what, b| {
            let warned = text(b, "-C1").contains("tensão acima da nominal");
            assert_eq!(warned, over, "{what}, {rated} V");
        });
    }
}

#[test]
fn condensador() {
    capacitor_of(CAPACITOR);
    // Sem fonte nem carga inicial, nada.
    let mut b = series(CAPACITOR, "-C1", "1 kΩ");
    set(&mut b, "-G1", "volts", 0.0);
    b.run(5);
    near("sem fonte", pole(&b, "-C1").volts.dc, 0.0, 1e-9);
    assert_eq!(text(&b, "-C1"), "");
}

#[test]
fn condensador_polarizado() {
    capacitor_of(POLARIZED);
    let mut b = ladder(
        &[
            part(SOURCE, "-G1", "24", (72, 90), BOTH),
            part(RESISTOR, "-R1", "1 kΩ", (132, 108), &[102, BOTTOM]),
            part(POLARIZED, "-C1", "", (132, 66), &[TOP, 102]),
        ],
        &[(TOP, 72, 132), (BOTTOM, 78, 132)],
    );
    for (start, reversed) in [(-20.0, true), (0.0, false)] {
        set(&mut b, "-C1", "start_volts", start);
        set(&mut b, "-C1", "farads", 1e6);
        everywhere(&b, 100, |what, b| {
            let warned = text(b, "-C1").contains("polaridade invertida");
            assert_eq!(warned, reversed, "{what}, {start} V");
        });
    }
}

#[test]
fn bobina() {
    // 24 V por 100 Ω, a resistência do fio `r` e a corrente inicial `i0`.
    let amps = |henries: f64, r: f64, i0: f64, t: f64| {
        let last = 24.0 / (100.0 + r);
        last + (i0 - last) * (-t * (100.0 + r) / henries).exp()
    };
    let mut b = series(COIL, "-L1", "100 Ω");
    for mh in [1e-3, 100.0, 1e4] {
        set(&mut b, "-L1", "henries", mh);
        everywhere(&b, 100, |what, b| {
            close(what, pole(b, "-L1").amps.dc, amps(mh / 1e3, 1.0, 0.0, 0.1));
        });
    }
    for ohms in [0.0, 1.0, 1e4] {
        set(&mut b, "-L1", "winding", ohms);
        everywhere(&b, 100, |what, b| {
            close(what, pole(b, "-L1").amps.dc, amps(10.0, ohms, 0.0, 0.1));
        });
    }
    set(&mut b, "-L1", "winding", 1.0);
    for start in [-100.0, 0.0, 100.0] {
        set(&mut b, "-L1", "start_amps", start);
        everywhere(&b, 100, |what, b| {
            close(what, pole(b, "-L1").amps.dc, amps(10.0, 1.0, start, 0.1));
        });
    }
}

/// O circuito equivalente em regime: a tensão na carga e a corrente do primário, a 50 Hz.
fn loaded(l1: f64, turns: (f64, f64), k: f64, wire: f64, load: f64) -> (f64, f64) {
    let w = TAU * 50.0;
    let n = turns.0 / turns.1;
    // A carga e o fio do secundário, vistos do primário, em paralelo com o que magnetiza.
    let far = (wire / (n * n)).max(1e-3) + load;
    let seen = far * (k * n).powi(2);
    let shared = w * l1 * k * k;
    let square = seen * seen + shared * shared;
    let (re, im) = (
        seen * shared * shared / square,
        seen * seen * shared / square,
    );
    let all = (wire + re).hypot(w * l1 * (1.0 - k * k) + im);
    let amps = 230.0 / all;
    (amps * re.hypot(im) / (k * n) * load / far, amps)
}

#[test]
fn transformador() {
    let start = ladder(
        &[
            part(PHASE, "-L1", "", (72, 60), &[66]),
            part(NEUTRAL, "-N1", "", (180, 60), &[72]),
            part(TRANSFORMER, "-T1", "", (120, 84), &[66, 72, 108, 126]),
            part(RESISTOR, "-R1", "100 Ω", (180, 111), &[108, 126]),
        ],
        &[
            (66, 72, 120),
            (72, 126, 180),
            (108, 120, 180),
            (126, 126, 180),
        ],
    );
    let of = |mh: f64, turns: (f64, f64), k: f64, wire: f64, ms: u64| {
        let mut b = start.reopened("toml");
        for (key, value) in [
            ("henries", mh),
            ("turns_1", turns.0),
            ("turns_2", turns.1),
            ("coupling", k),
            ("winding", wire),
        ] {
            set(&mut b, "-T1", key, value);
        }
        let (volts, amps) = loaded(mh / 1e3, turns, k, wire, 100.0);
        everywhere(&b, ms, |what, b| {
            let what = format!("{what}: {mh} mH, {turns:?}, {k}, {wire} Ω");
            close(&what, pole(b, "-R1").shown_volts(), volts);
            close(&what, pole(b, "-T1").shown_amps(), amps);
        });
    };
    let turns = (600.0, 200.0);
    of(595.0, turns, 0.9, 10.0, 1000);
    of(1e-3, turns, 0.9, 10.0, 200);
    of(1e4, turns, 0.9, 100.0, 1500);
    of(595.0, turns, 1.0, 10.0, 1000);
    of(595.0, turns, 0.9, 1e4, 200);
    of(595.0, (5e4, 200.0), 0.9, 10.0, 1000);
    of(595.0, (600.0, 5e4), 0.9, 10.0, 1000);
    of(595.0, (600.0, 1e-3), 0.9, 10.0, 1000);
    // Sem acoplamento, ao secundário não chega nada.
    let mut b = start.reopened("toml");
    set(&mut b, "-T1", "coupling", 0.0);
    b.run(10);
    near("sem acoplamento", pole(&b, "-R1").shown_volts(), 0.0, 1e-3);
    // Sem rede, também não.
    let mut b = start.reopened("toml");
    set(&mut b, "-L1", "rms", 0.0);
    b.run(5);
    near("sem rede", pole(&b, "-R1").shown_volts(), 0.0, 1e-9);
    assert!(!b.active("-T1"));
}
