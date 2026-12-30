//! As peças que disparam (FS300 a FS303): unijunção, tirístor, DIAC e TRIAC, com cada ajuste no
//! mínimo, no valor inicial e no máximo.
//!
//! Uma prova é uma sequência: a peça só mostra o que é pelo que se passou antes. Corre em cada
//! formato e a três ritmos, e os valores saem das fórmulas de [`super::contas`].

use super::contas::{root, Diode, VT};
use super::ensaio::{set, FORMATS};
use super::folha_da_rede::{ladder, part};
use super::passivos::pole;
use crate::comum::bancada::{near, Bench};
use rustsimu_core::editing::properties::Change;

const SOURCE: i32 = 3022;
const GROUND: i32 = 3024;
const RESISTOR: i32 = 1050;
const UNIJUNCTION: i32 = 1097;
const THYRISTOR: i32 = 1098;
const DIAC: i32 = 1099;
const TRIAC: i32 = 1100;
const TOP: i32 = 54;
const BOTTOM: i32 = 150;

/// A mesma sequência em cada formato e a cada ritmo, desde o princípio.
pub(super) fn everywhere(b: &Bench, sequence: impl Fn(&str, &mut Bench)) {
    for format in FORMATS {
        for tick in [10, 50, 100] {
            let mut copy = b.reopened(format);
            copy.tick_ms = tick;
            sequence(&format!("{format} a {tick} ms"), &mut copy);
        }
    }
}

/// G1 e R1 no ânodo, G2 e R2 na porta, o cátodo à massa.
fn gated(tipo: i32) -> Bench {
    ladder(
        &[
            part(SOURCE, "-G1", "", (72, 48), &[TOP]),
            part(RESISTOR, "-R1", "", (132, 66), &[TOP, 102]),
            part(tipo, "-V1", "", (132, 114), &[102, BOTTOM, 138]),
            part(RESISTOR, "-R2", "", (186, 114), &[96, 138]),
            part(SOURCE, "-G2", "", (222, 90), &[96]),
            part(GROUND, "-M1", "", (132, 156), &[BOTTOM]),
        ],
        &[(TOP, 72, 132), (138, 138, 186), (96, 186, 222)],
    )
}

/// Os ajustes de um tirístor, pela ordem da peça. Correntes em A.
#[derive(Clone, Copy)]
struct Latch {
    gate_amps: f64,
    gate_volts: f64,
    latching: f64,
    holding: f64,
    on_volts: f64,
    on_amps: f64,
}

const START: Latch = Latch {
    gate_amps: 5e-3,
    gate_volts: 0.8,
    latching: 20e-3,
    holding: 10e-3,
    on_volts: 1.2,
    on_amps: 8.0,
};

impl Latch {
    fn write(&self, b: &mut Bench) {
        for (key, value) in [
            ("gate_amps", self.gate_amps * 1e3),
            ("gate_volts", self.gate_volts),
            ("latching", self.latching * 1e3),
            ("holding", self.holding * 1e3),
            ("on_volts", self.on_volts),
            ("on_amps", self.on_amps),
        ] {
            set(b, "-V1", key, value);
        }
    }

    fn main(&self) -> Diode {
        junction(self.on_volts, self.on_amps, 1e-9)
    }

    fn gate(&self) -> Diode {
        junction(self.gate_volts, self.gate_amps, 1e-12)
    }
}

fn junction(volts: f64, amps: f64, saturation: f64) -> Diode {
    Diode {
        volts,
        amps,
        saturation,
        ohms: 0.0,
    }
}

/// Escolhe R1 para passar `amps` com a peça a conduzir, e R2 para a porta receber `gate`.
fn feed(b: &mut Bench, p: &Latch, amps: f64, gate: f64) {
    let supply = 24.0 * amps.signum();
    set(b, "-G1", "volts", supply);
    let drop = p.main().at(amps.abs());
    set(b, "-R1", "ohms", (24.0 - drop) / amps.abs());
    if gate == 0.0 {
        return set(b, "-G2", "volts", 0.0);
    }
    let volts = p.gate().at(gate.abs()) + 5.0;
    set(b, "-G2", "volts", volts * gate.signum());
    set(b, "-R2", "ohms", 5.0 / gate.abs());
}

#[track_caller]
fn expect(what: &str, b: &mut Bench, amps: f64) {
    b.run(3);
    let read = pole(b, "-V1").amps.dc;
    near(what, read, amps, 1e-6 + 0.005 * amps.abs());
    assert_eq!(b.active("-V1"), amps != 0.0, "{what}");
}

