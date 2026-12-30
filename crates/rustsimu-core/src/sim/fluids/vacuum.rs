//! Os geradores de vácuo, a ventosa e a economizadora da folha, no cálculo e de volta.

use fluidos::motor::{Dispositivo, Economia, Ejecao, MotorFluidos, Ventosa};

use super::air::AirPart;
use super::motor::internal_node;
use crate::model::{ItemSimState, SchematicItem, SimState};
use crate::symbols::params::{self, air::VOLUME, vacuum as p};
use crate::symbols::pneu::vacuo as v;
use crate::text::i18n::AppLanguage;

const GRAVITY: f64 = 9.81;
/// As passagens do reservatório do sopro (l/min).
const BLOW_OFF_LPM: f64 = 100.0;
/// Abaixo desta pressão o gerador não aspira, e o reservatório já não sopra (kPa).
const WORKS_KPA: f64 = 20.0;

/// Um ajuste em bar, em kPa.
pub(super) fn kpa_of_bar(item: &SchematicItem, key: &str) -> f64 {
    // Os `f32` dos ficheiros trazem casas a mais.
    (params::number(item, key).unwrap_or(0.0) * 1e5).round() / 1e3
}

/// A curva de um gerador, pelos ajustes da peça.
pub(super) fn ejection(item: &SchematicItem) -> Ejecao {
    let setting = |key| params::number(item, key).unwrap_or(0.0);
    Ejecao {
        vacuo_kpa: -kpa_of_bar(item, p::MAX_VACUUM),
        trabalho_kpa: kpa_of_bar(item, p::WORKING_PRESSURE),
        consumo_lpm: setting(p::AIR_CONSUMPTION),
        succao_lpm: setting(p::SUCTION_RATE),
    }
}

/// A ventosa e a carga dela, pelos ajustes da peça.
pub(super) fn suction_cup(item: &SchematicItem) -> Ventosa {
    let setting = |key| params::number(item, key).unwrap_or(0.0);
    Ventosa {
        encostada: !params::is_on(item, p::AWAY),
        diametro_mm: setting(p::DIAMETER),
        peso_n: setting(p::LOAD) * GRAVITY * setting(p::SAFETY_FACTOR),
        fuga_lpm: setting(p::LEAKAGE),
    }
}

impl AirPart<'_> {
    /// Junta ao cálculo uma peça desta família; `false` se não for uma delas.
    pub(super) fn add_vacuum(&self, m: &mut MotorFluidos) -> bool {
        let id = self.id();
        let first = self.port_or_own("1");
        let device = match self.class {
            c if v::e_gerador(c) => {
                let [succao, escape] = ["2", "3"].map(|via| self.port_or_own(via));
                if c == v::GERADOR_COM_SOPRO {
                    self.blow_off(m, first, succao);
                }
                Dispositivo::Ejetor {
                    id,
                    alimentacao: first,
                    succao,
                    escape,
                    ejecao: ejection(self.item),
                }
            }
            v::VENTOSA => Dispositivo::Ventosa {
                id,
                no: first,
                ventosa: suction_cup(self.item),
            },
            v::ECONOMIZADORA => Dispositivo::Economizadora {
                id,
                gerador: first,
                ventosa: self.port_or_own("2"),
                economia: Economia {
                    mola_kpa: [p::SPRING_MIN, p::SPRING_MAX].map(|key| kpa_of_bar(self.item, key)),
                    vazoes_lpm: [p::FLOW_MIN, p::FLOW_MAX].map(|key| self.setting(key)),
                },
            },
            _ => return false,
        };
        for no in device.nos() {
            m.garante_no(no);
        }
        m.dispositivos.push(device);
        true
    }

    /// O reservatório que se enche enquanto há alimentação, e que sopra pela via 2 ao cortá-la.
    fn blow_off(&self, m: &mut MotorFluidos, supply: u32, suction: u32) {
        let inside = blow_off_node(self.id());
        m.garante_no(inside);
        m.litros.insert(inside, self.setting(VOLUME));
        m.dispositivos.push(Dispositivo::EscapeRapido {
            id: self.id(),
            entrada: supply,
            saida: inside,
            escape: suction,
            nominais_lpm: [BLOW_OFF_LPM; 2],
        });
    }
}

fn blow_off_node(id: u32) -> u32 {
    internal_node(id, "V")
}

/// A mão que encosta a ventosa à peça, ou que a afasta.
pub(super) fn apply_commands(item: &SchematicItem, sim: &SimState, m: &mut MotorFluidos) {
    if !sim.is_latched(item.id) {
        return;
    }
    for d in &mut m.dispositivos {
        match d {
            Dispositivo::Ventosa { id, ventosa, .. } if *id == item.id as u32 => {
                ventosa.encostada = !ventosa.encostada;
            }
            _ => {}
        }
    }
}

/// O que a peça mostra na folha; `false` se não for uma destas.
pub(super) fn show(item: &SchematicItem, m: &MotorFluidos, s: &mut ItemSimState) -> bool {
    let id = item.id as u32;
    let kpa = |no: u32| m.manometrica_kpa(no);
    for d in m.dispositivos.iter().filter(|d| d.id() == id) {
        match d {
            Dispositivo::Ejetor {
                alimentacao,
                succao,
                ..
            } => {
                let stored = kpa(blow_off_node(id));
                let blows = stored > WORKS_KPA && stored > kpa(*alimentacao) + WORKS_KPA;
                s.vacuum_active = m.nos_vacuo.contains(succao);
                s.active = kpa(*alimentacao) >= WORKS_KPA && !blows;
                s.timer_elapsed_ms = match blows {
                    true => 2,
                    false => u64::from(s.active),
                };
            }
            Dispositivo::Ventosa { no, ventosa, .. } => {
                s.vacuum_active = m.nos_vacuo.contains(no);
                s.active = ventosa.segura(kpa(*no));
                s.timer_elapsed_ms = u64::from(ventosa.encostada) + u64::from(s.active);
            }
            Dispositivo::Economizadora {
                gerador,
                ventosa,
                economia,
                ..
            } => {
                s.active = kpa(*ventosa) - kpa(*gerador) >= economia.mola_kpa[1];
                s.timer_elapsed_ms = u64::from(s.active);
            }
            _ => continue,
        }
        return true;
    }
    false
}

/// O que se lê numa destas peças durante a simulação.
pub(super) fn reading(
    lang: AppLanguage,
    (m, id): (&MotorFluidos, u32),
    number: &dyn Fn(f64, usize) -> String,
) -> Option<String> {
    let bar = |no: u32| format!("{} bar", number(m.manometrica_kpa(no) / 100.0, 2));
    let mut own = m.dispositivos.iter().filter(|d| d.id() == id);
    own.find_map(|d| match d {
        Dispositivo::Ejetor { succao, .. } => Some(bar(*succao)),
        Dispositivo::Ventosa { no, ventosa, .. } => {
            let force = number(ventosa.forca_n(m.manometrica_kpa(*no)), 1);
            let needed = number(ventosa.peso_n, 1);
            let holds = lang.format("{} N de {} N", &[&force, &needed]);
            Some(format!("{} · {holds}", bar(*no)))
        }
        Dispositivo::Economizadora { ventosa, .. } => Some(bar(*ventosa)),
        _ => None,
    })
}
