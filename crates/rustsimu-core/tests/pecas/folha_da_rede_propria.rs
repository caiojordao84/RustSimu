//! A folha de prova das alimentações de vários condutores, da ponte, do transformador e da fonte
//! trifásicos e dos seccionadores fusíveis: um circuito por página, e o que se deve ler com a
//! simulação a correr.

use super::ensaio::{set, write_proof};
use super::folha_da_rede::{check, page, proof, Page};
use super::passivos::{close, pole};
use super::rede_propria::grid;
use crate::comum::bancada::{near, Bench};
use rustsimu_core::editing::properties::Change;

const RESISTOR: i32 = 1050;

fn with(mut b: Bench, changes: &[(&str, &'static str, f64)]) -> Bench {
    for &(tag, key, value) in changes {
        set(&mut b, tag, key, value);
    }
    b
}

fn cut(mut b: Bench, wire: &str) -> Bench {
    b.change("-G1", Change::Fault("broken_wire", true));
    b.change("-G1", Change::Param("wire", wire.into()));
    b
}

/// Três resistências entre fases.
fn between(tipo: i32) -> Bench {
    grid(
        &[
            (tipo, "-G1", "", &[0, 1, 2, 3]),
            (RESISTOR, "-R1", "1 kΩ", &[0, 1]),
            (RESISTOR, "-R2", "1 kΩ", &[1, 2]),
            (RESISTOR, "-R3", "1 kΩ", &[2, 0]),
        ],
        4,
    )
}

/// Três resistências para o neutro.
fn to_neutral() -> Bench {
    grid(
        &[
            (3007, "-G1", "", &[0, 1, 2, 3, 4]),
            (RESISTOR, "-R1", "1 kΩ", &[0, 3]),
            (RESISTOR, "-R2", "500 Ω", &[1, 3]),
            (RESISTOR, "-R3", "1 kΩ", &[2, 3]),
        ],
        5,
    )
}

fn leaking(tipo: i32) -> Bench {
    grid(
        &[
            (tipo, "-G1", "", &[0, 1, 2]),
            (6005, "-Q1", "", &[0, 1, 3, 4]),
            (RESISTOR, "-R1", "1 kΩ", &[3, 4]),
            (RESISTOR, "-R2", "5 kΩ", &[3, 2]),
        ],
        5,
    )
}

fn bridge() -> Bench {
    let b = grid(
        &[
            (3003, "-G1", "", &[0, 1]),
            (3013, "-V1", "", &[0, 1, 2, 3]),
            (RESISTOR, "-R1", "100 Ω", &[2, 3]),
        ],
        4,
    );
    with(b, &[("-G1", "rms", 24.0)])
}

fn transformer() -> Bench {
    grid(
        &[
            (3004, "-G1", "", &[0, 1, 2]),
            (3017, "-T1", "400/230V", &[0, 1, 2, 3, 4, 5]),
            (RESISTOR, "-R1", "1 kΩ", &[3, 4]),
            (RESISTOR, "-R2", "1 kΩ", &[4, 5]),
            (RESISTOR, "-R3", "1 kΩ", &[5, 3]),
        ],
        6,
    )
}

fn supply() -> Bench {
    grid(
        &[
            (3005, "-G1", "", &[0, 1, 2, 3]),
            (3018, "-G2", "", &[0, 1, 2, 3, 4, 5]),
            (RESISTOR, "-R1", "100 Ω", &[4, 5]),
        ],
        6,
    )
}

/// Um seccionador com uma carga em cada fase. A primeira, com menos ohms, passa dos 5 A.
fn fused(tipo: i32, loads: &[(&'static str, usize, usize)]) -> Bench {
    let poles = match tipo {
        5005 => 1,
        5009 => 4,
        5008 => 3,
        _ => 2,
    };
    // Cada polo entra na linha da alimentação e sai para a linha das cargas.
    let source = if tipo == 5005 || tipo == 5006 {
        3003
    } else {
        3006
    };
    let lines = if source == 3003 { 2 } else { 4 };
    let nets: Vec<usize> = (0..lines).collect();
    let ends: Vec<usize> = (0..poles).chain(lines..lines + poles).collect();
    let mut parts = vec![
        (source, "-G1", "", nets.leak() as &[usize]),
        (tipo, "-F1", "", ends.leak()),
    ];
    for &(tag, a, z) in loads {
        let ohms = if tag == "-R1" { "10 Ω" } else { "1 kΩ" };
        parts.push((RESISTOR, tag, ohms, vec![a, z].leak()));
    }
    let b = grid(&parts, lines + poles);
    with(b, &[("-R1", "max_watts", 1e5)])
}

fn all() -> Vec<Page> {
    vec![
        page(
            "RS3003 · fase e neutro, com 230 V em 1 kΩ",
            grid(
                &[
                    (3003, "-G1", "", &[0, 1]),
                    (RESISTOR, "-R1", "1 kΩ", &[0, 1]),
                ],
                2,
            ),
            &[("-R1", "230 V · 230 mA · 52.9 W")],
        ),
        page(
            "RS3011 · feche o diferencial: 46 mA de R2 para a terra voltam a abri-lo",
            leaking(3011),
            &[],
        ),
        page(
            "RS3011 · com a terra interrompida, o diferencial fica fechado",
            cut(leaking(3011), "pe"),
            &[],
        ),
        page(
            "RS3005 · três fases e terra: 398,4 V entre fases",
            between(3005),
            &[("-R1", "398.4 V · 398.4 mA · 158.7 W")],
        ),
        page(
            "RS3007 · três fases, neutro e terra: 230 V em cada carga",
            to_neutral(),
            &[
                ("-R1", "230 V · 230 mA · 52.9 W"),
                ("-R2", "230 V · 460 mA · 105.8 W"),
            ],
        ),
        page(
            "RS3007 · sem neutro, as cargas diferentes ficam com tensões diferentes",
            cut(to_neutral(), "n"),
            &[
                ("-R1", "263.5 V · 263.5 mA · 69.43 W"),
                ("-R2", "172.5 V · 345 mA · 59.51 W"),
            ],
        ),
        page(
            "RS3013 · uma ponte com 24 V de alternada em 100 Ω",
            bridge(),
            &[],
        ),
        page("RS3017 · 400 V para 230 V entre fases", transformer(), &[]),
        page(
            "RS3018 · três fases para 24 V, com 90 % de rendimento",
            supply(),
            &[("-R1", "24 V · 240 mA · 5.76 W")],
        ),
        page(
            "RS5005 · feche F1: 23 A fundem um cartucho de 5 A em 3 s",
            fused(5005, &[("-R1", 2, 1)]),
            &[],
        ),
        page(
            "RS5006 · feche F1: o neutro nunca funde",
            fused(5006, &[("-R1", 2, 3)]),
            &[],
        ),
        page(
            "RS5007 · feche F1: só funde o polo com 23 A",
            fused(5007, &[("-R1", 4, 3), ("-R2", 5, 3)]),
            &[],
        ),
        page(
            "RS5008 · feche F1: só funde o primeiro dos três polos",
            fused(5008, &[("-R1", 4, 3), ("-R2", 5, 3), ("-R3", 6, 3)]),
            &[],
        ),
        page(
            "RS5009 · feche F1, com neutro: só funde o primeiro polo",
            fused(5009, &[("-R1", 4, 7), ("-R2", 5, 7), ("-R3", 6, 7)]),
            &[],
        ),
    ]
}

#[test]
fn cada_pagina_le_o_que_diz() {
    check(all());
}

/// Fechado, funde o polo com 23 A em 3 segundos, e os outros continuam a alimentar.
#[test]
fn nos_seccionadores_so_funde_o_primeiro_polo() {
    for page in all().iter().filter(|p| p.name.starts_with("RS50")) {
        let mut b = page.bench.reopened("toml");
        b.press("-F1");
        b.release("-F1");
        b.run_ms(4000);
        near(page.name, pole(&b, "-R1").shown_amps(), 0.0, 1e-9);
        for tag in ["-R2", "-R3"] {
            if b.pages[0].doc.items.iter().any(|i| i.tag == tag) {
                close(page.name, pole(&b, tag).shown_volts(), 230.0);
            }
        }
    }
}

#[test]
#[ignore = "só a pedido: grava a folha de prova"]
fn escreve_a_folha_da_rede_propria() {
    let title = "Alimentações, ponte e seccionadores";
    let mut circuits = all();
    // Lugar para três linhas de texto por cima.
    for item in (circuits.iter_mut()).flat_map(|p| &mut p.bench.doc(0).items) {
        item.y1 += 9;
        item.y2 += 9;
    }
    let file = "Prova alimentações, ponte e seccionadores.toml";
    let mut pages = proof(title, file, circuits);
    for item in pages.iter_mut().flat_map(|p| &mut p.doc.items) {
        item.show_value = i32::from([RESISTOR, 3017].contains(&item.tipo));
    }
    write_proof("alimentações, ponte e seccionadores", &pages);
}
