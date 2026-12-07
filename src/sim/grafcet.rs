//! Engine de Execução GRAFCET / SFC IEC 60848 (Barra 14: `10100..=10112`).
//! Inclui parser recursivo de receptividades (`TRANSICION_GRAFCET.cpp`) e qualificadores (`ACCION_GRAFCET.cpp`).

use std::collections::{HashMap, HashSet, VecDeque};

use crate::model::{SchematicItem, SimState};
use crate::sim::graph::NetworkGraph;
use crate::sim::ladder::{lookup_prev_var, lookup_var, normalize_var_key, set_var};

#[derive(Debug, Clone, PartialEq, Eq)]
enum Tok {
    Ident(String),
    Or,     // '+'
    And,    // '*'
    Not,    // '_' ou '!'
    LParen, // '('
    RParen, // ')'
}

fn tokenize_grafcet(input: &str) -> Vec<Tok> {
    let mut out = Vec::new();
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        match c {
            '+' => {
                out.push(Tok::Or);
                i += 1;
            }
            '*' | '&' => {
                out.push(Tok::And);
                i += 1;
            }
            '_' | '!' | '~' => {
                out.push(Tok::Not);
                i += 1;
            }
            '(' => {
                out.push(Tok::LParen);
                i += 1;
            }
            ')' => {
                out.push(Tok::RParen);
                i += 1;
            }
            _ => {
                let start = i;
                while i < chars.len()
                    && !chars[i].is_whitespace()
                    && !matches!(chars[i], '+' | '*' | '&' | '(' | ')' | '!')
                {
                    // '_' só separa token no início; dentro de nome como TEMP_1 é caractere válido
                    i += 1;
                }
                let word: String = chars[start..i].iter().collect();
                if !word.is_empty() {
                    out.push(Tok::Ident(word));
                }
            }
        }
    }
    out
}

fn parse_duration_ms(raw: &str) -> Option<u64> {
    let up = raw.trim().to_ascii_lowercase();
    if let Some(num) = up.strip_suffix("ms") {
        let v = num.trim().replace(',', ".").parse::<f64>().ok()?;
        return Some((v.max(0.0)).round() as u64);
    }
    if let Some(num) = up.strip_suffix('s') {
        let v = num.trim().replace(',', ".").parse::<f64>().ok()?;
        return Some((v.max(0.0) * 1000.0).round() as u64);
    }
    if let Some(num) = up.strip_suffix('m') {
        let v = num.trim().replace(',', ".").parse::<f64>().ok()?;
        return Some((v.max(0.0) * 60_000.0).round() as u64);
    }
    let v = up.replace(',', ".").parse::<f64>().ok()?;
    Some((v.max(0.0) * 1000.0).round() as u64)
}

fn eval_atom(ident: &str, items: &[SchematicItem], sim: &SimState) -> bool {
    let trimmed = ident.trim();
    if trimmed.is_empty() || trimmed == "1" {
        return true;
    }
    if trimmed == "0" {
        return false;
    }
    let up = trimmed.to_ascii_uppercase();
    if up == "TRUE" {
        return true;
    }
    if up == "FALSE" {
        return false;
    }
    // Temporização de etapa GRAFCET: `<tempo>/<Etapa>` ex: `5s/X2` ou `500ms/X1`
    if let Some((dur_part, step_part)) = up.split_once('/') {
        if let Some(req_ms) = parse_duration_ms(dur_part) {
            let target_norm = normalize_var_key(step_part);
            for it in items {
                if matches!(it.tipo, 10100 | 10101 | 10111)
                    && normalize_var_key(&it.tag) == target_norm
                    && sim.get(it.id).active
                {
                    let elapsed = sim.grafcet_step_ms.get(&it.id).copied().unwrap_or(0);
                    return elapsed >= req_ms;
                }
            }
            return false;
        }
    }
    lookup_var(sim, trimmed)
}

