//! Arrancador suave e variadores: a saída sobe e desce com o tempo.

use super::commands::{Commands, SpeedCommand};
use super::{has_three_phases, is_ac_diff};
use crate::model::{ItemSimState, Potential, SchematicItem, SimState};

/// Arrancador suave (1053). A saída vai de 0 a 1000 milésimos da tensão da rede.
pub(super) fn soft_starter(
    item: &SchematicItem,
    sim: &mut SimState,
    pots: &[Potential],
    commands: &Commands,
    dt_ms: u64,
) -> bool {
    let powered = has_three_phases(pots[0], pots[1], pots[2]);
    let command = commands.soft_starters.get(&tag_of(item));
    if let Some(&(run, block)) = command {
        sim.get_mut(block).active = powered && run;
    }
    // Sem bloco de comando, arranca assim que tem tensão.
    let run = command.is_none_or(|&(run, _)| run);
    let (initial, t_start, t_stop) = parse_soft_starter_params(&item.value);

    let s = sim.get_mut(item.id);
    let (old_level, old_active) = (s.drive_level_tenths, s.active);
    if !powered {
        s.drive_level_tenths = 0;
        s.active = false;
    } else if run {
        if s.drive_level_tenths < initial {
            s.drive_level_tenths = initial;
        }
        if dt_ms > 0 {
            let span = (1000 - initial).max(1) as f64;
            let step = ((dt_ms as f64 / t_start as f64) * span).ceil() as i32;
            s.drive_level_tenths = (s.drive_level_tenths + step.max(1)).min(1000);
        }
        s.active = s.drive_level_tenths > 0;
    } else if dt_ms > 0 && s.drive_level_tenths > 0 {
        let step = ((dt_ms as f64 / t_stop as f64) * 1000.0).ceil() as i32;
        s.drive_level_tenths = (s.drive_level_tenths - step.max(1)).max(0);
        s.active = s.drive_level_tenths > 0;
    } else if dt_ms == 0 {
        s.active = s.drive_level_tenths > 0;
    }
    (old_level > 0) != (s.drive_level_tenths > 0) || old_active != s.active
}

/// Variador de frequência (1054 monofásico, 1055 trifásico), em décimas de hertz.
pub(super) fn inverter(
    item: &SchematicItem,
    sim: &mut SimState,
    pots: &[Potential],
    commands: &Commands,
    dt_ms: u64,
) -> bool {
    let powered = if item.tipo == 1054 {
        is_ac_diff(pots[0], pots[1])
    } else {
        has_three_phases(pots[0], pots[1], pots[2])
    };
    let command = commands.inverters.get(&tag_of(item)).copied();
    let now = sim.get(item.id);
    let dir = match now.switch_pos {
        1 => 1,
        2 => -1,
        3 => 0,
        _ => command.map_or(1, |c| c.dir),
    };
    let target = if now.drive_setpoint_custom {
        now.drive_setpoint_tenths.clamp(0, 1200)
    } else {
        preset_or(command, || {
            parse_drive_default_tenths(&item.value, 50.0, 120.0)
        })
    };

    let s = sim.get_mut(item.id);
    let is_on = |s: &ItemSimState| s.active && s.drive_level_tenths > 0 && s.motor_dir != 0;
    let (old_on, old_dir) = (is_on(s), s.motor_dir);
    let step = (dt_ms as i32).max(5);
    if !powered {
        s.drive_level_tenths = 0;
        s.motor_dir = 0;
        s.active = false;
    } else if dir != 0 && target > 0 {
        s.motor_dir = dir;
        s.active = true;
        if s.drive_level_tenths == 0 {
            s.drive_level_tenths = target.min(100);
        }
        ramp(s, target, step, dt_ms);
    } else {
        s.drive_level_tenths = if dt_ms > 0 {
            (s.drive_level_tenths - step).max(0)
        } else {
            0
        };
        if s.drive_level_tenths == 0 {
            s.motor_dir = 0;
            s.active = false;
        }
    }
    let new_on = is_on(s);
    let changed = old_on != new_on || old_dir != s.motor_dir;
    if let Some(command) = command {
        sim.get_mut(command.id).active = new_on;
    }
    changed
}

