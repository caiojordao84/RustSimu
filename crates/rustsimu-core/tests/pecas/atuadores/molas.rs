//! O que se prova nos cilindros de simples ação: as molas, e o resto com uma só via.

use super::contas::{crosses, Kind, Sizes, MIDDLE};
use super::duas_vias::everywhere;
use crate::comum::bancada::near;
use crate::ensaio::{set, PART};
use crate::movimento::{Needle, Slide};
use rustsimu_core::editing::properties::Change;
use rustsimu_core::symbols::params::actuators as p;
use rustsimu_core::symbols::params::air::{PISTON_POSITION, STROKE};

/// As molas: a pressão que as vence no princípio e no fim do curso, com o atrito seco.
pub fn springs(kind: &Kind) {
    let way = kind.ways[0];
    let side = usize::from(way == "2");
    let rest = side as f64;
    let away = |x: f64| (x - rest).abs();
    let dry = 12.0 / kind.areas(&[])[side] / 1000.0;
    for (start, end) in [(0.05, 0.1), (0.0, 0.1), (0.2, 0.2), (0.0, 0.0)] {
        let sizes = [(p::SPRING_START, start), (p::SPRING_END, end)];
        kind.starts_at(way, start * 1000.0 + dry, &sizes);
        // Com um pouco mais do que a força no fim do curso, chega lá.
        let mut b = kind.bench(way, end * 1000.0 + dry + 15.0, &sizes);
        b.tick_ms = 50;
        b.run_ms(8000);
        near("fim do curso", away(b.position(PART)), 1.0, 0.002);
    }
    // A meio, para onde a mola iguala o ar.
    let mut b = kind.bench(way, 75.0 + dry, &[]);
    b.tick_ms = 50;
    b.run_ms(8000);
    near("a meio", away(b.position(PART)), 0.5, 0.02);
    // Uma mola de 10 MPa no fim: com 6 bar anda (600 − 50 − atrito) / 9950 do curso.
    let mut b = kind.bench(way, 600.0, &[(p::SPRING_END, 10.0)]);
    b.run_ms(3000);
    near(
        "mola dura",
        away(b.position(PART)),
        (550.0 - dry) / 9950.0,
        0.003,
    );
    let mut b = kind.bench(
        way,
        600.0,
        &[(p::SPRING_START, 10.0), (p::SPRING_END, 10.0)],
    );
    b.run_ms(3000);
    near("não a vence", away(b.position(PART)), 0.0, 0.0);
    // Sem ar volta sozinho; e uma carga mais forte do que a mola não o deixa.
    // A posição de que parte conta-se do repouso.
    let far = 200.0;
    let mut b = kind.bench(way, 0.0, &[(PISTON_POSITION, far)]);
    b.run_ms(8000);
    near("volta", away(b.position(PART)), 0.0, 0.0);
    let angle = if side == 0 { 270.0 } else { 90.0 };
    let load = [
        (PISTON_POSITION, far),
        (p::MASS, 30.0),
        (p::MOUNTING_ANGLE, angle),
    ];
    if kind.pistons == 1.0 {
        let mut b = kind.bench(way, 0.0, &load);
        b.run_ms(4000);
        near("carregado não volta", away(b.position(PART)), 1.0, 0.0);
    }
}

