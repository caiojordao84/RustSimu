//! Os medidores de óleo: manómetros, indicador de pressão e medidores de vazão (FS251 a FS253, FS256
//! e FS257).

use std::f64::consts::TAU;

use crate::circuito_oleo::{end_of, pumped, rig, root, through, End};
use crate::comum::bancada::{near, Bench, CONTACT_NO, LAMP};
use crate::ensaio::{set, FORMATS, PART};
use rustsimu_core::editing::properties::Change;
use rustsimu_core::sim::fluids::{flow_meter_volts, live_reading_in};
use rustsimu_core::symbols::params::actuators::{DISPLACEMENT, FRICTION, INERTIA, LEAKAGE, PULSES};
use rustsimu_core::symbols::params::flow::SWITCH_PRESSURE;
use rustsimu_core::symbols::params::meters::{SHOWS, TOTAL};
use rustsimu_core::symbols::params::oil_meters as p;
use rustsimu_core::symbols::params::oil_supply::{MAX_PRESSURE, RESISTANCE};
use rustsimu_core::symbols::pneu::symbols::leitura_manometro;
use rustsimu_core::text::i18n::AppLanguage;
use End::{Hose, Pump, Shut, Tank};

const SPEEDS: [u64; 3] = [100, 50, 10];

/// O que se lê na peça, depois de assentar, em cada formato e a cada velocidade.
#[track_caller]
fn reads(what: &str, class: &str, b: &Bench, expected: &str) {
    for (format, tick) in FORMATS.into_iter().zip(SPEEDS) {
        let mut b = b.reopened(format);
        b.tick_ms = tick;
        b.run_ms(2000);
        let text = leitura_manometro(class, b.stroke(PART));
        assert_eq!(text, expected, "{what} ({format}, {tick} ms)");
    }
}

/// FS251. Lê em bar a pressão de um tubo tapado, que é a máxima da bomba.
#[test]
fn manometro() {
    for (bar, text) in [(0.0, "0"), (35.0, "35"), (120.0, "120"), (400.0, "400")] {
        let end = if bar == 0.0 { Tank } else { Pump(5.0, bar) };
        reads(
            &format!("{bar} bar"),
            "HMANO",
            &rig("HMANO", &[("1", end)]),
            text,
        );
    }
}

/// FS252.
#[test]
fn manometro_diferencial() {
    for (one, two, text) in [
        (50.0, 20.0, "30.0"),
        (20.0, 50.0, "-30.0"),
        (12.5, 12.5, "0.0"),
        (12.5, 5.0, "7.5"),
        (400.0, 1.0, "399.0"),
    ] {
        let b = rig("HMAND", &[("1", Pump(5.0, one)), ("2", Pump(5.0, two))]);
        reads(&format!("{one} {two}"), "HMAND", &b, text);
    }
    // Com a segunda tomada solta, mede contra a atmosfera; e por dentro não passa óleo.
    let mut b = rig("HMAND", &[("1", Pump(5.0, 40.0))]);
    reads("solta", "HMAND", &b, "40.0");
    b.run_ms(100);
    assert!(b.active(PART));
    let b = rig("HMAND", &[("1", Pump(5.0, 40.0)), ("2", Tank)]);
    reads("ao reservatório", "HMAND", &b, "40.0");
}

/// FS253.
#[test]
fn indicador_de_pressao() {
    for (setting, below, above) in [
        (3.0, 29.7, 30.3),
        (3.0, 10.0, 30.0),
        (0.0, 0.0, 1.0),
        (40.0, 395.0, 400.0),
    ] {
        for (format, tick) in FORMATS.into_iter().zip(SPEEDS) {
            for (bar, lit) in [(below, false), (above, true)] {
                if setting == 0.0 && !lit {
                    // A zero, sem pressão nenhuma já está aceso.
                    continue;
                }
                let mut b = rig("HPIND", &[("1", Pump(5.0, bar))]);
                set(&mut b, PART, SWITCH_PRESSURE, setting);
                let mut b = b.reopened(format);
                b.tick_ms = tick;
                b.run_ms(1000);
                assert_eq!(b.active(PART), lit, "{setting} {bar} ({format})");
            }
        }
    }
    // Apaga-se quando a pressão desce; e no mínimo está sempre aceso.
    let mut b = rig("HPIND", &[("1", Pump(5.0, 100.0))]);
    b.run_ms(1000);
    assert!(b.active(PART));
    let mut b = rig("HPIND", &[("1", Tank)]);
    b.run_ms(1000);
    assert!(!b.active(PART), "sem pressão");
    set(&mut b, PART, SWITCH_PRESSURE, -0.1);
    b.run_ms(1000);
    assert!(b.active(PART), "a -1 bar");
}