/// O ensaio C31 com os valores de `p`, com a corrente para o lado de `side` e a porta para o de
/// `gate`.
fn fires_and_holds(what: &str, b: &Bench, p: &Latch, side: f64, gate: f64) {
    let mut b = b.reopened("toml");
    p.write(&mut b);
    // Com a manutenção acima do engate, é ela que manda.
    let latching = p.latching.max(p.holding);
    let fire = gate * p.gate_amps;
    everywhere(&b, |how, b| {
        let mut step = |name: &str, amps: f64, gate: f64, on: bool| {
            feed(b, p, side * amps, gate);
            let expected = if on { side * amps } else { 0.0 };
            expect(&format!("{what}, {how}: {name}"), b, expected);
        };
        step("em repouso", 1.5 * latching, 0.0, false);
        step("porta fraca", 1.5 * latching, 0.9 * fire, false);
        step("disparo", 1.5 * latching, 1.1 * fire, true);
        step("sem porta", 1.5 * latching, 0.0, true);
        let between = (latching * p.holding).sqrt();
        if latching > 1.2 * p.holding {
            step("entre as duas", between, 0.0, true);
        }
        step("abaixo da manutenção", 0.5 * p.holding, 0.0, false);
        step("volta a subir", 1.5 * latching, 0.0, false);
        if latching > 1.2 * p.holding {
            step("disparo sem engatar", between, 1.1 * fire, true);
            step("largou", between, 0.0, false);
        }
    });
}

fn thyristor(tipo: i32, sides: &[(f64, f64)]) {
    let b = gated(tipo);
    for &(side, gate) in sides {
        fires_and_holds("inicial", &b, &START, side, gate);
    }
    let (side, gate) = sides[sides.len() - 1];
    let check = |what: &str, p: Latch| fires_and_holds(what, &b, &p, side, gate);
    for gate_amps in [0.01e-3, 0.5] {
        check("corrente da porta", Latch { gate_amps, ..START });
    }
    for gate_volts in [0.1, 10.0] {
        check(
            "tensão da porta",
            Latch {
                gate_volts,
                ..START
            },
        );
    }
    for latching in [0.1e-3, 5.0] {
        check("engate", Latch { latching, ..START });
    }
    for holding in [0.1e-3, 5.0] {
        check("manutenção", Latch { holding, ..START });
    }
    for on_volts in [0.1, 5.0] {
        check("queda", Latch { on_volts, ..START });
    }
    for on_amps in [0.1, 1000.0] {
        check("corrente nominal", Latch { on_amps, ..START });
    }
    breaks_over(&b, side, 1.0);
    // Avariada, a porta não manda nada.
    for (fault, on) in [("open", false), ("shorted", true)] {
        let mut b = b.reopened("toml");
        b.change("-V1", Change::Fault(fault, true));
        everywhere(&b, |how, b| {
            for gate in [0.0, 2.0 * gate * START.gate_amps] {
                feed(b, &START, side * 0.1, gate);
                set(b, "-R1", "ohms", 1000.0);
                b.run(3);
                let expected = if on { side * 24e-3 } else { 0.0 };
                let read = pole(b, "-R1").amps.dc;
                near(&format!("{fault}, {how}"), read, expected, 2e-4);
            }
        });
    }
}

/// Sem porta, dispara quando a tensão passa a de rutura. `amps` é a corrente depois do disparo.
fn breaks_over(b: &Bench, side: f64, amps: f64) {
    for (limit, fires) in [(10.0, true), (350.0, true), (10_000.0, false)] {
        let mut b = b.reopened("toml");
        set(&mut b, "-V1", "breakover", limit);
        set(&mut b, "-G2", "volts", 0.0);
        set(&mut b, "-R1", "ohms", limit.min(400.0) / amps);
        everywhere(&b, |how, b| {
            let what = format!("rutura {limit} V, {how}");
            let volts = 0.97 * limit.min(400.0);
            set(b, "-G1", "volts", side * volts);
            expect(&what, b, 0.0);
            if fires {
                set(b, "-G1", "volts", side * 1.03 * limit);
                let through = START.main().through(1.03 * limit, limit / amps);
                expect(&what, b, side * through);
            }
        });
    }
}

