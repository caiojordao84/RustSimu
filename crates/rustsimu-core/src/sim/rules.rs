use std::collections::{HashMap, HashSet};

use crate::canonical::CanonicalKind;
use crate::model::{ItemSimState, Potential, SchematicDocument, SchematicItem, SimState};

/// Verifica se `label` contém qualquer uma das palavras/tokens fornecidos como palavra inteira (delimitada por pontuação, barra ou underline).
pub fn has_any_token(label: &str, tokens: &[&str]) -> bool {
    let mut words = label.split(|c: char| !c.is_alphanumeric());
    words.any(|w| tokens.iter().any(|t| w.eq_ignore_ascii_case(t)))
}

/// Casador híbrido: verifica se algum radical (stem) está contido em qualquer parte de `label` (para compostos como
/// "Endschalter", "limitswitch", "microswitch", "Drucktaster", "pushbutton") OU se casa exatamente como palavra inteira (exact).
pub fn matches_label(label: &str, stems: &[&str], exact: &[&str]) -> bool {
    let l = label.to_ascii_lowercase();
    stems.iter().any(|s| l.contains(s)) || has_any_token(label, exact)
}

/// Heurística para identificar interruptores, seccionadores ou botões manuais da biblioteca QET.
pub fn is_qet_switch_or_button(label: &str) -> bool {
    matches_label(
        label,
        &[
            "switch",
            "schalter",
            "ignition",
            "button",
            "taster",
            "bouton",
            "interrupteur",
        ],
        &[],
    )
}

/// Heurística para identificar distribuidores, divisores ou conexões passivas da biblioteca QET.
pub fn is_qet_splitter_or_passive(label: &str) -> bool {
    matches_label(
        label,
        &[
            "splitter",
            "verteiler",
            "distributor",
            "splice",
            "repartiteur",
            "combine",
            "lphd",
        ],
        &[],
    )
}

/// Heurística para identificar conectores, réguas de bornes ou terminais da biblioteca QET.
/// Quando possuem exatamente 2 pinos (caso comum de bornes de passagem), conduzem de um lado para o outro.
pub fn is_qet_connector_or_terminal(label: &str) -> bool {
    matches_label(
        label,
        &[
            "terminal",
            "bornier",
            "borne",
            "connector",
            "connecteur",
            "klemme",
            "stecker",
        ],
        &[],
    )
}

/// Heurística para identificar cargas elétricas consumidoras (motores, lâmpadas, buzinas, ventoinhas) da QET.
pub fn is_qet_load(label: &str) -> bool {
    let is_switch_or_diag = matches_label(
        label,
        &["switch", "schalter"],
        &["connector", "diagram", "plan"],
    );
    !is_switch_or_diag
        && matches_label(
            label,
            &["motor", "starter", "klaxon", "sirene", "voyant"],
            &["fan", "light", "lamp", "lampe", "bulb", "horn"],
        )
}

/// Heurística para identificar fontes de alimentação contínua positiva (bateria / terminal positivo) da QET.
pub fn is_qet_source_dc_pos(label: &str) -> bool {
    matches_label(label, &["batter"], &["plus", "dcpos"])
}

/// Heurística para identificar terra / referência negativa de corrente contínua da QET.
pub fn is_qet_source_ground(label: &str) -> bool {
    matches_label(label, &["ground", "masse"], &["gnd", "earth", "terre"])
}

