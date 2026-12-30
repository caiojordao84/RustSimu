//! Uma peça de óleo entre bombas, mangueiras e reservatórios, e a conta à parte que diz o que lá se
//! deve medir.
//!
//! A conta não anda no tempo: procura as pressões em que o óleo que entra em cada ponto é o que sai.

use crate::comum::bancada::{near, Bench};
use crate::ensaio::{fluid, lay, pipe, set, FORMATS, PART};
use rustsimu_core::model::SchematicItem;
use rustsimu_core::symbols::params::oil_supply::{MAX_PRESSURE, PUMP_FLOW, RESISTANCE};
use rustsimu_core::symbols::pneu::cilindro;

/// O que se liga a uma via.
#[derive(Clone, Copy)]
pub enum End {
    /// Uma unidade que dá este caudal (l/min), até esta pressão (bar).
    Pump(f64, f64),
    /// Uma mangueira com esta resistência (bar·min²/l²), que acaba no reservatório.
    Hose(f64),
    Tank,
    /// Um tubo que não vai a lado nenhum.
    Shut,
}

/// A TAG do que está ligado a uma via.
pub fn end_of(port: &str) -> String {
    format!("9Z{port}")
}

/// A peça, com um tubo de cada via ao que lhe toca.
pub fn rig(class: &str, ends: &[(&str, End)]) -> Bench {
    let mut b = Bench::new(1);
    fluid(&mut b, class, PART, (300, 300));
    for (k, &(port, end)) in ends.iter().enumerate() {
        attach(&mut b, port, &end_of(port), end, k as i32);
    }
    b
}

/// Liga mais uma coisa a uma via da peça, a `k`-ésima. As vias com outra por cima ligam-se por
/// baixo: nenhum tubo passa por outra via.
pub fn attach(b: &mut Bench, port: &str, tag: &str, end: End, k: i32) {
    let part = &b.doc(0).items[0];
    let class = part.qet_type.clone().unwrap();
    // Num cilindro configurável, as vias são as da construção que ele tem.
    let class = match class == cilindro::CONFIGURAVEL_DE_OLEO {
        true => cilindro::desenho(part, &class).into_owned(),
        false => class,
    };
    let (x, y) = b.port(PART, port);
    let (_, ways) = rustsimu_core::symbols::pneu::svg_v1_classe(&class, false).unwrap();
    let below = ways.iter().any(|w| {
        let other = b.port(PART, &w.nome);
        other.0 == x && other.1 < y
    });
    let (at, lane) = match below {
        true => ((600 + 60 * k, 480), 360 + 6 * k),
        false => ((600 + 60 * k, 60), 240 - 6 * k),
    };
    let own = match end {
        End::Pump(lpm, bar) => {
            fluid(b, "HUNIS", tag, at);
            set(b, tag, PUMP_FLOW, lpm);
            set(b, tag, MAX_PRESSURE, bar / 10.0);
            "P"
        }
        End::Hose(resistance) => {
            let tank = format!("{tag}T");
            fluid(b, "HMANG", tag, at);
            fluid(b, "HTANQ", &tank, (at.0 + 30, at.1 + 9));
            set(b, tag, RESISTANCE, resistance);
            let (from, to) = (b.port(tag, "2"), b.port(&tank, "T"));
            lay(b, &[from, (to.0, from.1), to]);
            "1"
        }
        End::Tank => {
            fluid(b, "HTANQ", tag, at);
            "T"
        }
        End::Shut => {
            fluid(b, "HMANO", tag, at);
            "1"
        }
    };
    pipe(b, (tag, own), (PART, port), lane);
}

/// Uma mangueira entre duas vias da peça.
pub fn bridge(b: &mut Bench, from: &str, to: &str, tag: &str, resistance: f64, k: i32) {
    fluid(b, "HMANG", tag, (600 + 60 * k, 60));
    set(b, tag, RESISTANCE, resistance);
    pipe(b, (tag, "1"), (PART, from), 240 - 6 * k);
    pipe(b, (tag, "2"), (PART, to), 237 - 6 * k);
}

