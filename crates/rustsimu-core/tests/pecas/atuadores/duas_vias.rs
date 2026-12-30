//! O que se prova em todos os cilindros de duas vias: forças, tempos, fugas e amortecimento.

use super::contas::{crosses, out, Kind, Sizes, MIDDLE};
use crate::comum::bancada::{near, Bench};
use crate::ensaio::{set, FORMATS, PART};
use crate::movimento::in_a_row;
use rustsimu_core::editing::properties::Change;
use rustsimu_core::symbols::params::actuators as p;
use rustsimu_core::symbols::params::air::{PISTON_POSITION, STROKE};

/// Tudo o que as fichas dos cilindros de duas vias têm em comum.
#[track_caller]
pub fn proves(kind: &Kind) {
    forces(kind);
    times(kind);
    leaks(kind);
    if kind.cushion == Some(true) {
        cushion(kind);
    }
    everywhere(kind);
}

pub fn forces(kind: &Kind) {
    let retract = |extra: Sizes| [&out(200.0)[..], extra].concat();
    kind.balance("1", &[]);
    kind.balance("2", &retract(&[]));
    // Diâmetros: o de 1 mm faz meio newton com 6 bar, e não vence nem o atrito mais pequeno.
    kind.balance(
        "1",
        &[
            (p::BORE, 1000.0),
            (p::MASS, 1000.0),
            (p::MOUNTING_ANGLE, 90.0),
        ],
    );
    let mut thin = kind.bench("1", 600.0, &[(p::BORE, 1.0), (p::BREAKAWAY_FORCE, 1.0)]);
    thin.run_ms(2000);
    near("êmbolo de 1 mm", thin.position(PART), 0.0, 0.0);
    if kind.rods[1] {
        for rod in [0.0, 16.0] {
            kind.balance("2", &retract(&[(p::ROD_DIAMETER, rod)]));
        }
        // Uma haste que enche o cilindro não deixa área nenhuma.
        let full = retract(&[(p::ROD_DIAMETER, 1000.0)]);
        let mut b = kind.bench("2", 600.0, &full);
        b.run_ms(2000);
        near("haste de 1000 mm", b.position(PART), 1.0, 0.0);
    }
    for breakaway in [1.0, 5000.0] {
        kind.balance("1", &[(p::BORE, 100.0), (p::BREAKAWAY_FORCE, breakaway)]);
    }
    // A carga, a subir e a descer.
    let heavy = [(p::MASS, 10.0), (p::MOUNTING_ANGLE, 30.0)];
    kind.balance("1", &heavy);
    kind.balance("1", &[(p::MASS, 10.0), (p::MOUNTING_ANGLE, 90.0)]);
    let upside = retract(&[(p::MASS, 10.0), (p::MOUNTING_ANGLE, 270.0)]);
    kind.balance("2", &upside);
    // 360 graus são zero, e 10 g não pesam.
    kind.balance("1", &[(p::MASS, 10.0), (p::MOUNTING_ANGLE, 360.0)]);
    kind.balance("1", &[(p::MASS, 0.01), (p::MOUNTING_ANGLE, 90.0)]);
    // Sem ar, uma carga pendurada cai sozinha.
    let mut b = kind.bench("1", 0.0, &[(p::MASS, 10.0), (p::MOUNTING_ANGLE, 270.0)]);
    b.run_ms(4000);
    near("pendurada", b.position(PART), 1.0, 0.0);
}

