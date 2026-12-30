//! A folha de prova dos aparelhos de medida, das lâmpadas e dos sensores de força e Hall: um
//! circuito por página, e o que se deve ler com a simulação a correr. Carregar num aparelho abre a
//! janela dele.

use super::ensaio::write_proof;
use super::folha_da_rede::{check, ladder, page, part, proof, Page, BOTH};
use crate::comum::bancada::{Bench, SWITCH};
use rustsimu_core::editing::properties::Change;
use rustsimu_core::model::SchematicItem;

const SOURCE: i32 = 3021;
const RESISTOR: i32 = 1050;
const GENERATOR: i32 = 3036;
const PHASE: i32 = 3027;
const NEUTRAL: i32 = 3001;
const COIL: i32 = 1082;
const CAPACITOR: i32 = 1080;
const DIODE: i32 = 3016;
const VOLTMETER: i32 = 1119;
const AMMETER: i32 = 1120;
const MULTIMETER: i32 = 1084;
const SCOPE: i32 = 1113;
const TOP: i32 = 54;
const MIDDLE: i32 = 102;
const BOTTOM: i32 = 150;

fn with(mut bench: Bench, changes: &[(&str, &'static str, &str)]) -> Bench {
    for &(tag, key, value) in changes {
        bench.change(tag, Change::Param(key, value.into()));
    }
    bench
}

/// Junta fios que não são nem uma linha nem a descida de um borne.
fn wires(mut bench: Bench, all: &[[i32; 4]]) -> Bench {
    let doc = bench.doc(0);
    for &[x1, y1, x2, y2] in all {
        let id = doc.next_id();
        let wire = SchematicItem::new_wire(id, 4000, x1, y1, x2, y2);
        doc.items.push(wire);
    }
    bench
}

/// Uma fonte e duas resistências em série, com o aparelho na de baixo.
fn on_divider(tipo: i32) -> Bench {
    let mut parts = vec![
        part(SOURCE, "-G1", "24", (72, 90), BOTH),
        part(RESISTOR, "-R1", "1 kΩ", (132, 66), &[TOP, MIDDLE]),
        part(RESISTOR, "-R2", "3 kΩ", (132, 114), &[MIDDLE, BOTTOM]),
    ];
    let mut lines = vec![(TOP, 72, 132), (BOTTOM, 78, 192)];
    if tipo == MULTIMETER {
        parts.push(on_jack());
        lines.extend([(MIDDLE, 132, 216), (138, 198, 216)]);
    } else {
        parts.push(part(tipo, "-P1", "", (192, 120), &[MIDDLE, BOTTOM]));
        lines.push((MIDDLE, 132, 192));
    }
    let b = ladder(&parts, &lines);
    if tipo == MULTIMETER {
        return wires(b, &[AROUND]);
    }
    b
}

/// A subida da ponta do `V/Ω`, à direita do multímetro.
const AROUND: [i32; 4] = [216, MIDDLE, 216, 138];

/// O multímetro ao lado, com as pontas em `V/Ω` e `COM`.
const fn on_jack() -> super::folha_da_rede::Part {
    part(MULTIMETER, "-P1", "", (180, 132), &[132, 132, BOTTOM, 138])
}

/// Só uma peça e o multímetro, sem fonte.
fn on_bench(tipo: i32, tag: &'static str, value: &'static str, dial: &'static str) -> Bench {
    let b = ladder(
        &[
            part(tipo, tag, value, (132, 114), &[MIDDLE, BOTTOM]),
            on_jack(),
        ],
        &[(MIDDLE, 132, 216), (138, 198, 216), (BOTTOM, 132, 192)],
    );
    with(wires(b, &[AROUND]), &[("-P1", "dial", dial)])
}

/// Uma fonte, um aparelho em série e uma resistência.
fn in_series() -> Bench {
    ladder(
        &[
            part(SOURCE, "-G1", "24", (72, 90), BOTH),
            part(AMMETER, "-P1", "", (132, 66), &[TOP, MIDDLE]),
            part(RESISTOR, "-R1", "100 Ω", (132, 114), &[MIDDLE, BOTTOM]),
        ],
        &[(TOP, 72, 132), (BOTTOM, 78, 132)],
    )
}

fn milliamps() -> Bench {
    let b = ladder(
        &[
            part(SOURCE, "-G1", "24", (72, 90), BOTH),
            part(RESISTOR, "-R1", "1 kΩ", (132, 66), &[TOP, 138]),
            part(MULTIMETER, "-P1", "", (180, 132), &[132, 138, BOTTOM, 132]),
        ],
        &[(TOP, 72, 132), (138, 132, 186), (BOTTOM, 78, 192)],
    );
    with(b, &[("-P1", "dial", "milliamps")])
}

/// 100 V a 50 Hz e uma bobina de 50 Ω a 60°.
fn lagging(tipo: i32) -> Bench {
    let b = ladder(
        &[
            part(PHASE, "-G1", "", (96, 48), &[TOP]),
            part(tipo, "-P1", "", (156, 66), &[TOP, TOP, 90, BOTTOM]),
            part(COIL, "-L1", "", (120, 108), &[90, BOTTOM]),
            part(NEUTRAL, "-N1", "", (96, 144), &[BOTTOM]),
        ],
        &[(TOP, 96, 162), (90, 120, 156), (BOTTOM, 96, 162)],
    );
    // 50 Ω × sen 60° ÷ (2π × 50 Hz) = 137,832 mH, com 25 Ω de fio.
    with(
        b,
        &[
            ("-G1", "rms", "100"),
            ("-L1", "winding", "25"),
            ("-L1", "henries", "137.832"),
        ],
    )
}

fn three_phases() -> Bench {
    let b = ladder(
        &[
            part(3006, "-G1", "", (132, 54), &[60, 60, 60, 60]),
            part(1116, "-P1", "", (132, 72), &[60, 60, 60, 60, 90, 114, 90]),
            part(RESISTOR, "-R1", "100 Ω", (108, 114), &[90, BOTTOM]),
            part(RESISTOR, "-R2", "50 Ω", (138, 114), &[114, BOTTOM]),
            part(RESISTOR, "-R3", "100 Ω", (168, 114), &[90, BOTTOM]),
            part(NEUTRAL, "-N1", "", (204, 144), &[BOTTOM]),
        ],
        &[(90, 108, 132), (90, 144, 168)],
    );
    wires(
        b,
        &[
            [108, BOTTOM, 138, BOTTOM],
            [138, BOTTOM, 168, BOTTOM],
            [168, BOTTOM, 204, BOTTOM],
        ],
    )
}

/// Um seno de 1 kHz por uma resistência e um condensador com a mesma reatância: 45°.
fn two_channels() -> Bench {
    let b = ladder(
        &[
            part(GENERATOR, "-G1", "", (72, 90), BOTH),
            part(RESISTOR, "-R1", "1 kΩ", (132, 66), &[TOP, MIDDLE]),
            part(CAPACITOR, "-C1", "", (132, 114), &[MIDDLE, BOTTOM]),
            part(SCOPE, "-P1", "", (204, 120), &[MIDDLE, TOP, BOTTOM, BOTTOM]),
        ],
        &[(TOP, 72, 216), (MIDDLE, 132, 204), (BOTTOM, 78, 216)],
    );
    with(
        b,
        &[
            ("-G1", "amplitude", "5"),
            ("-G1", "hz", "1000"),
            ("-C1", "farads", "0.159155"),
            ("-P1", "seconds_div", "0.0002"),
            ("-P1", "volts_div", "2"),
            ("-P1", "volts_div_2", "2"),
        ],
    )
}

/// A roda a 750 voltas por minuto: oito dentes, 100 impulsos por segundo.
fn hall() -> Bench {
    let b = ladder(
        &[
            part(SOURCE, "-G1", "12", (72, 90), BOTH),
            part(1118, "-B1", "", (132, 90), &[TOP, BOTTOM, 96]),
            part(RESISTOR, "-R1", "1 kΩ", (174, 114), &[96, BOTTOM]),
            part(SCOPE, "-P1", "", (216, 120), &[96, 120, BOTTOM, 132]),
        ],
        &[(TOP, 72, 132), (96, 138, 216), (BOTTOM, 78, 216)],
    );
    with(
        b,
        &[
            ("-B1", "rpm", "750"),
            ("-P1", "volts_div", "5"),
            ("-P1", "level", "6"),
        ],
    )
}

/// O cronómetro com um botão em cada entrada.
fn stopwatch() -> Bench {
    let b = ladder(
        &[
            part(SOURCE, "-G1", "24", (72, 90), BOTH),
            part(SWITCH, "-S1", "", (138, 66), &[TOP, 96]),
            part(SWITCH, "-S2", "", (186, 66), &[TOP, 114]),
            part(SWITCH, "-S3", "", (234, 66), &[TOP, 96]),
            part(1121, "-P1", "", (180, 114), &[96, 114, 96, 138, BOTTOM]),
        ],
        &[
            (TOP, 72, 234),
            (96, 138, 180),
            (96, 192, 234),
            (138, 108, 180),
            (BOTTOM, 78, 192),
        ],
    );
    wires(b, &[[108, TOP, 108, 138]])
}

fn lamps() -> Bench {
    let b = ladder(
        &[
            part(SOURCE, "-G1", "24", (72, 90), BOTH),
            part(9008, "-H1", "", (132, 90), BOTH),
            part(9008, "-H2", "", (180, 90), BOTH),
            part(9011, "-H3", "", (228, 90), BOTH),
        ],
        &[(TOP, 72, 228), (BOTTOM, 78, 228)],
    );
    with(
        b,
        &[
            ("-H1", "load_ohms", "193.5"),
            ("-H2", "rated_volts", "24"),
            ("-H2", "rated_watts", "5"),
            ("-H3", "load_ohms", "100"),
        ],
    )
}

fn two_filaments() -> Bench {
    let b = ladder(
        &[
            part(SOURCE, "-G1", "12", (72, 90), BOTH),
            part(SWITCH, "-S1", "", (198, 66), &[TOP, 96]),
            part(1123, "-H1", "", (156, 114), &[TOP, 96, BOTTOM]),
        ],
        &[(TOP, 72, 198), (96, 162, 198), (BOTTOM, 78, 159)],
    );
    with(b, &[("-H1", "model", "constant")])
}

/// Uma lâmpada com fuga para a terra, por um diferencial.
pub(super) fn leaking() -> Bench {
    let mut b = ladder(
        &[
            part(3003, "-G1", "", (132, 36), &[42, 42]),
            part(6005, "-Q1", "", (132, 54), &[42, 42, 90, 90]),
            part(1122, "-H1", "", (132, 102), &[90, 126]),
            part(3002, "-X1", "", (180, 102), &[108]),
        ],
        &[(108, 138, 180), (126, 132, 150), (90, 138, 150)],
    );
    b = wires(b, &[[150, 90, 150, 126]]);
    b.change("-H1", Change::Fault("leak", true));
    b
}

fn force() -> Bench {
    let b = ladder(
        &[
            part(SOURCE, "-G1", "10", (72, 90), BOTH),
            part(RESISTOR, "-R1", "10 kΩ", (132, 66), &[TOP, MIDDLE]),
            part(1117, "-B1", "", (132, 114), &[MIDDLE, BOTTOM]),
        ],
        &[(TOP, 72, 132), (BOTTOM, 78, 132)],
    );
    with(b, &[("-B1", "newtons", "1")])
}

fn all() -> Vec<Page> {
    let mut live = on_divider(1112);
    live.change("-R2", Change::Param("ohms", "3000".into()));
    vec![
        page(
            "FS421 · o voltímetro de 1 MΩ em 3 kΩ: 17,99 V em vez de 18 V",
            on_divider(VOLTMETER),
            &[("-P1", "17.99 V CC")],
        ),
        page(
            "FS422 · o amperímetro em série: 24 V em 100 Ω",
            in_series(),
            &[("-P1", "240 mA CC")],
        ),
        page(
            "FS308 · o ohmímetro num circuito com tensão avisa e não mede",
            live,
            &[("-P1", "circuito com tensão")],
        ),
        page(
            "FS311 · 100 V, 2 A e 60°: 100 W, 200 VA e 173,2 var",
            lagging(1115),
            // 100 W durante 0,3 s são 8,3333 mWh; o que se lê fica a 0,002 %.
            &[(
                "-P1",
                "100 W · 200 VA · 173.2 var · cos φ 0.500 · 8.334 mWh",
            )],
        ),
        page(
            "FS310 · o mesmo circuito: fator de potência 0,5",
            lagging(1114),
            &[("-P1", "cos φ 0.500")],
        ),
        page(
            "FS312 · três fases de 230 V em 100 Ω, 50 Ω e 100 Ω: 2116 W",
            three_phases(),
            &[(
                "-P1",
                "2.116 kW · 2.116 kVA · 0 var · cos φ 1.000 · 176.3 mWh",
            )],
        ),
        page(
            "FS309 · carregue no osciloscópio: o canal 1 atrasa-se 45°",
            two_channels(),
            &[("-P1", "CH1 7.07 Vpp 1 kHz · CH2 10 Vpp 1 kHz")],
        ),
        page(
            "RS1084 · o multímetro de 10 MΩ em 3 kΩ: 18 V",
            on_divider(MULTIMETER),
            &[("-P1", "18 V CC")],
        ),
        page(
            "RS1084 · em série, na entrada mA: 24 V em 1 kΩ e 1 Ω",
            milliamps(),
            &[("-P1", "23.98 mA CC")],
        ),
        page(
            "RS1084 · resistência de 4,7 kΩ",
            on_bench(RESISTOR, "-R1", "4,7 kΩ", "ohms"),
            &[("-P1", "4.7 kΩ")],
        )
        .after(10),
        page(
            "RS1084 · a queda de um díodo a 1 mA",
            with(
                on_bench(DIODE, "-V1", "", "diode"),
                &[("-V1", "ref_volts", "0.7"), ("-V1", "ref_amps", "1")],
            ),
            &[("-P1", "0.700 V")],
        )
        .after(10),
        page(
            "RS1084 · um condensador de 10 µF",
            with(
                on_bench(CAPACITOR, "-C1", "", "farads"),
                &[("-C1", "farads", "10")],
            ),
            &[("-P1", "10 µF")],
        )
        .after(30),
        page(
            "FS439 · S1 arranca, S2 para e S3 volta a zero",
            stopwatch(),
            &[("-P1", "00:00.00")],
        ),
        page(
            "FS423, FS424 e FS427 · por resistência, por potência e um zumbador",
            lamps(),
            &[
                ("-H1", "acesa · 24 V · 124 mA · 2.977 W"),
                ("-H2", "acesa · 24 V · 208.3 mA · 5 W"),
            ],
        ),
        page(
            "FS425 · feche o diferencial: a fuga pelo PE volta a abri-lo",
            leaking(),
            &[("-H1", "apagada")],
        ),
        page(
            "FS426 · o filamento de 21 W aceso; S1 acende também o de 5 W",
            two_filaments(),
            &[("-G1", "12.00 V · 1.75 A")],
        ),
        page(
            "FS313 · com 1 N, 11,1 kΩ em série com 10 kΩ: carregue no sensor",
            force(),
            &[("-R1", "4.739 V · 473.9 µA · 2.246 mW")],
        ),
        page(
            "FS317 · oito dentes a 750 voltas por minuto: 100 Hz",
            hall(),
            &[("-P1", "CH1 12 Vpp 100 Hz")],
        ),
    ]
}

#[test]
fn cada_pagina_le_o_que_diz() {
    check(all());
}

#[test]
#[ignore = "só a pedido: grava a folha de prova"]
fn escreve_a_folha_dos_aparelhos() {
    let mut pages = proof(
        "Aparelhos de medida e sinalização",
        "Prova aparelhos de medida e sinalização.toml",
        all(),
    );
    for item in pages.iter_mut().flat_map(|p| &mut p.doc.items) {
        item.show_value = i32::from([RESISTOR].contains(&item.tipo));
    }
    write_proof("aparelhos de medida e sinalização", &pages);
}
