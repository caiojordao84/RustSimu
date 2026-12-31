//! A folha de prova dos proporcionais (FS094, FS095, FS130, FS232 a FS241, FS412, FS420 e FS586 a
//! FS588): em cada folha, o cartão faz o pedido, o amplificador leva-o à peça, e vê-se-a mexer.

use super::celula_oleo::{connect, way, End, Way};
use super::ensaio::{fluid, lay, set, write_proof};
use super::folha_da_rede::{check, page, proof, Page};
use super::sensores::lay_wire;
use crate::comum::bancada::Bench;
use rustsimu_core::project::checks::inspect;
use rustsimu_core::symbols::params::proportional::{DWELL, LEVER, RAMPS, USED, VALUES};
use End::{Load, Source, Tank};

const GROUND: i32 = 3024;
const POTENTIAL: i32 = 3022;
const CARD: i32 = 1156;
const VIEWER: i32 = 1157;
const POSITION: i32 = 1158;
const ONE: i32 = 1159;
const TWO: i32 = 1160;

/// Os quatro pedidos do cartão (V): numa peça de um só sentido e numa de dois.
const ONE_WAY: [f64; 4] = [5.0, 10.0, 2.5, 0.0];
const BOTH_WAYS: [f64; 4] = [5.0, -5.0, 10.0, -10.0];
/// Onde ficam a peça de óleo ou de ar, o cartão e o amplificador.
const BODY: (i32, i32) = (84, 120);
const CARD_AT: (i32, i32) = (201, 96);
const AMPLIFIER_AT: (i32, i32) = (261, 96);

/// Os 24 V por cima e a massa por baixo.
fn fed(b: &mut Bench, tag: &str, k: usize) {
    let (x, y) = b.port(tag, "24V");
    let (source, ground) = (format!("-P{k}"), format!("-M{k}"));
    b.native(POTENTIAL, &source, (x, y - 15));
    set(b, &source, "volts", 24.0);
    lay_wire(b, &[(x, y - 15), (x, y)]);
    let (x, y) = b.port(tag, "0V");
    b.native(GROUND, &ground, (x, y + 15));
    lay_wire(b, &[(x, y), (x, y + 15)]);
}

/// O cartão: três segundos em cada valor, e dois décimos de segundo por volt a caminho dele.
fn card(b: &mut Bench, values: [f64; 4]) {
    b.native(CARD, "-A1", CARD_AT);
    fed(b, "-A1", 1);
    for (key, value) in VALUES.into_iter().zip(values) {
        set(b, "-A1", key, value);
    }
    for key in RAMPS {
        set(b, "-A1", key, 0.2);
    }
    set(b, "-A1", DWELL, 3.0);
    set(b, "-A1", USED, 4.0);
}

/// O cartão e o amplificador da peça número `n`.
fn electric(b: &mut Bench, n: usize, tipo: i32, values: [f64; 4]) {
    card(b, values);
    let tag = format!("{n}Y1");
    b.native(tipo, &tag, AMPLIFIER_AT);
    fed(b, &tag, 2);
    let (from, to) = (b.port("-A1", "y"), b.port(&tag, "w"));
    lay_wire(b, &[from, to]);
}

/// A peça número `n`. O nome dela está no cimo da folha.
fn unnamed(b: &mut Bench, class: &str, n: usize, at: (i32, i32)) -> String {
    let part = format!("{n}V1");
    fluid(b, class, &part, at);
    part
}

fn oil(class: &str, n: usize, ways: &[Way]) -> Bench {
    let mut b = Bench::new(1);
    unnamed(&mut b, class, n, BODY);
    connect(&mut b, ways, n, BODY);
    b
}

const SUPPLY: Way = way("P", (0, 27), Source(100.0));
const BACK: Way = way("T", (9, 15), Tank);
const LOAD_A: Way = way("A", (18, -30), Load(1.0)).read_at(9);
const LOAD_B: Way = way("B", (18, -12), Load(1.0)).read_at(9);
/// Carga que chegue para a redutora ter o que segurar.
const REDUCED: Way = way("A", (18, -12), Load(4.0)).read_at(9);

