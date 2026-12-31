//! Os atuadores com a eletroválvula embutida (10500 a 10509), no cálculo e de volta: a válvula, os
//! reguladores de velocidade e o que ela alimenta, com os tubos por dentro da peça.

use crate::base::tables::HashMap;

use fluidos::contrato::{EstadoCarretel, EstadoPistao, ParVias, Valvula};
use fluidos::motor::{
    Assento, Atuador, Carretel, Cilindro, Dispositivo, Lado, MotorDeAr, MotorFluidos, Porta,
    Ventosa,
};

use super::air::AirPart;
use super::commands::Commands;
use super::cylinders::CylinderState;
use super::links::{has_tag, normalized_tag, tag_upper};
use super::motor::internal_node;
use super::reading::turning;
use super::vacuum::{ejection, suction_cup};
use super::valves::previous;
use crate::model::network::NetworkGraph;
use crate::model::{ItemSimState, SchematicItem, SimState};
use crate::sim::solver::volts_between;
use crate::symbols::config::{parse_native_actuator_config, NativeActuatorConfig, NativeValveType};
use crate::symbols::params::{self, actuators as p, air, native as n, valves as v};
use crate::symbols::pneu::atuadores::{bornes_eletricos, inicio_pm, vias};
use crate::symbols::pneu::cilindro::{Acao, Amortecimento, Construcao, Haste};
use crate::text::i18n::AppLanguage;

const GRIPPER: i32 = 10506;
const SUCTION_CUP: i32 = 10507;
const ROTARY: i32 = 10508;
const AIR_MOTOR: i32 = 10509;
/// Quanto passa pela retenção de um regulador, em vezes o caudal da válvula.
const FREE_WAY: f64 = 4.0;
/// O ar que fica nos canais entre a válvula e as câmaras (l).
const CHANNEL_L: f64 = 0.0005;
/// O mordente que já encostou à peça.
const TOUCHES: f64 = 0.999;
/// Com o curso todo tapado pela peça, ainda anda isto (mm).
const LEAST_STROKE_MM: f64 = 0.1;

pub(super) fn is_native(item: &SchematicItem) -> bool {
    matches!(item.tipo, 10500..=10509)
}

/// Os que têm um curso com fins de curso.
fn has_stroke(item: &SchematicItem) -> bool {
    is_native(item) && !matches!(item.tipo, SUCTION_CUP | AIR_MOTOR)
}

/// Os que avançam ou recuam com uma mola só têm uma câmara.
fn one_chamber(tipo: i32) -> bool {
    matches!(tipo, 10500 | 10501 | SUCTION_CUP)
}

/// Junta ao cálculo o atuador na posição `idx` da folha.
pub(super) fn add(
    (idx, item): (usize, &SchematicItem),
    items: &[SchematicItem],
    network: &NetworkGraph,
    previous: &MotorFluidos,
    m: &mut MotorFluidos,
) {
    let nodes = network.item_pin_nodes.get(&idx);
    let nodes = nodes.map_or(&[][..], Vec::as_slice);
    let first = bornes_eletricos(item.tipo).unwrap_or(0);
    // Um tubo de óleo não alimenta uma peça de ar.
    let oil = |node: usize| {
        let mut wires = network.wire_nodes.iter();
        wires.any(|&(i, a, b)| items[i].is_oil_tube() && (a == node || b == node))
    };
    let ports: HashMap<String, u32> = (vias(item.tipo).iter())
        .zip(nodes.iter().skip(first))
        .filter(|(_, &node)| !oil(node))
        .map(|(via, &node)| (via.0.to_string(), node as u32))
        .collect();
    let part = AirPart {
        item,
        class: "",
        ports: &ports,
        previous,
    };
    part.add_native(m);
}