/// Verifica se o item pode ser acionado/comutado manualmente pelo usuário.
pub fn is_item_manual(item: &SchematicItem) -> bool {
    if matches!(
        item.tipo,
        2003
            | 2004
            | 2005
            | 2007
            | 2008
            | 5000..=5009
            | 6000..=6014
            | 7500..=7600
            | 8000..=8034
            | 9044
            | 9045
    ) {
        return true;
    }
    if let Some(classe) = crate::sim::fluids::fluidsim_class_of(item) {
        if let Some(c) = crate::pneu::valvula::ConfigValvula::de_codigo(&classe) {
            return c.esquerdo.manual.is_some() || c.direito.manual.is_some();
        }
        if matches!(
            classe.as_str(),
            "PVWM1"
                | "PVWM2"
                | "PVWM3"
                | "PVWM6"
                | "PVWM7"
                | "PVWM8"
                | crate::pneu::hidraulica::VALVULA_42_ALAVANCA
        ) || crate::pneu::qet_hidraulico::manual(&classe)
        {
            return true;
        }
    }
    if let Some(res) = crate::dictionary::global_concept_dictionary().resolve_item(item) {
        if matches!(
            res.concept.kind,
            CanonicalKind::MomentaryButton
                | CanonicalKind::LatchingSwitch
                | CanonicalKind::SelectorSwitch
                | CanonicalKind::EmergencyStop
                | CanonicalKind::LimitSwitch
                | CanonicalKind::CircuitBreaker
                | CanonicalKind::Disconnector
                | CanonicalKind::Fuse
        ) {
            return true;
        }
        if res.concept.kind == CanonicalKind::DirectionalValve {
            if let Some(classe) = res.concept.fluidsim_class.as_deref() {
                return matches!(
                    classe,
                    "PVWM1" | "PVWM2" | "PVWM3" | "PVWM6" | "PVWM7" | "PVWM8"
                );
            }
            return true;
        }
        if let Some(cade_tipo) = res.concept.cade_tipo {
            if matches!(
                cade_tipo,
                2003 | 2004 | 2005 | 2007 | 5000..=5009 | 6000..=6014 | 8000..=8034 | 9044 | 9045
            ) {
                return true;
            }
        }
    }
    if let Some(sym_ref) = item.symbol_id_or_slug() {
        if let Some(dict) = crate::canonical::global_dictionary() {
            if let Some(k) = dict.kind(sym_ref) {
                return matches!(
                    k,
                    CanonicalKind::MomentaryButton
                        | CanonicalKind::LatchingSwitch
                        | CanonicalKind::SelectorSwitch
                        | CanonicalKind::EmergencyStop
                        | CanonicalKind::LimitSwitch
                        | CanonicalKind::CircuitBreaker
                        | CanonicalKind::Disconnector
                        | CanonicalKind::Fuse
                );
            }
        }
        // Fallback para itens legados sem cadastro canônico
        return is_qet_switch_or_button(sym_ref);
    }
    false
}

/// Verifica se o `tipo` corresponde a um botão pulsador momentâneo
/// (`8000..=8003` Botões Pulsadores, `8004..=8007` Botões Cogumelo Simples, `8012..=8015` Fins de Curso, `8023` Botão 2D),
/// ou componente QET pulsador (ex: horn_switch, taster, limitswitch).
pub fn is_momentary_button(tipo: i32) -> bool {
    matches!(tipo, 8000..=8007 | 8012..=8015 | 8023)
}

/// Posição de uma seletora 8020/8021 (0 = circuito aberto). Acionada pela etiqueta, sem posição
/// escolhida, está na I.
pub fn selector_position(state: &crate::model::ItemSimState) -> u8 {
    match state.switch_pos {
        0 if state.manual_latched => 1,
        pos => pos,
    }
}

pub fn is_item_momentary(item: &SchematicItem) -> bool {
    if matches!(item.tipo, 7500..=7600) {
        return false;
    }
    if item.tipo == 8023 && item.subvariant == 1 {
        return false;
    }
    if is_momentary_button(item.tipo) {
        return true;
    }
    if let Some(classe) = crate::sim::fluids::fluidsim_class_of(item) {
        if matches!(classe.as_str(), "PVWM1" | "PVWM2" | "PVWM6" | "PVWM7") {
            return true;
        }
        if let Some(c) = crate::pneu::valvula::ConfigValvula::de_codigo(&classe) {
            // Botão, cogumelo, pedal ou manual com mola do outro lado: volta ao largar.
            use crate::pneu::valvula::Manual;
            let (lado, outro) = if c.esquerdo.manual.is_some() {
                (&c.esquerdo, &c.direito)
            } else {
                (&c.direito, &c.esquerdo)
            };
            return outro.retorno()
                && !matches!(
                    lado.manual,
                    Some(Manual::Alavanca | Manual::AlavancaRetencao) | None
                );
        }
    }
    if let Some(res) = crate::dictionary::global_concept_dictionary().resolve_item(item) {
        if matches!(
            res.concept.kind,
            CanonicalKind::MomentaryButton | CanonicalKind::LimitSwitch
        ) {
            return true;
        }
        if let Some(cade_tipo) = res.concept.cade_tipo {
            if is_momentary_button(cade_tipo) {
                return true;
            }
        }
    }
    if let Some(sym_ref) = item.symbol_id_or_slug() {
        if let Some(dict) = crate::canonical::global_dictionary() {
            if let Some(k) = dict.kind(sym_ref) {
                return matches!(
                    k,
                    CanonicalKind::MomentaryButton | CanonicalKind::LimitSwitch
                );
            }
        }
        // Fallback para itens legados sem cadastro canônico
        let l = sym_ref.to_ascii_lowercase();
        if l.contains("emergency") || l.contains("latch") {
            return false;
        }
        return l.contains("horn_switch")
            || l.contains("push_button")
            || l.contains("taster")
            || l.contains("limitswitch");
    }
    false
}

