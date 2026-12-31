//! Os blocos de válvulas da folha, no cálculo e de volta: as que uma pressão comuta, os
//! temporizadores com reservatório, os módulos de passo, o sequenciador, o comando bimanual e os
//! blocos redundantes. Cada um são válvulas simples e nós que a folha não mostra.

use crate::base::tables::HashSet;

use fluidos::contrato::{EstadoCarretel, Valvula};
use fluidos::motor::{
    valvula_3_2_na, valvula_3_2_nc, valvula_5_2, Assento, Carretel, Comando, Dispositivo, Face,
    Lado, MotorFluidos, Porta, Sequencia, ENGATE_LPM, RETENCAO_LPM,
};

use super::air::{valve_ports, AirPart};
use super::commands::RIGHT_HAND;
use super::links::{position_detector, solenoid_on};
use super::motor::internal_node;
use super::readback::{ease_spool, mirror_channels};
use super::treatment::kpa;
use super::vacuum::kpa_of_bar;
use super::valves::{previous, Settings};
use crate::model::{ItemSimState, SchematicItem, SimState};
use crate::symbols::params::{
    air::{NOMINAL_FLOW, OPENING, VOLUME},
    flow::SWITCH_PRESSURE,
    supply::VALVE_FLOW,
    valves::{HELD_POSITION, RETURN_TIME, SWITCH_TIME},
};
use crate::symbols::pneu::blocos as b;
use crate::symbols::pneu::classe::fluidsim_class_of;
use crate::text::i18n::AppLanguage;

/// Quanto o sinal tem de voltar atrás para a válvula voltar (kPa); num ajuste pequeno, metade dele.
const HYSTERESIS_KPA: f64 = 10.0;
const VACUUM_HYSTERESIS_KPA: f64 = 3.0;
/// O reservatório do comando bimanual, que com o estrangulador todo aberto dá os 0,5 s entre uma
/// mão e a outra (l).
const TWO_HAND_L: f64 = 0.21;
/// Quanto o reservatório passa de metade da pressão das mãos para bloquear a válvula (kPa).
const TWO_HAND_KPA: f64 = 20.0;
/// A válvula do comando bimanual (l/min).
const TWO_HAND_LPM: f64 = 100.0;
/// Quem faz uma válvula: a 3/2 fechada ou a aberta.
type NewValve = fn(EstadoCarretel, Vec<fluidos::contrato::Acionamento>) -> Valvula;

/// Quantas vezes as ligações de lado a lado de um módulo de passo são mais largas do que a válvula,
/// que é quem manda no caudal.
const THROUGH: f64 = 10.0;
/// A área dos pilotos de um módulo de passo (cm²).
const STEP_PILOT_CM2: f64 = 1.3;
/// A força da mão (N).
const HAND_N: f64 = 100.0;
/// A mola das gavetas de um bloco redundante (N).
const SPRING_N: f64 = 20.0;
/// A pressão a partir da qual se diz que uma via tem ar (kPa).
const SIGNAL_KPA: f64 = 150.0;

