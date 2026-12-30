//! O que se prova na eletroválvula de cada um: as posições, os solenoides, os tempos e as avarias.

use super::circuito::*;
use crate::comum::bancada::{near, Bench};
use crate::ensaio::{fluid, set, PART};
use rustsimu_core::editing::properties::Change;
use rustsimu_core::symbols::params::actuators as p;
use rustsimu_core::symbols::params::air::VOLUME;
use rustsimu_core::symbols::params::native::DEAD_COIL;
use rustsimu_core::symbols::params::supply::PRESSURE;
use rustsimu_core::symbols::params::valves as v;

/// O que é comum a todos. `valves` são as que a peça pode ter, a de origem primeiro.
pub fn proves(tipo: i32, valves: &[&str]) {
    for valve in valves {
        positions(tipo, valve);
    }
    solenoids(tipo, valves[0]);
    times(tipo, valves[0]);
    sticks(tipo, valves[0]);
    needs_air(tipo, valves[0]);
    exhausts(tipo, valves);
}

fn settle(b: &mut Bench) {
    b.tick_ms = 50;
    b.run_ms(4000);
    b.tick_ms = 10;
}

/// Se está avançado (ou a girar, ou com vácuo): sim, não, ou ao contrário.
#[track_caller]
fn is_at(what: &str, tipo: i32, b: &Bench, side: i32) {
    let away = away(tipo, b);
    let ok = match side {
        0 => away.abs() < 0.02,
        1 => away > 0.95,
        // Só o motor anda para trás do repouso.
        _ if tipo == 10509 => away < -0.95,
        _ => away.abs() < 0.02,
    };
    assert!(ok, "{tipo} {what}: {away} em vez de {side}");
}

/// A tabela de cada válvula, comando a comando.
fn positions(tipo: i32, valve: &str) {
    // Sem ar, o motor não gira: em repouso só o fazem as que têm ar na via 2.
    let table: &[(Command, i32)] = match valve {
        "3/2" => &[(NONE, 0), (Y1, 1), (NONE, 0), (Y2, 0), (BOTH, 1)],
        "5/2M" => &[(NONE, -1), (Y1, 1), (NONE, -1), (Y2, -1), (BOTH, 1)],
        // Fica onde o último comando a pôs, e com os dois não sai de lá.
        "5/2B" | "4/2" => &[
            (NONE, -1),
            (Y1, 1),
            (NONE, 1),
            (BOTH, 1),
            (Y2, -1),
            (NONE, -1),
            (BOTH, -1),
            (Y1, 1),
        ],
        _ => return centred(tipo, valve),
    };
    let mut b = rig(tipo, valve, &[]);
    for &(command, side) in table {
        drive(&mut b, command);
        settle(&mut b);
        is_at(&format!("{valve} {command:?}"), tipo, &b, side);
    }
}

