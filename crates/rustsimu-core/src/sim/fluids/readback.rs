//! O estado das peças de ar e de óleo de volta à folha: as hastes, os carretéis, os contactos.

use crate::base::tables::HashMap;

use fluidos::contrato::{EstadoCarretel, Valvula};
use fluidos::motor::{Carretel, Dispositivo, MotorFluidos};

use super::actuators;
use super::blocks;
use super::flow;
use super::meters;
use super::motor::ports_of;
use super::native;
use super::oil::mirror_oil_part;
use super::oil_actuators;
use super::oil_flow;
use super::oil_meters;
use super::oil_regulators;
use super::oil_supply;
use super::proportional;
use super::sensors;
use super::treatment;
use super::vacuum;
use super::valves::previous;
use crate::model::network::NetworkGraph;
use crate::model::{ItemSimState, SchematicItem, SimState};
use crate::symbols::pneu::classe::fluidsim_class_of;
use crate::symbols::pneu::symbols::estado_do_manometro;
use crate::symbols::pneu::tratamento::VALVULA_DE_PARTIDA;
use crate::symbols::pneu::valvula::{self, ConfigValvula};
use crate::symbols::pneu::valvulas_fixas::{
    canais_do_permil, permil_dos_canais, AMPLIFICADOR, DIRECIONAIS_DE_AR, PERMIL_DE_UM_PASSO,
};
use crate::symbols::pneu::{hidraulica, qet_hidraulico};

/// Passa para o estado de cada item o curso, a posição da válvula, o contacto ou a pressão.
pub(super) fn show_parts(
    items: &[SchematicItem],
    network: &NetworkGraph,
    motor: &MotorFluidos,
    sim: &mut SimState,
    asked: &dyn Fn(&SchematicItem, &str) -> f64,
    dt_ms: u64,
) {
    for (idx, item) in items.iter().enumerate() {
        if native::is_native(item) {
            native::show(item, motor, sim.get_mut(item.id));
        } else if let Some(class) = fluidsim_class_of(item) {
            let part = Part {
                item,
                motor,
                ports: &|| ports_of(network, idx, item),
                asked: asked(item, &class),
            };
            part.show(&class, sim.get_mut(item.id), dt_ms);
            let before = sim.sensors.get(&item.id);
            let ports = || ports_of(network, idx, item);
            if let Some(read) = sensors::measure(item, &class, &ports, motor, before) {
                sim.get_mut(item.id).timer_elapsed_ms = sensors::shown(&read);
                sim.sensors.insert(item.id, read);
            }
        }
    }
}

struct Part<'a> {
    item: &'a SchematicItem,
    motor: &'a MotorFluidos,
    /// O nó de cada via, calculado só para as peças que o leem.
    ports: &'a dyn Fn() -> HashMap<String, u32>,
    /// A parte da corrente que o amplificador lhe dá.
    asked: f64,
}

impl Part<'_> {
    fn id(&self) -> u32 {
        self.item.id as u32
    }

    fn show(&self, class: &str, s: &mut ItemSimState, dt_ms: u64) {
        let (id, motor) = (self.id(), self.motor);
        if proportional::show(self.item, class, self.ports, motor, s, self.asked)
            || treatment::show(self.item, class, motor, s)
            // Antes das simples: também têm uma retenção, uma válvula «E»…
            || vacuum::show(self.item, motor, s)
            || blocks::show(self.item, class, motor, s, dt_ms)
            || flow::show(self.item, class, motor, s, dt_ms)
            // Antes das de ar: um cilindro de óleo mostra-se como os outros.
            || oil_actuators::show(self.item, class, motor, s)
            || actuators::show(self.item, class, motor, s)
            || meters::show(self.item, class, self.ports, motor, s)
            || oil_meters::show(self.item, class, self.ports, motor, s)
            || oil_regulators::show(self.item, class, self.ports, motor, s)
            || oil_supply::show(self.item, class, motor, s)
            || oil_flow::show(self.item, class, motor, s)
        {
            return;
        }
        match class {
            c if valvula::e_configuravel(c) => {
                if let Some(cfg) = ConfigValvula::de_codigo(c) {
                    if let Some((valve, _)) = previous(motor, id).next() {
                        let position = cfg.posicao_do_estado(valve.estado);
                        mirror_configurable(s, &cfg, position, dt_ms);
                    }
                }
            }
            hidraulica::MANOMETRO => {
                let ports = (self.ports)();
                let node = ports.get("1").or_else(|| ports.values().next());
                let node = node.copied().unwrap_or(0);
                show_pressure(s, motor, node);
            }
            c if hidraulica::peca_da_classe(c).is_some() || qet_hidraulico::classe_propria(c) => {
                mirror_oil_part(s, motor.peca_oleo(id), dt_ms);
            }
            AMPLIFICADOR => {
                let acts = |(valve, spool): (&Valvula, Option<&Carretel>)| {
                    spool.is_some_and(|c| valve.estado.posicao(c.posicoes) != c.inicial)
                };
                let mut on = previous(motor, id).map(acts);
                let mut next = || on.next().unwrap_or(false);
                mirror_channels(s, [next(), next()], dt_ms);
            }
            c if DIRECIONAIS_DE_AR.contains(&c) || matches!(c, "PSG1" | VALVULA_DE_PARTIDA) => {
                if let Some(valve) = self.air_valve() {
                    mirror_spool(s, valve, dt_ms);
                }
            }
            _ => {}
        }
    }

    /// A direcional de ar deste item.
    fn air_valve(&self) -> Option<&Valvula> {
        self.motor.dispositivos.iter().find_map(|d| match d {
            Dispositivo::Direcional { id, valvula, .. } if *id == self.id() => Some(valvula),
            _ => None,
        })
    }
}