fn four_three(class: &str, n: usize, tipo: i32) -> Bench {
    let mut b = oil(class, n, &[SUPPLY, BACK, LOAD_A, LOAD_B]);
    electric(&mut b, n, tipo, BOTH_WAYS);
    b
}

fn driven(class: &str, n: usize, ways: &[Way]) -> Bench {
    let mut b = oil(class, n, ways);
    electric(&mut b, n, ONE, ONE_WAY);
    b
}

/// Uma bomba comanda-se pelo solenoide escolhido nas propriedades.
fn pump(n: usize) -> Bench {
    let ways = [
        way("P", (18, -12), Load(1.0)).read_at(9),
        way("S", (0, 18), Tank),
    ];
    let mut b = driven("HBPR", n, &ways);
    let (_, id) = b.id_of(&format!("{n}V1"));
    let item = b.doc(0).items.iter_mut().find(|i| i.id == id).unwrap();
    item.set_fluid_links(&format!("{n}Y1"), "");
    b
}

/// A 5/3 com um cilindro: 5 V ao centro, para um lado até 10 e para o outro até 0.
fn cylinder(n: usize) -> Bench {
    let mut b = Bench::new(1);
    let valve = unnamed(&mut b, "PVPR", n, (BODY.0, BODY.1 + 9));
    fluid(&mut b, "PAL2", "1A1", (BODY.0 - 6, 90));
    for (from, to) in [("4", "1"), ("2", "2")] {
        let (from, to) = (b.port(&valve, from), b.port("1A1", to));
        lay(&mut b, &[from, (from.0, 114), (to.0, 114), to]);
    }
    let one = b.port(&valve, "1");
    fluid(&mut b, "PPE1", "0Z1", (one.0, one.1 + 18));
    lay(&mut b, &[one, (one.0, one.1 + 18)]);
    electric(&mut b, n, POSITION, [7.5, 2.5, 10.0, 0.0]);
    b
}

/// A reguladora com o pedido direto do cartão, e um reservatório na saída.
fn regulator(n: usize) -> Bench {
    let mut b = Bench::new(1);
    let part = unnamed(&mut b, "PREGE", n, BODY);
    let (one, two) = (b.port(&part, "1"), b.port(&part, "2"));
    fluid(&mut b, "PPE1", "0Z1", (one.0, one.1 + 18));
    lay(&mut b, &[one, (one.0, one.1 + 18)]);
    fluid(&mut b, "ADEP1", "0Z2", (two.0, two.1 - 18));
    lay(&mut b, &[two, (two.0, two.1 - 18)]);
    card(&mut b, ONE_WAY);
    let (from, to) = (b.port("-A1", "y"), b.port(&part, "w"));
    let (right, low) = (from.0 + 9, 159);
    let around = [
        from,
        (right, from.1),
        (right, low),
        (to.0 + 12, low),
        (to.0 + 12, to.1),
        to,
    ];
    lay_wire(&mut b, &around);
    b
}

fn viewer() -> Bench {
    let mut b = Bench::new(1);
    card(&mut b, ONE_WAY);
    b.native(VIEWER, "-Y1", (AMPLIFIER_AT.0, 114));
    let (from, to) = (b.port("-A1", "y"), b.port("-Y1", "A1"));
    lay_wire(&mut b, &[from, (to.0, from.1), to]);
    let (x, y) = b.port("-Y1", "A2");
    b.native(GROUND, "-M2", (x, y + 15));
    lay_wire(&mut b, &[(x, y), (x, y + 15)]);
    b
}

fn six_ways(n: usize) -> Bench {
    let ways = [
        way("P2", (0, 33), Source(100.0)),
        way("P1", (21, 27), Source(100.0)),
        way("T2", (12, 18), Tank),
        way("T1", (-12, -9), Tank),
        LOAD_A,
        LOAD_B,
    ];
    let mut b = oil("HPRM", n, &ways);
    set(&mut b, &format!("{n}V1"), LEVER, 60.0);
    b
}

fn block(n: usize) -> Bench {
    oil(
        "HPRLS",
        n,
        &[
            way("P", (-6, 66), Source(100.0)),
            way("T", (3, 60), Tank),
            way("LS", (30, 66), End::Gauge),
            way("A1", (66, -30), Load(1.0)).read_at(57),
            way("B1", (18, -6), Tank),
            way("A2", (66, -12), Load(1.0)).read_at(57),
            way("B2", (48, -6), Tank),
        ],
    )
}

