//! A folha de prova dos blocos de controlo, do comparador e das duas placas (FS356 a FS373 e FS495 a
//! FS497): cada bloco nas duas vistas com as mesmas entradas, e as placas em malha fechada.

use super::aparelhos::choose;
use super::controle::POTENTIAL;
use super::ensaio::{set, write_proof};
use super::folha_da_rede::{check, page, proof, Page};
use super::sensores::lay_wire;
use crate::comum::bancada::Bench;
use rustsimu_core::model::{SchematicItem, SINAL};
use rustsimu_core::project::checks::inspect;

const GROUND: i32 = 3024;
const RESISTOR: i32 = 1050;
const GENERATOR: i32 = 3036;
const CONTACT: i32 = 7000;
const LAMP: i32 = 9008;
const SCOPE: i32 = 1113;

fn signal(b: &mut Bench, points: &[(i32, i32)]) {
    let doc = b.doc(0);
    for pair in points.windows(2).filter(|p| p[0] != p[1]) {
        let ((x1, y1), (x2, y2)) = (pair[0], pair[1]);
        let id = doc.next_id();
        let line = SchematicItem::new_wire(id, SINAL, x1, y1, x2, y2);
        doc.items.push(line);
    }
}

fn source(b: &mut Bench, tag: &str, volts: f64, at: (i32, i32)) {
    b.native(POTENTIAL, tag, at);
    set(b, tag, "volts", volts);
}

