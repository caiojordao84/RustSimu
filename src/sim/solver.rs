use std::collections::{HashMap, HashSet, VecDeque};

use crate::canonical::CanonicalKind;
use crate::model::{MotorMode, Potential, SchematicDocument, SchematicItem, SimState};
use crate::sim::cache::NetworkCache;
use crate::sim::graph::NetworkGraph;
use crate::sim::rules::{
    detect_and_trip_protective_devices, detect_and_trip_rcd_earth_leakage, is_fuse,
    is_qet_connector_or_terminal, is_qet_load, is_qet_source_dc_pos, is_qet_source_ground,
    is_qet_splitter_or_passive, is_qet_switch_or_button,
};
use crate::sim::timers::{
    advance_timers, collect_initial_timers, weekly_timer_is_on, ActiveTimers,
};

/// Verifica se dois potenciais formam uma diferença de tensão CA válida (exclui CC e sem tensão).
#[inline]
fn is_ac_diff(p1: Potential, p2: Potential) -> bool {
    has_voltage_diff(p1, p2)
        && !matches!(p1, Potential::DcPos | Potential::DcNeg)
        && !matches!(p2, Potential::DcPos | Potential::DcNeg)
}

fn split_interlock_pair(raw: &str) -> Option<(String, String)> {
    let trimmed = raw.trim();
    for sep in ['/', ',', ';', ' '] {
        if let Some((a, b)) = trimmed.split_once(sep) {
            let ta = a.trim().to_ascii_uppercase();
            let tb = b.trim().to_ascii_uppercase();
            if !ta.is_empty() && !tb.is_empty() && ta != tb {
                return Some((ta, tb));
            }
        }
    }
    None
}

fn compute_interlock_pairs(items: &[SchematicItem]) -> Vec<(String, String)> {
    let mut pairs = Vec::new();
    for item in items {
        if item.tipo != 2009 {
            continue;
        }
        if let Some(pair) = split_interlock_pair(&item.tag) {
            pairs.push(pair);
            continue;
        }
        let p0 = item.pins[0].trim().to_ascii_uppercase();
        let p1 = item.pins[1].trim().to_ascii_uppercase();
        if !p0.is_empty() && !p1.is_empty() && p0 != p1 {
            pairs.push((p0, p1));
            continue;
        }
        let mut left: Option<(i64, String)> = None;
        let mut right: Option<(i64, String)> = None;
        let mut nearest: Vec<(i64, String)> = Vec::new();
        for other in items {
            if !matches!(other.tipo, 2000 | 2001 | 2002 | 2006 | 2008) {
                continue;
            }
            let ot = other.tag.trim().to_ascii_uppercase();
            if ot.is_empty() {
                continue;
            }
            let dx = other.x1 - item.x1;
            let dy = (other.y1 - item.y1).abs();
            if dy <= 36 && dx.abs() <= 90 {
                let d2 = (dx as i64) * (dx as i64) + (dy as i64) * (dy as i64);
                nearest.push((d2, ot.clone()));
                if dx <= 0 && left.as_ref().is_none_or(|(bd, _)| d2 < *bd) {
                    left = Some((d2, ot.clone()));
                } else if dx > 0 && right.as_ref().is_none_or(|(bd, _)| d2 < *bd) {
                    right = Some((d2, ot));
                }
            }
        }
        if let (Some((_, la)), Some((_, rb))) = (left, right) {
            if la != rb {
                pairs.push((la, rb));
                continue;
            }
        }
        nearest.sort_by_key(|(d, _)| *d);
        if let Some((_, first)) = nearest.first() {
            if let Some((_, second)) = nearest.iter().find(|(_, t)| t != first) {
                pairs.push((first.clone(), second.clone()));
            }
        }
    }
    pairs
}

/// Verifica se dois potenciais formam uma diferença de tensão válida para acionar bobinas, lâmpadas ou motores 1~.
pub fn has_voltage_diff(p1: Potential, p2: Potential) -> bool {
    if p1 == p2
        || !p1.is_energized()
        || !p2.is_energized()
        || p1 == Potential::ShortCircuit
        || p2 == Potential::ShortCircuit
        || p1 == Potential::PE
        || p2 == Potential::PE
    {
        return false;
    }
    matches!(
        (p1, p2),
        (Potential::L1 | Potential::L2 | Potential::L3, Potential::N)
            | (Potential::N, Potential::L1 | Potential::L2 | Potential::L3)
            | (
                Potential::L1 | Potential::L2 | Potential::L3,
                Potential::L1 | Potential::L2 | Potential::L3
            )
            | (Potential::DcPos, Potential::DcNeg)
            | (Potential::DcNeg, Potential::DcPos)
    )
}

/// Contexto de estado compartilhado entre múltiplas folhas de um mesmo projeto.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ExternalSimContext {
    pub coils: HashSet<String>,
    pub ton_triggered: HashSet<String>,
    pub tof_triggered: HashSet<String>,
    pub ton_tof_triggered: HashSet<String>,
    pub flasher_triggered: HashSet<String>,
    pub thermal_faults: HashSet<String>,
    pub cross_sheet_potentials: HashMap<String, Potential>,
}

/// Resolve a cascata instantânea de relés, contatores e chaves até atingir o ponto fixo de estabilidade elétrica (máx 32 iterações).
pub fn resolve_cascade(
    items: &[SchematicItem],
    sim: &mut SimState,
    network: &NetworkGraph,
    coils: &mut HashSet<String>,
    ton_trig: &HashSet<String>,
    tof_trig: &HashSet<String>,
) -> (Vec<Potential>, Vec<Vec<usize>>) {
    let timers = ActiveTimers {
        ton_triggered: ton_trig.clone(),
        tof_triggered: tof_trig.clone(),
        ..Default::default()
    };
    resolve_cascade_inner(items, sim, network, coils, &timers, None)
}

