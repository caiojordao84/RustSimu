//! Os motores de ar e os atuadores rotativos (FS107 a FS110).
//!
//! As contas são as de um eixo: o binário é a pressão vezes o que enche por radiano, e a velocidade
//! é a que faz o atrito igualar o que sobra dele.

use std::f64::consts::TAU;

use crate::comum::bancada::{near, Bench, CONTACT_NO, LAMP};
use crate::ensaio::{end_of, rig, set, End, FORMATS, PART};
use rustsimu_core::editing::properties::Change;
use rustsimu_core::symbols::params::actuators as p;
use rustsimu_core::symbols::params::supply::PRESSURE;
use End::{Air, Empty};

type Sizes<'a> = &'a [(&'static str, f64)];

fn change(b: &mut Bench, sizes: Sizes) {
    for (key, value) in sizes {
        set(b, PART, key, *value);
    }
}

fn rpm(b: &Bench) -> f64 {
    let id = b.id_of(PART).1 as u32;
    b.pages[0].doc.sim.fluids.motor_rpm(id).unwrap()
}

/// O motor com ar numa via e as outras à atmosfera.
fn motor(class: &str, way: &str, kpa: f64, sizes: Sizes) -> Bench {
    let ways: &[&'static str] = match class {
        "PAR3" => &["1", "2", "3"],
        _ => &["1", "2"],
    };
    let end = |w: &&'static str| (*w, if *w == way { Air(kpa) } else { Empty });
    let mut b = rig(class, &ways.iter().map(end).collect::<Vec<_>>());
    change(&mut b, sizes);
    b
}

/// A rotação a que assenta, em cada formato.
#[track_caller]
fn turns(what: &str, b: &Bench, expected: f64) {
    for format in FORMATS {
        let mut b = b.reopened(format);
        b.run_ms(2000);
        let margin = expected.abs() * 0.02 + 0.05;
        near(&format!("{what} ({format})"), rpm(&b), expected, margin);
    }
}

/// O mesmo arranque com passos de 10, 50 e 100 ms.
#[track_caller]
fn at_any_speed(build: impl Fn() -> Bench, read: impl Fn(&Bench) -> f64) {
    let all = [10, 50, 100].map(|tick| {
        let mut b = build();
        b.tick_ms = tick;
        b.run_ms(1000);
        read(&b)
    });
    assert!(all[0] > 0.0);
    for value in all {
        near("outro passo", value, all[0], all[0] * 0.01);
    }
}

/// FS107.
#[test]
fn motor_de_ar() {
    let rps = |kpa: f64, litres: f64, friction: f64, torque: f64| {
        60.0 / TAU * (kpa * litres / TAU - torque) / friction
    };
    // Com 6 bar: 9,549 N·m sobre 3 N·m·s/rad são 30,4 rpm, e levam 0,1 l a 7 bar em cada volta.
    for (way, sign) in [("1", 1.0), ("2", -1.0)] {
        let mut b = motor("PAR2", way, 600.0, &[]);
        turns(way, &b, sign * 30.40);
        b.run_ms(2000);
        near("consumo", b.lpm_at(PART, way), 21.28, 0.3);
        assert!(b.active(PART));
        assert_eq!(
            b.pages[0].doc.sim.get(b.id_of(PART).1).motor_dir,
            sign as i8
        );
    }
    for (litres, friction, torque) in [
        (0.1, 3.0, 5.0),
        // O de fora vence o ar, e o motor gira ao contrário.
        (0.1, 3.0, 12.0),
        (0.1, 3.0, 1000.0),
        (0.1, 3.0, -1000.0),
        (0.1, 100.0, 0.0),
        (0.001, 0.05, 0.0),
        (1.0, 30.0, 0.0),
    ] {
        let sizes = [
            (p::DISPLACEMENT, litres),
            (p::FRICTION, friction),
            (p::EXTERNAL_TORQUE, torque),
        ];
        let what = format!("{sizes:?}");
        turns(
            &what,
            &motor("PAR2", "1", 600.0, &sizes),
            rps(600.0, litres, friction, torque),
        );
    }
    // Cinco litros por volta são mais do que a fonte dá: a rotação é o ar que chega sobre o volume.
    let mut big = motor(
        "PAR2",
        "1",
        600.0,
        &[(p::DISPLACEMENT, 5.0), (p::FRICTION, 0.001)],
    );
    big.run_ms(3000);
    let filled = big.lpm_at(PART, "1") / (5.0 * (big.kpa_at(PART, "1") + 100.0) / 100.0);
    near("5 l por volta", rpm(&big), filled, filled * 0.03);
    // A inércia: ao fim de J / atrito segundos está a 63,2 %.
    for inertia in [0.0001, 3.0, 10.0] {
        let mut b = motor("PAR2", "1", 600.0, &[(p::INERTIA, inertia)]);
        b.run_ms(1000);
        let expected = 30.40 * (1.0 - (-3.0 / inertia).exp());
        near(&format!("inércia {inertia}"), rpm(&b), expected, 0.4);
    }
    at_any_speed(|| motor("PAR2", "1", 600.0, &[(p::INERTIA, 5.0)]), rpm);
    let mut b = motor("PAR2", "1", 0.0, &[]);
    b.run_ms(1000);
    assert_eq!((rpm(&b), b.active(PART)), (0.0, false), "sem ar");
}

/// FS108.
#[test]
fn motor_com_escape_central() {
    // A placa: 975 rpm e 0,62 N·m a 3 bar, 1950 em vazio. O binário desce a direito.
    let speed = |kpa: f64, [nominal, rpm, torque, ratio]: [f64; 4], load: f64| {
        let still = torque * ratio / (ratio - 1.0);
        (rpm * ratio * (kpa / nominal - load / still)).max(0.0)
    };
    let plate = [300.0, 975.0, 0.62, 2.0];
    for (way, sign) in [("1", 1.0), ("2", -1.0)] {
        for (kpa, load) in [(300.0, 0.0), (300.0, 0.62), (150.0, 0.0), (300.0, 1.3)] {
            let b = motor("PAR3", way, kpa, &[(p::EXTERNAL_TORQUE, load)]);
            turns(
                &format!("{way} {kpa} {load}"),
                &b,
                sign * speed(kpa, plate, load),
            );
        }
    }
    let plates: [[f64; 4]; 7] = [
        [100.0, 975.0, 0.62, 2.0],
        [2000.0, 975.0, 0.62, 2.0],
        [300.0, 1.0, 0.62, 2.0],
        [300.0, 10_000.0, 0.01, 2.0],
        [300.0, 100.0, 100.0, 2.0],
        [300.0, 975.0, 0.62, 1.001],
        [300.0, 100.0, 0.62, 10.0],
    ];
    for changed in plates {
        let [nominal, rpm, torque, ratio] = changed;
        let sizes = [
            (p::NOMINAL_PRESSURE, nominal / 1000.0),
            (p::NOMINAL_SPEED, rpm),
            (p::NOMINAL_TORQUE, torque),
            (p::IDLE_RATIO, ratio),
            (p::INERTIA, 1e-6),
        ];
        // Com um quarto do binário que faz parado.
        let load = 0.25 * torque * ratio / (ratio - 1.0);
        let load = (load * 1000.0).round() / 1000.0;
        let load = if load > 100.0 { 0.0 } else { load };
        let kpa = nominal.min(600.0);
        let mut b = motor("PAR3", "1", kpa, &sizes);
        // Abaixo da pressão nominal faz menos binário: mede-se em vazio.
        let load = if kpa < nominal { 0.0 } else { load };
        set(&mut b, PART, p::EXTERNAL_TORQUE, load);
        if torque * ratio / (ratio - 1.0) * rpm < 5_000.0 {
            turns(
                &format!("{changed:?} {load}"),
                &b,
                speed(kpa, changed, load),
            );
        } else {
            // Um motor de muitos kW: a fonte não chega, e a pressão que lhe resta é que manda.
            b.run_ms(3000);
            let left = b.kpa_at(PART, "1") - b.kpa_at(PART, "3");
            let expected = speed(left, changed, load);
            near(
                &format!("{changed:?}"),
                self::rpm(&b),
                expected,
                expected * 0.05,
            );
        }
    }
    // Um travão para o motor; um binário motor passa por ele e inverte-o.
    let mut b = motor("PAR3", "1", 300.0, &[(p::EXTERNAL_TORQUE, 100.0)]);
    turns("travado", &b, 0.0);
    b.change(PART, Change::Param(p::TORQUE_KIND, "drives".into()));
    set(&mut b, PART, p::EXTERNAL_TORQUE, 1.86);
    turns("arrastado", &b, -975.0);
    // A inércia: atrito 1,24 N·m / 204,2 rad/s, e J / atrito = 1 s com 0,006072 kg·m².
    let mut b = motor("PAR3", "1", 300.0, &[(p::INERTIA, 0.006_072)]);
    b.run_ms(1000);
    near("a arrancar", rpm(&b), 1950.0 * 0.632, 25.0);
    let mut b = motor("PAR3", "1", 300.0, &[(p::INERTIA, 10.0)]);
    b.run_ms(1000);
    near(
        "com 10 kg·m²",
        rpm(&b),
        1950.0 * (1.0 - (-0.000_607_2_f64).exp()),
        0.1,
    );
    // Quatro quintos do ar saem pelo escape do meio: 1950 × 0,02597 l × 4 bar.
    let mut b = motor("PAR3", "1", 300.0, &[]);
    b.run_ms(3000);
    for (way, share) in [("1", 1.0), ("2", -0.2), ("3", -0.8)] {
        near(way, b.lpm_at(PART, way), share * 202.6, 4.0);
    }
    at_any_speed(|| motor("PAR3", "1", 300.0, &[(p::INERTIA, 0.02)]), rpm);
    pulses();
}

/// Um contacto com a TAG do motor fecha tantas vezes por volta quantas se dizem.
fn pulses() {
    for (pulses, expected) in [(0.0, 0), (1.0, 10), (3.0, 30), (20.0, 200)] {
        // 60 rpm em vazio: dez voltas em dez segundos.
        let sizes = [
            (p::NOMINAL_SPEED, 30.0),
            (p::PULSES, pulses),
            (p::INERTIA, 1e-6),
        ];
        let mut b = motor("PAR3", "1", 300.0, &sizes);
        b.branch(900, (CONTACT_NO, PART), (LAMP, "9H1"));
        b.tick_ms = 10;
        let (mut closed, mut before) = (0, false);
        for _ in 0..1000 {
            b.run(1);
            let now = b.active("9H1");
            closed += i32::from(now && !before);
            before = now;
        }
        let margin = 1 + expected / 50;
        assert!((closed - expected).abs() <= margin, "{pulses}: {closed}");
    }
}

/// O rotativo com ar em 1, ou em 2, e os graus a que está depois de assentar.
fn rotary(class: &str, way: &str, kpa: f64, sizes: Sizes) -> Bench {
    let end = |w: &'static str| (w, if w == way { Air(kpa) } else { Empty });
    let mut b = rig(class, &["1", "2"].map(end));
    change(&mut b, sizes);
    b
}

#[track_caller]
fn starts(what: &str, build: impl Fn(f64) -> Bench, expected: f64) {
    for (factor, moves) in [(0.97, false), (1.03, true)] {
        let mut b = build(expected * factor);
        b.run_ms(100);
        let start = b.position(PART);
        b.tick_ms = 50;
        b.run_ms(8000);
        let moved = (b.position(PART) - start).abs();
        assert_eq!(moved > 0.004, moves, "{what} {factor}: {moved}");
    }
}

/// O que os dois têm: de onde partem, até onde vão, a que ritmo e contra que binário. `per_kpa` é
/// o binário por kPa.
fn swings(class: &str, per_kpa: f64) {
    for (max, start) in [(180.0, 0.0), (1.0, 0.0), (360.0, 90.0), (180.0, 360.0)] {
        let sizes = [(p::MAX_ANGLE, max), (p::START_ANGLE, start)];
        let from = f64::min(start / max, 1.0);
        for (way, kpa, to) in [("1", 0.0, from), ("1", 600.0, 1.0), ("2", 600.0, 0.0)] {
            for format in FORMATS {
                let mut b = rotary(class, way, kpa, &sizes).reopened(format);
                b.tick_ms = 50;
                b.run_ms(3000);
                near(
                    &format!("{class} {way} {kpa} {sizes:?}"),
                    b.position(PART),
                    to,
                    0.001,
                );
            }
        }
    }
    // Meia volta com um atrito de 3 e de 10: ao fim de um segundo, os radianos do ritmo dele.
    for friction in [3.0, 10.0, 100.0] {
        let slow = if class == "PARO" {
            friction
        } else {
            friction / 3.0
        };
        let mut b = rotary(
            class,
            "1",
            600.0,
            &[(p::FRICTION, slow), (p::MAX_ANGLE, 360.0)],
        );
        b.run_ms(1000);
        let expected = 600.0 * per_kpa / slow / TAU;
        near(
            &format!("{class} atrito {slow}"),
            b.position(PART),
            expected,
            expected * 0.02 + 0.003,
        );
    }
    // No atrito mínimo chega ao fim em menos de um décimo de segundo.
    let mut b = rotary(class, "1", 600.0, &[(p::FRICTION, 0.01)]);
    b.run_ms(200);
    near("atrito mínimo", b.position(PART), 1.0, 0.0);
    // A inércia: x = ½ · M / J · t² enquanto o atrito mal conta.
    let mut b = rotary(class, "1", 600.0, &[(p::INERTIA, 1.0), (p::FRICTION, 0.01)]);
    b.run_ms(500);
    near(
        "inércia",
        b.position(PART),
        (0.125 * 600.0 * per_kpa / TAU * 2.0).min(1.0),
        0.02,
    );
    // O binário de fora, dos dois lados.
    let half = (300.0 * per_kpa * 1000.0).round() / 1000.0;
    starts(
        "contra o avanço",
        |kpa| rotary(class, "1", kpa, &[(p::EXTERNAL_TORQUE, half)]),
        half / per_kpa,
    );
    let back = [(p::EXTERNAL_TORQUE, -half), (p::START_ANGLE, 180.0)];
    starts(
        "contra o recuo",
        |kpa| rotary(class, "2", kpa, &back),
        half / per_kpa,
    );
    for (torque, to) in [(1000.0, 0.0), (-1000.0, 1.0)] {
        let sizes = [(p::EXTERNAL_TORQUE, torque), (p::START_ANGLE, 90.0)];
        let mut b = rotary(class, "1", 600.0, &sizes);
        b.run_ms(3000);
        near("1000 N·m", b.position(PART), to, 0.0);
    }
    at_any_speed(
        || rotary(class, "1", 600.0, &[(p::FRICTION, 5.0)]),
        |b| b.position(PART),
    );
    ends_switch(class);
}

/// Os fins de curso do princípio e do fim fecham contactos.
fn ends_switch(class: &str) {
    let mut b = rotary(class, "1", 0.0, &[]);
    for (x, tag, lamp) in [(900, "1S1", "9H1"), (960, "1S2", "9H2")] {
        b.branch(x, (CONTACT_NO, tag), (LAMP, lamp));
    }
    let id = b.id_of(PART).1;
    let item = b.doc(0).items.iter_mut().find(|i| i.id == id).unwrap();
    item.set_fluid_links("1S1", "1S2");
    b.run_ms(200);
    assert_eq!([b.active("9H1"), b.active("9H2")], [true, false], "{class}");
    set(&mut b, &end_of("1"), PRESSURE, 0.6);
    b.run_ms(3000);
    assert_eq!([b.active("9H1"), b.active("9H2")], [false, true], "{class}");
}

/// FS109: 0,1 l por volta fazem 9,549 N·m com 6 bar.
#[test]
fn atuador_rotativo() {
    swings("PARO", 0.1 / TAU);
    for litres in [0.01, 1000.0] {
        let torque = 100.0 * litres / TAU;
        let torque = (torque * 1000.0).round() / 1000.0;
        // Mil litros por volta fazem 15,9 kN·m com 1 bar, mais do que o binário maior da ficha.
        let torque = f64::min(torque, 1000.0);
        let sizes = [(p::DISPLACEMENT, litres), (p::EXTERNAL_TORQUE, torque)];
        let expected = torque / litres * TAU;
        starts(
            &format!("{sizes:?}"),
            |kpa| rotary("PARO", "1", kpa, &sizes),
            expected,
        );
    }
}

/// FS110: o mesmo, com um peso na ponta de um braço.
#[test]
fn atuador_rotativo_com_carga() {
    swings("PAROC", 2.0 / 600.0);
    for torque in [0.01, 1000.0] {
        let sizes = [
            (p::TORQUE_AT_6_BAR, torque),
            (p::EXTERNAL_TORQUE, torque / 2.0),
            (p::FRICTION, 0.01),
        ];
        starts(
            &format!("{sizes:?}"),
            |kpa| rotary("PAROC", "1", kpa, &sizes),
            300.0,
        );
    }
    // 1 kg a 100 mm: 0,981 N·m com o braço na horizontal, que 294,3 kPa vencem. Da direita o peso
    // ajuda; de cima e de baixo começa em equilíbrio.
    let load = |arm: &str, kpa: f64, more: Sizes| {
        let sizes = [
            &[(p::MASS, 1.0), (p::ARM_LENGTH, 100.0), (p::FRICTION, 1.0)],
            more,
        ]
        .concat();
        let mut b = rotary("PAROC", "1", kpa, &sizes);
        b.change(PART, Change::Param(p::ARM, arm.into()));
        b
    };
    starts("da esquerda", |kpa| load("left", kpa, &[]), 294.3);
    for (arm, kpa, degrees) in [
        ("right", 0.0, 90.0),
        ("top", 0.0, 180.0),
        ("bottom", 0.0, 0.0),
        // Metade do binário para o braço 30 graus acima da vertical de baixo.
        ("bottom", 147.15, 30.0),
        ("right", 147.15, 120.0),
    ] {
        for format in FORMATS {
            let start = if arm == "top" { 5.0 } else { 0.0 };
            let mut b = load(arm, kpa, &[(p::START_ANGLE, start)]).reopened(format);
            b.tick_ms = 50;
            b.run_ms(30_000);
            near(
                &format!("{arm} {kpa} ({format})"),
                b.position(PART) * 180.0,
                degrees,
                1.0,
            );
        }
    }
    // A massa e o braço, do mínimo ao máximo: o que conta é o produto.
    for (mass, arm, kpa) in [
        (0.0, 10_000.0, None),
        (10.0, 10.0, Some(294.3)),
        (100.0, 1.0, Some(294.3)),
        (10_000.0, 1.0, None),
        (0.01, 10_000.0, Some(294.3)),
    ] {
        let sizes = [(p::MASS, mass), (p::ARM_LENGTH, arm), (p::FRICTION, 1.0)];
        match kpa {
            Some(kpa) => starts(
                &format!("{sizes:?}"),
                |k| rotary("PAROC", "1", k, &sizes),
                kpa,
            ),
            None => {
                let mut b = rotary("PAROC", "1", 600.0, &sizes);
                b.tick_ms = 50;
                b.run_ms(8000);
                near(
                    &format!("{sizes:?}"),
                    b.position(PART),
                    f64::from(mass == 0.0),
                    0.0,
                );
            }
        }
    }
    // Com o eixo na vertical o peso não conta, mas a inércia dele sim.
    let mut b = load("left", 100.0, &[]);
    b.change(PART, Change::Param(p::AXIS, p::VERTICAL.into()));
    b.tick_ms = 50;
    b.run_ms(20_000);
    near("eixo vertical", b.position(PART), 1.0, 0.0);
}
