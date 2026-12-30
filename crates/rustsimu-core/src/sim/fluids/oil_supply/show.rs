//! O que as peças que dão e guardam o óleo mostram na folha, e o que se lê ao passar por elas.

use fluidos::motor::MotorFluidos;
use fluidos::oleo::{enchimento, PecaOleo, AMBIENTE_C};

use super::commands::{lever, steering_opening, wheel_torque, Lever};
use super::speed;
use crate::model::{ItemSimState, SchematicItem, SimState};
use crate::sim::fluids::motor::internal_node;
use crate::sim::fluids::reading::turning;
use crate::symbols::params::flow::CRACKING_PRESSURE;
use crate::symbols::params::supply::CLOGGED;
use crate::symbols::params::{self, oil_supply as p};
use crate::symbols::pneu::alimentacao_oleo as a;
use crate::symbols::pneu::classe::fluidsim_class_of;
use crate::symbols::pneu::hidraulica as h;
use crate::text::i18n::AppLanguage;

/// Abaixo disto uma bomba variável está reduzida.
const REDUCED: f64 = 0.98;
/// A velocidade a que se vê uma peça a rodar (rad/s).
const TURNS: f64 = 0.1;

const RPM: f64 = 60.0 / std::f64::consts::TAU;

/// O óleo que sai da peça por este nó, em l/min.
fn leaves(m: &MotorFluidos, id: u32, node: u32) -> f64 {
    -m.caudal_lpm(id, node)
}

/// O que a peça mostra na folha; `false` se não for uma destas.
pub(in crate::sim::fluids) fn show(
    item: &SchematicItem,
    class: &str,
    m: &MotorFluidos,
    s: &mut ItemSimState,
) -> bool {
    let id = item.id as u32;
    let limit = |key| params::number(item, key).unwrap_or(0.0) * 1000.0;
    let mut pumps = m.pecas_oleo(id).filter_map(|part| match part {
        PecaOleo::Bomba {
            pressao,
            ligada,
            sobrepressao,
            regulacao,
            ..
        } => Some((*pressao, *ligada, *sobrepressao, regulacao.as_ref())),
        _ => None,
    });
    let main = pumps.next();
    let on = main.is_some_and(|pump| pump.1);
    let reduced = main
        .and_then(|pump| pump.3)
        .is_some_and(|r| r.parte < REDUCED);
    let relieving = |node: u32| m.oleo_kpa(node) > limit(CRACKING_PRESSURE);
    let state = match class {
        h::BOMBA | a::BOMBA_VARIAVEL => {
            s.fault = main.is_some_and(|pump| pump.2);
            let flow = main.map_or(0.0, |pump| leaves(m, id, pump.0));
            s.drive_level_tenths = (flow * 10.0).round() as i32;
            u64::from(on)
        }
        a::UNIDADE_SIMPLES => u64::from(on),
        a::UNIDADE => match main {
            Some(pump) if on => 1 + u64::from(relieving(pump.0)),
            _ => 0,
        },
        a::BOMBA_MOTOR => {
            let (turns, flow) = turning_of(item, m);
            s.drive_level_tenths = (flow * 10.0).round() as i32;
            s.fault = main.is_some_and(|pump| pump.2);
            match turns {
                0 => 0,
                1 => 1,
                _ => 2,
            }
        }
        a::BOMBA_DE_PALHETAS => u64::from(on && reduced),
        a::BOMBA_A_AR => match m.peca_oleo(id) {
            Some(PecaOleo::BombaDeAr {
                pistao, rompida, ..
            }) => {
                s.fault = *rompida;
                a::estado_da_bomba_a_ar(pistao.posicao, pistao.velocidade > 0.0)
            }
            _ => 0,
        },
        c if a::e_central(c) => match pumps.next() {
            Some(second) if on => a::estado_da_central(reduced, relieving(second.0)),
            _ => 0,
        },
        c if a::e_direcao(c) => {
            s.drive_level_tenths = (speed(m, id) * RPM * 10.0).round() as i32;
            let torque = wheel_torque(item, s);
            match steering_opening(torque) > 0.0 {
                true => 1 + u64::from(torque > 0.0),
                false => 0,
            }
        }
        a::MANGUEIRA => u64::from(s.manual_latched),
        h::ACUMULADOR | a::ACUMULADOR_GERAL | a::ACUMULADOR_COM_BLOCO => {
            let (_, oil) = stored(m, id).unwrap_or_default();
            s.active = oil > 0.0;
            s.timer_elapsed_ms = match class {
                a::ACUMULADOR_COM_BLOCO => u64::from(s.switch_pos.min(2)),
                a::ACUMULADOR_GERAL => u64::from(oil > 0.0),
                _ => (oil * 1000.0) as u64,
            };
            return true;
        }
        a::FILTRO => u64::from(params::has_fault(item, CLOGGED)),
        a::MULTIPLICADOR => u64::from(speed(m, id) > TURNS),
        a::DISTRIBUIDOR_COM_MANOMETRO => {
            let kpa = m.oleo_kpa(internal_node(id, "hub")).max(0.0);
            kpa.round() as u64
        }
        a::RESFRIADOR | a::AQUECEDOR | a::EM_T | a::DISTRIBUIDOR => 0,
        _ => return false,
    };
    s.active = state != 0;
    s.timer_elapsed_ms = state;
    true
}