impl AirPart<'_> {
    /// Junta ao cálculo uma peça desta família; `false` se não for uma delas.
    pub(super) fn add_blocks(&self, m: &mut MotorFluidos) -> bool {
        match self.class {
            c if b::e_comutada(c) => self.pressure_operated(m),
            c if b::e_temporizador(c) => self.reservoir_timer(m),
            c if b::e_modulo_de_passo(c) => self.stepper(m),
            c if b::e_de_seguranca(c) => self.safety_block(m),
            b::SEQUENCIADOR => self.sequencer(m),
            b::BIMANUAL => self.two_hand(m),
            _ => return false,
        }
        true
    }

    /// Junta uma parte da peça, com os nós dela.
    fn push(&self, m: &mut MotorFluidos, device: Dispositivo) {
        for no in device.nos() {
            m.garante_no(no);
        }
        m.dispositivos.push(device);
    }

    /// Junta a 3/2 que as pressões de `signal` comutam.
    fn switched(
        &self,
        m: &mut MotorFluidos,
        (valve, supply): (NewValve, u32),
        sinal: Comando<u32>,
        servo: Option<u32>,
        nominal_lpm: f64,
    ) {
        let id = self.id();
        let state =
            switched_valve(self.previous, id).map_or(EstadoCarretel::Repouso, |v| v.0.estado);
        let mut portas = valve_ports(m, id, self.ports, &["2", "3"]);
        portas.push(Porta::nova("1", supply));
        let device = Dispositivo::Comutada {
            id,
            valvula: valve(state, Vec::new()),
            portas,
            sinal,
            servo,
            nominal_lpm,
        };
        self.push(m, device);
    }

    fn pressure_operated(&self, m: &mut MotorFluidos) {
        let [supply, pilot] = ["1", "12"].map(|via| self.port_or_own(via));
        let sinal = match self.class {
            b::COMUTADA_POR_VACUO => signal(pilot, kpa(self.item, SWITCH_PRESSURE), true),
            _ => signal(pilot, kpa_of_bar(self.item, SWITCH_PRESSURE), false),
        };
        let nominal = self.setting(NOMINAL_FLOW);
        self.switched(m, (valvula_3_2_nc, supply), sinal, Some(supply), nominal);
    }

    /// O sinal enche o reservatório pelo estrangulador e esvazia-o pela retenção; é a pressão lá
    /// dentro que comuta a válvula.
    fn reservoir_timer(&self, m: &mut MotorFluidos) {
        let [supply, pilot] = ["1", "12"].map(|via| self.port_or_own(via));
        let inside = self.between(m, "R");
        m.litros.insert(inside, self.setting(VOLUME));
        self.fill(m, pilot, inside);
        let valve = match self.class {
            b::TEMPORIZADOR_NF => valvula_3_2_nc,
            _ => valvula_3_2_na,
        };
        let sinal = signal(inside, kpa(self.item, SWITCH_PRESSURE), false);
        self.switched(m, (valve, supply), sinal, None, self.setting(VALVE_FLOW));
    }

    /// O estrangulador que enche um reservatório, e a retenção que o esvazia.
    fn fill(&self, m: &mut MotorFluidos, from: u32, inside: u32) {
        let id = self.id();
        self.push(
            m,
            Dispositivo::Estrangulamento {
                id,
                a: from,
                b: inside,
                abertura: self.setting(OPENING),
                nominal_lpm: self.setting(NOMINAL_FLOW),
            },
        );
        self.push(
            m,
            Dispositivo::Retencao {
                id,
                entrada: inside,
                saida: from,
                nominal_lpm: RETENCAO_LPM,
                assento: Assento::default(),
            },
        );
    }

    /// Uma ligação de um lado ao outro do bloco, que se fecha do lado que não encosta a nenhum.
    fn through(&self, m: &mut MotorFluidos, inside: u32, ways: &[&str]) {
        let saidas = ways.iter().map(|via| self.port_or_own(via)).collect();
        self.push(
            m,
            Dispositivo::Distribuidor {
                id: self.id(),
                entrada: inside,
                saidas,
                nominal_lpm: ENGATE_LPM.max(THROUGH * self.setting(NOMINAL_FLOW)),
            },
        );
    }

    /// A memória do passo é uma 3/2 com um piloto de cada lado; uma válvula «E» junta-lhe a
    /// confirmação, e uma «OU» o rearme.
    fn stepper(&self, m: &mut MotorFluidos) {
        let id = self.id();
        m.nominais.insert(id, self.setting(NOMINAL_FLOW));
        let [supply, clear, either] = ["P0", "L0", "OU"].map(|via| self.between(m, via));
        self.through(m, supply, &["P", "P'"]);
        self.through(m, clear, &["L", "L'"]);
        let [output, on, off, next, confirm] =
            ["A", "Yn", "Zn+1", "Yn+1", "X"].map(|via| self.port_or_own(via));
        // Ligado, tira o ar ao passo anterior.
        self.through(m, output, &["Zn"]);
        // O rearme apaga o módulo A e liga o B, que é o último.
        let [with_clear, set, reset] = match self.class {
            b::PASSO_A => [off, on, either],
            _ => [on, either, off],
        };
        self.push(
            m,
            Dispositivo::Alternancia {
                id,
                a: with_clear,
                b: clear,
                saida: either,
            },
        );
        self.push(
            m,
            Dispositivo::DuasPressoes {
                id,
                a: output,
                b: confirm,
                saida: next,
            },
        );
        let vent = internal_node(id, "3");
        self.push(m, Dispositivo::Escape { id, no: vent });
        let starts = match b::comeca_ligado(self.item) {
            true => EstadoCarretel::Acionado,
            false => EstadoCarretel::Repouso,
        };
        let before = previous(self.previous, id).next();
        let (state, moving) = before.map_or((starts, None), |(valve, spool)| {
            (valve.estado, spool.and_then(|c| c.em_curso))
        });
        let side = |no| Lado {
            piloto: Some(Face {
                no,
                area_cm2: STEP_PILOT_CM2,
            }),
            ..Lado::default()
        };
        let held = self.setting(HELD_POSITION).round() as usize;
        let spool = Carretel {
            posicoes: 2,
            inicial: usize::from(starts == EstadoCarretel::Repouso),
            esquerdo: side(set),
            direito: side(reset),
            // Apagado é a posição 1 da ficha e ligado a 2.
            desejada: match held {
                0 => None,
                held => Some(2usize.saturating_sub(held)),
            },
            em_curso: moving,
            ..Carretel::default()
        };
        self.push(
            m,
            Dispositivo::Direcional {
                id,
                valvula: valvula_3_2_nc(state, Vec::new()),
                portas: vec![
                    Porta::nova("1", supply),
                    Porta::nova("2", output),
                    Porta::nova("3", vent),
                ],
                carretel: Some(Box::new(spool)),
            },
        );
    }

    fn sequencer(&self, m: &mut MotorFluidos) {
        let node = |via: &str| self.port_or_own(via);
        let before = sequence(self.previous, self.id());
        let steps = 1..=b::PASSOS;
        let device = Dispositivo::Sequenciador {
            id: self.id(),
            sequencia: Sequencia {
                alimentacao: node("P"),
                passos: steps
                    .map(|n| [node(&format!("A{n}")), node(&format!("X{n}"))])
                    .collect(),
                manual: node("MAN"),
                automatico: node("AUTO"),
                rearme: node("L"),
                passo: before.map_or(0, |s| s.passo),
                com_manual: before.is_some_and(|s| s.com_manual),
            },
        };
        self.push(m, device);
    }

    /// As duas mãos juntas dão ar à válvula; a primeira que chega começa a encher o reservatório,
    /// que ao fim do tempo a fecha. A saída com ar segura-a aberta.
    fn two_hand(&self, m: &mut MotorFluidos) {
        let id = self.id();
        let [left, right, output] = ["11", "12", "2"].map(|via| self.port_or_own(via));
        let [both, any, inside] = ["E", "OU", "R"].map(|via| self.between(m, via));
        m.litros.insert(inside, TWO_HAND_L);
        let (a, b) = (left, right);
        let saida = both;
        self.push(m, Dispositivo::DuasPressoes { id, a, b, saida });
        let saida = any;
        self.push(m, Dispositivo::Alternancia { id, a, b, saida });
        self.fill(m, any, inside);
        // Em proporção da pressão das mãos, para o tempo não depender dela.
        let sinal = Comando {
            pesos: vec![(inside, 1.0), (any, -0.5), (output, -1.0)],
            limiar_kpa: TWO_HAND_KPA,
            faixa_kpa: TWO_HAND_KPA / 2.0,
        };
        self.switched(m, (valvula_3_2_na, both), sinal, None, TWO_HAND_LPM);
    }

    /// Duas gavetas, cada uma com o solenoide e a mola dela. O ar só passa para a saída de trabalho
    /// com as duas atuadas.
    fn safety_block(&self, m: &mut MotorFluidos) {
        let id = self.id();
        let mut before = previous(self.previous, id);
        for _ in 0..2 {
            let (state, moving) = before
                .next()
                .map_or((EstadoCarretel::Repouso, None), |(valve, spool)| {
                    (valve.estado, spool.and_then(|c| c.em_curso))
                });
            let spool = Carretel {
                direito: Lado {
                    mola_n: SPRING_N,
                    ..Lado::default()
                },
                ida_s: self.setting(SWITCH_TIME),
                volta_s: self.setting(RETURN_TIME),
                em_curso: moving,
                ..Carretel::default()
            };
            m.dispositivos.push(Dispositivo::Direcional {
                id,
                valvula: Valvula::nova(state, Vec::new(), Vec::new()),
                portas: Vec::new(),
                carretel: Some(Box::new(spool)),
            });
        }
        let (valvula, ways): (_, &[&str]) = match self.class {
            b::SEGURANCA_5_2 => (
                valvula_5_2(EstadoCarretel::Repouso, Vec::new()),
                &["1", "2", "3", "4", "5"],
            ),
            _ => (
                valvula_3_2_nc(EstadoCarretel::Repouso, Vec::new()),
                &["1", "2", "3"],
            ),
        };
        let portas = valve_ports(m, id, self.ports, ways);
        let nominal_lpm = self.setting(NOMINAL_FLOW);
        self.push(
            m,
            Dispositivo::Redundante {
                id,
                valvula,
                portas,
                nominal_lpm,
            },
        );
    }
}

