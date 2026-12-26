//! Catálogo FluidSIM `ep.kb` (72 classes) → conceitos do RustSimu.
//! A mesma lista, para o leitor de `.ct`, está em `crates/ct-parser/src/dicionario/`.

mod ar;
mod eletricas;
mod principais;

use crate::symbols::canonical::CanonicalKind;
use crate::symbols::dictionary::{CanonicalConcept, SimulationDomain};

pub fn fluidsim_concepts() -> Vec<CanonicalConcept> {
    [
        principais::conceitos(),
        ar::conceitos(),
        eletricas::conceitos(),
    ]
    .concat()
}

#[allow(clippy::too_many_arguments)]
fn fs(
    concept_id: &'static str,
    domain: SimulationDomain,
    kind: CanonicalKind,
    poles: u8,
    tag: &'static str,
    pins: &'static [&'static str],
    name_pt: &'static str,
    name_en: &'static str,
    fluidsim_class: &'static str,
    simular: bool,
) -> CanonicalConcept {
    CanonicalConcept {
        concept_id: concept_id.to_string(),
        domain,
        kind,
        contact_form: None,
        coil_behavior: None,
        poles,
        default_symbol_id: None,
        variant_symbol_ids: Vec::new(),
        default_tag_prefix: tag.to_string(),
        canonical_pins: pins.iter().map(|p| (*p).to_string()).collect(),
        name_pt: name_pt.to_string(),
        name_en: name_en.to_string(),
        cade_tipo: None,
        qet_primary_path: None,
        qet_aliases: Vec::new(),
        fluidsim_class: Some(fluidsim_class.to_string()),
        simular,
    }
}

#[cfg(test)]
mod tests;
