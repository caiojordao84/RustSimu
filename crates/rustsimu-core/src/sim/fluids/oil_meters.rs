//! Os medidores de óleo da folha: o que põem no cálculo e o que leem dele.

use crate::base::tables::HashMap;

use fluidos::motor::MotorFluidos;
use fluidos::oleo::PecaOleo;

use super::oil_actuators::rpm;
use super::oil_supply::{way, OilPart};
use super::treatment::kpa;
use crate::model::{ItemSimState, SchematicItem, SimState};
use crate::symbols::params::actuators::{DISPLACEMENT, FRICTION, INERTIA, LEAKAGE};
use crate::symbols::params::flow::SWITCH_PRESSURE;
use crate::symbols::params::meters::{SHOWS, TOTAL};
use crate::symbols::params::oil_supply::RESISTANCE;
use crate::symbols::params::{self, oil_meters as p};
use crate::symbols::pneu::classe::fluidsim_class_of;
use crate::symbols::pneu::medida_oleo as v;
use crate::symbols::pneu::medidores::leitura_de_vazao;
use crate::symbols::pneu::sensores;
use crate::symbols::pneu::symbols::estado_do_manometro;

/// A partir daqui um medidor vê passar óleo (l/min).
const FLOWS_LPM: f64 = 0.05;

/// Se só lê, sem nada seu no cálculo.
pub(super) fn only_reads(class: &str) -> bool {
    matches!(class, v::DIFERENCIAL | v::INDICADOR)
        || sensores::e_de_oleo(class) && !sensores::e_de_vazao(class)
}

/// Se é um destes, também dos que só leem.
pub(super) fn is_one(class: &str) -> bool {
    v::CLASSES.contains(&class) || sensores::e_de_oleo(class)
}

/// As peças do cálculo. O medidor simples soma o óleo que por ele passa.
pub(super) fn parts(part: &OilPart, m: &mut MotorFluidos) -> Vec<PecaOleo> {
    let id = part.id();
    if [v::DE_VAZAO, sensores::DE_VAZAO_DE_OLEO].contains(&part.class) {
        let so_far = part.previous.totais.get(&id).copied().unwrap_or(0.0);
        m.totais.insert(id, so_far);
        let through = way(part.no("1"), part.no("2"), part.n(RESISTANCE));
        return vec![part.ways(vec![through])];
    }
    vec![
        PecaOleo::Rotativa {
            id,
            lados: [part.no("A"), part.no("B")],
            cilindrada_cm3: part.n(DISPLACEMENT),
            atrito: part.n(FRICTION),
            inercia: part.n(INERTIA),
            externo: 0.0,
            freio: 0.0,
            acoplada: None,
            velocidade: part.speed_before(),
        },
        part.leak("A", "B", LEAKAGE),
    ]
}

/// A vazão que o tacómetro diz (l/min), que não conta a que foge sem o fazer girar.
fn by_turns(item: &SchematicItem, m: &MotorFluidos) -> f64 {
    let litres = params::number(item, DISPLACEMENT).unwrap_or(0.0) / 1000.0;
    rpm(m, item.id as u32) * litres
}

/// A vazão que o medidor com motor mostra: sem sinal, se o sentido não conta.
fn shown_flow(item: &SchematicItem, m: &MotorFluidos) -> f64 {
    let flow = by_turns(item, m);
    match params::choice(item, p::DIRECTION) == Some(p::SIGNED) {
        true => flow,
        false => flow.abs(),
    }
}

/// A tensão que corresponde a essa vazão, sem passar dos dois pontos da escala (V).
pub fn flow_meter_volts(item: &SchematicItem, sim: &SimState) -> f64 {
    let of = |key| params::number(item, key).unwrap_or(0.0);
    let [from, to] = [p::LOWEST_FLOW, p::HIGHEST_FLOW].map(of);
    let [low, high] = [p::LOWEST_VOLTS, p::HIGHEST_VOLTS].map(of);
    let span = to - from;
    let flow = shown_flow(item, &sim.fluids);
    let part = match span == 0.0 {
        true => f64::from(u8::from(flow >= to)),
        false => ((flow - from) / span).clamp(0.0, 1.0),
    };
    low + (high - low) * part
}

/// O que a peça mostra na folha; `false` se não for uma destas.
pub(super) fn show(
    item: &SchematicItem,
    class: &str,
    ports: &dyn Fn() -> HashMap<String, u32>,
    m: &MotorFluidos,
    s: &mut ItemSimState,
) -> bool {
    let node = |way: &str| ports().get(way).copied().unwrap_or(0);
    let at = |way: &str| m.oleo_kpa(node(way));
    match class {
        v::DIFERENCIAL => {
            let reads = at("1") - at("2");
            s.active = reads.round() != 0.0;
            s.timer_elapsed_ms = estado_do_manometro(reads);
        }
        // A pressão assenta a uma fração de kPa do valor da fonte.
        v::INDICADOR => s.active = at("1") >= kpa(item, SWITCH_PRESSURE) - 0.05,
        v::DE_VAZAO => {
            let id = item.id as u32;
            let flow = m.caudal_lpm(id, node("1")).abs();
            let total = params::choice(item, SHOWS) == Some(TOTAL);
            let reads = match total {
                true => m.totais.get(&id).copied().unwrap_or(0.0),
                false => flow,
            };
            s.active = flow >= FLOWS_LPM;
            s.timer_elapsed_ms = leitura_de_vazao(reads, total);
        }
        v::DE_VAZAO_COM_MOTOR => {
            let flow = by_turns(item, m);
            s.active = flow.abs() >= FLOWS_LPM;
            s.motor_dir = if s.active { flow.signum() as i8 } else { 0 };
            let shown = if s.active { shown_flow(item, m) } else { 0.0 };
            s.timer_elapsed_ms = v::leitura_do_motor(shown, flow < 0.0);
        }
        _ => return false,
    }
    true
}

/// O que se lê ao passar o rato pelo medidor com motor: a rotação e a tensão.
pub(super) fn reading(item: &SchematicItem, sim: &SimState) -> Option<String> {
    if fluidsim_class_of(item)? != v::DE_VAZAO_COM_MOTOR {
        return None;
    }
    let turns = rpm(&sim.fluids, item.id as u32).abs();
    let volts = flow_meter_volts(item, sim);
    Some(format!("{turns:.0} rpm · {volts:.1} V"))
}