/// FS256. Lê o que passa, sem sinal, ou os litros que já passaram.
#[test]
fn medidor_de_vazao() {
    let ends = |back: bool| match back {
        false => [("1", Pump(8.0, 100.0)), ("2", Hose(0.5))],
        true => [("2", Pump(8.0, 100.0)), ("1", Hose(0.5))],
    };
    for back in [false, true] {
        reads("8 l/min", "HVAZ", &rig("HVAZ", &ends(back)), "8.0");
    }
    // O que se perde nele: a resistência vezes o quadrado do que passa.
    for resistance in [1e-6, 0.001, 1.0, 1000.0] {
        let mut b = rig("HVAZ", &ends(false));
        set(&mut b, PART, RESISTANCE, resistance);
        b.run_ms(2000);
        let lpm = root([0.0, 8.0], |q| {
            pumped(8.0, (resistance + 0.5) * q * q, 100.0) - q
        });
        let what = format!("resistência {resistance}");
        near(&what, b.lpm_at(PART, "1"), lpm, lpm * 0.01 + 1e-3);
        let lost = b.oil_bar(PART, "1") - b.oil_bar(PART, "2");
        near(
            &what,
            lost,
            resistance * lpm * lpm,
            resistance * lpm * lpm * 0.02 + 0.05,
        );
        near(
            &what,
            through(lost, 0.0, resistance.max(1e-3)),
            lpm,
            f64::INFINITY,
        );
    }
    // 8 l/min em 30 segundos são 4 litros; ao parar, os que contou ficam lá.
    for tick in SPEEDS {
        let mut b = rig("HVAZ", &ends(false));
        b.change(PART, Change::Param(SHOWS, TOTAL.into()));
        b.tick_ms = tick;
        b.run_ms(30_000);
        assert_eq!(
            leitura_manometro("HVAZ", b.stroke(PART)),
            "4.0",
            "{tick} ms"
        );
        set(&mut b, &end_of("1"), MAX_PRESSURE, 0.1);
        b.run_ms(100);
        assert!(b.stroke(PART) > 0);
    }
    let mut b = rig("HVAZ", &[("1", Shut), ("2", Tank)]);
    b.run_ms(500);
    assert!(!b.active(PART), "sem óleo a passar");
}

const WAYS: [&str; 2] = ["A", "B"];

fn meter(way: &str, lpm: f64) -> Bench {
    let end = |port| (port, if port == way { Pump(lpm, 200.0) } else { Tank });
    rig("HVAZM", &WAYS.map(end))
}

fn part_of(b: &Bench) -> &rustsimu_core::model::SchematicItem {
    let items = &b.pages[0].doc.items;
    items.iter().find(|i| i.tag == PART).unwrap()
}

/// A vazão que o tacómetro vê (l/min): a que passa, menos a que foge sem o fazer girar.
fn by_turns(lpm: f64, cm3: f64, friction: f64, leak: f64) -> f64 {
    // 1 bar em 1 cm³ por volta são 0,1 / 2π N·m.
    let per_radian = 0.1 * cm3 / TAU;
    root([0.0, lpm], |q| {
        let rad_s = q * 1000.0 / cm3 * TAU / 60.0;
        let bar = friction * rad_s / per_radian;
        pumped(lpm, bar, 200.0) - leak * bar - q
    })
}

