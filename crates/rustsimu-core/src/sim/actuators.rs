//! Motor de simulação para Detectores Industriais (Barra 9: `7500..=7600`)
//! e Atuadores Eletropneumáticos / Lineares Nativos (`10500..=10509` e `10550`).

use std::collections::{HashSet, VecDeque};

use crate::io::{parse_native_actuator_config, NativeValveType};
use crate::model::{Potential, SchematicItem, SimState};
use crate::sim::graph::NetworkGraph;
use crate::sim::solver::has_voltage_diff;

/// Modo elétrico do detector industrial (`DLG 210`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DetectorWiringMode {
    Pnp,
    Npn,
    TwoWire,
}

impl DetectorWiringMode {
    /// Interpreta o modo elétrico salvo em `item.value` / `item.extra_int1`.
    pub fn from_item(item: &SchematicItem) -> Self {
        if matches!(item.tipo, 7594 | 7600) {
            return Self::TwoWire;
        }
        let v = item.value.trim().to_ascii_uppercase();
        if v.contains("NPN") || item.extra_int1 == 1 {
            Self::Npn
        } else if v.contains("2F") || v.contains("2W") || item.extra_int1 == 2 {
            Self::TwoWire
        } else {
            Self::Pnp
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::Pnp => "PNP",
            Self::Npn => "NPN",
            Self::TwoWire => "2F",
        }
    }

    pub fn code_int(self) -> i32 {
        match self {
            Self::Pnp => 0,
            Self::Npn => 1,
            Self::TwoWire => 2,
        }
    }
}

/// Retorna `true` para detectores com contato de saída Normalmente Fechado (NF / NC).
#[inline]
pub fn is_detector_nc(tipo: i32) -> bool {
    matches!(tipo, 7520 | 7526 | 7532 | 7582 | 7588 | 7600)
}

/// Retorna `true` para detectores de 2 fios nativos ou configurados em modo 2 fios (`2F`).
#[inline]
pub fn is_detector_two_wire(item: &SchematicItem) -> bool {
    matches!(item.tipo, 7594 | 7600)
        || (matches!(item.tipo, 7500..=7590)
            && item.tipo != 7551
            && DetectorWiringMode::from_item(item) == DetectorWiringMode::TwoWire)
}

fn normalize_barrier_tag(raw: &str) -> String {
    let up = raw.trim().to_ascii_uppercase();
    for suffix in ["-TX", "-RX", "_TX", "_RX", "TX", "RX", "E", "R"] {
        if up.len() > suffix.len() + 1 && up.ends_with(suffix) {
            return up[..up.len() - suffix.len()].to_string();
        }
    }
    up
}

/// Coleta tags de fins de curso / sensores excitados pela posição atual de atuadores nativos
/// (`10500..=10509` e `10550`), acoplando automaticamente contatos `8012..=8015` e detectores `7500..=7600`.
pub fn collect_native_actuator_sensor_triggers(
    items: &[SchematicItem],
    sim: &SimState,
) -> HashSet<String> {
    let mut triggers = HashSet::new();
    for item in items {
        if !matches!(item.tipo, 10500..=10509 | 10550) {
            continue;
        }
        let cfg = parse_native_actuator_config(item);
        let st = sim.get(item.id);
        let pos = st.actuator_pos_permille.clamp(0, 1000);

        if item.tipo == 10507 {
            if st.vacuum_active && !cfg.fc_extended_tag.is_empty() {
                triggers.insert(cfg.fc_extended_tag.to_ascii_uppercase());
            }
            continue;
        }

        if pos <= 50 && !cfg.fc_retracted_tag.is_empty() {
            triggers.insert(cfg.fc_retracted_tag.to_ascii_uppercase());
        }
        if pos >= 950 && !cfg.fc_extended_tag.is_empty() {
            triggers.insert(cfg.fc_extended_tag.to_ascii_uppercase());
        }
        if !cfg.fc_mid_tag.is_empty() {
            let target_mid = i32::from(cfg.mid_pos_pct.clamp(1, 99)) * 10;
            if (pos - target_mid).abs() <= 50 {
                triggers.insert(cfg.fc_mid_tag.to_ascii_uppercase());
            }
        }
    }
    triggers
}

