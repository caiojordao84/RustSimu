//! O bloqueio, o caudal, a pressão e a comutação do ar da folha, no cálculo e de volta.

use fluidos::contrato::{Acionamento, EstadoCarretel, Valvula};
use fluidos::motor::{
    valvula_3_2_nc, Alivio, Assento, Comutacao, Dispositivo, Mola, MotorFluidos, Piloto, Porta,
    RETENCAO_LPM,
};

use super::air::{valve_ports, AirPart};
use super::readback::ease_spool;
use super::treatment::kpa;
use crate::model::{ItemSimState, SchematicItem, SimState};
use crate::symbols::params::{
    self,
    air::{NOMINAL_FLOW, OPENING},
    flow as f,
    supply::{PRESSURE, REGULATOR_FLOW},
};
use crate::symbols::pneu::bloqueio as b;
use crate::symbols::pneu::classe::{drawn_from_library, fluidsim_class_of};
use crate::text::i18n::AppLanguage;

/// A diferença de pressão que empurra a esfera de uma retenção.
const BALL_MOVES_KPA: f64 = 5.0;
/// A folga com que se diz que uma pressão chegou ao ajuste.
const REACHED_KPA: f64 = 2.0;
/// O ar a partir do qual se diz que passa (l/min).
const FLOWS_LPM: f64 = 0.5;

