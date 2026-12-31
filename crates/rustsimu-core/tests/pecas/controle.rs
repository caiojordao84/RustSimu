//! Os blocos de controlo, em circuito e em diagrama, o comparador e as duas placas (FS356 a FS373 e
//! FS495 a FS497), com cada ajuste no mínimo, no valor inicial e no máximo.
//!
//! Os valores esperados saem das fórmulas da resposta a um degrau ou a uma rampa, escritas aqui.

use super::aparelhos::choose;
use super::circuito_oleo::{self as oil, End};
use super::ensaio::set;
use super::folha_da_rede::{ladder, part};
use super::passivos::{everywhere, pole};
use super::sensores::{join_at, lay_wire, sensor};
use crate::comum::bancada::{near, Bench};
use rustsimu_core::model::SchematicItem;
use rustsimu_core::symbols::params::air::STROKE;

pub(super) const POTENTIAL: i32 = 3022;
const GROUND: i32 = 3024;
const RESISTOR: i32 = 1050;
const CONTACT: i32 = 7000;
/// A peça em prova.
pub(super) const PART: &str = "-A1";
pub(super) const LOAD: &str = "-R1";
/// A carga é de 1 kΩ, e a saída tem 1 Ω.
const DROP: f64 = 1000.0 / 1001.0;

const TOP: i32 = 54;
const BOTTOM: i32 = 150;
/// As fontes de cada entrada.
const INPUTS: [&str; 3] = ["-U1", "-U2", "-U3"];

/// Uma fonte e o fio dela, direito, até ao borne. `(dx, dy)` é onde fica a partir dele.
pub(super) fn potential(
    b: &mut Bench,
    tag: &str,
    volts: f64,
    (dx, dy): (i32, i32),
    to: (&str, &str),
) {
    let (x, y) = b.port(to.0, to.1);
    b.native(POTENTIAL, tag, (x + dx, y + dy));
    set(b, tag, "volts", volts);
    b.wire((tag, &pin(b, tag)), to);
}

/// O nome do primeiro borne de uma peça.
fn pin(b: &Bench, tag: &str) -> String {
    let (sheet, id) = b.id_of(tag);
    let item = b.pages[sheet].doc.items.iter().find(|i| i.id == id);
    let symbol = rustsimu_core::symbols::symbol_of(item.unwrap()).unwrap();
    symbol.world_pins(item.unwrap())[0].1.clone()
}

/// A peça com uma fonte em cada entrada, a alimentação `rails` nos bornes dela e 1 kΩ na saída.
pub(super) fn rig(tipo: i32, rails: &[(&str, f64)], inputs: &[&str]) -> Bench {
    let mut b = Bench::new(1);
    b.native(tipo, PART, (300, 300));
    for (k, (pin, volts)) in rails.iter().enumerate() {
        let from = (0, [-48, 48][k]);
        potential(&mut b, ["-P1", "-P2"][k], *volts, from, (PART, pin));
    }
    for (k, pin) in inputs.iter().enumerate() {
        potential(&mut b, INPUTS[k], 0.0, (-60, 0), (PART, pin));
    }
    b.native(RESISTOR, LOAD, (399, 330));
    set(&mut b, LOAD, "ohms", 1000.0);
    let (from, to) = (b.port(PART, "y"), b.port(LOAD, "R1"));
    lay_wire(&mut b, &[from, (to.0, from.1), to]);
    b.native(GROUND, "-M1", (399, 402));
    b.wire((LOAD, "R2"), ("-M1", &pin(&b, "-M1")));
    b
}

pub(super) const SYMMETRIC: [(&str, f64); 2] = [("A1", 15.0), ("A2", -15.0)];
pub(super) const CARD: [(&str, f64); 2] = [("24V", 24.0), ("0V", 0.0)];

/// As duas vistas de um bloco: em circuito, com ± 15 V, e em diagrama.
fn both(circuit: i32, inputs: &[&str]) -> [Bench; 2] {
    let one = rig(circuit, &SYMMETRIC, inputs);
    [one, rig(circuit + 9, &[], inputs)]
}