/// Variador de corrente contínua, em décimas de volt: dois quadrantes (1057, 1059) ou quatro
/// (1058, 1060), com alimentação monofásica ou trifásica.
pub(super) fn direct_current(
    item: &SchematicItem,
    sim: &mut SimState,
    pots: &[Potential],
    commands: &Commands,
    dt_ms: u64,
) -> bool {
    let powered = if matches!(item.tipo, 1059 | 1060) {
        has_three_phases(pots[0], pots[1], pots[2])
    } else {
        is_ac_diff(pots[0], pots[1])
    };
    let command = commands.direct_current.get(&tag_of(item)).copied();
    let target = if powered {
        direct_current_target(item, &sim.get(item.id), command)
    } else {
        0
    };

    let s = sim.get_mut(item.id);
    let (old_sign, old_active) = (s.drive_level_tenths.signum(), s.active);
    // O campo tem tensão sempre que o variador está alimentado.
    s.potential = if powered {
        Potential::DcPos
    } else {
        Potential::None
    };
    if powered {
        if s.drive_level_tenths == 0 && target != 0 {
            s.drive_level_tenths = (target / 2).clamp(-600, 600);
        }
        ramp(s, target, ((dt_ms as i32 * 2400) / 1000).max(20), dt_ms);
        s.active = s.drive_level_tenths != 0;
        s.motor_dir = s.drive_level_tenths.signum() as i8;
    } else {
        s.drive_level_tenths = 0;
        s.motor_dir = 0;
        s.active = false;
    }
    let active = s.active;
    let changed = old_sign != s.drive_level_tenths.signum() || old_active != active;
    if let Some(command) = command {
        sim.get_mut(command.id).active = active;
    }
    changed
}

/// A tensão pedida a um variador de corrente contínua, negativa para rodar ao contrário.
fn direct_current_target(
    item: &SchematicItem,
    now: &ItemSimState,
    command: Option<SpeedCommand>,
) -> i32 {
    let reverses = matches!(item.tipo, 1058 | 1060);
    let dir = match now.switch_pos {
        1 => 1,
        2 if reverses => -1,
        2 => 1,
        3 => 0,
        _ => command.map_or(1, |c| c.dir),
    };
    let volts = if now.drive_setpoint_custom {
        let lowest = if reverses { -2400 } else { 0 };
        now.drive_setpoint_tenths.clamp(lowest, 2400)
    } else {
        preset_or(command, || {
            parse_drive_default_tenths(&item.value, 120.0, 240.0)
        })
    };
    if dir == 0 {
        0
    } else if now.drive_setpoint_custom && now.switch_pos == 0 {
        // O valor posto à mão já traz o sentido.
        volts
    } else if reverses && dir < 0 {
        -volts.abs()
    } else {
        volts.abs()
    }
}

/// Aproxima a saída do que se pede. Com o tempo parado, só o que foi posto à mão chega logo.
fn ramp(s: &mut ItemSimState, target: i32, step: i32, dt_ms: u64) {
    if dt_ms > 0 {
        s.drive_level_tenths = if s.drive_level_tenths < target {
            (s.drive_level_tenths + step).min(target)
        } else {
            (s.drive_level_tenths - step).max(target)
        };
    } else if s.drive_setpoint_custom {
        s.drive_level_tenths = target;
    }
}

fn tag_of(item: &SchematicItem) -> String {
    item.tag.trim().to_uppercase()
}

/// A velocidade fixa que o comando escolheu ou, sem ela, a das propriedades da peça.
fn preset_or(command: Option<SpeedCommand>, written: impl Fn() -> i32) -> i32 {
    command.and_then(|c| c.preset).unwrap_or_else(written)
}

fn parse_soft_starter_params(raw: &str) -> (i32, u64, u64) {
    let parts: Vec<&str> = raw.split([';', ',']).collect();
    let u_init_pct = parts
        .first()
        .and_then(|s| s.trim().parse::<f64>().ok())
        .unwrap_or(30.0)
        .clamp(10.0, 90.0);
    let t_start_s = parts
        .get(1)
        .and_then(|s| s.trim().parse::<f64>().ok())
        .unwrap_or(2.0)
        .clamp(0.1, 60.0);
    let t_stop_s = parts
        .get(2)
        .and_then(|s| s.trim().parse::<f64>().ok())
        .unwrap_or(1.0)
        .clamp(0.1, 60.0);
    (
        (u_init_pct * 10.0).round() as i32,
        (t_start_s * 1000.0).round() as u64,
        (t_stop_s * 1000.0).round() as u64,
    )
}

fn parse_drive_default_tenths(raw: &str, default_val: f64, max_val: f64) -> i32 {
    let v = raw
        .split([';', ','])
        .next()
        .and_then(|s| s.trim().parse::<f64>().ok())
        .unwrap_or(default_val)
        .clamp(0.0, max_val);
    (v * 10.0).round() as i32
}