fn resolve_cascade_inner(
    items: &[SchematicItem],
    sim: &mut SimState,
    network: &NetworkGraph,
    coils: &mut HashSet<String>,
    timers: &ActiveTimers,
    ext: Option<&ExternalSimContext>,
) -> (Vec<Potential>, Vec<Vec<usize>>) {
    let num_nodes = network.num_nodes();
    let mut last_potentials = vec![Potential::None; num_nodes];
    let mut last_adj = network.base_adj.clone();

    let ton_trig = &timers.ton_triggered;
    let tof_trig = &timers.tof_triggered;
    let ton_tof_trig = &timers.ton_tof_triggered;
    let flasher_trig = &timers.flasher_triggered;
    let external_coils = ext.map(|e| &e.coils);
    let external_thermal_faults = ext.map(|e| &e.thermal_faults);
    let cross_sheet_potentials = ext.map(|e| &e.cross_sheet_potentials);

    let interlock_pairs = compute_interlock_pairs(items);
    let initially_closed: HashSet<String> = items
        .iter()
        .filter(|i| matches!(i.tipo, 2000 | 2001 | 2002 | 2006 | 2008) && sim.get(i.id).active)
        .filter_map(|i| {
            let t = i.tag.trim().to_ascii_uppercase();
            if t.is_empty() {
                None
            } else {
                Some(t)
            }
        })
        .collect();
    let auto_triggers = crate::sim::actuators::collect_native_actuator_sensor_triggers(items, sim);

    // Grafo dirigido de diodos (3016): p[0]=Anodo -> p[1]=Catodo
    let mut diode_map: HashMap<usize, Vec<(usize, bool)>> = HashMap::new();
    for (idx, item) in items.iter().enumerate() {
        if item.tipo == 3016 {
            if let Some(p) = network.item_pin_nodes.get(&idx) {
                if p.len() >= 2 {
                    diode_map.entry(p[0]).or_default().push((p[1], true));
                    diode_map.entry(p[1]).or_default().push((p[0], false));
                }
            }
        }
    }

    let mut plc_vars: HashMap<String, bool> = HashMap::new();
    for pass in 0..32 {
        crate::sim::ladder::sync_logic_vars_from_state(items, sim, coils, &auto_triggers);
        for (k, &v) in &plc_vars {
            sim.logic_vars.insert(k.clone(), v);
        }
        let mut breakers_active: HashSet<String> = HashSet::new();
        if let Some(ext_tf) = external_thermal_faults {
            breakers_active.extend(ext_tf.iter().cloned());
        }
        for item in items {
            let tag = item.tag.trim().to_uppercase();
            if !tag.is_empty() {
                let s = sim.get(item.id);
                match item.tipo {
                    5000..=5004 if !s.manual_latched => {
                        breakers_active.insert(tag);
                    }
                    2003..=2005 | 2007 | 5005..=5009 | 6000..=6014 | 8000..=8034 | 9044 | 9045
                        if s.manual_latched =>
                    {
                        breakers_active.insert(tag);
                    }
                    _ => {}
                }
            }
        }

        let mut interlocked_blocked: HashSet<String> = HashSet::new();
        for (a, b) in &interlock_pairs {
            let want_a = coils.contains(a)
                || ton_trig.contains(a)
                || flasher_trig.contains(a)
                || breakers_active.contains(a);
            let want_b = coils.contains(b)
                || ton_trig.contains(b)
                || flasher_trig.contains(b)
                || breakers_active.contains(b);
            if want_a && want_b {
                if initially_closed.contains(b) && !initially_closed.contains(a) {
                    interlocked_blocked.insert(a.clone());
                } else {
                    interlocked_blocked.insert(b.clone());
                }
            } else if want_a {
                interlocked_blocked.insert(b.clone());
            } else if want_b {
                interlocked_blocked.insert(a.clone());
            }
        }

        crate::sim::actuators::refresh_detector_triggers(items, sim, &auto_triggers);
        for item in items {
            let tag = item.tag.trim().to_uppercase();
            let s = sim.get_mut(item.id);
            match item.tipo {
                // Fusíveis simples 5000..=5004: conduzem por padrão (manual_latched == false)
                5000..=5004 => {
                    s.active = !s.manual_latched;
                }
                // Contatos auxiliares de relé térmico (8016 NA, 8017 NF, 8018 NA+NF, 8019 CON):
                // Ativam se manuseados manualmente OU se o relé térmico pai tripou (breakers_active)
                8016..=8019 => {
                    s.active =
                        s.manual_latched || (!tag.is_empty() && breakers_active.contains(&tag));
                }
                // Fins de curso mecânicos (8012..=8015): acionamento manual OU por atuador nativo com mesmo tag
                8012..=8015 => {
                    s.active =
                        s.manual_latched || (!tag.is_empty() && auto_triggers.contains(&tag));
                }
                // Contatos Ladder exclusivos (10050 NA, 10051 NF, 10052 |P|, 10053 |N|, 10092 First Scan)
                10050..=10053 | 10092 => {}
                // Disjuntores, fusíveis seccionadores, interruptores, botões, emergências e seletoras
                2003
                | 2004
                | 2005
                | 2007
                | 5005..=5009
                | 6000..=6014
                | 8000..=8011
                | 8020..=8023
                | 8030..=8034
                | 9044
                | 9045 => {
                    s.active = s.manual_latched;
                }
                // Contatores de potência e contatos auxiliares instantâneos (respeitando intertravamento 2009)
                2000 | 2001 | 2002 | 2006 | 2008 | 7000..=7003 => {
                    let blocked = !tag.is_empty() && interlocked_blocked.contains(&tag);
                    s.active = !blocked
                        && !tag.is_empty()
                        && (coils.contains(&tag)
                            || ton_trig.contains(&tag)
                            || flasher_trig.contains(&tag)
                            || breakers_active.contains(&tag));
                }
                // Contatos temporizados On-Delay (TON: 7004..=7007)
                7004..=7007 => {
                    s.active = !tag.is_empty() && ton_trig.contains(&tag);
                }
                // Contatos temporizados Off-Delay (TOF: 7008..=7011)
                7008..=7011 => {
                    s.active = !tag.is_empty() && tof_trig.contains(&tag);
                }
                // Contatos temporizados TON+TOF (7012..=7015)
                7012..=7015 => {
                    s.active = !tag.is_empty() && ton_tof_trig.contains(&tag);
                }
                _ => {
                    if let Some(qet_type) = item.symbol_id_or_slug() {
                        let kind_opt =
                            crate::canonical::global_dictionary().and_then(|d| d.kind(qet_type));
                        if let Some(k) = kind_opt {
                            match k {
                                CanonicalKind::MomentaryButton
                                | CanonicalKind::LatchingSwitch
                                | CanonicalKind::SelectorSwitch
                                | CanonicalKind::EmergencyStop
                                | CanonicalKind::LimitSwitch
                                | CanonicalKind::CircuitBreaker
                                | CanonicalKind::Disconnector => {
                                    s.active = s.manual_latched;
                                }
                                CanonicalKind::Fuse => {
                                    s.active = !s.manual_latched;
                                }
                                _ => {}
                            }
                        } else if is_qet_switch_or_button(qet_type) {
                            s.active = s.manual_latched;
                        } else if is_fuse(item) {
                            s.active = !s.manual_latched;
                        }
                    }
                }
            }
        }

        for item in items {
            if matches!(item.tipo, 10050..=10053 | 10092) {
                let conducts = crate::sim::ladder::ladder_contact_conducts(item, sim);
                sim.get_mut(item.id).active = conducts;
            }
        }

        let mut adj = network.base_adj.clone();
        crate::sim::plc::connect_plc_relay_outputs(items, sim, network, &mut adj);
        for (idx, item) in items.iter().enumerate() {
            let Some(p) = network.item_pin_nodes.get(&idx) else {
                continue;
            };
            let mut connect_pair = |a: usize, b: usize| {
                if a < p.len() && b < p.len() {
                    adj[p[a]].push(p[b]);
                    adj[p[b]].push(p[a]);
                }
            };

            let s = sim.get(item.id);
            match item.tipo {
                // Elementos 1P NA (fecham quando active == true) e bornes 1P (4011, 4012)
                4011 | 4012 => {
                    connect_pair(0, 1);
                }
                5000 | 5005 | 6000 | 6010 | 2006 | 2007 | 7000 | 7004 | 7008 | 7012 | 8000
                | 8004 | 8008 | 8012 | 8016 | 8031 => {
                    if s.active {
                        connect_pair(0, 1);
                    }
                }
                // Elementos 1P NF (conduzem quando active == false)
                7001 | 7005 | 7009 | 7013 | 8001 | 8005 | 8009 | 8013 | 8017 | 8030 | 8033
                | 8034 => {
                    if !s.active {
                        connect_pair(0, 1);
                    }
                }
                // Contato duplo 4 terminais NA+NF (pino 0-2 é NF 11-12/95-96; pino 1-3 é NA 13-14/97-98)
                7002 | 7006 | 7010 | 7014 | 8002 | 8006 | 8010 | 8014 | 8018 | 8032 => {
                    if !s.active {
                        connect_pair(0, 2);
                    } else {
                        connect_pair(1, 3);
                    }
                }
                // Botão / Contato Comutador CON 3 terminais SPDT (pino 0 comum; pino 1 NF; pino 2 NA)
                7003 | 7007 | 7011 | 7015 | 8003 | 8007 | 8011 | 8015 | 8019 => {
                    if !s.active {
                        connect_pair(0, 1);
                    } else {
                        connect_pair(0, 2);
                    }
                }
                // Chave Seletora 3 Posições (I-0-II): pos 1 fecha polo 0-2; pos 2 fecha polo 1-3
                8020 => {
                    if s.switch_pos == 1 || (s.switch_pos == 0 && s.manual_latched) {
                        connect_pair(0, 2);
                    } else if s.switch_pos == 2 {
                        connect_pair(1, 3);
                    }
                }
                // Chave Seletora 3 Posições (I-II-III): pos 1/2/3 fecha polos 0-3, 1-4, 2-5
                8021 => match s.switch_pos {
                    1 => connect_pair(0, 3),
                    2 => connect_pair(1, 4),
                    3 => connect_pair(2, 5),
                    0 if s.manual_latched => {
                        connect_pair(0, 3);
                        connect_pair(1, 4);
                    }
                    _ => {}
                },
                // Chave Inversora / Crossover: em repouso direto (0-2 e 1-3), em ativo cruzado (0-3 e 1-2)
                8022 => {
                    if !s.active {
                        connect_pair(0, 2);
                        connect_pair(1, 3);
                    } else {
                        connect_pair(0, 3);
                        connect_pair(1, 2);
                    }
                }
                // Bornes multipolares 2P, 3P, 4P sempre conduzem entrada->saída
                4015 => {
                    connect_pair(0, 2);
                    connect_pair(1, 3);
                }
                4016 => {
                    connect_pair(0, 3);
                    connect_pair(1, 4);
                    connect_pair(2, 5);
                }
                4017 => {
                    connect_pair(0, 4);
                    connect_pair(1, 5);
                    connect_pair(2, 6);
                    connect_pair(3, 7);
                }
                // Elementos Bipolares 2P / I+N (1-2, 3-4 / N-N)
                2000 | 2003 | 5001 | 5002 | 5006 | 5007 | 6001 | 6002 | 6005 | 6008 | 6011 => {
                    if s.active {
                        connect_pair(0, 2);
                        connect_pair(1, 3);
                    }
                }
                // Elementos Tripolares 3P (1-2, 3-4, 5-6)
                5003 | 5008 | 6003 | 6009 | 2001 | 2004 | 2008 => {
                    if s.active {
                        connect_pair(0, 3);
                        connect_pair(1, 4);
                        connect_pair(2, 5);
                    }
                }
                // Elementos Tetrapolares 4P / IIIN (N-N, 1-2, 3-4, 5-6 / 7-8)
                2002 | 2005 | 5004 | 5009 | 6004 | 6006 | 6012 => {
                    if s.active {
                        connect_pair(0, 4);
                        connect_pair(1, 5);
                        connect_pair(2, 6);
                        connect_pair(3, 7);
                    }
                }
                // DPS IN (6013) / IIIN (6014): se acionado manualmente (sobretensão), descarrega L -> PE
                6013 => {
                    if s.manual_latched {
                        connect_pair(0, 2);
                    }
                }
                6014 => {
                    if s.manual_latched {
                        connect_pair(0, 4);
                    }
                }
                // Relé térmico 3P: bimetais principais conduzem nos polos 1-2, 3-4, 5-6
                6007 => {
                    connect_pair(0, 3);
                    connect_pair(1, 4);
                    connect_pair(2, 5);
                }
                // Resistências de potência (1P / 3P)
                1050 => {
                    connect_pair(0, 1);
                }
                1051 => {
                    connect_pair(0, 3);
                    connect_pair(1, 4);
                    connect_pair(2, 5);
                }
                // IGA + POP (9044 2P, 9045 4P)
                9044 => {
                    if s.active {
                        connect_pair(0, 2);
                        connect_pair(1, 3);
                    }
                }
                9045 => {
                    if s.active {
                        connect_pair(0, 4);
                        connect_pair(1, 5);
                        connect_pair(2, 6);
                        connect_pair(3, 7);
                    }
                }
                // Relés de Estado Sólido (SSR) e Eletrônicos SPST/SPDT/Módulo 1CH
                1070 | 1071 | 1074 => {
                    if s.active {
                        connect_pair(2, 3);
                    }
                }
                1072 => {
                    if s.active {
                        connect_pair(2, 5);
                        connect_pair(3, 6);
                        connect_pair(4, 7);
                    }
                }
                1073 => {
                    if !s.fault {
                        if s.motor_dir == 1 {
                            connect_pair(3, 6);
                            connect_pair(4, 7);
                            connect_pair(5, 8);
                        } else if s.motor_dir == -1 {
                            connect_pair(3, 8);
                            connect_pair(4, 7);
                            connect_pair(5, 6);
                        }
                    }
                }
                1075 => {
                    if s.active {
                        connect_pair(2, 4);
                    } else {
                        connect_pair(2, 3);
                    }
                }
                1076 => {
                    if s.active {
                        connect_pair(3, 4);
                    } else {
                        connect_pair(3, 5);
                    }
                }
                // Supervisores de Falta / Sequência de Fase (9040..=9043)
                9040 | 9042 => {
                    if s.active {
                        connect_pair(4, 6);
                    } else {
                        connect_pair(4, 5);
                    }
                }
                9041 | 9043 => {
                    if s.active {
                        connect_pair(3, 5);
                    } else {
                        connect_pair(3, 4);
                    }
                }
                // Detectores 2 fios nativos (7594 NA, 7600 NF) ou 3 fios configurados em modo "2F"
                7594 => {
                    if s.active {
                        connect_pair(0, 1);
                    }
                }
                7600 => {
                    if !s.active {
                        connect_pair(0, 1);
                    }
                }
                7500..=7590
                    if item.tipo != 7551 && crate::sim::actuators::is_detector_two_wire(item) =>
                {
                    let conduct = if crate::sim::actuators::is_detector_nc(item.tipo) {
                        !s.active
                    } else {
                        s.active
                    };
                    if conduct {
                        connect_pair(0, 1);
                    }
                }
                // Contatos Ladder exclusivos (10050..=10053, 10092)
                10050..=10053 | 10092 => {
                    if s.active {
                        connect_pair(0, 1);
                    }
                }
                _ => {
                    if let Some(qet_type) = item.symbol_id_or_slug() {
                        let kind_opt =
                            crate::canonical::global_dictionary().and_then(|d| d.kind(qet_type));
                        if let Some(k) = kind_opt {
                            match k {
                                CanonicalKind::MomentaryButton
                                | CanonicalKind::LatchingSwitch
                                | CanonicalKind::SelectorSwitch
                                | CanonicalKind::EmergencyStop
                                | CanonicalKind::LimitSwitch
                                | CanonicalKind::CircuitBreaker
                                | CanonicalKind::Disconnector => {
                                    if s.manual_latched {
                                        for i in 0..p.len() {
                                            for j in (i + 1)..p.len() {
                                                connect_pair(i, j);
                                            }
                                        }
                                    }
                                }
                                CanonicalKind::Fuse => {
                                    if !s.manual_latched {
                                        for i in 0..p.len() {
                                            for j in (i + 1)..p.len() {
                                                connect_pair(i, j);
                                            }
                                        }
                                    }
                                }
                                CanonicalKind::Passive => {
                                    for i in 0..p.len() {
                                        for j in (i + 1)..p.len() {
                                            connect_pair(i, j);
                                        }
                                    }
                                }
                                CanonicalKind::PressureSwitch => {
                                    // Borne de ar (0) isolado; contato NA nos pinos 1–2 (13-14 / A1-A2).
                                    if s.active && p.len() >= 3 {
                                        connect_pair(1, 2);
                                    }
                                }
                                CanonicalKind::Connector | CanonicalKind::Terminal
                                    if p.len() == 2 =>
                                {
                                    connect_pair(0, 1);
                                }
                                _ => {}
                            }
                        } else if is_qet_switch_or_button(qet_type) {
                            if s.manual_latched {
                                for i in 0..p.len() {
                                    for j in (i + 1)..p.len() {
                                        connect_pair(i, j);
                                    }
                                }
                            }
                        } else if is_fuse(item) {
                            if !s.manual_latched {
                                for i in 0..p.len() {
                                    for j in (i + 1)..p.len() {
                                        connect_pair(i, j);
                                    }
                                }
                            }
                        } else if is_qet_splitter_or_passive(qet_type) {
                            for i in 0..p.len() {
                                for j in (i + 1)..p.len() {
                                    connect_pair(i, j);
                                }
                            }
                        } else if is_qet_connector_or_terminal(qet_type) && p.len() == 2 {
                            connect_pair(0, 1);
                        }
                    }
                }
            }
        }

        // Injeção de fontes de alimentação e propagação BFS
        let mut node_potentials = vec![Potential::None; num_nodes];
        let mut queue = VecDeque::new();

        fn inject_source(
            node_potentials: &mut [Potential],
            queue: &mut VecDeque<usize>,
            node: usize,
            pot: Potential,
        ) {
            if node_potentials[node] == Potential::None {
                node_potentials[node] = pot;
                queue.push_back(node);
            } else if node_potentials[node] != pot
                && node_potentials[node] != Potential::ShortCircuit
                && pot != Potential::PE
                && node_potentials[node] != Potential::PE
            {
                node_potentials[node] = Potential::ShortCircuit;
                queue.push_back(node);
            }
        }

        for (idx, item) in items.iter().enumerate() {
            let Some(p) = network.item_pin_nodes.get(&idx) else {
                continue;
            };
            match item.tipo {
                3000 if !p.is_empty() => {
                    inject_source(&mut node_potentials, &mut queue, p[0], Potential::L1)
                }
                3001 if !p.is_empty() => {
                    inject_source(&mut node_potentials, &mut queue, p[0], Potential::N)
                }
                3002 if !p.is_empty() => {
                    inject_source(&mut node_potentials, &mut queue, p[0], Potential::PE)
                }
                3003 if p.len() >= 2 => {
                    inject_source(&mut node_potentials, &mut queue, p[0], Potential::L1);
                    inject_source(&mut node_potentials, &mut queue, p[1], Potential::N);
                }
                3004 if p.len() >= 3 => {
                    inject_source(&mut node_potentials, &mut queue, p[0], Potential::L1);
                    inject_source(&mut node_potentials, &mut queue, p[1], Potential::L2);
                    inject_source(&mut node_potentials, &mut queue, p[2], Potential::L3);
                }
                3005 if p.len() >= 4 => {
                    inject_source(&mut node_potentials, &mut queue, p[0], Potential::L1);
                    inject_source(&mut node_potentials, &mut queue, p[1], Potential::L2);
                    inject_source(&mut node_potentials, &mut queue, p[2], Potential::L3);
                    inject_source(&mut node_potentials, &mut queue, p[3], Potential::PE);
                }
                3006 if p.len() >= 4 => {
                    inject_source(&mut node_potentials, &mut queue, p[0], Potential::L1);
                    inject_source(&mut node_potentials, &mut queue, p[1], Potential::L2);
                    inject_source(&mut node_potentials, &mut queue, p[2], Potential::L3);
                    inject_source(&mut node_potentials, &mut queue, p[3], Potential::N);
                }
                3007 if p.len() >= 5 => {
                    inject_source(&mut node_potentials, &mut queue, p[0], Potential::L1);
                    inject_source(&mut node_potentials, &mut queue, p[1], Potential::L2);
                    inject_source(&mut node_potentials, &mut queue, p[2], Potential::L3);
                    inject_source(&mut node_potentials, &mut queue, p[3], Potential::N);
                    inject_source(&mut node_potentials, &mut queue, p[4], Potential::PE);
                }
                3008 if !p.is_empty() => {
                    inject_source(&mut node_potentials, &mut queue, p[0], Potential::DcPos)
                }
                3009 if !p.is_empty() => {
                    inject_source(&mut node_potentials, &mut queue, p[0], Potential::DcNeg)
                }
                3010 | 3019 if p.len() >= 2 => {
                    inject_source(&mut node_potentials, &mut queue, p[0], Potential::DcPos);
                    inject_source(&mut node_potentials, &mut queue, p[1], Potential::DcNeg);
                }
                3011 if p.len() >= 3 => {
                    inject_source(&mut node_potentials, &mut queue, p[0], Potential::L1);
                    inject_source(&mut node_potentials, &mut queue, p[1], Potential::N);
                    inject_source(&mut node_potentials, &mut queue, p[2], Potential::PE);
                }
                3015 if !p.is_empty() => {
                    inject_source(&mut node_potentials, &mut queue, p[0], Potential::PE)
                }
                _ => {
                    if let Some(qet_type) = item.symbol_id_or_slug() {
                        let kind_opt =
                            crate::canonical::global_dictionary().and_then(|d| d.kind(qet_type));
                        if let Some(k) = kind_opt {
                            if k == CanonicalKind::Source {
                                if p.len() >= 2 {
                                    inject_source(
                                        &mut node_potentials,
                                        &mut queue,
                                        p[0],
                                        Potential::DcNeg,
                                    );
                                    inject_source(
                                        &mut node_potentials,
                                        &mut queue,
                                        p[1],
                                        Potential::DcPos,
                                    );
                                } else if !p.is_empty() {
                                    inject_source(
                                        &mut node_potentials,
                                        &mut queue,
                                        p[0],
                                        Potential::DcPos,
                                    );
                                }
                            }
                        } else {
                            // Fallback legado para símbolos antigos sem cadastro canônico
                            let l = qet_type.to_ascii_lowercase();
                            if is_qet_source_dc_pos(qet_type) {
                                if p.len() >= 2 {
                                    inject_source(
                                        &mut node_potentials,
                                        &mut queue,
                                        p[0],
                                        Potential::DcNeg,
                                    );
                                    inject_source(
                                        &mut node_potentials,
                                        &mut queue,
                                        p[1],
                                        Potential::DcPos,
                                    );
                                } else if !p.is_empty() {
                                    inject_source(
                                        &mut node_potentials,
                                        &mut queue,
                                        p[0],
                                        Potential::DcPos,
                                    );
                                }
                            } else if is_qet_source_ground(qet_type) {
                                for &pin_node in p {
                                    inject_source(
                                        &mut node_potentials,
                                        &mut queue,
                                        pin_node,
                                        Potential::DcNeg,
                                    );
                                }
                            } else if l.contains("coming_arrow") {
                                let pot = if item.y1 >= 600 {
                                    Potential::DcNeg
                                } else {
                                    Potential::DcPos
                                };
                                for &pin_node in p {
                                    inject_source(&mut node_potentials, &mut queue, pin_node, pot);
                                }
                            } else if (l.contains("going_arrow") && item.y1 >= 600)
                                || (l.contains("horn_switch") && sim.get(item.id).manual_latched)
                            {
                                for &pin_node in p {
                                    inject_source(
                                        &mut node_potentials,
                                        &mut queue,
                                        pin_node,
                                        Potential::DcNeg,
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }

        if let Some(ext_pots) = cross_sheet_potentials {
            for item in items {
                if matches!(item.tipo, 4013 | 4014) {
                    let tag = item.tag.trim().to_ascii_uppercase();
                    if !tag.is_empty() {
                        if let Some(&pot) = ext_pots.get(&tag) {
                            if pot != Potential::None {
                                if let Some(node) = network.node_at(item.x1, item.y1) {
                                    inject_source(&mut node_potentials, &mut queue, node, pot);
                                }
                            }
                        }
                    }
                }
            }
        }

        crate::sim::logic::inject_logic_sources(
            items,
            sim,
            network,
            &mut node_potentials,
            &mut queue,
            inject_source,
        );
        let mut settled_gates: HashSet<i32> = HashSet::new();

        for _round in 0..16 {
            while let Some(u) = queue.pop_front() {
                let pot = node_potentials[u];
                for &v in &adj[u] {
                    inject_source(&mut node_potentials, &mut queue, v, pot);
                }
                if let Some(d_edges) = diode_map.get(&u) {
                    for &(v, forward) in d_edges {
                        let allowed = if forward {
                            matches!(
                                pot,
                                Potential::DcPos | Potential::L1 | Potential::L2 | Potential::L3
                            )
                        } else {
                            matches!(pot, Potential::DcNeg | Potential::N)
                        };
                        if allowed {
                            inject_source(&mut node_potentials, &mut queue, v, pot);
                        }
                    }
                }
            }

            // Conversores e isoladores galvânicos (Transformadores 3012/3017, Retificador 3013, Fontes 3014/3018)
            for (idx, item) in items.iter().enumerate() {
                let Some(p) = network.item_pin_nodes.get(&idx) else {
                    continue;
                };
                match item.tipo {
                    3012 if p.len() >= 4 => {
                        if is_ac_diff(node_potentials[p[0]], node_potentials[p[1]]) {
                            inject_source(&mut node_potentials, &mut queue, p[2], Potential::L1);
                            inject_source(&mut node_potentials, &mut queue, p[3], Potential::N);
                        }
                    }
                    3017 if p.len() >= 6 => {
                        let [pa, pb, pc] = [
                            node_potentials[p[0]],
                            node_potentials[p[1]],
                            node_potentials[p[2]],
                        ];
                        if [pa, pb, pc].contains(&Potential::L1)
                            && [pa, pb, pc].contains(&Potential::L2)
                            && [pa, pb, pc].contains(&Potential::L3)
                        {
                            inject_source(&mut node_potentials, &mut queue, p[3], pa);
                            inject_source(&mut node_potentials, &mut queue, p[4], pb);
                            inject_source(&mut node_potentials, &mut queue, p[5], pc);
                        }
                    }
                    3013 if p.len() >= 4 => {
                        if is_ac_diff(node_potentials[p[0]], node_potentials[p[1]]) {
                            inject_source(&mut node_potentials, &mut queue, p[2], Potential::DcPos);
                            inject_source(&mut node_potentials, &mut queue, p[3], Potential::DcNeg);
                        }
                    }
                    3014 if p.len() >= 5 => {
                        if is_ac_diff(node_potentials[p[0]], node_potentials[p[1]]) {
                            inject_source(&mut node_potentials, &mut queue, p[3], Potential::DcPos);
                            inject_source(&mut node_potentials, &mut queue, p[4], Potential::DcNeg);
                        }
                    }
                    3018 if p.len() >= 6 => {
                        let [pa, pb, pc] = [
                            node_potentials[p[0]],
                            node_potentials[p[1]],
                            node_potentials[p[2]],
                        ];
                        if crate::sim::drives::has_three_phases(pa, pb, pc) {
                            inject_source(&mut node_potentials, &mut queue, p[4], Potential::DcPos);
                            inject_source(&mut node_potentials, &mut queue, p[5], Potential::DcNeg);
                        }
                    }
                    // 1052: Autotransformador Trifásico (estrela K-L-M fechada excita U2-V2-W2)
                    1052 if p.len() >= 9 => {
                        let [pa, pb, pc] = [
                            node_potentials[p[0]],
                            node_potentials[p[1]],
                            node_potentials[p[2]],
                        ];
                        if crate::sim::drives::has_three_phases(pa, pb, pc) {
                            let mut seen = vec![false; num_nodes];
                            let mut q = VecDeque::new();
                            seen[p[6]] = true;
                            q.push_back(p[6]);
                            while let Some(u) = q.pop_front() {
                                for &v in &adj[u] {
                                    if !seen[v] {
                                        seen[v] = true;
                                        q.push_back(v);
                                    }
                                }
                            }
                            if seen[p[7]] && seen[p[8]] {
                                inject_source(&mut node_potentials, &mut queue, p[3], pa);
                                inject_source(&mut node_potentials, &mut queue, p[4], pb);
                                inject_source(&mut node_potentials, &mut queue, p[5], pc);
                            }
                        }
                    }
                    // 1053: Soft-Starter CA (saída U-V-W quando rampa ativa > 0%)
                    1053 if p.len() >= 6 => {
                        let [pa, pb, pc] = [
                            node_potentials[p[0]],
                            node_potentials[p[1]],
                            node_potentials[p[2]],
                        ];
                        let st = sim.get(item.id);
                        if crate::sim::drives::has_three_phases(pa, pb, pc)
                            && st.drive_level_tenths > 0
                        {
                            inject_source(&mut node_potentials, &mut queue, p[3], pa);
                            inject_source(&mut node_potentials, &mut queue, p[4], pb);
                            inject_source(&mut node_potentials, &mut queue, p[5], pc);
                        }
                    }
                    // 1054 / 1055: Variador de Frequência VFD CA (sintetiza saída U-V-W com reversão eletrônica)
                    1054 | 1055 if p.len() >= 6 => {
                        let powered = if item.tipo == 1054 {
                            is_ac_diff(node_potentials[p[0]], node_potentials[p[1]])
                        } else {
                            crate::sim::drives::has_three_phases(
                                node_potentials[p[0]],
                                node_potentials[p[1]],
                                node_potentials[p[2]],
                            )
                        };
                        let st = sim.get(item.id);
                        if powered && st.drive_level_tenths > 0 && st.motor_dir != 0 {
                            let (o2, o3) = if st.motor_dir > 0 {
                                (Potential::L2, Potential::L3)
                            } else {
                                (Potential::L3, Potential::L2)
                            };
                            inject_source(&mut node_potentials, &mut queue, p[3], Potential::L1);
                            inject_source(&mut node_potentials, &mut queue, p[4], o2);
                            inject_source(&mut node_potentials, &mut queue, p[5], o3);
                        }
                    }
                    // 1057..=1060: Variadores CC 2Q / 4Q (saída A+, A-, F+, F-)
                    1057..=1060 if p.len() >= 6 => {
                        let is_3ph = matches!(item.tipo, 1059 | 1060);
                        let powered = if is_3ph {
                            crate::sim::drives::has_three_phases(
                                node_potentials[p[0]],
                                node_potentials[p[1]],
                                node_potentials[p[2]],
                            )
                        } else {
                            is_ac_diff(node_potentials[p[0]], node_potentials[p[1]])
                        };
                        if powered {
                            let base = if is_3ph { 3 } else { 2 };
                            if p.len() >= base + 4 {
                                inject_source(
                                    &mut node_potentials,
                                    &mut queue,
                                    p[base + 2],
                                    Potential::DcPos,
                                );
                                inject_source(
                                    &mut node_potentials,
                                    &mut queue,
                                    p[base + 3],
                                    Potential::DcNeg,
                                );
                                let st = sim.get(item.id);
                                if st.drive_level_tenths > 0 {
                                    inject_source(
                                        &mut node_potentials,
                                        &mut queue,
                                        p[base],
                                        Potential::DcPos,
                                    );
                                    inject_source(
                                        &mut node_potentials,
                                        &mut queue,
                                        p[base + 1],
                                        Potential::DcNeg,
                                    );
                                } else if st.drive_level_tenths < 0 {
                                    inject_source(
                                        &mut node_potentials,
                                        &mut queue,
                                        p[base],
                                        Potential::DcNeg,
                                    );
                                    inject_source(
                                        &mut node_potentials,
                                        &mut queue,
                                        p[base + 1],
                                        Potential::DcPos,
                                    );
                                }
                            }
                        }
                    }
                    // 1065: Driver Motor de Passo Unipolar (saídas A, B, C, D)
                    1065 if p.len() >= 8 => {
                        if has_voltage_diff(node_potentials[p[0]], node_potentials[p[1]]) {
                            let st = sim.get(item.id);
                            let ph_pin = 4 + (st.stepper_phase % 4) as usize;
                            inject_source(
                                &mut node_potentials,
                                &mut queue,
                                p[ph_pin],
                                Potential::DcPos,
                            );
                        }
                    }
                    // 1066 / 1067: Drivers Motor de Passo Bipolar (saídas A+, A-, B+, B-)
                    1066 | 1067
                        if p.len() >= 8
                            && has_voltage_diff(node_potentials[p[0]], node_potentials[p[1]]) =>
                    {
                        let (pa, pot_a, pb, pot_b) = match sim.get(item.id).stepper_phase % 4 {
                            0 => (p[4], Potential::DcPos, p[5], Potential::DcNeg),
                            1 => (p[6], Potential::DcPos, p[7], Potential::DcNeg),
                            2 => (p[4], Potential::DcNeg, p[5], Potential::DcPos),
                            _ => (p[6], Potential::DcNeg, p[7], Potential::DcPos),
                        };
                        inject_source(&mut node_potentials, &mut queue, pa, pot_a);
                        inject_source(&mut node_potentials, &mut queue, pb, pot_b);
                    }
                    _ => {}
                }
            }

            crate::sim::actuators::update_detectors_in_cascade(
                items,
                sim,
                network,
                &mut node_potentials,
                &mut queue,
                &auto_triggers,
                inject_source,
            );
            for (pin_node, pot) in crate::sim::plc::collect_plc_output_injections(
                items,
                sim,
                network,
                &node_potentials,
            ) {
                inject_source(&mut node_potentials, &mut queue, pin_node, pot);
            }

            if !queue.is_empty() {
                continue;
            }

            let (gates_progressed, gate_inj) =
                crate::sim::logic::evaluate_combinational_gates_level(
                    items,
                    sim,
                    network,
                    &adj,
                    &node_potentials,
                    &mut settled_gates,
                );
            for (pin_node, pot) in gate_inj {
                inject_source(&mut node_potentials, &mut queue, pin_node, pot);
            }

            if !gates_progressed && queue.is_empty() {
                break;
            }
        }

        let mut next_coils = HashSet::new();
        for (idx, item) in items.iter().enumerate() {
            let Some(p) = network.item_pin_nodes.get(&idx) else {
                continue;
            };
            match item.tipo {
                9000 | 9003 if p.len() >= 2 => {
                    let energized = has_voltage_diff(node_potentials[p[0]], node_potentials[p[1]]);
                    let s = sim.get_mut(item.id);
                    s.active = energized;
                    s.potential = if energized {
                        node_potentials[p[0]]
                    } else {
                        Potential::None
                    };
                    let tag = item.tag.trim().to_uppercase();
                    if energized && !tag.is_empty() {
                        next_coils.insert(tag);
                    }
                }
                9001 if p.len() >= 2 => {
                    let set_in = has_voltage_diff(node_potentials[p[0]], node_potentials[p[1]]);
                    let reset_in = p.len() >= 4
                        && has_voltage_diff(node_potentials[p[2]], node_potentials[p[3]]);
                    let s = sim.get_mut(item.id);
                    if reset_in {
                        s.latched_coil = false;
                    } else if set_in {
                        s.latched_coil = true;
                    }
                    s.active = s.latched_coil;
                    s.potential = if set_in {
                        node_potentials[p[0]]
                    } else {
                        Potential::None
                    };
                    let tag = item.tag.trim().to_uppercase();
                    if s.active && !tag.is_empty() {
                        next_coils.insert(tag);
                    }
                }
                9002 if p.len() >= 2 => {
                    let s = sim.get_mut(item.id);
                    s.active = s.latched_coil;
                    s.potential = if has_voltage_diff(node_potentials[p[0]], node_potentials[p[1]])
                    {
                        node_potentials[p[0]]
                    } else {
                        Potential::None
                    };
                    let tag = item.tag.trim().to_uppercase();
                    if s.active && !tag.is_empty() {
                        next_coils.insert(tag);
                    }
                }
                9014 if p.len() >= 2 => {
                    let wired =
                        !network.base_adj[p[0]].is_empty() || !network.base_adj[p[1]].is_empty();
                    let powered = if wired {
                        has_voltage_diff(node_potentials[p[0]], node_potentials[p[1]])
                    } else {
                        true
                    };
                    let on = powered && weekly_timer_is_on(item, sim.sim_clock_minutes);
                    let s = sim.get_mut(item.id);
                    s.active = on;
                    s.potential = if wired
                        && has_voltage_diff(node_potentials[p[0]], node_potentials[p[1]])
                    {
                        node_potentials[p[0]]
                    } else {
                        Potential::None
                    };
                    let tag = item.tag.trim().to_uppercase();
                    if on && !tag.is_empty() {
                        next_coils.insert(tag);
                    }
                }
                9016 if p.len() >= 2 => {
                    let preset = item.value.trim().parse::<u32>().unwrap_or(5).max(1);
                    let s = sim.get_mut(item.id);
                    s.active = s.counter_value >= preset;
                    s.potential = if has_voltage_diff(node_potentials[p[0]], node_potentials[p[1]])
                    {
                        node_potentials[p[0]]
                    } else {
                        Potential::None
                    };
                    let tag = item.tag.trim().to_uppercase();
                    if s.active && !tag.is_empty() {
                        next_coils.insert(tag);
                    }
                }
                9004 | 9005 | 9006 | 9007 | 9008 | 9009 | 9010 | 9011 | 9012 | 9013 | 9015
                    if p.len() >= 2 =>
                {
                    let powered = has_voltage_diff(node_potentials[p[0]], node_potentials[p[1]]);
                    let s = sim.get_mut(item.id);
                    s.active = powered;
                    s.potential = if powered {
                        node_potentials[p[0]]
                    } else {
                        Potential::None
                    };
                }
                3012..=3014 if p.len() >= 2 => {
                    let powered = is_ac_diff(node_potentials[p[0]], node_potentials[p[1]]);
                    sim.get_mut(item.id).active = powered;
                }
                3017 | 3018 if p.len() >= 3 => {
                    let [pa, pb, pc] = [
                        node_potentials[p[0]],
                        node_potentials[p[1]],
                        node_potentials[p[2]],
                    ];
                    sim.get_mut(item.id).active = [pa, pb, pc].contains(&Potential::L1)
                        && [pa, pb, pc].contains(&Potential::L2)
                        && [pa, pb, pc].contains(&Potential::L3);
                }
                3020 if p.len() >= 3 => {
                    let powered = has_voltage_diff(node_potentials[p[0]], node_potentials[p[2]]);
                    sim.get_mut(item.id).active = powered;
                }
                _ => {
                    if let Some(qet_type) = item.symbol_id_or_slug() {
                        let kind_opt =
                            crate::canonical::global_dictionary().and_then(|d| d.kind(qet_type));
                        let is_load = if let Some(k) = kind_opt {
                            matches!(
                                k,
                                CanonicalKind::Motor
                                    | CanonicalKind::Lamp
                                    | CanonicalKind::Load
                                    | CanonicalKind::RelayCoil
                            )
                        } else {
                            is_qet_load(qet_type)
                        };
                        if is_load {
                            let l = qet_type.to_ascii_lowercase();
                            let powered = if l.contains("starter") && p.len() >= 3 {
                                let has_neg =
                                    p.iter().any(|&n| node_potentials[n] == Potential::DcNeg);
                                let pos_count = p
                                    .iter()
                                    .filter(|&&n| node_potentials[n] == Potential::DcPos)
                                    .count();
                                has_neg && pos_count >= 2
                            } else {
                                let mut diff = false;
                                for i in 0..p.len() {
                                    for j in (i + 1)..p.len() {
                                        if has_voltage_diff(
                                            node_potentials[p[i]],
                                            node_potentials[p[j]],
                                        ) {
                                            diff = true;
                                            break;
                                        }
                                    }
                                    if diff {
                                        break;
                                    }
                                }
                                diff
                            };
                            let s = sim.get_mut(item.id);
                            s.active = powered;
                            if powered {
                                s.motor_dir = 1;
                            } else {
                                s.motor_dir = 0;
                            }
                        }
                    }
                }
            }
        }

        let relays_changed = crate::sim::drives::update_electronic_and_phase_relays(
            items,
            sim,
            network,
            &node_potentials,
            &mut next_coils,
        );
        let ladder_changed = crate::sim::ladder::evaluate_ladder_coils(
            items,
            sim,
            network,
            &node_potentials,
            &mut next_coils,
        );
        let plc_changed = crate::sim::plc::sample_plc_inputs_and_sync_tables(
            items,
            sim,
            network,
            &node_potentials,
            &mut plc_vars,
        );
        for (k, &v) in &sim.set_reset_vars {
            if v {
                next_coils.insert(k.clone());
            }
        }
        for it in items {
            if it.tipo == 10103 && sim.get(it.id).active {
                let up = it.tag.trim().to_ascii_uppercase();
                if !up.is_empty() {
                    next_coils.insert(crate::sim::ladder::normalize_var_key(&up));
                    next_coils.insert(up);
                }
            }
        }

        if let Some(ext_c) = external_coils {
            next_coils.extend(ext_c.iter().cloned());
        }
        last_potentials = node_potentials;
        last_adj = adj;
        if next_coils == *coils && !relays_changed && !ladder_changed && !plc_changed && pass >= 1 {
            break;
        }
        *coils = next_coils;
    }

    (last_potentials, last_adj)
}

/// Executa um passo da simulação elétrica e de comando (`dt_ms` milissegundos) utilizando o `SimState` da folha.
pub fn step_simulation(doc: &mut SchematicDocument, dt_ms: u64) {
    step_simulation_state(&doc.items, &mut doc.sim, dt_ms);
}

/// Executa um passo da simulação elétrica e de comando (`dt_ms` milissegundos) de forma totalmente desacoplada,
/// mantendo a lista de elementos `items` estritamente imutável (somente leitura) e aplicando todas as mutações no `SimState`.
/// Utiliza cache topológico da rede para evitar reconstruções $O(N^2)$ a cada tick.
pub fn step_simulation_state(items: &[SchematicItem], sim: &mut SimState, dt_ms: u64) {
    step_simulation_state_with_context(items, sim, dt_ms, None);
}

/// Executa um passo de simulação recebendo contexto opcional compartilhado de outras folhas do projeto.
pub fn step_simulation_state_with_context(
    items: &[SchematicItem],
    sim: &mut SimState,
    dt_ms: u64,
    ext: Option<&ExternalSimContext>,
) {
    let network = NetworkCache::get_or_build(items, sim);
    let num_nodes = network.num_nodes();

    if network.is_empty() {
        // Atualiza estado base dos componentes e zera bobinas, motores e lâmpadas sem fiação
        for item in items {
            let s = sim.get_mut(item.id);
            s.potential = Potential::None;
            match item.tipo {
                5000..=5004 => {
                    s.active = !s.manual_latched;
                }
                2003
                | 2004
                | 2005
                | 2007
                | 5005..=5009
                | 6000..=6014
                | 8000..=8034
                | 9044
                | 9045 => {
                    s.active = s.manual_latched;
                }
                // Motores
                1000..=1012 => {
                    s.active = false;
                    s.fault = false;
                    s.motor_dir = 0;
                    s.motor_mode = MotorMode::Off;
                }
                // Detectores Barra 9 sem rede wired
                7500..=7600 => {
                    let trig = s.manual_latched;
                    s.sensor_triggered = trig;
                    s.active = if crate::sim::actuators::is_detector_two_wire(item) {
                        trig
                    } else {
                        false
                    };
                }
                // Atuadores pneumáticos/lineares nativos sem rede wired
                10500..=10509 | 10550 => {
                    s.active = false;
                    s.motor_dir = 0;
                    s.valve_spool = 0;
                    s.vacuum_active = false;
                }
                // Lógica Digital, Ladder e GRAFCET sem rede wired
                10086 => {
                    s.active = s.manual_latched;
                    s.logic_out = if s.active { 1 } else { 0 };
                }
                10090 => {
                    let d = (s.counter_value % 10) as u8;
                    s.logic_out = d;
                    s.active = d > 0;
                }
                10000..=10112 => {}
                // Bobinas, contatores, temporizadores, drives, SSR e relés eletrônicos
                1053..=1076
                | 2000..=2002
                | 2006
                | 2008
                | 2009
                | 7000..=7015
                | 9004..=9016
                | 9040..=9043 => {
                    s.active = false;
                    s.timer_elapsed_ms = 0;
                }
                _ => {
                    if let Some(qet_type) = item.symbol_id_or_slug() {
                        let kind_opt =
                            crate::canonical::global_dictionary().and_then(|d| d.kind(qet_type));
                        if let Some(k) = kind_opt {
                            match k {
                                CanonicalKind::MomentaryButton
                                | CanonicalKind::LatchingSwitch
                                | CanonicalKind::SelectorSwitch
                                | CanonicalKind::EmergencyStop
                                | CanonicalKind::LimitSwitch
                                | CanonicalKind::CircuitBreaker
                                | CanonicalKind::Disconnector => {
                                    s.active = s.manual_latched;
                                }
                                CanonicalKind::Fuse => {
                                    s.active = !s.manual_latched;
                                }
                                _ => {
                                    s.active = false;
                                    s.motor_dir = 0;
                                }
                            }
                        } else if is_qet_switch_or_button(qet_type) {
                            s.active = s.manual_latched;
                        } else if is_fuse(item) {
                            s.active = !s.manual_latched;
                        } else {
                            s.active = false;
                            s.motor_dir = 0;
                        }
                    } else {
                        s.active = false;
                    }
                }
            }
        }
        crate::sim::ladder::sync_logic_vars_from_state(
            items,
            sim,
            &HashSet::new(),
            &HashSet::new(),
        );
        sim.prev_logic_vars = sim.logic_vars.clone();
        sim.sim_tick_count = sim.sim_tick_count.saturating_add(1);
        return;
    }

    // Inicializa estado de bobinas e temporizadores ativos no início do passo
    let mut energized_coils: HashSet<String> = HashSet::new();
    for (k, &v) in &sim.set_reset_vars {
        if v {
            energized_coils.insert(k.clone());
        }
    }
    for it in items {
        if it.tipo == 10103 && sim.get(it.id).active {
            let up = it.tag.trim().to_ascii_uppercase();
            if !up.is_empty() {
                energized_coils.insert(crate::sim::ladder::normalize_var_key(&up));
                energized_coils.insert(up);
            }
        }
    }
    let mut active_timers = collect_initial_timers(items, sim);

    for item in items {
        let tag = item.tag.trim().to_uppercase();
        if tag.is_empty() {
            continue;
        }
        let s = sim.get(item.id);
        match item.tipo {
            9000 | 9003 if s.active => {
                energized_coils.insert(tag);
            }
            9001 | 9002 if s.latched_coil => {
                energized_coils.insert(tag);
            }
            9014 if s.active => {
                energized_coils.insert(tag);
            }
            9016 => {
                let preset = item.value.trim().parse::<u32>().unwrap_or(5).max(1);
                if s.counter_value >= preset {
                    energized_coils.insert(tag);
                }
            }
            _ => {}
        }
    }

    if let Some(ext_ctx) = ext {
        energized_coils.extend(ext_ctx.coils.iter().cloned());
        active_timers
            .ton_triggered
            .extend(ext_ctx.ton_triggered.iter().cloned());
        active_timers
            .tof_triggered
            .extend(ext_ctx.tof_triggered.iter().cloned());
        active_timers
            .ton_tof_triggered
            .extend(ext_ctx.ton_tof_triggered.iter().cloned());
        active_timers
            .flasher_triggered
            .extend(ext_ctx.flasher_triggered.iter().cloned());
    }

    // Passo A: Resolve a cascata de relés para o estado atual
    let (mut final_node_potentials, mut final_adj) = resolve_cascade_inner(
        items,
        sim,
        &network,
        &mut energized_coils,
        &active_timers,
        ext,
    );

    // Passo A.1: Detecção de Curto-Circuito e Fuga à Terra (DR 6005/6006)
    let tripped_sc = detect_and_trip_protective_devices(
        items,
        sim,
        &network.item_pin_nodes,
        &final_node_potentials,
    );
    let tripped_rcd =
        detect_and_trip_rcd_earth_leakage(items, sim, &network, &final_adj, &final_node_potentials);
    if tripped_sc || tripped_rcd {
        let (pots2, adj2) = resolve_cascade_inner(
            items,
            sim,
            &network,
            &mut energized_coils,
            &active_timers,
            ext,
        );
        final_node_potentials = pots2;
        final_adj = adj2;
    }

    // Passo A.2: Atualização por borda de subida única no tick para Telerruptor (9002) e Contador (9016)
    let mut edge_changed = false;
    for (idx, item) in items.iter().enumerate() {
        let Some(p) = network.item_pin_nodes.get(&idx) else {
            continue;
        };
        match item.tipo {
            9002 if p.len() >= 2 => {
                let inp =
                    has_voltage_diff(final_node_potentials[p[0]], final_node_potentials[p[1]]);
                let s = sim.get_mut(item.id);
                if inp && !s.prev_input {
                    s.latched_coil = !s.latched_coil;
                    s.active = s.latched_coil;
                    edge_changed = true;
                }
                s.prev_input = inp;
            }
            9016 if p.len() >= 2 => {
                let pulse_in =
                    has_voltage_diff(final_node_potentials[p[0]], final_node_potentials[p[1]]);
                let reset_in = p.len() >= 4
                    && has_voltage_diff(final_node_potentials[p[2]], final_node_potentials[p[3]]);
                let preset = item.value.trim().parse::<u32>().unwrap_or(5).max(1);
                let s = sim.get_mut(item.id);
                if reset_in {
                    if s.counter_value != 0 {
                        s.counter_value = 0;
                        edge_changed = true;
                    }
                } else if pulse_in && !s.prev_input {
                    s.counter_value = s.counter_value.saturating_add(1);
                    edge_changed = true;
                }
                s.prev_input = pulse_in;
                let now_active = s.counter_value >= preset;
                if s.active != now_active {
                    s.active = now_active;
                    edge_changed = true;
                }
            }
            _ => {}
        }
    }
    if edge_changed {
        for item in items {
            let tag = item.tag.trim().to_uppercase();
            if tag.is_empty() {
                continue;
            }
            match item.tipo {
                9002 => {
                    if sim.get(item.id).latched_coil {
                        energized_coils.insert(tag);
                    } else {
                        energized_coils.remove(&tag);
                    }
                }
                9016 => {
                    let preset = item.value.trim().parse::<u32>().unwrap_or(5).max(1);
                    if sim.get(item.id).counter_value >= preset {
                        energized_coils.insert(tag);
                    } else {
                        energized_coils.remove(&tag);
                    }
                }
                _ => {}
            }
        }
        let (pots_edge, adj_edge) = resolve_cascade_inner(
            items,
            sim,
            &network,
            &mut energized_coils,
            &active_timers,
            ext,
        );
        final_node_potentials = pots_edge;
        final_adj = adj_edge;
    }

    // Passo B: Avança temporizadores (`9004..=9015`), rampas de Soft-Starter/VFDs, drivers de passo e atuadores nativos
    let timers_changed = advance_timers(items, sim, dt_ms, &mut active_timers);
    let drives_changed = crate::sim::drives::update_drives_and_steppers_step(
        items,
        sim,
        &network,
        &final_node_potentials,
        dt_ms,
    );
    let actuators_changed = crate::sim::actuators::step_native_actuators(
        items,
        sim,
        &network,
        &final_node_potentials,
        &energized_coils,
        dt_ms,
    );
    let logic_seq_changed = crate::sim::logic::step_sequential_logic(
        items,
        sim,
        &network,
        &final_node_potentials,
        dt_ms,
    );
    let auto_for_grafcet =
        crate::sim::actuators::collect_native_actuator_sensor_triggers(items, sim);
    crate::sim::ladder::sync_logic_vars_from_state(items, sim, &energized_coils, &auto_for_grafcet);
    let grafcet_changed =
        crate::sim::grafcet::step_grafcet(items, sim, &network, &mut energized_coils, dt_ms);
    if timers_changed || drives_changed || actuators_changed || logic_seq_changed || grafcet_changed
    {
        let (pots2, adj2) = resolve_cascade_inner(
            items,
            sim,
            &network,
            &mut energized_coils,
            &active_timers,
            ext,
        );
        final_node_potentials = pots2;
        final_adj = adj2;

        let tripped_sc2 = detect_and_trip_protective_devices(
            items,
            sim,
            &network.item_pin_nodes,
            &final_node_potentials,
        );
        let tripped_rcd2 = detect_and_trip_rcd_earth_leakage(
            items,
            sim,
            &network,
            &final_adj,
            &final_node_potentials,
        );
        if tripped_sc2 || tripped_rcd2 {
            let (pots3, adj3) = resolve_cascade_inner(
                items,
                sim,
                &network,
                &mut energized_coils,
                &active_timers,
                ext,
            );
            final_node_potentials = pots3;
            final_adj = adj3;
        }
    }

    // Calcula componentes conexos do grafo `final_adj` para verificar fechamento em Estrela (W2-U2-V2 em ponte)
    let mut comp_id = vec![usize::MAX; num_nodes];
    let mut current_cid = 0;
    for start in 0..num_nodes {
        if comp_id[start] == usize::MAX {
            let mut stack = vec![start];
            comp_id[start] = current_cid;
            while let Some(u) = stack.pop() {
                for &v in &final_adj[u] {
                    if comp_id[v] == usize::MAX {
                        comp_id[v] = current_cid;
                        stack.push(v);
                    }
                }
            }
            current_cid += 1;
        }
    }

    // Avalia estado final de todos os motores (1000, 1001, 1002)
    for (idx, item) in items.iter().enumerate() {
        let Some(p) = network.item_pin_nodes.get(&idx) else {
            continue;
        };
        match item.tipo {
            // Motor Trifásico 3 terminais + PE (U1, V1, W1, PE)
            1000 if p.len() >= 3 => {
                let u = final_node_potentials[p[0]];
                let v = final_node_potentials[p[1]];
                let w = final_node_potentials[p[2]];
                let phases = [u, v, w];
                let has_l1 = phases.contains(&Potential::L1);
                let has_l2 = phases.contains(&Potential::L2);
                let has_l3 = phases.contains(&Potential::L3);
                let energized_count = phases
                    .iter()
                    .filter(|&&pt| matches!(pt, Potential::L1 | Potential::L2 | Potential::L3))
                    .count();

                let s = sim.get_mut(item.id);
                if has_l1 && has_l2 && has_l3 {
                    s.active = true;
                    s.fault = false;
                    let cw = matches!(
                        (u, v, w),
                        (Potential::L1, Potential::L2, Potential::L3)
                            | (Potential::L2, Potential::L3, Potential::L1)
                            | (Potential::L3, Potential::L1, Potential::L2)
                    );
                    s.motor_dir = if cw { 1 } else { -1 };
                    s.motor_mode = MotorMode::Direct;
                } else if energized_count >= 1 {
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
            // Motor Trifásico 6 terminais Estrela-Triângulo (U1, V1, W1, PE, W2, U2, V2)
            1001 if p.len() >= 7 => {
                let u1 = final_node_potentials[p[0]];
                let v1 = final_node_potentials[p[1]];
                let w1 = final_node_potentials[p[2]];
                let w2 = final_node_potentials[p[4]];
                let u2 = final_node_potentials[p[5]];
                let v2 = final_node_potentials[p[6]];

                let top_phases = [u1, v1, w1];
                let top_all_3 = top_phases.contains(&Potential::L1)
                    && top_phases.contains(&Potential::L2)
                    && top_phases.contains(&Potential::L3);

                let s = sim.get_mut(item.id);
                if top_all_3 {
                    let cw = matches!(
                        (u1, v1, w1),
                        (Potential::L1, Potential::L2, Potential::L3)
                            | (Potential::L2, Potential::L3, Potential::L1)
                            | (Potential::L3, Potential::L1, Potential::L2)
                    );
                    let dir = if cw { 1 } else { -1 };

                    // Verifica se W2, U2, V2 estão interligados em Estrela (Y)
                    let star_bridged = comp_id[p[4]] == comp_id[p[5]]
                        && comp_id[p[5]] == comp_id[p[6]]
                        && w2 != Potential::ShortCircuit;

                    // Verifica se W2, U2, V2 estão alimentados em Triângulo (Delta)
                    let bot_phases = [w2, u2, v2];
                    let bot_all_3 = bot_phases.contains(&Potential::L1)
                        && bot_phases.contains(&Potential::L2)
                        && bot_phases.contains(&Potential::L3)
                        && u1 != u2
                        && v1 != v2
                        && w1 != w2;

                    if star_bridged {
                        s.active = true;
                        s.fault = false;
                        s.motor_dir = dir;
                        s.motor_mode = MotorMode::Star;
                    } else if bot_all_3 {
                        s.active = true;
                        s.fault = false;
                        s.motor_dir = dir;
                        s.motor_mode = MotorMode::Delta;
                    } else {
                        s.active = false;
                        s.fault = false;
                        s.motor_dir = 0;
                        s.motor_mode = MotorMode::Off;
                    }
                } else {
                    s.active = false;
                    s.fault = false;
                    s.motor_dir = 0;
                    s.motor_mode = MotorMode::Off;
                }
            }
            // Motor Monofásico (U1, V1, PE)
            1002 if p.len() >= 2 => {
                let on = has_voltage_diff(final_node_potentials[p[0]], final_node_potentials[p[1]]);
                let s = sim.get_mut(item.id);
                s.active = on;
                s.motor_dir = if on { 1 } else { 0 };
                s.motor_mode = if on {
                    MotorMode::Direct
                } else {
                    MotorMode::Off
                };
            }
            _ => {}
        }
    }

    crate::sim::drives::evaluate_phase2_motors_and_brakes(
        items,
        sim,
        &network,
        &final_adj,
        &final_node_potentials,
        &comp_id,
    );

    // Atualiza o potencial visual de cada cabo e junção
    for &(w_idx, n1, n2) in &network.wire_nodes {
        let p1 = final_node_potentials[n1];
        let p2 = final_node_potentials[n2];
        let s = sim.get_mut(items[w_idx].id);
        s.potential = if p1 != Potential::None { p1 } else { p2 };
        s.active = s.potential.is_energized();
    }
    for item in items {
        if item.is_junction() {
            if let Some(&node_idx) = network.pt_map.get(&(item.x1, item.y1)) {
                let s = sim.get_mut(item.id);
                s.potential = final_node_potentials[node_idx];
                s.active = s.potential.is_energized();
            }
        }
    }

    // Snapshot de fins de curso e pressostatos antes do passo pneumático
    let pneu_switch_ids: Vec<i32> = items
        .iter()
        .filter(|it| {
            if let Some(r) = crate::dictionary::global_concept_dictionary().resolve_item(it) {
                matches!(
                    r.concept.kind,
                    CanonicalKind::PressureSwitch | CanonicalKind::LimitSwitch
                )
            } else {
                false
            }
        })
        .map(|it| it.id)
        .collect();

    let pneu_switches_before: Vec<(bool, bool)> = pneu_switch_ids
        .iter()
        .map(|&id| {
            let s = sim.get(id);
            (s.active, s.manual_latched)
        })
        .collect();

    // Domínio pneumático: bobinas → válvulas → ar → cilindros/pressostatos → tubos.
    crate::sim::pneumatic::step_pneumatic(
        items,
        sim,
        &network,
        &final_node_potentials,
        &energized_coils,
        dt_ms,
    );

    let pneu_switches_changed =
        pneu_switch_ids
            .iter()
            .zip(&pneu_switches_before)
            .any(|(&id, &(prev_act, prev_latch))| {
                let s = sim.get(id);
                s.active != prev_act || s.manual_latched != prev_latch
            });

    if pneu_switches_changed {
        let (pots_pneu, adj_pneu) = resolve_cascade_inner(
            items,
            sim,
            &network,
            &mut energized_coils,
            &active_timers,
            ext,
        );
        final_node_potentials = pots_pneu;
        let _ = adj_pneu;

        for &(w_idx, n1, n2) in &network.wire_nodes {
            let p1 = final_node_potentials[n1];
            let p2 = final_node_potentials[n2];
            let s = sim.get_mut(items[w_idx].id);
            s.potential = if p1 != Potential::None { p1 } else { p2 };
            s.active = s.potential.is_energized();
        }
        for item in items {
            if item.is_junction() {
                if let Some(&node_idx) = network.pt_map.get(&(item.x1, item.y1)) {
                    let s = sim.get_mut(item.id);
                    s.potential = final_node_potentials[node_idx];
                    s.active = s.potential.is_energized();
                }
            }
        }
    }

    crate::sim::logic::update_logic_displays(items, sim, &network, &final_node_potentials);
    let final_auto = crate::sim::actuators::collect_native_actuator_sensor_triggers(items, sim);
    crate::sim::ladder::sync_logic_vars_from_state(items, sim, &energized_coils, &final_auto);
    let mut final_plc_vars = HashMap::new();
    let _ = crate::sim::plc::sample_plc_inputs_and_sync_tables(
        items,
        sim,
        &network,
        &final_node_potentials,
        &mut final_plc_vars,
    );
    sim.prev_logic_vars = sim.logic_vars.clone();
    sim.sim_tick_count = sim.sim_tick_count.saturating_add(1);
}

fn collect_page_sim_snapshot(page: &crate::model::ProjectPage) -> ExternalSimContext {
    let mut snap = ExternalSimContext::default();
    let timers = collect_initial_timers(&page.doc.items, &page.doc.sim);
    snap.ton_triggered.extend(timers.ton_triggered);
    snap.tof_triggered.extend(timers.tof_triggered);
    snap.ton_tof_triggered.extend(timers.ton_tof_triggered);
    snap.flasher_triggered.extend(timers.flasher_triggered);

    for item in &page.doc.items {
        let tag = item.tag.trim().to_ascii_uppercase();
        if tag.is_empty() {
            continue;
        }
        let s = page.doc.sim.get(item.id);
        match item.tipo {
            9000..=9003 | 9014 | 9016 | 9040..=9043 | 1070..=1076 if s.active => {
                snap.coils.insert(tag);
            }
            6007 if s.fault || s.manual_latched => {
                snap.thermal_faults.insert(tag);
            }
            4013 | 4014 if s.potential != Potential::None => {
                snap.cross_sheet_potentials.insert(tag, s.potential);
            }
            _ => {}
        }
    }
    snap
}

/// Executa a simulação elétrica de forma sincronizada entre todas as folhas de um projeto multipágina.
/// Propaga bobinas (`-KM`, `-Y`), temporizadores (`-KT`), falhas térmicas (`6007`) e referências de fio (`4013`/`4014`).
pub fn step_simulation_pages(pages: &mut [crate::model::ProjectPage], dt_ms: u64) {
    if pages.is_empty() {
        return;
    }
    if pages.len() == 1 {
        step_simulation(&mut pages[0].doc, dt_ms);
        return;
    }

    let mut prev_snaps: Vec<ExternalSimContext> =
        pages.iter().map(collect_page_sim_snapshot).collect();

    for pass in 0..4 {
        let pass_dt = if pass == 0 { dt_ms } else { 0 };
        let mut next_snaps = Vec::with_capacity(pages.len());

        for (i, page) in pages.iter_mut().enumerate() {
            let mut ext = ExternalSimContext::default();
            for (j, snap) in prev_snaps.iter().enumerate() {
                if j == i {
                    continue;
                }
                ext.coils.extend(snap.coils.iter().cloned());
                ext.ton_triggered.extend(snap.ton_triggered.iter().cloned());
                ext.tof_triggered.extend(snap.tof_triggered.iter().cloned());
                ext.ton_tof_triggered
                    .extend(snap.ton_tof_triggered.iter().cloned());
                ext.flasher_triggered
                    .extend(snap.flasher_triggered.iter().cloned());
                ext.thermal_faults
                    .extend(snap.thermal_faults.iter().cloned());
                if pass > 0 {
                    for (tag, &pot) in &snap.cross_sheet_potentials {
                        if pot != Potential::None {
                            ext.cross_sheet_potentials.entry(tag.clone()).or_insert(pot);
                        }
                    }
                }
            }
            step_simulation_state_with_context(
                &page.doc.items,
                &mut page.doc.sim,
                pass_dt,
                Some(&ext),
            );
            next_snaps.push(collect_page_sim_snapshot(page));
        }

        if pass > 0 && next_snaps == prev_snaps {
            break;
        }
        prev_snaps = next_snaps;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_has_voltage_diff_rules() {
        // Fase x Neutro
        assert!(has_voltage_diff(Potential::L1, Potential::N));
        assert!(has_voltage_diff(Potential::N, Potential::L3));

        // Fase x Fase
        assert!(has_voltage_diff(Potential::L1, Potential::L2));
        assert!(has_voltage_diff(Potential::L2, Potential::L3));

        // DC Pos x DC Neg
        assert!(has_voltage_diff(Potential::DcPos, Potential::DcNeg));
        assert!(has_voltage_diff(Potential::DcNeg, Potential::DcPos));

        // Mesma fase / potencial
        assert!(!has_voltage_diff(Potential::L1, Potential::L1));
        assert!(!has_voltage_diff(Potential::DcPos, Potential::DcPos));

        // Terra PE ou sem potencial
        assert!(!has_voltage_diff(Potential::L1, Potential::PE));
        assert!(!has_voltage_diff(Potential::L1, Potential::None));
        assert!(!has_voltage_diff(Potential::ShortCircuit, Potential::L1));
    }
}
