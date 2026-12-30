//! Os díodos e os LED (FS288 a FS293 e RS1089), com cada ajuste no mínimo, no valor inicial e no máximo.
//!
//! Os valores esperados saem das fórmulas de [`contas`], resolvidas à parte.

use super::contas::{root, Diode, VT};
use super::ensaio::{set, FORMATS};
use super::folha_da_rede::{ladder, part, BOTH};
use super::passivos::{close, everywhere, pole, text};
use crate::comum::bancada::{near, Bench};
use rustsimu_core::editing::properties::Change;
use rustsimu_core::model::ItemSimState;

const SOURCE: i32 = 3021;
const RESISTOR: i32 = 1050;
const DIODE: i32 = 3016;
const LED: i32 = 1087;
const TWO_LEDS: i32 = 1088;
const COMMON_CATHODE: i32 = 1089;
const ZENER: i32 = 1090;
const TOP: i32 = 54;
const BOTTOM: i32 = 150;

/// A ficha FS288.
const COMMON: Diode = Diode {
    volts: 0.7,
    amps: 12.6e-3,
    saturation: 7.02767e-9,
    ohms: 0.0341512,
};
/// A ficha FS289.
const RED: Diode = Diode {
    volts: 2.0,
    amps: 25e-3,
    saturation: 1e-12,
    ohms: 9.0,
};

/// Uma fonte, 1 kΩ e a peça em série. Do outro lado para o outro sentido.
fn series(tipo: i32, forward: bool) -> Bench {
    let piece = part(tipo, "-V1", "", (132, 108), &[102, BOTTOM]);
    let piece = match forward {
        true => piece,
        false => part(tipo, "-V1", "", (132, 144), &[BOTTOM, 102]).upside_down(),
    };
    ladder(
        &[
            part(SOURCE, "-G1", "24", (72, 90), BOTH),
            part(RESISTOR, "-R1", "1 kΩ", (132, 66), &[TOP, 102]),
            piece,
        ],
        &[(TOP, 72, 132), (BOTTOM, 78, 132)],
    )
}

fn supply(b: &mut Bench, volts: f64, ohms: f64) {
    set(b, "-G1", "volts", volts);
    set(b, "-R1", "ohms", ohms);
}

pub(super) fn state(b: &Bench, tag: &str) -> ItemSimState {
    let (sheet, id) = b.id_of(tag);
    b.pages[sheet].doc.sim.get(id)
}

/// A mesma corrente e a mesma tensão em cada formato e a cada ritmo.
fn reads(what: &str, b: &Bench, amps: f64, volts: f64) {
    everywhere(b, 200, |how, b| {
        let read = pole(b, "-V1");
        near(
            &format!("{what}, {how}: corrente"),
            read.amps.dc,
            amps,
            1e-7 + 0.005 * amps.abs(),
        );
        near(
            &format!("{what}, {how}: tensão"),
            read.volts.dc,
            volts,
            1e-5 + 0.005 * volts.abs(),
        );
    });
}

/// Em sentido direto, com cada ajuste no mínimo e no máximo, a 24 V por 1 kΩ e no ponto da ficha.
fn forward(tipo: i32, start: Diode, least_saturation: f64) {
    let mut b = series(tipo, true);
    let mut check = |what: &str, d: Diode| {
        set(&mut b, "-V1", "ref_volts", d.volts);
        set(&mut b, "-V1", "ref_amps", d.amps * 1e3);
        set(&mut b, "-V1", "saturation", d.saturation);
        set(&mut b, "-V1", "series_ohms", d.ohms);
        supply(&mut b, 24.0, 1000.0);
        let amps = d.through(24.0, 1000.0);
        reads(what, &b, amps, 24.0 - 1000.0 * amps);
        // Com a resistência que dá a corrente de referência, a tensão é a de referência.
        if d.volts > d.amps * d.ohms {
            let supplied = 2.0 * d.volts;
            supply(&mut b, supplied, d.volts / d.amps);
            reads(what, &b, d.amps, d.volts);
        }
    };
    check("inicial", start);
    for volts in [0.1, 100.0] {
        check(&format!("{volts} V"), Diode { volts, ..start });
    }
    for amps in [1e-3, 10.0] {
        check(&format!("{amps} A"), Diode { amps, ..start });
    }
    for saturation in [least_saturation, 100.0] {
        check(
            &format!("Is {saturation}"),
            Diode {
                saturation,
                ..start
            },
        );
    }
    if start.ohms > 0.0 {
        for ohms in [0.001, 1000.0] {
            check(&format!("{ohms} Ω"), Diode { ohms, ..start });
        }
    }
}

