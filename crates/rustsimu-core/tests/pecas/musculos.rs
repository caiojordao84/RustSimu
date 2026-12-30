//! Os músculos pneumáticos (FS111 a FS113).
//!
//! A força de uma malha cruzada desce com o que encurta, `F · p/6 · ((1 − ε)² − 0,75²) / (1 − 0,75²)`,
//! e a borracha puxa de volta com 10 a 20 kPa. Onde para sai de igualar as duas à carga.

use crate::comum::bancada::{near, Bench};
use crate::ensaio::{rig, set, End, FORMATS, PART};
use crate::movimento::{Needle, Slide};
use rustsimu_core::editing::properties::Change;
use rustsimu_core::symbols::params::actuators as p;
use rustsimu_core::symbols::params::air::{PISTON_POSITION, STROKE};
use End::{Air, Empty};

type Sizes<'a> = &'a [(&'static str, f64)];

const WAYS: [&str; 5] = ["1", "2", "3", "4", "5"];

fn muscle(class: &str, air: &[(&str, f64)], sizes: Sizes) -> Bench {
    let ways = match class {
        "PMUS1" => 1,
        "PMUS2" => 3,
        _ => 5,
    };
    let ends = WAYS[..ways].iter().map(|way| {
        let kpa = air.iter().find(|(w, _)| w == way);
        (*way, kpa.map_or(Empty, |(_, kpa)| Air(*kpa)))
    });
    let mut b = rig(class, &ends.collect::<Vec<_>>());
    for (key, value) in sizes {
        set(&mut b, PART, key, *value);
    }
    b
}

/// Quanto encurta (em parte do comprimento) um músculo de `force` N contra uma carga.
fn shortens(force: f64, kpa: f64, load: f64) -> f64 {
    let left = |e: f64| {
        let mesh = force * kpa / 600.0 * ((1.0 - e).powi(2) - 0.5625) / 0.4375;
        mesh - load - force * (10.0 + 40.0 * e) / 600.0
    };
    let (mut low, mut high) = (0.0, 0.25);
    for _ in 0..50 {
        let middle = (low + high) / 2.0;
        if left(middle) > 0.0 {
            low = middle;
        } else {
            high = middle;
        }
    }
    low
}

/// Os milímetros que encurtou depois de assentar, em cada formato.
#[track_caller]
fn stops(what: &str, b: &Bench, stroke: f64, mm: f64) {
    within(what, b, stroke, mm, 0.0);
}

#[track_caller]
fn within(what: &str, b: &Bench, stroke: f64, mm: f64, band: f64) {
    for format in FORMATS {
        let mut b = b.reopened(format);
        b.tick_ms = 50;
        b.run_ms(6000);
        let what = format!("{what} ({format})");
        near(&what, b.position(PART) * stroke, mm, band + stroke * 0.005);
    }
}

/// O que os três têm: o tipo, o comprimento, a força de fora, a massa, o ângulo e o atrito dela.
fn pulls(class: &str) {
    // Os cilindros de lado vazios só travam: 12 N cada um. O curso deles não chega a contar.
    let extra = match class {
        "PMUS1" => 0.0,
        "PMUS2" => 12.0,
        _ => 24.0,
    };
    let at = |kpa| [("1", kpa)];
    for (kind, force) in [
        ("press_10", 472.0),
        ("press_20", 1500.0),
        ("press_40", 6000.0),
        ("screw_10", 472.0),
        ("screw_20", 1500.0),
        ("screw_40", 6000.0),
    ] {
        let mut b = muscle(class, &at(400.0), &[(p::EXTERNAL_FORCE, 100.0)]);
        b.change(PART, Change::Param(p::MUSCLE_TYPE, kind.into()));
        let mm = 250.0 * shortens(force, 400.0, 100.0 + extra);
        stops(&format!("{class} {kind}"), &b, 62.5, mm);
    }
    for length in [40.0, 250.0, 760.0] {
        let b = muscle(class, &at(300.0), &[(p::LENGTH, length)]);
        let mm = length * shortens(472.0, 300.0, extra);
        stops(&format!("{class} {length} mm"), &b, length / 4.0, mm);
    }
    // Nove metros, só com o que um cilindro de 5 m deixa.
    let mut b = muscle(class, &at(300.0), &[(p::LENGTH, 9000.0), (STROKE, 5000.0)]);
    b.tick_ms = 50;
    b.run_ms(20_000);
    let mm = 9000.0 * shortens(472.0, 300.0, extra);
    near(&format!("{class} 9 m"), b.position(PART) * 2250.0, mm, 15.0);

    // Um milhão de newtons para cada lado: não encurta, ou encurta todo, mesmo sem ar.
    stops(
        "puxado",
        &muscle(class, &at(600.0), &[(p::EXTERNAL_FORCE, 1e6)]),
        62.5,
        0.0,
    );
    stops(
        "empurrado",
        &muscle(class, &at(0.0), &[(p::EXTERNAL_FORCE, -1e6)]),
        62.5,
        62.5,
    );
    // 20 kg a prumo são 196,2 N, deitados nenhum, e a 30 graus metade.
    for (mass, angle, load) in [
        (20.0, 0.0, 0.0),
        (20.0, 30.0, 98.1),
        (20.0, 90.0, 196.2),
        (20.0, 360.0, 0.0),
        (0.0, 90.0, 0.0),
        (10_000.0, 90.0, 98_100.0),
    ] {
        let b = muscle(
            class,
            &at(500.0),
            &[(p::MASS, mass), (p::MOUNTING_ANGLE, angle)],
        );
        // A massa leva-o um pouco para lá, e o atrito dos cilindros segura-o aí.
        let [least, most] =
            [extra, -extra].map(|dry| 62.5_f64.min(250.0 * shortens(472.0, 500.0, load + dry)));
        let what = format!("{class} {mass} kg {angle}");
        within(&what, &b, 62.5, (least + most) / 2.0, (most - least) / 2.0);
    }
    // O atrito da carga: 100 kg · 9,81 · 0,2 = 196,2 N para arrancar.
    for (key, value, kpa) in [
        (p::STATIC_FRICTION, 0.2, Some(196.2)),
        (p::STATIC_FRICTION, 0.0, Some(0.0)),
        (p::STATIC_FRICTION, 2.0, None),
        (p::KINETIC_FRICTION, 2.0, None),
    ] {
        let starts_at = kpa.map(|load: f64| (load + extra + 472.0 / 60.0) / 472.0 * 600.0);
        let runs = match starts_at {
            Some(kpa) => vec![(kpa * 0.94, false), (kpa * 1.06 + 1.0, true)],
            None => vec![(600.0, false)],
        };
        for (kpa, moves) in runs {
            let mut b = muscle(class, &at(kpa), &[(p::MASS, 100.0), (key, value)]);
            b.tick_ms = 50;
            b.run_ms(6000);
            let x = b.position(PART);
            assert_eq!(x > 0.002, moves, "{class} {key} {value} {kpa}: {x}");
        }
    }
    // A andar trava com 1 kg · 9,81 · 2 = 19,6 N; é leve, e não passa do sítio.
    let kinetic = [(p::MASS, 1.0), (p::KINETIC_FRICTION, 2.0)];
    let b = muscle(class, &at(500.0), &kinetic);
    let mm = 250.0 * shortens(472.0, 500.0, 19.62 + extra);
    within(&format!("{class} atrito a andar"), &b, 62.5, mm, 0.3);

    let read = [10, 50, 100].map(|tick| {
        let mut b = muscle(class, &at(600.0), &[(p::MASS, 200.0)]);
        b.tick_ms = tick;
        b.run_ms(100);
        b.position(PART)
    });
    assert!(read[0] > 0.0 && read[0] < 0.9, "{class}: {}", read[0]);
    for x in read {
        near("outro passo", x, read[0], 0.005);
    }
    // Sem ar estica-se.
    let mut b = muscle(class, &at(600.0), &[]);
    b.run_ms(2000);
    assert!(b.active(PART), "{class} contraído");
    set(
        &mut b,
        &crate::ensaio::end_of("1"),
        rustsimu_core::symbols::params::supply::PRESSURE,
        0.0,
    );
    b.run_ms(4000);
    if class == "PMUS1" {
        near("esticado", b.position(PART), 0.0, 0.0);
    }
}

/// Os cilindros de lado: puxam com ar nas hastes e travam com ar atrás.
fn with_cylinders(class: &str, count: f64) {
    let (back, front): (&[&str], &[&str]) = match class {
        "PMUS2" => (&["2"], &["3"]),
        _ => (&["2", "4"], &["3", "5"]),
    };
    let air = |ways: &[&'static str], kpa: f64| ways.iter().map(|w| (*w, kpa)).collect::<Vec<_>>();
    // Só com ar nas hastes, encurtam-no eles.
    stops(class, &muscle(class, &air(front, 600.0), &[]), 62.5, 62.5);
    // Uma mola que o ar atrás faz: 0,31416 N por kPa e por cilindro de 20 mm.
    for (bore, kpa) in [(20.0, 300.0), (30.0, 200.0)] {
        let area = std::f64::consts::PI / 4.0 * bore * bore / 1000.0;
        let load = count * (12.0 + area * kpa);
        let mut air = air(back, kpa);
        air.push(("1", 600.0));
        let b = muscle(class, &air, &[(p::BORE, bore)]);
        let mm = 250.0 * shortens(472.0, 600.0, load);
        stops(&format!("{class} Ø{bore}"), &b, 62.5, mm);
    }
    // A haste tira área: com 1 bar, um cilindro de haste cheia já não ajuda.
    let load = (p::EXTERNAL_FORCE, 50.0);
    for (rod, helps) in [(0.0, 0.31416), (8.0, 0.26389), (1000.0, 0.0)] {
        let mut air = air(front, 100.0);
        air.push(("1", 300.0));
        let b = muscle(class, &air, &[(p::ROD_DIAMETER, rod), load]);
        let mm = 250.0 * shortens(472.0, 300.0, 50.0 + count * (12.0 - helps * 100.0));
        stops(&format!("{class} haste {rod}"), &b, 62.5, mm);
    }
    // O cilindro mais curto do que o músculo é que manda, e a posição conta-se nele.
    for (stroke, course) in [(1.0, 1.0), (40.0, 40.0), (5000.0, 62.5)] {
        let b = muscle(
            class,
            &[("1", 600.0)],
            &[(STROKE, stroke), (p::EXTERNAL_FORCE, -200.0)],
        );
        stops(&format!("{class} curso {stroke}"), &b, course, course);
    }
    // Um êmbolo de um metro com ar atrás não deixa encurtar nada.
    let mut held = air(back, 100.0);
    held.push(("1", 600.0));
    stops(
        "Ø1000",
        &muscle(class, &held, &[(p::BORE, 1000.0)]),
        62.5,
        0.0,
    );
    // Um de 1 mm só trava com o atrito.
    let mm = 250.0 * shortens(472.0, 600.0, count * 12.0);
    held[0].1 = 600.0;
    stops("Ø1", &muscle(class, &held, &[(p::BORE, 1.0)]), 62.5, mm);
    // Onde começa: puxado pelas hastes, sem ar no músculo.
    for (start, at) in [(0.0, 0.0), (31.25, 0.5), (5000.0, 1.0)] {
        let mut b = muscle(
            class,
            &[],
            &[(PISTON_POSITION, start), (p::EXTERNAL_FORCE, -10.0)],
        );
        b.tick_ms = 10;
        b.run(1);
        near(
            &format!("{class} começa em {start}"),
            b.position(PART),
            at,
            0.03,
        );
    }
    brakes(class, front);
}

/// O amortecimento dos cilindros trava o fim da contração.
fn brakes(class: &str, front: &[&'static str]) {
    let time = |sizes: Sizes| {
        let air: Vec<_> = front.iter().map(|w| (*w, 600.0)).collect();
        let long = [(p::LENGTH, 4000.0), (STROKE, 1000.0)];
        let mut b = muscle(class, &air, &[&long[..], sizes].concat());
        b.tick_ms = 10;
        let mut ticks = 0;
        let mut until = |x: f64| {
            while b.position(PART) < x && ticks < 3000 {
                b.run(1);
                ticks += 1;
            }
            f64::from(ticks) / 100.0
        };
        let from = until(0.93);
        until(0.99) - from
    };
    use p::{CUSHION_LENGTH as LENGTH, CUSHION_OPENING as OPENING};
    // Puxam os cilindros com 6 bar (0,26389 N/kPa cada), menos o atrito seco e a borracha; trava o
    // atrito dos cilindros e o do músculo, 472 N a 3 m/s.
    let count = front.len() as f64;
    for (length, opening) in [(100.0, 10.0), (100.0, 5.0), (100.0, 100.0), (1.0, 5.0)] {
        let slide = Slide {
            push: &|x| count * (158.33 - 12.0) - 472.0 * (10.0 + 10.0 * x) / 600.0,
            back: count * 3.1416e-4,
            brake: [count * 120.0 + 472.0 / 3.0, count * (188.5 - 132.0)],
            mass: 0.01,
            stroke: 1.0,
            needle: Some(Needle {
                speed: opening / 100.0,
                length: length / 1000.0,
            }),
        };
        let expected = slide.seconds([0.93, 0.99]);
        let measured = time(&[(LENGTH, length), (OPENING, opening)]);
        let what = format!("{class} {length} mm a {opening} %");
        near(&what, measured, expected, expected * 0.05 + 0.015);
    }
    let shut = time(&[(LENGTH, 100.0), (OPENING, 0.0)]);
    assert!(shut > 20.0, "{class} agulha fechada");
}

/// FS111.
#[test]
fn musculo() {
    pulls("PMUS1");
}

/// FS112.
#[test]
fn musculo_com_um_cilindro() {
    pulls("PMUS2");
    with_cylinders("PMUS2", 1.0);
}

/// FS113.
#[test]
fn musculo_com_dois_cilindros() {
    pulls("PMUS3");
    with_cylinders("PMUS3", 2.0);
}
