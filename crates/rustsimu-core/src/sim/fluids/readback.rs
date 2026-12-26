//! O estado das peças de ar e de óleo de volta à folha: as hastes, os carretéis, os contactos.

use std::collections::HashMap;

use fluidos::contrato::{EstadoCarretel, Valvula};
use fluidos::motor::{Dispositivo, MotorFluidos};
use fluidos::oleo::PecaOleo;

use super::cylinders::is_cylinder_class;
use super::motor::ports_of;
use super::oil::mirror_oil_part;
use crate::model::network::NetworkGraph;
use crate::model::{ItemSimState, SchematicItem, SimState};
use crate::symbols::pneu::classe::fluidsim_class_of;
use crate::symbols::pneu::valvula::{self, ConfigValvula};
use crate::symbols::pneu::{hidraulica, qet_hidraulico, valvulas_ar};

/// Passa para o estado de cada item o curso, a posição da válvula, o contacto ou a pressão.
pub(super) fn show_parts(
    items: &[SchematicItem],
    network: &NetworkGraph,
    motor: &MotorFluidos,
    sim: &mut SimState,
    dt_ms: u64,
) {
    for (idx, item) in items.iter().enumerate() {
        if let Some(class) = fluidsim_class_of(item) {
            let part = Part {
                item,
                motor,
                ports: &|| ports_of(network, idx, item),
            };
            part.show(&class, sim.get_mut(item.id), dt_ms);
        }
    }
}

struct Part<'a> {
    item: &'a SchematicItem,
    motor: &'a MotorFluidos,
    /// O nó de cada via, calculado só para as peças que o leem.
    ports: &'a dyn Fn() -> HashMap<String, u32>,
}

impl Part<'_> {
    fn id(&self) -> u32 {
        self.item.id as u32
    }

    fn show(&self, class: &str, s: &mut ItemSimState, dt_ms: u64) {
        let (id, motor) = (self.id(), self.motor);
        match class {
            c if valvula::e_configuravel(c) => {
                if let Some(cfg) = ConfigValvula::de_codigo(c) {
                    let oil = || match motor.peca_oleo(id) {
                        Some(PecaOleo::Direcional { valvula, .. }) => Some(valvula),
                        _ => None,
                    };
                    if let Some(valve) = self.air_valve().or_else(oil) {
                        let position = cfg.posicao_do_estado(valve.estado);
                        mirror_configurable(s, &cfg, position, dt_ms);
                    }
                }
            }
            c if is_cylinder_class(c) => {
                let piston = motor.pistao(id);
                s.active = piston.is_some_and(|p| p.pos() >= 0.5);
                // Reusa timer_elapsed_ms como pos_pm (0..=1000) para o canvas interpolar a haste.
                s.timer_elapsed_ms = piston.map_or(0, |p| u64::from(p.pos_pm));
            }
            valvulas_ar::VENTOSA => {
                // Agarra a peça quando a via 1 está em vácuo.
                s.vacuum_active = self.in_vacuum("1");
                s.active = s.vacuum_active;
                s.timer_elapsed_ms = if s.vacuum_active { 1000 } else { 0 };
            }
            c if valvulas_ar::tem_esfera(c) => {
                // A esfera vai para o lado da via com menos pressão: com mais pressão na 2 do que
                // na 1, fica do lado da 1 (posição 1000).
                let ports = (self.ports)();
                let kpa = |via: &str| ports.get(via).map_or(0, |&no| motor.pressao_kpa(no));
                s.timer_elapsed_ms = if kpa("2") > kpa("1") { 1000 } else { 0 };
            }
            "152841" | hidraulica::MANOMETRO => {
                let ports = (self.ports)();
                let node = ports.get("1").or_else(|| ports.values().next());
                let kpa = motor.pressao_kpa(node.copied().unwrap_or(0));
                s.active = kpa > 0;
                // Reusa timer_elapsed_ms como pressão em kPa (ex.: 600 = 0.60 MPa, 0 = 0.00 MPa).
                s.timer_elapsed_ms = u64::from(kpa);
            }
            "PSW1" | "PEW" => s.active = self.pressure_switch_closed(),
            // Gerador de vácuo: a via 2 em vácuo, para os vacuostatos que o vigiam.
            "PAV1" => s.vacuum_active = self.in_vacuum("2"),
            c if hidraulica::peca_da_classe(c).is_some() || qet_hidraulico::classe_propria(c) => {
                mirror_oil_part(s, motor.peca_oleo(id), dt_ms);
            }
            "PSG1" => s.active = motor.fim_de_curso_ativo(id).unwrap_or(false),
            c if c.starts_with("PVW") => {
                if let Some(valve) = self.air_valve() {
                    mirror_spool(s, valve, dt_ms);
                }
            }
            "PVG2" | "PVG3" => {
                s.active = motor.dispositivos.iter().any(|d| {
                    matches!(
                        d,
                        Dispositivo::Temporizador { id: i, valvula, .. }
                            if *i == id && valvula.estado == EstadoCarretel::Acionado
                    )
                });
            }
            "PAR2" => s.active = motor.motor_girando(id).unwrap_or(false),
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

    fn in_vacuum(&self, via: &str) -> bool {
        let vacuum = &self.motor.nos_vacuo;
        (self.ports)().get(via).is_some_and(|n| vacuum.contains(n))
    }

    /// Com uma pressão de ajuste no valor ("3 bar"), só fecha a partir dela; sem ajuste, fecha
    /// com qualquer pressão. O vácuo nunca o fecha.
    fn pressure_switch_closed(&self) -> bool {
        let closed = self.motor.contato_fechado(self.id()).unwrap_or(false);
        match hidraulica::pressao_kpa(&self.item.value).filter(|&k| k > 0) {
            Some(set) => {
                let node = (self.ports)().get("1").copied();
                closed && node.map_or(0, |n| self.motor.pressao_kpa(n)) >= set
            }
            None => closed,
        }
    }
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

/// Tempo que o carretel desenhado leva de um extremo ao outro.
const SPOOL_TRAVEL_MS: u64 = 160;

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
    let ease = |now: i64, target: i64, step: i64| {
        if now < target {
            (now + step).min(target)
        } else {
            (now - step).max(target)
        }
    };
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
