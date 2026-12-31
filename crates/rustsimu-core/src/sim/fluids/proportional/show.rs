//! O que os proporcionais mostram na folha, e o que se lê ao passar por eles.

use crate::base::tables::HashMap;

use fluidos::motor::{Dispositivo, MotorFluidos};
use fluidos::oleo::PecaOleo;

use super::commands::{lever_of, part_asked, pressure, sections};
use crate::model::{ItemSimState, SchematicItem, SimState};
use crate::symbols::params::flow::PRESSURE_BAND;
use crate::symbols::params::proportional as p;
use crate::symbols::params::{self};
use crate::symbols::pneu::classe::fluidsim_class_of;
use crate::symbols::pneu::proporcionais::{self as c, Mostra};
use crate::text::i18n::AppLanguage;

/// Quanto está aberta a passagem `k`, de 0 a 1.
fn opening(m: &MotorFluidos, id: u32, k: usize) -> f64 {
    let by = m.pecas_oleo(id).find_map(|part| match part {
        PecaOleo::Passagens { passagens, .. } => passagens.get(k)?.comando.as_ref(),
        _ => None,
    });
    by.map_or(0.0, |by| {
        (by.excesso_kpa(&|n| m.oleo_kpa(n)) / by.faixa_kpa).clamp(0.0, 1.0)
    })
}

/// A pressão que a reguladora de ar segura (kPa), e a que tem na saída.
fn regulated(m: &MotorFluidos, id: u32) -> Option<[f64; 2]> {
    m.dispositivos.iter().find_map(|d| match d {
        Dispositivo::Regulador {
            id: i,
            ajuste_kpa,
            saida,
            ..
        } if *i == id => Some([f64::from(*ajuste_kpa), m.manometrica_kpa(*saida)]),
        _ => None,
    })
}

/// A casa em que está uma peça que enche, segura ou esvazia: 2, 1 ou 0.
fn house(fills: bool, empties: bool) -> u8 {
    match (fills, empties) {
        (true, _) => 2,
        (_, true) => 0,
        _ => 1,
    }
}

/// A parte de `most` que `value` é, numa régua de −1 a 1.
fn on_ruler(value: f64, [least, most]: [f64; 2]) -> f64 {
    match most > least {
        true => (2.0 * (value - least) / (most - least) - 1.0).clamp(-1.0, 1.0),
        false => -1.0,
    }
}

/// O que a peça mostra na folha; `false` se não for uma destas.
pub(in crate::sim::fluids) fn show(
    item: &SchematicItem,
    class: &str,
    ports: &dyn Fn() -> HashMap<String, u32>,
    m: &MotorFluidos,
    s: &mut ItemSimState,
    part: f64,
) -> bool {
    if !c::e_proporcional(class) {
        return false;
    }
    let id = item.id as u32;
    let shown = match class {
        c::REGULADORA_DE_AR => {
            let [set, out] = regulated(m, id).unwrap_or_default();
            let n = |key| params::number(item, key).unwrap_or(0.0) * 100.0;
            // A regulação para um pouco antes do ajuste.
            let near = n(PRESSURE_BAND).min(set.max(1.0) / 2.0);
            Mostra {
                marca: part_of(set, p::SET.map(n)),
                outra: 0.0,
                casa: house(
                    set > 0.0 && out < set - near,
                    set <= 0.0 || out > set + near,
                ),
            }
        }
        c::REDUTORA_3_VIAS => Mostra {
            marca: part,
            outra: 0.0,
            casa: house(
                part > 0.0 && opening(m, id, 0) > 0.02,
                part <= 0.0 || opening(m, id, 1) > 0.001,
            ),
        },
        c::LIMITADORA | c::LIMITADORA_PILOTADA => Mostra {
            marca: part,
            outra: shown_part(opening(m, id, 0)),
            casa: 0,
        },
        c::REDUTORA_PILOTADA => Mostra {
            marca: part,
            outra: shown_part(1.0 - opening(m, id, 0)),
            casa: 0,
        },
        c::BOMBA => {
            let flow = m.pecas_oleo(id).find_map(|piece| match piece {
                PecaOleo::Bomba {
                    lpm, sobrepressao, ..
                } => Some((*lpm, *sobrepressao)),
                _ => None,
            });
            let (lpm, over) = flow.unwrap_or_default();
            s.fault = over;
            Mostra {
                marca: part,
                outra: f64::from(u8::from(lpm > 0.0)),
                casa: 0,
            }
        }
        c::DE_ALAVANCA => {
            let ports = ports();
            let flow = |way: &str| ports.get(way).map_or(0.0, |&n| m.caudal_lpm(id, n));
            let through = flow("P1").abs().max(flow("P2").abs());
            s.drive_level_tenths = (through * 10.0).round() as i32;
            Mostra {
                marca: lever_of(item, s),
                ..Mostra::default()
            }
        }
        c::BLOCO => {
            let ports = ports();
            let kpa = |way: &str| ports.get(way).map_or(0.0, |&n| m.oleo_kpa(n));
            let at = sections(s, kpa);
            let load = |k: usize| match at[k] {
                x if x > 0.0 => kpa(&format!("A{}", k + 1)),
                x if x < 0.0 => kpa(&format!("B{}", k + 1)),
                _ => f64::NEG_INFINITY,
            };
            let flow = ports.get("P").map_or(0.0, |&n| m.caudal_lpm(id, n));
            s.drive_level_tenths = (flow.abs() * 10.0).round() as i32;
            Mostra {
                marca: at[0],
                outra: at[1],
                casa: match () {
                    () if at == [0.0; 2] => 0,
                    () if load(1) > load(0) => 2,
                    () => 1,
                },
            }
        }
        _ => {
            let at = m
                .carreteis_continuos(id)
                .next()
                .map_or(0.0, |s| s.posicao());
            // O que falta para chegar ao centro acaba por não se ver.
            let at = if at.abs() < 1e-3 { 0.0 } else { at };
            Mostra {
                marca: at,
                outra: if class == c::ESTRANGULADORA { at } else { 0.0 },
                casa: 0,
            }
        }
    };
    s.active = shown != Mostra::default();
    s.timer_elapsed_ms = shown.num_numero();
    true
}