impl AirPart<'_> {
    /// Junta ao cálculo uma peça desta família; `false` se não for uma delas.
    pub(super) fn add_flow(&self, m: &mut MotorFluidos) -> bool {
        let id = self.id();
        let vias = [self.port_or_own("1"), self.port_or_own("2")];
        let [first, second] = vias;
        let own_flow = || self.setting(NOMINAL_FLOW);
        let device = match self.class {
            b::ALTERNANCIA | b::DUAS_PRESSOES => {
                m.nominais.insert(id, own_flow());
                let (a, b, saida) = (first, second, self.port_or_own("3"));
                match self.class {
                    b::ALTERNANCIA => Dispositivo::Alternancia { id, a, b, saida },
                    _ => Dispositivo::DuasPressoes { id, a, b, saida },
                }
            }
            b::ESCAPE_RAPIDO => {
                let escape = self.port_or_own("3");
                m.dispositivos.push(Dispositivo::Escape { id, no: escape });
                Dispositivo::EscapeRapido {
                    id,
                    entrada: first,
                    saida: second,
                    escape,
                    nominais_lpm: [own_flow(), self.setting(f::EXHAUST_FLOW)],
                }
            }
            // Os símbolos da biblioteca com este conceito são retenções simples.
            b::REGULADORA if drawn_from_library(self.item) => {
                self.check(vias, RETENCAO_LPM, Assento::default())
            }
            b::REGULADORA => {
                self.throttle_check(m, vias, [OPENING, NOMINAL_FLOW, f::RETURN_FLOW]);
                return true;
            }
            b::REGULADORA_DUPLA => {
                let keys = [
                    [OPENING, NOMINAL_FLOW, f::RETURN_FLOW],
                    [f::SECOND_OPENING, f::SECOND_FLOW, f::SECOND_RETURN_FLOW],
                ];
                for (names, keys) in [["1.1", "2.1"], ["1.2", "2.2"]].into_iter().zip(keys) {
                    self.throttle_check(m, names.map(|via| self.port_or_own(via)), keys);
                }
                return true;
            }
            b::BOCAL | b::ORIFICIO => self.throttle(vias, 100.0, own_flow()),
            b::ESTRANGULADORA | b::ORIFICIO_VARIAVEL => {
                self.throttle(vias, self.setting(OPENING), own_flow())
            }
            b::CONTADOR => self.counter(m),
            b::TEMPORIZADOR_NF | b::TEMPORIZADOR_NA => self.fixed_timer(m),
            b::SENSOR_DE_ANEL => Dispositivo::SensorDeAnel {
                id,
                alimentacao: first,
                sinal: second,
                ocupado: params::is_on(self.item, f::OCCUPIED),
            },
            c if c.starts_with(b::RETENCAO) => self.check(vias, own_flow(), self.seat()),
            c if b::e_reguladora_de_pressao(c) => self.regulator(m, vias),
            c if b::e_compensador(c) => Dispositivo::Compensador {
                id,
                a: first,
                b: second,
                pilotos: [self.port_or_own("3"), self.port_or_own("4")],
                abre: matches!(c, b::ABERTURA | b::ABERTURA_FIXO),
                ajuste_kpa: kpa(self.item, f::NOMINAL_PRESSURE),
                faixa_kpa: kpa(self.item, f::PRESSURE_BAND),
                nominal_lpm: own_flow(),
            },
            c if b::e_pressostato(c) => Dispositivo::Pressostato {
                id,
                no_ar: first,
                contra: (c == b::CONVERSOR).then_some(second),
                comuta: Comutacao {
                    kpa: kpa(self.item, f::SWITCH_PRESSURE),
                    histerese_kpa: kpa(self.item, f::HYSTERESIS),
                    abaixo: params::choice(self.item, f::SWITCH_KIND) == Some(f::VACUUM),
                },
                contato_fechado: self.previous.contato_fechado(id).unwrap_or(false),
            },
            _ => return false,
        };
        for no in device_nodes(&device) {
            m.garante_no(no);
        }
        m.dispositivos.push(device);
        true
    }

    fn check(&self, [entrada, saida]: [u32; 2], nominal_lpm: f64, assento: Assento) -> Dispositivo {
        Dispositivo::Retencao {
            id: self.id(),
            entrada,
            saida,
            nominal_lpm,
            assento,
        }
    }

    /// A mola e o piloto que a retenção tiver.
    fn seat(&self) -> Assento {
        let has_spring = [
            b::RETENCAO_COM_MOLA,
            b::PILOTADA_PARA_ABRIR_COM_MOLA,
            b::PILOTADA_PARA_FECHAR_COM_MOLA,
        ]
        .contains(&self.class);
        let pilot = match self.class {
            b::PILOTADA_PARA_ABRIR | b::PILOTADA_PARA_ABRIR_COM_MOLA => Some(("12", true)),
            b::PILOTADA_PARA_FECHAR | b::PILOTADA_PARA_FECHAR_COM_MOLA => Some(("10", false)),
            _ => None,
        };
        Assento {
            mola: has_spring.then(|| Mola {
                abre_kpa: kpa(self.item, f::CRACKING_PRESSURE),
                faixa_kpa: kpa(self.item, f::PRESSURE_BAND),
            }),
            piloto: pilot.map(|(via, abre)| Piloto {
                no: self.port_or_own(via),
                razao: self.setting(f::AREA_RATIO),
                abre,
            }),
        }
    }

    fn throttle(&self, [a, b]: [u32; 2], abertura: f64, nominal_lpm: f64) -> Dispositivo {
        Dispositivo::Estrangulamento {
            id: self.id(),
            a,
            b,
            abertura,
            nominal_lpm,
        }
    }

    /// Uma reguladora de caudal: o estrangulador e, ao lado dele, a retenção de 2 para 1.
    fn throttle_check(
        &self,
        m: &mut MotorFluidos,
        [a, b]: [u32; 2],
        [opening, flow, back]: [&str; 3],
    ) {
        let throttle = self.throttle([a, b], self.setting(opening), self.setting(flow));
        m.dispositivos.push(throttle);
        let free = self.setting(back);
        if params::has_fault(self.item, f::STUCK_CLOSED) {
            return;
        }
        // Presa aberta, passa também de 1 para 2.
        m.dispositivos
            .push(match params::has_fault(self.item, f::STUCK_OPEN) {
                true => self.throttle([a, b], 100.0, free),
                false => self.check([b, a], free, Assento::default()),
            });
    }

    fn regulator(&self, m: &mut MotorFluidos, [entrada, saida]: [u32; 2]) -> Dispositivo {
        let id = self.id();
        let vents = matches!(self.class, b::TRES_VIAS | b::TRES_VIAS_FIXA);
        let alivio = match vents {
            true => {
                let no = self.port_or_own("3");
                m.dispositivos.push(Dispositivo::Escape { id, no });
                Alivio::Via(no)
            }
            false => Alivio::Nenhum,
        };
        Dispositivo::Regulador {
            id,
            entrada,
            saida,
            ajuste_kpa: kpa(self.item, PRESSURE).max(0.0).round() as u32,
            faixa_kpa: kpa(self.item, f::PRESSURE_BAND),
            nominal_lpm: self.setting(REGULATOR_FLOW),
            alivio,
        }
    }

    /// A 3/2 de um contador ou de um temporizador, e as vias dela.
    fn three_ways(&self, m: &mut MotorFluidos) -> (Valvula, Vec<Porta>) {
        let id = self.id();
        m.nominais.insert(id, self.setting(NOMINAL_FLOW));
        let portas = valve_ports(m, id, self.ports, &["1", "2", "3"]);
        let state = drawn_valve(self.previous, id).map_or(EstadoCarretel::Repouso, |v| v.estado);
        (valvula_3_2_nc(state, vec![Acionamento::Piloto]), portas)
    }

    fn counter(&self, m: &mut MotorFluidos) -> Dispositivo {
        let id = self.id();
        let (valvula, portas) = self.three_ways(m);
        let contagem = self.setting(f::COUNT).round() as u32;
        let before = self.previous.dispositivos.iter().find_map(|d| match d {
            Dispositivo::Contador {
                id: i,
                contagem: from,
                faltam,
                com_sinal,
                ..
            } if *i == id && *from == contagem => Some((*faltam, *com_sinal)),
            _ => None,
        });
        let (faltam, com_sinal) = before.unwrap_or((contagem, false));
        Dispositivo::Contador {
            id,
            valvula,
            portas,
            sinal: self.port_or_own("12"),
            rearme: self.port_or_own("10"),
            a_mao: false,
            contagem,
            faltam,
            com_sinal,
        }
    }

    fn fixed_timer(&self, m: &mut MotorFluidos) -> Dispositivo {
        let id = self.id();
        let (valvula, portas) = self.three_ways(m);
        let opens = self.class == b::TEMPORIZADOR_NF;
        let acumulado_ms = timer_ms(self.previous, id).map_or(0.0, |(ms, _)| ms);
        Dispositivo::Temporizador {
            id,
            valvula,
            portas,
            normalmente_aberto: !opens,
            atraso_ms: (self.setting(f::DELAY) * 1000.0).round() as u32,
            acumulado_ms,
            sinal: self.port_or_own(if opens { "1" } else { "10" }),
        }
    }
}

