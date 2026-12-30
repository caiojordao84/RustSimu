//! Os medidores de ar: o manómetro diferencial, o indicador de pressão e os medidores de vazão.
//!
//! O manómetro simples (`152841`) está em `svg_editaveis`, com os de óleo. O que cada um lê fica no
//! estado da peça e escreve-se por cima do desenho, em [`centro_da_leitura`].

use super::estados::{conceito, desenhos, Peca};
use crate::symbols::canonical::CanonicalKind;
use crate::symbols::dictionary::{CanonicalConcept, SimulationDomain};
use crate::symbols::pneu::symbols::TerminalSimbolo;

pub const DIFERENCIAL: &str = "PMAND";
pub const INDICADOR: &str = "PIND";
pub const DE_VAZAO: &str = "PVAZ";
pub const DE_VAZAO_COM_VISOR: &str = "PVAZD";
/// O manómetro de uma só tomada.
pub const MANOMETRO: &str = "152841";

/// As peças desta família, pela ordem da biblioteca.
pub const CLASSES: &[&str] = &[
    MANOMETRO,
    DIFERENCIAL,
    INDICADOR,
    DE_VAZAO,
    DE_VAZAO_COM_VISOR,
];

const PECAS: &[Peca] = &[
    (
        DIFERENCIAL,
        "pneu.gauge.differential",
        &["1", "2"],
        ["Manômetro diferencial", "Differential pressure gauge"],
    ),
    (
        INDICADOR,
        "pneu.pressure_indicator",
        &["1"],
        ["Indicador de pressão", "Pressure indicator"],
    ),
    (
        DE_VAZAO,
        "pneu.flow_meter",
        &["1", "2"],
        ["Medidor de vazão", "Flow meter"],
    ),
    (
        DE_VAZAO_COM_VISOR,
        "pneu.flow_meter.display",
        &["1", "2"],
        ["Medidor de vazão com visor", "Flow meter with display"],
    ),
];

pub(crate) fn conceitos() -> impl Iterator<Item = CanonicalConcept> {
    PECAS.iter().map(|peca| {
        conceito(
            peca,
            SimulationDomain::Pneumatic,
            CanonicalKind::Passive,
            "-P",
        )
    })
}

pub fn e_de_vazao(classe: &str) -> bool {
    matches!(classe, DE_VAZAO | DE_VAZAO_COM_VISOR)
}

/// A segunda tomada de um manómetro diferencial pode ficar à atmosfera.
pub fn via_opcional(classe: &str, via: &str) -> bool {
    classe == DIFERENCIAL && via == "2"
}

/// Os desenhos de cada estado: o repouso, a leitura e, nos de vazão, o total.
fn estados(classe: &str) -> Option<&'static [&'static str]> {
    Some(match classe {
        DIFERENCIAL => desenhos!(
            "sensores-medicao": "differential_pressure_gauge_rest", "differential_pressure_gauge_act"
        ),
        INDICADOR => {
            desenhos!("sensores-medicao": "pressure_indicator_rest", "pressure_indicator_act")
        }
        DE_VAZAO => {
            desenhos!("sensores-medicao": "flow_meter_rest", "flow_meter_act", "flow_meter_total")
        }
        DE_VAZAO_COM_VISOR => desenhos!(
            "sensores-medicao":
            "flow_meter_display_rest",
            "flow_meter_display_act",
            "flow_meter_display_total",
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

/// A leitura de um medidor de vazão, em l/min ou no total em litros, num só número.
pub fn leitura_de_vazao(valor: f64, total: bool) -> u64 {
    // Aos décimos, com o que se lê no algarismo de baixo.
    ((valor * 10.0).round() as i64 * 2 + i64::from(total)).cast_unsigned()
}

/// O inverso de [`leitura_de_vazao`].
pub(super) fn valor_da_leitura(n: u64) -> (f64, bool) {
    let n = n.cast_signed();
    (n.div_euclid(2) as f64 / 10.0, n.rem_euclid(2) == 1)
}

/// O que o medidor de vazão mostra, sem a unidade, que está no desenho.
pub fn texto_da_vazao(n: u64) -> String {
    let (valor, total) = valor_da_leitura(n);
    match total || valor.abs() < 10.0 {
        true => format!("{valor:.1}"),
        false => format!("{valor:.0}"),
    }
}

/// O que se lê com a unidade: o valor, e se é o total em litros.
pub fn vazao_lida(n: u64) -> (String, bool) {
    (texto_da_vazao(n), valor_da_leitura(n).1)
}

/// A chave do desenho de um medidor de vazão a mostrar isto, e como o fazer.
pub fn estado(classe: &str, n: u64) -> Option<(String, impl FnOnce() -> String)> {
    let estados = estados(classe).filter(|_| e_de_vazao(classe))?;
    let qual = 1 + usize::from(valor_da_leitura(n).1);
    Some((format!("{classe}_e{qual}"), move || {
        estados[qual].to_owned()
    }))
}

/// Onde se escreve a leitura, em unidades da folha a partir da primeira via.
pub fn centro_da_leitura(classe: &str) -> Option<(f32, f32)> {
    Some(match classe {
        DIFERENCIAL => (6.0, 0.0),
        DE_VAZAO => (6.0, -5.0),
        DE_VAZAO_COM_VISOR => (6.0, -6.0),
        _ => return None,
    })
}

/// A altura das letras da leitura, para caber entre os triângulos ou por cima da unidade.
pub fn letra_da_leitura(classe: &str) -> Option<f32> {
    match classe {
        DIFERENCIAL => Some(1.5),
        DE_VAZAO | DE_VAZAO_COM_VISOR => Some(1.3),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