/// Contactor disjuntor (`2008`): fecha com a bobina da sua etiqueta e abre pelo disparo, que o
/// clique ou um curto-circuito provocam. `manual_latched` diz que está disparado, ao contrário dos
/// disjuntores, em que diz que estão ligados.
pub fn is_contactor_breaker(item: &SchematicItem) -> bool {
    item.tipo == 2008
}

/// Verifica se o item representa um disjuntor ou chave seccionadora de proteção
/// que conduz quando acionado manualmente (`sim_manual_latched == true`).
pub fn is_circuit_breaker(item: &SchematicItem) -> bool {
    if is_contactor_breaker(item) {
        return false;
    }
    if matches!(
        item.tipo,
        5005..=5009 | 6000..=6006 | 6008..=6012 | 9044 | 9045
    ) {
        return true;
    }
    if let Some(res) = crate::dictionary::global_concept_dictionary().resolve_item(item) {
        if matches!(
            res.concept.kind,
            CanonicalKind::CircuitBreaker | CanonicalKind::Disconnector
        ) {
            return true;
        }
        if let Some(cade_tipo) = res.concept.cade_tipo {
            if matches!(
                cade_tipo,
                5005..=5009 | 6000..=6006 | 6008..=6012 | 9044 | 9045
            ) {
                return true;
            }
        }
    }
    if let Some(sym_ref) = item.symbol_id_or_slug() {
        if let Some(dict) = crate::canonical::global_dictionary() {
            if let Some(k) = dict.kind(sym_ref) {
                return matches!(
                    k,
                    CanonicalKind::CircuitBreaker | CanonicalKind::Disconnector
                );
            }
        }
        // Fallback para itens legados sem cadastro canônico
        let l = sym_ref.to_ascii_lowercase();
        return l.contains("breaker")
            || l.contains("disjoncteur")
            || l.contains("leistungs_schalter");
    }
    false
}

/// Verifica se o item representa um cartucho fusível permanente
/// que conduz em repouso (`sim_manual_latched == false`) e abre ao queimar.
pub fn is_fuse(item: &SchematicItem) -> bool {
    if matches!(item.tipo, 5000..=5004) {
        return true;
    }
    if matches!(item.tipo, 5005..=5009) {
        return false;
    }
    if let Some(res) = crate::dictionary::global_concept_dictionary().resolve_item(item) {
        if let Some(cade_tipo) = res.concept.cade_tipo {
            if matches!(cade_tipo, 5005..=5009) {
                return false;
            }
            if matches!(cade_tipo, 5000..=5004) {
                return true;
            }
        }
        if res.concept.kind == CanonicalKind::Fuse {
            return true;
        }
    }
    if let Some(sym_ref) = item.symbol_id_or_slug() {
        if let Some(dict) = crate::canonical::global_dictionary() {
            if let Some(k) = dict.kind(sym_ref) {
                return k == CanonicalKind::Fuse;
            }
        }
        // Fallback para itens legados sem cadastro canônico
        let l = sym_ref.to_ascii_lowercase();
        return l.contains("fuse") || l.contains("sicherung");
    }
    false
}

/// Retorna os pares de índices de pinos correspondentes aos polos de condução de disjuntores e fusíveis.
pub fn protective_device_poles(tipo: i32) -> &'static [(usize, usize)] {
    match tipo {
        // Unipolar 1P: pino 0 (entrada) - pino 1 (saída)
        5000 | 5005 | 6000 | 6010 => &[(0, 1)],
        // Bipolar 2P / I+N: polos 1-2 e 3-4 / N-N (pinos 0-2 e 1-3)
        5001 | 5002 | 5006 | 5007 | 6001 | 6002 | 6005 | 6008 | 6011 | 9044 => &[(0, 2), (1, 3)],
        // Tripolar 3P: polos 1-2, 3-4, 5-6 (pinos 0-3, 1-4, 2-5)
        2008 | 5003 | 5008 | 6003 | 6009 => &[(0, 3), (1, 4), (2, 5)],
        // Tetrapolar 4P / IIIN: N-N e 1-2, 3-4, 5-6 (pinos 0-4, 1-5, 2-6, 3-7)
        5004 | 5009 | 6004 | 6006 | 6012 | 9045 => &[(0, 4), (1, 5), (2, 6), (3, 7)],
        _ => &[],
    }
}