/// Os nós que a folha pode não ter: os das vias que o símbolo não traz.
fn device_nodes(device: &Dispositivo) -> Vec<u32> {
    match device {
        Dispositivo::Contador { sinal, rearme, .. } => vec![*sinal, *rearme],
        Dispositivo::Temporizador { sinal, .. } => vec![*sinal],
        Dispositivo::Retencao { assento, .. } => assento.piloto.map(|p| p.no).into_iter().collect(),
        Dispositivo::Compensador { pilotos, .. } => pilotos.to_vec(),
        Dispositivo::Pressostato { contra, .. } => contra.iter().copied().collect(),
        _ => Vec::new(),
    }
}

/// A válvula do contador ou do temporizador `id`.
fn drawn_valve(m: &MotorFluidos, id: u32) -> Option<&Valvula> {
    m.dispositivos.iter().find_map(|d| match d {
        Dispositivo::Contador { id: i, valvula, .. }
        | Dispositivo::Temporizador { id: i, valvula, .. }
            if *i == id =>
        {
            Some(valvula)
        }
        _ => None,
    })
}

/// O tempo que um temporizador já contou, e o que tem de contar.
fn timer_ms(m: &MotorFluidos, id: u32) -> Option<(f64, u32)> {
    m.dispositivos.iter().find_map(|d| match d {
        Dispositivo::Temporizador {
            id: i,
            acumulado_ms,
            atraso_ms,
            ..
        } if *i == id => Some((*acumulado_ms, *atraso_ms)),
        _ => None,
    })
}

/// Os décimos de uma unidade em que se guarda a regulação feita durante a simulação: a abertura em
/// %, a pressão em kPa. As duas de uma reguladora dupla vão no mesmo número.
pub fn pair_of_openings(tenths: i32) -> [i32; 2] {
    [
        tenths.rem_euclid(PAIR_STEP),
        tenths.div_euclid(PAIR_STEP).clamp(0, 1000),
    ]
}

pub fn openings_as_one([first, second]: [i32; 2]) -> i32 {
    first + second * PAIR_STEP
}

/// Maior do que uma abertura toda (1000).
const PAIR_STEP: i32 = 2048;

