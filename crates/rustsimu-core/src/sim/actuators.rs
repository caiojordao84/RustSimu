//! Os atuadores elétricos e eletropneumáticos nativos (`10500..=10509` e `10550`).

use std::collections::HashSet;

use crate::model::network::NetworkGraph;
use crate::model::{ItemSimState, Potential, SchematicItem, SimState};
use crate::sim::solver::has_voltage_diff;
use crate::symbols::config::{parse_native_actuator_config, NativeActuatorConfig, NativeValveType};
use crate::symbols::pneu::atuadores::bornes_eletricos;

/// Coleta tags de fins de curso / sensores excitados pela posição atual de atuadores nativos
/// (`10500..=10509` e `10550`), acoplando automaticamente contatos `8012..=8015` e detectores `7500..=7600`.
pub fn collect_native_actuator_sensor_triggers(
    items: &[SchematicItem],
    sim: &SimState,
) -> HashSet<String> {
    let mut triggers = HashSet::new();
    for item in items {
        if !matches!(item.tipo, 10500..=10509 | 10550) {
            continue;
        }
        let cfg = parse_native_actuator_config(item);
        let st = sim.get(item.id);
        let pos = st.actuator_pos_permille.clamp(0, 1000);

        if item.tipo == 10507 {
            if st.vacuum_active && !cfg.fc_extended_tag.is_empty() {
                triggers.insert(cfg.fc_extended_tag.to_ascii_uppercase());
            }
            continue;
        }

        if pos <= 50 && !cfg.fc_retracted_tag.is_empty() {
            triggers.insert(cfg.fc_retracted_tag.to_ascii_uppercase());
        }
        if pos >= 950 && !cfg.fc_extended_tag.is_empty() {
            triggers.insert(cfg.fc_extended_tag.to_ascii_uppercase());
        }
        if !cfg.fc_mid_tag.is_empty() {
            let target_mid = i32::from(cfg.mid_pos_pct.clamp(1, 99)) * 10;
            if (pos - target_mid).abs() <= 50 {
                triggers.insert(cfg.fc_mid_tag.to_ascii_uppercase());
            }
        }
    }
    triggers
}

/// Há ar comprimido na via 1 de um atuador com eletroválvula embutida, no último passo dos fluidos.
/// A via 1 é o primeiro borne depois dos elétricos. Óleo, ou ar e óleo misturados, não contam.
fn air_on_port_1(
    items: &[SchematicItem],
    item: &SchematicItem,
    sim: &SimState,
    network: &NetworkGraph,
    pins: &[usize],
) -> bool {
    let Some(&node) =
        crate::symbols::pneu::atuadores::bornes_eletricos(item.tipo).and_then(|n| pins.get(n))
    else {
        return false;
    };
    let motor = &sim.fluids;
    let n = node as u32;
    let oil_tube = network
        .wire_nodes
        .iter()
        .any(|&(i, a, b)| items[i].is_oil_tube() && (a == node || b == node));
    motor.pressao_kpa(n) > 0
        && !oil_tube
        && !motor.nos_oleo.contains(&n)
        && !motor.nos_misturados.contains(&n)
}

/// Atualiza as ventosas depois de propagar o ar, antes de ler os vacuostatos: o ejetor embutido de
/// 10507 só faz vácuo com o solenoide ligado e ar comprimido na via 1.
pub(super) fn update_suction_cups(
    items: &[SchematicItem],
    sim: &mut SimState,
    network: &NetworkGraph,
) -> bool {
    let mut changed = false;
    for (idx, item) in items.iter().enumerate().filter(|(_, i)| i.tipo == 10507) {
        let pins = pins_of(network, idx);
        let vacuum =
            sim.get(item.id).valve_spool > 0 && air_on_port_1(items, item, sim, network, pins);
        let st = sim.get_mut(item.id);
        changed |= st.vacuum_active != vacuum;
        st.vacuum_active = vacuum;
        st.active = vacuum;
        st.actuator_pos_permille = if vacuum { 1000 } else { 0 };
    }
    changed
}

/// Os nós dos bornes e das vias de um item.
fn pins_of(network: &NetworkGraph, idx: usize) -> &[usize] {
    network
        .item_pin_nodes
        .get(&idx)
        .map_or(&[], |v| v.as_slice())
}

