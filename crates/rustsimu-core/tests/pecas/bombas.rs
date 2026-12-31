//! A prova das unidades e das bombas de óleo (FS125 a FS129, FS131 e FS132).
//!
//! O que cada uma dá, e a que pressão, vem da conta de `circuito_oleo.rs`, com a rotação, a
//! cilindrada e as fugas da ficha.

use crate::circuito_oleo::{
    attach, balance, needs_its_motor, opening, pumped, reads, rig, root, settles, through, value,
    with, Bar, Drawn, End, Out, Read, Setting,
};
use crate::comum::bancada::{near, Bench};
use crate::ensaio::{fluid, pipe, regulate, set, PART};
use rustsimu_core::editing::properties::Change;
use rustsimu_core::symbols::params::actuators as act;
use rustsimu_core::symbols::params::air::{NOMINAL_FLOW, STROKE, VOLUME};
use rustsimu_core::symbols::params::flow::{CRACKING_PRESSURE, PRESSURE_BAND};
use rustsimu_core::symbols::params::oil_supply as p;
use rustsimu_core::symbols::params::supply::{MAX_FLOW, PRECHARGE, PRESSURE};
use rustsimu_core::symbols::pneu::alimentacao_oleo::estado_da_bomba_a_ar;
use std::f64::consts::TAU;
use End::{Hose, Pump, Shut, Tank};

/// FS125. A bomba da unidade dá sempre o mesmo, e o que a carga não leva volta pela limitadora.
#[test]
fn unidade_hidraulica() {
    let expected = |changes: &[Setting], load: f64| {
        let v = |key, sheet| value(changes, key, sheet);
        let lpm = v(p::ROTATION, 1450.0) * v(act::DISPLACEMENT, 1.6) / 1000.0;
        let (opens, band) = (
            v(CRACKING_PRESSURE, 6.0) * 10.0,
            v(PRESSURE_BAND, 1.0) * 10.0,
        );
        let relief =
            move |bar: f64| opening(bar - opens, band) * through(bar, 0.0, v(p::RESISTANCE, 0.1));
        let [bar] = balance(|[bar], _| {
            lpm - v(act::LEAKAGE, 0.002) * bar - relief(*bar) - through(*bar, 0.0, load)
        });
        (bar, through(bar, 0.0, load), relief(bar) > 0.0)
    };
    let cases: &[(&[Setting], f64)] = &[
        // Com pouca carga, e com carga a mais.
        (&[], 1.0),
        (&[], 1000.0),
        (&[(CRACKING_PRESSURE, 0.0)], 1000.0),
        (&[(CRACKING_PRESSURE, 40.0)], 1000.0),
        (&[(PRESSURE_BAND, 0.01)], 1000.0),
        (&[(PRESSURE_BAND, 10.0)], 1000.0),
        (&[(p::RESISTANCE, 1e-6)], 1000.0),
        (&[(p::RESISTANCE, 1000.0)], 1000.0),
        (&[(p::ROTATION, 0.0)], 1.0),
        (&[(p::ROTATION, 5000.0)], 0.5),
        (&[(act::DISPLACEMENT, 0.1)], 1000.0),
        (&[(act::DISPLACEMENT, 5000.0)], 1e-6),
        (&[(act::LEAKAGE, 0.0)], 1.0),
        (&[(act::LEAKAGE, 10.0)], 1.0),
    ];
    for &(changes, load) in cases {
        let mut b = rig("HUNID", &[("P", Hose(load)), ("T", Tank)]);
        with(&mut b, changes);
        let (bar, lpm, relieves) = expected(changes, load);
        let state = if relieves { 2.0 } else { 1.0 };
        let what = format!("unidade {changes:?}, carga {load}");
        settles(
            &what,
            &b,
            2000,
            &[(Bar("P"), bar), (Out("P"), lpm), (Drawn, state)],
        );
    }
    needs_its_motor("HUNID", &[("P", Hose(1.0))], Out("P"));
    // O que volta da carga entra por T sem fazer pressão, e a unidade continua a dar o mesmo.
    let mut b = rig("HUNID", &[("P", Hose(1.0))]);
    attach(&mut b, "T", "8Z1", Pump(3.0, 60.0), 5);
    b.run_ms(1000);
    near("retorno", b.lpm_at("8Z1", "P"), -3.0, 0.03);
    let (bar, lpm, _) = expected(&[], 1.0);
    reads(
        "retorno",
        &b,
        &[(Bar("T"), 0.0), (Bar("P"), bar), (Out("P"), lpm)],
    );
}