pub(super) fn drive(b: &mut Bench, volts: &[f64]) {
    for (tag, volts) in INPUTS.iter().zip(volts) {
        set(b, tag, "volts", *volts);
    }
}

pub(super) fn out(b: &Bench) -> f64 {
    pole(b, LOAD).volts.dc
}

fn is(what: &str, read: f64, expected: f64) {
    let expected = expected * DROP;
    near(what, read, expected, 1e-4 + expected.abs() * 1e-4);
}

/// Com estas entradas desde o princípio, a saída passados `ms`.
fn gives(what: &str, b: &Bench, volts: &[f64], ms: u64, expected: f64) {
    let mut b = b.reopened("toml");
    drive(&mut b, volts);
    everywhere(&b, ms, |how, b| {
        is(&format!("{what} {volts:?}, {how}"), out(b), expected);
    });
}

/// FS356 e FS365.
#[test]
fn somador() {
    for mut b in both(1135, &["x1", "x2", "x3"]) {
        gives("soma", &b, &[1.0, 2.0, -4.5], 100, -1.5);
        for offset in [-5.0, 0.0, 5.0] {
            set(&mut b, PART, "offset", offset);
            gives("desvio", &b, &[1.0, 2.0, 3.0], 100, 6.0 + offset);
        }
    }
}

/// FS357 e FS366. Num degrau de `u`, K/T·u·e^(−t/T).
#[test]
fn derivador() {
    for mut b in both(1136, &["x"]) {
        // No fim de um degrau curto não fica nada.
        gives("inicial", &b, &[5.0], 100, 0.0);
        for (gain, filter) in [(1.0, 100.0), (100.0, 100.0), (1000.0, 100.0), (100.0, 40.0)] {
            set(&mut b, PART, "gain", gain);
            set(&mut b, PART, "filter_ms", filter);
            let u = 0.5;
            // O salto reparte-se pelo período de cálculo, de 0,5 ms.
            let spread = filter / 0.5 * (1.0 - (-0.5 / filter).exp());
            let expected = gain / filter * u * (-100.0 / filter).exp() * spread;
            gives("degrau", &b, &[u], 100, expected);
        }
        set(&mut b, PART, "filter_ms", 0.01);
        gives("filtro mínimo", &b, &[1.0], 100, 0.0);
    }
}

/// Troca a fonte da entrada `x` por uma rampa de 10 V/s, que é um integrador com 0,1 V à entrada.
fn ramp(b: &mut Bench, source: &str) {
    let (x, y) = b.port(PART, "x");
    let doc = b.doc(0);
    doc.items.retain(|i| i.tag != source);
    let old = |w: &SchematicItem| w.is_wire() && (w.x2, w.y2) == (x, y);
    doc.items.retain(|i| !old(i));
    b.native(1148, "-A2", (x - 36, y - 9));
    b.wire(("-A2", "y"), (PART, "x"));
    potential(b, "-U9", 0.1, (-24, 0), ("-A2", "x"));
}

/// Uma rampa de 10 V/s, feita por um integrador, à entrada de um derivador: a saída é K·10.
#[test]
fn derivador_numa_rampa() {
    for derivative in [1136, 1145] {
        let rails: &[_] = if derivative == 1136 { &SYMMETRIC } else { &[] };
        let mut b = rig(derivative, rails, &["x"]);
        ramp(&mut b, INPUTS[0]);
        set(&mut b, PART, "gain", 200.0);
        everywhere(&b, 500, |how, b| is(how, out(b), 0.2 * 10.0));
    }
}

/// FS358 e FS367.
#[test]
fn ganho_proporcional() {
    for mut b in both(1137, &["x"]) {
        for (gain, u) in [(0.0, 5.0), (1.0, -3.0), (2.5, 2.0), (1000.0, 0.01)] {
            set(&mut b, PART, "gain", gain);
            gives("ganho", &b, &[u], 100, gain * u);
        }
    }
}

