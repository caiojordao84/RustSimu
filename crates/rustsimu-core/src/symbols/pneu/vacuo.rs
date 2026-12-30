//! O vácuo: os geradores, a ventosa e a válvula economizadora, com o desenho de cada estado.
//!
//! A ventosa com o gerador e a eletroválvula embutidos (`10507`) está em `atuadores`.

use super::estados::{conceito, desenhos, Peca};
use crate::symbols::canonical::CanonicalKind;
use crate::symbols::dictionary::{CanonicalConcept, SimulationDomain};
use crate::symbols::params::{self, vacuum};
use crate::symbols::pneu::symbols::TerminalSimbolo;

pub const GERADOR: &str = "PAV1";
pub const GERADOR_DE_ALTA_VAZAO: &str = "PAVL";
pub const GERADOR_COM_SOPRO: &str = "PAVS";
pub const VENTOSA: &str = "PAV1S";
pub const ECONOMIZADORA: &str = "PVEF";

const PECAS: &[Peca] = &[
    (
        GERADOR_DE_ALTA_VAZAO,
        "pneu.vacuum.generator.high_flow",
        &["1", "2", "3"],
        [
            "Gerador de vácuo, alta vazão",
            "Vacuum generator, high suction rate",
        ],
    ),
    (
        GERADOR_COM_SOPRO,
        "pneu.vacuum.generator.blow_off",
        &["1", "2", "3"],
        [
            "Gerador de vácuo com sopro",
            "Vacuum generator with blow-off",
        ],
    ),
    (
        ECONOMIZADORA,
        "pneu.vacuum.efficiency_valve",
        &["1", "2"],
        ["Válvula economizadora de vácuo", "Vacuum efficiency valve"],
    ),
];

/// As peças desta família, pela ordem da biblioteca.
pub const CLASSES: &[&str] = &[
    GERADOR,
    GERADOR_DE_ALTA_VAZAO,
    GERADOR_COM_SOPRO,
    VENTOSA,
    ECONOMIZADORA,
];

pub(crate) fn conceitos() -> impl Iterator<Item = CanonicalConcept> {
    PECAS.iter().map(|peca| {
        let (kind, tag) = match peca.0 {
            ECONOMIZADORA => (CanonicalKind::PressureLogicValve, "-V"),
            _ => (CanonicalKind::PneumaticSource, "-Z"),
        };
        conceito(peca, SimulationDomain::Pneumatic, kind, tag)
    })
}

pub fn e_gerador(classe: &str) -> bool {
    matches!(classe, GERADOR | GERADOR_DE_ALTA_VAZAO | GERADOR_COM_SOPRO)
}

/// Um escape pode ficar sem tubo.
pub fn via_opcional(classe: &str, via: &str) -> bool {
    e_gerador(classe) && via == "3"
}

/// Os desenhos de cada estado, do repouso ao último.
fn estados(classe: &str) -> Option<&'static [&'static str]> {
    Some(match classe {
        GERADOR | GERADOR_DE_ALTA_VAZAO => {
            desenhos!("vacuo-blocos-ar": "vacuum_generator_rest", "vacuum_generator_act")
        }
        GERADOR_COM_SOPRO => desenhos!(
            "vacuo-blocos-ar":
            "vacuum_generator_blow_off_rest",
            "vacuum_generator_blow_off_act",
            "vacuum_generator_blow_off_blow",
        ),
        VENTOSA => desenhos!(
            "vacuo-blocos-ar":
            "vacuum_suction_cup_simple_rest",
            "vacuum_suction_cup_simple_touch",
            "vacuum_suction_cup_simple_act",
        ),
        ECONOMIZADORA => desenhos!(
            "vacuo-blocos-ar": "vacuum_efficiency_valve_rest", "vacuum_efficiency_valve_closed"
        ),
        _ => return None,
    })
}

/// O desenho com a peça a `pos` do último estado (de 0 a 1), e as vias dela.
pub fn svg(classe: &str, pos: f64) -> Option<(String, Vec<TerminalSimbolo>)> {
    let estados = estados(classe)?;
    let svg = estados[(pos * (estados.len() - 1) as f64).round() as usize].to_owned();
    let bornes = super::svg_editaveis::bornes(&svg, &[]);
    Some((svg, bornes))
}

/// A chave do desenho do estado `n` e como o fazer.
pub fn estado(classe: &str, n: u64) -> Option<(String, impl FnOnce() -> String)> {
    let estados = estados(classe)?;
    let n = n.min(estados.len() as u64 - 1);
    let desenho = move || estados[n as usize].to_owned();
    Some((format!("{classe}_e{n}"), desenho))
}

/// O estado com que a peça se desenha com a simulação parada, se não for o de repouso: a ventosa
/// encostada à peça.
pub fn estado_parado(item: &crate::model::SchematicItem, classe: &str) -> Option<u64> {
    (classe == VENTOSA && !params::is_on(item, vacuum::AWAY)).then_some(1)
}

#[cfg(test)]
mod tests;