impl AirPart<'_> {
    fn add_native(&self, m: &mut MotorFluidos) {
        let (id, tipo) = (self.id(), self.item.tipo);
        self.built_in_valve(m);
        let mut own = |name: &str| {
            let node = internal_node(id, name);
            m.litros.insert(node, CHANNEL_L);
            node
        };
        // As vias 4 e 2 da válvula, e o que está do outro lado dos reguladores.
        let from_valve = [own("4"), own("2")];
        if tipo == SUCTION_CUP {
            let suction = own("V");
            let [feed, _] = from_valve;
            m.dispositivos.push(Dispositivo::Ejetor {
                id,
                alimentacao: feed,
                succao: suction,
                escape: self.port_or_own("3"),
                ejecao: ejection(self.item),
            });
            m.dispositivos.push(Dispositivo::Ventosa {
                id,
                no: suction,
                ventosa: suction_cup(self.item),
            });
            return;
        }
        let chambers = [own("R4"), own("R2")];
        let [advance, retract] = [n::ADVANCE_OPENING, n::RETRACT_OPENING].map(|k| self.setting(k));
        let device = match tipo {
            // Só há ar de um lado: regula-se à entrada e à saída.
            10500 => {
                self.speed_control(m, [from_valve[0], chambers[0]], [advance, retract]);
                self.native_cylinder([Some(chambers[0]), None])
            }
            10501 => {
                self.speed_control(m, [from_valve[0], chambers[0]], [retract, advance]);
                self.native_cylinder([None, Some(chambers[0])])
            }
            // Regula-se o ar que sai: o de trás no recuo e o da frente no avanço.
            _ => {
                let free = FREE_WAY * 100.0;
                self.speed_control(m, [from_valve[0], chambers[0]], [free, retract]);
                self.speed_control(m, [from_valve[1], chambers[1]], [free, advance]);
                match tipo {
                    AIR_MOTOR => self.native_motor(chambers),
                    _ => self.native_cylinder(chambers.map(Some)),
                }
            }
        };
        m.dispositivos.push(device);
    }

    /// Duas retenções entre a válvula e a câmara: quanto passa a encher e a esvaziar, em
    /// percentagem do caudal da válvula.
    fn speed_control(
        &self,
        m: &mut MotorFluidos,
        [valve, chamber]: [u32; 2],
        [fills, empties]: [f64; 2],
    ) {
        let flow = self.setting(air::NOMINAL_FLOW);
        for (from, to, percent) in [(valve, chamber, fills), (chamber, valve, empties)] {
            m.dispositivos.push(Dispositivo::Retencao {
                id: self.id(),
                entrada: from,
                saida: to,
                nominal_lpm: flow * percent / 100.0,
                assento: Assento::default(),
            });
        }
    }

    fn native_cylinder(&self, ways: [Option<u32>; 2]) -> Dispositivo {
        let cylinder = match self.item.tipo {
            ROTARY => {
                let mut out = self.semi_rotary();
                if params::has_fault(self.item, p::INTERNAL_LEAK) {
                    out.vazamentos.interno = self.setting(p::INTERNAL_LEAK_RATE);
                }
                out
            }
            GRIPPER => {
                let mut out = self.cylinder(Construcao {
                    acao: Acao::Dupla,
                    haste: Haste::Uma,
                    amortecimento: Amortecimento::Nenhum,
                });
                // A peça entre os mordentes para-os antes do fim.
                out.curso_cm = closing_mm(self.item) / 10.0;
                out
            }
            tipo => self.cylinder(construction(tipo)),
        };
        self.with_piston(cylinder, ways)
    }

    fn with_piston(&self, cylinder: Cilindro, ways: [Option<u32>; 2]) -> Dispositivo {
        let start = || EstadoPistao {
            pos_pm: inicio_pm(self.item),
            ..EstadoPistao::recolhido()
        };
        Dispositivo::Atuador {
            id: self.id(),
            vias: ways.to_vec(),
            camaras: Vec::new(),
            atuador: Box::new(Atuador::Cilindro(cylinder)),
            pistao: self.previous.pistao(self.id()).unwrap_or_else(start),
        }
    }

    fn native_motor(&self, [a, b]: [u32; 2]) -> Dispositivo {
        Dispositivo::Motor {
            id: self.id(),
            a,
            b,
            escape: None,
            motor: MotorDeAr {
                litros_volta: self.setting(p::DISPLACEMENT),
                atrito: self.setting(p::FRICTION),
                inercia: self.setting(p::INERTIA),
                externo: self.setting(p::EXTERNAL_TORQUE),
                freia: false,
            },
        }
    }

    /// A eletroválvula, de comando direto: comuta também sem ar.
    fn built_in_valve(&self, m: &mut MotorFluidos) {
        let (id, tipo) = (self.id(), self.item.tipo);
        let config = parse_native_actuator_config(self.item);
        let kind = Kind::of(&config, tipo);
        let spool = kind.spool(self);
        let start = EstadoCarretel::na_posicao(spool.inicial, spool.posicoes);
        let (state, moving) = previous(self.previous, id)
            .next()
            .map_or((start, None), |(valve, spool)| {
                (valve.estado, spool.and_then(|c| c.em_curso))
            });
        m.nominais.insert(id, self.setting(air::NOMINAL_FLOW));
        let mut ports = vec![
            Porta::nova("1", self.port_or_own("1")),
            Porta::nova("4", internal_node(id, "4")),
            Porta::nova("2", internal_node(id, "2")),
        ];
        for (escape, _, _) in &vias(tipo)[1..] {
            let no = self.port_or_own(escape);
            m.dispositivos.push(Dispositivo::Escape { id, no });
            ports.push(Porta::nova(*escape, no));
        }
        m.dispositivos.push(Dispositivo::Direcional {
            id,
            valvula: Valvula::nova(state, kind.table(one_chamber(tipo)), Vec::new()),
            portas: ports,
            carretel: Some(Box::new(Carretel {
                em_curso: moving,
                ..spool
            })),
        });
    }
}

