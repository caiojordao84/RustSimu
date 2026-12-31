//! Os sensores de medida: a pressão, a vazão e a posição que chegam à parte elétrica pela TAG, as
//! saídas em tensão, em corrente e de comutação, e o conversor de sinais (FS117, FS118, FS121 a
//! FS124, FS254, FS255, FS258 e FS428 a FS438).
//!
//! Cada saída tem uma carga, e a corrente que a fonte dá tem de ser a do repouso mais a das cargas.

use super::aparelhos::{choose, RESISTOR, SOURCE};
use super::circuito_oleo::{self as oil, Read};
use super::ensaio::{self, set, End, PART};
use super::passivos::{everywhere, pole};
use crate::comum::bancada::{near, Bench};
use rustsimu_core::model::SchematicItem;
use rustsimu_core::symbols::params::air::NOMINAL_FLOW;
use rustsimu_core::symbols::params::air::PISTON_POSITION;
use rustsimu_core::symbols::params::sensors as p;
use rustsimu_core::symbols::params::supply::PRESSURE;
use End::{Air, Empty};

/// A parte elétrica. A de ar ou de óleo chama-se `PART`: o traço não faz parte do nome.
pub(super) const UNIT: &str = "-1V1";
const LOAD: f64 = 1000.0;
const SUPPLY: f64 = 24.0;
/// A corrente de repouso inicial das fichas (A).
pub(super) const REST: f64 = 0.032;

/// Junta outra montagem a esta folha, afastada `(dx, dy)`.
pub(super) fn join_at(b: &mut Bench, other: Bench, (dx, dy): (i32, i32)) {
    let doc = b.doc(0);
    for mut item in other.pages.into_iter().flat_map(|page| page.doc.items) {
        item.id = doc.next_id();
        (item.x1, item.x2) = (item.x1 + dx, item.x2 + dx);
        (item.y1, item.y2) = (item.y1 + dy, item.y2 + dy);
        doc.items.push(item);
    }
}

/// O mesmo, por baixo dela.
pub(super) fn join(b: &mut Bench, other: Bench) {
    join_at(b, other, (0, 1200));
}

/// A linha do zero, por baixo de tudo (y), e o condutor que lhe leva o `−` (x).
const ZERO: i32 = 660;
const RETURN: i32 = 258;

/// Liga um borne à linha do zero.
fn ground(b: &mut Bench, tag: &str, pin: &str) {
    let (x, y) = b.port(tag, pin);
    lay_wire(b, &[(x, y), (x, ZERO), (RETURN, ZERO)]);
}

pub(super) fn lay_wire(b: &mut Bench, points: &[(i32, i32)]) {
    let doc = b.doc(0);
    for (a, b) in points.iter().zip(&points[1..]) {
        let id = doc.next_id();
        let wire = SchematicItem::new_wire(id, 4000, a.0, a.1, b.0, b.1);
        doc.items.push(wire);
    }
}

/// A parte elétrica com 24 V e uma resistência em cada saída.
pub(super) fn unit(tipo: i32, outputs: &[&str]) -> Bench {
    let mut b = Bench::new(1);
    b.native(tipo, UNIT, (300, 600));
    b.native(SOURCE, "-G1", (234, 612));
    choose(&mut b, "-G1", "volts", "24");
    let (plus, minus) = (b.port(UNIT, "+"), b.port(UNIT, "-"));
    let from = b.port("-G1", "+");
    lay_wire(&mut b, &[plus, (plus.0, 588), (from.0, 588), from]);
    lay_wire(
        &mut b,
        &[minus, (minus.0, 594), (RETURN, 594), (RETURN, ZERO)],
    );
    ground(&mut b, "-G1", "-");
    // A saída de cima vai para a carga mais à direita: os fios não se cruzam.
    for (k, out) in outputs.iter().rev().enumerate() {
        let tag = format!("-R{out}");
        b.native(RESISTOR, &tag, (336 + 27 * k as i32, 630));
        b.set_value(&tag, "1 kΩ");
        let (from, to) = (b.port(UNIT, out), b.port(&tag, "R1"));
        lay_wire(&mut b, &[from, (to.0, from.1), to]);
        ground(&mut b, &tag, "R2");
    }
    b
}

pub(super) fn sensor(tipo: i32, outputs: &[&str], body: Bench) -> Bench {
    let mut b = unit(tipo, outputs);
    join(&mut b, body);
    b
}

