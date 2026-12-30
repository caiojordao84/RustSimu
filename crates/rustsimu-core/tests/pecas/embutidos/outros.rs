//! O que é próprio da garra, da ventosa, do rotativo e do motor.

use std::f64::consts::{PI, TAU};

use super::circuito::*;
use super::contas::{Drive, Side, PER_BAR};
use super::curso::{crosses, limit_switches};
use crate::atuadores::contas::MIDDLE;
use crate::comum::bancada::{near, Bench};
use crate::ensaio::{set, FORMATS, PART};
use crate::movimento::in_a_row;
use rustsimu_core::editing::properties::Change;
use rustsimu_core::sim::commands::readings;
use rustsimu_core::symbols::params::actuators as p;
use rustsimu_core::symbols::params::air::NOMINAL_FLOW;
use rustsimu_core::symbols::params::native::{
    ADVANCE_OPENING, HELD_WIDTH, JAW_OPENING, RETRACT_OPENING,
};
use rustsimu_core::symbols::params::supply::PRESSURE;
use rustsimu_core::symbols::params::vacuum as v;
use rustsimu_core::text::i18n::AppLanguage;

type Sizes<'a> = &'a [(&'static str, f64)];

fn reading(b: &Bench) -> String {
    let all = readings(AppLanguage::PtPt, &b.pages[0].doc, 100);
    let found = all.into_iter().find(|r| r.tag == PART);
    found.expect("leitura da peça").value
}

/// Com Y1 ligado durante uns segundos.
fn on(mut b: Bench) -> Bench {
    drive(&mut b, Y1);
    b.tick_ms = 50;
    b.run_ms(4000);
    b
}

/// A peça entre os mordentes para-os, e a força é a pressão vezes a área do êmbolo.
pub fn grips() {
    for (opening, held, closed) in [
        (60.0, 0.0, 1.0),
        (60.0, 20.0, 0.667),
        (60.0, 45.0, 0.25),
        (500.0, 100.0, 0.8),
        (1.0, 0.5, 0.5),
        // Mais larga do que a abertura: os mordentes já lhe tocam.
        (60.0, 500.0, 0.0),
    ] {
        let sizes = [(JAW_OPENING, opening), (HELD_WIDTH, held)];
        for format in FORMATS {
            let b = on(rig(10506, "5/2M", &sizes).reopened(format));
            near(&format!("{sizes:?}"), position(&b), closed, 0.002);
        }
    }
    // 600 kPa num êmbolo de 32 mm são 482,5 N; num de 100, 4712.
    for (bore, kpa, newtons) in [(32.0, 600.0, 483), (100.0, 600.0, 4712), (32.0, 300.0, 241)] {
        let mut b = rig(10506, "5/2M", &[(HELD_WIDTH, 15.0), (p::BORE, bore)]);
        set(&mut b, SOURCE, PRESSURE, kpa / 1000.0);
        let mut b = on(b);
        assert_eq!(reading(&b), format!("75 % · aperta com {newtons} N"));
        drive(&mut b, NONE);
        rest(&mut b);
        assert_eq!(reading(&b), "0 %");
    }
    assert_eq!(reading(&on(rig(10506, "5/2M", &[]))), "100 %", "sem peça");
    // No centro, o ar preso continua a apertar; solto, a peça cai.
    for (valve, text) in [("5/3C", "75 % · aperta com 48"), ("5/3E", "75 %")] {
        let mut b = on(rig(10506, valve, &[(HELD_WIDTH, 15.0)]));
        drive(&mut b, NONE);
        b.run_ms(4000);
        let shown = reading(&b);
        assert!(shown.starts_with(text), "{valve}: {shown}");
        assert_eq!(shown.contains("aperta"), valve == "5/3C", "{shown}");
    }
}

/// O vácuo, o que gasta e a pressão de trabalho.
pub fn generator() {
    let c = 40.0 * PER_BAR;
    for (sizes, kpa) in [
        (&[][..], -85.0),
        (&[(v::MAX_VACUUM, 0.0)], 0.0),
        (&[(v::MAX_VACUUM, -0.999)], -99.9),
        (&[(v::WORKING_PRESSURE, 0.1)], -85.0),
        (&[(v::SUCTION_RATE, 0.1)], -85.0),
        (&[(v::SUCTION_RATE, 1000.0)], -85.0),
    ] {
        for format in FORMATS {
            let b = on(rig(10507, "3/2", sizes).reopened(format));
            near(&format!("{sizes:?}"), suction(&b), kpa, 1.0);
        }
    }
    for rate in [1.0, 11.6, 1000.0] {
        // O consumo é a 6 bar, e o que falta de pressão perde-se na válvula.
        let expected = in_a_row(&[c, rate / 7.0], 7.0, 1.0);
        let b = on(rig(10507, "3/2", &[(v::AIR_CONSUMPTION, rate)]));
        let what = format!("consumo de {rate}");
        near(&what, b.lpm_at(PART, "1"), expected, expected * 0.04 + 0.05);
    }
    // A metade da pressão de trabalho, metade do vácuo.
    for (working, kpa) in [(5.0, 250.0), (20.0, 600.0)] {
        let mut b = rig(
            10507,
            "3/2",
            &[(v::WORKING_PRESSURE, working), (NOMINAL_FLOW, 5000.0)],
        );
        set(&mut b, SOURCE, PRESSURE, kpa / 1000.0);
        let expected = -85.0 * kpa / 100.0 / working;
        near("com menos pressão", suction(&on(b)), expected, 1.0);
    }
    // Uma válvula que deixa passar menos do que o ejetor gasta tira-lhe o vácuo.
    let b = on(rig(10507, "3/2", &[(NOMINAL_FLOW, 1.0)]));
    assert!(suction(&b) > -20.0, "sem caudal: {}", suction(&b));
}

/// Segura a peça se a depressão vezes a área chegar para o peso: 26,70 N com 20 mm.
pub fn cup() {
    let cases: [(Sizes, bool); 9] = [
        (&[], true),
        (&[(v::LOAD, 0.001)], true),
        (&[(v::LOAD, 2.65)], true),
        (&[(v::LOAD, 2.80)], false),
        (&[(v::LOAD, 1000.0)], false),
        (&[(v::LOAD, 26.5), (v::SAFETY_FACTOR, 0.1)], true),
        (&[(v::SAFETY_FACTOR, 100.0)], false),
        (&[(v::DIAMETER, 1.0), (v::LOAD, 0.0080)], false),
        (&[(v::DIAMETER, 1000.0), (v::LOAD, 1000.0)], true),
    ];
    for (sizes, holds) in cases {
        let b = on(rig(10507, "3/2", sizes));
        assert_eq!(b.active(PART), holds, "{sizes:?}");
    }
    // A fuga: a depressão que iguala o que entra ao que o gerador aspira, a descer a direito dos
    // 6 l/min até aos 85 kPa.
    for leak in [1.0, 1000.0] {
        let b = on(rig(10507, "3/2", &[(v::LEAKAGE, leak)]));
        let expected = if leak > 100.0 { 0.0 } else { -70.83 };
        near(&format!("fuga de {leak}"), suction(&b), expected, 1.0);
    }
    let mut b = on(rig(10507, "3/2", &[]));
    assert_eq!(reading(&b), "-85 kPa · 27 N de 1 N");
    drive(&mut b, NONE);
    b.run_ms(4000);
    assert_eq!(reading(&b), "0 kPa · 0 N de 1 N");
    assert!(!b.active(PART), "larga");
    // Afastada da peça não faz vácuo que se veja.
    let mut b = rig(10507, "3/2", &[]);
    b.change(PART, Change::Param(v::AWAY, "1".into()));
    let b = on(b);
    assert!(suction(&b) > -2.0 && !b.active(PART), "afastada");
}

pub fn cup_everywhere() {
    let mut read = Vec::new();
    for format in FORMATS {
        for tick in [10, 50, 100] {
            let mut b = rig(10507, "3/2", &[(v::SUCTION_RATE, 0.1)]).reopened(format);
            b.tick_ms = tick;
            drive(&mut b, Y1);
            b.run_ms(200);
            read.push(suction(&b));
        }
    }
    assert!((-80.0..-5.0).contains(&read[0]), "{}", read[0]);
    for kpa in &read {
        near("ventosa reaberta", *kpa, read[0], 1.5);
    }
}

/// O que há no rotativo, pelo que enche e pelo que trava por radiano.
fn rotary_seconds(sizes: Sizes, back: bool, part: [f64; 2]) -> f64 {
    let get = |key: &str, first: f64| {
        let found = sizes.iter().find(|(k, _)| *k == key);
        found.map_or(first, |(_, v)| *v)
    };
    let flow = get(NOMINAL_FLOW, 40.0);
    let area = get(p::DISPLACEMENT, 0.1) / 1000.0 / TAU;
    let side = |out: f64| Side {
        area,
        valve: flow,
        fills: 4.0 * flow,
        empties: flow * out / 100.0,
    };
    let [advance, retract] = [get(ADVANCE_OPENING, 50.0), get(RETRACT_OPENING, 50.0)];
    let out = if back { retract } else { advance };
    let torque = get(p::EXTERNAL_TORQUE, 0.0);
    let drive = Drive {
        fed: Some(side(100.0)),
        vented: Some(side(out)),
        begins: [1.0, 7.0],
        supply: 7.0,
        push: &|_| if back { torque } else { -torque },
        brake: [get(p::FRICTION, 0.1), 0.0],
        mass: get(p::INERTIA, 0.0001),
        stroke: get(p::MAX_ANGLE, 180.0) * PI / 180.0,
    };
    drive.seconds(part)
}

pub fn swings() {
    for sizes in [
        &[][..],
        &[(ADVANCE_OPENING, 20.0), (RETRACT_OPENING, 80.0)],
        &[(NOMINAL_FLOW, 200.0)],
        &[(p::FRICTION, 0.01)],
        &[(p::FRICTION, 100.0), (p::MAX_ANGLE, 5.0)],
        &[(p::DISPLACEMENT, 0.05)],
        &[(p::DISPLACEMENT, 10.0), (p::MAX_ANGLE, 20.0)],
        &[(p::EXTERNAL_TORQUE, 3.0)],
        &[(p::EXTERNAL_TORQUE, -3.0)],
        &[(p::INERTIA, 0.1)],
        &[(p::MAX_ANGLE, 360.0)],
    ] {
        for back in [false, true] {
            let mut b = rig(10508, "5/2B", sizes);
            if back {
                b = on(b);
            }
            rest(&mut b);
            drive(&mut b, if back { Y2 } else { Y1 });
            let expected = rotary_seconds(sizes, back, MIDDLE);
            let measured = crosses(10508, &mut b, back, MIDDLE);
            let what = format!("rotativo {back} {sizes:?}");
            near(&what, measured, expected, expected * 0.03 + 0.012);
        }
    }
    // Um binário maior do que o do ar não o deixa andar, ou leva-o sozinho.
    for (torque, to) in [(1000.0, 0.0), (-1000.0, 1.0)] {
        let sizes = [(p::EXTERNAL_TORQUE, torque), (p::START_ANGLE, 90.0)];
        near(
            "1000 N·m",
            position(&on(rig(10508, "5/2B", &sizes))),
            to,
            0.0,
        );
    }
    // Onde começa, e o que se lê.
    for (start, max, at, text) in [
        (0.0, 180.0, 0.0, "Ângulo: 0°"),
        (90.0, 360.0, 0.25, "Ângulo: 90°"),
        (360.0, 180.0, 1.0, "Ângulo: 180°"),
        (0.0, 1.0, 0.0, "Ângulo: 0°"),
    ] {
        let sizes = [(p::START_ANGLE, start), (p::MAX_ANGLE, max)];
        for format in FORMATS {
            let mut b = rig(10508, "5/2B", &sizes);
            set(&mut b, SOURCE, PRESSURE, 0.0);
            let mut b = b.reopened(format);
            b.run_ms(500);
            near("ângulo inicial", position(&b), at, 0.0);
            assert_eq!(reading(&b), text);
        }
    }
    // A fuga interna, com ele parado no fim: válvula, retenção, fuga, regulador e válvula.
    let c = 40.0 * PER_BAR;
    for rate in [1.0, 1000.0] {
        let mut b = rig(10508, "5/2B", &[]);
        b.change(PART, Change::Fault(p::INTERNAL_LEAK, true));
        set(&mut b, PART, p::INTERNAL_LEAK_RATE, rate);
        let expected = in_a_row(&[c, 4.0 * c, rate, 0.5 * c, c], 7.0, 1.0);
        near(
            "fuga",
            on(b).lpm_at(PART, "1"),
            expected,
            expected * 0.03 + 0.05,
        );
    }
}

pub fn rotary_limits() {
    let mut b = limit_switches(10508, "5/2B");
    let lamps = |b: &Bench| ["9H1", "9H2", "9H3", "8H1"].map(|t| b.active(t));
    b.run_ms(100);
    assert_eq!(lamps(&b), [true, false, false, false]);
    drive(&mut b, Y1);
    b.run_ms(3000);
    assert_eq!(lamps(&b), [false, false, true, true]);
}

pub fn rotary_everywhere() {
    let sizes = [
        (p::FRICTION, 2.0),
        (p::MAX_ANGLE, 270.0),
        (ADVANCE_OPENING, 30.0),
    ];
    same(10508, "5/2B", &sizes, 700, position, 0.003);
}

/// A mesma leitura em cada formato e a cada passo.
fn same(tipo: i32, valve: &str, sizes: Sizes, ms: u64, read: fn(&Bench) -> f64, margin: f64) {
    let mut all = Vec::new();
    for format in FORMATS {
        for tick in [10, 50, 100] {
            let mut b = rig(tipo, valve, sizes).reopened(format);
            rest(&mut b);
            b.tick_ms = tick;
            drive(&mut b, Y1);
            b.run_ms(ms);
            all.push(read(&b));
        }
    }
    assert!(all[0] > 0.02, "{tipo}: {}", all[0]);
    for x in &all {
        near(&format!("{tipo} reaberto"), *x, all[0], margin);
    }
}

/// A rotação a que o binário do ar iguala o atrito e a carga, com o que passa de cada lado.
fn steady(sizes: Sizes, side: usize) -> f64 {
    let get = |key: &str, first: f64| {
        let found = sizes.iter().find(|(k, _)| *k == key);
        found.map_or(first, |(_, v)| *v)
    };
    let c = get(NOMINAL_FLOW, 40.0) * PER_BAR;
    let out = [ADVANCE_OPENING, RETRACT_OPENING].map(|k| get(k, 50.0) / 100.0)[side];
    let (litres, friction) = (get(p::DISPLACEMENT, 0.1), get(p::FRICTION, 0.5));
    let load = get(p::EXTERNAL_TORQUE, 0.0) * if side == 0 { 1.0 } else { -1.0 };
    let (mut slow, mut fast) = (0.0, 5000.0);
    for _ in 0..40 {
        let rpm: f64 = (slow + fast) / 2.0;
        let swept = rpm * litres;
        // A pressão com que o que entra enche o que se varre (l/min).
        let (mut fed, mut top) = (0.0, 7.0);
        for _ in 0..40 {
            let p = (fed + top) / 2.0;
            if in_a_row(&[c, 4.0 * c], 7.0, p) > swept * p {
                fed = p;
            } else {
                top = p;
            }
        }
        // O mesmo ar sai pelo outro lado, e quanto maior a pressão, mais sai.
        let (mut low, mut high) = (1.0, 200.0);
        for _ in 0..40 {
            let p = (low + high) / 2.0;
            if in_a_row(&[out * c, c], p, 1.0) < swept * fed {
                low = p;
            } else {
                high = p;
            }
        }
        let torque = (fed - low) * 100.0 * litres / TAU - load;
        if torque > friction * rpm * TAU / 60.0 {
            slow = rpm;
        } else {
            fast = rpm;
        }
    }
    slow
}

pub fn turns() {
    for sizes in [
        &[][..],
        &[(ADVANCE_OPENING, 100.0), (RETRACT_OPENING, 20.0)],
        &[(ADVANCE_OPENING, 1.0), (RETRACT_OPENING, 100.0)],
        &[(NOMINAL_FLOW, 5.0)],
        &[(NOMINAL_FLOW, 1000.0)],
        &[(p::FRICTION, 0.05)],
        &[(p::FRICTION, 100.0)],
        &[(p::DISPLACEMENT, 0.02)],
        &[(p::DISPLACEMENT, 5.0)],
        &[(p::EXTERNAL_TORQUE, 3.0)],
        &[(p::EXTERNAL_TORQUE, -3.0)],
    ] {
        for (side, sign) in [1.0, -1.0].into_iter().enumerate() {
            let expected = sign * steady(sizes, side);
            for format in FORMATS {
                let mut b = rig(10509, "5/3C", sizes).reopened(format);
                drive(&mut b, [Y1, Y2][side]);
                b.tick_ms = 50;
                b.run_ms(6000);
                let what = format!("motor {side} {sizes:?}");
                near(&what, rpm(&b), expected, expected.abs() * 0.03 + 0.05);
            }
        }
    }
    // Com 10 kg·m² o binário todo, 9,55 N·m, dá-lhe 0,955 rad/s ao fim de um segundo.
    for (inertia, expected) in [(10.0, 9.1), (0.0001, steady(&[], 0))] {
        let mut b = rig(10509, "5/3C", &[(p::INERTIA, inertia)]);
        b.tick_ms = 10;
        b.run_ms(100);
        drive(&mut b, Y1);
        b.run_ms(1050);
        near("inércia", rpm(&b), expected, expected * 0.08);
    }
    // O ângulo é o das voltas que deu, e a leitura diz o sentido.
    let mut b = on(rig(10509, "5/3C", &[]));
    let id = b.id_of(PART).1;
    let angle = |b: &Bench| f64::from(b.pages[0].doc.sim.get(id).stepper_angle_tenths) / 10.0;
    let (before, speed) = (angle(&b), rpm(&b));
    b.run_ms(500);
    let turned = (angle(&b) - before).rem_euclid(360.0);
    near("graus em meio segundo", turned, speed * 3.0, 1.0);
    let text = reading(&b);
    assert!(text.contains(&format!("{speed:.0}")), "{text}");
    drive(&mut b, NONE);
    b.run_ms(2000);
    let stopped = angle(&b);
    b.run_ms(2000);
    near("parado", angle(&b), stopped, 0.1);
}

pub fn motor_everywhere() {
    let sizes = [
        (p::INERTIA, 1.0),
        (p::EXTERNAL_TORQUE, 1.0),
        (p::FRICTION, 0.4),
    ];
    same(10509, "5/3C", &sizes, 1000, rpm, 0.3);
}