/// O que os de simples ação têm, além da mola.
pub fn single(kind: &Kind) {
    springs(kind);
    let way = kind.ways[0];
    let side = usize::from(way == "2");
    let none = [(p::SPRING_START, 0.0), (p::SPRING_END, 0.0)];
    let with = |more: Sizes| [&none[..], &[(STROKE, 1000.0)], more].concat();
    for more in [
        (p::REFERENCE_PRESSURE, 0.1),
        (p::REFERENCE_PRESSURE, 20.0),
        (p::REFERENCE_SPEED, 0.2),
        (p::REFERENCE_SPEED, 2.0),
        (p::FRICTION_FORCE, 1.0),
        (p::FRICTION_FORCE, 500.0),
        (p::BREAKAWAY_FORCE, 100.0),
        (p::MASS, 100.0),
        (p::ROD_DIAMETER, 16.0),
    ] {
        kind.timed(way, 600.0, &with(&[more]), MIDDLE);
    }
    for more in [
        &[(p::BORE, 100.0), (p::BREAKAWAY_FORCE, 5000.0)][..],
        &[(p::BORE, 40.0), (p::BREAKAWAY_FORCE, 1.0)],
        &[
            (p::MASS, 10.0),
            (p::MOUNTING_ANGLE, if side == 1 { 270.0 } else { 90.0 }),
        ],
    ] {
        kind.balance(way, &with(more));
    }
    dry_and_leaks(kind, way);
    if kind.cushion == Some(true) {
        // O lado da mola não tem via, e nada lá fica preso: trava só no fim do avanço por mola.
        let sizes = with(&[(p::CUSHION_LENGTH, 100.0)]);
        let free = kind.expected(way, 600.0, &with(&[]), 0.0, [0.93, 0.99]);
        let mut b = kind.bench(way, 600.0, &sizes);
        near(
            "lado da mola",
            crosses(&mut b, way, [0.93, 0.99]),
            free,
            0.015,
        );
        cushion_by_spring(kind);
    }
    everywhere(kind);
}

/// O avanço por mola, com o ar da via 2 a sair pela agulha.
pub fn cushion_by_spring(kind: &Kind) {
    for (length, opening) in [(100.0, 10.0), (100.0, 2.0), (1.0, 2.0)] {
        // Uma mola de 6 bar a todo o curso, do lado da haste.
        let sizes = [
            (STROKE, 1000.0),
            (PISTON_POSITION, 1000.0),
            (p::SPRING_START, 0.6),
            (p::SPRING_END, 0.6),
            (p::CUSHION_LENGTH, length),
            (p::CUSHION_OPENING, opening),
        ];
        let [front, back] = kind.areas(&sizes);
        let push = 600e3 * back - 12.0;
        let slide = Slide {
            push: &|_| push,
            back,
            brake: [120.0, 600e3 * front - 132.0],
            mass: 0.3,
            stroke: 1.0,
            needle: Some(Needle {
                speed: opening / 100.0,
                length: length / 1000.0,
            }),
        };
        let part = [0.93, 0.99];
        let mut b = kind.bench("2", 0.0, &sizes);
        let expected = slide.seconds(part);
        let what = format!("{} mola, {length} mm a {opening} %", kind.class);
        near(
            &what,
            crosses(&mut b, "1", part),
            expected,
            expected * 0.05 + 0.015,
        );
    }
}

pub fn dry_and_leaks(kind: &Kind, way: &str) {
    let none = [(p::SPRING_START, 0.0), (p::SPRING_END, 0.0)];
    let slow = [&none[..], &[(STROKE, 20.0)]].concat();
    let expected = kind.expected(way, 600.0, &slow, 10_000.0, MIDDLE);
    let mut b = kind.bench(way, 600.0, &slow);
    b.change(PART, Change::Fault(p::EXCESS_FRICTION, true));
    near(
        "atrito a mais",
        crosses(&mut b, way, MIDDLE),
        expected,
        expected * 0.03 + 0.012,
    );
    let at_way = if way == "1" {
        (p::LEAK_1, p::LEAK_1_RATE)
    } else {
        (p::LEAK_2, p::LEAK_2_RATE)
    };
    // As fugas saem todas para a atmosfera, e somam-se.
    let mut b = kind.bench(way, 600.0, &[(p::LEAKAGE, 2.0), (PISTON_POSITION, 200.0)]);
    b.run_ms(2000);
    near("vazamento", b.lpm_at(PART, way), 14.0, 0.4);
    for (fault, rate) in [(p::INTERNAL_LEAK, p::INTERNAL_LEAK_RATE), at_way] {
        b.change(PART, Change::Fault(fault, true));
        set(&mut b, PART, rate, 3.0);
    }
    b.run_ms(2000);
    near("as três", b.lpm_at(PART, way), 56.0, 1.5);
}