fn all() -> Vec<Page> {
    let relief = way("P", (-24, -12), Source(200.0)).read_at(-12);
    let below = way("T", (0, 18), Tank);
    let pages = vec![
        page(
            "FS094, FS586 e FS412 · 5/3 proporcional de ar com cilindro: 7,5 V abrem metade",
            cylinder(1),
            &[("1V1", "Gaveta: 50%"), ("1Y1", "Comando: 75%")],
        ),
        page(
            "FS095 · reguladora comandada por tensão: 5 V em 10 pedem 3 bar em 6",
            regulator(2),
            &[("2V1", "Ajuste: 3.0 bar · 3.0 bar"), ("-A1", "W1 · 5 V")],
        ),
        page(
            "FS130 · bomba proporcional: metade de 2,112 l/min",
            pump(3),
            &[("3V1", "1.06 l/min"), ("3Y1", "Comando: 50%")],
        ),
        page(
            "FS232 · 4/3 de resposta rápida, com a posição do carretel controlada",
            four_three("HPR43S", 4, POSITION),
            &[("4V1", "Gaveta: 50%"), ("4Y1", "Comando: 50%")],
        ),
        page(
            "FS233 e FS588 · 4/3 de centro fechado, com o amplificador de dois canais",
            four_three("HPR43F", 5, TWO),
            &[("5V1", "Gaveta: 50%"), ("5Y1", "A 50% · B 0%")],
        ),
        page(
            "FS234 · 4/3 que ao centro descarrega A e B para T",
            four_three("HPR43T", 6, TWO),
            &[("6V1", "Gaveta: 50%"), ("6Y1", "A 50% · B 0%")],
        ),
        page(
            "FS235 e FS587 · estranguladora proporcional, com o amplificador de um canal",
            driven("HPRE", 7, &[way("A", (0, 27), Source(100.0)), LOAD_B]),
            &[("7V1", "Gaveta: 50%"), ("7Y1", "Comando: 50%")],
        ),
        page(
            "FS236 · limitadora proporcional: 5 V pedem 50 bar",
            driven("HPRL", 8, &[relief, below]),
            &[("8V1", "Ajuste: 50.0 bar")],
        ),
        page(
            "FS237 · limitadora pilotada, com o dreno em Y",
            driven("HPRLP", 9, &[relief, below, way("Y", (12, 15), Tank)]),
            &[("9V1", "Ajuste: 50.0 bar")],
        ),
        page(
            "FS238 · redutora de três vias: a corrente conta a partir de 10 %",
            driven("HPRR3", 10, &[SUPPLY, BACK, REDUCED]),
            &[("10V1", "Ajuste: 48.9 bar")],
        ),
        page(
            "FS239 · redutora pilotada, com o dreno em Y",
            driven("HPRR2", 11, &[SUPPLY, REDUCED, way("Y", (12, 15), Tank)]),
            &[("11V1", "Ajuste: 15.0 bar")],
        ),
        page(
            "FS240 · 6/3 de alavanca: puxe a alavanca com a simulação a correr",
            six_ways(12),
            &[("12V1", "Gaveta: 60%")],
        ),
        page(
            "FS241 · bloco com sensor de carga: cada alavanca regula a secção dela",
            block(13),
            &[("13V1", "Gaveta: 0% / 0%")],
        ),
        page(
            "FS420 · solenoide proporcional: a marca mostra o curso",
            viewer(),
            &[("-Y1", "Curso: 42%")],
        ),
    ];
    pages.into_iter().map(|page| page.after(20)).collect()
}

#[test]
fn cada_pagina_le_o_que_diz() {
    check(all());
}

#[test]
fn a_verificacao_nao_encontra_nada() {
    let pages = proof("Proporcionais", "", all());
    let found = inspect(Default::default(), &pages);
    assert!(found.is_empty(), "{found:?}");
}

#[test]
#[ignore = "só a pedido: grava a folha de prova"]
fn escreve_a_folha_dos_proporcionais() {
    let pages = proof("Proporcionais", "Prova proporcionais.toml", all());
    write_proof("proporcionais", &pages);
}
