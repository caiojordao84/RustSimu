//! O que comanda as válvulas e as bombas: bobinas, a mão, a came e a pressão dos pilotos.

use std::collections::HashSet;

use fluidos::contrato::{EstadoCarretel, NoFluido, Valvula};
use fluidos::motor::{ComandoEletrico, Dispositivo, MotorFluidos};
use fluidos::oleo::PecaOleo;

use super::cylinders::{collect_triggers, electric_motor_running};
use super::links::{a1_a2_energizado, solenoid_on, tag_upper};
use super::motor::ports_of;
use super::oil::{centred_spool, oil_spool};
use crate::model::network::NetworkGraph;
use crate::model::{Potential, SchematicItem, SimState};
use crate::sim::solver::ExternalSimContext;
use crate::symbols::pneu::ar::centro_53;
use crate::symbols::pneu::classe::fluidsim_class_of;
use crate::symbols::pneu::valvula::{self, ConfigValvula, LadoId};

/// O estado da folha antes do passo, de onde saem os comandos.
pub(super) struct Commands<'a> {
    pub items: &'a [SchematicItem],
    pub sim: &'a SimState,
    pub network: &'a NetworkGraph,
    pub potentials: &'a [Potential],
    pub coils: &'a HashSet<String>,
    pub ext: Option<&'a ExternalSimContext>,
}

/// As direcionais de ar com um `id`: o carretel e o comando.
fn air_valves(
    motor: &mut MotorFluidos,
    id: u32,
) -> impl Iterator<Item = (&mut Valvula, &mut ComandoEletrico)> {
    motor.dispositivos.iter_mut().filter_map(move |d| match d {
        Dispositivo::Direcional {
            id: i,
            valvula,
            comando,
            ..
        } if *i == id => Some((valvula, comando)),
        _ => None,
    })
}