/// Interrompida não passa nada; em curto-circuito, passa tudo.
pub(super) fn faults(b: &Bench, amps: f64) {
    for (fault, amps) in [("open", 0.0), ("shorted", amps)] {
        let mut b = b.reopened("toml");
        b.change("-V1", Change::Fault(fault, true));
        everywhere(&b, 200, |how, b| {
            let what = format!("{fault}, {how}");
            near(
                &what,
                pole(b, "-R1").amps.dc.abs(),
                amps,
                1e-9 + 0.005 * amps,
            );
            assert_eq!(state(b, "-V1").glow, [0; 2], "{what}");
        });
    }
}

fn power(b: &Bench, watts: f64) {
    let mut b = b.reopened("toml");
    for most in [0.1, 1000.0, 100_000.0] {
        set(&mut b, "-V1", "max_watts", most);
        everywhere(&b, 100, |how, b| {
            let warned = text(b, "-V1").contains("potência acima da máxima");
            assert_eq!(warned, watts > most, "{how}, {most} W");
        });
    }
}

#[test]
fn diodo() {
    forward(DIODE, COMMON, 1e-15);
    let mut b = series(DIODE, true);
    b.run(3);
    assert!(b.active("-V1") && state(&b, "-V1").glow[0] > 0);
    faults(&b, 24e-3);
    supply(&mut b, 24.0, 10.0);
    let amps = COMMON.through(24.0, 10.0);
    power(&b, COMMON.at(amps) * amps);

    // Ao contrário só passa a saturação, até à tensão de rutura.
    let mut b = series(DIODE, false);
    reads("bloqueado", &b, -(7.02767e-9 + 24e-9), -24.0);
    b.run(3);
    assert!(!b.active("-V1"));
    supply(&mut b, 400.0, 1000.0);
    for limit in [1.0, 1000.0, 10_000.0] {
        set(&mut b, "-V1", "break_volts", limit);
        // A rutura mede-se a 1 mA.
        let at = |i: f64| limit + VT * (i / 1e-3).ln_1p();
        let amps = match limit < 400.0 {
            true => root(0.0, 0.4, |i| at(i) + 1000.0 * i - 400.0),
            false => 0.0,
        };
        everywhere(&b, 100, |how, b| {
            let read = pole(b, "-V1").amps.dc;
            near(
                &format!("{limit} V, {how}"),
                read,
                -amps,
                1e-6 + 0.005 * amps,
            );
        });
    }
}

#[test]
fn tipos_de_diodo() {
    let kind = |forward: bool, kind: &str| {
        let mut b = series(DIODE, forward);
        b.change("-V1", Change::Param("diode_kind", kind.into()));
        b
    };
    let schottky = Diode {
        volts: 0.3,
        amps: 0.1,
        saturation: 1e-6,
        ohms: 0.1,
    };
    let amps = schottky.through(24.0, 1000.0);
    reads(
        "Schottky",
        &kind(true, "schottky"),
        amps,
        24.0 - 1000.0 * amps,
    );
    let common = COMMON.through(24.0, 1000.0);
    reads("TVS", &kind(true, "tvs"), common, 24.0 - 1000.0 * common);
    // A 60 V, um TVS de 26,7 V segura a tensão; o de dois sentidos, para os dois lados.
    let clamped = |direct: bool| {
        let direct = |i: f64| if direct { COMMON.at(i) } else { 0.0 };
        root(0.0, 0.06, |i| {
            26.7 + VT * (i / 1e-3).ln_1p() + direct(i) + 1000.0 * i - 60.0
        })
    };
    for (name, forward, amps) in [
        ("tvs", false, -clamped(false)),
        ("tvs_both", true, clamped(true)),
        ("tvs_both", false, -clamped(true)),
    ] {
        let mut b = kind(forward, name);
        supply(&mut b, 60.0, 1000.0);
        reads(name, &b, amps, (60.0 - 1000.0 * amps.abs()) * amps.signum());
        b.run(3);
        assert!(b.active("-V1"), "{name}");
    }
    let mut b = kind(true, "tvs_both");
    b.run(3);
    assert!(!b.active("-V1"), "a 24 V ainda bloqueia");
    // Voltar ao normal traz de volta os valores da ficha.
    b.change("-V1", Change::Param("diode_kind", "normal".into()));
    reads("normal outra vez", &b, common, 24.0 - 1000.0 * common);
}