/// Avança cinemática, válvulas direcionais integradas e atuador linear (`10550`)
/// durante o passo `dt_ms`. Retorna `true` se o cruzamento de fim de curso mudou algum sensor/estado.
pub fn step_native_actuators(
    items: &[SchematicItem],
    sim: &mut SimState,
    network: &NetworkGraph,
    node_potentials: &[Potential],
    energized_coils: &HashSet<String>,
    dt_ms: u64,
) -> bool {
    let mut changed = false;
    for (idx, item) in items.iter().enumerate() {
        if !matches!(item.tipo, 10500..=10509 | 10550) {
            continue;
        }
        let pins = pins_of(network, idx);
        let actuator = Actuator {
            tipo: item.tipo,
            cfg: parse_native_actuator_config(item),
            pins,
            potentials: node_potentials,
            coils: energized_coils,
            dt_ms,
        };
        let air = item.tipo != 10550 && air_on_port_1(items, item, sim, network, pins);
        let st = sim.get_mut(item.id);
        changed |= match item.tipo {
            10550 => actuator.step_electric(st),
            10507 => actuator.step_ejector(st),
            10509 => actuator.step_air_motor(st, air),
            _ => actuator.step_cylinder(st, air),
        };
    }
    changed
}

/// Um atuador nativo durante um passo.
struct Actuator<'a> {
    tipo: i32,
    cfg: NativeActuatorConfig,
    /// Os bornes elétricos vêm primeiro, as vias de ar a seguir.
    pins: &'a [usize],
    potentials: &'a [Potential],
    coils: &'a HashSet<String>,
    dt_ms: u64,
}

/// Um comando elétrico: pelos bornes ou por uma bobina com a TAG das propriedades.
struct Command {
    on: bool,
    /// A tensão no borne, se vem dos bornes.
    potential: Option<Potential>,
}