/// O que há dentro da eletroválvula.
#[derive(Clone, Copy)]
struct Kind {
    /// Quem a leva a cada lado: um solenoide de cada lado, ou um só e uma mola.
    two_coils: bool,
    /// Volta ao centro sem comando; `Some(true)` se o centro descarrega as câmaras.
    centre: Option<bool>,
    /// Um escape só para as duas saídas.
    four_ways: bool,
}

impl Kind {
    fn of(config: &NativeActuatorConfig, tipo: i32) -> Self {
        use NativeValveType as V;
        let valve = config.fitted_valve(tipo);
        let centre = match valve {
            V::Valve53Closed => Some(false),
            V::Valve53Exhaust => Some(true),
            _ => None,
        };
        Self {
            two_coils: config.has_two_coils(tipo),
            centre,
            four_ways: valve == V::Valve42,
        }
    }

    fn spool(self, part: &AirPart) -> Carretel {
        let spring = |has: bool| Lado {
            mola_n: if has { SPRING_N } else { 0.0 },
            ..Lado::default()
        };
        let centred = self.centre.is_some();
        Carretel {
            posicoes: if centred { 3 } else { 2 },
            inicial: 1,
            esquerdo: spring(centred),
            direito: spring(centred || !self.two_coils),
            ida_s: part.setting(v::SWITCH_TIME),
            volta_s: part.setting(v::RETURN_TIME),
            preso: params::has_fault(part.item, v::STUCK),
            ..Carretel::default()
        }
    }

    /// As vias ligadas em cada posição. Com uma só câmara, ela está na via 4 e há um só escape.
    fn table(self, one_chamber: bool) -> Vec<(EstadoCarretel, Vec<ParVias>)> {
        use EstadoCarretel::{Acionado, Centro, Repouso};
        let pairs = |list: &[(&str, &str)]| -> Vec<ParVias> {
            (list.iter().map(|&(a, b)| ParVias::novo(a, b))).collect()
        };
        let behind = if one_chamber || self.four_ways {
            "3"
        } else {
            "5"
        };
        let (on, off, vented) = if one_chamber {
            (
                pairs(&[("1", "4")]),
                pairs(&[("4", "3")]),
                pairs(&[("4", "3")]),
            )
        } else {
            (
                pairs(&[("1", "4"), ("2", "3")]),
                pairs(&[("1", "2"), ("4", behind)]),
                pairs(&[("4", behind), ("2", "3")]),
            )
        };
        let mut table = vec![(Acionado, on), (Repouso, off)];
        if let Some(vents) = self.centre {
            table.push((Centro, if vents { vented } else { Vec::new() }));
        }
        table
    }
}

/// As forças do solenoide e da mola da eletroválvula (N), as mesmas das direcionais.
const COIL_N: f64 = 70.0;
const SPRING_N: f64 = 20.0;

fn construction(tipo: i32) -> Construcao {
    Construcao {
        acao: match tipo {
            10500 => Acao::RecuoPorMola,
            10501 => Acao::AvancoPorMola,
            _ => Acao::Dupla,
        },
        haste: match tipo {
            10503 => Haste::Mecanica,
            10505 => Haste::Passante,
            _ => Haste::Uma,
        },
        amortecimento: Amortecimento::Nenhum,
    }
}

/// Quanto se fecham os mordentes de uma garra até à peça, ou até se tocarem (mm).
fn closing_mm(item: &SchematicItem) -> f64 {
    let [opening, held] = [n::JAW_OPENING, n::HELD_WIDTH].map(|k| params::number(item, k));
    (opening.unwrap_or(0.0) - held.unwrap_or(0.0)).max(LEAST_STROKE_MM)
}