/// A corrente que a fonte dá (A).
fn drawn(b: &Bench) -> f64 {
    let (sheet, id) = b.id_of("-G1");
    let given = b.pages[sheet].doc.sim.electric.sources.get(&id);
    given.map_or(0.0, |r| r.amps.dc.abs())
}

/// As tensões nas cargas e a corrente da fonte, com `rest` em repouso.
#[track_caller]
fn gives_now(what: &str, b: &Bench, rest: f64, expected: &[(&str, f64)]) {
    let mut amps = rest;
    for &(out, volts) in expected {
        let read = pole(b, &format!("-R{out}")).volts.dc;
        near(
            &format!("{what}: {out}"),
            read,
            volts,
            volts.abs() * 0.005 + 0.002,
        );
        amps += volts.max(0.0) / LOAD;
    }
    near(
        &format!("{what}: fonte"),
        drawn(b),
        amps,
        amps * 0.005 + 1e-5,
    );
}

#[track_caller]
pub(super) fn gives(what: &str, b: &Bench, rest: f64, expected: &[(&str, f64)]) {
    for (format, tick) in ensaio::FORMATS.into_iter().zip([10, 50, 100]) {
        let mut b = b.reopened(format);
        b.tick_ms = tick;
        b.run_ms(1500);
        gives_now(&format!("{what} ({format}, {tick} ms)"), &b, rest, expected);
    }
}

fn q(on: bool) -> f64 {
    if on {
        SUPPLY
    } else {
        0.0
    }
}

/// Uma saída em tensão pela pressão (bar), em cada extremo da escala e fora dela.
fn analog_pressure(class: &str, tipo: i32, top: f64, body: impl Fn(f64) -> Bench) {
    let at = |bar: f64| sensor(tipo, &["U"], body(bar));
    for part in [0.0, 0.25, 0.6, 1.0, 1.5] {
        let b = at(top * part);
        gives(
            &format!("{class} {part}"),
            &b,
            REST,
            &[("U", 10.0 * part.min(1.0))],
        );
    }
    // De 2 a 10 V entre 20 e 80 % da escala, e ao contrário.
    let mut b = at(top * 0.5);
    set(&mut b, PART, p::LOWEST_PRESSURE, top * 0.02);
    set(&mut b, PART, p::HIGHEST_PRESSURE, top * 0.08);
    set(&mut b, PART, "lowest_volts", 2.0);
    gives(&format!("{class} 2 a 10 V"), &b, REST, &[("U", 6.0)]);
    set(&mut b, PART, "lowest_volts", 10.0);
    set(&mut b, PART, "highest_volts", 0.0);
    gives(&format!("{class} ao contrário"), &b, REST, &[("U", 5.0)]);
    // Os limites das tensões, e uma saída negativa, que não gasta da fonte.
    set(&mut b, PART, "lowest_volts", -100.0);
    set(&mut b, PART, "highest_volts", 100.0);
    set(&mut b, PART, p::HIGHEST_PRESSURE, top * 0.05);
    gives(&format!("{class} 100 V"), &b, REST, &[("U", 100.0)]);
    set(&mut b, PART, p::LOWEST_PRESSURE, top * 0.06);
    set(&mut b, PART, p::HIGHEST_PRESSURE, top * 0.08);
    gives(&format!("{class} -100 V"), &b, REST, &[("U", -100.0)]);
    supply_limits(&at(top * 0.5), REST, &[("U", 5.0)]);
}

/// A tensão mínima e a corrente de repouso, em cada extremo.
fn supply_limits(b: &Bench, rest: f64, expected: &[(&str, f64)]) {
    let mut b = b.reopened("toml");
    let nothing: Vec<_> = expected.iter().map(|(out, _)| (*out, 0.0)).collect();
    for (least, works) in [(1.0, true), (24.0, true), (25.0, false), (300.0, false)] {
        set(&mut b, PART, "least_volts", least);
        let seen = if works { expected } else { &nothing[..] };
        gives(&format!("mínimo de {least} V"), &b, rest, seen);
    }
    set(&mut b, PART, "least_volts", 13.0);
    for milliamps in [1.0, 10000.0] {
        set(&mut b, PART, p::REST_MILLIAMPS, milliamps);
        gives("repouso", &b, milliamps / 1000.0, expected);
    }
}

