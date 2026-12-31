//! Os medidores de ar da folha: o que põem no cálculo e o que leem dele.

use crate::base::tables::HashMap;

use fluidos::motor::{Dispositivo, MotorFluidos};

use super::air::AirPart;
use super::readback::show_pressure;
use super::treatment::kpa;
use crate::model::{ItemSimState, SchematicItem};
use crate::symbols::params::{self, air::NOMINAL_FLOW, flow::SWITCH_PRESSURE, meters as p};
use crate::symbols::pneu::medidores as v;
use crate::symbols::pneu::sensores;
use crate::symbols::pneu::symbols::estado_do_manometro;

/// Se só lê, sem nada seu no cálculo.
pub(super) fn only_reads(class: &str) -> bool {
    matches!(class, v::MANOMETRO | v::DIFERENCIAL | v::INDICADOR)
        || sensores::DE_AR.contains(&class) && !sensores::e_de_vazao(class)
}

impl AirPart<'_> {
    /// Junta ao cálculo uma peça desta família; `false` se não for uma delas.
    pub(super) fn add_meter(&self, m: &mut MotorFluidos) -> bool {
        if only_reads(self.class) {
            return true;
        }
        if !v::e_de_vazao(self.class) && !sensores::DE_AR.contains(&self.class) {
            return false;
        }
        let id = self.id();
        let [a, b] = ["1", "2"].map(|way| self.port_or_own(way));
        m.garante_no(a);
        m.garante_no(b);
        m.dispositivos.push(Dispositivo::Estrangulamento {
            id,
            a,
            b,
            abertura: 100.0,
            nominal_lpm: self.setting(NOMINAL_FLOW),
        });
        // O cálculo soma o ar das peças que aqui estão.
        let so_far = self.previous.totais.get(&id).copied().unwrap_or(0.0);
        m.totais.insert(id, so_far);
        true
    }
}

/// O que a peça mostra na folha; `false` se não for uma destas.
pub(super) fn show(
    item: &SchematicItem,
    class: &str,
    ports: &dyn Fn() -> HashMap<String, u32>,
    m: &MotorFluidos,
    s: &mut ItemSimState,
) -> bool {
    let at = |way: &str| m.manometrica_kpa(ports().get(way).copied().unwrap_or(0));
    match class {
        v::MANOMETRO if params::has_fault(item, p::OFF_SCALE) => {
            let slope = params::number(item, p::SLOPE).unwrap_or(1.0);
            let reads = slope * at("1") + kpa(item, p::ZERO_OFFSET);
            s.active = reads.round() != 0.0;
            s.timer_elapsed_ms = estado_do_manometro(reads);
        }
        v::MANOMETRO => show_pressure(s, m, ports().get("1").copied().unwrap_or(0)),
        v::DIFERENCIAL => {
            let reads = at("1") - at("2");
            s.active = reads.round() != 0.0;
            s.timer_elapsed_ms = estado_do_manometro(reads);
        }
        v::INDICADOR => {
            // A pressão assenta a uma fração de kPa do valor da fonte.
            s.active = at("1") >= kpa(item, SWITCH_PRESSURE) - 0.05;
        }
        c if v::e_de_vazao(c) => {
            let id = item.id as u32;
            let flow = m
                .caudal_lpm(id, ports().get("1").copied().unwrap_or(0))
                .abs();
            let total = params::choice(item, p::SHOWS) == Some(p::TOTAL);
            let reads = match total {
                true => m.totais.get(&id).copied().unwrap_or(0.0),
                false => flow,
            };
            s.active = flow >= 0.05;
            s.timer_elapsed_ms = v::leitura_de_vazao(reads, total);
        }
        _ => return false,
    }
    true
}
