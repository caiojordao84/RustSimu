//! Os atuadores de óleo: cilindros (FS242 a FS246).
//!
//! Os valores esperados saem de `atuadores_oleo/contas.rs`, em bar, cm², l/min e newtons.

pub mod contas;

use crate::circuito_oleo::{rig, End};
use crate::comum::bancada::near;
use crate::ensaio::{set, FORMATS, PART};
use contas::{position, Extra, Feed, Kind, Sizes, Spring, DOUBLE, EXTENDS, FEED, RETRACTS};
use rustsimu_core::editing::properties::Change;
use rustsimu_core::symbols::params::actuators as p;
use rustsimu_core::symbols::params::air::{PISTON_POSITION, STROKE};
use rustsimu_core::symbols::params::oil_actuators as o;
use End::{Hose, Tank};

/// Um curso comprido, a partir do meio, para haver tempo de medir.
const LONG: [(&str, f64); 2] = [(STROKE, 5000.0), (PISTON_POSITION, 2500.0)];

/// Com a outra via quase sem resistência. Com ela apertada, o óleo que foge pelo êmbolo de um lado
/// pequeno para um grande até o leva ao contrário.
const FREE: Feed = Feed {
    hose: 0.001,
    ..FEED
};

const NO_SPRING: [(&str, f64); 2] = [(p::SPRING_START, 0.0), (p::SPRING_END, 0.0)];

fn with(more: Sizes) -> Vec<(&'static str, f64)> {
    [&LONG[..], more].concat()
}

/// Cada ajuste no mínimo e no máximo, com o que for preciso para que se note.
fn settings(kind: &Kind, extends: bool) {
    let wide = |more: Sizes| [&with(&[(p::BORE, 100.0)])[..], more].concat();
    for more in [
        with(&[]),
        with(&[(p::ROD_DIAMETER, 0.0)]),
        with(&[(p::FRICTION_FORCE, 0.0)]),
        with(&[(o::VISCOUS_FRICTION, 0.1)]),
        with(&[(o::VISCOUS_FRICTION, 10_000.0)]),
        with(&[(p::MASS, 0.01)]),
        with(&[(p::LEAKAGE, 0.02)]),
    ] {
        kind.moves(extends, FEED, &more);
    }
    // Um êmbolo de um metro anda décimas de milímetro por segundo, e leva tempo a ganhar pressão.
    let sizes = [(p::BORE, 1000.0), (PISTON_POSITION, 100.0)];
    if kind.spring == Spring::None {
        kind.moves(extends, FREE, &sizes);
    }
    let load = if extends { o::LOAD_OUT } else { o::LOAD_IN };
    let other = if extends { o::LOAD_IN } else { o::LOAD_OUT };
    for (key, newton) in [(load, 1500.0), (other, 1500.0)] {
        kind.moves(extends, FEED, &with(&[(key, newton)]));
    }
    // Uma mangueira larga, para o êmbolo não ter de comprimir o óleo que tem à frente.
    kind.moves(extends, FREE, &wide(&[(p::FRICTION_FORCE, 10_000.0)]));
    // Com uma mola, uma fuga destas deixava-a ganhar: tira-se-lha.
    let leaks = [(p::LEAKAGE, 10.0), NO_SPRING[0], NO_SPRING[1]];
    let has = if kind.spring == Spring::None { 1 } else { 3 };
    kind.moves(extends, FREE, &with(&leaks[..has]));
    let common = with(&[(p::BORE, 40.0), (p::ROD_DIAMETER, 25.0)]);
    kind.moves(extends, FREE, &common);
    kind.moves(extends, FEED, &with(&[(load, 10_000_000.0)]));
    // O mais fino e o mais grosso não deixam área que chegue para vencer o atrito.
    let still = |more: Sizes| {
        let mut b = kind.bench(extends, FEED, &with(more));
        b.run_ms(1000);
        near(&format!("{} {more:?}", kind.class), position(&b), 0.5, 0.0);
    };
    still(
        &[
            (p::BORE, 1.0),
            (p::ROD_DIAMETER, 0.0),
            (p::SPRING_END, 0.0),
            (p::SPRING_START, 0.0),
        ][..if kind.spring == Spring::None { 2 } else { 4 }],
    );
    if kind.rods[usize::from(extends) ^ 1] && kind.spring == Spring::None {
        still(&[(p::ROD_DIAMETER, 1000.0)]);
    }
}