/// FS359 e FS368: liga em +h, desliga em −h, e entre as duas fica como estava.
#[test]
fn elemento_com_histerese() {
    let [circuit, mut diagram] = both(1138, &["x"]);
    // Em circuito, a saída vai de um limite ao outro da alimentação.
    let mut cases = vec![(circuit, -13.5, 13.5)];
    for (low, high) in [(-1.0, 1.0), (0.0, 10.0), (-400.0, 400.0)] {
        set(&mut diagram, PART, "output_min", low);
        set(&mut diagram, PART, "output_max", high);
        cases.push((diagram.reopened("json"), low, high));
    }
    for (mut b, low, high) in cases {
        set(&mut b, PART, "hysteresis", 2.0);
        for tick in [10, 50, 100] {
            let mut b = b.reopened("qet");
            b.tick_ms = tick;
            let steps = [
                (0.0, low),
                (1.9, low),
                (2.0, high),
                (0.0, high),
                (-1.9, high),
                (-2.1, low),
                (0.0, low),
            ];
            for (u, expected) in steps {
                drive(&mut b, &[u]);
                b.run(2);
                is(&format!("{u} V a {tick} ms"), out(&b), expected);
            }
        }
        // Sem histerese muda ao passar por zero.
        set(&mut b, PART, "hysteresis", 0.0);
        gives("sem histerese", &b, &[0.01], 100, high);
        gives("sem histerese", &b, &[-0.01], 100, low);
    }
}

/// FS360 e FS369. A área por baixo da entrada, que fica quando a entrada volta a zero.
#[test]
fn integrador() {
    for mut b in both(1139, &["x"]) {
        for (gain, u) in [(1.0, 5.0), (100.0, 0.5), (1000.0, -0.05)] {
            set(&mut b, PART, "gain", gain);
            gives("área", &b, &[u], 100, gain * u * 0.1);
        }
        set(&mut b, PART, "gain", 10.0);
        for tick in [10, 50, 100] {
            let mut b = b.reopened("json");
            b.tick_ms = tick;
            for (u, expected) in [(2.0, 4.0), (0.0, 4.0), (-1.0, 2.0)] {
                drive(&mut b, &[u]);
                b.run_ms(200);
                is(&format!("{u} V a {tick} ms"), out(&b), expected);
            }
        }
    }
    // Encostado ao limite da alimentação não acumula: sai dele logo que a entrada troca de sinal.
    let [mut b, _] = both(1139, &["x"]);
    drive(&mut b, &[5.0]);
    b.run_ms(1000);
    is("no limite", out(&b), 13.5);
    drive(&mut b, &[-0.5]);
    b.run_ms(100);
    is("a sair", out(&b), 13.5 - 100.0 * 0.5 * 0.1);
}

/// FS361 e FS370: K·u·(1 − e^(−t/T)).
#[test]
fn atraso_de_primeira_ordem() {
    for mut b in both(1140, &["x"]) {
        for (seconds, gain) in [
            (0.001, 1.0),
            (0.01, 1.0),
            (0.1, 2.0),
            (1.0, 10.0),
            (0.1, 0.0),
        ] {
            set(&mut b, PART, "seconds", seconds);
            set(&mut b, PART, "gain", gain);
            let expected = gain * 1.2 * (1.0 - (-0.1f64 / seconds).exp());
            gives(&format!("{seconds} s"), &b, &[1.2], 100, expected);
        }
    }
}

/// A resposta de T²·y'' + 2·D·T·y' + y = u a um degrau de 1 V.
fn second_order(seconds: f64, damping: f64, t: f64) -> f64 {
    let s = t / seconds;
    if damping == 1.0 {
        return 1.0 - (-s).exp() * (1.0 + s);
    }
    if damping < 1.0 {
        let w = (1.0 - damping * damping).sqrt();
        let wave = (w * s).cos() + damping / w * (w * s).sin();
        return 1.0 - (-damping * s).exp() * wave;
    }
    let r = (damping * damping - 1.0).sqrt();
    // A raiz pequena pelo produto das duas, para não perder algarismos.
    let (fast, slow) = (damping + r, 1.0 / (damping + r));
    1.0 - (fast * (-slow * s).exp() - slow * (-fast * s).exp()) / (fast - slow)
}