/// Polos com cartucho nos fusíveis simples `5000..=5004`: as fases, que vêm primeiro. O neutro do
/// 5001 e do 5004 é contínuo e nunca abre.
pub fn fused_poles(tipo: i32) -> usize {
    match tipo {
        5000 | 5001 => 1,
        5002 => 2,
        5003 | 5004 => 3,
        _ => 0,
    }
}

/// Polos abertos de um fusível simples, um bit por fase. O clique funde a primeira fase; um
/// curto-circuito funde as fases por onde passa.
pub fn blown_poles(tipo: i32, state: &ItemSimState) -> u8 {
    if fused_poles(tipo) == 0 || !state.manual_latched {
        0
    } else {
        state.blown_poles.max(1)
    }
}

/// Dispara proteção contra sobretensão `IGA + POP` (`9044`/`9045`), abrindo polos e sinalizando falha.
pub fn trigger_pop_overvoltage_state(
    items: &[SchematicItem],
    sim: &mut SimState,
    item_id: i32,
) -> bool {
    let Some(item) = items.iter().find(|i| i.id == item_id) else {
        return false;
    };
    if !matches!(item.tipo, 9044 | 9045) {
        return false;
    }
    let st = sim.get(item.id);
    if !st.manual_latched {
        return false;
    }
    let tag = item.tag.trim().to_uppercase();
    {
        let s = sim.get_mut(item.id);
        s.manual_latched = false;
        s.fault = true;
        s.active = false;
    }
    if !tag.is_empty() {
        for other in items {
            if matches!(other.tipo, 9044 | 9045) && other.tag.trim().eq_ignore_ascii_case(&tag) {
                let s = sim.get_mut(other.id);
                s.manual_latched = false;
                s.fault = true;
                s.active = false;
            }
        }
    }
    true
}

pub fn trigger_pop_overvoltage(doc: &mut SchematicDocument, item_id: i32) -> bool {
    trigger_pop_overvoltage_state(&doc.items, &mut doc.sim, item_id)
}

/// Define o setpoint de frequência (`Hz * 10`) ou tensão (`V * 10`) de um drive (`1054..=1061`).
pub fn set_drive_setpoint_state(sim: &mut SimState, item_id: i32, tenths: i32) {
    let s = sim.get_mut(item_id);
    s.drive_setpoint_tenths = tenths;
    s.drive_setpoint_custom = true;
}

pub fn set_drive_setpoint(doc: &mut SchematicDocument, item_id: i32, tenths: i32) {
    set_drive_setpoint_state(&mut doc.sim, item_id, tenths);
}

/// Define o comando manual de sentido/parada (`0=Auto, 1=Avanço, 2=Reverso, 3=Parado`) no popup ao vivo do drive.
pub fn set_drive_direction_state(sim: &mut SimState, item_id: i32, mode: u8) {
    let s = sim.get_mut(item_id);
    s.switch_pos = mode.min(3);
}

pub fn set_drive_direction(doc: &mut SchematicDocument, item_id: i32, mode: u8) {
    set_drive_direction_state(&mut doc.sim, item_id, mode);
}

/// Aciona o botão físico de teste `T` de um Diferencial Residual (DR `6005`/`6006`),
/// provocando o desarme imediato por falha se o dispositivo estiver fechado.
pub fn trigger_rcd_test_state(items: &[SchematicItem], sim: &mut SimState, rcd_id: i32) -> bool {
    let Some(item) = items.iter().find(|i| i.id == rcd_id) else {
        return false;
    };
    if !matches!(item.tipo, 6005 | 6006) {
        return false;
    }
    let st = sim.get(item.id);
    if !st.manual_latched {
        return false;
    }
    let tag = item.tag.trim().to_uppercase();
    {
        let s = sim.get_mut(item.id);
        s.manual_latched = false;
        s.fault = true;
        s.active = false;
    }
    if !tag.is_empty() {
        for other in items {
            if matches!(other.tipo, 6005 | 6006) && other.tag.trim().eq_ignore_ascii_case(&tag) {
                let s = sim.get_mut(other.id);
                s.manual_latched = false;
                s.fault = true;
                s.active = false;
            }
        }
    }
    true
}