/// A mão nas peças desta família: o parafuso das reguláveis, o rearme do contador e o objeto à
/// frente do sensor de anel.
pub(super) fn apply_commands(item: &SchematicItem, sim: &SimState, m: &mut MotorFluidos) {
    let state = sim.get(item.id);
    if !state.manual_latched && !state.drive_setpoint_custom {
        return;
    }
    let class = fluidsim_class_of(item).unwrap_or_default();
    let wanted = (state.drive_setpoint_custom && b::e_regulavel(&class))
        .then_some(state.drive_setpoint_tenths);
    let mut openings = wanted
        .map(|t| match class.as_str() {
            b::REGULADORA_DUPLA => pair_of_openings(t).to_vec(),
            _ => vec![t],
        })
        .unwrap_or_default()
        .into_iter();
    let id = item.id as u32;
    for d in m.dispositivos.iter_mut().filter(|d| d.id() == id) {
        match d {
            // O estrangulador de uma reguladora vem antes da retenção dela, que não se regula.
            Dispositivo::Estrangulamento { abertura, .. } => {
                if let Some(tenths) = openings.next() {
                    *abertura = f64::from(tenths) / 10.0;
                }
            }
            Dispositivo::Regulador { ajuste_kpa, .. } => {
                *ajuste_kpa = wanted.map_or(*ajuste_kpa, |t| (t / 10).max(0) as u32);
            }
            Dispositivo::Compensador { ajuste_kpa, .. } => {
                *ajuste_kpa = wanted.map_or(*ajuste_kpa, |t| f64::from(t) / 10.0);
            }
            Dispositivo::Contador { a_mao, .. } => *a_mao = state.manual_latched,
            Dispositivo::SensorDeAnel { ocupado, .. } => *ocupado ^= state.manual_latched,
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
    dt_ms: u64,
) -> bool {
    let id = item.id as u32;
    if b::e_pressostato(class) {
        s.active = m.contato_fechado(id).unwrap_or(false);
        return true;
    }
    if b::e_regulavel(class) {
        let output = regulated(m, id).unwrap_or(0.0);
        s.drive_level_tenths = (output * 10.0).round() as i32;
    }
    if b::com_gaveta(class) {
        let on = drawn_valve(m, id).is_some_and(|v| v.estado == EstadoCarretel::Acionado);
        // O normalmente aberto desenha-se atuado quando fecha.
        let on = on != (class == b::TEMPORIZADOR_NA);
        let now = b::permil_da_gaveta(s.timer_elapsed_ms);
        let spool = ease_spool(now, on, dt_ms);
        s.active = on;
        s.timer_elapsed_ms = b::permil_do_contador(left_to_count(m, id).unwrap_or(0), spool);
        return true;
    }
    let before = s.timer_elapsed_ms;
    let mut state: Option<u64> = None;
    let mut throttles = 0;
    for d in m.dispositivos.iter().filter(|d| d.id() == id) {
        let kpa = |no: u32| m.manometrica_kpa(no);
        // A esfera só muda de lado quando a pressão a empurra.
        let ball = |a: u32, b: u32, was: bool| match kpa(b) - kpa(a) {
            diff if diff > BALL_MOVES_KPA => true,
            diff if diff < -BALL_MOVES_KPA => false,
            _ => was,
        };
        match d {
            Dispositivo::Alternancia { a, b, .. } => {
                state = Some(u64::from(ball(*a, *b, before == 1)));
            }
            Dispositivo::EscapeRapido { entrada, saida, .. } => {
                state = Some(u64::from(ball(*entrada, *saida, before == 1)));
            }
            Dispositivo::DuasPressoes { a, b, .. } => {
                state = Some(match kpa(*a) - kpa(*b) {
                    diff if diff > BALL_MOVES_KPA => 1,
                    diff if diff < -BALL_MOVES_KPA => 2,
                    _ => 0,
                });
            }
            // A reguladora de caudal mostra a esfera afastada quando o ar volta por ela.
            Dispositivo::Estrangulamento { a, b, .. } if class.starts_with(b::REGULADORA) => {
                if class == b::REGULADORA_DUPLA || throttles == 0 {
                    let back = u64::from(kpa(*b) > kpa(*a) + BALL_MOVES_KPA);
                    let stuck_open = params::has_fault(item, f::STUCK_OPEN);
                    let stuck_closed = params::has_fault(item, f::STUCK_CLOSED);
                    let bit = match (stuck_open, stuck_closed) {
                        (true, _) => 1,
                        (_, true) => 0,
                        _ => back,
                    };
                    state = Some(state.unwrap_or(0) | bit << throttles);
                }
                throttles += 1;
            }
            Dispositivo::Retencao { .. } if class.starts_with(b::RETENCAO) => {
                state = Some(u64::from(m.retencao_aberta(id).unwrap_or(false)));
            }
            Dispositivo::Regulador {
                saida,
                ajuste_kpa,
                alivio,
                ..
            } if b::e_reguladora_de_pressao(class) => {
                // As unidades de tratamento também têm uma, mas o desenho delas é outro.
                let reached = kpa(*saida) >= f64::from(*ajuste_kpa) - REACHED_KPA;
                let vents = match alivio {
                    Alivio::Via(no) => -m.caudal_lpm(id, *no) >= FLOWS_LPM,
                    _ => false,
                };
                state = Some(match class {
                    b::COM_MANOMETRO => b::estado_com_kpa(reached, m.pressao_kpa(*saida)),
                    _ if vents => 2,
                    _ => u64::from(reached),
                });
            }
            Dispositivo::Compensador {
                pilotos: [against, with],
                ajuste_kpa,
                ..
            } => {
                let difference = kpa(*against) - kpa(*with);
                state = Some(u64::from(difference >= ajuste_kpa - REACHED_KPA));
            }
            Dispositivo::SensorDeAnel { ocupado, .. } => state = Some(u64::from(*ocupado)),
            _ => {}
        }
    }
    let Some(state) = state else {
        // As de passagem fixa só têm um desenho.
        return b::CLASSES.contains(&class);
    };
    s.timer_elapsed_ms = state;
    if class == b::SENSOR_DE_ANEL {
        s.active = state == 1;
    }
    true
}

/// O que sai agora de uma peça regulável: o caudal (l/min) ou a pressão da saída (kPa).
fn regulated(m: &MotorFluidos, id: u32) -> Option<f64> {
    m.dispositivos.iter().find_map(|d| match d {
        // A soma do que entra pela via 1, pelo estrangulador e pela retenção.
        Dispositivo::Estrangulamento { id: i, a, .. } if *i == id => {
            Some(m.caudal_lpm(id, *a).abs())
        }
        Dispositivo::Regulador { id: i, saida, .. }
        | Dispositivo::Compensador {
            id: i, b: saida, ..
        } if *i == id => Some(m.manometrica_kpa(*saida)),
        _ => None,
    })
}

fn left_to_count(m: &MotorFluidos, id: u32) -> Option<u32> {
    m.dispositivos.iter().find_map(|d| match d {
        Dispositivo::Contador { id: i, faltam, .. } if *i == id => Some(*faltam),
        _ => None,
    })
}

/// O que se lê numa destas peças durante a simulação; `number` escreve um valor com as casas
/// pedidas.
pub(super) fn reading(
    lang: AppLanguage,
    class: &str,
    (m, id): (&MotorFluidos, u32),
    number: &dyn Fn(f64, usize) -> String,
) -> Option<String> {
    if let Some(left) = left_to_count(m, id) {
        return Some(match left {
            0 => lang.tr("Contagem completa").to_string(),
            _ => lang.format("Faltam {}", &[&left]),
        });
    }
    if let Some((done, all)) = timer_ms(m, id).filter(|_| b::com_gaveta(class)) {
        let all = f64::from(all) / 1000.0;
        let done = (done / 1000.0).min(all);
        return Some(lang.format("{} de {} s", &[&number(done, 1), &number(all, 1)]));
    }
    let mpa = |no: u32| format!("{} MPa", number(m.manometrica_kpa(no) / 1000.0, 2));
    let found = m.dispositivos.iter().filter(|d| d.id() == id);
    found.into_iter().find_map(|d| match d {
        Dispositivo::Regulador { saida, .. } if b::e_reguladora_de_pressao(class) => {
            Some(mpa(*saida))
        }
        Dispositivo::Compensador { b, .. } => Some(mpa(*b)),
        Dispositivo::Estrangulamento { a, .. } => {
            Some(format!("{} l/min", number(m.caudal_lpm(id, *a).abs(), 0)))
        }
        Dispositivo::Pressostato {
            no_ar,
            contra,
            contato_fechado,
            ..
        } => {
            let other = contra.map_or(0.0, |no| m.manometrica_kpa(no));
            let state = lang.tr(if *contato_fechado {
                "fechado"
            } else {
                "aberto"
            });
            let mpa = number((m.manometrica_kpa(*no_ar) - other) / 1000.0, 2);
            Some(lang.format("{} MPa, contato {}", &[&mpa, &state]))
        }
        _ => None,
    })
}
