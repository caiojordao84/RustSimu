//! A alimentação e o tratamento do ar da folha, no cálculo: cada peça são uma ou mais resistências,
//! volumes e válvulas em série, com nós que a folha não mostra.

use fluidos::contrato::{Acionamento, EstadoCarretel};
use fluidos::motor::{
    valvula_3_2_nc, Alivio, Dispositivo, MotorFluidos, Porta, Trata, COPO_ML, ENGATE_LPM,
};

use super::air::AirPart;
use super::motor::internal_node;
use super::readback::show_pressure;
use super::valves::previous;
use crate::model::{ItemSimState, SchematicItem, SimState};
use crate::symbols::params::{
    self,
    air::{NOMINAL_FLOW, VOLUME},
    supply::{
        CLOGGED, CLOGGED_FLOW, FILTER_FLOW, MAX_FLOW, PRECHARGE, PRESSURE, REGULATOR_FLOW,
        VALVE_FLOW,
    },
};
use crate::symbols::pneu::classe::fluidsim_class_of;
use crate::symbols::pneu::tratamento as t;
use crate::text::i18n::AppLanguage;

/// O volume entre duas peças de uma unidade montada (l).
const INSIDE_L: f64 = 0.01;
/// Quanto a saída de uma unidade montada desce até a reguladora abrir toda (kPa).
const SERVICE_BAND_KPA: f64 = 50.0;
/// A água a partir da qual o copo se mostra com condensado (ml).
const SHOWN_ML: f64 = 1.0;
/// O ar a partir do qual se diz que passa (l/min).
const FLOWS_LPM: f64 = 0.5;

/// Um ajuste em MPa, em kPa.
pub(super) fn kpa(item: &SchematicItem, key: &str) -> f64 {
    // Os `f32` dos ficheiros trazem casas a mais.
    (params::number(item, key).unwrap_or(0.0) * 1e4).round() / 10.0
}