/// A força de partida, o peso e a carga, pela pressão que os vence.
fn forces(kind: &Kind, extends: bool) {
    let from = [(PISTON_POSITION, 100.0)];
    let of = |more: Sizes| [&from[..], more].concat();
    kind.starts_at(extends, &of(&[]));
    for breakaway in [0.0, 10_000.0] {
        kind.starts_at(
            extends,
            &of(&[(p::BORE, 100.0), (p::BREAKAWAY_FORCE, breakaway)]),
        );
    }
    let (up, down) = if extends {
        (90.0, 270.0)
    } else {
        (270.0, 90.0)
    };
    for (kg, angle) in [(1000.0, up), (100.0, 30.0 + down - 90.0), (1000.0, 360.0)] {
        kind.starts_at(
            extends,
            &of(&[
                (p::BORE, 40.0),
                (p::BREAKAWAY_FORCE, 1000.0),
                (p::MASS, kg),
                (p::MOUNTING_ANGLE, angle),
            ]),
        );
    }
}

/// O óleo que passa pelo êmbolo e o atrito a mais, no mínimo, na ficha e no máximo.
fn faults(kind: &Kind, extends: bool) {
    for (rate, friction) in [
        (Some(0.0), None),
        (Some(0.035), None),
        (Some(1000.0), None),
        (None, Some(0.0)),
        (None, Some(10_000.0)),
        (None, Some(10_000_000.0)),
    ] {
        let sizes = match kind.spring {
            Spring::None => LONG.to_vec(),
            _ => with(&NO_SPRING),
        };
        let mut b = kind.bench(extends, FREE, &sizes);
        let mut more = Extra::default();
        if let Some(rate) = rate {
            b.change(PART, Change::Fault(p::INTERNAL_LEAK, true));
            set(&mut b, PART, p::INTERNAL_LEAK_RATE, rate);
            more.leaks = rate;
        }
        if let Some(friction) = friction {
            b.change(PART, Change::Fault(p::EXCESS_FRICTION, true));
            set(&mut b, PART, p::EXTRA_FRICTION, friction);
            more.friction = friction;
        }
        kind.steady(&mut b, extends, FREE, &sizes, more);
    }
}

/// Perto do fim só sai o óleo da agulha. Com 50 bar, o êmbolo leva a velocidade que ela deixa.
fn cushioned(kind: &Kind, extends: bool, fixed: bool) {
    let feed = Feed {
        lpm: 60.0,
        bar: 50.0,
        hose: 0.001,
    };
    let near_end = if extends { 920.0 } else { 80.0 };
    let base = [(STROKE, 1000.0), (PISTON_POSITION, near_end)];
    let speed = |sizes: Sizes| {
        let mut b = kind.bench(extends, feed, sizes);
        b.tick_ms = 10;
        b.run_ms(50);
        let from = position(&b);
        b.run_ms(50);
        (position(&b) - from).abs() / 0.05
    };
    for (percent, open) in [(5.0, 0.05), (10.0, 0.1), (20.0, 0.2)] {
        let sizes = [
            &base[..],
            &[(p::CUSHION_LENGTH, 100.0), (p::CUSHION_OPENING, percent)],
        ]
        .concat();
        // A do fixo não se muda.
        let open = if fixed { 0.1 } else { open };
        let more = Extra {
            needle: Some(open),
            ..Extra::default()
        };
        let expected = kind.expected(extends, feed, &sizes, more).speed;
        let what = format!("{} {:?} amortecido a {percent}", kind.class, kind.picks);
        near(&what, speed(&sizes), expected, expected * 0.03);
    }
    let shut = [
        &base[..],
        &[(p::CUSHION_LENGTH, 100.0), (p::CUSHION_OPENING, 0.0)],
    ]
    .concat();
    if !fixed {
        near("agulha fechada", speed(&shut), 0.0, 0.01);
    }
    // Sem comprimento, ou antes dele, não trava: os 80 mm fazem-se num instante.
    for length in [0.0, 10.0] {
        let sizes = [&base[..], &[(p::CUSHION_LENGTH, length)]].concat();
        let mut b = kind.bench(extends, feed, &sizes);
        b.run_ms(if length == 0.0 { 150 } else { 300 });
        let end = if extends { 1.0 } else { 0.0 };
        near("chega ao fim", position(&b), end, 1e-6);
    }
}