/// FS362 e FS371: sem oscilação, no limite e a oscilar.
#[test]
fn atraso_de_segunda_ordem() {
    for mut b in both(1141, &["x"]) {
        let cases = [
            (1e-5, 1.0),
            (0.01, 1.0),
            (0.1, 1.0),
            (1.0, 1.0),
            (0.05, 0.2),
            (0.05, 1e-5),
            (0.02, 5.0),
            (0.01, 1000.0),
        ];
        for (seconds, damping) in cases {
            set(&mut b, PART, "seconds", seconds);
            set(&mut b, PART, "damping", damping);
            let expected = 3.0 * second_order(seconds, damping, 0.1);
            gives(
                &format!("{seconds} s, D {damping}"),
                &b,
                &[3.0],
                100,
                expected,
            );
        }
        set(&mut b, PART, "seconds", 0.05);
        set(&mut b, PART, "damping", 1.0);
        for gain in [0.0, 10.0] {
            set(&mut b, PART, "gain", gain);
            let expected = gain * second_order(0.05, 1.0, 0.1);
            gives(&format!("K {gain}"), &b, &[1.0], 100, expected);
        }
    }
}

/// FS363 e FS372: `w` menos `x`.
#[test]
fn amplificador_diferencial() {
    for b in both(1142, &["w", "x"]) {
        for (w, x) in [(5.0, 3.0), (1.0, 3.0), (-2.0, -7.0)] {
            gives("diferença", &b, &[w, x], 100, w - x);
        }
    }
}

/// FS364 e FS373.
#[test]
fn limitador() {
    for mut b in both(1143, &["x"]) {
        for (mode, volts) in [
            (
                "positive",
                [(-12.0, 0.0), (0.0, 5.0), (4.0, 7.0), (12.0, 10.0)],
            ),
            (
                "both",
                [(-12.0, -10.0), (0.0, 0.0), (4.0, 4.0), (12.0, 10.0)],
            ),
        ] {
            choose(&mut b, PART, "mode", mode);
            for (u, expected) in volts {
                gives(mode, &b, &[u], 100, expected);
            }
        }
        // De 2 a 6 V para 10 a 0 V: ao contrário, e parado fora da gama.
        for (key, value) in [("input_min", 2.0), ("input_max", 6.0)] {
            set(&mut b, PART, key, value);
        }
        for (key, value) in [("output_min", 10.0), ("output_max", 0.0)] {
            set(&mut b, PART, key, value);
        }
        for (u, expected) in [(0.0, 10.0), (2.0, 10.0), (3.0, 7.5), (6.0, 0.0), (9.0, 0.0)] {
            gives("escritos", &b, &[u], 100, expected);
        }
        // Uma gama de saída vazia é um valor só; uma de entrada vazia não dá nada.
        set(&mut b, PART, "output_min", 0.0);
        gives("saída fixa", &b, &[3.0], 100, 0.0);
        set(&mut b, PART, "output_min", 10.0);
        set(&mut b, PART, "input_max", 2.0);
        gives("entrada vazia", &b, &[3.0], 100, 0.0);
    }
    // Os extremos da ficha: só o diagrama chega a 400 V.
    let [_, mut b] = both(1143, &["x"]);
    for (key, value) in [("input_min", -400.0), ("input_max", 400.0)] {
        set(&mut b, PART, key, value);
    }
    for (key, value) in [("output_min", -400.0), ("output_max", 400.0)] {
        set(&mut b, PART, key, value);
    }
    gives("400 V", &b, &[400.0], 100, 400.0);
}