pub fn trigger_rcd_test(doc: &mut SchematicDocument, rcd_id: i32) -> bool {
    trigger_rcd_test_state(&doc.items, &mut doc.sim, rcd_id)
}

/// Detecta fuga elétrica para terra (`PE`) a jusante de dispositivos DR (`6005`/`6006`) fechados
/// e realiza o disparo diferencial automático (`fault = true`, `manual_latched = false`).
pub fn detect_and_trip_rcd_earth_leakage(
    items: &[SchematicItem],
    sim: &mut SimState,
    network: &crate::sim::NetworkGraph,
    adj: &[Vec<usize>],
    node_potentials: &[Potential],
) -> bool {
    let num_nodes = adj.len();
    if num_nodes == 0 {
        return false;
    }

    let mut pe_reachable = vec![false; num_nodes];
    let mut queue = std::collections::VecDeque::new();
    for (idx, item) in items.iter().enumerate() {
        let Some(p) = network.item_pin_nodes.get(&idx) else {
            continue;
        };
        let pe_pin = match item.tipo {
            3002 | 3015 if !p.is_empty() => Some(p[0]),
            3005 if p.len() >= 4 => Some(p[3]),
            3007 if p.len() >= 5 => Some(p[4]),
            3011 if p.len() >= 3 => Some(p[2]),
            _ => None,
        };
        if let Some(node) = pe_pin {
            if !pe_reachable[node] {
                pe_reachable[node] = true;
                queue.push_back(node);
            }
        }
    }
    for (node, &pot) in node_potentials.iter().enumerate() {
        if pot == Potential::PE && !pe_reachable[node] {
            pe_reachable[node] = true;
            queue.push_back(node);
        }
    }
    if queue.is_empty() {
        return false;
    }

    while let Some(u) = queue.pop_front() {
        for &v in &adj[u] {
            if !pe_reachable[v] {
                pe_reachable[v] = true;
                queue.push_back(v);
            }
        }
    }

    let is_live_pot = |pot: Potential| {
        matches!(
            pot,
            Potential::L1
                | Potential::L2
                | Potential::L3
                | Potential::DcPos
                | Potential::ShortCircuit
        )
    };
    let mut live_reachable = vec![false; num_nodes];
    let mut live_queue = std::collections::VecDeque::new();
    for (node, &pot) in node_potentials.iter().enumerate() {
        if is_live_pot(pot) {
            live_reachable[node] = true;
            live_queue.push_back(node);
        }
    }
    while let Some(u) = live_queue.pop_front() {
        for &v in &adj[u] {
            if !live_reachable[v] {
                live_reachable[v] = true;
                live_queue.push_back(v);
            }
        }
    }

    let mut tripped_ids = Vec::new();
    for (idx, item) in items.iter().enumerate() {
        if !matches!(item.tipo, 6005 | 6006) {
            continue;
        }
        if !sim.get(item.id).manual_latched {
            continue;
        }
        let Some(p) = network.item_pin_nodes.get(&idx) else {
            continue;
        };
        let out_phase_pins: &[usize] = match item.tipo {
            6005 => &[2],
            6006 => &[4, 5, 6],
            _ => &[],
        };
        let has_leakage = out_phase_pins.iter().any(|&pin_idx| {
            pin_idx < p.len() && pe_reachable[p[pin_idx]] && live_reachable[p[pin_idx]]
        });
        if has_leakage {
            tripped_ids.push(item.id);
        }
    }

    if tripped_ids.is_empty() {
        return false;
    }
    for id in tripped_ids {
        let _ = trigger_rcd_test_state(items, sim, id);
    }
    true
}

