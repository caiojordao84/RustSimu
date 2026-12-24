use crate::model::{MotorMode, Potential, SchematicItem, SimState};
use crate::sim::graph::NetworkGraph;
use crate::sim::solver::has_voltage_diff;
use std::collections::{HashMap, HashSet, VecDeque};

pub(crate) fn is_ac_diff(a: Potential, b: Potential) -> bool {
    match (a, b) {
        (Potential::None, _)
        | (_, Potential::None)
        | (Potential::PE, _)
        | (_, Potential::PE)
        | (Potential::DcPos, _)
        | (_, Potential::DcPos)
        | (Potential::DcNeg, _)
        | (_, Potential::DcNeg) => false,
        (Potential::ShortCircuit, _) | (_, Potential::ShortCircuit) => true,
        _ => a != b,
    }
}

pub(crate) fn has_three_phases(a: Potential, b: Potential, c: Potential) -> bool {
    let arr = [a, b, c];
    arr.contains(&Potential::L1) && arr.contains(&Potential::L2) && arr.contains(&Potential::L3)
}

pub(crate) fn is_positive_sequence(a: Potential, b: Potential, c: Potential) -> bool {
    matches!(
        (a, b, c),
        (Potential::L1, Potential::L2, Potential::L3)
            | (Potential::L2, Potential::L3, Potential::L1)
            | (Potential::L3, Potential::L1, Potential::L2)
    )
}

fn any_live_present(pots: &[Potential]) -> bool {
    pots.iter()
        .any(|p| !matches!(p, Potential::None | Potential::PE))
}

