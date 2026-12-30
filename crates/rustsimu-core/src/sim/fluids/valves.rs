//! As direcionais de ar e de óleo da folha, no cálculo: as forças de cada lado do carretel, os tempos e as
//! avarias que as propriedades da peça dizem.

use fluidos::contrato::{EstadoCarretel, Valvula};
use fluidos::motor::{Carretel, Dispositivo, Face, Lado, MotorFluidos, Porta};
use fluidos::oleo::PecaOleo;

use super::air::AirPart;
use crate::model::SchematicItem;
use crate::symbols::params::{
    self, air::NOMINAL_FLOW, oil_supply::RESISTANCE, valves as v, PartParams,
};
use crate::symbols::pneu::valvula::{LadoId, Meio};
use crate::symbols::pneu::valvulas_fixas::{corpos, Corpo, AMPLIFICADOR};

/// O amplificador já comuta com um sinal de 0,1 bar.
const AMPLIFIER_PILOT_N: f64 = 1.3;

/// Os valores dos ajustes de uma direcional. Uma peça que não tem algum deles na ficha trabalha com
/// o valor inicial das outras.
pub(super) struct Settings<'a> {
    item: &'a SchematicItem,
    part: Option<&'static PartParams>,
}

impl<'a> Settings<'a> {
    pub(super) fn of(item: &'a SchematicItem) -> Self {
        let part = params::of(item);
        Self { item, part }
    }

    fn value(&self, key: &str, otherwise: f64) -> f64 {
        let own = self.part.and_then(|p| p.param(key));
        let text = own.map(|p| params::text(self.item, p));
        text.and_then(|t| t.parse().ok()).unwrap_or(otherwise)
    }

    fn fault(&self, key: &str) -> bool {
        params::has_fault(self.item, key)
    }

    pub(super) fn min_voltage(&self) -> f64 {
        self.value(v::MIN_VOLTAGE, 20.0)
    }

    /// A força do solenoide do lado `side` (`0` é o esquerdo).
    pub(super) fn solenoid(&self, side: usize) -> f64 {
        self.value(v::SOLENOID_FORCE[side], 70.0)
    }

    /// A força da mão, da came e do íman.
    pub(super) fn contact(&self, side: usize) -> f64 {
        self.value(v::CONTACT_FORCE[side], 100.0)
    }
}

impl AirPart<'_> {
    /// Junta as direcionais da peça ao cálculo; `false` se ela não for uma.
    pub(super) fn add_directional(&self, m: &mut MotorFluidos) -> bool {
        let bodies = corpos(self.class);
        if bodies.is_empty() {
            return false;
        }
        let id = self.id();
        let settings = Settings::of(self.item);
        let oil = bodies.iter().any(|b| b.cfg.meio == Meio::Oleo);
        if !oil {
            m.nominais.insert(id, settings.value(NOMINAL_FLOW, 60.0));
        }
        let before: Vec<(EstadoCarretel, Option<(usize, f64)>)> = previous(self.previous, id)
            .map(|(valve, spool)| (valve.estado, spool.and_then(|c| c.em_curso)))
            .collect();
        for (n, body) in bodies.iter().enumerate() {
            let cfg = &body.cfg;
            let start = (cfg.estado_da_posicao(cfg.inicial), None);
            let (state, moving) = before.get(n).copied().unwrap_or(start);
            let mut portas = Vec::new();
            for (number, _, _) in cfg.disposicao().1 {
                let via = body.via(number);
                let no = self.port_or_own(&via);
                if cfg.escape(number) {
                    m.dispositivos.push(Dispositivo::Escape { id, no });
                }
                portas.push(Porta::nova(via, no));
            }
            let spool = Carretel {
                em_curso: moving,
                ..self.spool(body, &settings)
            };
            let valvula = Valvula::nova(state, body.tabela(), Vec::new());
            let carretel = Some(Box::new(spool));
            if oil {
                m.oleo.push(PecaOleo::Direcional {
                    id,
                    valvula,
                    portas,
                    resistencia: settings.value(RESISTANCE, 0.164),
                    carretel,
                });
            } else {
                m.dispositivos.push(Dispositivo::Direcional {
                    id,
                    valvula,
                    portas,
                    carretel,
                });
            }
        }
        true
    }

    fn spool(&self, body: &Corpo, s: &Settings) -> Carretel {
        let cfg = &body.cfg;
        let held = s.value(v::HELD_POSITION, 0.0).round() as usize;
        let pilot_stage = match self.class {
            AMPLIFICADOR => AMPLIFIER_PILOT_N,
            _ => 15.0,
        };
        Carretel {
            posicoes: cfg.casas.len(),
            inicial: cfg.inicial,
            esquerdo: self.side(body, LadoId::Esquerdo, s),
            direito: self.side(body, LadoId::Direito, s),
            domina_esquerdo: cfg.dominante.map(|l| l == LadoId::Esquerdo),
            minima_n: s.value(v::MIN_FORCE, 15.0),
            minima_piloto_n: s.value(v::MIN_PILOT_FORCE, pilot_stage),
            ida_s: s.value(v::SWITCH_TIME, 0.02),
            volta_s: s.value(v::RETURN_TIME, 0.03),
            desejada: held.checked_sub(1),
            entalhe: None,
            preso: s.fault(v::STUCK),
            fuga_lpm: s.fault(v::LEAK).then(|| s.value(v::LEAK_FLOW, 1000.0)),
            centro_com_pressao: s.fault(v::PRESSURISED_CENTRE),
            segunda_aberta: s.fault(v::SECOND_OPEN),
            em_curso: None,
        }
    }

    fn side(&self, body: &Corpo, side: LadoId, s: &Settings) -> Lado {
        let has = body.cfg.lado(side);
        let k = usize::from(side == LadoId::Direito);
        let face = |via: String, key: &str, otherwise: f64| Face {
            no: self.port_or_own(&via),
            area_cm2: s.value(key, otherwise),
        };
        Lado {
            mola_n: if has.mola {
                s.value(v::SPRING_FORCE, 20.0)
            } else {
                0.0
            },
            mola_pneumatica: (has.mola_pneumatica)
                .then(|| face(body.mola_pneumatica(side), v::AIR_SPRING_AREA[k], 0.5)),
            piloto: (has.piloto()).then(|| face(body.piloto(side), v::PILOT_AREA[k], 1.3)),
            servo: (has.pilotada).then(|| face(body.alimentacao(side), v::SPOOL_AREA[k], 1.0)),
            comando_n: 0.0,
            haste: None,
        }
    }
}

/// As direcionais da peça `id`, pela ordem em que ela as tem.
pub(super) fn previous(
    motor: &MotorFluidos,
    id: u32,
) -> impl Iterator<Item = (&Valvula, Option<&Carretel>)> {
    let air = motor.dispositivos.iter().filter_map(move |d| match d {
        Dispositivo::Direcional {
            id: i,
            valvula,
            carretel,
            ..
        } if *i == id => Some((valvula, carretel.as_deref())),
        _ => None,
    });
    let oil = motor.oleo.iter().filter_map(move |p| match p {
        PecaOleo::Direcional {
            id: i,
            valvula,
            carretel,
            ..
        } if *i == id => Some((valvula, carretel.as_deref())),
        _ => None,
    });
    air.chain(oil)
}