/// A tensão nos solenoides, pelos bornes ou pelas bobinas com a TAG deles.
pub(super) fn apply_commands(
    c: &Commands,
    (idx, item): (usize, &SchematicItem),
    motor: &mut MotorFluidos,
) {
    let config = parse_native_actuator_config(item);
    let least = params::number(item, v::MIN_VOLTAGE).unwrap_or(0.0);
    let strong = c.strong_coils(least);
    let fitted = bornes_eletricos(item.tipo).unwrap_or(0) / 2;
    let nodes = c.network.item_pin_nodes.get(&idx);
    let nodes = nodes.map_or(&[][..], Vec::as_slice);
    let volts = |side: usize| match nodes.get(2 * side..2 * side + 2) {
        Some(&[a, b]) if side < fitted => volts_between(c.sim, c.potentials, a, b),
        _ => 0.0,
    };
    let tags = [&config.coil_advance_tag, &config.coil_retract_tag];
    let has = [true, Kind::of(&config, item.tipo).two_coils];
    let [left, right] = [0, 1].map(|side| {
        // Sem tensão nos bornes, uma tensão mínima de zero não o liga.
        let wired = volts(side) > 0.0 && volts(side) >= least;
        let on = wired || has_tag(strong.iter(), tags[side]);
        let works = has[side] && !params::has_fault(item, n::DEAD_COIL[side]);
        if on && works {
            COIL_N
        } else {
            0.0
        }
    });
    motor.comanda(item.id as u32, left, right);
}

/// O que a peça mostra na folha.
pub(super) fn show(item: &SchematicItem, m: &MotorFluidos, s: &mut ItemSimState) {
    let id = item.id as u32;
    let Some((valve, spool)) = previous(m, id).next() else {
        return;
    };
    s.valve_spool = match valve.estado {
        EstadoCarretel::Acionado => 1,
        EstadoCarretel::Repouso => -1,
        _ => 0,
    };
    let commanded = spool.is_some_and(|c| c.esquerdo.comando_n > 0.0 || c.direito.comando_n > 0.0);
    match item.tipo {
        SUCTION_CUP => {
            let (kpa, cup) = cup_of(m, id).map_or((0.0, None), |(kpa, cup)| (kpa, Some(cup)));
            s.vacuum_active = m.nos_vacuo.contains(&internal_node(id, "V"));
            s.active = s.vacuum_active && cup.is_some_and(|c| c.segura(kpa));
            s.actuator_pos_permille = if s.vacuum_active { 1000 } else { 0 };
        }
        AIR_MOTOR => {
            let rpm = m.motor_rpm(id).unwrap_or(0.0);
            s.active = rpm != 0.0;
            s.motor_dir = if s.active { rpm.signum() as i8 } else { 0 };
            let turns = m.voltas_dadas.get(&id).copied().unwrap_or(0.0);
            s.stepper_angle_tenths = (turns.rem_euclid(1.0) * 3600.0).round() as i32 % 3600;
            s.actuator_pos_permille = s.stepper_angle_tenths * 1000 / 3600;
        }
        _ => {
            let piston = m.pistao(id).unwrap_or_default();
            let whole = match item.tipo {
                GRIPPER => closing_mm(item) / params::number(item, n::JAW_OPENING).unwrap_or(1.0),
                _ => 1.0,
            };
            s.actuator_pos_permille = (f64::from(piston.pos_pm) * whole).round() as i32;
            let stopped = matches!(piston.pos_pm, 0 | 1000);
            s.motor_dir = if stopped {
                0
            } else {
                piston.vel_pm_s.signum() as i8
            };
            s.active = commanded || s.valve_spool > 0;
        }
    }
}

fn cup_of(m: &MotorFluidos, id: u32) -> Option<(f64, &Ventosa)> {
    m.dispositivos.iter().find_map(|d| match d {
        Dispositivo::Ventosa { id: i, no, ventosa } if *i == id => {
            Some((m.manometrica_kpa(*no), ventosa))
        }
        _ => None,
    })
}

/// A pressão numa ventosa com gerador, em kPa inteiros e sem um «-0»: negativa com vácuo.
pub fn cup_kpa(item: &SchematicItem, sim: &SimState) -> f64 {
    cup_of(&sim.fluids, item.id as u32).map_or(0.0, |(kpa, _)| kpa.round() + 0.0)
}