/// A parte de um intervalo em que está um valor, de 0 a 1.
fn part_of(value: f64, range: [f64; 2]) -> f64 {
    (on_ruler(value, range) + 1.0) / 2.0
}

/// Uma abertura que mal se vê mostra-se fechada.
fn shown_part(opening: f64) -> f64 {
    if opening < 0.005 {
        0.0
    } else {
        opening
    }
}

/// Onde está o carretel, o que a pressão devia ser ou o comando da bomba.
pub fn reading(lang: AppLanguage, item: &SchematicItem, sim: &SimState) -> Option<String> {
    let class = fluidsim_class_of(item).filter(|class| c::e_proporcional(class))?;
    let (id, state) = (item.id as u32, sim.get(item.id));
    let percent = |part: f64| format!("{:.0}", part * 100.0);
    let bar = |kpa: f64| format!("{:.1}", kpa / 100.0);
    let shown = Mostra::do_numero(state.timer_elapsed_ms);
    Some(match class.as_str() {
        c::REGULADORA_DE_AR => {
            let [set, out] = regulated(&sim.fluids, id)?;
            let set = lang.format("Ajuste: {} bar", &[&bar(set)]);
            format!("{set} · {} bar", bar(out))
        }
        c::LIMITADORA | c::LIMITADORA_PILOTADA | c::REDUTORA_3_VIAS | c::REDUTORA_PILOTADA => {
            let set = pressure(
                item,
                &class,
                part_asked(item, [Some(&sim.drives), None], &class),
            );
            lang.format("Ajuste: {} bar", &[&bar(set)])
        }
        c::BOMBA => {
            let lpm = sim.fluids.pecas_oleo(id).find_map(|piece| match piece {
                PecaOleo::Bomba { lpm, .. } => Some(*lpm),
                _ => None,
            })?;
            format!("{lpm:.2} l/min")
        }
        c::BLOCO => {
            let at = [shown.marca, shown.outra].map(percent);
            lang.format("Carretel: {}%", &[&at.join("% / ")])
        }
        c::DE_ALAVANCA => {
            let at = percent(lever_of(item, &state));
            lang.format("Carretel: {}%", &[&at])
        }
        _ => {
            let spool = sim.fluids.carreteis_continuos(id).next()?;
            let at = spool.posicao();
            // Sem o "-0" de um carretel quase ao centro.
            let at = if at.abs() < 0.005 { 0.0 } else { at };
            lang.format("Carretel: {}%", &[&percent(at)])
        }
    })
}