/// Todos os blocos em circuito têm a mesma alimentação: a saída vai até ao rendimento vezes o lado
/// mais baixo, e sem a tensão mínima não há saída.
#[test]
fn alimentacao_dos_blocos() {
    let inputs: [(i32, &[&str]); 9] = [
        (1135, &["x1", "x2", "x3"]),
        (1136, &["x"]),
        (1137, &["x"]),
        (1138, &["x"]),
        (1139, &["x"]),
        (1140, &["x"]),
        (1141, &["x"]),
        (1142, &["w", "x"]),
        (1143, &["x"]),
    ];
    for (tipo, inputs) in inputs {
        let mut b = rig(tipo, &SYMMETRIC, inputs);
        // O que leva cada um ao limite de cima passados 100 ms.
        match tipo {
            1136 => {
                set(&mut b, PART, "gain", 1000.0);
                set(&mut b, PART, "filter_ms", 100.0);
            }
            1137 | 1140 | 1141 => set(&mut b, PART, "gain", 10.0),
            1143 => {
                set(&mut b, PART, "output_max", 100.0);
            }
            _ => {}
        }
        let volts = &[30.0, 0.0, 0.0][..inputs.len()];
        for efficiency in [0.0, 0.5, 1.0] {
            set(&mut b, PART, "efficiency", efficiency);
            let what = format!("{tipo}, rendimento {efficiency}");
            gives(&what, &b, volts, 100, 15.0 * efficiency);
        }
        // O lado mais baixo é que manda.
        set(&mut b, "-P2", "volts", -6.0);
        gives(&format!("{tipo} a −6 V"), &b, volts, 100, 6.0);
        for (least, expected) in [(0.0, 6.0), (1.5, 6.0), (10.0, 0.0)] {
            set(&mut b, PART, "least_volts", least);
            let what = format!("{tipo}, mínimo de {least} V");
            gives(&what, &b, volts, 100, expected);
        }
        // Sem o lado de baixo ligado, vale o de cima.
        set(&mut b, PART, "least_volts", 1.5);
        b.pages[0].doc.items.retain(|i| i.tag != "-P2");
        gives(&format!("{tipo} só com A1"), &b, volts, 100, 15.0);
    }
}

/// FS495: liga em referência + ½ histerese, desliga em referência − ½, e atua os contactos com a TAG
/// dele.
#[test]
fn comparador() {
    let start = rig(1153, &CARD, &["x"]);
    for (reference, hysteresis, steps) in [
        (
            5.0,
            0.0,
            [(4.9, false), (5.0, true), (4.9, false), (6.0, true)],
        ),
        (
            5.0,
            2.0,
            [(5.9, false), (6.0, true), (4.1, true), (3.9, false)],
        ),
        (
            -300.0,
            0.0,
            [
                (-301.0, false),
                (-299.0, true),
                (0.0, true),
                (-301.0, false),
            ],
        ),
        (
            300.0,
            100.0,
            [(300.0, false), (350.0, true), (260.0, true), (249.0, false)],
        ),
    ] {
        let mut b = start.reopened("toml");
        set(&mut b, PART, "reference", reference);
        set(&mut b, PART, "hysteresis", hysteresis);
        for (format, tick) in super::ensaio::FORMATS.into_iter().zip([10, 50, 100]) {
            let mut b = b.reopened(format);
            b.tick_ms = tick;
            for (volts, on) in steps {
                drive(&mut b, &[volts]);
                b.run(2);
                let what = format!("{volts} V por {reference} V, {format} a {tick} ms");
                near(&what, out(&b), if on { 24.0 } else { 0.0 }, 0.05);
            }
        }
    }
    // A tensão mínima e a corrente da alimentação.
    let mut b = start;
    drive(&mut b, &[8.0]);
    for (least, on) in [
        (0.1, true),
        (13.0, true),
        (24.0, true),
        (25.0, false),
        (300.0, false),
    ] {
        set(&mut b, PART, "least_volts", least);
        everywhere(&b, 100, |how, b| {
            near(how, out(b), if on { 24.0 } else { 0.0 }, 0.05);
        });
    }
}

