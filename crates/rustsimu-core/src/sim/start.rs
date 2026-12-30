//! O estado com que cada peça começa a simulação, pelos ajustes dela.

use super::rules::set_manual_by_tag_state;
use crate::model::{SchematicItem, SimState};
use crate::symbols::params::{commands::START_ON, is_on};
use crate::symbols::pneu::atuadores::inicio_pm;

/// Antes do primeiro passo: os comandos que começam atuados, com os contactos da mesma TAG, e a
/// posição dos atuadores com eletroválvula.
pub(super) fn set_start(items: &[SchematicItem], sim: &mut SimState) {
    for item in items.iter().filter(|i| matches!(i.tipo, 10500..=10509)) {
        // Os fins de curso já contam no primeiro passo.
        sim.get_mut(item.id).actuator_pos_permille = i32::from(inicio_pm(item));
    }
    for item in items.iter().filter(|i| i.tipo == 3030) {
        sim.get_mut(item.id).manual_latched = is_on(item, "connected");
    }
    for item in items.iter().filter(|i| !i.params.is_empty()) {
        if !is_on(item, START_ON) {
            continue;
        }
        sim.get_mut(item.id).manual_latched = true;
        if !item.tag.trim().is_empty() {
            set_manual_by_tag_state(items, sim, &item.tag, true);
        }
    }
}
