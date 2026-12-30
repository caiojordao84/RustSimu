//! A folha de prova dos semicondutores: em cada página, o que se deve ler com a simulação a correr.
//!
//! Os valores são os das fórmulas de cada curva, resolvidas à parte.

use super::ensaio::{lead, write_proof};
use super::folha_da_rede::{check, ladder, page, part, proof, Page, BOTH};
use super::passivos::pole;
use crate::comum::bancada::{Bench, LAMP};
use rustsimu_core::editing::properties::Change;

const SOURCE: i32 = 3021;
const RESISTOR: i32 = 1050;
const BUTTON: i32 = 8000;
const DIODE: i32 = 3016;
const CURRENT: i32 = 1083;
const IGBT: i32 = 1085;
const OPTOCOUPLER: i32 = 1086;
const LED: i32 = 1087;
const TWO_LEDS: i32 = 1088;
const COMMON_CATHODE: i32 = 1089;
const ZENER: i32 = 1090;
const NPN: i32 = 1091;
const PNP: i32 = 1092;
const JFET_N: i32 = 1093;
const JFET_P: i32 = 1094;
const MOSFET_N: i32 = 1095;
const MOSFET_P: i32 = 1096;
const PHASE: i32 = 3027;
const NEUTRAL: i32 = 3001;
const TOP: i32 = 54;
const BOTTOM: i32 = 150;