/// A pressão de um nó no mostrador de um manómetro ou de um reservatório, também a de vácuo.
/// Reusa `timer_elapsed_ms` como pressão em kPa (600 = 0,60 MPa).
pub(super) fn show_pressure(s: &mut ItemSimState, motor: &MotorFluidos, node: u32) {
    let kpa = match motor.pressao_kpa(node) {
        0 => motor.manometrica_kpa(node).min(0.0).round(),
        kpa => f64::from(kpa),
    };
    s.active = kpa != 0.0;
    s.timer_elapsed_ms = estado_do_manometro(kpa);
}

/// Posição desenhada de uma válvula configurável: desliza até à casa `pos`.
///
/// `timer_elapsed_ms` guarda a permilagem desenhada (ver `valvula::svg_da_chave`) e
/// `valve_spool` a posição mais um; a zero, a válvula ainda não foi desenhada e salta logo para lá.
fn mirror_configurable(s: &mut ItemSimState, cfg: &ConfigValvula, pos: usize, dt_ms: u64) {
    let target = valvula::permil_da_posicao(cfg, pos) as i64;
    let now = s.timer_elapsed_ms.min(1000) as i64;
    let step = (dt_ms * 1000 / SPOOL_TRAVEL_MS) as i64 / (cfg.casas.len() as i64 - 1).max(1);
    s.timer_elapsed_ms = if s.valve_spool == 0 {
        target as u64
    } else if now < target {
        (now + step).min(target) as u64
    } else {
        (now - step).max(target) as u64
    };
    s.valve_spool = pos as i8 + 1;
    s.active = pos != cfg.inicial;
}

/// Os dois canais de um amplificador: cada um desliza até onde o dele está.
pub(super) fn mirror_channels(s: &mut ItemSimState, on: [bool; 2], dt_ms: u64) {
    let step = (dt_ms * 1000 / SPOOL_TRAVEL_MS).max(PERMIL_DE_UM_PASSO) as i64;
    let mut at = canais_do_permil(s.timer_elapsed_ms);
    for (now, on) in at.iter_mut().zip(on) {
        let target = i64::from(on) * 1000;
        *now = if dt_ms == 0 {
            *now
        } else {
            ease(*now as i64, target, step) as u64
        };
    }
    s.timer_elapsed_ms = permil_dos_canais(at);
    s.active = on.contains(&true);
}

fn ease(now: i64, target: i64, step: i64) -> i64 {
    if now < target {
        (now + step).min(target)
    } else {
        (now - step).max(target)
    }
}

/// Tempo que o carretel desenhado leva de um extremo ao outro.
const SPOOL_TRAVEL_MS: u64 = 160;

/// Onde vai a gaveta que estava em `now` e desliza para o repouso ou para o fim.
pub(super) fn ease_spool(now: u64, on: bool, dt_ms: u64) -> u64 {
    let step = (dt_ms * 1000 / SPOOL_TRAVEL_MS) as i64;
    ease(now.min(1000) as i64, i64::from(on) * 1000, step) as u64
}

/// Espelha a posição de uma válvula e faz deslizar o desenho até lá.
pub(super) fn mirror_spool(s: &mut ItemSimState, valvula: &Valvula, dt_ms: u64) {
    let three_positions = valvula.tem_centro();
    s.valve_spool = match valvula.estado {
        EstadoCarretel::Acionado => 1,
        EstadoCarretel::Repouso if three_positions => -1,
        _ => 0,
    };
    s.active = s.valve_spool != 0;
    let step = (dt_ms * 1000 / SPOOL_TRAVEL_MS) as i64;
    let now = s.timer_elapsed_ms.min(1000) as i64;
    s.timer_elapsed_ms = if three_positions {
        // `0..=500` é o lado `a` e `501..=1000` o `b` (ver `svg_hidraulico`): passa-se sempre
        // pelo centro.
        let now = if now <= 500 { now } else { 500 - now };
        let next = ease(now, i64::from(s.valve_spool) * 500, step / 2);
        if next >= 0 {
            next as u64
        } else {
            (500 - next) as u64
        }
    } else {
        ease(now, i64::from(s.valve_spool) * 1000, step) as u64
    };
}
