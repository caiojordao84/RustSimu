//! Em quantas partes se faz um passo da simulação.
//!
//! Entre medir um cilindro e mexer a válvula dele passa um passo. Quando o que se mede volta a uma
//! válvula proporcional, esse atraso faz parte da malha: com passos curtos, o cilindro responde da
//! mesma maneira com a simulação devagar ou depressa.

use super::sensors;
use crate::model::{SchematicItem, SimState};
use crate::symbols::pneu::classe::fluidsim_class_of;
use crate::symbols::pneu::proporcionais as valves;

/// O passo mais comprido de uma malha (ms).
const LONGEST: u64 = 5;

/// Se há por onde fechar uma malha: um sensor com saída contínua, e uma peça de ar ou de óleo que
/// obedece a um sinal.
pub(super) fn is_loop<'a>(items: impl Iterator<Item = &'a SchematicItem> + Clone) -> bool {
    let obeys = |item: &SchematicItem| {
        fluidsim_class_of(item).is_some_and(|class| valves::e_comandada(&class))
    };
    items.clone().any(sensors::is_continuous) && items.clone().any(obeys)
}

/// As partes de um passo de `ms`, a somar o mesmo. A primeira de uma malha não tem duração: os
/// sensores leem onde tudo está, antes de alguma coisa se mexer.
pub(super) fn of(is_loop: bool, sim: &SimState, ms: u64) -> Vec<u64> {
    if ms == 0 || !is_loop {
        return vec![ms];
    }
    let count = ms.div_ceil(LONGEST);
    let still = (sim.sim_tick_count == 0).then_some(0);
    let parts = (1..=count).map(|k| ms * k / count - ms * (k - 1) / count);
    still.into_iter().chain(parts).collect()
}

#[cfg(test)]
mod tests;
