//! Simulação de CLPs cabáveis, Arduino UNO e tabelas de troca E/S `PC_SIMU` (Barra 15: `10200..=10220`).

use crate::model::{Potential, SchematicItem, SimState};
use crate::sim::graph::NetworkGraph;
use crate::sim::io_bridge::pc_simu_table_vars;
use crate::sim::ladder::{lookup_var, set_var};
use crate::sim::logic::is_potential_logic_high;
use crate::sim::solver::has_voltage_diff;

#[inline]
pub fn arduino_dir_mask(item: &SchematicItem) -> u16 {
    if item.extra_int1 == 0 && item.pins[8].trim().is_empty() {
        0x3F00
    } else {
        (item.extra_int1 as u16) & 0x3FFF
    }
}

#[inline]
pub fn plc_read_inputs_enabled(item: &SchematicItem) -> bool {
    item.extra_int2 != 2
}

fn pin_label(item: &SchematicItem, idx: usize, default: &str) -> String {
    if idx < item.pins.len() && !item.pins[idx].trim().is_empty() {
        item.pins[idx].trim().to_ascii_uppercase()
    } else {
        default.to_string()
    }
}

fn is_plc_supplied(
    p: &[usize],
    p_plus: usize,
    p_minus: usize,
    network: &NetworkGraph,
    pots: &[Potential],
) -> bool {
    if p.len() <= p_plus.max(p_minus) {
        return false;
    }
    let wired = !network.base_adj[p[p_plus]].is_empty() || !network.base_adj[p[p_minus]].is_empty();
    if wired {
        has_voltage_diff(pots[p[p_plus]], pots[p[p_minus]])
    } else {
        true
    }
}

/// Fecha contatos secos a relé do LOGO! 8 (`10202`) e expansão LOGO! DM8 (`10214`) em `adj`.
pub fn connect_plc_relay_outputs(
    items: &[SchematicItem],
    sim: &SimState,
    network: &NetworkGraph,
    adj: &mut [Vec<usize>],
) {
    for (idx, item) in items.iter().enumerate() {
        let Some(p) = network.item_pin_nodes.get(&idx) else {
            continue;
        };
        match item.tipo {
            10202 if p.len() >= 18 => {
                for q in 0..4 {
                    let active = lookup_var(sim, &format!("Q{}", q + 1))
                        || lookup_var(sim, &format!("Q0.{q}"));
                    if active {
                        let a = p[10 + q * 2];
                        let b = p[11 + q * 2];
                        adj[a].push(b);
                        adj[b].push(a);
                    }
                }
            }
            10214 if p.len() >= 14 => {
                for q in 0..4 {
                    if lookup_var(sim, &format!("Q{}", q + 5)) {
                        let a = p[6 + q * 2];
                        let b = p[7 + q * 2];
                        adj[a].push(b);
                        adj[b].push(a);
                    }
                }
            }
            _ => {}
        }
    }
}