/// FS117, FS118 e FS429. Um bar são 0,1 MPa: a escala inicial vai até 10 bar.
#[test]
fn sensor_analogico_de_pressao() {
    for class in ["PSAN", "PSANI"] {
        analog_pressure(class, 1125, 10.0, |bar| {
            ensaio::rig(class, &[("1", Air(bar * 100.0))])
        });
    }
}

/// FS254 e FS430. A escala inicial vai até 100 bar.
#[test]
fn sensor_analogico_de_pressao_de_oleo() {
    analog_pressure("HSAN", 1126, 100.0, |bar| {
        let end = if bar == 0.0 {
            oil::End::Tank
        } else {
            oil::End::Pump(5.0, bar)
        };
        oil::rig("HSAN", &[("1", end)])
    });
}

/// FS121 e FS432. A conta da vazão é a dos outros medidores de ar: o nominal passa de 7 para 6 bar
/// absolutos, e para a sala passa 1 / 0,6054 vezes mais.
#[test]
fn medidor_analogico_de_vazao() {
    for (from, to, sign) in [("1", "2", 1.0), ("2", "1", -1.0)] {
        let mut b = ensaio::rig("PVAZA", &[(from, Air(600.0)), (to, Empty)]);
        set(&mut b, PART, NOMINAL_FLOW, 300.0);
        let mut b = sensor(1128, &["U"], b);
        let flow = 300.0 / 0.6054;
        gives(from, &b, REST, &[("U", flow / 100.0)]);
        // Considerando o sentido, ao contrário fica no fundo da escala.
        choose(&mut b, PART, "flow_direction", "signed");
        gives(from, &b, REST, &[("U", (sign * flow / 100.0).max(0.0))]);
        set(&mut b, PART, "lowest_flow", -1000.0);
        gives("com sinal", &b, REST, &[("U", 5.0 + sign * flow / 200.0)]);
    }
}

/// FS258 e FS433. A bomba dá o que dá: 4 l/min em 10 são 4 V.
#[test]
fn medidor_analogico_de_vazao_de_oleo() {
    for (from, to, sign) in [("1", "2", 1.0), ("2", "1", -1.0)] {
        let ends = [(from, oil::End::Pump(4.0, 60.0)), (to, oil::End::Tank)];
        let mut b = sensor(1129, &["U"], oil::rig("HVAZA", &ends));
        gives(from, &b, REST, &[("U", 4.0)]);
        choose(&mut b, PART, "flow_direction", "signed");
        set(&mut b, PART, "lowest_flow", -10.0);
        gives("com sinal", &b, REST, &[("U", 5.0 + sign * 2.0)]);
    }
    // A resistência hidráulica: 0,5 bar·min²/l² com 4 l/min são 8 bar.
    let ends = [("1", oil::End::Pump(4.0, 60.0)), ("2", oil::End::Tank)];
    let mut b = oil::rig("HVAZA", &ends);
    for (resistance, bar) in [(1e-6, 0.0), (0.001, 0.016), (0.5, 8.0)] {
        set(&mut b, PART, "hydraulic_resistance", resistance);
        oil::settles(
            "perda",
            &b,
            2000,
            &[(Read::Bar("1"), bar), (Read::Out("2"), 4.0)],
        );
    }
}

/// Os limites de uma saída de comutação, na ordem em que a pressão (bar) passa, com o que se espera.
struct Case {
    keys: &'static [(&'static str, f64)],
    window: bool,
    steps: &'static [(f64, bool)],
}

/// Por um limite: liga a 3 bar e desliga abaixo de 3 menos a histerese. Entre dois: ligada de 3 a 10
/// bar, e só sai com a histerese a mais.
const CASES: [Case; 5] = [
    Case {
        keys: &[],
        window: false,
        steps: &[(2.9, false), (3.0, true), (15.0, true), (2.9, false)],
    },
    Case {
        keys: &[("hysteresis_of_", 0.1)],
        window: false,
        steps: &[
            (2.5, false),
            (3.0, true),
            (2.1, true),
            (1.9, false),
            (2.9, false),
        ],
    },
    Case {
        keys: &[],
        window: true,
        steps: &[
            (2.9, false),
            (3.0, true),
            (10.0, true),
            (10.1, false),
            (9.9, true),
        ],
    },
    Case {
        keys: &[("hysteresis_of_", 0.1)],
        window: true,
        steps: &[
            (2.5, false),
            (9.0, true),
            (10.9, true),
            (11.1, false),
            (10.9, false),
        ],
    },
    // Os dois limites trocados dão a mesma janela.
    Case {
        keys: &[("limit_1_of_", 1.0), ("limit_2_of_", 0.3)],
        window: true,
        steps: &[(2.9, false), (5.0, true), (10.1, false)],
    },
];

