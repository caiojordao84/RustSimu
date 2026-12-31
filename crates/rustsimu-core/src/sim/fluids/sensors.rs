//! Os sensores de medida da folha: o que leem do ar e do óleo, e o que isso é nas saídas deles.

use crate::base::tables::HashMap;

use fluidos::motor::MotorFluidos;

use super::cylinders::cylinder_states;
use super::treatment::kpa;
use crate::model::sensors::{Measured, Sensor};
use crate::model::{SchematicItem, SimState};
use crate::symbols::params::lamps::LEAST_VOLTS;
use crate::symbols::params::oil_meters::{
    DIRECTION, HIGHEST_FLOW, HIGHEST_VOLTS, LOWEST_FLOW, LOWEST_VOLTS, SIGNED,
};
use crate::symbols::params::{self, sensors as p};
use crate::symbols::pneu::classe::fluidsim_class_of;
use crate::symbols::pneu::sensores as v;
use crate::symbols::sensors::Shown;

/// A pressão assenta a uma fração de kPa do valor da fonte.
const SETTLED_KPA: f64 = 0.05;
/// A alimentação a que se escreve a corrente de repouso (V).
const RATED_VOLTS: f64 = 24.0;

/// Os limites de uma saída de comutação, na mesma grandeza que a medida.
#[derive(Debug, Clone, Copy)]
pub(in crate::sim) struct Limits {
    pub first: f64,
    pub second: f64,
    pub hysteresis: f64,
    pub window: bool,
    /// O que a conta pode deixar a menos sem que a medida tenha mudado.
    pub slack: f64,
}

impl Limits {
    /// Os da saída `k`, com os números lidos por `read`.
    pub fn of(item: &SchematicItem, k: usize, slack: f64, read: impl Fn(&str) -> f64) -> Self {
        Self {
            first: read(p::FIRST[k]),
            second: read(p::SECOND[k]),
            hysteresis: read(p::HYSTERESIS[k]),
            window: params::choice(item, p::SWITCHING[k]) == Some(p::WINDOW),
            slack,
        }
    }

    /// Se a medida cumpre a condição, tendo-a cumprido antes ou não. Por um limite, desliga abaixo
    /// dele menos a histerese; entre dois, sai de fora deles mais a histerese.
    pub fn met(&self, value: f64, before: bool) -> bool {
        let margin = self.slack + if before { self.hysteresis } else { 0.0 };
        if !self.window {
            return value >= self.first - margin;
        }
        let (low, high) = (self.first.min(self.second), self.first.max(self.second));
        (low - margin..=high + margin).contains(&value)
    }
}

/// Se a saída está ligada: uma normalmente fechada liga quando a condição não se cumpre.
pub(in crate::sim) fn is_on(item: &SchematicItem, k: usize, met: bool) -> bool {
    met != (params::choice(item, p::OUTPUT[k]) == Some(p::CLOSED))
}

/// Onde `value` fica entre os dois pontos da escala, sem passar deles.
fn part(value: f64, [from, to]: [f64; 2]) -> f64 {
    match to == from {
        true => f64::from(u8::from(value >= to)),
        false => ((value - from) / (to - from)).clamp(0.0, 1.0),
    }
}

/// O valor nessa parte do caminho entre dois ajustes.
pub(in crate::sim) fn along(item: &SchematicItem, keys: [&str; 2], level: f64) -> Option<f64> {
    let [low, high] = keys.map(|key| params::number(item, key));
    Some(low? + (high? - low?) * level)
}

/// A alimentação que a peça com estes ajustes pede: a tensão mínima e a resistência em repouso.
pub(in crate::sim) fn supply(item: &SchematicItem) -> (f64, f64) {
    let read = |key| params::number(item, key);
    let ohms = read(p::SUPPLY_OHMS)
        .or_else(|| Some(RATED_VOLTS / (read(p::REST_MILLIAMPS)? / 1000.0)))
        .unwrap_or(f64::INFINITY);
    (read(LEAST_VOLTS).unwrap_or(0.0), ohms)
}

