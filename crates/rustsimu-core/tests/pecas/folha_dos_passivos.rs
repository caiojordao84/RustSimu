//! A folha de prova dos condensadores, das bobinas e do transformador. Em cada página, o que se
//! deve ler com a simulação a correr, depois de assentar.

use super::ensaio::write_proof;
use super::folha_da_rede::{check, ladder, page, part, proof, Page, BOTH};
use crate::comum::bancada::{Bench, LAMP};
use rustsimu_core::editing::properties::Change;

const SOURCE: i32 = 3021;
const RESISTOR: i32 = 1050;
const CAPACITOR: i32 = 1080;
const POLARIZED: i32 = 1081;
const COIL: i32 = 1082;
const RELAY: i32 = 9000;
const BUTTON: i32 = 8000;
const DIODE: i32 = 3016;
const PHASE: i32 = 3027;
const NEUTRAL: i32 = 3001;
const TRANSFORMER: i32 = 3012;
const TOP: i32 = 54;
const BOTTOM: i32 = 150;

fn with(mut bench: Bench, changes: &[(&str, &'static str, &str)]) -> Bench {
    for &(tag, key, value) in changes {
        bench.change(tag, Change::Param(key, value.into()));
    }
    bench
}

/// 24 V, uma resistência de 1 kΩ e a peça em série.
fn series(tipo: i32, tag: &'static str) -> Bench {
    ladder(
        &[
            part(SOURCE, "-G1", "24", (72, 90), BOTH),
            part(RESISTOR, "-R1", "1 kΩ", (132, 66), &[TOP, 102]),
            part(tipo, tag, "", (132, 108), &[102, BOTTOM]),
        ],
        &[(TOP, 72, 132), (BOTTOM, 78, 132)],
    )
}

fn late_relay() -> Bench {
    let bench = ladder(
        &[
            part(SOURCE, "-G1", "24", (72, 90), BOTH),
            part(BUTTON, "-S1", "", (132, 66), &[TOP, 102]),
            part(RELAY, "-K1", "24 V", (132, 114), &[102, BOTTOM]),
            part(CAPACITOR, "-C1", "", (192, 114), &[102, BOTTOM]),
        ],
        &[(TOP, 72, 132), (102, 132, 192), (BOTTOM, 78, 192)],
    );
    with(bench, &[("-C1", "farads", "10000")])
}

fn reversed() -> Bench {
    let bench = ladder(
        &[
            part(SOURCE, "-G1", "24", (72, 90), &[BOTTOM, TOP]),
            part(POLARIZED, "-C1", "", (132, 90), BOTH),
        ],
        &[(TOP, 78, 132), (BOTTOM, 72, 132)],
    );
    with(bench, &[("-G1", "volts", "24")])
}

/// Peças em série entre a fase e o neutro, de cima para baixo.
fn in_line(parts: &[(i32, &'static str, &'static str)]) -> Bench {
    const LEVELS: [&[i32]; 3] = [&[60, 84], &[84, 108], &[108, 132]];
    let mut all = vec![
        part(PHASE, "-L1", "", (72, 48), &[60]),
        part(NEUTRAL, "-N1", "", (72, 120), &[132]),
    ];
    for (i, &(tipo, tag, value)) in parts.iter().enumerate() {
        let last = i + 1 == parts.len();
        let ends = if last && i == 1 {
            &[84, 132]
        } else {
            LEVELS[i]
        };
        all.push(part(tipo, tag, value, (132, 66 + 24 * i as i32), ends));
    }
    ladder(&all, &[(60, 72, 132), (132, 72, 132)])
}

fn filtered_bridge() -> Bench {
    const LOW: i32 = 168;
    let bench = ladder(
        &[
            part(PHASE, "-L1", "", (60, 108), &[120]),
            part(NEUTRAL, "-N1", "", (180, 108), &[120]),
            part(DIODE, "-D3", "", (84, 84), &[72, 120]),
            part(DIODE, "-D1", "", (84, 132), &[120, LOW]),
            part(DIODE, "-D4", "", (144, 84), &[72, 120]),
            part(DIODE, "-D2", "", (144, 132), &[120, LOW]),
            part(POLARIZED, "-C1", "", (216, 120), &[LOW, 72]).upside_down(),
            part(RESISTOR, "-R1", "1 kΩ", (264, 108), &[72, LOW]),
        ],
        &[
            (72, 84, 264),
            (120, 60, 84),
            (120, 144, 180),
            (LOW, 84, 264),
        ],
    );
    with(bench, &[("-C1", "farads", "100")])
}

fn transformer(value: &'static str, load: (i32, &'static str, &'static str)) -> Bench {
    ladder(
        &[
            part(PHASE, "-L1", "", (72, 54), &[66]),
            part(NEUTRAL, "-N1", "", (180, 54), &[72]),
            part(TRANSFORMER, "-T1", value, (120, 84), &[66, 72, 132, 108]),
            part(load.0, load.1, load.2, (180, 114), &[108, 132]),
        ],
        &[
            (66, 72, 120),
            (72, 126, 180),
            (108, 126, 180),
            (132, 120, 180),
        ],
    )
}

fn all() -> Vec<Page> {
    vec![
        page(
            "FS284 · carrega em 5 s, com 1 kΩ e 1000 µF",
            with(series(CAPACITOR, "-C1"), &[("-C1", "farads", "1000")]),
            &[("-C1", "24 V · 0 A · 0 W")],
        )
        .after(400),
        page(
            "FS284 · carregue em S1 e largue: K1 demora 0,7 s a cair",
            late_relay(),
            &[("-K1", "desligado")],
        ),
        page(
            "FS284 · em alternada, 1 µF trava a corrente da lâmpada",
            in_line(&[(CAPACITOR, "-C1", ""), (LAMP, "-H1", "230 V")]),
            &[
                ("-C1", "78.1 V · 24.54 mA · 0 W"),
                ("-H1", "acesa · 216.3 V · 24.54 mA · 5.308 W"),
            ],
        )
        .after(20),
        page(
            "FS285 · ligado ao contrário, avisa",
            reversed(),
            &[("-C1", "polaridade invertida · -24 V · 0 A · 0 W")],
        ),
        page(
            "FS285 · ponte com 100 µF: 311 V em vez de 229 V",
            filtered_bridge(),
            &[("-R1", "310.8 V · 310.8 mA · 96.6 W")],
        )
        .after(10),
        page(
            "FS286 · 10 H: a corrente demora 5 s a subir",
            with(
                series(COIL, "-L1"),
                &[("-L1", "henries", "10000"), ("-R1", "ohms", "10")],
            ),
            &[("-L1", "2.182 V · 2.182 A · 4.76 W")],
        )
        .after(300),
        page(
            "FS286 · a 50 Hz, 100 mH e 100 Ω",
            in_line(&[(COIL, "-L10", ""), (RESISTOR, "-R1", "100 Ω")]),
            &[("-R1", "217.4 V · 2.174 A · 472.8 W")],
        )
        .after(20),
        page(
            "A mesma com 101,32 µF: em ressonância, anulam-se",
            with(
                in_line(&[
                    (COIL, "-L10", ""),
                    (CAPACITOR, "-C1", ""),
                    (RESISTOR, "-R1", "100 Ω"),
                ]),
                &[("-C1", "farads", "101.32")],
            ),
            &[
                ("-L10", "71.58 V · 2.277 A · 5.186 W"),
                ("-C1", "71.54 V · 2.277 A · 0 W"),
                ("-R1", "227.7 V · 2.277 A · 518.6 W"),
            ],
        )
        .after(20),
        page(
            "FS287 · 230/24 V com uma lâmpada de 24 V",
            transformer("230/24V", (LAMP, "-H1", "24 V")),
            &[("-H1", "acesa · 23.9 V · 249 mA · 5.953 W")],
        )
        .after(20),
        page(
            "FS287 · 600 e 200 espiras, com 100 Ω",
            transformer("", (RESISTOR, "-R1", "100 Ω")),
            &[("-R1", "67.49 V · 674.9 mA · 45.55 W")],
        )
        .after(20),
    ]
}

#[test]
fn cada_pagina_le_o_que_diz() {
    check(all());
}

#[test]
#[ignore = "só a pedido: grava a folha de prova"]
fn escreve_a_folha_dos_passivos() {
    let file = "Prova condensadores, bobinas e transformador.toml";
    let pages = proof("Condensadores, bobinas e transformador", file, all());
    write_proof("condensadores, bobinas e transformador", &pages);
}