#[test]
fn led() {
    forward(LED, RED, 1e-15);
    let mut b = series(LED, true);
    supply(&mut b, 24.0, 10.0);
    let amps = RED.through(24.0, 10.0);
    power(&b, RED.at(amps) * amps);
    faults(&b, 2.4);
    let mut b = series(LED, false);
    b.run(3);
    assert_eq!(state(&b, "-V1").glow, [0; 2]);
    // O brilho segue a corrente, em relação à de referência.
    for (part, glow) in [
        (0.005, 0),
        (0.1, 1),
        (0.5, 2),
        (0.75, 3),
        (1.0, 4),
        (4.0, 4),
    ] {
        let mut b = series(LED, true);
        let amps = part * RED.amps;
        supply(&mut b, 24.0, (24.0 - RED.at(amps)) / amps);
        everywhere(&b, 100, |how, b| {
            assert_eq!(state(b, "-V1").glow, [glow, 0], "{part} da corrente, {how}");
        });
    }
}

/// Os três das fichas FS289 a FS291 são o mesmo LED com outra cor.
#[test]
fn cores_do_led() {
    for (colour, volts, amps) in [
        ("red", 2.0, 25e-3),
        ("green", 2.2, 30e-3),
        ("blue", 4.0, 35e-3),
    ] {
        let mut b = series(LED, true);
        b.change("-V1", Change::Param("light", colour.into()));
        supply(&mut b, 24.0, (24.0 - volts) / amps);
        reads(colour, &b, amps, volts);
    }
}

#[test]
fn led_bicolor() {
    let green = Diode {
        volts: 2.2,
        amps: 30e-3,
        ..RED
    };
    // Do borne 1 para o 2 acende o canal 2; ao contrário, o 1.
    for (forward, start, channel) in [(true, RED, 1), (false, green, 0)] {
        let keys = [
            ["ref_volts", "ref_amps", "saturation"],
            ["ref_volts_2", "ref_amps_2", "saturation_2"],
        ][channel];
        let sign = if forward { 1.0 } else { -1.0 };
        let b = series(TWO_LEDS, forward);
        let check = |d: Diode| {
            let mut b = b.reopened("toml");
            set(&mut b, "-V1", keys[0], d.volts);
            set(&mut b, "-V1", keys[1], d.amps * 1e3);
            set(&mut b, "-V1", keys[2], d.saturation);
            set(&mut b, "-V1", "series_ohms", d.ohms);
            // Sem chegar à tensão do outro canal, que está em sentido inverso.
            supply(&mut b, 24.0, 1000.0);
            let amps = d.through(24.0, 1000.0);
            reads(keys[0], &b, sign * amps, sign * (24.0 - 1000.0 * amps));
            b.run(3);
            let glow = state(&b, "-V1").glow;
            assert_eq!(glow[1 - channel], 0, "{d:?}");
            assert_eq!(glow[channel] > 0, amps > 0.01 * d.amps, "{d:?}");
        };
        check(start);
        // A tensão, a corrente, a saturação e a resistência, no mínimo e no máximo.
        [0.1, 100.0]
            .into_iter()
            .for_each(|volts| check(Diode { volts, ..start }));
        [1e-3, 10.0]
            .into_iter()
            .for_each(|amps| check(Diode { amps, ..start }));
        check(Diode {
            saturation: 1e-15,
            ..start
        });
        [0.001, 1000.0]
            .into_iter()
            .for_each(|ohms| check(Diode { ohms, ..start }));
        let mut b = b.reopened("toml");
        supply(&mut b, 24.0, 10.0);
        let amps = start.through(24.0, 10.0);
        power(&b, start.at(amps) * amps);
        faults(&b, 2.4);
    }
}

#[test]
fn led_bicolor_em_alternada() {
    let mut b = ladder(
        &[
            part(3027, "-L1", "", (72, 60), &[TOP]),
            part(3001, "-N1", "", (72, 144), &[BOTTOM]),
            part(RESISTOR, "-R1", "10 kΩ", (132, 66), &[TOP, 102]),
            part(TWO_LEDS, "-V1", "", (132, 108), &[102, BOTTOM]),
        ],
        &[(TOP, 72, 132), (BOTTOM, 72, 132)],
    );
    b.run(20);
    let glow = state(&b, "-V1").glow;
    assert!(glow[0] > 0 && glow[1] > 0, "{glow:?}");
}