/// A TAG de um comparador comanda contactos, também noutra folha.
#[test]
fn comparador_comanda_os_contactos() {
    let other = ladder(
        &[
            part(3021, "-G9", "12", (72, 90), &[TOP, BOTTOM]),
            part(CONTACT, PART, "", (132, 60), &[TOP, 72]),
            part(RESISTOR, "-R9", "", (132, 90), &[72, BOTTOM]),
        ],
        &[(TOP, 72, 132), (BOTTOM, 72, 132)],
    );
    let pages = [rig(1153, &CARD, &["x"]), other.reopened("toml")];
    let two = Bench::of(pages.into_iter().flat_map(|b| b.pages).collect());
    let mut one = rig(1153, &CARD, &["x"]);
    join_at(&mut one, other, (0, 600));
    for mut b in [one, two] {
        for (volts, on) in [(4.0, false), (6.0, true), (4.0, false)] {
            drive(&mut b, &[volts]);
            b.run(3);
            let read = pole(&b, "-R9").volts.dc;
            near("contacto", read, if on { 12.0 } else { 0.0 }, 0.05);
        }
    }
}

/// FS496: a parte proporcional, a integral e a derivada da medida, com os limites e o desvio.
#[test]
fn controlador_pid() {
    let mut b = rig(1154, &CARD, &["w", "x"]);
    for (kp, w, x) in [
        (0.0, 5.0, 3.0),
        (1.0, 5.0, 3.0),
        (2.0, 1.0, 3.0),
        (1000.0, 1.0, 0.999),
    ] {
        set(&mut b, PART, "kp", kp);
        gives(&format!("Kp {kp}"), &b, &[w, x], 100, kp * (w - x));
    }
    set(&mut b, PART, "kp", 1.0);
    for ki in [0.0, 5.0, 1000.0] {
        set(&mut b, PART, "ki", ki);
        let error = if ki > 100.0 { 0.01 } else { 1.0 };
        gives(
            &format!("Ki {ki}"),
            &b,
            &[error, 0.0],
            100,
            error * (1.0 + ki * 0.1),
        );
    }
    set(&mut b, PART, "ki", 0.0);
    for offset in [-7.0, 7.0] {
        set(&mut b, PART, "offset", offset);
        gives("desvio", &b, &[2.0, 1.0], 100, 1.0 + offset);
    }
    set(&mut b, PART, "offset", 0.0);
    limits(&b);
    // Encostada ao limite, a integral não acumula.
    set(&mut b, PART, "ki", 10.0);
    for tick in [10, 50, 100] {
        let mut b = b.reopened("json");
        b.tick_ms = tick;
        drive(&mut b, &[10.0, 0.0]);
        b.run_ms(1000);
        is("no limite", out(&b), 10.0);
        drive(&mut b, &[-1.0, 0.0]);
        b.run_ms(100);
        assert!(out(&b) < 0.0, "saiu do limite: {}", out(&b));
    }
    least(&b.reopened("toml"));
}

/// As duas gamas de saída.
fn limits(b: &Bench) {
    let mut b = b.reopened("toml");
    for (mode, low) in [("both", -10.0), ("positive", 0.0)] {
        choose(&mut b, PART, "mode", mode);
        gives(mode, &b, &[30.0, 0.0], 100, 10.0);
        gives(mode, &b, &[-30.0, 0.0], 100, low);
    }
}

/// A tensão mínima de uma placa.
fn least(b: &Bench) {
    let mut b = b.reopened("toml");
    for (least, volts) in [
        (0.1, 10.0),
        (21.6, 10.0),
        (24.0, 10.0),
        (25.0, 0.0),
        (300.0, 0.0),
    ] {
        set(&mut b, PART, "least_volts", least);
        gives("mínimo", &b, &[30.0, 0.0], 100, volts);
    }
}

/// A placa com uma rampa de 10 V/s na medida, feita por um integrador.
fn ramped(tipo: i32) -> Bench {
    let mut b = rig(tipo, &CARD, &["w", "x"]);
    ramp(&mut b, INPUTS[1]);
    b
}

