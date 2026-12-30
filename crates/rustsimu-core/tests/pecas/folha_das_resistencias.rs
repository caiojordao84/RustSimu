//! A folha de prova das resistências, dos termístores, do varístor, do LDR, dos potenciómetros e
//! dos fusíveis: um circuito por página, e o que se deve ler com a simulação a correr.

use super::ensaio::write_proof;
use super::folha_da_rede::{check, ladder, page, part, proof, Page, BOTH};
use crate::comum::bancada::Bench;
use rustsimu_core::editing::properties::Change;

const SOURCE: i32 = 3021;
const PLUG: i32 = 3022;
const GROUND: i32 = 3024;
const RESISTOR: i32 = 1050;
const NTC: i32 = 1105;
const PTC: i32 = 1106;
const VARISTOR: i32 = 1107;
const LDR: i32 = 1108;
const LIT_LDR: i32 = 1109;
const POTENTIOMETER: i32 = 1110;
const DOUBLE: i32 = 1111;
const FUSE: i32 = 5000;
const FUSE_3P: i32 = 5003;
const TOP: i32 = 54;
const BOTTOM: i32 = 150;

fn with(mut bench: Bench, changes: &[(&str, &'static str, &str)]) -> Bench {
    for &(tag, key, value) in changes {
        bench.change(tag, Change::Param(key, value.into()));
    }
    bench
}

/// Uma fonte, uma resistência e a peça em série.
fn series(volts: &'static str, ohms: &'static str, tipo: i32, tag: &'static str) -> Bench {
    ladder(
        &[
            part(SOURCE, "-G1", volts, (72, 90), BOTH),
            part(RESISTOR, "-R1", ohms, (132, 66), &[TOP, 102]),
            part(tipo, tag, "", (132, 108), &[102, BOTTOM]),
        ],
        &[(TOP, 72, 132), (BOTTOM, 78, 132)],
    )
}

/// Três resistências de 4,7 kΩ ± 5 %: a nominal e as dos dois limites.
fn tolerance() -> Bench {
    let b = ladder(
        &[
            part(SOURCE, "-G1", "10", (72, 90), BOTH),
            part(RESISTOR, "-R1", "4,7 kΩ", (132, 90), BOTH),
            part(RESISTOR, "-R2", "4,7 kΩ", (180, 90), BOTH),
            part(RESISTOR, "-R3", "4,7 kΩ", (228, 90), BOTH),
        ],
        &[(TOP, 72, 228), (BOTTOM, 78, 228)],
    );
    with(
        b,
        &[
            ("-R2", "deviation", "lowest"),
            ("-R3", "deviation", "highest"),
        ],
    )
}

fn lit() -> Bench {
    ladder(
        &[
            part(SOURCE, "-G1", "24", (72, 90), BOTH),
            part(RESISTOR, "-R1", "1 kΩ", (132, 66), &[TOP, 102]),
            part(LIT_LDR, "-R2", "", (132, 114), &[96, 162, 102, BOTTOM]),
            part(SOURCE, "-G2", "12", (96, 120), &[96, 162]),
        ],
        &[
            (TOP, 72, 132),
            (BOTTOM, 78, 132),
            (96, 96, 120),
            (162, 102, 120),
        ],
    )
}

fn divider(load: bool) -> Bench {
    let mut parts = vec![
        part(SOURCE, "-G1", "10", (72, 90), BOTH),
        part(POTENTIOMETER, "-R1", "", (132, 96), &[TOP, 102, BOTTOM]),
    ];
    let mut lines = vec![(TOP, 72, 132), (BOTTOM, 78, 180)];
    if load {
        parts.push(part(RESISTOR, "-R2", "2,5 kΩ", (180, 120), &[102, BOTTOM]));
        lines.push((102, 138, 180));
    }
    let b = ladder(&parts, &lines);
    with(b, &[("-R1", "track", "10"), ("-R1", "position", "25")])
}

/// As duas pistas com o mesmo eixo: 10 kΩ e 1 kΩ, cada uma com a sua fonte.
fn ganged() -> Bench {
    let b = ladder(
        &[
            part(SOURCE, "-G1", "10", (48, 90), BOTH),
            part(
                DOUBLE,
                "-R1",
                "",
                (138, 96),
                &[TOP, 102, BOTTOM, 66, 102, 138],
            ),
            part(SOURCE, "-G2", "5", (210, 96), &[66, 138]),
        ],
        &[
            (TOP, 48, 138),
            (BOTTOM, 54, 138),
            (66, 156, 210),
            (138, 156, 216),
        ],
    );
    with(
        b,
        &[
            ("-R1", "track", "10"),
            ("-R1", "track_2", "1"),
            ("-R1", "position", "40"),
        ],
    )
}

/// Três polos, cada um com a sua carga: a do meio pede corrente a mais.
fn three_poles() -> Bench {
    let ends: &'static [i32] = &[66, 66, 66, 102, 102, 102];
    let mut parts = vec![
        part(FUSE_3P, "-F1", "", (132, 72), ends),
        part(GROUND, "-M1", "", (132, 162), &[156]),
    ];
    let wide = [(132, 96), (138, 138), (144, 180)];
    for (i, (feed, load, ohms)) in [
        ("-G1", "-R1", "20 Ω"),
        ("-G2", "-R2", "5 Ω"),
        ("-G3", "-R3", "20 Ω"),
    ]
    .into_iter()
    .enumerate()
    {
        let x = wide[i].0;
        parts.push(part(PLUG, feed, "", (x, 48), &[66]));
        parts.push(part(RESISTOR, load, ohms, (x, 108), &[102, 156]));
    }
    let b = ladder(&parts, &[(156, 132, 144)]);
    let volts = ["-G1", "-G2", "-G3"].map(|tag| (tag, "volts", "100"));
    with(b, &volts)
}

fn all() -> Vec<Page> {
    let mut poor = series("24", "96 Ω", FUSE, "-F1");
    poor.change("-F1", Change::Fault("poor_contact", true));
    vec![
        page(
            "FS275 · 4,7 kΩ ± 5 % a 10 V: a nominal, a mais baixa e a mais alta",
            tolerance(),
            &[
                ("-R1", "10 V · 2.128 mA · 21.28 mW"),
                ("-R2", "10 V · 2.24 mA · 22.4 mW"),
                ("-R3", "10 V · 2.026 mA · 20.26 mW"),
            ],
        ),
        page(
            "FS275 · 1 kΩ com 1000 ppm/K, a 120 °C: 1,1 kΩ",
            with(
                series("24", "100 Ω", RESISTOR, "-R2"),
                &[
                    ("-R2", "ohms", "1000"),
                    ("-R2", "drift", "1000"),
                    ("-R2", "celsius", "120"),
                ],
            ),
            &[("-R2", "22 V · 20 mA · 440 mW")],
        ),
        page(
            "FS276 · NTC a aquecer-se: a corrente sobe (ao fim de 60 s)",
            series("24", "1 kΩ", NTC, "-R2"),
            &[("-R2", "28 °C · 19.39 V · 4.612 mA · 89.42 mW")],
        )
        .after(600),
        page(
            "FS277 · PTC a aquecer-se: a corrente cai (ao fim de 60 s)",
            series("24", "100 Ω", PTC, "-R2"),
            &[("-R2", "76 °C · 23.83 V · 1.704 mA · 40.6 mW")],
        )
        .after(600),
        page(
            "FS278 · o varístor segura 100 V perto dos 45 V",
            series("100", "1 kΩ", VARISTOR, "-R2"),
            &[("-R2", "44.58 V · 55.42 mA · 2.471 W")],
        ),
        page(
            "FS279 · LDR a 50 % de luz: carregue nele para mudar a luz",
            with(series("24", "1 kΩ", LDR, "-R2"), &[("-R2", "shine", "50")]),
            &[("-R2", "50 % · 5.486 V · 18.51 mA · 101.6 mW")],
        ),
        page(
            "FS280 · a lâmpada a 12 V ilumina o LDR (ao fim de 3 s)",
            lit(),
            &[
                ("-R2", "3.601 V · 20.4 mA · 73.45 mW"),
                ("-G2", "12.00 V · 200 mA"),
            ],
        )
        .after(30),
        page(
            "FS281 · fusível de 5 A com 5 A: aguenta",
            series("100", "20 Ω", FUSE, "-F1"),
            &[("-R1", "99.95 V · 4.998 A · 499.5 W")],
        ),
        page(
            "FS281 · fusível de 5 A com 20 A: funde ao fim de 7 segundos",
            series("100", "5 Ω", FUSE, "-F1"),
            &[("-G1", "100.00 V · 0 A")],
        )
        .after(75),
        page(
            "FS281 · mau contacto de 750 Ω em série com 96 Ω",
            poor,
            &[("-R1", "2.723 V · 28.37 mA · 77.26 mW")],
        ),
        page(
            "Fusível de três polos: ao fim de 7 segundos só funde o da carga de 5 Ω",
            three_poles(),
            &[
                ("-R1", "99.95 V · 4.998 A · 499.5 W"),
                ("-R3", "99.95 V · 4.998 A · 499.5 W"),
            ],
        )
        .after(75),
        page(
            "FS282 · a 25 % e sem carga, o cursor dá 2,5 V",
            divider(false),
            &[("-R1", "25 % · 2.5 V")],
        ),
        page(
            "FS282 · com 2,5 kΩ no cursor, os 2,5 V passam a 1,429 V",
            divider(true),
            &[
                ("-R1", "25 % · 1.429 V"),
                ("-R2", "1.429 V · 571.4 µA · 816.3 µW"),
            ],
        ),
        page(
            "FS283 · as duas pistas a 40 %, com 10 V e 5 V",
            ganged(),
            &[("-R1", "40 % · 4 V · 2 V")],
        ),
    ]
}

#[test]
fn cada_pagina_le_o_que_diz() {
    check(all());
}

#[test]
#[ignore = "só a pedido: grava a folha de prova"]
fn escreve_a_folha_das_resistencias() {
    let mut pages = proof(
        "Resistências, potenciómetros e fusíveis",
        "Prova resistências, potenciómetros e fusíveis.toml",
        all(),
    );
    // Com o valor de cada resistência à vista, como na folha de quem a desenha.
    for item in pages.iter_mut().flat_map(|p| &mut p.doc.items) {
        item.show_value = 1;
    }
    write_proof("resistências, potenciómetros e fusíveis", &pages);
}