#[test]
fn led_de_catodo_comum() {
    let green = Diode {
        volts: 2.2,
        amps: 30e-3,
        ..RED
    };
    let start = ladder(
        &[
            part(SOURCE, "-G1", "24", (72, 90), BOTH),
            part(RESISTOR, "-R1", "1 kΩ", (132, 60), &[TOP, 96]),
            part(RESISTOR, "-R2", "", (138, 60), &[TOP, 96]),
            part(COMMON_CATHODE, "-V1", "", (132, 96), &[96, 96, BOTTOM]),
        ],
        &[(TOP, 72, 138), (BOTTOM, 78, 135)],
    );
    let check = |first: Diode, second: Diode| {
        let mut b = start.reopened("toml");
        for (d, keys) in [
            (first, ["ref_volts", "ref_amps", "saturation"]),
            (second, ["ref_volts_2", "ref_amps_2", "saturation_2"]),
        ] {
            set(&mut b, "-V1", keys[0], d.volts);
            set(&mut b, "-V1", keys[1], d.amps * 1e3);
            set(&mut b, "-V1", keys[2], d.saturation);
            set(&mut b, "-V1", "series_ohms", d.ohms);
        }
        set(&mut b, "-R1", "ohms", 1000.0);
        set(&mut b, "-R2", "ohms", 2000.0);
        everywhere(&b, 100, |how, b| {
            close(how, pole(b, "-R1").amps.dc, first.through(24.0, 1000.0));
            close(how, pole(b, "-R2").amps.dc, second.through(24.0, 2000.0));
            let lit = [(first, 1000.0), (second, 2000.0)]
                .map(|(d, ohms)| d.through(24.0, ohms) > 0.01 * d.amps);
            assert_eq!(state(b, "-V1").glow.map(|g| g > 0), lit, "{how}");
        });
    };
    check(green, RED);
    for volts in [0.1, 100.0] {
        check(Diode { volts, ..green }, Diode { volts, ..RED });
    }
    for amps in [1e-3, 10.0] {
        check(Diode { amps, ..green }, Diode { amps, ..RED });
    }
    for saturation in [1e-15, 100.0] {
        check(
            Diode {
                saturation,
                ..green
            },
            Diode { saturation, ..RED },
        );
    }
    for ohms in [0.001, 1000.0] {
        check(Diode { ohms, ..green }, Diode { ohms, ..RED });
    }
    // O primeiro canal é o que se põe em curto-circuito.
    faults(&start, 24.0 / 1000.0);
}

#[test]
fn zener() {
    let direct = Diode {
        volts: 0.7,
        amps: 9e-3,
        saturation: 1e-10,
        ohms: 0.0,
    };
    forward(ZENER, direct, 1e-10);
    faults(&series(ZENER, true), 24e-3);
    let mut b = series(ZENER, false);
    let mut check = |volts: f64, amps: f64| {
        set(&mut b, "-V1", "zener_volts", volts);
        set(&mut b, "-V1", "zener_amps", amps * 1e3);
        // No ponto da ficha.
        supply(&mut b, 2.0 * volts, volts / amps);
        reads(&format!("{volts} V a {amps} A"), &b, -amps, -volts);
        // Com quatro vezes a corrente, quase a mesma tensão.
        supply(&mut b, 2.0 * volts, volts / amps / 4.0);
        let ohms = volts / amps / 4.0;
        let at = |i: f64| volts + VT * (i / amps).ln();
        let more = root(1e-12, 5.0 * amps, |i| at(i) + ohms * i - 2.0 * volts);
        reads(&format!("{volts} V a 4 × {amps} A"), &b, -more, -at(more));
    };
    check(10.0, 15e-3);
    check(100.0, 15e-3);
    check(1.0, 15e-3);
    check(10.0, 1e-3);
    check(10.0, 10.0);
    // Abaixo da tensão Zener, bloqueia.
    set(&mut b, "-V1", "zener_volts", 10.0);
    set(&mut b, "-V1", "zener_amps", 15.0);
    supply(&mut b, 9.0, 1000.0);
    for format in FORMATS {
        let mut b = b.reopened(format);
        b.run(3);
        near(format, pole(&b, "-V1").amps.dc, 0.0, 1e-6);
        assert!(!b.active("-V1"));
    }
    // Um Zener de 0,1 V segura 0,1 V.
    set(&mut b, "-V1", "zener_volts", 0.1);
    supply(&mut b, 24.0, 23.9 / 15e-3);
    reads("0,1 V", &b, -15e-3, -0.1);
}