#[test]
fn tiristor() {
    thyristor(THYRISTOR, &[(1.0, 1.0)]);
    // Ao contrário não dispara nem com porta.
    let b = gated(THYRISTOR);
    everywhere(&b, |how, b| {
        feed(b, &START, -0.1, 2.0 * START.gate_amps);
        expect(&format!("inverso, {how}"), b, 0.0);
        set(b, "-G1", "volts", -400.0);
        expect(&format!("inverso, {how}"), b, 0.0);
    });
}

#[test]
fn triac() {
    // Os quatro quadrantes: a corrente e a porta para cada lado.
    let sides = [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)];
    thyristor(TRIAC, &sides);
}

#[test]
fn diac() {
    let b = ladder(
        &[
            part(SOURCE, "-G1", "", (72, 48), &[TOP]),
            part(RESISTOR, "-R1", "", (132, 66), &[TOP, 102]),
            part(DIAC, "-V1", "", (132, 114), &[102, BOTTOM]),
            part(GROUND, "-M1", "", (132, 156), &[BOTTOM]),
        ],
        &[(TOP, 72, 132)],
    );
    let check = |breakover: f64, holding: f64, on_volts: f64, on_amps: f64, side: f64| {
        let mut b = b.reopened("toml");
        set(&mut b, "-V1", "breakover", breakover);
        set(&mut b, "-V1", "holding", holding * 1e3);
        set(&mut b, "-V1", "on_volts", on_volts);
        set(&mut b, "-V1", "on_amps", on_amps);
        // A queda depois do disparo é sempre menor do que a tensão que dispara.
        let curve = junction(on_volts.min(0.95 * breakover), on_amps, 1e-9);
        let what = format!("{breakover} V, {holding} A, {on_volts} V a {on_amps} A");
        // Disparado, leva três vezes a corrente que o segura.
        let ohms = (1.02 * breakover - curve.at(3.0 * holding)) / (3.0 * holding);
        if ohms <= 0.0 {
            panic!("{what}: a queda não deixa passar a corrente");
        }
        set(&mut b, "-R1", "ohms", ohms);
        everywhere(&b, |how, b| {
            let mut step = |name: &str, volts: f64, amps: f64| {
                set(b, "-G1", "volts", side * volts);
                expect(&format!("{what}, {how}: {name}"), b, side * amps);
            };
            step("antes", 0.98 * breakover, 0.0);
            step("disparo", 1.02 * breakover, 3.0 * holding);
            let lower = |amps: f64| curve.at(amps) + ohms * amps;
            step("seguro", lower(1.5 * holding), 1.5 * holding);
            step("largou", lower(0.5 * holding), 0.0);
            step("outra vez", 0.98 * breakover, 0.0);
        });
    };
    for side in [1.0, -1.0] {
        check(32.0, 1e-3, 26.0, 0.1, side);
    }
    for breakover in [1.0, 390.0] {
        check(breakover, 1e-3, 26.0, 0.1, 1.0);
    }
    for holding in [0.01e-3, 5.0] {
        check(32.0, holding, 10.0, 0.1, -1.0);
    }
    for on_volts in [0.1, 400.0] {
        check(32.0, 1e-3, on_volts, 0.1, 1.0);
    }
    for on_amps in [0.001, 100.0] {
        check(32.0, 1e-3, 10.0, on_amps, 1.0);
    }
    let mut b = b;
    set(&mut b, "-R1", "ohms", 1000.0);
    set(&mut b, "-G1", "volts", 40.0);
    for (fault, amps) in [("open", 0.0), ("shorted", 40e-3)] {
        let mut b = b.reopened("toml");
        b.change("-V1", Change::Fault(fault, true));
        everywhere(&b, |how, b| {
            b.run(3);
            let read = pole(b, "-R1").amps.dc;
            near(&format!("{fault}, {how}"), read, amps, 1e-6 + 0.005 * amps);
        });
    }
}

/// Os ajustes de um unijunção: a barra (Ω), a relação, o pico e o vale (A), e a resistência ligado.
#[derive(Clone, Copy)]
struct Unijunction {
    bases: f64,
    standoff: f64,
    peak: f64,
    valley: f64,
    on_ohms: f64,
}