/// Prova a saída `k` (a contar de 1) de um sensor de pressão, normalmente aberta e fechada. `scale`
/// diz quantas vezes maiores são as pressões da ficha.
fn switched(b: &Bench, k: usize, out: &str, scale: f64, press: &dyn Fn(&mut Bench, f64)) {
    let key = |prefix: &str| -> &'static str { format!("{prefix}{k}").leak() };
    for closed in [false, true] {
        for (n, case) in CASES.iter().enumerate() {
            let mut b = b.reopened("toml");
            choose(
                &mut b,
                PART,
                key("output_"),
                if closed { "nc" } else { "no" },
            );
            let how = if case.window { "window" } else { "threshold" };
            choose(&mut b, PART, key("switching_"), how);
            set(&mut b, PART, key("limit_1_of_"), 0.3 * scale);
            set(&mut b, PART, key("limit_2_of_"), scale);
            for (prefix, value) in case.keys {
                set(&mut b, PART, key(prefix), value * scale);
            }
            for (format, tick) in ensaio::FORMATS.into_iter().zip([10, 50, 100]) {
                let mut b = b.reopened(format);
                b.tick_ms = tick;
                for &(bar, on) in case.steps {
                    press(&mut b, bar * scale);
                    b.run_ms(1000);
                    let read = pole(&b, &format!("-R{out}")).volts.dc;
                    let what = format!("{out} caso {n} {closed} {bar} bar ({format}, {tick} ms)");
                    near(&what, read, q(on != closed), 0.05);
                }
            }
        }
    }
}

/// FS122 e FS434. Cada via tem a saída dela.
#[test]
fn sensor_de_pressao_com_duas_saidas() {
    let build = |one: f64, two: f64| {
        let ends = [("1", Air(one * 100.0)), ("2", Air(two * 100.0))];
        sensor(1130, &["Q1", "Q2"], ensaio::rig("PSWD", &ends))
    };
    for (one, two) in [(1.0, 1.0), (5.0, 1.0), (1.0, 5.0), (5.0, 5.0)] {
        let expected = [("Q1", q(one > 3.0)), ("Q2", q(two > 3.0))];
        gives(&format!("{one} {two}"), &build(one, two), REST, &expected);
    }
    let b = build(1.0, 1.0);
    for (k, out) in [(1, "Q1"), (2, "Q2")] {
        let source = ensaio::end_of(&k.to_string());
        switched(&b, k, out, 1.0, &|b, bar| {
            set(b, &source, PRESSURE, bar / 10.0)
        });
    }
    supply_limits(&build(5.0, 5.0), REST, &[("Q1", 24.0), ("Q2", 24.0)]);
}

/// FS123 e FS435.
#[test]
fn sensor_de_pressao_com_visor() {
    let build = |bar: f64| {
        let body = ensaio::rig("PSWA", &[("1", Air(bar * 100.0))]);
        sensor(1131, &["U", "Q"], body)
    };
    for bar in [0.0_f64, 2.0, 6.0, 12.0] {
        let expected = [("U", bar.min(10.0)), ("Q", q(bar >= 3.0))];
        gives(&format!("{bar} bar"), &build(bar), REST, &expected);
    }
    let source = ensaio::end_of("1");
    switched(&build(1.0), 1, "Q", 1.0, &|b, bar| {
        set(b, &source, PRESSURE, bar / 10.0)
    });
    supply_limits(&build(6.0), REST, &[("U", 6.0), ("Q", 24.0)]);
}

