//! O que comanda as válvulas e as bombas: bobinas, a mão, a came e a pressão dos pilotos.

use std::collections::{HashMap, HashSet};

use fluidos::contrato::EstadoCarretel;
use fluidos::motor::{Dispositivo, Haste, MotorFluidos};
use fluidos::oleo::PecaOleo;

use super::cylinders::{
    all_cylinders, electric_motor_running, is_cylinder_class, touches, CylinderState, Touch,
};
use super::links::{coil_pins_volts, solenoid_on, tag_upper};
use super::motor::ports_of;
use super::oil::library_spool;
use super::valves::{previous, Settings};
use super::{blocks, flow, native, oil_flow, oil_regulators, oil_supply, treatment, vacuum};
use crate::model::network::NetworkGraph;
use crate::model::{Potential, SchematicItem, SimState};
use crate::sim::solver::{volts_between, ExternalSimContext};
use crate::symbols::pneu::blocos;
use crate::symbols::pneu::classe::fluidsim_class_of;
use crate::symbols::pneu::qet_hidraulico;
use crate::symbols::pneu::tratamento::VALVULA_DE_PARTIDA;
use crate::symbols::pneu::valvula::{ConfigValvula, LadoId, Mecanico};
use crate::symbols::pneu::valvulas_fixas::corpos;

/// O estado da folha antes do passo, de onde saem os comandos.
pub(super) struct Commands<'a> {
    pub items: &'a [SchematicItem],
    pub sim: &'a SimState,
    pub network: &'a NetworkGraph,
    pub potentials: &'a [Potential],
    pub coils: &'a HashSet<String>,
    pub ext: Option<&'a ExternalSimContext>,
}

/// O que os cilindros da folha e das outras tocam.
struct Rods {
    cylinders: Vec<CylinderState>,
    touches: Vec<Touch>,
    /// O número dos cilindros desta folha, que vêm primeiro na lista, se o cálculo lhes segue a
    /// haste.
    own: Vec<Option<u32>>,
}