/// Injeta saídas energizadas da fonte PLC (`10207`), saídas digitais (`10203`, `10205`, `10208`,
/// `10210`, `10213`, `10215`) e Arduino UNO (`10220`) no grafo BFS.
pub fn collect_plc_output_injections(
    items: &[SchematicItem],
    sim: &mut SimState,
    network: &NetworkGraph,
    pots: &[Potential],
) -> Vec<(usize, Potential)> {
    let mut out = Vec::new();
    for (idx, item) in items.iter().enumerate() {
        let Some(p) = network.item_pin_nodes.get(&idx) else {
            continue;
        };
        match item.tipo {
            // Fonte 24VCC (`10207`): L, N -> +24V (3), 0V (4)
            10207 if p.len() >= 5 => {
                let on = has_voltage_diff(pots[p[0]], pots[p[1]]);
                sim.get_mut(item.id).active = on;
                if on {
                    out.push((p[3], Potential::DcPos));
                    out.push((p[4], Potential::DcNeg));
                }
            }
            // S7-1200 CPU 1214C (`10203`): 10 saídas Q0.0..Q1.1 nos pinos 19..29
            10203 if p.len() >= 29 => {
                if !is_plc_supplied(p, 0, 1, network, pots) {
                    continue;
                }
                let rail = if is_potential_logic_high(pots[p[17]]) {
                    pots[p[17]]
                } else if network.base_adj[p[17]].is_empty() {
                    Potential::DcPos
                } else {
                    Potential::None
                };
                if rail == Potential::None {
                    continue;
                }
                let mut mask = 0u16;
                for q in 0..10usize {
                    let def_lbl = if q < 8 {
                        format!("Q0.{q}")
                    } else {
                        format!("Q1.{}", q - 8)
                    };
                    if lookup_var(sim, &def_lbl) {
                        out.push((p[19 + q], rail));
                        mask |= 1 << q;
                    }
                }
                sim.get_mut(item.id).plc_io_outputs = mask;
            }
            // S7-1200 SM1223 (`10215`) e S7-1500 I/O (`10210`): 8 saídas nos pinos 12..20
            10215 | 10210 if p.len() >= 20 => {
                if !is_plc_supplied(p, 0, 1, network, pots) {
                    continue;
                }
                let rail = if is_potential_logic_high(pots[p[10]]) {
                    pots[p[10]]
                } else if network.base_adj[p[10]].is_empty() {
                    Potential::DcPos
                } else {
                    Potential::None
                };
                if rail == Potential::None {
                    continue;
                }
                let byte_idx = if item.tipo == 10215 { 2 } else { 0 };
                let mut mask = 0u16;
                for q in 0..8usize {
                    if lookup_var(sim, &format!("Q{byte_idx}.{q}")) {
                        out.push((p[12 + q], rail));
                        mask |= 1 << q;
                    }
                }
                sim.get_mut(item.id).plc_io_outputs = mask;
            }
            // Módulos 8DO (`10205`, `10213`)
            10205 | 10213 if p.len() >= 10 => {
                let rail = if is_potential_logic_high(pots[p[0]]) {
                    pots[p[0]]
                } else if network.base_adj[p[0]].is_empty() {
                    Potential::DcPos
                } else {
                    Potential::None
                };
                if rail == Potential::None {
                    continue;
                }
                let mut mask = 0u16;
                for q in 0..8usize {
                    if lookup_var(sim, &format!("Q0.{q}")) {
                        out.push((p[2 + q], rail));
                        mask |= 1 << q;
                    }
                }
                sim.get_mut(item.id).plc_io_outputs = mask;
            }
            // Módulo misto 4DI/4DO (`10208`)
            10208 if p.len() >= 10 => {
                if !is_plc_supplied(p, 0, 1, network, pots) {
                    continue;
                }
                let mut mask = 0u16;
                for q in 0..4usize {
                    if lookup_var(sim, &format!("Q0.{q}")) {
                        out.push((p[6 + q], Potential::DcPos));
                        mask |= 1 << q;
                    }
                }
                sim.get_mut(item.id).plc_io_outputs = mask;
            }
            // Arduino UNO (`10220`): 5V/3.3V/GND + D0..D13 configurados como saída
            10220 if p.len() >= 26 => {
                out.push((p[16], Potential::DcPos));
                out.push((p[17], Potential::DcPos));
                out.push((p[14], Potential::DcNeg));
                out.push((p[18], Potential::DcNeg));
                let dir_mask = arduino_dir_mask(item);
                let mut out_mask = 0u16;
                for (d, &pin_node) in p.iter().enumerate().take(14) {
                    if ((dir_mask >> d) & 1) == 1 {
                        let lbl = pin_label(item, d, &format!("D{d}"));
                        let active = lookup_var(sim, &lbl)
                            || lookup_var(sim, &format!("D{d}"))
                            || lookup_var(sim, &format!("PIN{d}"));
                        if active {
                            out.push((pin_node, Potential::DcPos));
                            out_mask |= 1 << d;
                        }
                    }
                }
                sim.get_mut(item.id).plc_io_outputs = out_mask;
            }
            _ => {}
        }
    }
    out
}