/// O que a pressão de `no` tem de fazer para comutar uma válvula: subir até ao ajuste ou, com
/// vácuo, descer até ele.
fn signal(no: u32, setting_kpa: f64, vacuum: bool) -> Comando<u32> {
    let (weight, most) = match vacuum {
        true => (-1.0, VACUUM_HYSTERESIS_KPA),
        false => (1.0, HYSTERESIS_KPA),
    };
    let threshold = setting_kpa.abs();
    Comando {
        pesos: vec![(no, weight)],
        limiar_kpa: threshold,
        faixa_kpa: most.min(threshold / 2.0),
    }
}

/// A válvula comutada pela pressão da peça `id`, e o que a comuta.
fn switched_valve(m: &MotorFluidos, id: u32) -> Option<(&Valvula, &Comando<u32>, &[Porta])> {
    m.dispositivos.iter().find_map(|d| match d {
        Dispositivo::Comutada {
            id: i,
            valvula,
            sinal,
            portas,
            ..
        } if *i == id => Some((valvula, sinal, portas.as_slice())),
        _ => None,
    })
}

fn sequence(m: &MotorFluidos, id: u32) -> Option<&Sequencia> {
    m.dispositivos.iter().find_map(|d| match d {
        Dispositivo::Sequenciador { id: i, sequencia } if *i == id => Some(sequencia),
        _ => None,
    })
}

