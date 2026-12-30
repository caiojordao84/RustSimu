//! Os cilindros de ar (FS096 a FS106).
//!
//! Os valores esperados saem das contas daqui, que não usam as do programa: a pressão que vence a
//! carga é uma soma de forças, e o tempo é o de um corpo com essas forças em cima (`movimento.rs`).

pub mod contas;
mod duas_vias;
mod molas;

use crate::comum::bancada::near;
use crate::ensaio::{rig, set, End, FORMATS, PART};
use contas::{cushioned, double, out, size, Kind, Sizes, BOTH, PAL2};
use duas_vias::{braked, proves};
use molas::{single, springs};
use rustsimu_core::symbols::params::actuators as p;
use rustsimu_core::symbols::params::air::{PISTON_POSITION, STROKE};
use End::{Air, Empty};

/// FS096: cada construção que se pode escolher.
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
            let ways: &[&str] = match *action {
                "double" => BOTH,
                "spring_return" => &["1"],
                _ => &["2"],
            };
            let picks: &'static [_] = vec![(ACTION, *action), (ROD, *rod)].leak();
            let kind = Kind {
                class: "PALC",
                picks,
                pistons,
                rods,
                ways,
                cushion: Some(true),
            };
            match *action {
                "double" => {
                    kind.balance("1", &[]);
                    kind.balance("2", &out(200.0));
                }
                _ => springs(&kind),
            }
        }
    }
    // O amortecimento fixo deixa ir a um décimo da velocidade; sem ele, bate no fim.
    for (cushion, _) in &CUSHIONS[1..] {
        let picks: &'static [_] = vec![(CUSHION, *cushion)].leak();
        let kind = Kind {
            picks,
            ..Kind {
                class: "PALC",
                ..PAL2
            }
        };
        let sizes = [(p::CUSHION_LENGTH, 100.0), (p::CUSHION_OPENING, 50.0)];
        // A abertura só conta no regulável.
        let as_if = match *cushion {
            "fixed" => vec![
                (STROKE, 1000.0),
                (p::CUSHION_LENGTH, 100.0),
                (p::CUSHION_OPENING, 10.0),
            ],
            _ => vec![(STROKE, 1000.0)],
        };
        let part = [0.93, 0.99];
        let expected = kind.expected("1", 600.0, &as_if, 0.0, part);
        near(
            cushion,
            braked(&kind, "1", &sizes, part),
            expected,
            expected * 0.05 + 0.015,
        );
    }
    proves(&Kind {
        class: "PALC",
        ..PAL2
    });
}

/// FS097.
#[test]
fn simples_acao_recuo_por_mola() {
    single(&Kind {
        ways: &["1"],
        ..double("PAL1", 1.0, [false, true])
    });
}

/// FS098.
#[test]
fn simples_acao_avanco_por_mola() {
    single(&Kind {
        ways: &["2"],
        ..cushioned(double("PALM", 1.0, [false, true]))
    });
}

/// FS099.
#[test]
fn dupla_acao() {
    proves(&PAL2);
}

/// FS100.
#[test]
fn haste_passante() {
    proves(&cushioned(double("PAL2P", 1.0, [true, true])));
}

/// FS101.
#[test]
fn hastes_gemeas() {
    proves(&double("PALG", 2.0, [false, true]));
}

/// FS102.
#[test]
fn hastes_gemeas_passantes() {
    proves(&double("PALGP", 2.0, [true, true]));
}

/// FS104.
#[test]
fn sem_haste_magnetico() {
    proves(&double("PALSM", 1.0, [false, false]));
}

/// FS105.
#[test]
fn sem_haste_mecanico() {
    proves(&double("PALS", 1.0, [false, false]));
}

/// FS106.
#[test]
fn sem_haste_amortecido() {
    proves(&cushioned(double("PALSA", 1.0, [false, false])));
}