/// Amostra entradas físicas dos CLPs/Arduino e sincroniza tabelas `10200` / `10201`
/// atualizando `plc_vars` e `sim.logic_vars`. Retorna `true` caso alguma variável tenha mudado.
pub fn sample_plc_inputs_and_sync_tables(
    items: &[SchematicItem],
    sim: &mut SimState,
    network: &NetworkGraph,
    pots: &[Potential],
    plc_vars: &mut std::collections::HashMap<String, bool>,
) -> bool {
    let mut changed = false;

    let mut set_sampled = |sim: &mut SimState,
                           plc_vars: &mut std::collections::HashMap<String, bool>,
                           name: &str,
                           val: bool| {
        let up = name.trim().to_ascii_uppercase();
        if plc_vars.get(&up).copied().unwrap_or(false) != val {
            changed = true;
        }
        set_var(plc_vars, &up, val);
        set_var(&mut sim.logic_vars, &up, val);
    };

    // 1. Teclas cursoras LOGO! (`C1..C4`, `UP`, `DOWN`, `ESC`, `OK`)
    for (idx, alias) in [(0usize, "UP"), (1, "DOWN"), (2, "ESC"), (3, "OK")] {
        let on = ((sim.logo_cursor_keys >> idx) & 1) == 1;
        set_sampled(sim, plc_vars, &format!("C{}", idx + 1), on);
        set_sampled(sim, plc_vars, alias, on);
    }

    let io_exchange_on = sim.io_exchange_active;

    // 2. Tabelas `PC_SIMU` Entradas (`10200`) -> injeta `pc_simu_inputs` em `logic_vars`
    for item in items {
        if item.tipo == 10200 {
            let mut in_mask = 0u16;
            for (bit, var) in pc_simu_table_vars(item).into_iter().enumerate() {
                if let Some(&val) = sim.pc_simu_inputs.get(&var) {
                    if val {
                        in_mask |= 1 << bit;
                    }
                    set_sampled(sim, plc_vars, &var, val);
                }
            }
            let st = sim.get_mut(item.id);
            st.plc_io_inputs = in_mask;
            st.active = io_exchange_on || in_mask != 0;
        }
    }

    // 3. Amostragem das entradas físicas dos módulos PLC / Arduino UNO
    for (idx, item) in items.iter().enumerate() {
        let Some(p) = network.item_pin_nodes.get(&idx) else {
            continue;
        };
        match item.tipo {
            10202 if p.len() >= 18 => {
                let powered = is_plc_supplied(p, 0, 1, network, pots);
                let mut in_mask = 0u16;
                if powered && plc_read_inputs_enabled(item) {
                    for i in 0..8usize {
                        let on = is_potential_logic_high(pots[p[2 + i]]);
                        set_sampled(sim, plc_vars, &format!("I{}", i + 1), on);
                        if on {
                            in_mask |= 1 << i;
                        }
                    }
                }
                let mut out_mask = 0u16;
                for q in 0..4usize {
                    if lookup_var(sim, &format!("Q{}", q + 1))
                        || lookup_var(sim, &format!("Q0.{q}"))
                    {
                        out_mask |= 1 << q;
                    }
                }
                let st = sim.get_mut(item.id);
                st.plc_io_inputs = in_mask;
                st.plc_io_outputs = out_mask;
                st.active = powered;
            }
            10214 if p.len() >= 14 => {
                let powered = is_plc_supplied(p, 0, 1, network, pots);
                let mut in_mask = 0u16;
                if powered && plc_read_inputs_enabled(item) {
                    for i in 0..4usize {
                        let on = is_potential_logic_high(pots[p[2 + i]]);
                        set_sampled(sim, plc_vars, &format!("I{}", i + 9), on);
                        if on {
                            in_mask |= 1 << i;
                        }
                    }
                }
                let st = sim.get_mut(item.id);
                st.plc_io_inputs = in_mask;
                st.active = powered;
            }
            10203 if p.len() >= 29 => {
                let powered = is_plc_supplied(p, 0, 1, network, pots);
                let mut in_mask = 0u16;
                if powered && plc_read_inputs_enabled(item) {
                    for i in 0..14usize {
                        let on = is_potential_logic_high(pots[p[3 + i]]);
                        let lbl = if i < 8 {
                            format!("I0.{i}")
                        } else {
                            format!("I1.{}", i - 8)
                        };
                        set_sampled(sim, plc_vars, &lbl, on);
                        if on {
                            in_mask |= 1 << i;
                        }
                    }
                }
                let st = sim.get_mut(item.id);
                st.plc_io_inputs = in_mask;
                st.active = powered;
            }
            10215 | 10210 if p.len() >= 20 => {
                let powered = is_plc_supplied(p, 0, 1, network, pots);
                let byte_idx = if item.tipo == 10215 { 2 } else { 0 };
                let mut in_mask = 0u16;
                if powered && plc_read_inputs_enabled(item) {
                    for i in 0..8usize {
                        let on = is_potential_logic_high(pots[p[2 + i]]);
                        set_sampled(sim, plc_vars, &format!("I{byte_idx}.{i}"), on);
                        if on {
                            in_mask |= 1 << i;
                        }
                    }
                }
                let st = sim.get_mut(item.id);
                st.plc_io_inputs = in_mask;
                st.active = powered;
            }
            10204 | 10212 if p.len() >= 10 => {
                let powered = is_plc_supplied(p, 0, 1, network, pots);
                let mut in_mask = 0u16;
                if powered && plc_read_inputs_enabled(item) {
                    for i in 0..8usize {
                        let on = is_potential_logic_high(pots[p[2 + i]]);
                        set_sampled(sim, plc_vars, &format!("I0.{i}"), on);
                        if on {
                            in_mask |= 1 << i;
                        }
                    }
                }
                let st = sim.get_mut(item.id);
                st.plc_io_inputs = in_mask;
                st.active = powered;
            }
            10208 if p.len() >= 10 => {
                let powered = is_plc_supplied(p, 0, 1, network, pots);
                let mut in_mask = 0u16;
                if powered && plc_read_inputs_enabled(item) {
                    for i in 0..4usize {
                        let on = is_potential_logic_high(pots[p[2 + i]]);
                        set_sampled(sim, plc_vars, &format!("I0.{i}"), on);
                        if on {
                            in_mask |= 1 << i;
                        }
                    }
                }
                let st = sim.get_mut(item.id);
                st.plc_io_inputs = in_mask;
                st.active = powered;
            }
            10206 | 10209 | 10211 if p.len() >= 2 => {
                let powered = is_plc_supplied(p, 0, 1, network, pots);
                sim.get_mut(item.id).active = powered;
            }
            10220 if p.len() >= 26 => {
                let dir_mask = arduino_dir_mask(item);
                let mut in_mask = 0u16;
                for d in 0..14usize {
                    if ((dir_mask >> d) & 1) == 0 {
                        let on = is_potential_logic_high(pots[p[d]]);
                        let lbl = pin_label(item, d, &format!("D{d}"));
                        set_sampled(sim, plc_vars, &lbl, on);
                        set_sampled(sim, plc_vars, &format!("D{d}"), on);
                        set_sampled(sim, plc_vars, &format!("PIN{d}"), on);
                        if on {
                            in_mask |= 1 << d;
                        }
                    }
                }
                for a in 0..6usize {
                    let on = is_potential_logic_high(pots[p[20 + a]]);
                    set_sampled(sim, plc_vars, &format!("A{a}"), on);
                }
                let st = sim.get_mut(item.id);
                st.plc_io_inputs = in_mask;
                st.active = true;
            }
            _ => {}
        }
    }

    // 4. Sincroniza Tabela de Saídas `PC_SIMU` (`10201`) a partir de `logic_vars`
    for item in items {
        if item.tipo == 10201 {
            let mut out_mask = 0u16;
            for (bit, var) in pc_simu_table_vars(item).into_iter().enumerate() {
                let val = lookup_var(sim, &var);
                sim.pc_simu_outputs.insert(var, val);
                if val {
                    out_mask |= 1 << bit;
                }
            }
            let st = sim.get_mut(item.id);
            st.plc_io_outputs = out_mask;
            st.active = io_exchange_on || out_mask != 0;
        }
    }

    changed
}