/// Peça que um vacuostato pode vigiar: a ventosa com gerador `10507` e a ventosa simples `PAV1S`
/// (`Some(true)`), ou o gerador de vácuo `PAV1` (`Some(false)`).
fn vacuum_part(item: &SchematicItem) -> Option<bool> {
    if item.tipo == 10507 {
        return Some(true);
    }
    match crate::sim::fluids::fluidsim_class_of(item).as_deref() {
        Some(crate::pneu::valvulas_ar::VENTOSA) => Some(true),
        Some("PAV1") => Some(false),
        _ => None,
    }
}

/// Verifica se um vacuostato (`7576`/`7588`) vê vácuo: na peça com a mesma TAG (ventosa ou gerador
/// de vácuo) ou, com a TAG de origem (`-P`), na única ventosa da folha (ou no único gerador, se
/// não houver ventosas). Também comuta pela TAG de um pressostato fechado ou de um vínculo.
fn vacuum_coupled_for_detector(
    det_item: &SchematicItem,
    items: &[SchematicItem],
    sim: &SimState,
    auto_triggers: &HashSet<String>,
) -> bool {
    let det_tag = det_item.tag.trim().to_ascii_uppercase();
    if !det_tag.is_empty() && auto_triggers.contains(&det_tag) {
        return true;
    }
    let parts: Vec<(&SchematicItem, bool)> = items
        .iter()
        .filter_map(|i| vacuum_part(i).map(|cup| (i, cup)))
        .collect();
    let vacuum = |i: &SchematicItem| sim.get(i.id).vacuum_active;
    if !det_tag.is_empty()
        && parts
            .iter()
            .any(|(p, _)| p.tag.trim().eq_ignore_ascii_case(&det_tag) && vacuum(p))
    {
        return true;
    }
    if !(det_tag.is_empty() || det_tag == "-P" || det_tag == "P") {
        return false;
    }
    let cups: Vec<_> = parts.iter().filter(|(_, cup)| *cup).collect();
    let only = match cups.as_slice() {
        [one] => Some(one.0),
        [] => match parts.as_slice() {
            [one] => Some(one.0),
            _ => None,
        },
        _ => None,
    };
    only.is_some_and(vacuum)
}

/// Verifica se uma barreira fotoelétrica receptora (`7553`) recebe feixe de um emissor `7551` energizado.
fn barrier_beam_received(
    rx_item: &SchematicItem,
    items: &[SchematicItem],
    emitters_active: &HashSet<i32>,
) -> bool {
    let emitters: Vec<&SchematicItem> = items.iter().filter(|i| i.tipo == 7551).collect();
    if emitters.is_empty() {
        return false;
    }
    let rx_norm = normalize_barrier_tag(&rx_item.tag);
    for tx in &emitters {
        if !emitters_active.contains(&tx.id) {
            continue;
        }
        if emitters.len() == 1 {
            return true;
        }
        let tx_norm = normalize_barrier_tag(&tx.tag);
        if !rx_norm.is_empty() && rx_norm == tx_norm {
            return true;
        }
    }
    false
}

/// Atualiza o estado físico (`sensor_triggered`) de todos os detectores (`7500..=7600`) antes da malha de condução.
pub fn refresh_detector_triggers(
    items: &[SchematicItem],
    sim: &mut SimState,
    auto_triggers: &HashSet<String>,
) {
    for item in items {
        if !matches!(item.tipo, 7500..=7600) {
            continue;
        }
        let tag = item.tag.trim().to_ascii_uppercase();
        let manual = sim.get(item.id).manual_latched;
        let coupled = match item.tipo {
            7576 | 7588 => vacuum_coupled_for_detector(item, items, sim, auto_triggers),
            7551 => false,
            _ => !tag.is_empty() && auto_triggers.contains(&tag),
        };
        let triggered = if item.tipo == 7551 {
            manual
        } else {
            manual || coupled
        };
        let st = sim.get_mut(item.id);
        st.sensor_triggered = triggered;
        if is_detector_two_wire(item) {
            st.active = triggered;
        }
    }
}