/// Uma bomba que dá `lpm` até `max` bar, com fuga, contra uma mangueira.
pub(super) fn simple(lpm: f64, max: f64, leak: f64, load: f64) -> [f64; 2] {
    let [bar] = balance(|[bar], _| pumped(lpm, *bar, max) - leak * bar - through(*bar, 0.0, load));
    [bar, through(bar, 0.0, load)]
}

/// FS126. O caudal do ajuste, até à pressão máxima, sem rotação nem cilindrada.
#[test]
fn unidade_simples() {
    let cases: &[(&[Setting], f64)] = &[
        (&[], 1.0),
        (&[], 1000.0),
        (&[(p::PUMP_FLOW, 0.0)], 1.0),
        (&[(p::PUMP_FLOW, 500.0)], 1e-4),
        (&[(p::MAX_PRESSURE, 40.0)], 1000.0),
        (&[(act::LEAKAGE, 10.0)], 1.0),
    ];
    for &(changes, load) in cases {
        let v = |key, sheet| value(changes, key, sheet);
        let mut b = rig("HUNIS", &[("P", Hose(load))]);
        with(&mut b, changes);
        let [bar, lpm] = simple(
            v(p::PUMP_FLOW, 2.0),
            v(p::MAX_PRESSURE, 6.0) * 10.0,
            v(act::LEAKAGE, 0.0),
            load,
        );
        let what = format!("unidade simples {changes:?}, carga {load}");
        settles(
            &what,
            &b,
            2000,
            &[(Bar("P"), bar), (Out("P"), lpm), (Drawn, 1.0)],
        );
    }
    let mut b = rig("HUNIS", &[("P", Hose(1.0))]);
    set(&mut b, PART, p::MAX_PRESSURE, 0.0);
    settles("sem pressão", &b, 1000, &[(Bar("P"), 0.0)]);
    needs_its_motor("HUNIS", &[("P", Hose(1.0))], Out("P"));
}

/// O que é igual nas duas bombas de um sentido. `least` é a menor pressão máxima da ficha.
fn one_way_pump(class: &str, least: f64) {
    let base: &[(&[Setting], f64)] = &[
        (&[], 1.0),
        (&[], 1000.0),
        (&[(p::ROTATION, 0.0)], 1.0),
        (&[(p::ROTATION, 5000.0)], 0.5),
        (&[(act::DISPLACEMENT, 0.1)], 100.0),
        (&[(act::DISPLACEMENT, 10_000.0), (p::ROTATION, 100.0)], 1e-5),
        (&[(p::MAX_PRESSURE, 40.0)], 1000.0),
        (&[(act::LEAKAGE, 0.05)], 1.0),
        (&[(act::LEAKAGE, 10.0)], 1.0),
    ];
    for &(changes, load) in base {
        let mut b = rig(class, &[("P", Hose(load)), ("S", Tank)]);
        with(&mut b, changes);
        let v = |key, sheet| value(changes, key, sheet);
        let lpm = v(p::ROTATION, 1320.0) * v(act::DISPLACEMENT, 1.6) / 1000.0;
        let max = v(p::MAX_PRESSURE, 6.0) * 10.0;
        let [bar, out] = simple(lpm, max, v(act::LEAKAGE, 0.0), load);
        let what = format!("{class} {changes:?}, carga {load}");
        settles(
            &what,
            &b,
            2000,
            &[(Bar("P"), bar), (Out("P"), out), (Drawn, 1.0)],
        );
    }
    let mut b = rig(class, &[("P", Hose(1000.0)), ("S", Tank)]);
    set(&mut b, PART, p::MAX_PRESSURE, least);
    let [bar, _] = simple(2.112, least * 10.0, 0.0, 1000.0);
    settles("a menor pressão", &b, 1000, &[(Bar("P"), bar)]);
    // Sem reservatório não há que bombear, e sem saída avisa.
    let mut b = rig(class, &[("P", Hose(1.0)), ("S", Shut)]);
    b.run_ms(2000);
    // O tubo vazio ainda larga um resto.
    near("sem óleo", -b.lpm_at(PART, "P"), 0.0, 0.1);
    let mut b = rig(class, &[("P", Shut), ("S", Tank)]);
    b.run_ms(2000);
    let id = b.id_of(PART).1;
    assert!(b.pages[0].doc.sim.get(id).fault, "{class} sem saída");
    needs_its_motor(class, &[("P", Hose(1.0)), ("S", Tank)], Out("P"));
}