fn with(mut bench: Bench, changes: &[(&str, &'static str, &str)]) -> Bench {
    for &(tag, key, value) in changes {
        bench.change(tag, Change::Param(key, value.into()));
    }
    bench
}

/// Uma fonte e três ramos, cada um com uma resistência e uma peça. As peças ao contrário têm o
/// primeiro borne em baixo.
fn branches(ohms: &'static str, tipo: i32, upside_down: [bool; 3]) -> Bench {
    let mut parts = vec![part(SOURCE, "-G1", "24", (60, 90), BOTH)];
    let tags = [("-R1", "-V1"), ("-R2", "-V2"), ("-R3", "-V3")];
    for (i, (resistor, tag)) in tags.into_iter().enumerate() {
        let x = 120 + 54 * i as i32;
        parts.push(part(RESISTOR, resistor, ohms, (x, 66), &[TOP, 102]));
        parts.push(match upside_down[i] {
            false => part(tipo, tag, "", (x, 114), &[102, BOTTOM]),
            true => part(tipo, tag, "", (x, 126), &[BOTTOM, 102]).upside_down(),
        });
    }
    ladder(&parts, &[(TOP, 60, 228), (BOTTOM, 66, 228)])
}

/// O transístor a ligar uma lâmpada para o lado do negativo, comandado por um botão ou sempre.
fn low_side(tipo: i32, base: &'static str, button: bool) -> Bench {
    let level = if tipo == IGBT { 123 } else { 120 };
    let ends: &[i32] = if tipo == IGBT {
        &[102, 123, BOTTOM]
    } else {
        &[102, 120, BOTTOM]
    };
    let resistor: &[i32] = if tipo == IGBT { &[90, 123] } else { &[90, 120] };
    let mut parts = vec![
        part(SOURCE, "-G1", "24", (60, 90), BOTH),
        part(LAMP, "-H1", "", (192, 72), &[TOP, 102]),
        part(tipo, "-V1", "", (192, 114), ends),
        part(RESISTOR, "-R1", base, (132, 96), resistor),
    ];
    let mut lines = vec![(TOP, 60, 192), (BOTTOM, 66, 192), (level, 132, 183)];
    if button {
        parts.push(part(BUTTON, "-S1", "", (132, 66), &[TOP, 90]));
    } else {
        parts.push(part(SOURCE, "-G2", "15", (102, 96), &[90, BOTTOM]));
        lines.push((90, 102, 132));
    }
    ladder(&parts, &lines)
}

/// O transístor a ligar uma lâmpada para o lado do positivo: o emissor está em cima.
fn high_side(tipo: i32, base: &'static str) -> Bench {
    // De cabeça para baixo, a base fica à direita.
    ladder(
        &[
            part(SOURCE, "-G1", "24", (60, 90), BOTH),
            part(tipo, "-V1", "", (132, 90), &[102, 84, TOP]).upside_down(),
            part(LAMP, "-H1", "", (132, 114), &[102, BOTTOM]),
            part(RESISTOR, "-R1", base, (174, 90), &[84, 114]),
            part(BUTTON, "-S1", "", (174, 120), &[114, BOTTOM]),
        ],
        &[(TOP, 60, 132), (BOTTOM, 66, 174), (84, 141, 174)],
    )
}

/// Um MOSFET não gasta corrente na porta: sem esta resistência, ficava ligado depois de largar.
fn with_pull(mut b: Bench) -> Bench {
    b.native(RESISTOR, "-R2", (204, 60));
    b.change("-R2", Change::Param("ohms", "100000".into()));
    lead(&mut b, ("-R2", "R1"), ("-V1", "S"), TOP);
    lead(&mut b, ("-R2", "R2"), ("-R1", "R1"), 84);
    b
}

/// Um JFET com a porta a `-G2` volts para o lado que o fecha.
fn jfet(tipo: i32, volts: &'static str) -> Bench {
    let n = tipo == JFET_N;
    let ends: &[i32] = if n { BOTH } else { &[BOTTOM, TOP] };
    let gate: &[i32] = if n { &[BOTTOM, 120] } else { &[120, BOTTOM] };
    ladder(
        &[
            part(SOURCE, "-G1", "24", (60, 90), ends),
            part(RESISTOR, "-R1", "1 kΩ", (192, 66), &[TOP, 102]),
            part(tipo, "-V1", "", (192, 114), &[102, 120, BOTTOM]),
            part(SOURCE, "-G2", volts, (132, 129), gate),
        ],
        &[
            (TOP, if n { 60 } else { 66 }, 192),
            (BOTTOM, if n { 66 } else { 60 }, 192),
            (120, if n { 138 } else { 132 }, 183),
        ],
    )
}

fn bistable() -> Bench {
    ladder(
        &[
            part(SOURCE, "-G1", "24", (48, 90), BOTH),
            part(LAMP, "-H1", "", (120, 66), &[TOP, 90]),
            part(LAMP, "-H2", "", (228, 66), &[TOP, 96]),
            part(NPN, "-V1", "", (120, 114), &[90, 120, BOTTOM]),
            part(NPN, "-V2", "", (228, 114), &[96, 120, BOTTOM]),
            // Cada base vem do coletor do outro.
            part(RESISTOR, "-R1", "1 kΩ", (99, 102), &[96, 120]),
            part(RESISTOR, "-R2", "1 kΩ", (192, 102), &[90, 120]),
            part(BUTTON, "-S1", "", (87, 126), &[120, BOTTOM]),
            part(BUTTON, "-S2", "", (174, 126), &[120, BOTTOM]),
        ],
        &[
            (TOP, 48, 228),
            (BOTTOM, 54, 228),
            (90, 120, 192),
            (96, 99, 228),
            (120, 87, 111),
            (120, 174, 219),
        ],
    )
}

fn optocoupler() -> Bench {
    ladder(
        &[
            part(SOURCE, "-G1", "5", (48, 90), BOTH),
            part(RESISTOR, "-R1", "380 Ω", (102, 66), &[TOP, 102]),
            part(
                OPTOCOUPLER,
                "-V1",
                "",
                (102, 114),
                &[102, BOTTOM, 102, BOTTOM],
            ),
            part(RESISTOR, "-R2", "1 kΩ", (162, 66), &[TOP, 102]),
            part(SOURCE, "-G2", "24", (210, 90), BOTH),
        ],
        &[
            (TOP, 48, 102),
            (BOTTOM, 54, 102),
            (102, 114, 162),
            (TOP, 162, 210),
            (BOTTOM, 114, 216),
        ],
    )
}

fn current(ohms: &'static str) -> Bench {
    ladder(
        &[
            part(CURRENT, "-G1", "", (72, 90), BOTH),
            part(RESISTOR, "-R1", ohms, (132, 90), BOTH),
        ],
        &[(TOP, 72, 132), (BOTTOM, 72, 132)],
    )
}

fn diodes() -> Vec<Page> {
    let ac = ladder(
        &[
            part(PHASE, "-L1", "", (72, 48), &[TOP]),
            part(NEUTRAL, "-N1", "", (72, 144), &[BOTTOM]),
            part(RESISTOR, "-R1", "10 kΩ", (132, 66), &[TOP, 102]),
            part(TWO_LEDS, "-V1", "", (132, 114), &[102, BOTTOM]),
        ],
        &[(TOP, 72, 132), (BOTTOM, 72, 132)],
    );
    let common = ladder(
        &[
            part(SOURCE, "-G1", "24", (60, 90), BOTH),
            part(RESISTOR, "-R1", "1 kΩ", (132, 66), &[TOP, 96]),
            part(RESISTOR, "-R2", "2 kΩ", (156, 66), &[TOP, 108]),
            part(COMMON_CATHODE, "-V1", "", (132, 114), &[96, 108, BOTTOM]),
        ],
        &[(TOP, 60, 156), (BOTTOM, 66, 135), (108, 138, 156)],
    );
    let regulator = ladder(
        &[
            part(SOURCE, "-G1", "24", (60, 90), BOTH),
            part(RESISTOR, "-R1", "470 Ω", (120, 66), &[TOP, 102]),
            part(ZENER, "-V1", "", (120, 126), &[BOTTOM, 102]).upside_down(),
            part(RESISTOR, "-R2", "1 kΩ", (174, 114), &[102, BOTTOM]),
        ],
        &[(TOP, 60, 120), (102, 120, 174), (BOTTOM, 66, 174)],
    );
    vec![
        page(
            "FS288 · V1 conduz, V2 bloqueia, V3 Schottky gasta menos",
            with(
                branches("1 kΩ", DIODE, [false, true, false]),
                &[("-V3", "diode_kind", "schottky")],
            ),
            &[
                ("-V1", "730.2 mV · 23.27 mA · 16.99 mW"),
                ("-V2", "-24 V · -31.03 nA · 744.7 nW"),
                ("-V3", "256.2 mV · 23.74 mA · 6.082 mW"),
            ],
        ),
        page(
            "FS288 · com 60 V: TVS de um sentido (V1 e V2) e de dois (V3)",
            with(
                branches("1 kΩ", DIODE, [false, true, false]),
                &[
                    ("-G1", "volts", "60"),
                    ("-V1", "diode_kind", "tvs"),
                    ("-V2", "diode_kind", "tvs"),
                    ("-V3", "diode_kind", "tvs_both"),
                ],
            ),
            &[
                ("-V1", "776.8 mV · 59.22 mA · 46 mW"),
                ("-V2", "-26.79 V · -33.21 mA · 889.7 mW"),
                ("-V3", "27.54 V · 32.46 mA · 893.9 mW"),
            ],
        ),
        page(
            "FS289 a FS291 · o mesmo LED em vermelho, verde e azul",
            with(
                branches("820 Ω", LED, [false; 3]),
                &[("-V2", "light", "green"), ("-V3", "light", "blue")],
            ),
            &[
                ("-V1", "2.021 V · 26.8 mA · 54.18 mW"),
                ("-V2", "2.16 V · 26.63 mA · 57.53 mW"),
                ("-V3", "3.818 V · 24.61 mA · 93.98 mW"),
            ],
        ),
        page(
            "FS292 · a cor muda com o sentido da corrente",
            branches("1 kΩ", TWO_LEDS, [false, true, false]),
            &[
                ("-V1", "1.964 V · 22.04 mA · 43.28 mW"),
                ("-V2", "-2.102 V · -21.9 mA · 46.03 mW"),
                ("-V3", "1.964 V · 22.04 mA · 43.28 mW"),
            ],
        ),
        page("FS292 · em alternada acendem os dois", ac, &[]).after(20),
        page(
            "RS1089 · cátodo comum: cada canal com a sua resistência",
            common,
            &[
                ("-R1", "21.9 V · 21.9 mA · 479.5 mW"),
                ("-R2", "22.19 V · 11.09 mA · 246.1 mW"),
            ],
        ),
        page(
            "FS293 · o Zener segura 10 V na carga R2",
            regulator,
            &[
                ("-V1", "-10.01 V · -19.76 mA · 197.8 mW"),
                ("-R2", "10.01 V · 10.01 mA · 100.1 mW"),
            ],
        ),
    ]
}

fn transistors() -> Vec<Page> {
    vec![
        page(
            "FS294 · NPN: carregue em S1 e H1 acende",
            low_side(NPN, "1 kΩ", true),
            &[],
        ),
        page(
            "FS295 · PNP: carregue em S1 e H1 acende",
            high_side(PNP, "1 kΩ"),
            &[],
        ),
        page(
            "FS294 · biestável: S1 apaga H1, S2 apaga H2, e fica assim",
            bistable(),
            &[],
        ),
        page(
            "FS296 · JFET de canal N com −1 V na porta",
            jfet(JFET_N, "1"),
            &[("-V1", "18.57 V · 5.434 mA · 100.9 mW")],
        ),
        page(
            "FS297 · JFET de canal P com 1 V na porta",
            jfet(JFET_P, "1"),
            &[("-V1", "-18.97 V · -5.03 mA · 95.42 mW")],
        ),
        page(
            "FS298 · MOSFET de canal N com 15 V na porta",
            low_side(MOSFET_N, "1 kΩ", false),
            &[
                ("-V1", "10.21 mV · 249.9 mA · 2.551 mW"),
                ("-H1", "acesa · 23.99 V · 249.9 mA · 5.995 W"),
            ],
        ),
        page(
            "FS299 · MOSFET de canal P: carregue em S1 e H1 acende",
            with_pull(high_side(MOSFET_P, "10 kΩ")),
            &[],
        ),
        page(
            "RS1085 · IGBT com 15 V na porta",
            low_side(IGBT, "1 kΩ", false),
            &[
                ("-V1", "796.2 mV · 241.7 mA · 192.5 mW"),
                ("-H1", "acesa · 23.2 V · 241.7 mA · 5.608 W"),
            ],
        ),
        page(
            "RS1086 · optoacoplador: 10 mA no LED, até 10 mA na saída",
            with(optocoupler(), &[("-R2", "ohms", "1200")]),
            &[
                ("-R1", "3.8 V · 10 mA · 38 mW"),
                ("-V1", "12 V · 10 mA · 120 mW"),
            ],
        ),
        page(
            "RS1083 · 10 mA em 1 kΩ",
            current("1 kΩ"),
            &[
                ("-G1", "10 V · 10 mA · 100 mW"),
                ("-R1", "10 V · 10 mA · 100 mW"),
            ],
        ),
        page(
            "RS1083 · 10 kΩ é de mais: chega ao limite de 24 V",
            current("10 kΩ"),
            &[
                ("-G1", "limite de tensão atingido · 24 V · 2.4 mA · 57.6 mW"),
                ("-R1", "24 V · 2.4 mA · 57.6 mW"),
            ],
        ),
    ]
}

fn all() -> Vec<Page> {
    let mut all = diodes();
    all.extend(transistors());
    all
}

#[test]
fn cada_pagina_le_o_que_diz() {
    check(all());
}

/// Carregar no botão acende a lâmpada, e largá-lo apaga-a.
#[test]
fn os_botoes_comandam_os_transistores() {
    for (tipo, mut b) in [
        (NPN, low_side(NPN, "1 kΩ", true)),
        (PNP, high_side(PNP, "1 kΩ")),
        (MOSFET_P, with_pull(high_side(MOSFET_P, "10 kΩ"))),
    ] {
        b.run(5);
        assert!(!b.active("-H1"), "{tipo}");
        b.press("-S1");
        b.run(5);
        assert!(b.active("-H1") && b.active("-V1"), "{tipo}");
        b.release("-S1");
        b.run(5);
        assert!(!b.active("-H1") && !b.active("-V1"), "{tipo}");
    }
}

/// Fica como o último botão o deixou.
#[test]
fn o_biestavel_guarda_o_estado() {
    let mut b = bistable();
    for (button, lit, dark) in [("-S1", "-H2", "-H1"), ("-S2", "-H1", "-H2")].repeat(2) {
        b.press(button);
        b.run(5);
        b.release(button);
        b.run(50);
        assert!(b.active(lit) && !b.active(dark), "{button}");
        assert!(pole(&b, lit).amps.dc > 0.2, "{button}");
    }
}

#[test]
#[ignore = "só a pedido: grava a folha de prova"]
fn escreve_a_folha_dos_semicondutores() {
    let pages = proof("Semicondutores", "Prova semicondutores.toml", all());
    write_proof("semicondutores", &pages);
}