/// FS255 e FS431. Os limites iniciais são 30 e 40 bar, e a escala vai até 100.
#[test]
fn pressostato_eletronico_de_oleo() {
    let build = |bar: f64| {
        let body = oil::rig("HPRESE", &[("1", oil::End::Pump(5.0, bar))]);
        sensor(1127, &["U", "Q1", "Q2"], body)
    };
    for bar in [20.0, 60.0] {
        let on = q(bar >= 30.0);
        let expected = [("U", bar / 10.0), ("Q1", on), ("Q2", on)];
        gives(&format!("{bar} bar"), &build(bar), REST, &expected);
    }
    // A pressão da bomba baixa com uma bomba nova: a pressão presa não tem por onde sair.
    let mut b = build(35.0);
    set(&mut b, PART, p::FIRST[1], 4.0);
    gives(
        "limites",
        &b,
        REST,
        &[("U", 3.5), ("Q1", 24.0), ("Q2", 0.0)],
    );
    choose(&mut b, PART, p::OUTPUT[0], p::CLOSED);
    choose(&mut b, PART, p::SWITCHING[1], p::WINDOW);
    set(&mut b, PART, p::FIRST[1], 3.4);
    set(&mut b, PART, p::SECOND[1], 3.6);
    gives("janela", &b, REST, &[("U", 3.5), ("Q1", 0.0), ("Q2", 24.0)]);
    supply_limits(
        &build(60.0),
        REST,
        &[("U", 6.0), ("Q1", 24.0), ("Q2", 24.0)],
    );
}

/// FS124 e FS436. A vazão liga a primeira saída e o volume a segunda.
#[test]
fn sensor_de_vazao_e_de_volume() {
    let build = |from: &str, to: &str| {
        let mut b = ensaio::rig("PVAZS", &[(from, Air(600.0)), (to, Empty)]);
        set(&mut b, PART, NOMINAL_FLOW, 30.0);
        sensor(1132, &["U", "Q1", "Q2"], b)
    };
    let flow = 30.0 / 0.6054;
    let b = build("1", "2");
    let (u, on) = (flow / 10.0, 24.0);
    gives("vazão", &b, REST, &[("U", u), ("Q1", on), ("Q2", on)]);
    // Ao contrário a vazão é negativa.
    let back = [("U", 0.0), ("Q1", 0.0), ("Q2", 0.0)];
    gives("ao contrário", &build("2", "1"), REST, &back);
    let mut b = build("2", "1");
    set(&mut b, PART, p::FIRST[0], -60.0);
    set(&mut b, PART, "lowest_flow", -100.0);
    let half = 10.0 * (100.0 - flow) / 200.0;
    gives(
        "limite negativo",
        &b,
        REST,
        &[("U", half), ("Q1", on), ("Q2", 0.0)],
    );
    let mut b = build("1", "2");
    set(&mut b, PART, p::FIRST[0], 50.0);
    // Pelo volume: 1 litro passa em 60 / 49,55 s, e a janela acaba aos 2 litros.
    choose(&mut b, PART, p::BY_VOLUME[1], "1");
    choose(&mut b, PART, p::SWITCHING[1], p::WINDOW);
    set(&mut b, PART, p::FIRST_VOLUME[1], 1.0);
    set(&mut b, PART, p::SECOND_VOLUME[1], 2.0);
    let second = 60.0 / flow;
    for (after, inside) in [(0.8, false), (1.5, true), (2.4, false)] {
        everywhere(&b, (after * second * 1000.0) as u64, |how, b| {
            let expected = [("U", u), ("Q1", 0.0), ("Q2", q(inside))];
            gives_now(&format!("{after} l ({how})"), b, REST, &expected);
        });
    }
    // Com 1 litro de histerese, a janela só acaba aos 3.
    set(&mut b, PART, p::VOLUME_HYSTERESIS[1], 1.0);
    everywhere(&b, (2.5 * second * 1000.0) as u64, |how, b| {
        gives_now(how, b, REST, &[("U", u), ("Q1", 0.0), ("Q2", on)]);
    });
    supply_limits(&build("1", "2"), REST, &[("U", u), ("Q1", on), ("Q2", on)]);
}

/// Um cilindro parado a `mm` de um curso de 100.
pub(super) fn cylinder(mm: f64) -> Bench {
    let mut b = Bench::new(1);
    ensaio::fluid(&mut b, "PAL2", PART, (300, 300));
    set(&mut b, PART, "stroke", 100.0);
    set(&mut b, PART, PISTON_POSITION, mm);
    b
}