/// O que se mede numa via.
#[derive(Clone, Copy, Debug)]
pub enum Read {
    /// A pressão (bar).
    Bar(&'static str),
    /// O óleo que sai da peça (l/min).
    Out(&'static str),
    /// O que a peça tem no estado, que diz como se desenha.
    Drawn,
}
pub use Read::{Bar, Drawn, Out};

pub fn read(b: &Bench, what: Read) -> f64 {
    match what {
        Bar(port) => b.oil_bar(PART, port),
        Out(port) => -b.lpm_at(PART, port),
        Drawn => b.stroke(PART) as f64,
    }
}

/// Um por cento, e o que se perde nas ligações curtas de dentro das peças.
#[track_caller]
pub fn reads(what: &str, b: &Bench, expected: &[(Read, f64)]) {
    for &(which, value) in expected {
        let margin = match which {
            Drawn => 0.0,
            Bar(_) => value.abs() * 0.01 + 0.1,
            Out(_) => value.abs() * 0.01 + 0.02,
        };
        near(&format!("{what}: {which:?}"), read(b, which), value, margin);
    }
}

/// Guardado e reaberto em cada formato, e a cada velocidade, chega ao mesmo.
#[track_caller]
pub fn settles(what: &str, b: &Bench, ms: u64, expected: &[(Read, f64)]) {
    for (format, tick) in FORMATS.into_iter().zip([100, 50, 10]) {
        let mut b = b.reopened(format);
        b.tick_ms = tick;
        b.run_ms(ms);
        reads(&format!("{what} ({format}, {tick} ms)"), &b, expected);
    }
}

/// Um ajuste mudado.
pub type Setting = (&'static str, f64);

pub fn with(b: &mut Bench, changes: &[Setting]) {
    for &(key, value) in changes {
        set(b, PART, key, value);
    }
}

/// O valor de um ajuste: o mudado, ou o da ficha.
pub fn value(changes: &[Setting], key: &str, sheet: f64) -> f64 {
    let changed = changes.iter().find(|c| c.0 == key);
    changed.map_or(sheet, |c| c.1)
}

/// Uma bomba só trabalha com o motor dela a rodar.
pub fn needs_its_motor(class: &str, ends: &[(&str, End)], flows: Read) {
    let mut b = rig(class, ends);
    let motor = SchematicItem::new_symbol(b.doc(0).next_id(), 1000, 900, 900, "M1");
    b.doc(0).items.push(motor);
    let id = b.id_of(PART).1;
    let item = b.doc(0).items.iter_mut().find(|i| i.id == id).unwrap();
    item.set_fluid_links("M1", "");
    b.run_ms(1000);
    reads(
        &format!("{class} com o motor parado"),
        &b,
        &[(flows, 0.0), (Drawn, 0.0)],
    );
    let motor = b.id_of("M1").1;
    b.native(3004, "X1", (900, 840));
    for (phase, port) in [("L1", "U1"), ("L2", "V1"), ("L3", "W1")] {
        b.wire(("X1", phase), ("M1", port));
    }
    b.run_ms(1000);
    assert!(b.pages[0].doc.sim.is_active(motor), "o motor roda");
    assert!(read(&b, flows) > 1.0, "{class} com o motor a rodar");
}

/// O óleo que passa de uma pressão para a outra (l/min, com bar e bar·min²/l²).
pub fn through(from: f64, to: f64, resistance: f64) -> f64 {
    (from - to).signum() * ((from - to).abs() / resistance).sqrt()
}

/// Quanto está aberta uma válvula que começa a `opens` e leva `band` a abrir.
pub fn opening(excess: f64, band: f64) -> f64 {
    (excess / band).clamp(0.0, 1.0)
}

/// O que uma bomba dá: deixa de dar no último centésimo da pressão máxima dela.
pub fn pumped(lpm: f64, bar: f64, max: f64) -> f64 {
    lpm * opening(max - bar, 0.01 * max)
}

/// Onde uma conta que só desce passa por zero.
pub fn root([mut low, mut high]: [f64; 2], falls: impl Fn(f64) -> f64) -> f64 {
    for _ in 0..80 {
        let middle = (low + high) / 2.0;
        if falls(middle) > 0.0 {
            low = middle;
        } else {
            high = middle;
        }
    }
    (low + high) / 2.0
}

/// As pressões em que nada sobra em nenhum ponto. `net` diz o que entra no ponto `k`, que desce
/// quando a pressão dele sobe.
pub fn balance<const N: usize>(net: impl Fn(&[f64; N], usize) -> f64) -> [f64; N] {
    let mut bar = [0.0; N];
    for _ in 0..20_000 {
        let before = bar;
        for k in 0..N {
            bar[k] = root([-1.0, 2000.0], |x| {
                let mut at = bar;
                at[k] = x;
                net(&at, k)
            });
        }
        if (0..N).all(|k| (bar[k] - before[k]).abs() < 1e-9) {
            break;
        }
    }
    bar
}