impl Actuator<'_> {
    /// O comando entre os bornes `a` e `b`, se a peça os tem (`fitted`), ou pela bobina `tag`.
    fn command(&self, fitted: bool, [a, b]: [usize; 2], tag: &str) -> Command {
        let node = |pin: usize| self.potentials[self.pins[pin]];
        let wired = fitted && has_voltage_diff(node(a), node(b));
        let by_tag = !tag.is_empty() && self.coils.contains(&tag.to_ascii_uppercase());
        Command {
            on: wired || by_tag,
            potential: wired.then(|| node(a)),
        }
    }

    /// Os solenoides Y1 e Y2 de um atuador com eletroválvula embutida.
    fn solenoids(&self) -> [Command; 2] {
        // Sem o segundo solenoide, os bornes seguintes já são vias de ar.
        let fitted = |count: usize| self.solenoid_count() >= count && self.pins.len() >= count * 2;
        [
            self.command(fitted(1), [0, 1], &self.cfg.coil_advance_tag),
            self.command(fitted(2), [2, 3], &self.cfg.coil_retract_tag),
        ]
    }

    fn solenoid_count(&self) -> usize {
        bornes_eletricos(self.tipo).unwrap_or(0) / 2
    }

    /// Para onde vai o carretel da válvula embutida: 1 avança, -1 recua, 0 é o centro.
    fn spool(&self, y1: bool, y2: bool, previous: i8) -> i8 {
        let with_spring = if y1 { 1 } else { -1 };
        let bistable = if y1 && !y2 {
            1
        } else if (y2 && !y1) || previous == 0 {
            -1
        } else {
            previous
        };
        match self.cfg.valve_type {
            NativeValveType::Direct | NativeValveType::Valve32 | NativeValveType::Valve52Mono => {
                with_spring
            }
            NativeValveType::Valve42 => {
                if self.solenoid_count() >= 2 || !self.cfg.coil_retract_tag.is_empty() {
                    bistable
                } else {
                    with_spring
                }
            }
            NativeValveType::Valve52Bi => bistable,
            NativeValveType::Valve53Closed | NativeValveType::Valve53Exhaust => {
                i8::from(y1 && !y2) - i8::from(y2 && !y1)
            }
        }
    }

    /// A posição depois do passo, em permilagem do curso.
    fn moved(&self, position: i32, direction: i8) -> i32 {
        let speed = if direction > 0 {
            self.cfg.advance_speed_pct
        } else {
            self.cfg.retract_speed_pct
        };
        let step =
            ((self.dt_ms as i32) * i32::from(speed) / 50).max(if self.dt_ms > 0 { 1 } else { 0 });
        match direction {
            1.. => (position + step).min(1000),
            0 => position,
            _ => (position - step).max(0),
        }
    }

    /// Se a haste passou por um fim de curso ou pela posição do meio.
    fn crossed_limit(&self, old: i32, new: i32) -> bool {
        let middle = i32::from(self.cfg.mid_pos_pct) * 10;
        (old > 50) != (new > 50)
            || (old < 950) != (new < 950)
            || ((old - middle).abs() > 50) != ((new - middle).abs() > 50)
    }

    /// Atuador linear elétrico (`10550`).
    fn step_electric(&self, st: &mut ItemSimState) -> bool {
        let fitted = self.pins.len() >= 3;
        let advance = self.command(fitted, [0, 2], &self.cfg.coil_advance_tag);
        let retract = self.command(fitted, [1, 2], &self.cfg.coil_retract_tag);
        let direction = i8::from(advance.on && !retract.on) - i8::from(retract.on && !advance.on);
        let old = st.actuator_pos_permille.clamp(0, 1000);
        let new = self.moved(old, direction);

        st.actuator_pos_permille = new;
        let at_end = (direction > 0 && old >= 1000) || (direction < 0 && old <= 0);
        st.motor_dir = if at_end { 0 } else { direction };
        st.valve_spool = direction;
        st.active = advance.on ^ retract.on;
        st.potential = (advance.potential.or(retract.potential)).unwrap_or(Potential::None);
        self.crossed_limit(old, new)
    }

    /// Comando do ejetor integrado. A sucção é resolvida no passo de fluidos.
    fn step_ejector(&self, st: &mut ItemSimState) -> bool {
        let [y1, y2] = self.solenoids();
        st.valve_spool = self.spool(y1.on, y2.on, st.valve_spool);
        st.potential = y1.potential.unwrap_or(Potential::None);
        false
    }

    /// Motor pneumático reversível contínuo: sem ar na via 1 não roda.
    fn step_air_motor(&self, st: &mut ItemSimState, air: bool) -> bool {
        let [y1, y2] = self.solenoids();
        let spool = self.spool(y1.on, y2.on, st.valve_spool);
        let turning = if air { spool } else { 0 };
        let before = st.motor_dir;
        st.valve_spool = spool;
        st.motor_dir = turning;
        st.active = turning != 0;
        if turning != 0 && self.dt_ms > 0 {
            let speed = if turning > 0 {
                self.cfg.advance_speed_pct
            } else {
                self.cfg.retract_speed_pct
            };
            let step = ((self.dt_ms as i32) * i32::from(speed) / 20).max(1);
            st.stepper_angle_tenths =
                (st.stepper_angle_tenths + i32::from(turning) * step).rem_euclid(3600);
            st.actuator_pos_permille = (st.stepper_angle_tenths * 1000) / 3600;
        }
        before != turning
    }

    /// Cilindros, pinças e mesas de ar.
    fn step_cylinder(&self, st: &mut ItemSimState, air: bool) -> bool {
        let [y1, y2] = self.solenoids();
        let spool = self.spool(y1.on, y2.on, st.valve_spool);
        // Em 10501 (avanço por mola), energizar Y1 recua o cilindro (`0`); desenergizado avança (`1000`).
        let wanted = if self.tipo == 10501 { -spool } else { spool };
        // Sem ar na via 1 só a mola mexe: recua o 10500 e avança o 10501. O resto fica parado.
        let spring = match self.tipo {
            10500 => -1,
            10501 => 1,
            _ => 0,
        };
        let motion = if air || wanted == spring { wanted } else { 0 };
        let old = st.actuator_pos_permille.clamp(0, 1000);
        let new = self.moved(old, motion);

        st.valve_spool = spool;
        st.actuator_pos_permille = new;
        let at_end = (motion > 0 && new >= 1000) || (motion < 0 && new <= 0);
        st.motor_dir = if at_end { 0 } else { motion };
        st.active = y1.on || y2.on || spool > 0;
        st.potential = (y1.potential.or(y2.potential)).unwrap_or(Potential::None);
        self.crossed_limit(old, new)
    }
}