/// A força com que uma garra aperta a peça (N); zero enquanto não lhe tocar.
fn grip_n(item: &SchematicItem, m: &MotorFluidos) -> f64 {
    let id = item.id as u32;
    let held = params::number(item, n::HELD_WIDTH).unwrap_or(0.0) > 0.0;
    let touches = m.pistao(id).is_some_and(|p| f64::from(p.pos()) >= TOUCHES);
    let Some(Atuador::Cilindro(c)) = m.atuador(id).filter(|_| held && touches) else {
        return 0.0;
    };
    let push = |side: usize| {
        let node = internal_node(id, ["R4", "R2"][side]);
        // Um kPa sobre um cm² são 0,1 N.
        m.manometrica_kpa(node) * c.areas_cm2[side] * 0.1
    };
    (push(0) - push(1)).max(0.0)
}

/// O que se lê num destes atuadores, se for mais do que o curso.
pub fn native_reading(lang: AppLanguage, item: &SchematicItem, sim: &SimState) -> Option<String> {
    let (m, id) = (&sim.fluids, item.id as u32);
    let state = sim.get(item.id);
    match item.tipo {
        GRIPPER => {
            let closed = (state.actuator_pos_permille + 5) / 10;
            Some(match grip_n(item, m).round() {
                0.0 => format!("{closed} %"),
                force => lang.format(
                    "{} % · aperta com {} N",
                    &[&closed, &format_args!("{force:.0}")],
                ),
            })
        }
        SUCTION_CUP => {
            let (_, cup) = cup_of(m, id)?;
            let kpa = cup_kpa(item, sim);
            let force = cup.forca_n(kpa);
            let holds = lang.format(
                "{} N de {} N",
                &[
                    &format_args!("{force:.0}"),
                    &format_args!("{:.0}", cup.peso_n),
                ],
            );
            Some(format!("{kpa:.0} kPa · {holds}"))
        }
        ROTARY => {
            let whole = params::number(item, p::MAX_ANGLE)?;
            let angle = f64::from(state.actuator_pos_permille) / 1000.0 * whole;
            Some(lang.format("Ângulo: {}°", &[&format_args!("{angle:.0}")]))
        }
        AIR_MOTOR => {
            let rpm = m.motor_rpm(id).unwrap_or(0.0);
            Some(turning(lang, format!("{:.0}", rpm.abs()), state.motor_dir))
        }
        _ => None,
    }
}

/// Os que têm fins de curso nas propriedades, vistos como os outros cilindros.
pub(super) fn cylinder_state(item: &SchematicItem, sim: &SimState) -> Option<CylinderState> {
    let config = Some(item).filter(|i| has_stroke(i));
    let config = config.map(parse_native_actuator_config)?;
    let [retracted, extended] =
        [&config.fc_retracted_tag, &config.fc_extended_tag].map(|t| normalized_tag(t));
    if retracted.is_empty() && extended.is_empty() {
        return None;
    }
    let state = sim.get(item.id);
    let pos = state.actuator_pos_permille.clamp(0, 1000) as u64;
    Some(CylinderState {
        tag: tag_upper(item),
        retracted_switch: retracted,
        extended_switch: extended,
        pos_permille: pos,
        before: pos,
        direction: i32::from(state.motor_dir),
        marks: Vec::new(),
    })
}

/// O número com que o cálculo segue a haste. Os mordentes não: a peça que agarram para-os antes do
/// fim do curso.
pub(super) fn rod_in_motor(item: &SchematicItem) -> Option<u32> {
    (item.tipo != GRIPPER).then_some(item.id as u32)
}

/// O contacto que está a meio do curso, e o que uma ventosa fecha com o vácuo.
pub(super) fn closed_switch(item: &SchematicItem, sim: &SimState) -> Option<String> {
    if !is_native(item) {
        return None;
    }
    let config = parse_native_actuator_config(item);
    let state = sim.get(item.id);
    let tag = match item.tipo {
        SUCTION_CUP => state.vacuum_active.then_some(config.fc_extended_tag),
        AIR_MOTOR => None,
        _ => {
            let middle = i32::from(config.mid_pos_pct) * 10;
            let there = (state.actuator_pos_permille - middle).abs() <= 50;
            there.then_some(config.fc_mid_tag)
        }
    };
    tag.map(|t| t.to_uppercase()).filter(|t| !t.is_empty())
}