impl Unijunction {
    /// A corrente do emissor e a que entra pela base 2, com `supply` na base 2 e `drive` por
    /// `ohms` no emissor.
    fn amps(&self, supply: f64, (drive, ohms): (f64, f64), fired: bool) -> (f64, f64) {
        let lower = self.bases * self.standoff;
        let upper = self.bases - lower;
        let lower = if fired {
            self.on_ohms.min(lower)
        } else {
            lower
        };
        let middle = |amps: f64| (supply / upper + amps) / (1.0 / upper + 1.0 / lower);
        let emitter = |amps: f64| VT * (amps / 1e-12).ln_1p() + middle(amps) + ohms * amps;
        let amps = match drive > middle(0.0) {
            true => root(0.0, drive / ohms, |i| emitter(i) - drive),
            false => 0.0,
        };
        (amps, (supply - middle(amps)) / upper)
    }
}

#[test]
fn unijuncao() {
    let b = ladder(
        &[
            part(SOURCE, "-G1", "", (72, 48), &[TOP]),
            part(RESISTOR, "-R1", "", (132, 66), &[TOP, 102]),
            part(UNIJUNCTION, "-V1", "", (132, 114), &[102, 120, BOTTOM]),
            part(RESISTOR, "-R2", "", (102, 102), &[96, 120]),
            part(SOURCE, "-G2", "", (84, 90), &[96]),
            part(GROUND, "-M1", "", (132, 156), &[BOTTOM]),
        ],
        &[(TOP, 72, 132), (120, 102, 123), (96, 84, 102)],
    );
    let start = Unijunction {
        bases: 7e3,
        standoff: 0.6,
        peak: 5e-6,
        valley: 4e-3,
        on_ohms: 50.0,
    };
    let check = |what: &str, p: Unijunction| {
        let mut b = b.reopened("toml");
        set(&mut b, "-V1", "bases", p.bases / 1e3);
        set(&mut b, "-V1", "standoff", p.standoff);
        set(&mut b, "-V1", "peak_amps", p.peak * 1e6);
        set(&mut b, "-V1", "valley_amps", p.valley * 1e3);
        set(&mut b, "-V1", "on_ohms", p.on_ohms);
        set(&mut b, "-R1", "ohms", 0.01);
        set(&mut b, "-G1", "volts", 10.0);
        // Disparado, o emissor leva o triplo da corrente de vale.
        let ohms = 10.0 / p.valley.max(2.0 * p.peak) / 3.0;
        set(&mut b, "-R2", "ohms", ohms);
        let drive_for =
            |amps: f64, fired: bool| root(0.0, 400.0, |v| p.amps(10.0, (v, ohms), fired).0 - amps);
        everywhere(&b, |how, b| {
            let mut step = |name: &str, drive: f64, fired: bool| {
                set(b, "-G2", "volts", drive);
                b.run(3);
                let what = format!("{what}, {how}: {name}");
                let (emitter, bar) = p.amps(10.0, (drive, ohms), fired);
                let read = |tag| pole(b, tag).amps.dc;
                near(&what, read("-R2"), emitter, 1e-7 + 0.005 * emitter);
                near(&what, read("-V1"), bar, 1e-6 + 0.005 * bar.abs());
            };
            step("sem emissor", 0.0, false);
            step("antes do pico", drive_for(0.8 * p.peak, false), false);
            step(
                "disparo",
                drive_for(1.2 * p.peak, false).max(drive_for(1.5 * p.valley, true)),
                true,
            );
            step("seguro", drive_for(1.2 * p.valley, true), true);
            step(
                "abaixo do vale",
                drive_for(0.5 * p.valley, true).min(drive_for(0.8 * p.peak, false)),
                false,
            );
        });
    };
    check("inicial", start);
    for bases in [100.0, 1e6] {
        check("barra", Unijunction { bases, ..start });
    }
    for standoff in [0.1, 0.95] {
        check("relação", Unijunction { standoff, ..start });
    }
    for peak in [0.01e-6, 1e-3] {
        check("pico", Unijunction { peak, ..start });
    }
    for valley in [0.01e-3, 1.0] {
        check("vale", Unijunction { valley, ..start });
    }
    for on_ohms in [1.0, 1000.0] {
        check("ligado", Unijunction { on_ohms, ..start });
    }
    let mut b = b;
    set(&mut b, "-R1", "ohms", 1000.0);
    set(&mut b, "-G1", "volts", 10.0);
    for (fault, amps) in [("open", 0.0), ("shorted", 10e-3)] {
        let mut b = b.reopened("toml");
        b.change("-V1", Change::Fault(fault, true));
        everywhere(&b, |how, b| {
            b.run(3);
            let read = pole(b, "-R1").amps.dc;
            near(&format!("{fault}, {how}"), read, amps, 1e-6 + 0.005 * amps);
        });
    }
}