/// FS127.
#[test]
fn bomba_de_vazao_constante() {
    one_way_pump("HBOMB", 0.1);
}

/// FS128. Como a outra, com a parte da cilindrada no ajuste ou no cursor.
#[test]
fn bomba_de_vazao_variavel() {
    one_way_pump("HBOMV", 0.01);
    for part in [0.0, 50.0, 100.0] {
        let lpm = 1320.0 * 1.6 / 1000.0 * part / 100.0;
        let expected = [(Bar("P"), lpm * lpm), (Out("P"), lpm)];
        let mut b = rig("HBOMV", &[("P", Hose(1.0)), ("S", Tank)]);
        set(&mut b, PART, p::FLOW_RATIO, part);
        settles(&format!("{part} %"), &b, 1500, &expected);
        let mut b = rig("HBOMV", &[("P", Hose(1.0)), ("S", Tank)]);
        b.run_ms(1000);
        regulate(&mut b, part);
        b.run_ms(1500);
        reads(&format!("cursor a {part} %"), &b, &expected);
    }
}

/// FS129. Como bomba manda para A, ou para B a rodar ao contrário, e perde pelas duas vias para L.
/// Como motor, o óleo que entra por B fá-lo rodar contra o atrito e o binário de fora.
#[test]
fn bomba_motor() {
    let cases: &[(&[Setting], f64)] = &[
        (&[], 0.5),
        (&[], 1000.0),
        (&[(p::ROTATION, 0.0)], 1.0),
        (&[(p::ROTATION, 5000.0)], 0.01),
        (&[(p::ROTATION, -5000.0)], 0.01),
        (&[(p::ROTATION, -1450.0)], 0.5),
        (&[(p::FLOW_RATIO, 0.0)], 1.0),
        (&[(p::FLOW_RATIO, 50.0)], 1.0),
        (&[(p::MAX_PRESSURE, 1.0)], 1000.0),
        (&[(p::MAX_PRESSURE, 400.0)], 1000.0),
        (&[(act::DISPLACEMENT, 0.001)], 1.0),
        (&[(act::DISPLACEMENT, 5.0)], 1e-6),
        (&[(act::LEAKAGE, 0.0)], 0.5),
        (&[(act::LEAKAGE, 10.0)], 0.5),
    ];
    for &(changes, load) in cases {
        let v = |key, sheet| value(changes, key, sheet);
        let rpm = v(p::ROTATION, 1450.0);
        let lpm = (rpm * v(act::DISPLACEMENT, 0.008) * v(p::FLOW_RATIO, 100.0) / 100.0).abs();
        let (out, back) = if rpm < 0.0 { ("B", "A") } else { ("A", "B") };
        let mut b = rig("HBMOT", &[(out, Hose(load)), (back, Tank), ("L", Tank)]);
        with(&mut b, changes);
        let max = v(p::MAX_PRESSURE, 160.0);
        let [bar, flow] = simple(lpm, max, v(act::LEAKAGE, 0.01), load);
        let drawn = if rpm == 0.0 {
            0.0
        } else if rpm > 0.0 {
            1.0
        } else {
            2.0
        };
        let what = format!("bomba-motor {changes:?}, carga {load}");
        let expected = [
            (Bar(out), bar),
            (Out(out), flow),
            (Out("L"), v(act::LEAKAGE, 0.01) * bar),
            (Drawn, drawn),
        ];
        settles(&what, &b, 2000, &expected);
    }
    let mut b = rig("HBMOT", &[("A", Hose(0.5)), ("B", Tank), ("L", Tank)]);
    b.run_ms(1000);
    regulate(&mut b, 25.0);
    b.run_ms(1500);
    let [bar, _] = simple(2.9, 160.0, 0.01, 0.5);
    reads("cursor a 25 %", &b, &[(Bar("A"), bar)]);
    needs_its_motor("HBMOT", &[("A", Hose(0.5)), ("B", Tank)], Out("A"));
    as_a_motor();
}