impl AirPart<'_> {
    pub(super) fn setting(&self, key: &str) -> f64 {
        params::number(self.item, key).unwrap_or(0.0)
    }

    /// Junta ao cálculo uma peça desta família; `false` se não for uma delas.
    pub(super) fn add_treatment(&self, m: &mut MotorFluidos) -> bool {
        let (Some(first), id) = (self.port("1"), self.id()) else {
            return false;
        };
        match self.class {
            t::FONTE => {
                m.set_fonte_config(id, kpa(self.item, PRESSURE), self.setting(MAX_FLOW));
                *m.litros.entry(first).or_default() += self.setting(VOLUME);
                m.dispositivos.push(Dispositivo::Fonte { id, no: first });
            }
            c if t::e_compressor(c) => {
                let saida = self.port_or_own("2");
                *m.litros.entry(saida).or_default() += self.setting(VOLUME);
                m.dispositivos.push(Dispositivo::Compressor {
                    id,
                    succao: first,
                    saida,
                    ajuste_kpa: kpa(self.item, PRESSURE),
                    maximo_lpm: self.setting(MAX_FLOW),
                });
            }
            t::UNIDADE | t::UNIDADE_SIMPLES => {
                let filtered = self.filter(m, first);
                self.regulate(m, filtered, self.port_or_own("2"));
            }
            t::VALVULA_DE_PARTIDA => self.startup_valve(m, first),
            t::DISTRIBUIDOR => m.dispositivos.push(Dispositivo::Distribuidor {
                id,
                entrada: first,
                saidas: outlets(|via| self.port(via)),
                nominal_lpm: ENGATE_LPM,
            }),
            c if t::e_reservatorio(c) => self.reservoir(m, first),
            _ => return self.in_line(m, first),
        }
        true
    }

    /// O caudal nominal de um filtro, ou o que ele ainda deixa passar entupido.
    fn filter_flow(&self, key: &str) -> f64 {
        match params::has_fault(self.item, CLOGGED) {
            true => self.setting(CLOGGED_FLOW),
            false => self.setting(key),
        }
    }

    /// Um nó só desta peça, entre duas partes dela.
    pub(super) fn between(&self, m: &mut MotorFluidos, via: &str) -> u32 {
        let no = internal_node(self.id(), via);
        m.garante_no(no);
        m.litros.insert(no, INSIDE_L);
        no
    }

    fn drain(&self, m: &mut MotorFluidos, copo: u32) {
        let fora = self.port_or_own("D");
        m.garante_no(fora);
        m.dispositivos.push(Dispositivo::Dreno {
            id: self.id(),
            copo,
            fora,
            automatico: t::dreno_automatico(self.class),
            aberto: false,
        });
    }

    /// O filtro com copo de uma unidade montada. Devolve o nó a seguir a ele.
    fn filter(&self, m: &mut MotorFluidos, entrada: u32) -> u32 {
        let saida = self.between(m, "F");
        m.dispositivos.push(Dispositivo::Tratamento {
            id: self.id(),
            entrada,
            saida,
            nominal_lpm: self.filter_flow(FILTER_FLOW),
            trata: Trata::Separa,
        });
        self.drain(m, entrada);
        saida
    }

    fn regulate(&self, m: &mut MotorFluidos, entrada: u32, saida: u32) {
        m.dispositivos.push(Dispositivo::Regulador {
            id: self.id(),
            entrada,
            saida,
            ajuste_kpa: kpa(self.item, PRESSURE).max(0.0).round() as u32,
            faixa_kpa: SERVICE_BAND_KPA,
            nominal_lpm: self.setting(REGULATOR_FLOW),
            alivio: Alivio::Atmosfera,
        });
    }

    /// Filtro, reguladora de pouco caudal e uma 3/2 à mão, que desligada esvazia a rede pela via 3.
    fn startup_valve(&self, m: &mut MotorFluidos, entrada: u32) {
        let id = self.id();
        let filtered = self.filter(m, entrada);
        let regulated = self.between(m, "R");
        self.regulate(m, filtered, regulated);
        let (saida, escape) = (self.port_or_own("2"), self.port_or_own("3"));
        m.garante_no(escape);
        m.dispositivos.push(Dispositivo::Escape { id, no: escape });
        m.nominais.insert(id, self.setting(VALVE_FLOW));
        let before = previous(self.previous, id).next();
        let state = before.map_or(EstadoCarretel::Repouso, |(valve, _)| valve.estado);
        m.dispositivos.push(Dispositivo::Direcional {
            id,
            valvula: valvula_3_2_nc(state, vec![Acionamento::Manual]),
            portas: vec![
                Porta::nova("1", regulated),
                Porta::nova("2", saida),
                Porta::nova("3", escape),
            ],
            carretel: None,
        });
    }

    fn reservoir(&self, m: &mut MotorFluidos, first: u32) {
        let interior = reservoir_node(self.id());
        m.garante_no(interior);
        m.litros.insert(interior, self.setting(VOLUME));
        m.pre_cargas.insert(interior, kpa(self.item, PRECHARGE));
        m.dispositivos.push(Dispositivo::Deposito {
            id: self.id(),
            vias: [Some(first), self.port("2")]
                .into_iter()
                .flatten()
                .collect(),
            interior,
        });
    }

    /// As que só têm uma passagem de 1 para 2.
    fn in_line(&self, m: &mut MotorFluidos, entrada: u32) -> bool {
        let trata = match self.class {
            t::FILTRO => Trata::Filtra,
            t::LUBRIFICADOR => Trata::Lubrifica,
            t::RESFRIADOR => Trata::Arrefece,
            t::SECADOR => Trata::Seca,
            c if t::dreno_manual(c) || t::dreno_automatico(c) => {
                self.drain(m, entrada);
                Trata::Separa
            }
            _ => return false,
        };
        m.dispositivos.push(Dispositivo::Tratamento {
            id: self.id(),
            entrada,
            saida: self.port_or_own("2"),
            nominal_lpm: self.filter_flow(NOMINAL_FLOW),
            trata,
        });
        true
    }
}

fn reservoir_node(id: u32) -> u32 {
    internal_node(id, "V")
}

/// Os nós das saídas de um distribuidor, da 2.1 à 2.8.
fn outlets(port: impl Fn(&str) -> Option<u32>) -> Vec<u32> {
    (1..=t::SAIDAS)
        .filter_map(|k| port(&format!("2.{k}")))
        .collect()
}

/// A mão nas peças desta família: os drenos, a válvula de partida e a vazão do compressor.
pub(super) fn apply_commands(item: &SchematicItem, sim: &SimState, m: &mut MotorFluidos) {
    let state = sim.get(item.id);
    for d in m
        .dispositivos
        .iter_mut()
        .filter(|d| d.id() == item.id as u32)
    {
        match d {
            // A alavanca da válvula de partida também é um comando, mas não o do dreno.
            Dispositivo::Dreno { aberto, .. } => {
                let class = fluidsim_class_of(item).unwrap_or_default();
                *aberto = state.manual_latched && t::dreno_manual(&class);
            }
            Dispositivo::Compressor { maximo_lpm, .. } if state.drive_setpoint_custom => {
                let wanted = f64::from(state.drive_setpoint_tenths) / 10.0;
                *maximo_lpm = wanted.clamp(0.0, *maximo_lpm);
            }
            _ => {}
        }
    }
}