/// FS103: onde para com ar em cada via, em milímetros.
#[test]
fn varias_posicoes() {
    let bench = |air: &[(&str, f64)], sizes: Sizes| {
        let end = |way: &'static str| {
            let kpa = air.iter().find(|(w, _)| *w == way);
            (way, kpa.map_or(Empty, |(_, kpa)| Air(*kpa)))
        };
        let mut b = rig("PALMP", &["1", "2", "3"].map(end));
        for (key, value) in sizes {
            set(&mut b, PART, key, *value);
        }
        b
    };
    let stops = |air: &[(&str, f64)], sizes: Sizes, mm: f64| {
        for format in FORMATS {
            let mut b = bench(air, sizes).reopened(format);
            b.tick_ms = 50;
            b.run_ms(5000);
            let what = format!("PALMP {air:?} {sizes:?} ({format})");
            near(&what, b.position(PART) * size(sizes, STROKE), mm, 1.0);
        }
    };
    let bar = 600.0;
    for (middle, total) in [
        (100.0, 200.0),
        (0.0, 200.0),
        (150.0, 200.0),
        (1000.0, 2000.0),
    ] {
        let sizes = [(p::MIDDLE_POSITION, middle), (STROKE, total)];
        stops(&[("1", bar)], &sizes, middle);
        stops(&[("2", bar)], &sizes, total);
        // De volta, com ar em 1 e 3, para no meio pelo outro lado.
        let back = [&sizes[..], &[(PISTON_POSITION, total)]].concat();
        stops(&[("1", bar), ("3", bar)], &back, middle);
        stops(&[("3", bar)], &back, 0.0);
    }
    // Uma posição intermediária para lá do curso é o curso.
    stops(&[("1", bar)], &[(p::MIDDLE_POSITION, 1000.0)], 200.0);
    stops(&[("1", 0.0)], &[(PISTON_POSITION, 60.0)], 60.0);
    // A força de fora: 0,31416 e 0,26389 N por kPa, mais 12 N de atrito em cada êmbolo que anda.
    for (way, force, start, expected) in [
        ("2", 100.0, 0.0, 112.0 / 0.31416),
        ("3", -100.0, 200.0, 112.0 / 0.26389),
    ] {
        for (factor, moves) in [(0.97, false), (1.03, true)] {
            let sizes = [(p::EXTERNAL_FORCE, force), (PISTON_POSITION, start)];
            let mut b = bench(&[(way, expected * factor)], &sizes);
            b.tick_ms = 50;
            b.run_ms(4000);
            let x = b.position(PART) * 200.0;
            assert_eq!(
                (x - start).abs() > 1.0,
                moves,
                "{way} {force} {factor}: {x}"
            );
        }
    }
    stops(&[("2", bar)], &[(p::EXTERNAL_FORCE, 10_000.0)], 0.0);
    stops(&[("1", 0.0)], &[(p::EXTERNAL_FORCE, -10_000.0)], 200.0);
    // Os diâmetros: 40 mm vencem 700 N com 6 bar, 20 mm não; a haste só conta no recuo.
    let load = (p::EXTERNAL_FORCE, 700.0);
    stops(&[("2", bar)], &[(p::BORE, 40.0), load], 200.0);
    stops(&[("2", bar)], &[load], 0.0);
    stops(&[("2", bar)], &[(p::BORE, 1.0)], 0.0);
    let wide = [
        (p::BORE, 1000.0),
        (p::EXTERNAL_FORCE, 10_000.0),
        (STROKE, 10.0),
    ];
    stops(&[("2", 20.0)], &wide, 10.0);
    stops(&[("2", 12.0)], &wide, 0.0);
    let pull = [(p::EXTERNAL_FORCE, -120.0), (PISTON_POSITION, 200.0)];
    stops(&[("3", bar)], &pull, 0.0);
    stops(
        &[("3", bar)],
        &[&pull[..], &[(p::ROD_DIAMETER, 15.0)]].concat(),
        200.0,
    );
    stops(
        &[("3", bar)],
        &[&pull[..], &[(p::ROD_DIAMETER, 1.0)]].concat(),
        0.0,
    );
    stops(
        &[("3", bar)],
        &[&pull[..], &[(p::ROD_DIAMETER, 1000.0)]].concat(),
        200.0,
    );
    // Com outro passo, o mesmo sítio a meio do caminho.
    let read = [10, 50, 100].map(|tick| {
        let mut b = bench(&[("2", bar)], &[(STROKE, 2000.0)]);
        b.tick_ms = tick;
        b.run_ms(1000);
        b.position(PART)
    });
    for x in read {
        near("outro passo", x, read[0], 0.002);
    }
}