/// Atualiza relés eletrônicos, SSR (`1070..=1076`) e supervisores de falta/sequência de fase (`9040..=9043`).
/// Retorna `true` se algum estado de saída mudou (exigindo nova iteração na cascata).
pub(crate) fn update_electronic_and_phase_relays(
    items: &[SchematicItem],
    sim: &mut SimState,
    network: &NetworkGraph,
    node_potentials: &[Potential],
    next_coils: &mut HashSet<String>,
) -> bool {
    let mut changed = false;
    for (idx, item) in items.iter().enumerate() {
        let Some(p) = network.item_pin_nodes.get(&idx) else {
            continue;
        };
        let tag = item.tag.trim().to_uppercase();
        let prev = sim.get(item.id);
        match item.tipo {
            // 1070: SSR Controle CC (A1+ = p[0], A2- = p[1])
            1070 if p.len() >= 2 => {
                let on = node_potentials[p[0]] == Potential::DcPos
                    && node_potentials[p[1]] == Potential::DcNeg;
                let s = sim.get_mut(item.id);
                if s.active != on {
                    changed = true;
                }
                s.active = on;
                s.potential = if on {
                    node_potentials[p[0]]
                } else {
                    Potential::None
                };
                if on && !tag.is_empty() {
                    next_coils.insert(tag);
                }
            }
            // 1071, 1072, 1074, 1075: SSR CA / SSR 3~ / Relés SPST e SPDT
            1071 | 1072 | 1074 | 1075 if p.len() >= 2 => {
                let on = has_voltage_diff(node_potentials[p[0]], node_potentials[p[1]]);
                let s = sim.get_mut(item.id);
                if s.active != on {
                    changed = true;
                }
                s.active = on;
                s.potential = if on {
                    node_potentials[p[0]]
                } else {
                    Potential::None
                };
                if on && !tag.is_empty() {
                    next_coils.insert(tag);
                }
            }
            // 1073: Contator Inversor SSR 3~ (FWD=p[0], REV=p[1], COM=p[2])
            1073 if p.len() >= 3 => {
                let fwd = has_voltage_diff(node_potentials[p[0]], node_potentials[p[2]]);
                let rev = has_voltage_diff(node_potentials[p[1]], node_potentials[p[2]]);
                let (new_active, new_dir, new_fault) = match (fwd, rev) {
                    (true, true) => (false, 0, true),
                    (true, false) => (true, 1, false),
                    (false, true) => (true, -1, false),
                    (false, false) => (false, 0, false),
                };
                if prev.active != new_active || prev.motor_dir != new_dir || prev.fault != new_fault
                {
                    changed = true;
                }
                let s = sim.get_mut(item.id);
                s.active = new_active;
                s.motor_dir = new_dir;
                s.fault = new_fault;
                s.potential = if fwd {
                    node_potentials[p[0]]
                } else if rev {
                    node_potentials[p[1]]
                } else {
                    Potential::None
                };
            }
            // 1076: Módulo Relé 1 Canal (VCC=p[0], GND=p[1], IN=p[2])
            1076 if p.len() >= 3 => {
                let sup_ok = has_voltage_diff(node_potentials[p[0]], node_potentials[p[1]]);
                let inp_high = matches!(
                    node_potentials[p[2]],
                    Potential::DcPos | Potential::L1 | Potential::L2 | Potential::L3
                );
                let on = sup_ok && inp_high;
                if prev.active != on {
                    changed = true;
                }
                let s = sim.get_mut(item.id);
                s.active = on;
                s.potential = if on {
                    node_potentials[p[0]]
                } else {
                    Potential::None
                };
                if on && !tag.is_empty() {
                    next_coils.insert(tag);
                }
            }
            // 9040: Falta de Fase + N
            9040 if p.len() >= 4 => {
                let [l1, l2, l3, n] = [
                    node_potentials[p[0]],
                    node_potentials[p[1]],
                    node_potentials[p[2]],
                    node_potentials[p[3]],
                ];
                let ok = has_three_phases(l1, l2, l3) && n == Potential::N;
                let fault = !ok && any_live_present(&[l1, l2, l3, n]);
                if prev.active != ok || prev.fault != fault {
                    changed = true;
                }
                let s = sim.get_mut(item.id);
                s.active = ok;
                s.fault = fault;
                s.potential = if ok { l1 } else { Potential::None };
                if ok && !tag.is_empty() {
                    next_coils.insert(tag);
                }
            }
            // 9041: Falta de Fase (3F)
            9041 if p.len() >= 3 => {
                let [l1, l2, l3] = [
                    node_potentials[p[0]],
                    node_potentials[p[1]],
                    node_potentials[p[2]],
                ];
                let ok = has_three_phases(l1, l2, l3);
                let fault = !ok && any_live_present(&[l1, l2, l3]);
                if prev.active != ok || prev.fault != fault {
                    changed = true;
                }
                let s = sim.get_mut(item.id);
                s.active = ok;
                s.fault = fault;
                s.potential = if ok { l1 } else { Potential::None };
                if ok && !tag.is_empty() {
                    next_coils.insert(tag);
                }
            }
            // 9042: Sequência de Fase + N
            9042 if p.len() >= 4 => {
                let [l1, l2, l3, n] = [
                    node_potentials[p[0]],
                    node_potentials[p[1]],
                    node_potentials[p[2]],
                    node_potentials[p[3]],
                ];
                let ok = is_positive_sequence(l1, l2, l3) && n == Potential::N;
                let fault = !ok && any_live_present(&[l1, l2, l3, n]);
                if prev.active != ok || prev.fault != fault {
                    changed = true;
                }
                let s = sim.get_mut(item.id);
                s.active = ok;
                s.fault = fault;
                s.potential = if ok { l1 } else { Potential::None };
                if ok && !tag.is_empty() {
                    next_coils.insert(tag);
                }
            }
            // 9043: Sequência de Fase (3F)
            9043 if p.len() >= 3 => {
                let [l1, l2, l3] = [
                    node_potentials[p[0]],
                    node_potentials[p[1]],
                    node_potentials[p[2]],
                ];
                let ok = is_positive_sequence(l1, l2, l3);
                let fault = !ok && any_live_present(&[l1, l2, l3]);
                if prev.active != ok || prev.fault != fault {
                    changed = true;
                }
                let s = sim.get_mut(item.id);
                s.active = ok;
                s.fault = fault;
                s.potential = if ok { l1 } else { Potential::None };
                if ok && !tag.is_empty() {
                    next_coils.insert(tag);
                }
            }
            _ => {}
        }
    }
    changed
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

fn pin_triggered_against(
    p: &[usize],
    sig_idx: usize,
    ref_idx: usize,
    node_potentials: &[Potential],
) -> bool {
    sig_idx < p.len()
        && ref_idx < p.len()
        && has_voltage_diff(node_potentials[p[sig_idx]], node_potentials[p[ref_idx]])
}

/// Avança rampas temporais de Soft-Starter (`1053`/`1062`), VFD CA (`1054`..`1056`, `1063`),
/// Variadores CC (`1057`..`1061`) e pulsos de drivers de motor de passo (`1065`..`1067`).
/// Retorna `true` se o estágio de saída de algum conversor mudou e exigir nova BFS.
pub(crate) fn update_drives_and_steppers_step(
    items: &[SchematicItem],
    sim: &mut SimState,
    network: &NetworkGraph,
    node_potentials: &[Potential],
    dt_ms: u64,
) -> bool {
    let mut ctrl_soft: HashMap<String, (bool, bool, usize)> = HashMap::new(); // (run_ok, has_stop, item_id)
    let mut ctrl_vfd: HashMap<String, (i8, Option<i32>, usize)> = HashMap::new();
    let mut ctrl_dc: HashMap<String, (i8, Option<i32>, usize)> = HashMap::new();

    for (idx, item) in items.iter().enumerate() {
        let Some(p) = network.item_pin_nodes.get(&idx) else {
            continue;
        };
        let tag = item.tag.trim().to_uppercase();
        if tag.is_empty() {
            continue;
        }
        match item.tipo {
            1062 if p.len() >= 4 => {
                let sup = has_voltage_diff(node_potentials[p[0]], node_potentials[p[1]]);
                let run = pin_triggered_against(p, 2, 1, node_potentials);
                let stop = pin_triggered_against(p, 3, 1, node_potentials);
                ctrl_soft.insert(tag, (sup && run && !stop, stop, idx));
            }
            1056 if p.len() >= 5 => {
                let fwd = pin_triggered_against(p, 0, 4, node_potentials);
                let rev = pin_triggered_against(p, 1, 4, node_potentials);
                let v1 = pin_triggered_against(p, 2, 4, node_potentials);
                let v2 = pin_triggered_against(p, 3, 4, node_potentials);
                let dir = match (fwd, rev) {
                    (true, false) => 1,
                    (false, true) => -1,
                    _ => 0,
                };
                let preset = if v1 && v2 {
                    Some(600)
                } else if v2 {
                    Some(500)
                } else if v1 {
                    Some(250)
                } else {
                    None
                };
                ctrl_vfd.insert(tag, (dir, preset, idx));
            }
            1063 if p.len() >= 7 => {
                let sup = has_voltage_diff(node_potentials[p[0]], node_potentials[p[1]]);
                let fwd = sup && pin_triggered_against(p, 2, 6, node_potentials);
                let rev = sup && pin_triggered_against(p, 3, 6, node_potentials);
                let v1 = pin_triggered_against(p, 4, 6, node_potentials);
                let v2 = pin_triggered_against(p, 5, 6, node_potentials);
                let dir = match (fwd, rev) {
                    (true, false) => 1,
                    (false, true) => -1,
                    _ => 0,
                };
                let preset = if v1 && v2 {
                    Some(600)
                } else if v2 {
                    Some(500)
                } else if v1 {
                    Some(250)
                } else {
                    None
                };
                ctrl_vfd.insert(tag, (dir, preset, idx));
            }
            1061 if p.len() >= 5 => {
                let fwd = pin_triggered_against(p, 0, 4, node_potentials);
                let rev = pin_triggered_against(p, 1, 4, node_potentials);
                let v1 = pin_triggered_against(p, 2, 4, node_potentials);
                let v2 = pin_triggered_against(p, 3, 4, node_potentials);
                let dir = match (fwd, rev) {
                    (true, false) => 1,
                    (false, true) => -1,
                    _ => 0,
                };
                let preset = if v1 && v2 {
                    Some(2400)
                } else if v2 {
                    Some(1800)
                } else if v1 {
                    Some(900)
                } else {
                    None
                };
                ctrl_dc.insert(tag, (dir, preset, idx));
            }
            _ => {}
        }
    }

    let mut changed = false;

    for (idx, item) in items.iter().enumerate() {
        let Some(p) = network.item_pin_nodes.get(&idx) else {
            continue;
        };
        let tag = item.tag.trim().to_uppercase();
        match item.tipo {
            // 1053: Soft-Starter CA
            1053 if p.len() >= 6 => {
                let powered = has_three_phases(
                    node_potentials[p[0]],
                    node_potentials[p[1]],
                    node_potentials[p[2]],
                );
                let run_cmd = if let Some(&(ok, _, ctrl_idx)) = ctrl_soft.get(&tag) {
                    let cs = sim.get_mut(items[ctrl_idx].id);
                    cs.active = powered && ok;
                    ok
                } else {
                    true
                };
                let (u_init, t_start, t_stop) = parse_soft_starter_params(&item.value);
                let s = sim.get_mut(item.id);
                let old_lvl = s.drive_level_tenths;
                let old_active = s.active;
                if !powered {
                    s.drive_level_tenths = 0;
                    s.active = false;
                } else if run_cmd {
                    if s.drive_level_tenths < u_init {
                        s.drive_level_tenths = u_init;
                    }
                    if dt_ms > 0 {
                        let span = (1000 - u_init).max(1) as f64;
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
                if (old_lvl > 0) != (s.drive_level_tenths > 0) || old_active != s.active {
                    changed = true;
                }
            }
            // 1054 / 1055: Inversores VFD CA
            1054 | 1055 if p.len() >= 6 => {
                let powered = if item.tipo == 1054 {
                    is_ac_diff(node_potentials[p[0]], node_potentials[p[1]])
                } else {
                    has_three_phases(
                        node_potentials[p[0]],
                        node_potentials[p[1]],
                        node_potentials[p[2]],
                    )
                };
                let s_cur = sim.get(item.id);
                let (ctrl_dir, ctrl_preset) = if let Some(&(d, pr, _)) = ctrl_vfd.get(&tag) {
                    (Some(d), pr)
                } else {
                    (None, None)
                };
                let cmd_dir = match s_cur.switch_pos {
                    1 => 1,
                    2 => -1,
                    3 => 0,
                    _ => ctrl_dir.unwrap_or(1),
                };
                let target_hz = if s_cur.drive_setpoint_custom {
                    s_cur.drive_setpoint_tenths.clamp(0, 1200)
                } else if let Some(pr) = ctrl_preset {
                    pr
                } else {
                    parse_drive_default_tenths(&item.value, 50.0, 120.0)
                };

                let s = sim.get_mut(item.id);
                let old_on = s.active && s.drive_level_tenths > 0 && s.motor_dir != 0;
                let old_dir = s.motor_dir;

                if !powered {
                    s.drive_level_tenths = 0;
                    s.motor_dir = 0;
                    s.active = false;
                } else if cmd_dir != 0 && target_hz > 0 {
                    s.motor_dir = cmd_dir;
                    s.active = true;
                    if s.drive_level_tenths == 0 {
                        s.drive_level_tenths = target_hz.min(100);
                    }
                    if dt_ms > 0 {
                        let step = ((dt_ms as i32 * 1000) / 1000).max(5);
                        if s.drive_level_tenths < target_hz {
                            s.drive_level_tenths = (s.drive_level_tenths + step).min(target_hz);
                        } else if s.drive_level_tenths > target_hz {
                            s.drive_level_tenths = (s.drive_level_tenths - step).max(target_hz);
                        }
                    } else if s.drive_setpoint_custom {
                        s.drive_level_tenths = target_hz;
                    }
                } else {
                    if dt_ms > 0 {
                        let step = ((dt_ms as i32 * 1000) / 1000).max(5);
                        s.drive_level_tenths = (s.drive_level_tenths - step).max(0);
                    } else {
                        s.drive_level_tenths = 0;
                    }
                    if s.drive_level_tenths == 0 {
                        s.motor_dir = 0;
                        s.active = false;
                    }
                }

                let new_on = s.active && s.drive_level_tenths > 0 && s.motor_dir != 0;
                if old_on != new_on || old_dir != s.motor_dir {
                    changed = true;
                }
                if let Some(&(_, _, ctrl_idx)) = ctrl_vfd.get(&tag) {
                    sim.get_mut(items[ctrl_idx].id).active = new_on;
                }
            }
            // 1057..=1060: Variadores CC 2Q / 4Q
            1057..=1060 if p.len() >= 6 => {
                let is_3ph = matches!(item.tipo, 1059 | 1060);
                let is_4q = matches!(item.tipo, 1058 | 1060);
                let powered = if is_3ph {
                    has_three_phases(
                        node_potentials[p[0]],
                        node_potentials[p[1]],
                        node_potentials[p[2]],
                    )
                } else {
                    is_ac_diff(node_potentials[p[0]], node_potentials[p[1]])
                };
                let s_cur = sim.get(item.id);
                let (ctrl_dir, ctrl_preset) = if let Some(&(d, pr, _)) = ctrl_dc.get(&tag) {
                    (Some(d), pr)
                } else {
                    (None, None)
                };
                let cmd_dir = match s_cur.switch_pos {
                    1 => 1,
                    2 => {
                        if is_4q {
                            -1
                        } else {
                            1
                        }
                    }
                    3 => 0,
                    _ => ctrl_dir.unwrap_or(1),
                };
                let target_v = if s_cur.drive_setpoint_custom {
                    if is_4q {
                        s_cur.drive_setpoint_tenths.clamp(-2400, 2400)
                    } else {
                        s_cur.drive_setpoint_tenths.clamp(0, 2400)
                    }
                } else if let Some(pr) = ctrl_preset {
                    pr
                } else {
                    parse_drive_default_tenths(&item.value, 120.0, 240.0)
                };
                let signed_target = if !powered || cmd_dir == 0 {
                    0
                } else if s_cur.drive_setpoint_custom && s_cur.switch_pos == 0 {
                    if is_4q {
                        target_v
                    } else {
                        target_v.abs()
                    }
                } else if is_4q && cmd_dir < 0 {
                    -target_v.abs()
                } else {
                    target_v.abs()
                };

                let s = sim.get_mut(item.id);
                let old_sign = s.drive_level_tenths.signum();
                let old_active = s.active;
                // O campo tem tensão sempre que o variador está alimentado.
                s.potential = if powered {
                    Potential::DcPos
                } else {
                    Potential::None
                };
                if !powered {
                    s.drive_level_tenths = 0;
                    s.motor_dir = 0;
                    s.active = false;
                } else {
                    if s.drive_level_tenths == 0 && signed_target != 0 {
                        s.drive_level_tenths = (signed_target / 2).clamp(-600, 600);
                    }
                    if dt_ms > 0 {
                        let step = ((dt_ms as i32 * 2400) / 1000).max(20);
                        if s.drive_level_tenths < signed_target {
                            s.drive_level_tenths = (s.drive_level_tenths + step).min(signed_target);
                        } else if s.drive_level_tenths > signed_target {
                            s.drive_level_tenths = (s.drive_level_tenths - step).max(signed_target);
                        }
                    } else if s.drive_setpoint_custom {
                        s.drive_level_tenths = signed_target;
                    }
                    s.active = s.drive_level_tenths != 0;
                    s.motor_dir = s.drive_level_tenths.signum() as i8;
                }
                if old_sign != s.drive_level_tenths.signum() || old_active != s.active {
                    changed = true;
                }
                if let Some(&(_, _, ctrl_idx)) = ctrl_dc.get(&tag) {
                    sim.get_mut(items[ctrl_idx].id).active = s.active;
                }
            }
            // 1065 / 1067: Drivers de Passo CLK/DIR
            1065 | 1067 if p.len() >= 8 => {
                let sup = has_voltage_diff(node_potentials[p[0]], node_potentials[p[1]]);
                let clk = sup && has_voltage_diff(node_potentials[p[2]], node_potentials[p[1]]);
                let dir_rev = sup && has_voltage_diff(node_potentials[p[3]], node_potentials[p[1]]);
                let s = sim.get_mut(item.id);
                if sup {
                    s.active = true;
                    if clk && !s.prev_input {
                        if dir_rev {
                            s.stepper_phase = (s.stepper_phase + 3) % 4;
                            s.motor_dir = -1;
                        } else {
                            s.stepper_phase = (s.stepper_phase + 1) % 4;
                            s.motor_dir = 1;
                        }
                        changed = true;
                    }
                    s.prev_input = clk;
                } else {
                    if s.active {
                        changed = true;
                    }
                    s.active = false;
                    s.prev_input = false;
                    s.motor_dir = 0;
                }
            }
            // 1066: Driver de Passo Bipolar 2 CLK (CW=p[2], CCW=p[3])
            1066 if p.len() >= 8 => {
                let sup = has_voltage_diff(node_potentials[p[0]], node_potentials[p[1]]);
                let cw = sup && has_voltage_diff(node_potentials[p[2]], node_potentials[p[1]]);
                let ccw = sup && has_voltage_diff(node_potentials[p[3]], node_potentials[p[1]]);
                let s = sim.get_mut(item.id);
                if sup {
                    s.active = true;
                    if cw && !s.prev_input {
                        s.stepper_phase = (s.stepper_phase + 1) % 4;
                        s.motor_dir = 1;
                        changed = true;
                    } else if ccw && !s.prev_input_b {
                        s.stepper_phase = (s.stepper_phase + 3) % 4;
                        s.motor_dir = -1;
                        changed = true;
                    }
                    s.prev_input = cw;
                    s.prev_input_b = ccw;
                } else {
                    if s.active {
                        changed = true;
                    }
                    s.active = false;
                    s.prev_input = false;
                    s.prev_input_b = false;
                    s.motor_dir = 0;
                }
            }
            _ => {}
        }
    }

    changed
}

fn compute_components_without_resistor_banks(
    items: &[SchematicItem],
    network: &NetworkGraph,
    final_adj: &[Vec<usize>],
) -> Vec<usize> {
    let mut adj_clean = final_adj.to_vec();
    for (idx, item) in items.iter().enumerate() {
        if item.tipo == 1051 {
            if let Some(p) = network.item_pin_nodes.get(&idx) {
                for &(a, b) in &[(0, 3), (1, 4), (2, 5)] {
                    if a < p.len() && b < p.len() {
                        adj_clean[p[a]].retain(|&v| v != p[b]);
                        adj_clean[p[b]].retain(|&v| v != p[a]);
                    }
                }
            }
        }
    }
    let num_nodes = adj_clean.len();
    let mut comp = vec![usize::MAX; num_nodes];
    let mut cid = 0usize;
    let mut q = VecDeque::new();
    for i in 0..num_nodes {
        if comp[i] == usize::MAX {
            comp[i] = cid;
            q.push_back(i);
            while let Some(u) = q.pop_front() {
                for &v in &adj_clean[u] {
                    if comp[v] == usize::MAX {
                        comp[v] = cid;
                        q.push_back(v);
                    }
                }
            }
            cid += 1;
        }
    }
    comp
}

/// Motores elétricos com veio: o freio (1009) não gira.
pub(crate) fn turns(tipo: i32) -> bool {
    matches!(tipo, 1000..=1008 | 1010..=1012)
}

/// Roda o veio dos motores contínuos, para a seta do desenho. A velocidade é ilustrativa: uma
/// volta em 2 s; nos motores de duas velocidades, a alta anda ao dobro da baixa. Os motores de
/// passo avançam 90° por pulso em [`advance_stepper_motor_state`].
pub(crate) fn turn_motor_shafts(items: &[SchematicItem], sim: &mut SimState, dt_ms: u64) {
    /// Mais do que isto num só passo da simulação e deixava de se perceber o sentido.
    const LARGEST_STEP: i32 = 600;
    for item in items {
        if !turns(item.tipo) || matches!(item.tipo, 1011 | 1012) {
            continue;
        }
        let state = sim.get(item.id);
        if state.motor_dir == 0 {
            continue;
        }
        let degrees_per_second = match state.motor_mode {
            MotorMode::LowSpeed => 120,
            MotorMode::HighSpeed => 240,
            _ => 180,
        };
        let step = (dt_ms.min(1000) as i32 * degrees_per_second / 100).min(LARGEST_STEP);
        let angle = state.stepper_angle_tenths + i32::from(state.motor_dir) * step;
        sim.get_mut(item.id).stepper_angle_tenths = angle.rem_euclid(3600);
    }
}

fn advance_stepper_motor_state(s: &mut crate::model::ItemSimState, ph_u8: u8) {
    let had_prev = (s.stepper_phase & 0x80) != 0;
    let prev_ph = s.stepper_phase & 0x03;
    if !had_prev {
        s.motor_dir = 1;
        s.stepper_angle_tenths = (s.stepper_angle_tenths + 900) % 3600;
    } else if ph_u8 != prev_ph {
        let diff = (ph_u8 + 4 - prev_ph) % 4;
        if diff == 1 {
            s.motor_dir = 1;
            s.stepper_angle_tenths = (s.stepper_angle_tenths + 900) % 3600;
        } else if diff == 3 {
            s.motor_dir = -1;
            s.stepper_angle_tenths = (s.stepper_angle_tenths + 2700) % 3600;
        }
    }
    s.stepper_phase = 0x80 | ph_u8;
    s.active = true;
    s.motor_mode = MotorMode::Stepper;
}

/// Avalia motores especiais (`1003..=1012`), freio eletromagnético (`1009`) e acoplamento de VFDs/Soft-Starter nos motores `1000`/`1001`.
pub(crate) fn evaluate_phase2_motors_and_brakes(
    items: &[SchematicItem],
    sim: &mut SimState,
    network: &NetworkGraph,
    final_adj: &[Vec<usize>],
    final_node_potentials: &[Potential],
    comp_id: &[usize],
) {
    let comp_no_res = compute_components_without_resistor_banks(items, network, final_adj);

    // Mapeia freios eletromagnéticos (1009) por tag e atualiza estado do freio
    let mut brakes_by_tag: HashMap<String, bool> = HashMap::new();
    for (idx, item) in items.iter().enumerate() {
        if item.tipo != 1009 {
            continue;
        }
        let Some(p) = network.item_pin_nodes.get(&idx) else {
            continue;
        };
        let released = p.len() >= 2
            && has_voltage_diff(final_node_potentials[p[0]], final_node_potentials[p[1]]);
        let s = sim.get_mut(item.id);
        s.active = released;
        s.brake_released = released;
        s.potential = if released {
            final_node_potentials[p[0]]
        } else {
            Potential::None
        };
        let tag = item.tag.trim().to_uppercase();
        if !tag.is_empty() {
            brakes_by_tag
                .entry(tag)
                .and_modify(|e| *e |= released)
                .or_insert(released);
        }
    }

    // Indexa saídas ativas de Soft-Starter (1053), VFDs (1054/1055) e Variadores CC (1057..=1060)
    let mut vfd_by_comp: HashMap<usize, (i32, i8)> = HashMap::new();
    let mut ss_by_comp: HashMap<usize, i32> = HashMap::new();
    let mut dc_drive_by_comp: HashMap<usize, i32> = HashMap::new();
    for (idx, item) in items.iter().enumerate() {
        let Some(p) = network.item_pin_nodes.get(&idx) else {
            continue;
        };
        let st = sim.get(item.id);
        match item.tipo {
            1053 if p.len() >= 6 && st.drive_level_tenths > 0 => {
                ss_by_comp.insert(comp_id[p[3]], st.drive_level_tenths);
            }
            1054 | 1055 if p.len() >= 6 && st.active && st.drive_level_tenths > 0 => {
                vfd_by_comp.insert(comp_id[p[3]], (st.drive_level_tenths, st.motor_dir));
            }
            1057..=1060 if p.len() >= 4 && st.active && st.drive_level_tenths != 0 => {
                dc_drive_by_comp.insert(comp_id[p[2]], st.drive_level_tenths);
            }
            _ => {}
        }
    }

    for (idx, item) in items.iter().enumerate() {
        let Some(p) = network.item_pin_nodes.get(&idx) else {
            continue;
        };
        let tag = item.tag.trim().to_uppercase();
        let brake_blocks = matches!(brakes_by_tag.get(&tag), Some(false));

        match item.tipo {
            // Atualiza modo/RPM nos motores 1000/1001 quando alimentados por VFD/Soft-Starter ou travados por freio 1009
            1000 | 1001 if !p.is_empty() => {
                let s = sim.get_mut(item.id);
                if brake_blocks && s.active {
                    s.active = false;
                    s.motor_dir = 0;
                    s.motor_mode = MotorMode::Braked;
                    s.drive_level_tenths = 0;
                } else if s.active {
                    if let Some(&(hz, _)) = vfd_by_comp.get(&comp_id[p[0]]) {
                        s.motor_mode = MotorMode::VfdDrive;
                        s.drive_level_tenths = (hz * 3).max(0); // Ex: 50.0 Hz (500) -> 1500 RPM
                    } else if let Some(&pct) = ss_by_comp.get(&comp_id[p[0]]) {
                        if pct < 1000 {
                            s.motor_mode = MotorMode::SoftStarting;
                        }
                        s.drive_level_tenths = pct;
                    }
                }
            }
            // 1003: Motor Dahlander (p[0..=2] = 1U,1V,1W; p[4..=6] = 2U,2V,2W)
            1003 if p.len() >= 7 => {
                let low = [
                    final_node_potentials[p[0]],
                    final_node_potentials[p[1]],
                    final_node_potentials[p[2]],
                ];
                let high = [
                    final_node_potentials[p[4]],
                    final_node_potentials[p[5]],
                    final_node_potentials[p[6]],
                ];
                let low_3ph = has_three_phases(low[0], low[1], low[2]);
                let high_3ph = has_three_phases(high[0], high[1], high[2]);
                let star_bridged = comp_id[p[0]] == comp_id[p[1]]
                    && comp_id[p[1]] == comp_id[p[2]]
                    && low[0] != Potential::ShortCircuit;

                let s = sim.get_mut(item.id);
                if high_3ph && star_bridged {
                    if brake_blocks {
                        s.active = false;
                        s.motor_dir = 0;
                        s.motor_mode = MotorMode::Braked;
                    } else {
                        s.active = true;
                        s.fault = false;
                        s.motor_dir = if is_positive_sequence(high[0], high[1], high[2]) {
                            1
                        } else {
                            -1
                        };
                        s.motor_mode = MotorMode::HighSpeed;
                        s.drive_level_tenths = 3000;
                    }
                } else if low_3ph && !high_3ph {
                    if brake_blocks {
                        s.active = false;
                        s.motor_dir = 0;
                        s.motor_mode = MotorMode::Braked;
                    } else {
                        s.active = true;
                        s.fault = false;
                        s.motor_dir = if is_positive_sequence(low[0], low[1], low[2]) {
                            1
                        } else {
                            -1
                        };
                        s.motor_mode = MotorMode::LowSpeed;
                        s.drive_level_tenths = 1500;
                    }
                } else if high_3ph && low_3ph {
                    s.active = false;
                    s.fault = true;
                    s.motor_dir = 0;
                    s.motor_mode = MotorMode::Off;
                } else {
                    s.active = false;
                    s.fault = false;
                    s.motor_dir = 0;
                    s.motor_mode = MotorMode::Off;
                }
            }
            // 1004: Motor Rotor Bobinado (p[0..=2]=U,V,W; p[4..=6]=K,L,M)
            1004 if p.len() >= 7 => {
                let uvw = [
                    final_node_potentials[p[0]],
                    final_node_potentials[p[1]],
                    final_node_potentials[p[2]],
                ];
                let stator_ok = has_three_phases(uvw[0], uvw[1], uvw[2]);
                let rotor_direct_short = comp_no_res[p[4]] == comp_no_res[p[5]]
                    && comp_no_res[p[5]] == comp_no_res[p[6]];
                let rotor_any_closed =
                    comp_id[p[4]] == comp_id[p[5]] && comp_id[p[5]] == comp_id[p[6]];
                let s = sim.get_mut(item.id);
                if stator_ok && (rotor_direct_short || rotor_any_closed) {
                    if brake_blocks {
                        s.active = false;
                        s.motor_dir = 0;
                        s.motor_mode = MotorMode::Braked;
                    } else {
                        s.active = true;
                        s.fault = false;
                        s.motor_dir = if is_positive_sequence(uvw[0], uvw[1], uvw[2]) {
                            1
                        } else {
                            -1
                        };
                        s.motor_mode = if rotor_direct_short {
                            MotorMode::RotorShorted
                        } else {
                            MotorMode::RotorStart
                        };
                    }
                } else {
                    s.active = false;
                    s.fault = false;
                    s.motor_dir = 0;
                    s.motor_mode = MotorMode::Off;
                }
            }
            // 1005: Motor 2 Velocidades Enrolamentos Separados
            1005 if p.len() >= 7 => {
                let w1 = [
                    final_node_potentials[p[0]],
                    final_node_potentials[p[1]],
                    final_node_potentials[p[2]],
                ];
                let w2 = [
                    final_node_potentials[p[4]],
                    final_node_potentials[p[5]],
                    final_node_potentials[p[6]],
                ];
                let w1_ok = has_three_phases(w1[0], w1[1], w1[2]);
                let w2_ok = has_three_phases(w2[0], w2[1], w2[2]);
                let s = sim.get_mut(item.id);
                if w1_ok && w2_ok {
                    s.active = false;
                    s.fault = true;
                    s.motor_dir = 0;
                    s.motor_mode = MotorMode::Off;
                } else if w1_ok {
                    if brake_blocks {
                        s.active = false;
                        s.motor_dir = 0;
                        s.motor_mode = MotorMode::Braked;
                    } else {
                        s.active = true;
                        s.fault = false;
                        s.motor_dir = if is_positive_sequence(w1[0], w1[1], w1[2]) {
                            1
                        } else {
                            -1
                        };
                        s.motor_mode = MotorMode::LowSpeed;
                    }
                } else if w2_ok {
                    if brake_blocks {
                        s.active = false;
                        s.motor_dir = 0;
                        s.motor_mode = MotorMode::Braked;
                    } else {
                        s.active = true;
                        s.fault = false;
                        s.motor_dir = if is_positive_sequence(w2[0], w2[1], w2[2]) {
                            1
                        } else {
                            -1
                        };
                        s.motor_mode = MotorMode::HighSpeed;
                    }
                } else {
                    s.active = false;
                    s.fault = false;
                    s.motor_dir = 0;
                    s.motor_mode = MotorMode::Off;
                }
            }
            // 1006: Motor CC Ímã Permanente (p[0]=+, p[1]=-)
            1006 if p.len() >= 2 => {
                let pa = final_node_potentials[p[0]];
                let pb = final_node_potentials[p[1]];
                let dir = match (pa, pb) {
                    (Potential::DcPos, Potential::DcNeg) => 1,
                    (Potential::DcNeg, Potential::DcPos) => -1,
                    _ => 0,
                };
                let drv_v = dc_drive_by_comp
                    .get(&comp_id[p[0]])
                    .or_else(|| dc_drive_by_comp.get(&comp_id[p[1]]))
                    .copied()
                    .unwrap_or(1200);
                let s = sim.get_mut(item.id);
                if dir != 0 {
                    if brake_blocks {
                        s.active = false;
                        s.motor_dir = 0;
                        s.motor_mode = MotorMode::Braked;
                    } else {
                        s.active = true;
                        s.fault = false;
                        s.motor_dir = dir;
                        s.motor_mode = MotorMode::DcDrive;
                        s.drive_level_tenths = drv_v.abs() * 2;
                    }
                } else {
                    s.active = false;
                    s.fault = false;
                    s.motor_dir = 0;
                    s.motor_mode = MotorMode::Off;
                }
            }
            // 1007: Motor CC Excitação Independente (A1,A2 = armadura; F1,F2 = campo)
            1007 if p.len() >= 4 => {
                let arm = match (final_node_potentials[p[0]], final_node_potentials[p[1]]) {
                    (Potential::DcPos, Potential::DcNeg) => 1,
                    (Potential::DcNeg, Potential::DcPos) => -1,
                    _ => 0,
                };
                let fld = match (final_node_potentials[p[2]], final_node_potentials[p[3]]) {
                    (Potential::DcPos, Potential::DcNeg) => 1,
                    (Potential::DcNeg, Potential::DcPos) => -1,
                    _ => 0,
                };
                let s = sim.get_mut(item.id);
                if arm != 0 && fld != 0 {
                    if brake_blocks {
                        s.active = false;
                        s.motor_dir = 0;
                        s.motor_mode = MotorMode::Braked;
                    } else {
                        s.active = true;
                        s.fault = false;
                        s.motor_dir = arm * fld;
                        s.motor_mode = MotorMode::DcDrive;
                    }
                } else {
                    s.active = false;
                    s.fault = false;
                    s.motor_dir = 0;
                    s.motor_mode = MotorMode::Off;
                }
            }
            // 1008: Motor Monofásico 4 Fios (U1,U2 = principal; Z1,Z2 = auxiliar)
            1008 if p.len() >= 4 => {
                let u1 = final_node_potentials[p[0]];
                let u2 = final_node_potentials[p[1]];
                let z1 = final_node_potentials[p[2]];
                let z2 = final_node_potentials[p[3]];
                let main_ok = is_ac_diff(u1, u2);
                let aux_ok = is_ac_diff(z1, z2);
                let s = sim.get_mut(item.id);
                if main_ok && aux_ok {
                    if brake_blocks {
                        s.active = false;
                        s.motor_dir = 0;
                        s.motor_mode = MotorMode::Braked;
                    } else {
                        let main_sign =
                            if matches!(u1, Potential::L1 | Potential::L2 | Potential::L3) {
                                1
                            } else {
                                -1
                            };
                        let aux_sign =
                            if matches!(z1, Potential::L1 | Potential::L2 | Potential::L3) {
                                1
                            } else {
                                -1
                            };
                        s.active = true;
                        s.fault = false;
                        s.motor_dir = main_sign * aux_sign;
                        s.motor_mode = MotorMode::Direct;
                    }
                } else {
                    s.active = false;
                    s.fault = false;
                    s.motor_dir = 0;
                    s.motor_mode = MotorMode::Off;
                }
            }
            // 1010: Motor Trifásico como Monofásico (Steinmetz)
            1010 if p.len() >= 3 => {
                let a = final_node_potentials[p[0]];
                let b = final_node_potentials[p[1]];
                let c = final_node_potentials[p[2]];
                let ok = (is_ac_diff(a, b) || is_ac_diff(b, c) || is_ac_diff(a, c))
                    && [a, b, c]
                        .iter()
                        .filter(|pt| !matches!(pt, Potential::None | Potential::PE))
                        .count()
                        >= 2;
                let s = sim.get_mut(item.id);
                if ok {
                    if brake_blocks {
                        s.active = false;
                        s.motor_dir = 0;
                        s.motor_mode = MotorMode::Braked;
                    } else {
                        s.active = true;
                        s.fault = false;
                        s.motor_dir = 1;
                        s.motor_mode = MotorMode::Direct;
                    }
                } else {
                    s.active = false;
                    s.fault = false;
                    s.motor_dir = 0;
                    s.motor_mode = MotorMode::Off;
                }
            }
            // 1011: Motor de Passo Unipolar (A, B, C, D)
            1011 if p.len() >= 4 => {
                let active_phase =
                    (0..4).find(|&ph| final_node_potentials[p[ph]] == Potential::DcPos);
                let s = sim.get_mut(item.id);
                if let Some(ph) = active_phase {
                    advance_stepper_motor_state(s, ph as u8);
                } else {
                    s.active = false;
                    s.motor_dir = 0;
                    s.motor_mode = MotorMode::Off;
                }
            }
            // 1012: Motor de Passo Bipolar (A+, A-, B+, B-)
            1012 if p.len() >= 4 => {
                let ap = final_node_potentials[p[0]];
                let an = final_node_potentials[p[1]];
                let bp = final_node_potentials[p[2]];
                let bn = final_node_potentials[p[3]];
                let active_phase = match ((ap, an), (bp, bn)) {
                    ((Potential::DcPos, Potential::DcNeg), _) => Some(0u8),
                    (_, (Potential::DcPos, Potential::DcNeg)) => Some(1u8),
                    ((Potential::DcNeg, Potential::DcPos), _) => Some(2u8),
                    (_, (Potential::DcNeg, Potential::DcPos)) => Some(3u8),
                    _ => None,
                };
                let s = sim.get_mut(item.id);
                if let Some(ph_u8) = active_phase {
                    advance_stepper_motor_state(s, ph_u8);
                } else {
                    s.active = false;
                    s.motor_dir = 0;
                    s.motor_mode = MotorMode::Off;
                }
            }
            _ => {}
        }
    }
}
