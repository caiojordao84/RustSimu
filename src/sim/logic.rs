//! Simulador de Lógica Digital / FBD (Barra 12: `10000..=10099`).
//! Modelo unificado de nível lógico: `HIGH = DcPos | L1 | L2 | L3`, `LOW = outros`.

use std::collections::{HashSet, VecDeque};

use crate::model::{Potential, SchematicItem, SimState};
use crate::sim::graph::NetworkGraph;

/// Retorna `true` se o potencial elétrico representa nível lógico ALTO (`1`).
#[inline]
pub fn is_potential_logic_high(p: Potential) -> bool {
    matches!(
        p,
        Potential::DcPos | Potential::L1 | Potential::L2 | Potential::L3
    )
}

/// Converte dígito hexadecimal/BCD (`0..=15`) para máscara de 7 segmentos (`bit 0=a .. bit 6=g`).
pub fn bcd_to_7seg_mask(digit: u8) -> u8 {
    match digit & 0x0F {
        0x0 => 0b011_1111, // a,b,c,d,e,f
        0x1 => 0b000_0110, // b,c
        0x2 => 0b101_1011, // a,b,d,e,g
        0x3 => 0b100_1111, // a,b,c,d,g
        0x4 => 0b110_0110, // b,c,f,g
        0x5 => 0b110_1101, // a,c,d,f,g
        0x6 => 0b111_1101, // a,c,d,e,f,g
        0x7 => 0b000_0111, // a,b,c
        0x8 => 0b111_1111, // a..g
        0x9 => 0b110_1111, // a,b,c,d,f,g
        0xA => 0b111_0111, // A
        0xB => 0b111_1100, // b
        0xC => 0b011_1001, // C
        0xD => 0b101_1110, // d
        0xE => 0b111_1001, // E
        _ => 0b111_0001,   // F
    }
}

#[inline]
pub fn is_combinational_gate(tipo: i32) -> bool {
    matches!(tipo, 10000 | 10010 | 10020 | 10030 | 10056 | 10057 | 10096)
}

fn logic_preset_ms(item: &SchematicItem) -> u64 {
    let raw = if !item.value.trim().is_empty() {
        item.value.trim()
    } else if !item.pins[3].trim().is_empty() {
        item.pins[3].trim()
    } else {
        "1"
    };
    let secs = raw
        .replace(',', ".")
        .parse::<f64>()
        .unwrap_or(1.0)
        .max(0.05);
    (secs * 1000.0).round() as u64
}

fn counter_preset(item: &SchematicItem) -> u32 {
    item.value.trim().parse::<u32>().unwrap_or(5).max(1)
}