/// Detecta se algum disjuntor fechado ou fusível intacto está conduzindo corrente de curto-circuito
/// (`Potential::ShortCircuit`). Se houver, desarma (trip) os dispositivos e comuta os contatos para aberto.
pub fn detect_and_trip_protective_devices(
    items: &[SchematicItem],
    sim: &mut SimState,
    item_pin_nodes: &HashMap<usize, Vec<usize>>,
    node_potentials: &[Potential],
) -> bool {
    let mut tripped_tags = HashSet::new();
    let mut blown_by_tag: HashMap<String, u8> = HashMap::new();
    let mut tripped_indices = HashSet::new();
    let mut tripped_contactors = Vec::new();

    for (idx, item) in items.iter().enumerate() {
        let Some(p) = item_pin_nodes.get(&idx) else {
            continue;
        };

        let is_cb = is_circuit_breaker(item);
        let is_fu = is_fuse(item);
        let s = sim.get(item.id);

        if is_contactor_breaker(item) {
            let shorted = protective_device_poles(item.tipo).iter().any(|&(a, b)| {
                [a, b].iter().any(|&pin| {
                    p.get(pin)
                        .is_some_and(|&n| node_potentials[n] == Potential::ShortCircuit)
                })
            });
            if s.active && shorted {
                tripped_contactors.push(item.id);
            }
        } else if is_cb && s.manual_latched {
            let poles = protective_device_poles(item.tipo);
            let has_sc = if !poles.is_empty() {
                poles.iter().any(|&(a, b)| {
                    (a < p.len() && node_potentials[p[a]] == Potential::ShortCircuit)
                        || (b < p.len() && node_potentials[p[b]] == Potential::ShortCircuit)
                })
            } else {
                p.iter()
                    .any(|&node| node_potentials[node] == Potential::ShortCircuit)
            };

            if has_sc {
                tripped_indices.insert(idx);
                let tag = item.tag.trim().to_uppercase();
                if !tag.is_empty() {
                    tripped_tags.insert(tag);
                }
            }
        } else if fused_poles(item.tipo) > 0 {
            let blown = blown_poles(item.tipo, &s);
            let shorted = protective_device_poles(item.tipo)[..fused_poles(item.tipo)]
                .iter()
                .enumerate()
                .filter(|&(pole, _)| blown & (1 << pole) == 0)
                .filter(|(_, &(a, b))| {
                    [a, b].iter().any(|&pin| {
                        p.get(pin)
                            .is_some_and(|&n| node_potentials[n] == Potential::ShortCircuit)
                    })
                })
                .fold(0u8, |mask, (pole, _)| mask | 1 << pole);
            if shorted != 0 {
                sim.get_mut(item.id).blown_poles = blown | shorted;
                tripped_indices.insert(idx);
                let tag = item.tag.trim().to_uppercase();
                if !tag.is_empty() {
                    *blown_by_tag.entry(tag.clone()).or_insert(0) |= shorted;
                    tripped_tags.insert(tag);
                }
            }
        } else if is_fu && !s.manual_latched {
            let poles = protective_device_poles(item.tipo);
            let has_sc = if !poles.is_empty() {
                poles.iter().any(|&(a, b)| {
                    (a < p.len() && node_potentials[p[a]] == Potential::ShortCircuit)
                        || (b < p.len() && node_potentials[p[b]] == Potential::ShortCircuit)
                })
            } else {
                p.iter()
                    .any(|&node| node_potentials[node] == Potential::ShortCircuit)
            };

            if has_sc {
                tripped_indices.insert(idx);
                let tag = item.tag.trim().to_uppercase();
                if !tag.is_empty() {
                    tripped_tags.insert(tag);
                }
            }
        }
    }

    for &id in &tripped_contactors {
        set_contactor_trip(items, sim, id, true);
    }
    if tripped_indices.is_empty() {
        return !tripped_contactors.is_empty();
    }

    for (idx, item) in items.iter().enumerate() {
        if is_contactor_breaker(item) {
            continue;
        }
        let tag = item.tag.trim().to_uppercase();
        let is_match =
            tripped_indices.contains(&idx) || (!tag.is_empty() && tripped_tags.contains(&tag));

        if is_match {
            let s = sim.get_mut(item.id);
            if is_circuit_breaker(item) {
                s.manual_latched = false; // Desarma o disjuntor (abre os contatos principais)
                s.fault = true; // Sinaliza visualmente TRIP / FALHA
                s.active = false;
            } else if is_fuse(item) {
                s.manual_latched = true; // Fusível queima (abre circuito)
                s.blown_poles |= blown_by_tag.get(&tag).copied().unwrap_or(0);
                s.fault = true;
                s.active = false;
            } else {
                s.fault = true;
                s.active = false;
            }
        }
    }

    true
}