/// As de três posições: fechada, o ar fica preso; em exaustão, o que lá estava sai.
fn centred(tipo: i32, valve: &str) {
    let closed = valve == "5/3C";
    // O que puxa para trás quando não há ar. Na garra e nos de mola não é preciso.
    let load: &[(&str, f64)] = match tipo {
        10502..=10505 => &[(p::MASS, 10.0), (p::MOUNTING_ANGLE, 90.0)],
        10508 | 10509 => &[(p::EXTERNAL_TORQUE, 2.0)],
        _ => &[],
    };
    let mut b = rig(tipo, valve, load);
    for command in [NONE, BOTH] {
        drive(&mut b, command);
        settle(&mut b);
        assert_eq!(spool(&b), 0, "{tipo} {valve} {command:?}");
    }
    drive(&mut b, Y1);
    if tipo == 10509 {
        settle(&mut b);
        assert!(away(tipo, &b) > 1.0, "{valve} avança");
        for command in [NONE, BOTH] {
            drive(&mut b, command);
            settle(&mut b);
            let rpm = away(tipo, &b);
            assert_eq!(rpm.abs() < 0.05, closed, "{valve} no centro: {rpm}");
            assert!(closed || rpm < -1.0, "{valve} solto: {rpm}");
        }
        drive(&mut b, Y2);
        settle(&mut b);
        assert!(away(tipo, &b) < -1.0, "{valve} recua");
        return;
    }
    b.run_until("sair do repouso", 400, |b| away(tipo, b) > 0.5);
    drive(&mut b, NONE);
    settle(&mut b);
    let stopped = away(tipo, &b);
    settle(&mut b);
    near("parado", away(tipo, &b), stopped, 0.001);
    match (tipo, closed) {
        // Nada puxa os mordentes: ficam onde o atrito os deixou, com ou sem ar.
        (10506, _) => assert!(stopped > 0.4, "{valve}: {stopped}"),
        (_, true) => assert!((0.1..0.98).contains(&stopped), "{tipo}: {stopped}"),
        (_, false) => near("solto", stopped, 0.0, 0.0),
    }
    drive(&mut b, Y1);
    settle(&mut b);
    is_at(valve, tipo, &b, 1);
    drive(&mut b, Y2);
    settle(&mut b);
    // Com uma câmara, do outro lado da válvula não há nada, e o ar dela sai.
    is_at(valve, tipo, &b, 0);
}

/// A tensão, os bornes, as TAGs e os solenoides interrompidos.
fn solenoids(tipo: i32, valve: &str) {
    let answers = |b: &mut Bench, command: Command| {
        drive(b, command);
        b.run_ms(1500);
        spool(b) == 1
    };
    // O botão dá 24 V.
    for (least, on) in [
        (0.1, true),
        (20.0, true),
        (24.0, true),
        (24.5, false),
        (300.0, false),
    ] {
        let mut b = rig(tipo, valve, &[(v::MIN_VOLTAGE, least)]);
        assert_eq!(answers(&mut b, Y1), on, "{tipo} mínima de {least} V");
        let mut b = tagged(tipo, valve);
        set(&mut b, PART, v::MIN_VOLTAGE, least);
        assert_eq!(answers(&mut b, Y1), on, "{tipo} pela TAG, {least} V");
    }
    let mut b = rig(tipo, valve, &[]);
    b.change(PART, Change::Fault(DEAD_COIL[0], true));
    assert!(!answers(&mut b, Y1), "{tipo} Y1 interrompido");
    if fitted(tipo) == 2 {
        let mut b = rig(tipo, "5/2B", &[]);
        b.change(PART, Change::Fault(DEAD_COIL[1], true));
        assert!(answers(&mut b, Y1), "{tipo} Y1 está bom");
        assert!(answers(&mut b, Y2), "{tipo} Y2 interrompido");
    }
}

/// O comando de Y1 por uma bobina com a TAG dele, sem fios na peça.
fn tagged(tipo: i32, valve: &str) -> Bench {
    use rustsimu_core::symbols::params::native::VALVE;
    let mut b = bare(tipo);
    b.tube((SOURCE, "1"), (PART, "1"), false);
    by_tag(&mut b, 0, 60);
    b.change(PART, Change::Param(VALVE, valve.into()));
    b.native(8000, BUTTONS[1], (400, 60));
    b
}

/// Quanto a gaveta demora a sair do repouso e a voltar.
fn times(tipo: i32, valve: &str) {
    let rest = if valve.starts_with("5/3") { 0 } else { -1 };
    for value in [0.0001, 0.02, 0.5, 10.0] {
        for (key, back) in [(v::SWITCH_TIME, false), (v::RETURN_TIME, true)] {
            let mut b = rig(tipo, valve, &[(key, value)]);
            b.tick_ms = 10;
            b.run(1);
            drive(&mut b, Y1);
            let goal = if back {
                b.run_ms(1000);
                assert_eq!(spool(&b), 1);
                drive(&mut b, if valve == "5/2B" { Y2 } else { NONE });
                rest
            } else {
                1
            };
            let ticks = (1..1200).find(|_| {
                b.run(1);
                spool(&b) == goal
            });
            let took = ticks.map_or(f64::INFINITY, |n| n as f64 / 100.0);
            near(&format!("{tipo} {key} {value}"), took, value, 0.021);
        }
    }
}