/// O que a peça mostra na folha; `false` se não for uma destas.
pub(super) fn show(
    item: &SchematicItem,
    class: &str,
    m: &MotorFluidos,
    s: &mut ItemSimState,
) -> bool {
    let id = item.id as u32;
    let running = m.a_trabalhar.contains(&id);
    let water = m.condensado.get(&id).copied().unwrap_or(0.0);
    match class {
        c if t::e_compressor(c) => {
            s.active = running;
            let lpm = flow(m, id);
            s.drive_level_tenths = (lpm * 10.0).round() as i32;
        }
        t::LUBRIFICADOR => s.active = flow(m, id) >= FLOWS_LPM,
        t::DISTRIBUIDOR => {
            let ports = m.dispositivos.iter().find_map(|d| match d {
                Dispositivo::Distribuidor { id: i, saidas, .. } if *i == id => Some(saidas),
                _ => None,
            });
            let linked = ports.into_iter().flatten().enumerate();
            s.timer_elapsed_ms = linked
                .filter(|(_, no)| m.ligado(**no))
                .map(|(k, _)| 1 << k)
                .sum();
        }
        c if t::e_reservatorio(c) => show_pressure(s, m, reservoir_node(id)),
        c if t::dreno_manual(c) || t::dreno_automatico(c) => {
            s.active = running || (t::dreno_manual(c) && s.manual_latched);
            s.timer_elapsed_ms = match (s.active, water >= SHOWN_ML) {
                (true, _) => 2,
                (false, true) => 1,
                (false, false) => 0,
            };
        }
        t::FILTRO | t::RESFRIADOR | t::SECADOR | t::FONTE => {}
        _ => return false,
    }
    true
}

/// O ar que a peça deixa passar, em l/min de ar livre.
fn flow(m: &MotorFluidos, id: u32) -> f64 {
    let node = m.dispositivos.iter().find_map(|d| match d {
        Dispositivo::Compressor { id: i, saida, .. } if *i == id => Some(*saida),
        // Numa unidade montada, o que sai do filtro entra logo na parte a seguir.
        Dispositivo::Tratamento { id: i, entrada, .. } if *i == id => Some(*entrada),
        _ => None,
    });
    node.map_or(0.0, |no| m.caudal_lpm(id, no).abs())
}

/// Deita fora de uma vez a água do copo; `false` se ele estava vazio.
pub fn empty_bowl(sim: &mut SimState, id: i32) -> bool {
    sim.fluids.condensado.remove(&(id as u32)).is_some()
}

/// O que se lê numa destas peças durante a simulação: o que ela faz ao ar que passa.
pub fn treatment_reading(
    lang: AppLanguage,
    item: &SchematicItem,
    sim: &SimState,
) -> Option<String> {
    let class = fluidsim_class_of(item)?;
    let (m, id) = (&sim.fluids, item.id as u32);
    let number = |value: f64, places: usize| {
        let text = format!("{value:.places$}");
        match lang {
            AppLanguage::En => text,
            _ => text.replace('.', ","),
        }
    };
    let after = m.dispositivos.iter().find_map(|d| match d {
        Dispositivo::Compressor { id: i, saida, .. }
        | Dispositivo::Tratamento { id: i, saida, .. }
            if *i == id =>
        {
            m.ar.get(saida)
        }
        _ => None,
    });
    let air = after.copied().unwrap_or_default();
    let lpm = number(flow(m, id), 0);
    Some(match class.as_str() {
        c if t::e_compressor(c) => match sim.get(item.id).active {
            true => lang.format(
                "Comprimindo {} l/min, a {} °C",
                &[&lpm, &number(air.temperatura, 0)],
            ),
            false => lang.tr("Parado").to_string(),
        },
        c if t::e_reservatorio(c) => {
            // Aos centésimos, para um vácuo muito pequeno não sair «-0,00».
            let kpa = m.manometrica_kpa(reservoir_node(id));
            format!("{} MPa", number((kpa / 10.0).round() / 100.0 + 0.0, 2))
        }
        t::FILTRO => format!("{lpm} l/min"),
        t::RESFRIADOR => format!("{lpm} l/min · {} °C", number(air.temperatura, 0)),
        t::SECADOR => lang.format("{} l/min · água {} g/m³", &[&lpm, &number(air.agua, 1)]),
        t::LUBRIFICADOR => lang.format("{} l/min · óleo {} mg/m³", &[&lpm, &number(air.oleo, 0)]),
        c if t::dreno_manual(c) || t::dreno_automatico(c) || c == t::VALVULA_DE_PARTIDA => {
            let water = m.condensado.get(&id).copied().unwrap_or(0.0);
            lang.format(
                "{} l/min · copo {} de {} ml",
                &[&lpm, &number(water, 1), &number(COPO_ML, 0)],
            )
        }
        c => {
            return super::vacuum::reading(lang, (m, id), &number)
                .or_else(|| super::blocks::reading(lang, (item, c), m, &number))
                .or_else(|| super::flow::reading(lang, c, (m, id), &number))
        }
    })
}
