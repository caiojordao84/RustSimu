//! Engine de Scan Ladder PLC (Barra 13: `10050..=10062`, `10092`)
//! e tabela unificada de variáveis booleanas globais do `SimState`.

use std::collections::HashSet;

use crate::model::{Potential, SchematicItem, SimState};
use crate::sim::graph::NetworkGraph;
use crate::sim::logic::is_potential_logic_high;
use crate::sim::solver::has_voltage_diff;

/// Normaliza um identificador de variável booleana (`"-KM1"` -> `"KM1"`, `"I0.0"` -> `"I0.0"`).
pub fn normalize_var_key(raw: &str) -> String {
    raw.trim().trim_start_matches('-').to_ascii_uppercase()
}

/// Insere chave e alias com/sem `'-'` no mapa de variáveis booleanas.
pub fn set_var(vars: &mut std::collections::HashMap<String, bool>, raw_tag: &str, val: bool) {
    let trimmed = raw_tag.trim().to_ascii_uppercase();
    if trimmed.is_empty() {
        return;
    }
    let norm = normalize_var_key(&trimmed);
    vars.insert(trimmed, val);
    vars.insert(norm, val);
}

/// Consulta valor atual de uma variável booleana (tentando forma exata e sem `'-'`).
pub fn lookup_var(sim: &SimState, raw_tag: &str) -> bool {
    let up = raw_tag.trim().to_ascii_uppercase();
    if up.is_empty() {
        return false;
    }
    if let Some(&v) = sim.logic_vars.get(&up) {
        return v;
    }
    let norm = normalize_var_key(&up);
    sim.logic_vars.get(&norm).copied().unwrap_or(false)
}

/// Consulta valor do scan anterior (`prev_logic_vars`) para detecção de bordas `|P|` / `|N|` / `FP` / `FN`.
pub fn lookup_prev_var(sim: &SimState, raw_tag: &str) -> bool {
    let up = raw_tag.trim().to_ascii_uppercase();
    if up.is_empty() {
        return false;
    }
    if let Some(&v) = sim.prev_logic_vars.get(&up) {
        return v;
    }
    let norm = normalize_var_key(&up);
    sim.prev_logic_vars.get(&norm).copied().unwrap_or(false)
}

/// Sincroniza a tabela global `sim.logic_vars` a partir de entradas manuais, bobinas energizadas,
/// memórias Set/Reset (`sim.set_reset_vars`), blocos lógicos/temporizadores/contadores, etapas GRAFCET e fins de curso.
pub fn sync_logic_vars_from_state(
    items: &[SchematicItem],
    sim: &mut SimState,
    coils: &HashSet<String>,
    auto_triggers: &HashSet<String>,
) {
    let mut vars = std::collections::HashMap::new();

    for (k, &v) in &sim.set_reset_vars {
        set_var(&mut vars, k, v);
    }
    for c in coils {
        set_var(&mut vars, c, true);
    }
    for t in auto_triggers {
        set_var(&mut vars, t, true);
    }

    for item in items {
        let tag = item.tag.trim();
        if tag.is_empty() {
            continue;
        }
        let st = sim.get(item.id);
        match item.tipo {
            // Entradas manuais, detectores, prueba lógico e visualiza
            8000..=8034 | 10086 | 10087 if st.active || st.manual_latched => {
                set_var(&mut vars, tag, true);
            }
            7500..=7600 if st.sensor_triggered || st.active => {
                set_var(&mut vars, tag, true);
            }
            // Etapas GRAFCET ativas (`X0`, `X1`, ...)
            10100 | 10101 | 10111 => {
                set_var(&mut vars, tag, st.active);
            }
            // Temporizadores, contadores e blocos lógicos nomeados
            9000..=9016 | 10079..=10085 | 10091 | 10093..=10099 | 10060 if st.active => {
                set_var(&mut vars, tag, true);
            }
            _ => {}
        }
    }

    if sim.sim_tick_count == 0 {
        set_var(&mut vars, "SM0.1", true);
        set_var(&mut vars, "FIRST_SCAN", true);
    }

    sim.logic_vars = vars;
}