/// Injeta fontes lógicas primárias (`10086` Prueba, `10090` Preselector BCD e blocos sequenciais).
pub fn inject_logic_sources<F>(
    items: &[SchematicItem],
    sim: &mut SimState,
    network: &NetworkGraph,
    node_potentials: &mut [Potential],
    queue: &mut VecDeque<usize>,
    mut inject_fn: F,
) where
    F: FnMut(&mut [Potential], &mut VecDeque<usize>, usize, Potential),
{
    for (idx, item) in items.iter().enumerate() {
        let Some(p) = network.item_pin_nodes.get(&idx) else {
            continue;
        };
        match item.tipo {
            // 10086: Prueba 0/1 clicável
            10086 if !p.is_empty() => {
                let on = sim.get(item.id).manual_latched;
                let st = sim.get_mut(item.id);
                st.active = on;
                st.logic_out = if on { 1 } else { 0 };
                if on {
                    inject_fn(node_potentials, queue, p[0], Potential::DcPos);
                }
            }
            // 10090: Preselector BCD (0..9) -> B0..B3
            10090 if p.len() >= 4 => {
                let digit = (sim.get(item.id).counter_value % 10) as u8;
                let st = sim.get_mut(item.id);
                st.logic_out = digit;
                st.active = digit > 0;
                for (bit, &pin_node) in p.iter().take(4).enumerate() {
                    if ((digit >> bit) & 1) == 1 {
                        inject_fn(node_potentials, queue, pin_node, Potential::DcPos);
                    }
                }
            }
            // 10080 (RS) / 10081 (T-FF): pinos Q (2), /Q (3)
            10080 | 10081 if p.len() >= 4 => {
                let q = sim.get(item.id).active;
                let out_pin = if q { p[2] } else { p[3] };
                inject_fn(node_potentials, queue, out_pin, Potential::DcPos);
            }
            // 10082/10083/10084/10085/10097: temporizadores lógicos (IN/EN=0, Q=1)
            10082 | 10083 | 10084 | 10085 | 10097 if p.len() >= 2 => {
                if sim.get(item.id).active {
                    inject_fn(node_potentials, queue, p[1], Potential::DcPos);
                }
            }
            // 10079: Contador CTU (CU=0, R=1, Q=2)
            10079 if p.len() >= 3 => {
                if sim.get(item.id).active {
                    inject_fn(node_potentials, queue, p[2], Potential::DcPos);
                }
            }
            // 10091: Contador CTUD (CU=0, CD=1, R=2, Q=3)
            10091 if p.len() >= 4 => {
                if sim.get(item.id).active {
                    inject_fn(node_potentials, queue, p[3], Potential::DcPos);
                }
            }
            // 10093 / 10094 / 10099: Contadores 4 bits (Q0..Q3 nos pinos 2..=5)
            10093 | 10094 | 10099 if p.len() >= 6 => {
                let val = sim.get(item.id).logic_out & 0x0F;
                for bit in 0..4 {
                    if ((val >> bit) & 1) == 1 {
                        inject_fn(node_potentials, queue, p[2 + bit], Potential::DcPos);
                    }
                }
            }
            // 10098: Contador 4 bits ASC/DES (CLK=0, DIR=1, R=2, Q0..Q3 nos pinos 3..=6)
            10098 if p.len() >= 7 => {
                let val = sim.get(item.id).logic_out & 0x0F;
                for bit in 0..4 {
                    if ((val >> bit) & 1) == 1 {
                        inject_fn(node_potentials, queue, p[3 + bit], Potential::DcPos);
                    }
                }
            }
            _ => {}
        }
    }
}

fn compute_components(num_nodes: usize, adj: &[Vec<usize>]) -> Vec<usize> {
    let mut comp = vec![usize::MAX; num_nodes];
    let mut cid = 0;
    for s in 0..num_nodes {
        if comp[s] != usize::MAX {
            continue;
        }
        let mut q = VecDeque::new();
        comp[s] = cid;
        q.push_back(s);
        while let Some(u) = q.pop_front() {
            for &v in &adj[u] {
                if comp[v] == usize::MAX {
                    comp[v] = cid;
                    q.push_back(v);
                }
            }
        }
        cid += 1;
    }
    comp
}