impl Commands<'_> {
    pub(super) fn apply(&self, motor: &mut MotorFluidos) {
        let rods = self.rods();
        for (idx, item) in self.items.iter().enumerate() {
            if native::is_native(item) {
                native::apply_commands(self, (idx, item), motor);
            } else if let Some(class) = fluidsim_class_of(item) {
                self.valve(idx, item, &class, &rods, motor);
                treatment::apply_commands(item, self.sim, motor);
                flow::apply_commands(item, self.sim, motor);
                vacuum::apply_commands(item, self.sim, motor);
                let coils = |volts| self.strong_coils(volts);
                blocks::apply_commands(item, &class, self.sim, motor, &coils);
            }
        }
        for item in self.items {
            self.oil_part(item, motor);
            let runs = |tag: &str| electric_motor_running(tag, self.items, self.sim, self.ext);
            oil_supply::apply_commands(item, self.sim, motor, &runs);
            oil_flow::apply_commands(item, self.sim, motor);
            oil_regulators::apply_commands(item, self.sim, motor);
        }
    }

    fn rods(&self) -> Rods {
        let cylinders = all_cylinders(self.items, self.sim, self.ext);
        let is_cylinder =
            |i: &&SchematicItem| fluidsim_class_of(i).is_some_and(|c| is_cylinder_class(&c));
        // Pela mesma ordem de `cylinder_states`.
        let own = self.items.iter().filter_map(|item| {
            if is_cylinder(&item) {
                return Some(Some(item.id as u32));
            }
            native::cylinder_state(item, self.sim).map(|_| native::rod_in_motor(item))
        });
        Rods {
            own: own.collect(),
            touches: touches(self.items, &cylinders, &HashSet::new()),
            cylinders,
        }
    }

    /// Uma direcional de ar ou de óleo: as forças que o solenoide, a mão, a came e o íman lhe fazem agora.
    fn valve(
        &self,
        idx: usize,
        item: &SchematicItem,
        class: &str,
        rods: &Rods,
        motor: &mut MotorFluidos,
    ) {
        let id = item.id as u32;
        if class == VALVULA_DE_PARTIDA {
            let latched = self.sim.is_latched(item.id);
            for d in &mut motor.dispositivos {
                match d {
                    Dispositivo::Direcional { id: i, valvula, .. } if *i == id => {
                        valvula.estado = match latched {
                            true => EstadoCarretel::Acionado,
                            false => EstadoCarretel::Repouso,
                        };
                    }
                    _ => {}
                }
            }
            return;
        }
        // Só as de uma válvula têm estes comandos: o amplificador só tem pilotos.
        let bodies = corpos(class);
        let [body] = bodies.as_slice() else {
            return;
        };
        let cfg = &body.cfg;
        let settings = Settings::of(item);
        if cfg.com_entalhes() {
            let to = cfg.posicao_da_alavanca(self.sim.get(item.id).switch_pos);
            let now = previous(motor, id).next();
            let now = now.map_or(to, |(v, _)| v.estado.posicao(cfg.casas.len()));
            // O lado esquerdo leva-a para a primeira posição, e o direito para a última.
            let side = usize::from(to > now);
            motor.poe_alavanca(id, to, settings.contact(side));
            return;
        }
        let hand = self.hand(item, cfg);
        let coils = self.strong_coils(settings.min_voltage());
        let own_coil = || {
            let ports = ports_of(self.network, idx, item);
            coil_pins_volts(&ports, self.sim, self.potentials) >= settings.min_voltage()
        };
        let mut newtons = [0.0; 2];
        for (k, side) in [LadoId::Esquerdo, LadoId::Direito].into_iter().enumerate() {
            let has = cfg.lado(side);
            if has.solenoide() {
                let n = cfg.solenoides().iter().position(|&s| s == side);
                let n = n.unwrap_or(0);
                if solenoid_on(item, class, n, &coils) || (n == 0 && own_coil()) {
                    newtons[k] += settings.solenoid(k);
                }
            }
            let touched = has.mecanico.is_some_and(|by| {
                let passes_over = by == Mecanico::RoleteEscamoteavel;
                rods.touch((idx, id), passes_over, motor, k, settings.contact(k))
            });
            if touched || hand == Some(side) {
                newtons[k] += settings.contact(k);
            }
        }
        motor.comanda(id, newtons[0], newtons[1]);
    }

    /// As bobinas ligadas que têm pelo menos esta tensão. Uma de que não se sabe a tensão conta.
    pub(super) fn strong_coils(&self, min_voltage: f64) -> HashSet<String> {
        let volts = |tag: &String| {
            let here = self.sim.coil_volts.get(tag);
            let there = || self.ext.and_then(|e| e.coil_volts.get(tag));
            here.or_else(there)
        };
        let strong = |tag: &&String| volts(tag).is_none_or(|&v| v >= min_voltage);
        self.coils.iter().filter(strong).cloned().collect()
    }

    /// O lado que a mão (ou a came, carregando na peça) empurra agora.
    fn hand(&self, item: &SchematicItem, cfg: &ConfigValvula) -> Option<LadoId> {
        let latched = self.sim.is_latched(item.id);
        if cfg.so_a_mao() {
            // Sem mola que a traga de volta, é a mão que a leva a um lado e ao outro.
            return Some(if latched == (cfg.inicial != 0) {
                LadoId::Esquerdo
            } else {
                LadoId::Direito
            });
        }
        latched.then(|| match cfg.lados_a_mao().as_slice() {
            [only] => Some(*only),
            [_, _] if self.sim.get(item.id).switch_pos == RIGHT_HAND => Some(LadoId::Direito),
            [_, _] => Some(LadoId::Esquerdo),
            _ => None,
        })?
    }

    /// As válvulas de óleo do QElectroTech.
    fn oil_part(&self, item: &SchematicItem, motor: &mut MotorFluidos) {
        let id = item.id as u32;
        let part = motor.oleo.iter_mut().find(|p| p.id() == id);
        if let Some(PecaOleo::Direcional { valvula, .. }) = part {
            let class = fluidsim_class_of(item);
            if let Some(class) = class.filter(|c| qet_hidraulico::valvula(c).is_some()) {
                let latched = self.sim.is_latched(item.id);
                valvula.estado = library_spool(item, &class, latched, self.coils);
            }
        }
    }
}