fn as_a_motor() {
    let cases: &[&[Setting]] = &[
        &[],
        &[(act::FRICTION, 0.001)],
        &[(act::FRICTION, 100.0)],
        &[(act::EXTERNAL_TORQUE, -5.0)],
        &[(act::EXTERNAL_TORQUE, 5.0)],
        &[(act::EXTERNAL_TORQUE, -1000.0), (act::DISPLACEMENT, 5.0)],
        &[(act::EXTERNAL_TORQUE, 1000.0), (act::DISPLACEMENT, 5.0)],
        &[(act::DISPLACEMENT, 0.001)],
        &[(act::DISPLACEMENT, 5.0)],
        &[(p::FLOW_RATIO, 50.0)],
        &[(act::LEAKAGE, 0.0)],
        &[(act::LEAKAGE, 10.0)],
    ];
    for &changes in cases {
        let v = |key, sheet| value(changes, key, sheet);
        // Litros por volta, e o binário de um bar com essa cilindrada (N·m).
        let litres = v(act::DISPLACEMENT, 0.008) * v(p::FLOW_RATIO, 100.0) / 100.0;
        let per_bar = 100.0 * litres / TAU;
        let (friction, outside) = (v(act::FRICTION, 0.0108), v(act::EXTERNAL_TORQUE, 0.0));
        let leak = v(act::LEAKAGE, 0.01);
        // As pressões que uma velocidade pede em cada via, e o binário que com elas sobra.
        let bars = |rpm: f64| {
            let lpm = rpm * litres;
            let a = root([-1.0, 1e6], |a| lpm - leak * a - through(a, 0.0, 0.1));
            let b = root([-1.0, 1e6], |b| pumped(12.0, b, 200.0) - leak * b - lpm);
            [a, b]
        };
        let turns = root([-1e6, 1e6], |rpm| {
            let [a, b] = bars(rpm);
            (b - a) * per_bar - outside - friction * rpm * TAU / 60.0
        });
        let bars = bars(turns);
        let mut b = rig(
            "HBMOT",
            &[("A", Hose(0.1)), ("B", Pump(12.0, 200.0)), ("L", Tank)],
        );
        b.change(PART, Change::Param(p::MODE, p::AS_MOTOR.into()));
        with(&mut b, changes);
        let what = format!("como motor {changes:?}");
        // Puxado de fora, bebe do reservatório mais do que a bomba dá: aí só conta o sentido.
        let expected: &[(Read, f64)] = match bars[1] > 0.0 {
            true => &[(Bar("B"), bars[1]), (Out("A"), through(bars[0], 0.0, 0.1))],
            false => &[],
        };
        settles(&what, &b, 3000, expected);
        b.run_ms(3000);
        let shown = b.stroke(PART);
        assert_eq!(
            shown,
            if turns.abs() < 1.0 { 0 } else { 1 },
            "{what}: {turns} rpm"
        );
    }
    // A inércia: o tempo até dois terços da velocidade, com a pressão presa por outra saída.
    for (inertia, tick) in [(0.0001, 10), (0.01, 10), (10.0, 100)] {
        let mut b = rig(
            "HBMOT",
            &[("A", Tank), ("B", Pump(400.0, 200.0)), ("L", Tank)],
        );
        attach(&mut b, "B", "8Z1", Hose(1e-4), 5);
        b.change(PART, Change::Param(p::MODE, p::AS_MOTOR.into()));
        // O atrito que dá um segundo a um kg·m².
        let friction = 1.0;
        with(
            &mut b,
            &[(act::INERTIA, inertia), (act::FRICTION, friction)],
        );
        b.tick_ms = tick;
        b.run_ms(60_000.min((inertia * 10_000.0) as u64 + 500));
        let end = -b.lpm_at(PART, "A");
        let mut again = b.reopened("toml");
        again.run_ms((inertia * 1000.0) as u64);
        let part = -again.lpm_at(PART, "A") / end;
        let expected = if inertia < 0.001 { 1.0 } else { 0.632 };
        // Nos primeiros milésimos o óleo ainda está a ganhar pressão.
        if inertia >= 1.0 || inertia < 0.001 {
            let margin = if inertia < 0.001 { 1.0 } else { 0.02 };
            near(&format!("inércia {inertia}"), part, expected, margin);
        }
    }
}

