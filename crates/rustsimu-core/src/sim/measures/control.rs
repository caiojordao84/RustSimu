//! O que se lê num bloco de controlo, no comparador e numa placa: a tensão na saída, ou porque é que
//! não a tem.

use super::with_prefix;
use crate::model::{SchematicItem, SimState};
use crate::sim::solver::control_part;
use crate::symbols::control::{is_one, COMPARATOR};
use crate::text::i18n::AppLanguage;

/// A saída faz parte de uma malha sem atraso nenhum, que não assentou.
pub fn trouble(lang: AppLanguage, item: &SchematicItem, sim: &SimState) -> Option<String> {
    let stuck = is_one(item.tipo) && item.tipo != COMPARATOR && control_part(sim, item.id).stuck;
    stuck.then(|| lang.tr("A malha não tem nenhum atraso").to_string())
}

/// O que se lê ao passar o rato, no painel da simulação e ao lado da peça.
pub fn reading(lang: AppLanguage, item: &SchematicItem, sim: &SimState) -> Option<String> {
    if !is_one(item.tipo) {
        return None;
    }
    if item.tipo == COMPARATOR {
        let on = sim.get(item.id).active;
        return Some(lang.tr(if on { "ligado" } else { "desligado" }).to_string());
    }
    if let Some(trouble) = trouble(lang, item, sim) {
        return Some(trouble);
    }
    let shown = control_part(sim, item.id);
    Some(match shown.reach > 0.0 {
        true => with_prefix(shown.out, "V"),
        false => lang.tr("sem alimentação").to_string(),
    })
}