impl Commands<'_> {
    pub(super) fn apply(&self, motor: &mut MotorFluidos) {
        for (idx, item) in self.items.iter().enumerate() {
            if let Some(class) = fluidsim_class_of(item) {
                self.air_valve(idx, item, &class, motor);
            }
        }
        self.configurable_valves(motor);
        for item in self.items {
            self.oil_part(item, motor);
        }
    }

    /// Uma direcional de ar das fixas: solenoide, dois solenoides ou à mão.
    fn air_valve(&self, idx: usize, item: &SchematicItem, class: &str, motor: &mut MotorFluidos) {
        let id = item.id as u32;
        if matches!(class, "PVWE1" | "PVWE2" | "PVWE3" | "PVWE4") {
            let ports = ports_of(self.network, idx, item);
            let on = a1_a2_energizado(&ports, self.potentials)
                || solenoid_on(item, class, 0, self.coils);
            if class == "PVWE3" && !item.fluid_links()[1].is_empty() {
                // Dois solenoides: cada um leva o carretel para o seu lado, e ele fica lá.
                let back = solenoid_on(item, class, 1, self.coils);
                for (valve, command) in air_valves(motor, id) {
                    *command = ComandoEletrico::Nenhum;
                    match (on, back) {
                        (true, false) => valve.estado = EstadoCarretel::Acionado,
                        (false, true) => valve.estado = EstadoCarretel::Repouso,
                        _ => {}
                    }
                }
            } else {
                motor.set_energizado(id, on);
            }
        }
        if centro_53(class).is_some() {
            for (valve, _) in air_valves(motor, id) {
                valve.estado = centred_spool(item, class, self.coils);
            }
        }
        if matches!(
            class,
            "PVWM1" | "PVWM2" | "PVWM3" | "PVWM6" | "PVWM7" | "PVWM8"
        ) {
            for (valve, command) in air_valves(motor, id) {
                if *command == ComandoEletrico::Nenhum {
                    valve.estado = if self.sim.is_latched(item.id) {
                        EstadoCarretel::Acionado
                    } else {
                        EstadoCarretel::Repouso
                    };
                }
            }
        }
    }

    /// Válvulas configuráveis: cada lado atua por solenoide, piloto, mão ou came, e a posição
    /// segue as regras de [`ConfigValvula::alvo`].
    fn configurable_valves(&self, motor: &mut MotorFluidos) {
        let configurable: Vec<_> = (self.items.iter().enumerate())
            .filter_map(|(idx, item)| Some((idx, item, fluidsim_class_of(item)?)))
            .filter(|(_, _, class)| valvula::e_configuravel(class))
            .collect();
        if configurable.is_empty() {
            return;
        }
        let triggers = collect_triggers(self.items, self.sim, self.ext);
        for (idx, item, class) in configurable {
            let Some(cfg) = ConfigValvula::de_codigo(&class) else {
                continue;
            };
            let latched = self.sim.is_latched(item.id);
            let (left, right) = if cfg.so_a_mao() {
                // Sem mola que a traga de volta, é a mão que a leva a um lado e ao outro.
                let left = latched == (cfg.inicial != 0);
                (left, !left)
            } else {
                let ports = ports_of(self.network, idx, item);
                let pressure = |via: &str| {
                    ports
                        .get(via)
                        .is_some_and(|&n| motor.no(n) == NoFluido::Suprimento)
                };
                let sides = Sides {
                    cfg: &cfg,
                    solenoid: &|k| solenoid_on(item, &class, k, self.coils),
                    pressure: &pressure,
                    latched,
                    triggered: triggers.contains(&tag_upper(item)),
                };
                (sides.on(LadoId::Esquerdo), sides.on(LadoId::Direito))
            };
            let id = item.id as u32;
            let set = |valve: &mut Valvula| {
                let now = cfg.posicao_do_estado(valve.estado);
                valve.estado = cfg.estado_da_posicao(cfg.alvo(now, left, right));
            };
            for (valve, _) in air_valves(motor, id) {
                set(valve);
            }
            for part in &mut motor.oleo {
                match part {
                    PecaOleo::Direcional { id: i, valvula, .. } if *i == id => set(valvula),
                    _ => {}
                }
            }
        }
    }

    /// As outras válvulas de óleo e as bombas, que rodam com o motor elétrico ligado a elas.
    fn oil_part(&self, item: &SchematicItem, motor: &mut MotorFluidos) {
        let id = item.id as u32;
        match motor.oleo.iter_mut().find(|p| p.id() == id) {
            Some(PecaOleo::Direcional { valvula, .. }) => {
                let class = fluidsim_class_of(item).filter(|c| !valvula::e_configuravel(c));
                if let Some(class) = class {
                    let latched = self.sim.is_latched(item.id);
                    valvula.estado = oil_spool(item, &class, latched, self.coils);
                }
            }
            Some(PecaOleo::Bomba { ligada, .. }) => {
                let [electric_motor, _] = item.fluid_links();
                *ligada = electric_motor.is_empty()
                    || electric_motor_running(electric_motor, self.items, self.sim, self.ext);
            }
            _ => {}
        }
    }
}

/// Os acionamentos dos dois lados de uma válvula configurável.
struct Sides<'a> {
    cfg: &'a ConfigValvula,
    /// Se o solenoide de número `k` tem tensão.
    solenoid: &'a dyn Fn(usize) -> bool,
    /// Se há pressão numa via.
    pressure: &'a dyn Fn(&str) -> bool,
    latched: bool,
    triggered: bool,
}

impl Sides<'_> {
    fn on(&self, side: LadoId) -> bool {
        let cfg = self.cfg;
        let controls = match side {
            LadoId::Esquerdo => &cfg.esquerdo,
            LadoId::Direito => &cfg.direito,
        };
        let mut on = false;
        if controls.solenoide() {
            let k = cfg.solenoides().iter().position(|&s| s == side);
            on |= (self.solenoid)(k.unwrap_or(0));
        }
        if controls.piloto() {
            on |= (self.pressure)(&cfg.via_piloto(side));
        }
        if controls.manual.is_some() {
            // O comando manual da folha atua o lado esquerdo, se lá houver um.
            let this_side = side == LadoId::Esquerdo || cfg.esquerdo.manual.is_none();
            on |= self.latched && this_side;
        }
        if controls.mecanico.is_some() {
            on |= self.triggered;
        }
        // Servopilotada: sem pressão de alimentação o comando não chega ao carretel.
        if on && controls.pilotada {
            on = if controls.pilotada_externa {
                (self.pressure)(cfg.via_alimentacao(side))
            } else {
                (self.pressure)(&cfg.nome_via(1))
            };
        }
        on
    }
}