struct Parser<'a> {
    toks: &'a [Tok],
    pos: usize,
    items: &'a [SchematicItem],
    sim: &'a SimState,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.pos)
    }

    fn parse_or(&mut self) -> bool {
        let mut lhs = self.parse_and();
        while matches!(self.peek(), Some(Tok::Or)) {
            self.pos += 1;
            let rhs = self.parse_and();
            lhs = lhs || rhs;
        }
        lhs
    }

    fn parse_and(&mut self) -> bool {
        let mut lhs = self.parse_unary();
        while matches!(self.peek(), Some(Tok::And)) {
            self.pos += 1;
            let rhs = self.parse_unary();
            lhs = lhs && rhs;
        }
        lhs
    }

    fn parse_unary(&mut self) -> bool {
        if matches!(self.peek(), Some(Tok::Not)) {
            self.pos += 1;
            return !self.parse_unary();
        }
        if let Some(Tok::Ident(w)) = self.peek() {
            let up = w.to_ascii_uppercase();
            if up == "FP" {
                self.pos += 1;
                if let Some(Tok::Ident(var_name)) = self.peek().cloned() {
                    self.pos += 1;
                    return lookup_var(self.sim, &var_name)
                        && !lookup_prev_var(self.sim, &var_name);
                }
                return false;
            }
            if up == "FN" {
                self.pos += 1;
                if let Some(Tok::Ident(var_name)) = self.peek().cloned() {
                    self.pos += 1;
                    return !lookup_var(self.sim, &var_name)
                        && lookup_prev_var(self.sim, &var_name);
                }
                return false;
            }
            if up == "NOT" {
                self.pos += 1;
                return !self.parse_unary();
            }
        }
        self.parse_primary()
    }

    fn parse_primary(&mut self) -> bool {
        match self.peek().cloned() {
            Some(Tok::LParen) => {
                self.pos += 1;
                let v = self.parse_or();
                if matches!(self.peek(), Some(Tok::RParen)) {
                    self.pos += 1;
                }
                v
            }
            Some(Tok::Ident(w)) => {
                self.pos += 1;
                eval_atom(&w, self.items, self.sim)
            }
            _ => false,
        }
    }
}

/// Avalia expressão booleana de transição GRAFCET (`*`, `+`, `_`, `()`, `FP`, `FN`, `5s/X2`).
pub fn eval_grafcet_expr(expr: &str, items: &[SchematicItem], sim: &SimState) -> bool {
    let trimmed = expr.trim();
    if trimmed.is_empty() {
        return true;
    }
    let toks = tokenize_grafcet(trimmed);
    if toks.is_empty() {
        return true;
    }
    let mut p = Parser {
        toks: &toks,
        pos: 0,
        items,
        sim,
    };
    p.parse_or()
}

/// Constrói mapa de adjacência estrutural conectando fios (`base_adj`), `10106`, `10112`, `10109/10110` e `10108->10107`.
fn build_flow_neighbors(
    items: &[SchematicItem],
    network: &NetworkGraph,
) -> (Vec<HashSet<usize>>, HashMap<usize, Vec<usize>>) {
    let mut node_to_items: HashMap<usize, Vec<usize>> = HashMap::new();
    for (idx, _) in items.iter().enumerate() {
        if let Some(pins) = network.item_pin_nodes.get(&idx) {
            for &n in pins {
                node_to_items.entry(n).or_default().push(idx);
            }
        }
    }

    // Mapeia cada nó para toda sua malha de fios (base_adj) + links passivos (10106, 10112, 10109, 10110)
    let n_nodes = network.num_nodes();
    let mut passive_adj = network.base_adj.clone();
    for (idx, item) in items.iter().enumerate() {
        let Some(p) = network.item_pin_nodes.get(&idx) else {
            continue;
        };
        if matches!(item.tipo, 10106) && p.len() >= 2 {
            passive_adj[p[0]].push(p[1]);
            passive_adj[p[1]].push(p[0]);
        } else if matches!(item.tipo, 10109 | 10110 | 10112) && p.len() >= 3 {
            passive_adj[p[0]].push(p[1]);
            passive_adj[p[1]].push(p[0]);
            passive_adj[p[0]].push(p[2]);
            passive_adj[p[2]].push(p[0]);
        }
    }

    // Saltos explícitos: 10108 (Saída salto) -> 10107 (Entrada salto com mesmo tag)
    let mut jump_targets: HashMap<String, Vec<usize>> = HashMap::new();
    for (idx, item) in items.iter().enumerate() {
        if item.tipo == 10107 {
            let t = normalize_var_key(&item.tag);
            if !t.is_empty() {
                if let Some(p) = network.item_pin_nodes.get(&idx) {
                    if !p.is_empty() {
                        jump_targets.entry(t).or_default().push(p[0]);
                    }
                }
            }
        }
    }
    for (idx, item) in items.iter().enumerate() {
        if item.tipo == 10108 {
            let t = normalize_var_key(&item.tag);
            if let (Some(p), Some(dests)) = (network.item_pin_nodes.get(&idx), jump_targets.get(&t))
            {
                if let Some(&src_node) = p.first() {
                    for &dst_node in dests {
                        passive_adj[src_node].push(dst_node);
                    }
                }
            }
        }
    }

    // Para cada nó inicial, calcula o conjunto de nós atingíveis apenas por conexões passivas
    let mut reachable_sets = vec![HashSet::new(); n_nodes];
    for (start, slot) in reachable_sets.iter_mut().enumerate() {
        let mut q = VecDeque::new();
        slot.insert(start);
        q.push_back(start);
        while let Some(u) = q.pop_front() {
            for &v in &passive_adj[u] {
                if slot.insert(v) {
                    q.push_back(v);
                }
            }
        }
    }

    (reachable_sets, node_to_items)
}