/// O que a bomba de palhetas dá a esta pressão, com a mola entre o ajuste e a faixa.
fn vane(changes: &[Setting], load: f64) -> [f64; 3] {
    let v = |key, sheet| value(changes, key, sheet);
    let (set, band) = (v(p::SET_PRESSURE, 6.0) * 10.0, v(PRESSURE_BAND, 0.5) * 10.0);
    let part = |bar: f64| opening(set - bar, band);
    let lpm = v(p::PUMP_FLOW, 10.0);
    let leak = v(act::LEAKAGE, 0.01);
    let [bar] = balance(|[bar], _| lpm * part(*bar) - leak * bar - through(*bar, 0.0, load));
    [bar, through(bar, 0.0, load), part(bar)]
}

/// FS131. Encolhe a cilindrada para segurar a pressão do ajuste.
#[test]
fn bomba_de_palhetas() {
    let cases: &[(&[Setting], f64)] = &[
        (&[], 0.1),
        (&[], 2.0),
        (&[(p::PUMP_FLOW, 0.1)], 100.0),
        (&[(p::PUMP_FLOW, 500.0)], 1e-4),
        (&[(p::SET_PRESSURE, 0.5)], 2.0),
        (&[(p::SET_PRESSURE, 40.0)], 10.0),
        (&[(PRESSURE_BAND, 0.01)], 2.0),
        (&[(PRESSURE_BAND, 10.0)], 2.0),
        (&[(act::LEAKAGE, 0.0)], 2.0),
        (&[(act::LEAKAGE, 10.0)], 2.0),
    ];
    for &(changes, load) in cases {
        let mut b = rig("HBPAL", &[("P", Hose(load)), ("S", Tank), ("L", Tank)]);
        with(&mut b, changes);
        let [bar, lpm, part] = vane(changes, load);
        let what = format!("palhetas {changes:?}, carga {load}");
        let leak = value(changes, act::LEAKAGE, 0.01) * bar;
        let drawn = if part < 0.98 { 1.0 } else { 0.0 };
        let expected = [
            (Bar("P"), bar),
            (Out("P"), lpm),
            (Out("L"), leak),
            (Drawn, drawn),
        ];
        settles(&what, &b, 3000, &expected);
    }
    needs_its_motor("HBPAL", &[("P", Hose(0.1)), ("S", Tank)], Out("P"));
    lag();
}

