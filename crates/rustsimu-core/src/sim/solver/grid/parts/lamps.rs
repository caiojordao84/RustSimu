//! O sinaleiro, as lâmpadas e os zumbadores: a resistência, as avarias e quando trabalham.

use super::{nominal, Element, COIL_WATTS, LAMP_LIT, LAMP_WATTS, SHORT_OHMS};
use crate::model::SchematicItem;
use crate::sim::solver::grid::chips::Kind;
use crate::sim::solver::values::{Filament, Lit};
use crate::symbols::params::lamps as keys;
use crate::symbols::params::{choice, has_fault, number, written_volts};

/// As partes da potência nominal a partir das quais uma lâmpada tem cada um dos quatro brilhos. A
/// primeira é a do décimo da tensão.
const GLOWS: [f64; 4] = [LAMP_LIT * LAMP_LIT, 0.15, 0.5, 0.85];

/// Um filamento com a tensão e a potência dele.
struct Bulb {
    volts: f64,
    watts: f64,
}

/// Se a peça se calcula pela tensão e pela potência.
fn by_power(item: &SchematicItem) -> bool {
    matches!(item.tipo, 1122 | 1123) || choice(item, keys::BY) == Some(keys::BY_POWER)
}

fn by_ohms(item: &SchematicItem) -> bool {
    choice(item, keys::BY) == Some(keys::BY_OHMS)
}

/// Se a peça se vê acesa pela potência que gasta.
pub(in crate::sim::solver) fn glows(item: &SchematicItem) -> bool {
    matches!(item.tipo, 1122 | 1123 | 9008) && by_power(item)
}

/// Os bornes de cada filamento.
pub(in crate::sim::solver) fn filaments(tipo: i32) -> &'static [(usize, usize)] {
    match tipo {
        1123 => &[(0, 2), (1, 2)],
        1122 | 9008 | 9011 | 9013 => &[(0, 1)],
        _ => &[],
    }
}

fn rated_volts(item: &SchematicItem) -> Option<f64> {
    if has_fault(item, keys::WRONG_VOLTS) {
        return number(item, keys::FAULT_VOLTS);
    }
    if by_power(item) {
        return number(item, keys::VOLTS);
    }
    written_volts(item)
}

fn rated_watts(item: &SchematicItem, k: usize) -> Option<f64> {
    if has_fault(item, keys::WRONG_WATTS[k]) {
        return number(item, keys::FAULT_WATTS[k]);
    }
    match item.tipo {
        _ if by_power(item) => number(item, keys::WATTS[k]),
        9008 => Some(LAMP_WATTS),
        _ => Some(COIL_WATTS),
    }
}

fn bulb(item: &SchematicItem, k: usize) -> Option<Bulb> {
    Some(Bulb {
        volts: rated_volts(item)?,
        watts: rated_watts(item, k)?,
    })
}

fn contact(item: &SchematicItem) -> f64 {
    match has_fault(item, keys::POOR_CONTACT) {
        true => number(item, keys::CONTACT_OHMS).unwrap_or_default(),
        false => 0.0,
    }
}

fn warms(item: &SchematicItem) -> bool {
    by_power(item) && choice(item, keys::MODEL) == Some(keys::WARMS)
}

/// Um filamento partido ou em curto não dá luz, tenha a tensão que tiver.
fn is_dead(item: &SchematicItem, k: usize) -> bool {
    has_fault(item, keys::OPEN[k]) || has_fault(item, keys::SHORTED[k])
}

/// Se a fuga para a terra está ligada.
pub(in crate::sim::solver) fn leaks(item: &SchematicItem) -> bool {
    item.tipo == 1122 && has_fault(item, keys::LEAK)
}

/// Os ramos da peça. Vazio se ela não é uma destas. Um filamento que aquece é uma curva: [`kind`].
pub(super) fn elements(item: &SchematicItem) -> Option<Vec<((usize, usize), Element)>> {
    let poles = filaments(item.tipo);
    if poles.is_empty() {
        return None;
    }
    let mut all: Vec<((usize, usize), Element)> = (poles.iter().enumerate())
        .filter_map(|(k, &ends)| Some((ends, filament(item, k)?)))
        .collect();
    if leaks(item) {
        let ohms = number(item, keys::LEAK_OHMS)?;
        all.push(((0, 2), Element::Resistor(ohms)));
    }
    Some(all)
}

fn filament(item: &SchematicItem, k: usize) -> Option<Element> {
    if has_fault(item, keys::OPEN[k]) {
        return None;
    }
    let series = contact(item);
    if has_fault(item, keys::SHORTED[k]) {
        return Some(Element::Resistor(SHORT_OHMS + series));
    }
    if by_ohms(item) {
        return Some(Element::Resistor(number(item, keys::LOAD_OHMS)? + series));
    }
    if warms(item) {
        return None;
    }
    if by_power(item) {
        let Bulb { volts, watts } = bulb(item, k)?;
        return Some(Element::Resistor(volts.powi(2) / watts + series));
    }
    Some(Element::Load {
        rated: rated_volts(item),
        lamp: item.tipo == 9008,
        watts: rated_watts(item, k)?,
        series,
    })
}

/// Os filamentos que aquecem.
pub(in crate::sim::solver::grid) fn kind(item: &SchematicItem) -> Option<Kind> {
    if filaments(item.tipo).is_empty() || !warms(item) {
        return None;
    }
    let series = contact(item);
    let hot = |k: usize| {
        let Bulb { volts, watts } = bulb(item, k).filter(|_| !is_dead(item, k))?;
        let part = Filament {
            ohms: volts.powi(2) / watts,
            cold: number(item, keys::COLD[k])?,
            watts,
            lit: Lit::Nothing,
        };
        Some((part, series))
    };
    Some(match item.tipo {
        1123 => {
            let both = [hot(0), hot(1)];
            both.iter()
                .any(Option::is_some)
                .then_some(Kind::Lamps(both))?
        }
        _ => Kind::Lamp(hot(0)?.0, series),
    })
}

/// Se a tensão chega para a peça trabalhar.
pub(super) fn is_on(item: &SchematicItem, volts: f64, supply: f64) -> Option<bool> {
    if filaments(item.tipo).is_empty() {
        return None;
    }
    if is_dead(item, 0) {
        return Some(false);
    }
    if by_ohms(item) {
        let least = number(item, keys::LEAST_VOLTS)?;
        return Some(volts.abs() >= least * (1.0 - 1e-6));
    }
    if item.tipo != 9008 {
        return None;
    }
    // O mau contacto fica com parte da tensão.
    let full = nominal(rated_volts(item), true, supply);
    let ohms = full.powi(2) / rated_watts(item, 0)?;
    let on_it = volts.abs() * ohms / (ohms + contact(item));
    Some(on_it >= LAMP_LIT * full * (1.0 - 1e-6))
}

/// O brilho de um filamento, de 0 a 4, com a potência que o ramo dele gasta e a corrente.
pub(in crate::sim::solver) fn glow(item: &SchematicItem, k: usize, watts: f64, amps: f64) -> u8 {
    if is_dead(item, k) {
        return 0;
    }
    let own = watts - amps.powi(2) * contact(item);
    let Some(full) = rated_watts(item, k).filter(|_| !by_ohms(item)) else {
        return 0;
    };
    let least = |part: &&f64| own >= *part * full * (1.0 - 1e-6);
    GLOWS.iter().filter(least).count() as u8
}