fn sticks(tipo: i32, valve: &str) {
    let mut b = rig(tipo, valve, &[]);
    b.run_ms(100);
    b.change(PART, Change::Fault(v::STUCK, true));
    let rest = spool(&b);
    drive(&mut b, Y1);
    b.run_ms(1000);
    assert_eq!(spool(&b), rest, "{tipo} preso em repouso");
    b.change(PART, Change::Fault(v::STUCK, false));
    b.run_ms(1000);
    assert_eq!(spool(&b), 1, "{tipo} solto");
    b.change(PART, Change::Fault(v::STUCK, true));
    drive(&mut b, if valve == "5/2B" { Y2 } else { NONE });
    b.run_ms(1000);
    assert_eq!(spool(&b), 1, "{tipo} preso avançado");
}

/// Sem ar na via 1 comuta e não anda; com óleo nela, também não.
fn needs_air(tipo: i32, valve: &str) {
    let mut dry = rig(tipo, valve, &[]);
    set(&mut dry, SOURCE, PRESSURE, 0.0);
    let mut oil = rig(tipo, valve, &[]);
    let tubes = oil.doc(0).items.iter_mut().filter(|i| i.is_tube());
    tubes.for_each(|tube| tube.subvariant = 1);
    for (what, mut b) in [("sem ar", dry), ("com óleo", oil)] {
        drive(&mut b, Y1);
        settle(&mut b);
        assert_eq!(spool(&b), 1, "{tipo} {what}: comuta");
        is_at(what, tipo, &b, 0);
    }
}

/// O ar sai pelas vias desenhadas: a dianteira pela 3 e a traseira pela 5, ou tudo pela 3 com uma
/// válvula de quatro vias. Um reservatório de um litro em cada escape guarda o que sai.
fn exhausts(tipo: i32, valves: &[&str]) {
    let two = !matches!(tipo, 10500 | 10501 | 10507);
    let list: &[&str] = if two { &["5/2B", "4/2"] } else { &valves[..1] };
    for valve in list {
        let mut b = rig(tipo, valve, &[]);
        let ports: &[&str] = if two { &["3", "5"] } else { &["3"] };
        for (n, port) in ports.iter().enumerate() {
            let tag = format!("9Z{port}");
            fluid(&mut b, "ADEP1", &tag, (400 + 60 * n as i32, 300));
            set(&mut b, &tag, VOLUME, 1.0);
            b.tube((&tag, "1"), (PART, port), false);
        }
        drive(&mut b, Y1);
        b.run_ms(1500);
        let after = |b: &Bench| -> Vec<f64> {
            (ports.iter().map(|p| b.kpa_in(&format!("9Z{p}")))).collect()
        };
        let out = after(&b);
        drive(&mut b, if two { Y2 } else { NONE });
        b.run_ms(1500);
        let back = after(&b);
        let what = format!("{tipo} {valve}: {out:?} e {back:?}");
        match (two, *valve) {
            (true, "5/2B") => {
                assert!(out[0] > 1.0 && out[1] < 1.0, "{what}");
                assert!(back[1] > 1.0, "{what}");
                // O motor não para: o que sai por uma via muda ao mudar de sentido.
                near(
                    &what,
                    back[0],
                    out[0],
                    if tipo == 10509 { 5.0 } else { 0.5 },
                );
            }
            (true, _) => {
                assert!(out[0] > 1.0 && back[0] > out[0] + 1.0, "{what}");
                assert_eq!([out[1], back[1]], [0.0, 0.0], "{what}");
            }
            (false, _) => assert!(back[0] > 1.0, "{what}"),
        }
    }
}
