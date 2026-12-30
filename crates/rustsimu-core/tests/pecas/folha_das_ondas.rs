//! A folha de prova das ondas: geradores rápidos, díodos em alternada, duas frequências e cargas
//! trifásicas. Em cada página, o que se deve ler com a simulação a correr.

use super::ensaio::write_proof;
use super::folha_da_rede::{check, ladder, page, part, proof, Page, BOTH};
use crate::comum::bancada::{Bench, LAMP};
use rustsimu_core::editing::properties::Change;

const PWM: i32 = 3032;
const GENERATOR: i32 = 3035;
const RESISTOR: i32 = 1050;
const COIL: i32 = 9000;
const DIODE: i32 = 3016;
const PHASE: i32 = 3027;
const NEUTRAL: i32 = 3001;
const THREE_PHASES: i32 = 3025;
const TOP: i32 = 54;
const BOTTOM: i32 = 150;

fn with(mut bench: Bench, changes: &[(&str, &'static str, &str)]) -> Bench {
    for &(tag, key, value) in changes {
        bench.change(tag, Change::Param(key, value.into()));
    }
    bench
}

fn pulses(duty: &str) -> Bench {
    let bench = ladder(
        &[
            part(PWM, "-G1", "", (72, 90), BOTH),
            part(LAMP, "-H1", "24 V", (132, 90), BOTH),
            part(COIL, "-K1", "24 V", (192, 90), BOTH),
        ],
        &[(TOP, 72, 192), (BOTTOM, 72, 192)],
    );
    let changes = [
        ("-G1", "amplitude", "24"),
        ("-G1", "hz", "100"),
        ("-G1", "duty", duty),
    ];
    with(bench, &changes)
}

fn two_generators(hz: &str) -> Bench {
    let bench = ladder(
        &[
            part(GENERATOR, "-G1", "", (72, 66), &[TOP, 102]),
            part(GENERATOR, "-G2", "", (72, 108), &[102, BOTTOM]),
            part(RESISTOR, "-R1", "100 Ω", (132, 90), BOTH),
        ],
        &[(TOP, 72, 132), (BOTTOM, 72, 132)],
    );
    let changes = [
        ("-G1", "amplitude", "30"),
        ("-G1", "hz", "50"),
        ("-G2", "amplitude", "40"),
        ("-G2", "hz", hz),
    ];
    with(bench, &changes)
}

fn half_wave() -> Bench {
    ladder(
        &[
            part(PHASE, "-L1", "", (72, 60), &[72]),
            part(DIODE, "-D1", "", (132, 78), &[72, 108]),
            part(LAMP, "-H1", "230 V", (132, 114), &[108, BOTTOM]),
            part(NEUTRAL, "-N1", "", (72, 138), &[BOTTOM]),
        ],
        &[(72, 72, 132), (BOTTOM, 72, 132)],
    )
}

fn bridge() -> Bench {
    const LOW: i32 = 168;
    ladder(
        &[
            part(PHASE, "-L1", "", (60, 108), &[120]),
            part(NEUTRAL, "-N1", "", (180, 108), &[120]),
            part(DIODE, "-D3", "", (84, 84), &[72, 120]),
            part(DIODE, "-D1", "", (84, 132), &[120, LOW]),
            part(DIODE, "-D4", "", (144, 84), &[72, 120]),
            part(DIODE, "-D2", "", (144, 132), &[120, LOW]),
            part(LAMP, "-H1", "230 V", (228, 108), &[72, LOW]),
        ],
        &[
            (72, 84, 228),
            (120, 60, 84),
            (120, 144, 180),
            (LOW, 84, 228),
        ],
    )
}

/// Três resistências em estrela, com ou sem o neutro ligado.
fn star(ohms: [&'static str; 3], volts: &str, neutral: bool) -> Bench {
    let mut parts = vec![
        part(THREE_PHASES, "-G1", "", (96, 60), &[72, 84, 96]),
        part(RESISTOR, "-R1", ohms[0], (132, 108), &[72, 138]),
        part(RESISTOR, "-R2", ohms[1], (162, 108), &[84, 138]),
        part(RESISTOR, "-R3", ohms[2], (192, 108), &[96, 138]),
    ];
    let mut lines = vec![(72, 96, 132), (84, 102, 162), (96, 108, 192)];
    if neutral {
        parts.push(part(NEUTRAL, "-N1", "", (222, 126), &[138]));
        lines.push((138, 132, 222));
    } else {
        lines.push((138, 132, 192));
    }
    with(ladder(&parts, &lines), &[("-G1", "rms", volts)])
}

fn delta() -> Bench {
    let bench = ladder(
        &[
            part(THREE_PHASES, "-G1", "", (96, 60), &[72, 114, 156]),
            part(RESISTOR, "-R1", "40 Ω", (150, 84), &[72, 114]),
            part(RESISTOR, "-R2", "40 Ω", (150, 126), &[114, 156]),
            part(RESISTOR, "-R3", "40 Ω", (192, 108), &[72, 156]),
        ],
        &[(72, 96, 192), (114, 102, 150), (156, 108, 192)],
    );
    with(bench, &[("-G1", "rms", "230.94")])
}

fn all() -> Vec<Page> {
    vec![
        page(
            "PWM a 100 Hz, ligado 50 % do tempo",
            pulses("50"),
            &[
                ("-G1", "16.97 V · 100 Hz · 265.2 mA"),
                ("-H1", "acesa · 16.97 V · 176.8 mA · 3 W"),
                ("-K1", "ligado · 16.97 V · 88.39 mA · 1.5 W"),
            ],
        ),
        page(
            "PWM a 100 Hz, ligado 25 % do tempo",
            pulses("25"),
            &[
                ("-H1", "acesa · 12 V · 125 mA · 1.5 W"),
                ("-K1", "desligado · 12 V · 62.5 mA · 750 mW"),
            ],
        ),
        page(
            "Um díodo deixa passar meia onda",
            half_wave(),
            &[("-H1", "acesa · 162.2 V · 18.39 mA · 2.983 W")],
        ),
        page(
            "Ponte de quatro díodos",
            bridge(),
            &[("-H1", "acesa · 228.7 V · 25.94 mA · 5.931 W")],
        ),
        page(
            "Geradores de 50 e 60 Hz em série",
            two_generators("60"),
            &[("-R1", "35.36 V · 353.6 mA · 12.5 W")],
        ),
        page(
            "Os mesmos, os dois a 50 Hz",
            two_generators("50"),
            &[("-R1", "49.5 V · 495 mA · 24.5 W")],
        ),
        page(
            "Estrela de 40 Ω a 400 V",
            star(["40 Ω"; 3], "230.94", true),
            &[("-R1", "230.9 V · 5.774 A · 1.333 kW")],
        ),
        page(
            "As mesmas resistências em triângulo",
            delta(),
            &[("-R1", "400 V · 10 A · 4 kW")],
        ),
        page(
            "Estrela desequilibrada com neutro",
            star(["23 Ω", "46 Ω", "46 Ω"], "230", true),
            &[
                ("-R1", "230 V · 10 A · 2.3 kW"),
                ("-R2", "230 V · 5 A · 1.15 kW"),
            ],
        ),
        page(
            "A mesma, com o neutro interrompido",
            star(["23 Ω", "46 Ω", "46 Ω"], "230", false),
            &[
                ("-R1", "172.5 V · 7.5 A · 1.294 kW"),
                ("-R2", "263.5 V · 5.728 A · 1.509 kW"),
                ("-R3", "263.5 V · 5.728 A · 1.509 kW"),
            ],
        ),
    ]
}

#[test]
fn cada_pagina_le_o_que_diz() {
    check(all());
}

#[test]
#[ignore = "só a pedido: grava a folha de prova"]
fn escreve_a_folha_das_ondas() {
    let file = "Prova ondas e trifásico.toml";
    let pages = proof("Ondas e trifásico", file, all());
    write_proof("ondas e trifásico", &pages);
}
