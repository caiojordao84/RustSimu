//! O que se lê num sensor de medida: o valor na parte que mede, e o que a parte elétrica põe nas
//! saídas ou o que lhe falta para trabalhar.

use super::with_prefix;
use crate::model::sensors::{Sensor, Trouble};
use crate::model::{SchematicItem, SimState};
use crate::symbols::pneu::classe::fluidsim_class_of;
use crate::symbols::pneu::sensores as v;
use crate::text::i18n::AppLanguage;

fn is_unit(item: &SchematicItem) -> bool {
    (1124..=1134).contains(&item.tipo)
}

/// Porque é que uma parte elétrica não tem leitura.
pub fn trouble(lang: AppLanguage, item: &SchematicItem, sim: &SimState) -> Option<String> {
    let sensor = is_unit(item).then(|| sim.sensors.get(&item.id))??;
    Some(match sensor.trouble.as_ref()? {
        Trouble::Missing(_) => lang.tr("Nenhuma peça que mede tem esta TAG").to_string(),
        Trouble::Ambiguous(n) => lang.format("{} peças que medem têm esta TAG", &[n]),
        Trouble::Unlike(_) => lang.tr("A peça com esta TAG mede outra coisa").to_string(),
    })
}

/// As saídas contínuas de uma parte elétrica alimentada.
pub fn outputs(item: &SchematicItem, sim: &SimState) -> Option<String> {
    let sensor = is_unit(item).then(|| sim.sensors.get(&item.id))??;
    let volts = sensor.volts.map(|volts| with_prefix(volts, "V"));
    let amps = sensor.amps.map(|amps| with_prefix(amps, "A"));
    let all: Vec<String> = volts.into_iter().chain(amps).collect();
    (sensor.powered && !all.is_empty()).then(|| all.join(" · "))
}

/// O valor medido, na unidade da ficha.
fn measured(class: &str, sensor: &Sensor) -> String {
    let unit = if v::e_de_vazao(class) { "l/min" } else { "bar" };
    let one = |value: f64| format!("{} {unit}", (value * 100.0).round() / 100.0);
    match class == v::DUAS_SAIDAS {
        true => format!("{} · {}", one(sensor.reads[0]), one(sensor.reads[1])),
        false => one(sensor.reads[0]),
    }
}

/// Se cada saída de comutação está ligada, com o nome que o borne tem na peça.
fn switches(lang: AppLanguage, item: &SchematicItem, sensor: &Sensor) -> Vec<String> {
    let names = crate::symbols::symbol_of(item).map(|symbol| symbol.world_pins(item));
    let name = |pin: usize| Some(names.as_ref()?.get(pin)?.1.trim().to_string());
    let pins = crate::sim::solver::switched_pins(item.tipo);
    let one = |(&pin, on): (&usize, bool)| {
        let state = lang.tr(if on { "ligado" } else { "desligado" });
        format!("{}: {state}", name(pin).unwrap_or_default())
    };
    pins.iter().zip(sensor.on).map(one).collect()
}

/// O que se lê ao passar o rato, ou no painel da simulação.
pub fn reading(lang: AppLanguage, item: &SchematicItem, sim: &SimState) -> Option<String> {
    let sensor = sim.sensors.get(&item.id)?;
    if !is_unit(item) {
        let class = fluidsim_class_of(item).filter(|class| v::e_sensor(class))?;
        return Some(measured(&class, sensor));
    }
    if let Some(trouble) = trouble(lang, item, sim) {
        return Some(trouble);
    }
    if !sensor.powered {
        return Some(lang.tr("sem alimentação").to_string());
    }
    let mut all: Vec<String> = outputs(item, sim).into_iter().collect();
    all.extend(switches(lang, item, sensor));
    Some(all.join(" · "))
}