/// Se cada gaveta da peça está atuada.
fn spools_on(m: &MotorFluidos, id: u32) -> [bool; 2] {
    let mut on = previous(m, id).map(|(valve, _)| valve.estado == EstadoCarretel::Acionado);
    std::array::from_fn(|_| on.next().unwrap_or(false))
}

/// O que se faz a uma destas peças durante a simulação: o parafuso, a mão e as bobinas. `coils` dá
/// as que têm pelo menos uma tensão.
pub(super) fn apply_commands(
    item: &SchematicItem,
    class: &str,
    sim: &SimState,
    m: &mut MotorFluidos,
    coils: &dyn Fn(f64) -> HashSet<String>,
) {
    let id = item.id as u32;
    let state = sim.get(item.id);
    if state.drive_setpoint_custom && b::com_gaveta(class) {
        let wanted = f64::from(state.drive_setpoint_tenths) / 10.0;
        for d in m.dispositivos.iter_mut().filter(|d| d.id() == id) {
            match d {
                Dispositivo::Estrangulamento { abertura, .. } => *abertura = wanted,
                Dispositivo::Comutada { sinal, .. } if b::e_comutada(class) => {
                    let pilot = sinal.pesos[0].0;
                    *sinal = signal(pilot, wanted, class == b::COMUTADA_POR_VACUO);
                }
                _ => {}
            }
        }
    }
    if b::e_modulo_de_passo(class) && state.manual_latched {
        let forces = match state.switch_pos {
            RIGHT_HAND => [0.0, HAND_N],
            _ => [HAND_N, 0.0],
        };
        m.comanda(id, forces[0], forces[1]);
    }
    if b::e_de_seguranca(class) {
        let settings = Settings::of(item);
        let coils = coils(settings.min_voltage());
        let mut side = 0;
        for d in &mut m.dispositivos {
            let Dispositivo::Direcional {
                id: i,
                carretel: Some(spool),
                ..
            } = d
            else {
                continue;
            };
            if *i == id {
                // O comando manual carrega nas duas.
                let on = state.manual_latched || solenoid_on(item, class, side, &coils);
                spool.esquerdo.comando_n = if on { settings.solenoid(0) } else { 0.0 };
                side += 1;
            }
        }
    }
}