/// Coleta todas as etapas a montante de uma transição `T` (pino `IN`), atravessando `10105` (AND conv).
fn upstream_steps_for_transition(
    t_idx: usize,
    items: &[SchematicItem],
    network: &NetworkGraph,
    reach: &[HashSet<usize>],
    node_items: &HashMap<usize, Vec<usize>>,
) -> Vec<usize> {
    let mut steps = Vec::new();
    let Some(t_pins) = network.item_pin_nodes.get(&t_idx) else {
        return steps;
    };
    if t_pins.is_empty() {
        return steps;
    }

    let mut queue = VecDeque::new();
    let mut visited_nodes = HashSet::new();
    queue.push_back(t_pins[0]);

    while let Some(n) = queue.pop_front() {
        if !visited_nodes.insert(n) {
            continue;
        }
        for &rn in &reach[n] {
            if let Some(owners) = node_items.get(&rn) {
                for &oid in owners {
                    let it = &items[oid];
                    let op = &network.item_pin_nodes[&oid];
                    if matches!(it.tipo, 10100 | 10101 | 10111) && op.len() >= 2 && op[1] == rn {
                        if !steps.contains(&oid) {
                            steps.push(oid);
                        }
                    } else if it.tipo == 10105 && op.len() >= 3 && op[2] == rn {
                        // Convergência em E (=): necessita TODAS as entradas I1 e I2
                        queue.push_back(op[0]);
                        queue.push_back(op[1]);
                    } else if it.tipo == 10104 && op.len() >= 3 && (op[1] == rn || op[2] == rn) {
                        queue.push_back(op[0]);
                    }
                }
            }
        }
    }
    steps
}

/// Coleta todas as etapas a jusante de uma transição `T` (pino `OUT`), atravessando `10104` (AND div).
fn downstream_steps_for_transition(
    t_idx: usize,
    items: &[SchematicItem],
    network: &NetworkGraph,
    reach: &[HashSet<usize>],
    node_items: &HashMap<usize, Vec<usize>>,
) -> Vec<usize> {
    let mut steps = Vec::new();
    let Some(t_pins) = network.item_pin_nodes.get(&t_idx) else {
        return steps;
    };
    if t_pins.len() < 2 {
        return steps;
    }

    let mut queue = VecDeque::new();
    let mut visited_nodes = HashSet::new();
    queue.push_back(t_pins[1]);

    while let Some(n) = queue.pop_front() {
        if !visited_nodes.insert(n) {
            continue;
        }
        for &rn in &reach[n] {
            if let Some(owners) = node_items.get(&rn) {
                for &oid in owners {
                    let it = &items[oid];
                    let op = &network.item_pin_nodes[&oid];
                    if matches!(it.tipo, 10100 | 10101 | 10111) && !op.is_empty() && op[0] == rn {
                        if !steps.contains(&oid) {
                            steps.push(oid);
                        }
                    } else if it.tipo == 10104 && op.len() >= 3 && op[0] == rn {
                        // Divergência em E (=): ativa TODAS as saídas O1 e O2
                        queue.push_back(op[1]);
                        queue.push_back(op[2]);
                    } else if it.tipo == 10105 && op.len() >= 3 && (op[0] == rn || op[1] == rn) {
                        queue.push_back(op[2]);
                    }
                }
            }
        }
    }
    steps
}