/// FS257.
#[test]
fn medidor_com_motor_e_tacometro() {
    for (way, sign) in [("A", 1.0), ("B", -1.0)] {
        for (cm3, friction, leak) in [
            (8.2, 0.0108, 0.0126),
            (0.1, 0.001, 0.0),
            (5000.0, 0.0108, 0.0126),
            (8.2, 0.001, 0.0126),
            (8.2, 100.0, 0.0126),
            (8.2, 0.0108, 0.0),
            (8.2, 0.0108, 10.0),
        ] {
            let mut b = meter(way, 6.0);
            for (key, value) in [(DISPLACEMENT, cm3), (FRICTION, friction), (LEAKAGE, leak)] {
                set(&mut b, PART, key, value);
            }
            b.change(PART, Change::Param(p::DIRECTION, p::SIGNED.into()));
            b.run_ms(3000);
            let expected = sign * by_turns(6.0, cm3, friction, leak);
            let what = format!("{way} {cm3} {friction} {leak}");
            // De 0 a 10 l/min, de 0 a 10 V.
            let volts = flow_meter_volts(part_of(&b), &b.pages[0].doc.sim);
            near(
                &what,
                volts,
                expected.max(0.0),
                expected.abs() * 0.015 + 0.01,
            );
            let shown = leitura_manometro("HVAZM", b.stroke(PART));
            near(
                &what,
                shown.parse().unwrap(),
                expected,
                expected.abs() * 0.015 + 0.06,
            );
        }
    }
    // Sem contar o sentido, lê o mesmo dos dois lados: os 6 l/min menos 0,08 que fogem.
    for way in WAYS {
        reads(way, "HVAZM", &meter(way, 6.0), "5.9");
    }
    // A escala, também virada ao contrário e com o mínimo abaixo de zero.
    let scale = |way: &str, points: [f64; 4], signed: bool| {
        let mut b = meter(way, 6.0);
        let keys = [
            p::LOWEST_FLOW,
            p::HIGHEST_FLOW,
            p::LOWEST_VOLTS,
            p::HIGHEST_VOLTS,
        ];
        for (key, value) in keys.into_iter().zip(points) {
            set(&mut b, PART, key, value);
        }
        // Sem fuga, passa tudo pelo motor.
        set(&mut b, PART, LEAKAGE, 0.0);
        if signed {
            b.change(PART, Change::Param(p::DIRECTION, p::SIGNED.into()));
        }
        b.run_ms(2000);
        flow_meter_volts(part_of(&b), &b.pages[0].doc.sim)
    };
    for (way, points, signed, volts) in [
        ("A", [-10.0, 10.0, 0.0, 10.0], true, 8.0),
        ("B", [-10.0, 10.0, 0.0, 10.0], true, 2.0),
        ("B", [-10.0, 10.0, 0.0, 10.0], false, 8.0),
        ("A", [-500.0, 500.0, -100.0, 100.0], true, 1.2),
        ("A", [0.0, 10.0, 100.0, -100.0], true, -20.0),
        ("A", [0.0, 5.0, 0.0, 10.0], true, 10.0),
        ("A", [7.0, 10.0, 2.0, 10.0], true, 2.0),
    ] {
        near(
            &format!("{way} {points:?}"),
            scale(way, points, signed),
            volts,
            0.1,
        );
    }
    // 6 l/min em 10 cm³ são 600 rpm. Com 1 kg·m² e 200 bar, 31,8 N·m, ainda só leva meio segundo
    // vezes 31,8 rad/s: 152 rpm, menos o atrito.
    let mut b = meter("A", 6.0);
    for (key, value) in [(DISPLACEMENT, 10.0), (LEAKAGE, 0.0), (INERTIA, 1.0)] {
        set(&mut b, PART, key, value);
    }
    b.run_ms(500);
    let volts = flow_meter_volts(part_of(&b), &b.pages[0].doc.sim);
    near("inércia", volts, 1.52, 0.04);
    let told = |b: &Bench| {
        let sim = &b.pages[0].doc.sim;
        live_reading_in(AppLanguage::PtPt, part_of(b), sim)
    };
    set(&mut b, PART, INERTIA, 0.0001);
    let mut b = b.reopened("toml");
    b.run_ms(2000);
    assert_eq!(told(&b).as_deref(), Some("600 rpm · 6.0 V"));
    let mut b = rig("HVAZM", &[("A", Shut), ("B", Tank)]);
    b.run_ms(500);
    assert!(!b.active(PART), "sem óleo a passar");
}

/// Um contacto com a TAG do medidor fecha uma vez por impulso: 1,2 l/min em 10 cm³ são 2 voltas por
/// segundo.
#[test]
fn os_impulsos_do_medidor_fecham_um_contacto() {
    for (pulses, times) in [(0.0, 0), (1.0, 20), (3.0, 60), (20.0, 400)] {
        let mut b = meter("A", 1.2);
        for (key, value) in [(DISPLACEMENT, 10.0), (LEAKAGE, 0.0), (PULSES, pulses)] {
            set(&mut b, PART, key, value);
        }
        b.branch(900, (CONTACT_NO, PART), (LAMP, "H1"));
        b.tick_ms = 5;
        b.run_ms(100);
        let mut before = b.active("H1");
        let mut closed = 0;
        for _ in 0..2000 {
            b.run(1);
            let now = b.active("H1");
            closed += i32::from(now && !before);
            before = now;
        }
        near(
            &format!("{pulses} por volta"),
            closed.into(),
            times.into(),
            0.02 * f64::from(times) + 1.0,
        );
    }
}