/// Avalia se um contato Ladder exclusivo (`10050, 10051, 10052, 10053, 10092`) deve fechar condução no scan atual.
pub fn ladder_contact_conducts(item: &SchematicItem, sim: &SimState) -> bool {
    match item.tipo {
        10050 => lookup_var(sim, &item.tag),
        10051 => !lookup_var(sim, &item.tag),
        10052 => lookup_var(sim, &item.tag) && !lookup_prev_var(sim, &item.tag),
        10053 => !lookup_var(sim, &item.tag) && lookup_prev_var(sim, &item.tag),
        10092 => sim.sim_tick_count == 0,
        _ => false,
    }
}

/// Avalia bobinas Ladder (`10060` Asignar, `10061` Set, `10062` Reset) suportando barra dupla (`+`/`-`)
/// ou barra simples (pino direito desconectado). Retorna `true` se houve alteração de estado.
pub fn evaluate_ladder_coils(
    items: &[SchematicItem],
    sim: &mut SimState,
    network: &NetworkGraph,
    node_potentials: &[Potential],
    next_coils: &mut HashSet<String>,
) -> bool {
    let mut changed = false;

    for (idx, item) in items.iter().enumerate() {
        if !matches!(item.tipo, 10060..=10062) {
            continue;
        }
        let Some(p) = network.item_pin_nodes.get(&idx) else {
            continue;
        };
        if p.len() < 2 {
            continue;
        }

        let right_wired = !network.base_adj[p[1]].is_empty();
        let energized = if right_wired {
            has_voltage_diff(node_potentials[p[0]], node_potentials[p[1]])
        } else {
            is_potential_logic_high(node_potentials[p[0]])
        };

        let tag_up = item.tag.trim().to_ascii_uppercase();
        let norm = normalize_var_key(&tag_up);

        match item.tipo {
            10060 => {
                let st = sim.get_mut(item.id);
                if st.active != energized {
                    changed = true;
                }
                st.active = energized;
                st.potential = if energized {
                    node_potentials[p[0]]
                } else {
                    Potential::None
                };
                if energized && !tag_up.is_empty() {
                    let prefixed = format!("-{norm}");
                    next_coils.insert(tag_up);
                    next_coils.insert(norm);
                    next_coils.insert(prefixed);
                }
            }
            10061 => {
                let st = sim.get_mut(item.id);
                st.active = energized;
                if energized && !norm.is_empty() {
                    let prev = sim.set_reset_vars.get(&norm).copied().unwrap_or(false);
                    if !prev {
                        changed = true;
                    }
                    let prefixed = format!("-{norm}");
                    sim.set_reset_vars.insert(norm.clone(), true);
                    sim.set_reset_vars.insert(prefixed.clone(), true);
                    if !tag_up.is_empty() {
                        sim.set_reset_vars.insert(tag_up.clone(), true);
                        next_coils.insert(tag_up);
                    }
                    next_coils.insert(norm);
                    next_coils.insert(prefixed);
                }
            }
            10062 => {
                let st = sim.get_mut(item.id);
                st.active = energized;
                if energized && !norm.is_empty() {
                    let prev = sim.set_reset_vars.get(&norm).copied().unwrap_or(false);
                    if prev {
                        changed = true;
                    }
                    let prefixed = format!("-{norm}");
                    sim.set_reset_vars.insert(norm.clone(), false);
                    sim.set_reset_vars.insert(prefixed.clone(), false);
                    if !tag_up.is_empty() {
                        sim.set_reset_vars.insert(tag_up.clone(), false);
                        next_coils.remove(&tag_up);
                    }
                    next_coils.remove(&norm);
                    next_coils.remove(&prefixed);
                }
            }
            _ => {}
        }
    }

    changed
}