/// Avalia portas combinacionais e decodificador `10096` respeitando ordem topológica de nets
/// depois que o BFS de fontes/contatos drenar a fila. Retorna `(progressed, injections)`.
pub fn evaluate_combinational_gates_level(
    items: &[SchematicItem],
    sim: &mut SimState,
    network: &NetworkGraph,
    adj: &[Vec<usize>],
    node_potentials: &[Potential],
    settled_gates: &mut HashSet<i32>,
) -> (bool, Vec<(usize, Potential)>) {
    let comp = compute_components(network.num_nodes(), adj);
    let mut injections = Vec::new();

    let mut unsettled_out_comps: Vec<(i32, HashSet<usize>)> = Vec::new();
    for (idx, item) in items.iter().enumerate() {
        if !is_combinational_gate(item.tipo) || settled_gates.contains(&item.id) {
            continue;
        }
        let Some(p) = network.item_pin_nodes.get(&idx) else {
            continue;
        };
        let mut outs = HashSet::new();
        match item.tipo {
            10056 if p.len() >= 2 => {
                outs.insert(comp[p[1]]);
            }
            10096 if p.len() >= 11 => {
                for &pn in &p[4..11] {
                    outs.insert(comp[pn]);
                }
            }
            _ if p.len() >= 3 => {
                outs.insert(comp[p[2]]);
            }
            _ => {}
        }
        unsettled_out_comps.push((item.id, outs));
    }

    if unsettled_out_comps.is_empty() {
        return (false, injections);
    }

    let mut ready_ids = Vec::new();
    for (idx, item) in items.iter().enumerate() {
        if !is_combinational_gate(item.tipo) || settled_gates.contains(&item.id) {
            continue;
        }
        let Some(p) = network.item_pin_nodes.get(&idx) else {
            continue;
        };
        let in_count = match item.tipo {
            10056 => 1,
            10096 => 4,
            _ => 2,
        };
        let mut blocked = false;
        for &pn in p.iter().take(in_count) {
            let ic = comp[pn];
            if unsettled_out_comps
                .iter()
                .any(|(other_id, outs)| *other_id != item.id && outs.contains(&ic))
            {
                blocked = true;
                break;
            }
        }
        if !blocked {
            ready_ids.push(idx);
        }
    }

    // Desempate determinístico caso haja ciclo combinacional real (ex: latch cruzado NAND/NOR)
    if ready_ids.is_empty() {
        if let Some((first_idx, _)) = items
            .iter()
            .enumerate()
            .find(|(_, it)| is_combinational_gate(it.tipo) && !settled_gates.contains(&it.id))
        {
            ready_ids.push(first_idx);
        }
    }

    let mut any_settled = false;
    for idx in ready_ids {
        let item = &items[idx];
        settled_gates.insert(item.id);
        any_settled = true;

        let Some(p) = network.item_pin_nodes.get(&idx) else {
            continue;
        };
        match item.tipo {
            10056 if p.len() >= 2 => {
                let raw_in = is_potential_logic_high(node_potentials[p[0]]);
                let inv = (item.subvariant & 1) != 0;
                let a = if inv { !raw_in } else { raw_in };
                let out = !a;
                let st = sim.get_mut(item.id);
                st.active = out;
                st.logic_out = if out { 1 } else { 0 };
                if out {
                    injections.push((p[1], Potential::DcPos));
                }
            }
            10000 | 10010 | 10020 | 10030 | 10057 if p.len() >= 3 => {
                let r1 = is_potential_logic_high(node_potentials[p[0]]);
                let r2 = is_potential_logic_high(node_potentials[p[1]]);
                let a = if (item.subvariant & 1) != 0 { !r1 } else { r1 };
                let b = if (item.subvariant & 2) != 0 { !r2 } else { r2 };
                let out = match item.tipo {
                    10000 => a && b,
                    10010 => a || b,
                    10020 => !(a && b),
                    10030 => !(a || b),
                    10057 => a ^ b,
                    _ => false,
                };
                let st = sim.get_mut(item.id);
                st.active = out;
                st.logic_out = if out { 1 } else { 0 };
                if out {
                    injections.push((p[2], Potential::DcPos));
                }
            }
            10096 if p.len() >= 11 => {
                let mut val = 0u8;
                for (bit, &pn) in p.iter().take(4).enumerate() {
                    if is_potential_logic_high(node_potentials[pn]) {
                        val |= 1 << bit;
                    }
                }
                let mask = bcd_to_7seg_mask(val);
                let st = sim.get_mut(item.id);
                st.logic_out = val;
                st.active = mask != 0;
                for seg in 0..7 {
                    if ((mask >> seg) & 1) == 1 {
                        injections.push((p[4 + seg], Potential::DcPos));
                    }
                }
            }
            _ => {}
        }
    }
    (any_settled, injections)
}

/// Atualiza o estado visual dos indicadores/displays digitais (`10087`, `10088`, `10089`) a partir dos potenciais finais.
pub fn update_logic_displays(
    items: &[SchematicItem],
    sim: &mut SimState,
    network: &NetworkGraph,
    final_potentials: &[Potential],
) {
    for (idx, item) in items.iter().enumerate() {
        let Some(p) = network.item_pin_nodes.get(&idx) else {
            continue;
        };
        match item.tipo {
            10087 if !p.is_empty() => {
                let high = is_potential_logic_high(final_potentials[p[0]]);
                let st = sim.get_mut(item.id);
                st.active = high;
                st.logic_out = if high { 1 } else { 0 };
            }
            10088 if p.len() >= 4 => {
                let mut val = 0u8;
                for (bit, &pn) in p.iter().take(4).enumerate() {
                    if is_potential_logic_high(final_potentials[pn]) {
                        val |= 1 << bit;
                    }
                }
                let st = sim.get_mut(item.id);
                st.logic_out = val;
                st.active = true;
            }
            10089 if p.len() >= 8 => {
                let mut mask = 0u8;
                for (seg, &pn) in p.iter().take(8).enumerate() {
                    if is_potential_logic_high(final_potentials[pn]) {
                        mask |= 1 << seg;
                    }
                }
                let st = sim.get_mut(item.id);
                st.logic_out = mask;
                st.active = mask != 0;
            }
            _ => {}
        }
    }
}