/// Um bloco em circuito à esquerda e em diagrama à direita, com os mesmos ajustes e entradas.
fn both(tipo: i32, settings: &[(&'static str, f64)], inputs: &[(&str, f64)]) -> Bench {
    let mut b = Bench::new(1);
    b.native(tipo, "-A1", (120, 105));
    b.native(tipo + 9, "-A2", (231, 105));
    for tag in ["-A1", "-A2"] {
        for &(key, value) in settings {
            set(&mut b, tag, key, value);
        }
    }
    for (tag, pin, volts, dy) in [("-P1", "A1", 15.0, -24), ("-P2", "A2", -15.0, 24)] {
        let (x, y) = b.port("-A1", pin);
        source(&mut b, tag, volts, (x, y + dy));
        lay_wire(&mut b, &[(x, y + dy), (x, y)]);
    }
    let spread = inputs.len() as i32 - 1;
    for (part, first) in [("-A1", 0), ("-A2", inputs.len())] {
        for (k, &(pin, volts)) in inputs.iter().enumerate() {
            let tag = format!("-U{}", first + k + 1);
            let (x, y) = b.port(part, pin);
            // As fontes ficam em escada, para se lerem as tensões.
            let away = 18 + 12 * (spread - k as i32);
            let from = (x - away, y + 24 * (2 * k as i32 - spread) / 2);
            source(&mut b, &tag, volts, from);
            let points = [from, (x - away + 6, from.1), (x - away + 6, y), (x, y)];
            match part {
                "-A1" => lay_wire(&mut b, &points),
                _ => signal(&mut b, &points),
            }
        }
        let (x, y) = b.port(part, "y");
        let load = if part == "-A1" { "-R1" } else { "-R2" };
        b.native(RESISTOR, load, (x + 24, y + 15));
        let to = b.port(load, "R1");
        let points = [(x, y), (to.0, y), to];
        match part {
            "-A1" => lay_wire(&mut b, &points),
            _ => signal(&mut b, &points),
        }
        let (x, y) = b.port(load, "R2");
        let ground = if part == "-A1" { "-M1" } else { "-M2" };
        b.native(GROUND, ground, (x, y + 12));
        lay_wire(&mut b, &[(x, y), (x, y + 12)]);
    }
    b
}

/// Os fios de 24 V e de 0 V de uma placa.
fn card(b: &mut Bench, tag: &str) {
    let (x, y) = b.port(tag, "24V");
    source(b, "-P1", 24.0, (x, y - 24));
    lay_wire(b, &[(x, y - 24), (x, y)]);
    let (x, y) = b.port(tag, "0V");
    b.native(GROUND, "-M1", (x, y + 24));
    lay_wire(b, &[(x, y), (x, y + 24)]);
}

/// 6 V contra 5 V de referência: a saída dá 24 V à lâmpada H1, e o contacto acende a H2.
fn comparator() -> Bench {
    let mut b = Bench::new(1);
    b.native(1153, "-K1", (120, 105));
    card(&mut b, "-K1");
    let (x, y) = b.port("-K1", "x");
    source(&mut b, "-U1", 6.0, (x - 30, y));
    lay_wire(&mut b, &[(x - 30, y), (x, y)]);
    set(&mut b, "-K1", "hysteresis", 1.0);
    let (x, y) = b.port("-K1", "y");
    b.native(LAMP, "-H1", (x + 24, y + 15));
    let to = b.port("-H1", "X1");
    lay_wire(&mut b, &[(x, y), (to.0, y), to]);
    let (x, y) = b.port("-H1", "X2");
    b.native(GROUND, "-M2", (x, y + 12));
    lay_wire(&mut b, &[(x, y), (x, y + 12)]);
    source(&mut b, "-P2", 24.0, (228, 81));
    b.native(CONTACT, "-K1", (228, 93));
    b.native(LAMP, "-H2", (228, 117));
    b.native(GROUND, "-M3", (228, 141));
    lay_wire(&mut b, &[(228, 81), (228, 93)]);
    lay_wire(&mut b, &[(228, 105), (228, 117)]);
    lay_wire(&mut b, &[(228, 129), (228, 141)]);
    b
}

/// Uma placa a comandar um processo em diagrama, com a medida a voltar por baixo.
fn closed(tipo: i32, settings: &[(&'static str, f64)], process: &[(i32, f64, f64)]) -> Bench {
    let mut b = Bench::new(1);
    b.native(tipo, "-A1", (102, 105));
    card(&mut b, "-A1");
    for &(key, value) in settings {
        set(&mut b, "-A1", key, value);
    }
    let (x, y) = b.port("-A1", "w");
    source(&mut b, "-U1", 5.0, (x - 30, y));
    lay_wire(&mut b, &[(x - 30, y), (x, y)]);
    let mut from = b.port("-A1", "y");
    for (k, &(block, seconds, gain)) in process.iter().enumerate() {
        let tag = format!("-A{}", k + 2);
        b.native(block, &tag, (165 + 48 * k as i32, 105));
        set(&mut b, &tag, "gain", gain);
        if seconds > 0.0 {
            set(&mut b, &tag, "seconds", seconds);
        }
        let to = b.port(&tag, "x");
        signal(&mut b, &[from, to]);
        from = b.port(&tag, "y");
    }
    let to = b.port("-A1", "x");
    let (right, left) = (from.0 + 12, to.0 - 12);
    let back = [
        from,
        (right, from.1),
        (right, 165),
        (left, 165),
        (left, to.1),
        to,
    ];
    signal(&mut b, &back);
    b
}

/// Uma onda quadrada em dois atrasos, com as duas respostas no osciloscópio.
fn waves() -> Bench {
    let mut b = Bench::new(1);
    b.native(GENERATOR, "-G1", (51, 105));
    choose(&mut b, "-G1", "wave", "square");
    set(&mut b, "-G1", "hz", 1.0);
    set(&mut b, "-G1", "amplitude", 5.0);
    b.native(SCOPE, "-P1", (204, 135));
    let (from, com) = (b.port("-G1", "OUT"), b.port("-G1", "COM"));
    b.native(GROUND, "-M1", (com.0, com.1 + 24));
    lay_wire(&mut b, &[com, (com.0, com.1 + 24)]);
    let gutter = 78;
    let top = 60;
    signal(&mut b, &[from, (from.0, top), (gutter, top)]);
    let blocks = [(1149, 60, "CH2+"), (1150, 96, "CH1+")];
    for (k, (tipo, y, channel)) in blocks.into_iter().enumerate() {
        let tag = format!("-A{}", k + 1);
        b.native(tipo, &tag, (126, y));
        set(&mut b, &tag, "seconds", 0.05);
        let (to, out) = (b.port(&tag, "x"), b.port(&tag, "y"));
        signal(&mut b, &[(gutter, [top, 69][k]), (gutter, to.1), to]);
        let end = b.port("-P1", channel);
        signal(&mut b, &[out, (end.0, out.1), end]);
    }
    set(&mut b, "-A2", "damping", 0.3);
    let ends = ["CH1-", "CH2-"].map(|pin| b.port("-P1", pin));
    let (x, y) = ends[0];
    b.native(GROUND, "-M2", (x, y + 18));
    lay_wire(&mut b, &[ends[1], (ends[1].0, y + 9), (x, y + 9)]);
    lay_wire(&mut b, &[(x, y), (x, y + 9), (x, y + 18)]);
    b
}

fn all() -> Vec<Page> {
    let x = |volts: f64| [("x", volts)];
    let limits = [
        ("input_min", 0.0),
        ("input_max", 10.0),
        ("output_min", -5.0),
        ("output_max", 5.0),
    ];
    let second = [("seconds", 0.05), ("damping", 0.3), ("gain", 2.0)];
    vec![
        page(
            "FS356 e FS365 · 1 + 2 + 3 V e um deslocamento de 0,5 V",
            both(
                1135,
                &[("offset", 0.5)],
                &[("x1", 1.0), ("x2", 2.0), ("x3", 3.0)],
            ),
            &[("-A1", "6.5 V"), ("-A2", "6.5 V")],
        ),
        page(
            "FS357 e FS366 · com a entrada parada, a derivada é zero",
            both(1136, &[("gain", 100.0), ("filter_ms", 10.0)], &x(3.0)),
            &[("-A1", "0 V"), ("-A2", "0 V")],
        ),
        page(
            "FS358 e FS367 · 2 V com ganho 2,5",
            both(1137, &[("gain", 2.5)], &x(2.0)),
            &[("-A1", "5 V"), ("-A2", "5 V")],
        ),
        page(
            "FS359 e FS368 · 3 V, acima dos 2 V de histerese",
            both(1138, &[("hysteresis", 2.0)], &x(3.0)),
            &[("-A1", "13.5 V"), ("-A2", "1 V")],
        ),
        page(
            "FS360 e FS369 · 0,1 V com ganho 10 durante 3 s",
            both(1139, &[("gain", 10.0)], &x(0.1)),
            &[("-A1", "3 V"), ("-A2", "3 V")],
        ),
        page(
            "FS361 e FS370 · 2 V com ganho 3, ao fim de muitas constantes de tempo",
            both(1140, &[("seconds", 0.1), ("gain", 3.0)], &x(2.0)),
            &[("-A1", "6 V"), ("-A2", "6 V")],
        ),
        page(
            "FS362 e FS371 · 3 V com ganho 2, já sem oscilar",
            both(1141, &second, &x(3.0)),
            &[("-A1", "6 V"), ("-A2", "6 V")],
        ),
        page(
            "FS363 e FS372 · 7 V menos 3 V",
            both(1142, &[], &[("w", 7.0), ("x", 3.0)]),
            &[("-A1", "4 V"), ("-A2", "4 V")],
        ),
        page(
            "FS364 e FS373 · de 0 a 10 V para −5 a 5 V, com 12 V à entrada",
            both(1143, &limits, &x(12.0)),
            &[("-A1", "5 V"), ("-A2", "5 V")],
        ),
        page(
            "FS495 · 6 V contra 5 V de referência, com 1 V de histerese",
            comparator(),
            &[
                ("-H1", "acesa · 24 V · 250 mA · 6 W"),
                ("-H2", "acesa · 24 V · 250 mA · 6 W"),
            ],
        ),
        page(
            "FS496 · o PID leva a medida de um atraso aos 5 V pedidos",
            closed(1154, &[("kp", 2.0), ("ki", 10.0)], &[(1149, 0.2, 1.0)]),
            &[("-A1", "5 V"), ("-A2", "5 V")],
        ),
        page(
            "FS497 · a placa de estado para um processo com atraso e integração",
            closed(
                1155,
                &[("k_error", 1.0), ("k_speed", 40.0), ("k_total", 4.0)],
                &[(1149, 0.05, 1.0), (1148, 0.0, 5.0)],
            ),
            &[("-A1", "0 V"), ("-A3", "5 V")],
        ),
        page(
            "FS370 e FS371 · uma onda quadrada em dois atrasos",
            waves(),
            &[],
        ),
    ]
    .into_iter()
    .map(|page| page.after(30))
    .collect()
}

#[test]
fn cada_pagina_le_o_que_diz() {
    check(all());
}

#[test]
fn a_verificacao_nao_encontra_nada() {
    let pages = proof("Blocos de controlo", "", all());
    let found = inspect(Default::default(), &pages);
    assert!(found.is_empty(), "{found:?}");
}

#[test]
#[ignore = "só a pedido: grava a folha de prova"]
fn escreve_a_folha_de_controle() {
    let file = "Prova blocos de controlo e controladores.toml";
    let pages = proof("Blocos de controlo e controladores", file, all());
    write_proof("blocos de controlo e controladores", &pages);
}