impl Rods {
    /// Se um cilindro está a tocar no lado `k` da válvula `idx`. Com um só cilindro, e desta folha,
    /// é o cálculo que segue a haste, para não depender do tamanho do passo.
    fn touch(
        &self,
        (idx, id): (usize, u32),
        passes_over: bool,
        motor: &mut MotorFluidos,
        k: usize,
        force: f64,
    ) -> bool {
        let mine: Vec<&Touch> = self.touches.iter().filter(|t| t.item == idx).collect();
        if let [only] = mine.as_slice() {
            if let Some(&Some(cylinder)) = self.own.get(only.cylinder) {
                let rod = Haste {
                    cilindro: cylinder,
                    avancado: only.side == 1,
                    so_a_passar: passes_over,
                    forca_n: force,
                };
                motor.encosta(id, k == 0, rod);
                return false;
            }
        }
        mine.iter().any(|t| {
            let cylinder = &self.cylinders[t.cylinder];
            if passes_over {
                cylinder.passing(t.side)
            } else {
                cylinder.at(t.side)
            }
        })
    }
}

/// `switch_pos` de uma válvula com comando manual dos dois lados: o que se carregou por último.
const LEFT_HAND: u8 = 1;
pub(super) const RIGHT_HAND: u8 = 2;

/// Numa válvula com comando manual dos dois lados, carregar nela muda-a: numa de duas posições
/// empurra-a para o outro lado, e numa de três alterna entre um e outro. Uma alavanca com entalhes
/// passa ao seguinte.
pub(super) fn alternate_hands(items: &[SchematicItem], sim: &mut SimState) {
    for item in items {
        let latched = sim.is_latched(item.id);
        let before = sim.get(item.id);
        if latched == before.prev_input {
            continue;
        }
        let Some(class) = fluidsim_class_of(item) else {
            continue;
        };
        let bodies = corpos(&class);
        if let [body] = bodies.as_slice() {
            if body.cfg.com_entalhes() {
                let state = sim.get_mut(item.id);
                state.prev_input = latched;
                state.switch_pos = (state.switch_pos + 1) % body.cfg.toques_da_alavanca();
                continue;
            }
        }
        let positions = match bodies.as_slice() {
            [body] if body.cfg.lados_a_mao().len() == 2 => body.cfg.casas.len(),
            [] if blocos::e_modulo_de_passo(&class) => 2,
            _ => continue,
        };
        let two = positions == 2;
        let spool = previous(&sim.fluids, item.id as u32).next();
        let at_left = spool.is_some_and(|(v, _)| v.estado.posicao(2) == 0);
        let state = sim.get_mut(item.id);
        state.prev_input = latched;
        if latched {
            let to_right = if two {
                at_left
            } else {
                before.switch_pos == LEFT_HAND
            };
            state.switch_pos = if to_right { RIGHT_HAND } else { LEFT_HAND };
        }
    }
}

/// A tensão de cada bobina ligada da folha, pela TAG dela.
pub(super) fn coil_volts(
    items: &[SchematicItem],
    network: &NetworkGraph,
    potentials: &[Potential],
    coils: &HashSet<String>,
    sim: &SimState,
) -> HashMap<String, f64> {
    let mut volts: HashMap<String, f64> = HashMap::new();
    for (idx, item) in items.iter().enumerate() {
        let tag = tag_upper(item);
        let nodes = network
            .item_pin_nodes
            .get(&idx)
            .map_or(&[][..], Vec::as_slice);
        let ([a, b, ..], true) = (nodes, coils.contains(&tag)) else {
            continue;
        };
        let across = volts_between(sim, potentials, *a, *b);
        if across > 0.0 {
            let known = volts.entry(tag).or_default();
            *known = across.max(*known);
        }
    }
    volts
}