/// Aciona um componente ao pressionar o botão esquerdo do mouse durante a simulação:
/// - Para botões pulsadores momentâneos, define o estado como pressionado (`true`).
/// - Para chaves seletoras/interruptores bi-estáveis, disjuntores e relés térmicos, alterna o estado (`!manual_latched`).
pub fn press_component_on_sim_state(items: &[SchematicItem], sim: &mut SimState, clicked_id: i32) {
    let Some(idx) = items.iter().position(|i| i.id == clicked_id) else {
        return;
    };
    let tag = items[idx].tag.trim().to_uppercase();
    let tipo = items[idx].tipo;

    if is_item_momentary(&items[idx]) {
        sim.get_mut(clicked_id).manual_latched = true;
        if !tag.is_empty() {
            for item in items {
                let same_group = if tipo == 8023 {
                    matches!(item.tipo, 8000..=8015 | 8023 | 8030..=8034)
                } else {
                    is_item_momentary(item)
                };
                if same_group && item.tag.trim().eq_ignore_ascii_case(&tag) {
                    sim.get_mut(item.id).manual_latched = true;
                }
            }
        }
        return;
    }

    toggle_component_on_click_state(items, sim, clicked_id);
}

pub fn press_component_on_sim(doc: &mut SchematicDocument, clicked_id: i32) {
    press_component_on_sim_state(&doc.items, &mut doc.sim, clicked_id);
}

/// Solta um botão pulsador momentâneo ao liberar o botão esquerdo do mouse,
/// fazendo-o retornar imediatamente ao seu estado de repouso original (`false`).
pub fn release_component_on_sim_state(
    items: &[SchematicItem],
    sim: &mut SimState,
    released_id: i32,
) {
    let Some(idx) = items.iter().position(|i| i.id == released_id) else {
        return;
    };
    if !is_item_momentary(&items[idx]) {
        return;
    }
    let tag = items[idx].tag.trim().to_uppercase();
    let tipo = items[idx].tipo;
    sim.get_mut(released_id).manual_latched = false;
    if !tag.is_empty() {
        for item in items {
            let same_group = if tipo == 8023 {
                matches!(item.tipo, 8000..=8015 | 8023 | 8030..=8034)
            } else {
                is_item_momentary(item)
            };
            if same_group && item.tag.trim().eq_ignore_ascii_case(&tag) {
                sim.get_mut(item.id).manual_latched = false;
            }
        }
    }
}

pub fn release_component_on_sim(doc: &mut SchematicDocument, released_id: i32) {
    release_component_on_sim_state(&doc.items, &mut doc.sim, released_id);
}

/// Dispara ou rearma um contactor disjuntor, com os polos da mesma etiqueta.
fn set_contactor_trip(items: &[SchematicItem], sim: &mut SimState, id: i32, tripped: bool) {
    let tag = items
        .iter()
        .find(|i| i.id == id)
        .map_or("", |i| i.tag.trim());
    for item in items.iter().filter(|i| is_contactor_breaker(i)) {
        if item.id == id || (!tag.is_empty() && item.tag.trim().eq_ignore_ascii_case(tag)) {
            let s = sim.get_mut(item.id);
            s.manual_latched = tripped;
            s.fault = tripped;
            if tripped {
                s.active = false;
            }
        }
    }
}

/// Alterna o estado manual de um componente clicado durante a simulação
/// (disjuntores, chaves, botões pulsadores, comutadores 3 posições, relés térmicos) e sincroniza irmãos com a mesma tag.
pub fn toggle_component_on_click_state(
    items: &[SchematicItem],
    sim: &mut SimState,
    clicked_id: i32,
) {
    let Some(idx) = items.iter().position(|i| i.id == clicked_id) else {
        return;
    };
    let tag = items[idx].tag.trim().to_uppercase();
    let tipo = items[idx].tipo;

    if !is_item_manual(&items[idx]) {
        return;
    }

    if is_contactor_breaker(&items[idx]) {
        let tripped = !sim.get(clicked_id).manual_latched;
        set_contactor_trip(items, sim, clicked_id, tripped);
        return;
    }

    if matches!(tipo, 8020 | 8021) {
        let positions = if tipo == 8020 { 3 } else { 4 };
        let next_pos = (sim.get(clicked_id).switch_pos + 1) % positions;
        let active = next_pos != 0;
        {
            let s = sim.get_mut(clicked_id);
            s.switch_pos = next_pos;
            s.manual_latched = active;
            s.fault = false;
        }
        if !tag.is_empty() {
            for item in items {
                if item.tipo == tipo && item.tag.trim().eq_ignore_ascii_case(&tag) {
                    let s = sim.get_mut(item.id);
                    s.switch_pos = next_pos;
                    s.manual_latched = active;
                    s.fault = false;
                }
            }
        }
        return;
    }

    let new_state = !sim.get(clicked_id).manual_latched;
    {
        let s = sim.get_mut(clicked_id);
        s.manual_latched = new_state;
        s.blown_poles = 0;
        if new_state {
            s.fault = false;
        }
    }

    if !tag.is_empty() {
        for item in items {
            let is_match = if tipo == 8023 {
                matches!(item.tipo, 8000..=8015 | 8023 | 8030..=8034)
            } else {
                is_item_manual(item) && !is_contactor_breaker(item)
            };
            if item.tag.trim().eq_ignore_ascii_case(&tag) && is_match {
                let s = sim.get_mut(item.id);
                s.manual_latched = new_state;
                s.blown_poles = 0;
                if new_state {
                    s.fault = false;
                }
            }
        }
    }
}