/// Coleta todas as ações `10103` ligadas horizontalmente ao pino `ACT` de uma etapa.
fn actions_for_step(
    step_idx: usize,
    items: &[SchematicItem],
    network: &NetworkGraph,
    reach: &[HashSet<usize>],
    node_items: &HashMap<usize, Vec<usize>>,
) -> Vec<usize> {
    let mut actions = Vec::new();
    let Some(sp) = network.item_pin_nodes.get(&step_idx) else {
        return actions;
    };
    if sp.len() < 3 {
        return actions;
    }
    let mut queue = VecDeque::new();
    let mut visited = HashSet::new();
    queue.push_back(sp[2]);
    while let Some(n) = queue.pop_front() {
        if !visited.insert(n) {
            continue;
        }
        for &rn in &reach[n] {
            if let Some(owners) = node_items.get(&rn) {
                for &oid in owners {
                    let it = &items[oid];
                    let op = &network.item_pin_nodes[&oid];
                    if it.tipo == 10103 && !op.is_empty() && op[0] == rn && !actions.contains(&oid)
                    {
                        actions.push(oid);
                        if op.len() >= 2 {
                            queue.push_back(op[1]);
                        }
                    }
                }
            }
        }
    }
    actions
}

fn action_qualifier_and_param(item: &SchematicItem) -> (char, String, u64) {
    let raw_val = if !item.value.trim().is_empty() {
        item.value.trim()
    } else if !item.pins[2].trim().is_empty() {
        item.pins[2].trim()
    } else {
        "N"
    };
    let mut parts = raw_val.split_whitespace();
    let q_str = parts.next().unwrap_or("N").to_ascii_uppercase();
    let qual = q_str.chars().next().unwrap_or('N');
    let inline_arg = parts.collect::<Vec<_>>().join(" ");
    let arg = if !inline_arg.is_empty() {
        inline_arg
    } else {
        item.pins[3].trim().to_string()
    };

    let scale_mult = match item.pins[4].trim().to_ascii_lowercase().as_str() {
        "x10" | "10" => 10_000u64,
        "x60" | "60" => 60_000u64,
        "ms" => 1u64,
        _ => 1000u64,
    };
    let dur_ms = if let Some(ms) = parse_duration_ms(&arg) {
        if item.pins[4].trim().is_empty() {
            ms
        } else {
            let base = arg.trim().replace(',', ".").parse::<f64>().unwrap_or(1.0);
            (base.max(0.0) * scale_mult as f64).round() as u64
        }
    } else {
        1000
    };

    (qual, arg, dur_ms)
}