/// O que um sensor lê agora. `before` é o que ele tinha: a histerese precisa de o saber.
pub(super) fn measure(
    item: &SchematicItem,
    class: &str,
    ports: &dyn Fn() -> HashMap<String, u32>,
    m: &MotorFluidos,
    before: Option<&Sensor>,
) -> Option<Sensor> {
    if !v::e_sensor(class) {
        return None;
    }
    let (least_supply, supply_ohms) = supply(item);
    let mut out = Sensor {
        least_supply,
        supply_ohms,
        ..Sensor::default()
    };
    let was = before.map_or([false; 2], |s| s.met);
    let ports = ports();
    let node = |way: &str| ports.get(way).copied().unwrap_or(0);
    let read = |key: &str| params::number(item, key).unwrap_or(0.0);
    let mut switch = |k: usize, limits: Limits, value: f64| {
        out.met[k] = limits.met(value, was[k]);
        out.on[k] = is_on(item, k, out.met[k]);
    };
    let scale;
    let value;
    if v::e_de_vazao(class) {
        let id = item.id as u32;
        let flow = m.caudal_lpm(id, node("1"));
        // Um sensor com ajuste do sentido e sem o contar mostra a vazão sem sinal.
        let signed = params::choice(item, DIRECTION).is_none_or(|way| way == SIGNED);
        value = if signed { flow } else { flow.abs() };
        scale = [LOWEST_FLOW, HIGHEST_FLOW].map(read);
        if class == v::VAZAO_E_VOLUME {
            let total = m.totais.get(&id).copied().unwrap_or(0.0);
            for k in 0..2 {
                let mut limits = Limits::of(item, k, 0.0, read);
                let by_volume = params::is_on(item, p::BY_VOLUME[k]);
                if by_volume {
                    limits.first = read(p::FIRST_VOLUME[k]);
                    limits.second = read(p::SECOND_VOLUME[k]);
                    limits.hysteresis = read(p::VOLUME_HYSTERESIS[k]);
                }
                switch(k, limits, if by_volume { total } else { value });
            }
        }
        out.reads = [value, 0.0];
    } else {
        let at = |way: &str| match v::e_de_oleo(class) {
            true => m.oleo_kpa(node(way)),
            false => m.manometrica_kpa(node(way)),
        };
        value = at("1");
        let both = [
            value,
            if class == v::DUAS_SAIDAS {
                at("2")
            } else {
                value
            },
        ];
        for (k, read) in both.into_iter().enumerate() {
            if params::number(item, p::FIRST[k]).is_some() {
                let limits = Limits::of(item, k, SETTLED_KPA, |key| kpa(item, key));
                switch(k, limits, read);
            }
        }
        scale = [p::LOWEST_PRESSURE, p::HIGHEST_PRESSURE].map(|key| kpa(item, key));
        out.reads = both.map(|kpa| kpa / 100.0);
    }
    if params::number(item, LOWEST_VOLTS).is_some() {
        out.level = part(value, scale);
        out.volts = along(item, [LOWEST_VOLTS, HIGHEST_VOLTS], out.level);
    }
    Some(out)
}

/// O que a peça que mede mostra na folha.
pub(super) fn shown(sensor: &Sensor) -> u64 {
    let (level, on, reads) = (sensor.level, sensor.on, sensor.reads);
    Shown { level, on, reads }.pack()
}

/// As peças da folha que medem para uma parte elétrica: os sensores e os cilindros. A posição de um
/// cilindro é a parte do curso, e sai pela escala da parte elétrica.
pub fn measured(items: &[SchematicItem], sim: &SimState, scope: &str) -> Vec<Measured> {
    let one = |item: &SchematicItem| {
        let class = fluidsim_class_of(item).filter(|class| v::e_sensor(class));
        let sensor = match &class {
            Some(_) => sim.sensors.get(&item.id).cloned().unwrap_or_default(),
            None => {
                let state = cylinder_states(std::slice::from_ref(item), sim);
                let coarse = state.first()?.pos_permille as f64 / 1000.0;
                let exact = sim.fluids.pistao(item.id as u32).map(|piston| {
                    f64::from(piston.pos_pm) / 1e3 + f64::from(piston.resto_ppm) / 1e6
                });
                Sensor {
                    level: exact.unwrap_or(coarse).clamp(0.0, 1.0),
                    ..Sensor::default()
                }
            }
        };
        Some(Measured {
            item: item.id,
            scope: scope.to_string(),
            tag: item.tag.trim().to_string(),
            class: class.unwrap_or_default(),
            sensor,
        })
    };
    items.iter().filter_map(one).collect()
}