/// Solta-se uma das duas mangueiras: o caudal desce para o novo com a constante de tempo.
fn lag() {
    let ([a, z], load) = ([0.05, 0.8], |r: [f64; 2]| {
        let g: f64 = r.iter().map(|r| 1.0 / r.sqrt()).sum();
        1.0 / (g * g)
    });
    for (time, tick) in [(0.05, 10), (1.0, 10), (10.0, 100)] {
        let mut b = rig("HBPAL", &[("P", Hose(a)), ("S", Tank)]);
        attach(&mut b, "P", "8Z1", Hose(z), 5);
        // Com a faixa toda, a pressão mal mexe na bomba, e o atraso vê-se inteiro.
        with(
            &mut b,
            &[(p::TIME, time), (PRESSURE_BAND, 6.0), (act::LEAKAGE, 0.0)],
        );
        b.tick_ms = 100;
        b.run_ms((time * 12_000.0) as u64 + 1000);
        b.tick_ms = tick;
        b.switch(&crate::circuito_oleo::end_of("P"), true);
        b.run_ms((time * 1000.0) as u64);
        // A conta à parte, em passos de um décimo de milésimo do tempo.
        let bar_of = |part: f64, r: f64| (10.0 * part).powi(2) * r;
        let [start, _, _] = vane(&[(PRESSURE_BAND, 6.0), (act::LEAKAGE, 0.0)], load([a, z]));
        let after = |seconds: f64| {
            let mut part = opening(60.0 - start, 60.0);
            for _ in 0..10_000 {
                part += (opening(60.0 - bar_of(part, z), 60.0) - part) * seconds / time * 1e-4;
            }
            bar_of(part, z)
        };
        // Um passo de atraso, que é o que a mangueira demora a soltar-se.
        let late = after(time - tick as f64 / 1000.0) - after(time);
        let what = format!("ao fim de {time} s");
        near(&what, read_bar(&b), after(time), late.abs() * 1.2 + 0.2);
    }
}

fn read_bar(b: &Bench) -> f64 {
    crate::circuito_oleo::read(b, Bar("P"))
}

/// A bomba a ar com a fonte e uma válvula que se carrega à mão, e a saída num acumulador vazio.
fn air_pump(bar: f64, changes: &[Setting], gas_mpa: f64) -> Bench {
    let mut b = rig("HBPNE", &[("S", Tank)]);
    fluid(&mut b, "PPE1", "0Z1", (30, 480));
    set(&mut b, "0Z1", PRESSURE, bar / 10.0);
    set(&mut b, "0Z1", MAX_FLOW, 5000.0);
    fluid(&mut b, "PVWM9", "0S1", (90, 420));
    set(&mut b, "0S1", NOMINAL_FLOW, 5000.0);
    pipe(&mut b, ("0Z1", "1"), ("0S1", "1"), 450);
    pipe(&mut b, ("0S1", "2"), (PART, "1"), 270);
    fluid(&mut b, "HACUG", "0Z3", (420, 201));
    set(&mut b, "0Z3", VOLUME, 100.0);
    set(&mut b, "0Z3", PRECHARGE, gas_mpa);
    pipe(&mut b, (PART, "P"), ("0Z3", "1"), 240);
    with(&mut b, changes);
    b
}

