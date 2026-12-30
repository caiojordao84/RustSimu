//! O que se lê num motor de contínua ou universal e na bancada: a velocidade, o binário no veio, o
//! rendimento, e o que está mal.

use super::with_prefix;
use crate::model::network::BranchReading;
use crate::model::{SchematicItem, SimState};
use crate::sim::solver::machines::{is_motor, Motor, HEAT};
use crate::sim::solver::RPM;
use crate::symbols::TEST_BENCH;

/// Abaixo desta velocidade é zero (1/min).
const LEAST_RPM: f64 = 0.05;
/// O termóstato abre com este calor dos enrolamentos e volta a fechar com este, em partes do que
/// eles têm em regime nominal.
const HOT: f64 = 1.3;
const COOL: f64 = 1.1;

/// O último caminho de uma máquina é o veio.
fn shaft<'a>(item: &SchematicItem, sim: &'a SimState) -> Option<&'a BranchReading> {
    if !is_motor(item.tipo) && item.tipo != TEST_BENCH {
        return None;
    }
    sim.electric.branches.get(&item.id)?.last()
}

/// A velocidade do veio (1/min), negativa ao contrário.
pub fn speed_rpm(item: &SchematicItem, sim: &SimState) -> Option<f64> {
    let is_one = is_motor(item.tipo) || item.tipo == TEST_BENCH;
    is_one.then(|| shaft(item, sim).map_or(0.0, |r| r.volts.dc / RPM))
}

/// O binário que o motor entrega na ponta do veio, ou o que a bancada lá recebe (N·m).
pub fn shaft_torque(item: &SchematicItem, sim: &SimState) -> Option<f64> {
    let entering = shaft(item, sim)?.amps.dc;
    Some(if item.tipo == TEST_BENCH {
        entering
    } else {
        -entering
    })
}

/// O que um motor pede à rede: pelos dois enrolamentos, se forem separados (W).
pub fn absorbed_watts(item: &SchematicItem, sim: &SimState) -> Option<f64> {
    let paths = sim.electric.branches.get(&item.id)?;
    let (_, electric) = paths.split_last()?;
    Some(electric.iter().map(BranchReading::watts).sum())
}

/// A velocidade, como se escreve na folha.
pub fn speed_text(item: &SchematicItem, sim: &SimState) -> Option<String> {
    // Um motor sem tensão, parado, não diz nada.
    if item.tipo != TEST_BENCH {
        shaft(item, sim)?;
    }
    let rpm = speed_rpm(item, sim)?;
    let rpm = if rpm.abs() < LEAST_RPM { 0.0 } else { rpm };
    Some(format!("{rpm:.0} 1/min"))
}

/// A leitura do painel: o veio e, num motor, o que ele gasta e o rendimento.
pub(super) fn reading(item: &SchematicItem, sim: &SimState) -> Option<String> {
    let torque = shaft_torque(item, sim)?;
    let speed = speed_rpm(item, sim)? * RPM;
    let mut parts = vec![speed_text(item, sim)?, with_prefix(torque, "N·m")];
    let paths = sim.electric.branches.get(&item.id)?;
    let useful = torque * speed;
    if item.tipo == TEST_BENCH {
        parts.push(with_prefix(useful, "W"));
        return Some(parts.join(" · "));
    }
    let armature = paths.first()?;
    parts.push(with_prefix(armature.shown_volts(), "V"));
    parts.push(with_prefix(armature.shown_amps(), "A"));
    let absorbed = absorbed_watts(item, sim)?;
    parts.push(with_prefix(absorbed, "W"));
    if useful > 0.0 && absorbed > useful {
        parts.push(format!("η {:.1} %", 100.0 * useful / absorbed));
    }
    Some(parts.join(" · "))
}

/// O que está mal num motor.
pub(super) fn warning(item: &SchematicItem, sim: &SimState) -> Option<&'static str> {
    let motor = Motor::of(item, sim)?;
    if motor.is_impossible() {
        return Some("placa impossível: corrente baixa demais para a potência");
    }
    if sim.get(item.id).fault {
        return Some("termostato aberto");
    }
    let paths = sim.electric.branches.get(&item.id)?;
    let [armature, field, _] = &paths[..] else {
        return None;
    };
    let fed = armature.shown_amps().abs() > 1e-3;
    (fed && !motor.has_field(field.shown_amps())).then_some("campo sem corrente")
}

/// Se os enrolamentos aqueceram de mais. Uma vez aberto, o termóstato espera que arrefeçam.
pub fn is_thermostat_hot(item: &SchematicItem, sim: &SimState) -> bool {
    let heat = sim.electric.stored.get(&(item.id, HEAT));
    let most = if sim.get(item.id).fault { COOL } else { HOT };
    heat.is_some_and(|&heat| heat > most)
}