pub fn toggle_component_on_click(doc: &mut SchematicDocument, clicked_id: i32) {
    toggle_component_on_click_state(&doc.items, &mut doc.sim, clicked_id);
}

/// Define explicitamente o estado manual (`pressed`) de todos os botões/chaves/disjuntores com a `tag` informada.
pub fn set_manual_by_tag_state(
    items: &[SchematicItem],
    sim: &mut SimState,
    tag: &str,
    pressed: bool,
) {
    let target = tag.trim();
    for item in items {
        if item.tag.trim().eq_ignore_ascii_case(target)
            && is_item_manual(item)
            && !is_contactor_breaker(item)
        {
            let s = sim.get_mut(item.id);
            s.manual_latched = pressed;
            s.blown_poles = 0;
            if pressed {
                s.fault = false;
            }
        }
    }
}

pub fn set_manual_by_tag(doc: &mut SchematicDocument, tag: &str, pressed: bool) {
    set_manual_by_tag_state(&doc.items, &mut doc.sim, tag, pressed);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_protective_device_poles_mapping() {
        assert_eq!(protective_device_poles(5000), &[(0, 1)]);
        assert_eq!(protective_device_poles(6002), &[(0, 2), (1, 3)]);
        assert_eq!(protective_device_poles(6008), &[(0, 2), (1, 3)]);
        assert_eq!(protective_device_poles(5003), &[(0, 3), (1, 4), (2, 5)]);
        assert_eq!(
            protective_device_poles(6004),
            &[(0, 4), (1, 5), (2, 6), (3, 7)]
        );
        assert_eq!(protective_device_poles(9999), &[]);
    }

    #[test]
    fn test_qet_classification_rules() {
        assert!(is_qet_switch_or_button("main_switch"));
        assert!(is_qet_switch_or_button("push_button_no"));
        assert!(!is_qet_switch_or_button("power_supply_dc"));

        assert!(is_qet_splitter_or_passive("distributor_block"));
        assert!(is_qet_connector_or_terminal("terminal_block_2p"));
        assert!(is_qet_load("ac_motor_3phase"));
        assert!(is_qet_source_dc_pos("battery_12v"));
        assert!(is_qet_source_ground("earth_ground"));
    }

    #[test]
    fn test_pneumatic_valves_momentary_vs_latching() {
        use crate::model::SchematicItem;

        let mut btn_item = SchematicItem::new_symbol(10, 20000, 0, 0, "-V1");
        btn_item.symbol_id = Some("PVWM1".to_string()); // Botão pulsador 3/2

        let mut sel_item = SchematicItem::new_symbol(20, 20000, 0, 0, "-V2");
        sel_item.symbol_id = Some("PVWM8".to_string()); // Seletor bi-estável 5/2

        assert!(is_item_momentary(&btn_item));
        assert!(!is_item_momentary(&sel_item));
        assert!(is_item_manual(&btn_item));
        assert!(is_item_manual(&sel_item));

        let items = vec![btn_item.clone(), sel_item.clone()];
        let mut sim = SimState::default();

        // Pressiona o botão
        press_component_on_sim_state(&items, &mut sim, 10);
        assert!(sim.get(10).manual_latched);

        // Solta o botão -> retorna para repouso
        release_component_on_sim_state(&items, &mut sim, 10);
        assert!(!sim.get(10).manual_latched);

        // Clica no seletor -> comuta e retém
        press_component_on_sim_state(&items, &mut sim, 20);
        assert!(sim.get(20).manual_latched);
        release_component_on_sim_state(&items, &mut sim, 20);
        assert!(sim.get(20).manual_latched); // Permanece acionado!

        // Clica novamente no seletor -> retorna para repouso
        press_component_on_sim_state(&items, &mut sim, 20);
        assert!(!sim.get(20).manual_latched);
    }
}