/// O curso todo, guardado e reaberto em cada formato e a cada velocidade.
#[track_caller]
fn arrives(kind: &Kind, extends: bool) {
    let feed = Feed { lpm: 3.0, ..FEED };
    let start = if extends { 0.0 } else { 600.0 };
    let sizes = [(STROKE, 600.0), (PISTON_POSITION, start), (p::BORE, 25.0)];
    let speed = kind.expected(extends, feed, &sizes, Extra::default()).speed;
    let half = 0.3 / speed;
    for (format, tick) in FORMATS.into_iter().zip([100, 50, 10]) {
        let mut b = kind.bench(extends, feed, &sizes).reopened(format);
        b.tick_ms = tick;
        let ticks = (half * 1000.0 / tick as f64).round() as u64;
        b.run_ms(ticks * tick);
        let done = (ticks * tick) as f64 / 1000.0 * speed / 0.6;
        let what = format!("{} {format} {tick} ms", kind.class);
        let at = if extends { done } else { 1.0 - done };
        near(&what, position(&b), at, 0.015);
        b.run_ms(ticks * tick + 500);
        near(&what, position(&b), if extends { 1.0 } else { 0.0 }, 1e-6);
        // A folha mostra o milésimo do curso.
        near(&what, b.position(PART), position(&b), 1e-3);
    }
}

fn proves(kind: &Kind) {
    let ways: &[bool] = match kind.spring {
        Spring::None => &[EXTENDS, RETRACTS],
        Spring::Retracts => &[EXTENDS],
        Spring::Extends => &[RETRACTS],
    };
    for &extends in ways {
        settings(kind, extends);
        forces(kind, extends);
        faults(kind, extends);
        arrives(kind, extends);
        if kind.cushion && kind.spring == Spring::None {
            cushioned(kind, extends, false);
        }
    }
    // O curso e a posição de que parte, no mínimo e no máximo.
    for (stroke, start, at) in [(1.0, 0.0, 0.0), (5000.0, 5000.0, 1.0), (200.0, 5000.0, 1.0)] {
        let sizes = [(STROKE, stroke), (PISTON_POSITION, start)];
        let mut b = DOUBLE.bench(EXTENDS, Feed { lpm: 0.0, ..FEED }, &sizes);
        b.run_ms(100);
        near("de onde parte", position(&b), at, 0.0);
    }
}

/// FS243.
#[test]
fn dupla_acao() {
    proves(&DOUBLE);
}

/// FS244.
#[test]
fn dupla_acao_com_amortecimento() {
    proves(&Kind {
        class: "HCILA",
        cushion: true,
        ..DOUBLE
    });
}

/// FS245.
#[test]
fn haste_passante() {
    proves(&Kind {
        class: "HCILP",
        rods: [true, true],
        cushion: true,
        ..DOUBLE
    });
}

/// A mola, no princípio e no fim do curso, no mínimo e no máximo; e a volta sem óleo.
fn springs(kind: &Kind, extends: bool) {
    let [near_rest, far] = [0.0, 199.0];
    for (start, end) in [(0.4, 1.0), (0.0, 0.0), (0.0, 40.0), (40.0, 40.0)] {
        for at in [near_rest, far] {
            let sizes = [
                (p::SPRING_START, start),
                (p::SPRING_END, end),
                (PISTON_POSITION, at),
            ];
            // Longe do repouso, com a mola a mais, o êmbolo volta antes de haver pressão.
            if at == near_rest || end == 0.0 {
                kind.starts_at(extends, &sizes);
            }
        }
    }
    // A meio, onde a mola iguala os 7 bar menos o atrito de arranque.
    let area = kind.areas(&[])[usize::from(!extends)];
    let bar = 7.0 + 55.0 / (area * 10.0);
    let mut b = kind.bench(extends, Feed { bar, ..FEED }, &[]);
    b.run_ms(3000);
    let rest = if extends { 0.0 } else { 1.0 };
    near("a meio", (position(&b) - rest).abs(), 0.5, 0.02);
    // Sem óleo da bomba, a via dá para o reservatório e a mola leva-o ao repouso.
    let way = kind.ways()[0];
    let mut b = rig(kind.class, &[(way, Hose(0.5))]);
    for (key, value) in kind.picks {
        b.change(PART, Change::Param(key, value.to_string()));
    }
    // Com o atrito da ficha, os 4 bar da mola solta já não chegam para o fim.
    for (key, value) in [
        (PISTON_POSITION, 200.0),
        (p::FRICTION_FORCE, 0.0),
        (p::BREAKAWAY_FORCE, 0.0),
    ] {
        set(&mut b, PART, key, value);
    }
    b.run_ms(3000);
    near("volta", position(&b), rest, 1e-6);
}