pub fn times(kind: &Kind) {
    kind.timed("1", 600.0, &[(STROKE, 1000.0)], MIDDLE);
    kind.timed("1", 300.0, &[(STROKE, 1000.0)], MIDDLE);
    kind.timed("1", 600.0, &[(STROKE, 5000.0)], MIDDLE);
    kind.timed("1", 600.0, &[(STROKE, 1.0)], [0.0, 0.9]);
    kind.timed("2", 600.0, &out(1000.0), MIDDLE);
    // O que trava, medido noutra pressão e a outra velocidade.
    for changed in [
        (p::REFERENCE_PRESSURE, 0.1),
        (p::REFERENCE_PRESSURE, 20.0),
        (p::REFERENCE_SPEED, 0.1),
        (p::REFERENCE_SPEED, 2.0),
        (p::FRICTION_FORCE, 1.0),
        (p::FRICTION_FORCE, 5000.0),
        (p::BREAKAWAY_FORCE, 100.0),
    ] {
        let stroke = if changed.1 == 5000.0 || changed.1 == 0.1 {
            200.0
        } else {
            1000.0
        };
        kind.timed("1", 600.0, &[(STROKE, stroke), changed], MIDDLE);
    }
    // Uma tonelada demora a arrancar.
    for mass in [0.01, 100.0, 1000.0] {
        kind.timed("1", 600.0, &[(STROKE, 1000.0), (p::MASS, mass)], [0.0, 0.5]);
    }
    // Começa onde se diz, e nunca para lá do curso.
    for (start, at) in [(0.0, 0.0), (120.0, 0.6), (5000.0, 1.0)] {
        let mut b = kind.bench("1", 0.0, &[(PISTON_POSITION, start)]);
        b.run_ms(1000);
        near("posição inicial", b.position(PART), at, 0.0);
    }
    dry(kind);
}

/// Sem lubrificação trava muito mais.
pub fn dry(kind: &Kind) {
    for (extra, stroke) in [(0.0, 1000.0), (10_000.0, 20.0)] {
        let (way, sizes) = ("1", [(STROKE, stroke)]);
        let expected = kind.expected("1", 600.0, &sizes, extra, MIDDLE);
        let mut b = kind.bench("1", 600.0, &sizes);
        b.change(PART, Change::Fault(p::EXCESS_FRICTION, true));
        set(&mut b, PART, p::EXTRA_FRICTION, extra);
        let what = format!("{} atrito a mais {extra}", kind.class);
        near(
            &what,
            crosses(&mut b, way, MIDDLE),
            expected,
            expected * 0.03 + 0.012,
        );
    }
    // 10⁷ N·s/m: menos de um milímetro em cinco segundos.
    let mut b = kind.bench("1", 600.0, &[]);
    b.change(PART, Change::Fault(p::EXCESS_FRICTION, true));
    set(&mut b, PART, p::EXTRA_FRICTION, 1e7);
    b.run_ms(5000);
    near("agarrado", b.position(PART), 0.0, 0.005);
}

/// Uma fuga passa tantos l/min por cada bar absoluto do lado que tem ar, e menos se do outro lado
/// houver mais de três décimos dessa pressão.
pub fn leaks(kind: &Kind) {
    let bar = |b: &Bench, way: &str| (b.kpa_at(PART, way) + 100.0) / 100.0;
    let passes = |b: &Bench, rate: f64, way: &str, to: f64, across: bool| {
        // Com amortecimento, o ar passa também pela entrada de cada câmara por onde vai: 5000 l/min
        // nominais, que são 1180 por bar.
        let door = if kind.cushion.is_some() { 1180.0 } else { 1e9 };
        let all = [door, rate.max(1e-9), door];
        in_a_row(&all[..if across { 3 } else { 2 }], bar(b, way), to)
    };
    let check = |what: &str, b: &Bench, way: &str, expected: f64| {
        let what = format!("{} {what} em {way}", kind.class);
        near(
            &what,
            b.lpm_at(PART, way),
            expected,
            expected.abs() * 0.03 + 0.05,
        );
    };
    // Uma tonelada segura o êmbolo no fundo de onde vem o ar: a outra via fica toda aberta.
    let held = |way: &str| match way {
        "1" => [
            (p::MASS, 1000.0),
            (p::MOUNTING_ANGLE, 90.0),
            (PISTON_POSITION, 0.0),
        ],
        _ => [
            (p::MASS, 1000.0),
            (p::MOUNTING_ANGLE, 270.0),
            (PISTON_POSITION, 200.0),
        ],
    };
    for rate in [0.0, 2.0, 10.0] {
        let sizes = [&held("1")[..], &[(p::LEAKAGE, rate)]].concat();
        let mut b = kind.bench("1", 600.0, &sizes);
        b.run_ms(2000);
        let expected = passes(&b, rate, "1", bar(&b, "2"), true);
        check("vazamento", &b, "1", expected);
        check("vazamento", &b, "2", -expected);
    }
    for (fault, rate, way, across) in [
        (p::INTERNAL_LEAK, p::INTERNAL_LEAK_RATE, "1", true),
        (p::LEAK_1, p::LEAK_1_RATE, "1", false),
        (p::LEAK_2, p::LEAK_2_RATE, "2", false),
    ] {
        for value in [0.0, 1.0, 100.0, 1000.0] {
            let mut b = kind.bench(way, 600.0, &held(way));
            b.change(PART, Change::Fault(fault, true));
            set(&mut b, PART, rate, value);
            b.run_ms(1000);
            let other = if way == "1" { "2" } else { "1" };
            let to = if across { bar(&b, other) } else { 1.0 };
            let expected = passes(&b, value, way, to, across);
            let what = format!("{fault} {value}");
            check(&what, &b, way, expected);
            check(&what, &b, other, if across { -expected } else { 0.0 });
        }
    }
}