/// Executa um passo do motor GRAFCET IEC 60848 (`10100..=10112`), atualizando etapas ativas,
/// temporizadores de etapa e qualificadores de ação (`N, S, R, C, D, L, P`).
/// Retorna `true` se houve alteração de etapas ou ações capaz de impactar o circuito elétrico/Ladder.
pub fn step_grafcet(
    items: &[SchematicItem],
    sim: &mut SimState,
    network: &NetworkGraph,
    energized_coils: &mut HashSet<String>,
    dt_ms: u64,
) -> bool {
    let has_grafcet = items
        .iter()
        .any(|i| matches!(i.tipo, 10100 | 10101 | 10102 | 10103 | 10111));
    if !has_grafcet {
        return false;
    }

    let mut changed = false;
    let mut newly_activated_steps = HashSet::new();

    // 1. Inicialização das etapas iniciais (10100) no 1º tick
    if !sim.grafcet_initialized {
        sim.grafcet_initialized = true;
        for item in items {
            if item.tipo == 10100 {
                let st = sim.get_mut(item.id);
                st.active = true;
                sim.grafcet_step_ms.insert(item.id, 0);
                newly_activated_steps.insert(item.id);
                set_var(&mut sim.logic_vars, &item.tag, true);
                changed = true;
            }
        }
    } else {
        for item in items {
            if matches!(item.tipo, 10100 | 10101 | 10111) && sim.get(item.id).active {
                let entry = sim.grafcet_step_ms.entry(item.id).or_insert(0);
                *entry = entry.saturating_add(dt_ms);
            }
        }
    }

    let (reach, node_items) = build_flow_neighbors(items, network);

    // 2. Avaliar todas as transições `10102` sincronamente sobre o estado atual
    let mut to_deactivate = Vec::new();
    let mut to_activate = Vec::new();

    for (t_idx, item) in items.iter().enumerate() {
        if item.tipo != 10102 {
            continue;
        }
        let up_steps = upstream_steps_for_transition(t_idx, items, network, &reach, &node_items);
        if up_steps.is_empty() {
            sim.get_mut(item.id).active = false;
            continue;
        }
        let all_up_active = up_steps
            .iter()
            .all(|&s_idx| sim.get(items[s_idx].id).active);
        let cond_ok = eval_grafcet_expr(&item.value, items, sim);
        let fire = all_up_active && cond_ok;
        sim.get_mut(item.id).active = fire;

        if fire {
            to_deactivate.extend(up_steps);
            let down_steps =
                downstream_steps_for_transition(t_idx, items, network, &reach, &node_items);
            to_activate.extend(down_steps);
        }
    }

    // 3. Regra IEC 60848: desativa e depois ativa (ativação tem prioridade sobre desativação)
    if !to_deactivate.is_empty() || !to_activate.is_empty() {
        changed = true;
        for s_idx in to_deactivate {
            let sid = items[s_idx].id;
            sim.get_mut(sid).active = false;
            sim.grafcet_step_ms.remove(&sid);
        }
        for s_idx in to_activate {
            let sid = items[s_idx].id;
            let was_active = sim.get(sid).active;
            sim.get_mut(sid).active = true;
            if !was_active {
                sim.grafcet_step_ms.insert(sid, 0);
                newly_activated_steps.insert(sid);
            }
        }
    }

    // 4. Atualiza variáveis das etapas (`X0`, `X1`, ...) e avalia ações `10103` associadas
    for item in items {
        if matches!(item.tipo, 10100 | 10101 | 10111) {
            let act = sim.get(item.id).active;
            set_var(&mut sim.logic_vars, &item.tag, act);
        } else if item.tipo == 10103 {
            sim.get_mut(item.id).active = false;
        }
    }

    for (s_idx, step_item) in items.iter().enumerate() {
        if !matches!(step_item.tipo, 10100 | 10101 | 10111) {
            continue;
        }
        let step_active = sim.get(step_item.id).active;
        if !step_active {
            continue;
        }
        let dwell_ms = sim.grafcet_step_ms.get(&step_item.id).copied().unwrap_or(0);
        let just_entered = newly_activated_steps.contains(&step_item.id);
        let act_indices = actions_for_step(s_idx, items, network, &reach, &node_items);

        for a_idx in act_indices {
            let act_item = &items[a_idx];
            let (qual, arg, dur_ms) = action_qualifier_and_param(act_item);
            let target_up = act_item.tag.trim().to_ascii_uppercase();
            let target_norm = normalize_var_key(&target_up);
            if target_norm.is_empty() {
                continue;
            }

            let mut fire_output = false;
            match qual {
                'N' => fire_output = true,
                'C' => {
                    fire_output = eval_grafcet_expr(&arg, items, sim);
                }
                'D' => {
                    fire_output = dwell_ms >= dur_ms;
                }
                'L' => {
                    fire_output = dwell_ms < dur_ms;
                }
                'P' => {
                    fire_output = just_entered;
                }
                'S' => {
                    fire_output = true;
                    sim.set_reset_vars.insert(target_norm.clone(), true);
                    sim.set_reset_vars.insert(format!("-{target_norm}"), true);
                    sim.set_reset_vars.insert(target_up.clone(), true);
                }
                'R' => {
                    let prefixed = format!("-{target_norm}");
                    sim.set_reset_vars.insert(target_norm.clone(), false);
                    sim.set_reset_vars.insert(prefixed.clone(), false);
                    sim.set_reset_vars.insert(target_up.clone(), false);
                    energized_coils.remove(&target_up);
                    energized_coils.remove(&target_norm);
                    energized_coils.remove(&prefixed);
                    set_var(&mut sim.logic_vars, &target_up, false);
                }
                _ => {
                    fire_output = true;
                }
            }

            if fire_output {
                sim.get_mut(act_item.id).active = true;
                energized_coils.insert(target_up.clone());
                energized_coils.insert(format!("-{target_norm}"));
                energized_coils.insert(target_norm);
                set_var(&mut sim.logic_vars, &target_up, true);
                changed = true;
            }
        }
    }

    changed
}