/// A derivada é a da medida: numa rampa de 10 V/s, −Kd·10.
#[test]
fn controlador_pid_numa_rampa() {
    let mut b = ramped(1154);
    set(&mut b, PART, "kp", 0.0);
    for kd in [0.0, 100.0, 1000.0] {
        set(&mut b, PART, "kd", kd);
        everywhere(&b, 500, |how, b| {
            is(&format!("Kd {kd}, {how}"), out(b), -kd / 1e3 * 10.0);
        });
    }
}

/// FS497: K·(K1·(w − x) − K2·v − K3·a) + desvio.
#[test]
fn controlador_de_estado() {
    let mut b = rig(1155, &CARD, &["w", "x"]);
    for (error, total) in [
        (0.0, 1.0),
        (1.0, 1.0),
        (10.0, 0.5),
        (0.5, 1000.0),
        (1.0, 0.0),
    ] {
        set(&mut b, PART, "k_error", error);
        set(&mut b, PART, "k_total", total);
        let difference = if total > 100.0 { 0.01 } else { 1.5 };
        gives(
            &format!("K1 {error}, K {total}"),
            &b,
            &[3.0 + difference, 3.0],
            100,
            total * error * difference,
        );
    }
    set(&mut b, PART, "k_total", 1.0);
    for offset in [-7.0, 7.0] {
        set(&mut b, PART, "offset", offset);
        gives("desvio", &b, &[2.0, 1.0], 100, 1.0 + offset);
    }
    set(&mut b, PART, "offset", 0.0);
    limits(&b);
    least(&b);
}

#[test]
fn controlador_de_estado_numa_rampa() {
    let mut b = ramped(1155);
    set(&mut b, PART, "k_error", 0.0);
    // Numa rampa a velocidade é constante e a aceleração é nenhuma.
    for (speed, acceleration) in [(0.0, 0.0), (100.0, 0.0), (100.0, 10.0), (0.0, 10.0)] {
        set(&mut b, PART, "k_speed", speed);
        set(&mut b, PART, "k_acceleration", acceleration);
        everywhere(&b, 500, |how, b| {
            let what = format!("K2 {speed}, K3 {acceleration}, {how}");
            is(&what, out(b), -speed / 1e3 * 10.0);
        });
    }
}

/// A derivada de um sensor. O êmbolo anda com a velocidade que a bomba lhe dá, e a tensão e a corrente
/// do transmissor sobem a direito: de passo para passo não há picos.
#[test]
fn derivada_da_posicao_de_um_cilindro() {
    const CYLINDER: &str = super::ensaio::PART;
    // A saída vai de 2 a 10 V, ou de 4 a 20 mA em 1 kΩ, num metro.
    for (output, span) in [("U", 8.0), ("I", 16.0)] {
        for tick in [10, 50, 100] {
            let ends = [("A", End::Pump(4.0, 60.0)), ("B", End::Tank)];
            let mut body = oil::rig("HCILA", &ends);
            set(&mut body, CYLINDER, STROKE, 1000.0);
            let mut b = sensor(1133, &[output], body);
            let (x, y) = b.port(&format!("-R{output}"), "R1");
            // Os blocos medem em relação ao zero da folha: a fonte tem de estar ligada a ele.
            let minus = b.port("-G1", "-");
            b.native(GROUND, "-M1", (minus.0, 660));
            b.native(1145, PART, (x + 60, y - 9));
            set(&mut b, PART, "gain", 1000.0);
            let to = b.port(PART, "x");
            lay_wire(&mut b, &[(x, y), to]);
            b.tick_ms = tick;
            b.run_ms(1000);
            let from = b.position(CYLINDER);
            b.run_ms(500);
            let speed = (b.position(CYLINDER) - from) / 0.5;
            let place = b.position(CYLINDER);
            assert!(speed > 0.02 && place < 0.9, "{speed} em {place}");
            let (sheet, id) = b.id_of(PART);
            let out = b.pages[sheet].doc.sim.electric.stored[&(id, 64)];
            let expected = span * speed;
            let what = format!("{output} a {tick} ms");
            near(&what, out, expected, 0.01 * expected);
        }
    }
}