/// Os segundos de um extremo ao outro da zona de amortecimento, com 1 m de curso.
pub fn braked(kind: &Kind, way: &str, sizes: Sizes, part: [f64; 2]) -> f64 {
    let start = if way == "1" { 0.0 } else { 1000.0 };
    let base = [(STROKE, 1000.0), (PISTON_POSITION, start)];
    let mut b = kind.bench(way, 600.0, &[&base[..], sizes].concat());
    crosses(&mut b, way, part)
}

pub fn cushion(kind: &Kind) {
    use p::{CUSHION_LENGTH as LENGTH, CUSHION_OPENING as OPENING};
    for way in kind.ways {
        // A agulha deixa ir o ar à velocidade de referência vezes a abertura.
        for (length, opening, part) in [
            (100.0, 10.0, [0.93, 0.99]),
            (100.0, 20.0, [0.93, 0.99]),
            (100.0, 5.0, [0.95, 0.99]),
            (100.0, 100.0, [0.93, 0.99]),
            (10.0, 2.0, [0.95, 0.998]),
            (1.0, 2.0, [0.93, 0.99]),
        ] {
            let sizes = [(STROKE, 1000.0), (LENGTH, length), (OPENING, opening)];
            let expected = kind.expected(way, 600.0, &sizes, 0.0, part);
            let measured = braked(kind, way, &sizes, part);
            let what = format!("{} {way} {length} mm a {opening} %", kind.class);
            near(&what, measured, expected, expected * 0.05 + 0.015);
        }
    }
    // Com a agulha fechada o ar fica preso, e a haste não chega ao fim.
    let mut b = kind.bench(kind.ways[0], 600.0, &[(OPENING, 0.0)]);
    b.run_ms(5000);
    let left = match kind.ways[0] {
        "1" => 1.0 - b.position(PART),
        _ => b.position(PART),
    };
    assert!(
        (0.001..0.05).contains(&left),
        "{} fechada: {left}",
        kind.class
    );
}

/// O mesmo depois de guardar e reabrir em cada formato, e com passos de 10, 50 e 100 ms.
pub fn everywhere(kind: &Kind) {
    let sizes = [
        (STROKE, 1000.0),
        (p::BORE, 32.0),
        (p::BREAKAWAY_FORCE, 20.0),
        (p::REFERENCE_SPEED, 0.5),
        (p::MASS, 5.0),
        (p::LEAKAGE, 1.5),
        (PISTON_POSITION, 100.0),
    ];
    let way = kind.ways[0];
    let mut read = Vec::new();
    for format in FORMATS {
        for tick in [10, 50, 100] {
            let mut b = kind.bench(way, 400.0, &sizes);
            b.change(PART, Change::Fault(p::EXCESS_FRICTION, true));
            set(&mut b, PART, p::EXTRA_FRICTION, 300.0);
            let mut b = b.reopened(format);
            b.tick_ms = tick;
            b.run_ms(1000);
            read.push(b.position(PART));
        }
    }
    assert!(
        (0.11..0.99).contains(&read[0]),
        "{}: {}",
        kind.class,
        read[0]
    );
    for x in &read {
        near(&format!("{} reaberto", kind.class), *x, read[0], 0.002);
    }
}