/// Atualiza estágios de saída 3-fios (`PNP` / `NPN`) e emissor `7551` durante a propagação BFS.
/// Retorna `true` se injetou novo potencial na fila BFS.
pub fn update_detectors_in_cascade<F>(
    items: &[SchematicItem],
    sim: &mut SimState,
    network: &NetworkGraph,
    node_potentials: &mut [Potential],
    queue: &mut VecDeque<usize>,
    auto_triggers: &HashSet<String>,
    mut inject_fn: F,
) where
    F: FnMut(&mut [Potential], &mut VecDeque<usize>, usize, Potential),
{
    let mut emitters_active = HashSet::new();

    // 1. Avaliar emissores fotoelétricos de barreira (`7551`)
    for (idx, item) in items.iter().enumerate() {
        if item.tipo != 7551 {
            continue;
        }
        let Some(p) = network.item_pin_nodes.get(&idx) else {
            continue;
        };
        if p.len() < 2 {
            continue;
        }
        let powered = has_voltage_diff(node_potentials[p[0]], node_potentials[p[1]]);
        let blocked = sim.get(item.id).manual_latched;
        let emitting = powered && !blocked;
        let st = sim.get_mut(item.id);
        st.active = emitting;
        st.sensor_triggered = emitting;
        if emitting {
            emitters_active.insert(item.id);
        }
    }

    // 2. Avaliar detectores 3-fios (`7500..=7590`, exceto 7551 e modo 2F)
    for (idx, item) in items.iter().enumerate() {
        if !matches!(item.tipo, 7500..=7590) || item.tipo == 7551 || is_detector_two_wire(item) {
            continue;
        }
        let Some(p) = network.item_pin_nodes.get(&idx) else {
            continue;
        };
        if p.len() < 3 {
            continue;
        }
        let pot_pos = node_potentials[p[0]];
        let pot_neg = node_potentials[p[1]];
        let powered = has_voltage_diff(pot_pos, pot_neg);

        let tag = item.tag.trim().to_ascii_uppercase();
        let manual = sim.get(item.id).manual_latched;
        let triggered = match item.tipo {
            7553 => manual || barrier_beam_received(item, items, &emitters_active),
            7576 | 7588 => manual || vacuum_coupled_for_detector(item, items, sim, auto_triggers),
            _ => manual || (!tag.is_empty() && auto_triggers.contains(&tag)),
        };

        let is_nc = is_detector_nc(item.tipo);
        let output_conducting = powered && if is_nc { !triggered } else { triggered };
        let mode = DetectorWiringMode::from_item(item);

        let st = sim.get_mut(item.id);
        st.sensor_triggered = triggered;
        st.active = output_conducting;
        st.potential = if powered { pot_pos } else { Potential::None };

        if output_conducting {
            let out_pot = match mode {
                DetectorWiringMode::Pnp | DetectorWiringMode::TwoWire => pot_pos,
                DetectorWiringMode::Npn => pot_neg,
            };
            inject_fn(node_potentials, queue, p[2], out_pot);
        }
    }
}

/// Há ar comprimido na via 1 de um atuador com eletroválvula embutida, no último passo dos fluidos.
/// A via 1 é o primeiro borne depois dos elétricos. Óleo, ou ar e óleo misturados, não contam.
fn air_on_port_1(
    items: &[SchematicItem],
    item: &SchematicItem,
    sim: &SimState,
    network: &NetworkGraph,
    pins: &[usize],
) -> bool {
    let Some(&node) = crate::pneu::atuadores::bornes_eletricos(item.tipo).and_then(|n| pins.get(n))
    else {
        return false;
    };
    let motor = &sim.fluids;
    let n = node as u32;
    let oil_tube = network
        .wire_nodes
        .iter()
        .any(|&(i, a, b)| items[i].is_oil_tube() && (a == node || b == node));
    motor.pressao_kpa(n) > 0
        && !oil_tube
        && !motor.nos_oleo.contains(&n)
        && !motor.nos_misturados.contains(&n)
}

/// Atualiza as ventosas depois de propagar o ar, antes de ler os vacuostatos: o ejetor embutido de
/// 10507 só faz vácuo com o solenoide ligado e ar comprimido na via 1.
pub(super) fn update_suction_cups(
    items: &[SchematicItem],
    sim: &mut SimState,
    network: &NetworkGraph,
) -> bool {
    let mut changed = false;
    for (idx, item) in items.iter().enumerate().filter(|(_, i)| i.tipo == 10507) {
        let pins = network
            .item_pin_nodes
            .get(&idx)
            .map(|v| v.as_slice())
            .unwrap_or(&[]);
        let vacuum =
            sim.get(item.id).valve_spool > 0 && air_on_port_1(items, item, sim, network, pins);
        let st = sim.get_mut(item.id);
        changed |= st.vacuum_active != vacuum;
        st.vacuum_active = vacuum;
        st.active = vacuum;
        st.actuator_pos_permille = if vacuum { 1000 } else { 0 };
    }
    changed
}

