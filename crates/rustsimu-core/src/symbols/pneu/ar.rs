//! Peças de ar com dados técnicos ou desenho próprios: reguladora de caudal e válvulas 5/3.

use fluidos::motor::Centro53;

use crate::symbols::canonical::CanonicalKind;
use crate::symbols::dictionary::{CanonicalConcept, SimulationDomain};

/// Estrangulamento com retenção: regula de 1 para 2 e é livre de 2 para 1.
pub const REGULADORA: &str = "PVS4";
pub const VALVULA_53_FECHADO: &str = "PVWE5";
pub const VALVULA_53_ESCAPE: &str = "PVWE5E";
pub const VALVULA_53_PRESSAO: &str = "PVWE5P";
/// As três válvulas 5/3, pela ordem da biblioteca.
pub const VALVULAS_53: &[&str] = &[VALVULA_53_FECHADO, VALVULA_53_ESCAPE, VALVULA_53_PRESSAO];

/// Abertura com que a reguladora é inserida.
pub const ABERTURA_INICIAL: &str = "50 %";

/// Posição central de uma válvula 5/3; `None` para as outras classes.
pub fn centro_53(classe: &str) -> Option<Centro53> {
    match classe {
        VALVULA_53_FECHADO => Some(Centro53::Fechado),
        VALVULA_53_ESCAPE => Some(Centro53::Escape),
        VALVULA_53_PRESSAO => Some(Centro53::Pressao),
        _ => None,
    }
}

pub(crate) fn conceitos() -> impl Iterator<Item = CanonicalConcept> {
    [
        (
            VALVULA_53_ESCAPE,
            "pneu.valve.5_3.solenoid.exhaust",
            "Válvula 5/3 solenoide, centro em escape",
            "5/3 solenoid valve, exhaust centre",
        ),
        (
            VALVULA_53_PRESSAO,
            "pneu.valve.5_3.solenoid.pressure",
            "Válvula 5/3 solenoide, centro sob pressão",
            "5/3 solenoid valve, pressure centre",
        ),
    ]
    .into_iter()
    .map(|(classe, id, pt, en)| CanonicalConcept {
        concept_id: id.into(),
        domain: SimulationDomain::Electropneumatic,
        kind: CanonicalKind::DirectionalValve,
        contact_form: None,
        coil_behavior: None,
        poles: 5,
        default_symbol_id: None,
        variant_symbol_ids: Vec::new(),
        default_tag_prefix: "-V".into(),
        canonical_pins: ["1", "2", "3", "4", "5"].map(String::from).to_vec(),
        name_pt: pt.into(),
        name_en: en.into(),
        cade_tipo: None,
        qet_primary_path: None,
        qet_aliases: Vec::new(),
        fluidsim_class: Some(classe.into()),
        simular: true,
    })
}

/// Percentagem escrita no campo "Valor" da reguladora. Vazio ou ilegível vale a inicial.
pub fn abertura(valor: &str) -> u8 {
    let numero = |v: &str| -> Option<f64> {
        let v = v.trim().trim_end_matches('%').trim().replace(',', ".");
        v.parse().ok()
    };
    let pct = numero(valor)
        .or_else(|| numero(ABERTURA_INICIAL))
        .unwrap_or(100.0);
    pct.round().clamp(1.0, 100.0) as u8
}

#[cfg(test)]
mod tests;