/// O que a peça mostra na folha; `false` se não for uma destas.
pub(super) fn show(
    item: &SchematicItem,
    class: &str,
    m: &MotorFluidos,
    s: &mut ItemSimState,
    dt_ms: u64,
) -> bool {
    let id = item.id as u32;
    if b::e_de_seguranca(class) {
        mirror_channels(s, spools_on(m, id), dt_ms);
        s.active = spools_on(m, id) == [true; 2];
        return true;
    }
    if b::e_modulo_de_passo(class) {
        let on = spools_on(m, id)[0];
        // O ar que sai para o passo seguinte é o da válvula «E».
        let confirmed = m.dispositivos.iter().any(|d| match d {
            Dispositivo::DuasPressoes { id: i, a, b, .. } if *i == id => {
                [a, b].map(|no| m.manometrica_kpa(*no) >= SIGNAL_KPA) == [true; 2]
            }
            _ => false,
        });
        s.active = on;
        s.timer_elapsed_ms = u64::from(on) + u64::from(on && confirmed);
        return true;
    }
    if let Some(sequence) = sequence(m, id) {
        s.timer_elapsed_ms = sequence.passo as u64;
        s.active = m.manometrica_kpa(sequence.alimentacao) >= SIGNAL_KPA;
        return true;
    }
    let Some((valve, _, ports)) = switched_valve(m, id) else {
        return false;
    };
    let on = valve.estado == EstadoCarretel::Acionado;
    let output = ports.iter().find(|p| p.nome == "2");
    let output = output.map_or(0.0, |p| m.manometrica_kpa(p.no));
    if class == b::BIMANUAL {
        s.active = !on && output >= SIGNAL_KPA;
        s.timer_elapsed_ms = if on { 2 } else { u64::from(s.active) };
        return true;
    }
    s.active = on;
    s.timer_elapsed_ms = ease_spool(s.timer_elapsed_ms, on, dt_ms);
    // O que sai, para a janela de regulação: o ar do estrangulador ou a pressão da via 2.
    let throttled = m.dispositivos.iter().find_map(|d| match d {
        Dispositivo::Estrangulamento { id: i, a, .. } if *i == id => {
            Some(m.caudal_lpm(id, *a).abs())
        }
        _ => None,
    });
    s.drive_level_tenths = (throttled.unwrap_or(output) * 10.0).round() as i32;
    true
}

/// As TAGs dos detectores de posição que a peça tem fechados: os das gavetas atuadas.
pub(super) fn closed_detectors(item: &SchematicItem, sim: &SimState) -> Vec<String> {
    let tags = detectors(item);
    if tags == [None, None] {
        return Vec::new();
    }
    let on = spools_on(&sim.fluids, item.id as u32);
    tags.into_iter()
        .zip(on)
        .filter_map(|(tag, on)| tag.filter(|_| on))
        .collect()
}

/// As TAGs dos dois detectores de posição de um bloco redundante.
pub(super) fn detectors(item: &SchematicItem) -> [Option<String>; 2] {
    if !fluidsim_class_of(item).is_some_and(|c| b::e_de_seguranca(&c)) {
        return [None, None];
    }
    [0, 1].map(|side| position_detector(item, side))
}

/// O que se lê numa destas peças durante a simulação.
pub(super) fn reading(
    lang: AppLanguage,
    (item, class): (&SchematicItem, &str),
    m: &MotorFluidos,
    number: &dyn Fn(f64, usize) -> String,
) -> Option<String> {
    let id = item.id as u32;
    if let Some(sequence) = sequence(m, id) {
        let (now, all) = (sequence.passo + 1, sequence.passos.len());
        return Some(lang.format("Passo {} de {}", &[&now, &all]));
    }
    if b::e_modulo_de_passo(class) {
        let on = spools_on(m, id)[0];
        return Some(lang.tr(if on { "Ligado" } else { "Apagado" }).to_string());
    }
    if b::e_de_seguranca(class) {
        return Some(
            lang.tr(match spools_on(m, id)[..] {
                [true, true] => "As duas atuadas",
                [true, _] => "Só a gaveta A",
                [_, true] => "Só a gaveta B",
                _ => "Em repouso",
            })
            .to_string(),
        );
    }
    if class == b::BIMANUAL {
        return None;
    }
    let (_, sinal, _) = switched_valve(m, id)?;
    let now = m.manometrica_kpa(sinal.pesos.first()?.0) * sinal.pesos.first()?.1.signum();
    let vacuum = class == b::COMUTADA_POR_VACUO;
    let bar = |kpa: f64| number(if vacuum { -kpa } else { kpa } / 100.0, 2);
    Some(lang.format("{} de {} bar", &[&bar(now), &bar(sinal.limiar_kpa)]))
}
