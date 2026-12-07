//! Ponte bidirecional de troca E/S compatível com `PC_SIMU 3.0` (`10200` Entradas / `10201` Saídas)
//! e comando `Intercambio E/S (PLC)` (`0x801F`).

use std::collections::HashMap;

use crate::model::{SchematicItem, SimState};
use crate::sim::ladder::lookup_var;

/// Retorna os 8 nomes de variáveis configurados numa tabela `10200` (Entradas) ou `10201` (Saídas).
pub fn pc_simu_table_vars(item: &SchematicItem) -> [String; 8] {
    let prefix = if item.tipo == 10200 { 'I' } else { 'Q' };
    std::array::from_fn(|i| {
        let raw = item.pins[i].trim();
        if raw.is_empty() {
            format!("{prefix}0.{i}")
        } else {
            raw.to_ascii_uppercase()
        }
    })
}

/// Frame textual compacto de troca E/S entre RustSimu (`CADe_SIMU`) e `PC_SIMU 3.0`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PcSimuExchangeFrame {
    pub input_byte: u8,
    pub output_byte: u8,
    pub named_bits: HashMap<String, bool>,
}

impl PcSimuExchangeFrame {
    /// Serializa as saídas atuais (`10201` + `Q0.0..Q0.7`) no formato de troca `PC_SIMU`.
    pub fn encode_outputs(items: &[SchematicItem], sim: &SimState) -> String {
        let mut q_byte = 0u8;
        let mut pairs = Vec::new();
        for bit in 0..8 {
            let k = format!("Q0.{bit}");
            let v = sim
                .pc_simu_outputs
                .get(&k)
                .copied()
                .unwrap_or_else(|| lookup_var(sim, &k));
            if v {
                q_byte |= 1 << bit;
            }
        }
        for item in items {
            if item.tipo == 10201 {
                for (bit, var) in pc_simu_table_vars(item).into_iter().enumerate() {
                    let v = sim
                        .pc_simu_outputs
                        .get(&var)
                        .copied()
                        .unwrap_or_else(|| lookup_var(sim, &var));
                    if v && bit < 8 {
                        q_byte |= 1 << bit;
                    }
                    pairs.push(format!("{var}={}", if v { 1 } else { 0 }));
                }
            }
        }
        if pairs.is_empty() {
            format!("PCSIMU;QB0={q_byte:02X}")
        } else {
            format!("PCSIMU;QB0={q_byte:02X};VARS={}", pairs.join(","))
        }
    }

    /// Decodifica um frame de entrada recebido de `PC_SIMU 3.0` atualizando `sim.pc_simu_inputs`.
    /// Aceita `PCSIMU;IB0=<hex>;VARS=I0.0=1,I0.1=0` ou pares `CHAVE=0|1`.
    pub fn decode_inputs(
        frame_text: &str,
        items: &[SchematicItem],
        sim: &mut SimState,
    ) -> Result<usize, String> {
        let trimmed = frame_text.trim();
        if trimmed.is_empty() {
            return Err("Frame PC_SIMU vazio".to_string());
        }
        let mut applied = 0usize;
        let mut parsed_ib0: Option<u8> = None;

        for part in trimmed.split(';') {
            let p = part.trim();
            if p.is_empty() || p.eq_ignore_ascii_case("PCSIMU") {
                continue;
            }
            if let Some(hex_str) = p.strip_prefix("IB0=") {
                let b = u8::from_str_radix(hex_str.trim(), 16)
                    .map_err(|e| format!("Byte IB0 inválido '{hex_str}': {e}"))?;
                parsed_ib0 = Some(b);
                for bit in 0..8 {
                    let val = ((b >> bit) & 1) == 1;
                    sim.pc_simu_inputs.insert(format!("I0.{bit}"), val);
                    applied += 1;
                }
            } else if let Some(vars_part) = p.strip_prefix("VARS=") {
                for kv in vars_part.split(',') {
                    if let Some((k, v)) = kv.trim().split_once('=') {
                        let key = k.trim().to_ascii_uppercase();
                        let val = matches!(v.trim(), "1" | "true" | "TRUE");
                        sim.pc_simu_inputs.insert(key, val);
                        applied += 1;
                    }
                }
            } else if let Some((k, v)) = p.split_once('=') {
                let key = k.trim().to_ascii_uppercase();
                let val = matches!(v.trim(), "1" | "true" | "TRUE");
                sim.pc_simu_inputs.insert(key, val);
                applied += 1;
            }
        }

        // Propaga IB0 para mapeamentos customizados nas tabelas `10200` se não sobrescritos em VARS
        if let Some(b) = parsed_ib0 {
            for item in items {
                if item.tipo == 10200 {
                    for (bit, var) in pc_simu_table_vars(item).into_iter().enumerate() {
                        let val = ((b >> bit) & 1) == 1;
                        sim.pc_simu_inputs.entry(var).or_insert(val);
                    }
                }
            }
        }

        if applied == 0 {
            return Err("Nenhum campo reconhecido no frame PC_SIMU".to_string());
        }
        Ok(applied)
    }
}