/// FS428. O consumo é o da resistência: 100 Ω a 24 V são 0,24 A.
#[test]
fn encoder_de_deslocamento() {
    for mm in [0.0, 25.0, 50.0, 100.0] {
        let b = sensor(1124, &["U"], cylinder(mm));
        gives(&format!("{mm} mm"), &b, 0.24, &[("U", mm / 10.0)]);
    }
    let mut b = sensor(1124, &["U"], cylinder(25.0));
    set(&mut b, UNIT, "lowest_volts", -10.0);
    gives("-10 a 10 V", &b, 0.24, &[("U", -5.0)]);
    set(&mut b, UNIT, "lowest_volts", 10.0);
    set(&mut b, UNIT, "highest_volts", -10.0);
    gives("10 a -10 V", &b, 0.24, &[("U", 5.0)]);
    for ohms in [1.0, 1e4] {
        set(&mut b, UNIT, "supply_ohms", ohms);
        gives("resistência", &b, SUPPLY / ohms, &[("U", 5.0)]);
    }
    for (least, works) in [(0.1, true), (24.0, true), (25.0, false), (300.0, false)] {
        set(&mut b, UNIT, "least_volts", least);
        let volts = if works { 5.0 } else { 0.0 };
        gives("mínimo", &b, SUPPLY / 1e4, &[("U", volts)]);
    }
}

/// FS437. A meio do curso são 6 V e 12 mA.
#[test]
fn transmissor_de_posicao() {
    let build = |mm: f64| sensor(1133, &["U", "I"], cylinder(mm));
    let at = |what: &str, b: &Bench, rest: f64, volts: f64, amps: f64| {
        gives(what, b, rest, &[("U", volts), ("I", amps * LOAD)]);
    };
    for mm in [0.0, 50.0, 100.0] {
        let part = mm / 100.0;
        at(
            &format!("{mm} mm"),
            &build(mm),
            REST,
            2.0 + 8.0 * part,
            0.004 + 0.016 * part,
        );
    }
    // A carga não pode pedir mais do que a alimentação: 1 kΩ a 24 V deixa 24 mA.
    let mut b = build(100.0);
    set(&mut b, UNIT, p::HIGHEST_AMPS, 10000.0);
    at("no limite", &b, REST, 10.0, 0.024);
    // Uma corrente negativa entra pela saída: com a carga no mais, 20 mA são 20 V nela. Contra o
    // zero não passa nada.
    set(&mut b, UNIT, p::HIGHEST_AMPS, -20.0);
    at("negativa", &b, REST, 10.0, 0.0);
    let mut b = sensor(1133, &["U"], cylinder(100.0));
    b.native(RESISTOR, "-RP", (360, 600));
    b.set_value("-RP", "1 kΩ");
    let (out, plus) = (b.port(UNIT, "I"), b.port(UNIT, "+"));
    let (one, two) = (b.port("-RP", "R1"), b.port("-RP", "R2"));
    lay_wire(&mut b, &[plus, (plus.0, 582), (one.0, 582), one]);
    lay_wire(&mut b, &[out, (318, out.1), (318, 621), (two.0, 621), two]);
    set(&mut b, UNIT, p::HIGHEST_AMPS, -20.0);
    b.run_ms(500);
    near("do mais", pole(&b, "-RP").volts.dc, 20.0, 0.1);
    near("fonte", drawn(&b), REST + 0.010 + 0.020, 1e-4);
    for (least, works) in [(1.0, true), (24.0, true), (25.0, false), (300.0, false)] {
        let mut b = build(50.0);
        set(&mut b, UNIT, "least_volts", least);
        let (volts, amps) = if works { (6.0, 0.012) } else { (0.0, 0.0) };
        at("mínimo", &b, REST, volts, amps);
    }
    let mut b = build(50.0);
    for milliamps in [1.0, 10000.0] {
        set(&mut b, UNIT, p::REST_MILLIAMPS, milliamps);
        at("repouso", &b, milliamps / 1000.0, 6.0, 0.012);
    }
}