/// Avança flip-flops, temporizadores e contadores lógicos (`10079..=10085, 10091, 10093, 10094, 10097, 10098, 10099`).
/// Retorna `true` se alguma saída Q/Q0..Q3 mudou de estado.
pub fn step_sequential_logic(
    items: &[SchematicItem],
    sim: &mut SimState,
    network: &NetworkGraph,
    node_potentials: &[Potential],
    dt_ms: u64,
) -> bool {
    let mut changed = false;

    for (idx, item) in items.iter().enumerate() {
        let Some(p) = network.item_pin_nodes.get(&idx) else {
            continue;
        };
        match item.tipo {
            // 10080: Biestável RS (S=0, R=1)
            10080 if p.len() >= 2 => {
                let set_in = is_potential_logic_high(node_potentials[p[0]]);
                let rst_in = is_potential_logic_high(node_potentials[p[1]]);
                let st = sim.get_mut(item.id);
                let old = st.active;
                if rst_in {
                    st.latched_coil = false;
                } else if set_in {
                    st.latched_coil = true;
                }
                st.active = st.latched_coil;
                st.logic_out = if st.active { 1 } else { 0 };
                if st.active != old {
                    changed = true;
                }
            }
            // 10081: Divisor binário T-FF (CLK=0, R=1)
            10081 if p.len() >= 2 => {
                let clk = is_potential_logic_high(node_potentials[p[0]]);
                let rst = is_potential_logic_high(node_potentials[p[1]]);
                let st = sim.get_mut(item.id);
                let old = st.active;
                if rst {
                    st.latched_coil = false;
                } else if clk && !st.prev_input {
                    st.latched_coil = !st.latched_coil;
                }
                st.prev_input = clk;
                st.active = st.latched_coil;
                st.logic_out = if st.active { 1 } else { 0 };
                if st.active != old {
                    changed = true;
                }
            }
            // 10082: TON lógico
            10082 if !p.is_empty() => {
                let inp = is_potential_logic_high(node_potentials[p[0]]);
                let preset = logic_preset_ms(item);
                let st = sim.get_mut(item.id);
                let old = st.active;
                if inp {
                    st.timer_elapsed_ms = st.timer_elapsed_ms.saturating_add(dt_ms).min(preset);
                    st.active = st.timer_elapsed_ms >= preset;
                } else {
                    st.timer_elapsed_ms = 0;
                    st.active = false;
                }
                st.logic_out = if st.active { 1 } else { 0 };
                if st.active != old {
                    changed = true;
                }
            }
            // 10097: TP lógico (pulso na conexão por tempo preset)
            10097 if !p.is_empty() => {
                let inp = is_potential_logic_high(node_potentials[p[0]]);
                let preset = logic_preset_ms(item);
                let st = sim.get_mut(item.id);
                let old = st.active;
                if inp && !st.prev_input && !st.active {
                    st.timer_elapsed_ms = dt_ms;
                    st.active = st.timer_elapsed_ms < preset;
                } else if st.active {
                    st.timer_elapsed_ms = st.timer_elapsed_ms.saturating_add(dt_ms);
                    if st.timer_elapsed_ms >= preset {
                        st.active = false;
                        st.timer_elapsed_ms = 0;
                    }
                }
                st.prev_input = inp;
                st.logic_out = if st.active { 1 } else { 0 };
                if st.active != old {
                    changed = true;
                }
            }
            // 10083: TOF lógico
            10083 if !p.is_empty() => {
                let inp = is_potential_logic_high(node_potentials[p[0]]);
                let preset = logic_preset_ms(item);
                let st = sim.get_mut(item.id);
                let old = st.active;
                if inp {
                    st.active = true;
                    st.latched_coil = true;
                    st.timer_elapsed_ms = 0;
                } else if st.latched_coil {
                    st.timer_elapsed_ms = st.timer_elapsed_ms.saturating_add(dt_ms);
                    if st.timer_elapsed_ms >= preset {
                        st.active = false;
                        st.latched_coil = false;
                        st.timer_elapsed_ms = preset;
                    } else {
                        st.active = true;
                    }
                } else {
                    st.active = false;
                }
                st.logic_out = if st.active { 1 } else { 0 };
                if st.active != old {
                    changed = true;
                }
            }
            // 10084 / 10085: Intermitente e Gerador de Pulsos
            10084 | 10085 if !p.is_empty() => {
                let en = is_potential_logic_high(node_potentials[p[0]]);
                let half_period = logic_preset_ms(item);
                let st = sim.get_mut(item.id);
                let old = st.active;
                if en {
                    st.timer_elapsed_ms = st.timer_elapsed_ms.saturating_add(dt_ms);
                    let cycles = st.timer_elapsed_ms / half_period;
                    st.active = cycles.is_multiple_of(2);
                } else {
                    st.timer_elapsed_ms = 0;
                    st.active = false;
                }
                st.logic_out = if st.active { 1 } else { 0 };
                if st.active != old {
                    changed = true;
                }
            }
            // 10079: Contador CTU (CU=0, R=1)
            10079 if p.len() >= 2 => {
                let cu = is_potential_logic_high(node_potentials[p[0]]);
                let rst = is_potential_logic_high(node_potentials[p[1]]);
                let preset = counter_preset(item);
                let st = sim.get_mut(item.id);
                let old = st.active;
                if rst {
                    st.counter_value = 0;
                } else if cu && !st.prev_input {
                    st.counter_value = st.counter_value.saturating_add(1);
                }
                st.prev_input = cu;
                st.active = st.counter_value >= preset;
                st.logic_out = st.counter_value.min(255) as u8;
                if st.active != old {
                    changed = true;
                }
            }
            // 10091: Contador CTUD (CU=0, CD=1, R=2)
            10091 if p.len() >= 3 => {
                let cu = is_potential_logic_high(node_potentials[p[0]]);
                let cd = is_potential_logic_high(node_potentials[p[1]]);
                let rst = is_potential_logic_high(node_potentials[p[2]]);
                let preset = counter_preset(item);
                let st = sim.get_mut(item.id);
                let old = st.active;
                if rst {
                    st.counter_value = 0;
                } else {
                    if cu && !st.prev_input {
                        st.counter_value = st.counter_value.saturating_add(1);
                    }
                    if cd && !st.prev_input_b {
                        st.counter_value = st.counter_value.saturating_sub(1);
                    }
                }
                st.prev_input = cu;
                st.prev_input_b = cd;
                st.active = st.counter_value >= preset;
                st.logic_out = st.counter_value.min(255) as u8;
                if st.active != old {
                    changed = true;
                }
            }
            // 10093 (UP 0..15), 10094 (DOWN 15..0), 10099 (Décadas BCD 0..9)
            10093 | 10094 | 10099 if p.len() >= 2 => {
                let clk = is_potential_logic_high(node_potentials[p[0]]);
                let rst = is_potential_logic_high(node_potentials[p[1]]);
                let st = sim.get_mut(item.id);
                let old_val = st.logic_out;
                if rst {
                    st.counter_value = 0;
                } else if clk && !st.prev_input {
                    st.counter_value = match item.tipo {
                        10093 => (st.counter_value + 1) % 16,
                        10094 => (st.counter_value + 15) % 16,
                        _ => (st.counter_value + 1) % 10,
                    };
                }
                st.prev_input = clk;
                let new_val = (st.counter_value & 0x0F) as u8;
                st.logic_out = new_val;
                st.active = new_val > 0;
                if new_val != old_val {
                    changed = true;
                }
            }
            // 10098: Contador 4 bits ASC/DES (CLK=0, DIR=1, R=2)
            10098 if p.len() >= 3 => {
                let clk = is_potential_logic_high(node_potentials[p[0]]);
                let dir_down = is_potential_logic_high(node_potentials[p[1]]);
                let rst = is_potential_logic_high(node_potentials[p[2]]);
                let st = sim.get_mut(item.id);
                let old_val = st.logic_out;
                if rst {
                    st.counter_value = 0;
                } else if clk && !st.prev_input {
                    st.counter_value = if dir_down {
                        (st.counter_value + 15) % 16
                    } else {
                        (st.counter_value + 1) % 16
                    };
                }
                st.prev_input = clk;
                let new_val = (st.counter_value & 0x0F) as u8;
                st.logic_out = new_val;
                st.active = new_val > 0;
                if new_val != old_val {
                    changed = true;
                }
            }
            _ => {}
        }
    }

    changed
}