/// FS132. Cada curso manda uma cilindrada, com a pressão do ar multiplicada; a mola fá-la voltar e
/// aspirar, e o disco rebenta acima da pressão dele.
#[test]
fn bomba_a_ar() {
    let cases: &[(&[Setting], f64)] = &[
        (&[], 0.5),
        (&[(act::DISPLACEMENT, 0.01)], 0.01),
        (&[(act::DISPLACEMENT, 10_000.0)], 10_000.0),
        (&[(p::STROKE_PART, 0.1)], 0.0005),
        (&[(p::STROKE_PART, 50.0)], 0.25),
        (&[(STROKE, 1.0)], 0.5),
        (&[(STROKE, 1000.0)], 0.5),
    ];
    for &(changes, cm3) in cases {
        let b = air_pump(6.0, changes, 0.0);
        // O ar de uma cilindrada tão grande demora a passar na válvula.
        // E a mola leva um pistão de um metro a menos de 30 cm/s.
        let metre = changes == [(STROKE, 1000.0)];
        let ms = if cm3 > 100.0 {
            20_000
        } else if metre {
            6000
        } else {
            1500
        };
        for format in ["toml", "json", "qet"] {
            let mut b = b.reopened(format);
            let mut before = 0.0;
            for stroke in 1..=3 {
                b.switch("0S1", true);
                b.run_ms(ms);
                let now = b.oil_in("0Z3");
                let what = format!("curso {stroke} {changes:?} ({format})");
                near(&what, now - before, cm3, cm3 * 0.02 + 1e-5);
                near(
                    "avançada",
                    b.stroke(PART) as f64,
                    estado_da_bomba_a_ar(1.0, false) as f64,
                    1.0,
                );
                // O ar de uma tão grande leva minutos a sair.
                if cm3 > 100.0 {
                    break;
                }
                b.switch("0S1", false);
                b.run_ms(ms);
                near("recolhida", b.stroke(PART) as f64, 0.0, 1.0);
                near(
                    "a retenção segura o óleo",
                    b.oil_in("0Z3"),
                    now,
                    cm3 * 0.01 + 1e-5,
                );
                before = now;
            }
        }
    }
    stalls_and_bursts();
}

/// Sem saída, para onde o óleo empurra tanto como o ar; a mola tira-lhe 0,2 a 0,3 bar.
fn stalls_and_bursts() {
    let blocked = |bar: f64, changes: &[Setting]| {
        let mut b = air_pump(bar, changes, 0.0);
        // Com esta pré-carga no gás, o acumulador é um tubo sem saída.
        set(&mut b, "0Z3", PRECHARGE, 40.0);
        set(&mut b, "0Z3", VOLUME, 0.01);
        b
    };
    for (bar, changes, expected) in [
        (5.0, &[][..], 28.0 * 4.8),
        (3.0, &[][..], 28.0 * 2.8),
        (6.0, &[(p::RATIO, 0.1)][..], 0.1 * 5.75),
        (
            6.0,
            &[
                (p::RATIO, 1000.0),
                (p::BURST_PRESSURE, 1000.0),
                // Acima de 400 bar o acumulador já cede: o curso tem de o encher.
                (act::DISPLACEMENT, 20.0),
            ][..],
            0.0,
        ),
    ] {
        let mut b = blocked(bar, changes);
        b.switch("0S1", true);
        b.run_ms(3000);
        let measured = read_bar(&b);
        if expected == 0.0 {
            // Passaria dos mil bar: rebenta.
            assert!(b.pages[0].doc.sim.get(b.id_of(PART).1).fault);
        } else {
            near(
                &format!("{bar} bar {changes:?}"),
                measured,
                expected,
                expected * 0.02 + 0.1,
            );
        }
    }
    for (limit, bursts) in [(0.1, true), (130.0, true), (160.0, false), (1000.0, false)] {
        let b = blocked(5.0, &[(p::BURST_PRESSURE, limit)]);
        for format in ["toml", "json", "qet"] {
            let mut b = b.reopened(format);
            b.switch("0S1", true);
            b.run_ms(2000);
            let broken = b.pages[0].doc.sim.get(b.id_of(PART).1).fault;
            assert_eq!(broken, bursts, "disco de {limit} bar ({format})");
            // Rebentado, o óleo volta à sucção e já não faz pressão.
            b.switch("0S1", false);
            b.run_ms(1000);
            let before = read_bar(&b);
            b.switch("0S1", true);
            b.run_ms(2000);
            if bursts {
                near("já não sobe", read_bar(&b), before, 1.0);
            }
        }
    }
}
