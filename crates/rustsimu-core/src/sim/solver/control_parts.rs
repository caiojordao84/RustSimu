//! O que cada peça de controlo mostra na folha: a marca na régua e a tensão na saída.

use super::grid::controls::{shown, Shown};
use crate::model::{SchematicItem, SimState};
use crate::symbols::control::{element, is_one, pack, Element, COMPARATOR, DIAGRAM};
use crate::symbols::params::control::OUTPUT;
use crate::symbols::params::number;

/// Até onde vai a régua de uma placa ou de um bloco de um diagrama (V).
const FULL: f64 = 10.0;

/// Entre que tensões vai a régua. Num bloco em circuito, até onde a alimentação deixa.
fn range(item: &SchematicItem, shown: Shown) -> (f64, f64) {
    if !DIAGRAM.contains(&item.tipo) {
        let most = if element(item.tipo).is_some() && item.tipo < DIAGRAM.start {
            shown.reach
        } else {
            FULL
        };
        return (-most, most);
    }
    let written = OUTPUT.map(|key| number(item, key));
    match (element(item.tipo), written) {
        (Some(Element::Hysteresis), [Some(low), Some(high)]) if low != high => (low, high),
        _ => (-FULL, FULL),
    }
}

pub(super) fn show(items: &[SchematicItem], sim: &mut SimState) {
    for item in items.iter().filter(|item| is_one(item.tipo)) {
        let look = if item.tipo == COMPARATOR {
            pack(if sim.get(item.id).active { 1.0 } else { -1.0 })
        } else {
            let shown = shown(sim, item.id);
            sim.get_mut(item.id).active = shown.reach > 0.0;
            let (low, high) = range(item, shown);
            match shown.reach > 0.0 {
                true => pack((shown.out - low) / (high - low) * 2.0 - 1.0),
                false => 0,
            }
        };
        sim.get_mut(item.id).timer_elapsed_ms = look;
    }
}