/// FS438: o conversor com a entrada numa segunda fonte.
pub(super) fn converter(volts: f64, series: Option<&str>) -> Bench {
    let mut b = unit(1134, &["Q1", "Q2"]);
    let top = if series.is_some() { 639 } else { 627 };
    b.native(SOURCE, "-G2", (279, top));
    set(&mut b, "-G2", "volts", volts);
    ground(&mut b, "-G2", "-");
    let (input, from) = (b.port(UNIT, "IN"), b.port("-G2", "+"));
    let Some(ohms) = series else {
        lay_wire(&mut b, &[input, (from.0, input.1), from]);
        return b;
    };
    b.native(RESISTOR, "-R9", (279, 615));
    b.set_value("-R9", ohms);
    let (one, two) = (b.port("-R9", "R1"), b.port("-R9", "R2"));
    lay_wire(&mut b, &[input, (one.0, input.1), one]);
    lay_wire(&mut b, &[two, from]);
    b
}

/// FS438. Os limites iniciais são 1 e 8 V.
#[test]
fn conversor_de_sinais() {
    let input = |b: &mut Bench, volts: f64| set(b, "-G2", "volts", volts);
    for volts in [0.9, 1.0, 5.0, 20.0] {
        let on = q(volts >= 1.0);
        gives(
            &format!("{volts} V"),
            &converter(volts, None),
            REST,
            &[("Q1", on), ("Q2", on)],
        );
    }
    // A primeira por um limite com histerese, a segunda numa janela e normalmente fechada.
    let mut b = converter(0.0, None);
    set(&mut b, UNIT, p::FIRST[0], 5.0);
    set(&mut b, UNIT, p::HYSTERESIS[0], 2.0);
    choose(&mut b, UNIT, p::SWITCHING[1], p::WINDOW);
    choose(&mut b, UNIT, p::OUTPUT[1], p::CLOSED);
    set(&mut b, UNIT, p::HYSTERESIS[1], 0.5);
    for (format, tick) in ensaio::FORMATS.into_iter().zip([10, 50, 100]) {
        let mut b = b.reopened(format);
        b.tick_ms = tick;
        for (volts, first, second) in [
            (0.8, false, true),
            (4.9, false, false),
            (5.0, true, false),
            (8.4, true, false),
            (8.6, true, true),
            (8.4, true, true),
            (3.1, true, false),
            (2.9, false, false),
            (0.6, false, false),
            (0.4, false, true),
            (-100.0, false, true),
        ] {
            input(&mut b, volts);
            b.run_ms(200);
            let expected = [("Q1", q(first)), ("Q2", q(second))];
            gives_now(
                &format!("{volts} V ({format}, {tick} ms)"),
                &b,
                REST,
                &expected,
            );
        }
    }
    // O tempo de comutação, e um sinal que não dura o bastante.
    for tick in [10, 50, 100] {
        let mut b = converter(0.0, None);
        b.tick_ms = tick;
        set(&mut b, UNIT, p::SWITCH_TIME, 0.5);
        b.run_ms(200);
        let on = |b: &Bench| pole(b, "-RQ1").volts.dc > 12.0;
        input(&mut b, 5.0);
        b.run_ms(400);
        assert!(!on(&b), "{tick} ms");
        b.run_ms(100);
        assert!(on(&b), "{tick} ms");
        input(&mut b, 0.0);
        b.run_ms(400);
        input(&mut b, 5.0);
        b.run_ms(100);
        input(&mut b, 0.0);
        b.run_ms(400);
        assert!(on(&b), "a contagem recomeça");
        b.run_ms(100);
        assert!(!on(&b), "{tick} ms");
    }
    let mut b = converter(5.0, None);
    for (least, works) in [(1.0, true), (24.0, true), (25.0, false), (300.0, false)] {
        set(&mut b, UNIT, "least_volts", least);
        gives("mínimo", &b, REST, &[("Q1", q(works)), ("Q2", q(works))]);
    }
    set(&mut b, UNIT, "least_volts", 15.0);
    for milliamps in [1.0, 10000.0] {
        set(&mut b, UNIT, p::REST_MILLIAMPS, milliamps);
        gives(
            "repouso",
            &b,
            milliamps / 1000.0,
            &[("Q1", 24.0), ("Q2", 24.0)],
        );
    }
    // A entrada tem 1 MΩ: com outro em série vê metade, 5 dos 10 V.
    for (limit, on) in [(4.95, true), (5.05, false)] {
        let mut b = converter(10.0, Some("1 MΩ"));
        set(&mut b, UNIT, p::FIRST[0], limit);
        gives("metade", &b, REST, &[("Q1", q(on)), ("Q2", 24.0)]);
    }
}
