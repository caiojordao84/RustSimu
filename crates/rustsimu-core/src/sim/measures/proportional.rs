//! O que se lê no cartão de valores pedidos, no solenoide que mostra o curso e nos amplificadores.

use super::with_prefix;
use crate::model::{Drive, SchematicItem, SimState};
use crate::sim::solver::proportional::{card_place, stroke, FULL};
use crate::symbols::proportional::{is_one, CARD, VIEWER};
use crate::text::i18n::AppLanguage;

/// O que se lê ao passar o rato, no painel da simulação e ao lado da peça.
pub fn reading(lang: AppLanguage, item: &SchematicItem, sim: &SimState) -> Option<String> {
    if !is_one(item.tipo) {
        return None;
    }
    let percent = |part: f64| format!("{:.0}", part * 100.0);
    if item.tipo == VIEWER {
        let at = percent(stroke(item, sim));
        return Some(lang.format("Curso: {}%", &[&at]));
    }
    if !sim.get(item.id).active {
        return Some(lang.tr("sem alimentação").to_string());
    }
    if item.tipo == CARD {
        let (chosen, out) = card_place(sim, item.id)?;
        return Some(format!("W{} · {}", chosen + 1, with_prefix(out, "V")));
    }
    let asked = sim.drives.get(&item.tag.trim().to_uppercase())?;
    let part = match asked {
        Drive::Position { volts, reach } => (volts / FULL).clamp(-reach, *reach),
        Drive::Current(part) => *part,
        Drive::Pair([a, b]) => {
            return Some(format!("A {}% · B {}%", percent(*a), percent(*b)));
        }
    };
    Some(lang.format("Comando: {}%", &[&percent(part)]))
}