const SPRING_RETURN: Kind = Kind {
    class: "HCILS",
    spring: Spring::Retracts,
    ..DOUBLE
};

/// FS246. No recuo trava mais, se lho pedirem: 5 bar da mola em 2,01 cm² são 100,5 N; menos os
/// 55 N, sobram 45,5 para 215 + 1000 N·s/m, ou 37 mm/s.
#[test]
fn simples_acao() {
    proves(&SPRING_RETURN);
    springs(&SPRING_RETURN, EXTENDS);
    for (extra, speed) in [(1000.0, 0.03747), (100_000_000.0, 0.0)] {
        let mut b = rig("HCILS", &[("A", Tank)]);
        for (key, value) in [
            (p::SPRING_START, 0.5),
            (p::SPRING_END, 0.5),
            (PISTON_POSITION, 200.0),
            (o::RETURN_FRICTION, extra),
        ] {
            set(&mut b, PART, key, value);
        }
        b.run_ms(500);
        let from = position(&b);
        b.run_ms(1000);
        near(
            "recuo travado",
            (from - position(&b)) * 0.2,
            speed,
            speed * 0.02 + 1e-5,
        );
    }
}

/// FS242: cada construção que se pode escolher.
#[test]
fn cilindro_configuravel() {
    use p::{ACTION, ACTIONS, CUSHION, CUSHIONS, ROD, RODS};
    let rods = [
        (1.0, [false, true]),
        (1.0, [true, true]),
        (2.0, [false, true]),
        (2.0, [true, true]),
        (1.0, [false, false]),
        (1.0, [false, false]),
    ];
    for ((rod, _), (pistons, rods)) in RODS.iter().zip(rods) {
        for (action, _) in ACTIONS {
            let spring = match *action {
                "double" => Spring::None,
                "spring_return" => Spring::Retracts,
                _ => Spring::Extends,
            };
            let kind = Kind {
                class: "HCILC",
                picks: vec![(ACTION, *action), (ROD, *rod)].leak(),
                pistons,
                rods,
                spring,
                cushion: true,
            };
            for extends in [EXTENDS, RETRACTS] {
                let way = if extends { "A" } else { "B" };
                if kind.ways().contains(&way) {
                    kind.moves(extends, FEED, &with(&[(p::BORE, 25.0)]));
                    kind.starts_at(extends, &[(PISTON_POSITION, 100.0)]);
                }
            }
        }
    }
    for (cushion, _) in CUSHIONS {
        let kind = Kind {
            class: "HCILC",
            picks: vec![(CUSHION, *cushion)].leak(),
            cushion: true,
            ..DOUBLE
        };
        match *cushion {
            "none" => {
                let near_end = [
                    (STROKE, 1000.0),
                    (PISTON_POSITION, 920.0),
                    (p::CUSHION_LENGTH, 100.0),
                ];
                let mut b = kind.bench(EXTENDS, Feed { lpm: 60.0, ..FEED }, &near_end);
                b.run_ms(150);
                near("sem amortecimento", position(&b), 1.0, 1e-6);
            }
            _ => cushioned(&kind, EXTENDS, *cushion == "fixed"),
        }
    }
    let of = |action: &'static str, spring| Kind {
        class: "HCILC",
        picks: vec![(ACTION, action)].leak(),
        spring,
        cushion: true,
        ..DOUBLE
    };
    proves(&of("double", Spring::None));
    springs(&of("spring_return", Spring::Retracts), EXTENDS);
    springs(&of("spring_extend", Spring::Extends), RETRACTS);
}