/// Avança cinemática, válvulas direcionais integradas e atuador linear (`10550`)
/// durante o passo `dt_ms`. Retorna `true` se o cruzamento de fim de curso mudou algum sensor/estado.
pub fn step_native_actuators(
    items: &[SchematicItem],
    sim: &mut SimState,
    network: &NetworkGraph,
    node_potentials: &[Potential],
    energized_coils: &HashSet<String>,
    dt_ms: u64,
) -> bool {
    let mut changed = false;

    for (idx, item) in items.iter().enumerate() {
        if !matches!(item.tipo, 10500..=10509 | 10550) {
            continue;
        }
        let cfg = parse_native_actuator_config(item);
        let p = network
            .item_pin_nodes
            .get(&idx)
            .map(|v| v.as_slice())
            .unwrap_or(&[]);

        if item.tipo == 10550 {
            let adv_wired =
                p.len() >= 3 && has_voltage_diff(node_potentials[p[0]], node_potentials[p[2]]);
            let ret_wired =
                p.len() >= 3 && has_voltage_diff(node_potentials[p[1]], node_potentials[p[2]]);
            let adv_tag = !cfg.coil_advance_tag.is_empty()
                && energized_coils.contains(&cfg.coil_advance_tag.to_ascii_uppercase());
            let ret_tag = !cfg.coil_retract_tag.is_empty()
                && energized_coils.contains(&cfg.coil_retract_tag.to_ascii_uppercase());

            let adv = adv_wired || adv_tag;
            let ret = ret_wired || ret_tag;

            let old_pos = sim.get(item.id).actuator_pos_permille.clamp(0, 1000);
            let mut new_pos = old_pos;
            let dir: i8 = if adv && !ret {
                if old_pos < 1000 {
                    let delta = ((dt_ms as i32) * i32::from(cfg.advance_speed_pct) / 50)
                        .max(if dt_ms > 0 { 1 } else { 0 });
                    new_pos = (old_pos + delta).min(1000);
                }
                1
            } else if ret && !adv {
                if old_pos > 0 {
                    let delta = ((dt_ms as i32) * i32::from(cfg.retract_speed_pct) / 50)
                        .max(if dt_ms > 0 { 1 } else { 0 });
                    new_pos = (old_pos - delta).max(0);
                }
                -1
            } else {
                0
            };

            let crossed_limit = (old_pos > 50 && new_pos <= 50)
                || (old_pos <= 50 && new_pos > 50)
                || (old_pos < 950 && new_pos >= 950)
                || (old_pos >= 950 && new_pos < 950)
                || {
                    let m = i32::from(cfg.mid_pos_pct) * 10;
                    ((old_pos - m).abs() > 50) != ((new_pos - m).abs() > 50)
                };
            if crossed_limit {
                changed = true;
            }

            let st = sim.get_mut(item.id);
            st.actuator_pos_permille = new_pos;
            st.motor_dir = if (dir > 0 && old_pos < 1000) || (dir < 0 && old_pos > 0) {
                dir
            } else {
                0
            };
            st.valve_spool = dir;
            st.active = adv ^ ret;
            st.potential = if adv_wired {
                node_potentials[p[0]]
            } else if ret_wired {
                node_potentials[p[1]]
            } else {
                Potential::None
            };
            continue;
        }

        // Atuadores eletropneumáticos nativos (`10500..=10509`): os bornes elétricos vêm primeiro,
        // as vias de ar a seguir.
        let solenoids = crate::pneu::atuadores::bornes_eletricos(item.tipo).unwrap_or(0) / 2;
        let y1_wired = solenoids >= 1
            && p.len() >= 2
            && has_voltage_diff(node_potentials[p[0]], node_potentials[p[1]]);
        let y2_wired = solenoids >= 2
            && p.len() >= 4
            && has_voltage_diff(node_potentials[p[2]], node_potentials[p[3]]);
        let air = air_on_port_1(items, item, sim, network, p);
        let y1_tag = !cfg.coil_advance_tag.is_empty()
            && energized_coils.contains(&cfg.coil_advance_tag.to_ascii_uppercase());
        let y2_tag = !cfg.coil_retract_tag.is_empty()
            && energized_coils.contains(&cfg.coil_retract_tag.to_ascii_uppercase());

        let y1 = y1_wired || y1_tag;
        let y2 = y2_wired || y2_tag;

        let prev_spool = sim.get(item.id).valve_spool;
        let bistable_spool = |prev: i8| -> i8 {
            if y1 && !y2 {
                1
            } else if (y2 && !y1) || prev == 0 {
                -1
            } else {
                prev
            }
        };
        let spool: i8 = match cfg.valve_type {
            NativeValveType::Direct | NativeValveType::Valve32 | NativeValveType::Valve52Mono => {
                if y1 {
                    1
                } else {
                    -1
                }
            }
            NativeValveType::Valve42 => {
                let has_second_solenoid = solenoids >= 2 || !cfg.coil_retract_tag.is_empty();
                if has_second_solenoid {
                    bistable_spool(prev_spool)
                } else if y1 {
                    1
                } else {
                    -1
                }
            }
            NativeValveType::Valve52Bi => bistable_spool(prev_spool),
            NativeValveType::Valve53Closed | NativeValveType::Valve53Exhaust => {
                if y1 && !y2 {
                    1
                } else if y2 && !y1 {
                    -1
                } else {
                    0
                }
            }
        };

        if item.tipo == 10507 {
            // Comando do ejetor integrado. A sucção é resolvida no passo de fluidos.
            let st = sim.get_mut(item.id);
            st.valve_spool = spool;
            st.potential = if y1_wired {
                node_potentials[p[0]]
            } else {
                Potential::None
            };
            continue;
        }

        if item.tipo == 10509 {
            // Motor pneumático reversível contínuo: sem ar na via 1 não roda.
            let turning = if air { spool } else { 0 };
            let st = sim.get_mut(item.id);
            let old_dir = st.motor_dir;
            st.valve_spool = spool;
            st.motor_dir = turning;
            st.active = turning != 0;
            if turning != 0 && dt_ms > 0 {
                let speed = if turning > 0 {
                    cfg.advance_speed_pct
                } else {
                    cfg.retract_speed_pct
                };
                let step_deg = ((dt_ms as i32) * i32::from(speed) / 20).max(1);
                st.stepper_angle_tenths =
                    (st.stepper_angle_tenths + i32::from(turning) * step_deg).rem_euclid(3600);
                st.actuator_pos_permille = (st.stepper_angle_tenths * 1000) / 3600;
            }
            if old_dir != turning {
                changed = true;
            }
            continue;
        }

        // Em 10501 (avanço por mola), energizar Y1 recua o cilindro (`0`); desenergizado avança (`1000`).
        let effective_motion = if item.tipo == 10501 { -spool } else { spool };
        // Sem ar na via 1 só a mola mexe: recua o 10500 e avança o 10501. O resto fica parado.
        let spring = match item.tipo {
            10500 => -1,
            10501 => 1,
            _ => 0,
        };
        let effective_motion = if air || effective_motion == spring {
            effective_motion
        } else {
            0
        };
        let old_pos = sim.get(item.id).actuator_pos_permille.clamp(0, 1000);

        let new_pos = if effective_motion > 0 {
            let delta = ((dt_ms as i32) * i32::from(cfg.advance_speed_pct) / 50)
                .max(if dt_ms > 0 { 1 } else { 0 });
            (old_pos + delta).min(1000)
        } else if effective_motion < 0 {
            let delta = ((dt_ms as i32) * i32::from(cfg.retract_speed_pct) / 50)
                .max(if dt_ms > 0 { 1 } else { 0 });
            (old_pos - delta).max(0)
        } else {
            old_pos
        };

        let crossed_limit = (old_pos > 50 && new_pos <= 50)
            || (old_pos <= 50 && new_pos > 50)
            || (old_pos < 950 && new_pos >= 950)
            || (old_pos >= 950 && new_pos < 950)
            || {
                let m = i32::from(cfg.mid_pos_pct) * 10;
                ((old_pos - m).abs() > 50) != ((new_pos - m).abs() > 50)
            };
        if crossed_limit {
            changed = true;
        }

        let st = sim.get_mut(item.id);
        st.valve_spool = spool;
        st.actuator_pos_permille = new_pos;
        st.motor_dir = if effective_motion > 0 && new_pos < 1000 {
            1
        } else if effective_motion < 0 && new_pos > 0 {
            -1
        } else {
            0
        };
        st.active = y1 || y2 || spool > 0;
        st.potential = if y1_wired {
            node_potentials[p[0]]
        } else if y2_wired {
            node_potentials[p[2]]
        } else {
            Potential::None
        };
    }

    changed
}