/// Para que lado roda uma bomba-motor, e o óleo que sai dela (l/min).
fn turning_of(item: &SchematicItem, m: &MotorFluidos) -> (i8, f64) {
    let id = item.id as u32;
    match m.peca_oleo(id) {
        Some(PecaOleo::Bomba {
            pressao,
            ligada: true,
            ..
        }) => {
            let rotation = params::number(item, p::ROTATION).unwrap_or(0.0);
            let way = if rotation == 0.0 {
                0.0
            } else {
                rotation.signum()
            };
            (way as i8, leaves(m, id, *pressao))
        }
        Some(PecaOleo::Rotativa {
            velocidade, lados, ..
        }) => {
            let way = i8::from(*velocidade > TURNS) - i8::from(*velocidade < -TURNS);
            let out = if way < 0 { lados[0] } else { lados[1] };
            (way, leaves(m, id, out))
        }
        _ => (0, 0.0),
    }
}

/// O nó de um acumulador, e a parte dele que tem óleo.
fn stored(m: &MotorFluidos, id: u32) -> Option<(u32, f64)> {
    m.pecas_oleo(id).find_map(|part| match part {
        PecaOleo::Acumulador {
            no,
            volume_cm3,
            oleo_mm3,
            ..
        } => Some((*no, enchimento(*volume_cm3, *oleo_mm3))),
        _ => None,
    })
}

/// O que se lê ao passar o rato por uma destas peças.
pub(in crate::sim::fluids) fn reading(
    lang: AppLanguage,
    item: &SchematicItem,
    sim: &SimState,
) -> Option<String> {
    let class = fluidsim_class_of(item)?;
    let (m, id) = (&sim.fluids, item.id as u32);
    let state = sim.get(item.id);
    let bar = |node: u32| format!("{:.0}", (m.oleo_kpa(node) / 100.0).max(0.0));
    let lpm = |node: u32| format!("{:.1}", leaves(m, id, node).abs());
    let gives = |node: u32| format!("{} bar, {} l/min", bar(node), lpm(node));
    let part = m.peca_oleo(id)?;
    Some(match (class.as_str(), part) {
        (a::BOMBA_MOTOR, PecaOleo::Rotativa { velocidade, .. }) => {
            let rpm = format!("{:.0}", velocidade.abs() * RPM);
            turning(lang, rpm, turning_of(item, m).0)
        }
        (_, PecaOleo::Bomba { ligada: false, .. }) => lang.tr("Motor elétrico parado").into(),
        (
            h::BOMBA | a::BOMBA_VARIAVEL | a::BOMBA_MOTOR,
            PecaOleo::Bomba {
                sobrepressao: true, ..
            },
        ) => lang
            .tr("Sem saída para o óleo: falta uma limitadora de pressão")
            .into(),
        (c, PecaOleo::Bomba { pressao, .. }) if a::e_central(c) => {
            let second = m.pecas_oleo(id).filter_map(|part| match part {
                PecaOleo::Bomba { pressao, .. } => Some(*pressao),
                _ => None,
            });
            let second = second.last().unwrap_or(*pressao);
            format!("P1: {} · P2: {}", gives(*pressao), gives(second))
        }
        (_, PecaOleo::Bomba { pressao, .. }) => gives(*pressao),
        (_, PecaOleo::BombaDeAr { rompida: true, .. }) => {
            lang.tr("Disco de ruptura rompido").into()
        }
        (
            _,
            PecaOleo::BombaDeAr {
                pressao, pistao, ..
            },
        ) => {
            let stroke = lang.format("Curso: {}%", &[&format!("{:.0}", pistao.posicao * 100.0)]);
            format!("{stroke} · {} bar", bar(*pressao))
        }
        (c, PecaOleo::Rotativa { velocidade, .. }) if a::e_direcao(c) => {
            turning(lang, format!("{:.0}", velocidade.abs() * RPM), {
                let turned = velocidade.abs() > TURNS;
                i8::from(turned)
                    * if wheel_torque(item, &state) < 0.0 {
                        -1
                    } else {
                        1
                    }
            })
        }
        (_, PecaOleo::Rotativa { lados, .. }) => {
            let high = m.pecas_oleo(id).find_map(|part| match part {
                PecaOleo::Fuga { de, .. } => Some(*de),
                _ => None,
            })?;
            let low = match speed(m, id) > TURNS {
                true => lados[0],
                false => high,
            };
            format!("{} bar → {} bar", bar(low), bar(high))
        }
        (_, PecaOleo::Acumulador { .. }) => {
            let (node, oil) = stored(m, id)?;
            let holds = lang.format(
                "{} bar, {}% de óleo",
                &[&bar(node), &format!("{:.0}", oil * 100.0)],
            );
            match class.as_str() {
                a::ACUMULADOR_COM_BLOCO => {
                    let at = match lever(&state) {
                        Lever::Closed => "Bloqueado",
                        Lever::Open => "Ligado ao circuito",
                        Lever::Emptying => "Descarregando",
                    };
                    format!("{} · {holds}", lang.tr(at))
                }
                _ => holds,
            }
        }
        (a::MANGUEIRA, _) => match state.manual_latched {
            true => lang.tr("Desengatada").into(),
            false => lang.tr("Engatada").into(),
        },
        (a::FILTRO, PecaOleo::Passagens { passagens, .. }) => {
            let way = passagens.first()?;
            let lost = (m.oleo_kpa(way.de) - m.oleo_kpa(way.para)).abs() / 100.0;
            lang.format("Perda de pressão: {} bar", &[&format!("{lost:.1}")])
        }
        (_, PecaOleo::Permutador { saida, .. }) => {
            let at = m.temperaturas_oleo.get(saida).copied();
            let at = format!("{:.0}", at.unwrap_or(AMBIENTE_C));
            lang.format("Óleo a {} °C", &[&at])
        }
        (_, PecaOleo::Passagens { .. }) => {
            lang.format("Pressão: {} bar", &[&bar(internal_node(id, "hub"))])
        }
        _ => return None,
    })
}
