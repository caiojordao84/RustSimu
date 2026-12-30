//! Os medidores de óleo: o manómetro diferencial, o indicador de pressão e os medidores de vazão.
//!
//! O manómetro simples (`HMANO`) está em [`super::hidraulica`]. O que cada um lê fica no estado da
//! peça e escreve-se por cima do desenho, em [`centro_da_leitura`].

use super::estados::{conceito, desenhos, Peca};
use super::medidores::{leitura_de_vazao, texto_da_vazao, valor_da_leitura};
use crate::symbols::canonical::CanonicalKind;
use crate::symbols::dictionary::{CanonicalConcept, SimulationDomain};
use crate::symbols::pneu::symbols::TerminalSimbolo;

pub const DIFERENCIAL: &str = "HMAND";
pub const INDICADOR: &str = "HPIND";
pub const DE_VAZAO: &str = "HVAZ";
/// O óleo faz girar um motor, e um tacómetro mede-lhe a rotação.
pub const DE_VAZAO_COM_MOTOR: &str = "HVAZM";

/// As peças desta família, pela ordem da biblioteca.
pub const CLASSES: &[&str] = &[DIFERENCIAL, INDICADOR, DE_VAZAO, DE_VAZAO_COM_MOTOR];

const PECAS: &[Peca] = &[
    (
        DIFERENCIAL,
        "hyd.gauge.differential",
        &["1", "2"],
        [
            "Manômetro diferencial de óleo",
            "Hydraulic differential pressure gauge",
        ],
    ),
    (
        INDICADOR,
        "hyd.pressure_indicator",
        &["1"],
        [
            "Indicador de pressão de óleo",
            "Hydraulic pressure indicator",
        ],
    ),
    (
        DE_VAZAO,
        "hyd.flow_meter",
        &["1", "2"],
        ["Medidor de vazão de óleo", "Hydraulic flow meter"],
    ),
    (
        DE_VAZAO_COM_MOTOR,
        "hyd.flow_meter.motor",
        &["A", "B"],
        [
            "Medidor de vazão com motor e tacômetro",
            "Flow meter with motor and tachometer",
        ],
    ),
];

pub(crate) fn conceitos() -> impl Iterator<Item = CanonicalConcept> {
    PECAS.iter().map(|peca| {
        let (oleo, medidor) = (SimulationDomain::Hydraulic, CanonicalKind::Passive);
        conceito(peca, oleo, medidor, "-Z")
    })
}

pub fn e_de_vazao(classe: &str) -> bool {
    matches!(classe, DE_VAZAO | DE_VAZAO_COM_MOTOR)
}

/// As que escrevem um número durante a simulação.
pub fn tem_leitura(classe: &str) -> bool {
    e_de_vazao(classe) || classe == DIFERENCIAL
}

/// A segunda tomada de um manómetro diferencial pode ficar à atmosfera.
pub fn via_opcional(classe: &str, via: &str) -> bool {
    classe == DIFERENCIAL && via == "2"
}

/// Os desenhos de cada estado: o repouso, a leitura e, nos de vazão, o total ou o outro sentido.
fn estados(classe: &str) -> Option<&'static [&'static str]> {
    Some(match classe {
        DIFERENCIAL => desenhos!(
            "sensores-medicao":
            "hydraulic_differential_pressure_gauge_rest",
            "hydraulic_differential_pressure_gauge_act",
        ),
        INDICADOR => desenhos!(
            "sensores-medicao":
            "hydraulic_pressure_indicator_rest", "hydraulic_pressure_indicator_act"
        ),
        DE_VAZAO => desenhos!(
            "sensores-medicao":
            "hydraulic_flow_meter_rest", "hydraulic_flow_meter_act", "hydraulic_flow_meter_total"
        ),
        DE_VAZAO_COM_MOTOR => desenhos!(
            "sensores-medicao":
            "hydraulic_flow_meter_motor_rest",
            "hydraulic_flow_meter_motor_act",
            "hydraulic_flow_meter_motor_reverse",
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

/// O que um medidor com motor deixa no estado: a vazão que mostra, e se roda ao contrário.
pub fn leitura_do_motor(lpm: f64, ao_contrario: bool) -> u64 {
    leitura_de_vazao(lpm, ao_contrario)
}

/// O que se escreve na peça, sem a unidade, que está no desenho. As pressões são em bar.
pub fn texto_da_leitura(classe: &str, n: u64) -> String {
    match classe {
        // Aos décimos de bar, que são 10 kPa. O zero nunca leva sinal.
        DIFERENCIAL => format!(
            "{:.1}",
            (n.cast_signed() as f64 / 10.0).round() / 10.0 + 0.0
        ),
        // O bit do total é aqui o do sentido.
        DE_VAZAO_COM_MOTOR => texto_da_vazao(leitura_de_vazao(valor_da_leitura(n).0, false)),
        _ => texto_da_vazao(n),
    }
}

/// A chave do desenho de um medidor de vazão a mostrar isto, e como o fazer.
pub fn estado(classe: &str, n: u64) -> Option<(String, impl FnOnce() -> String)> {
    let estados = estados(classe).filter(|_| e_de_vazao(classe))?;
    let (valor, segundo) = valor_da_leitura(n);
    let qual = match classe {
        DE_VAZAO_COM_MOTOR if valor == 0.0 => 0,
        _ => 1 + usize::from(segundo),
    };
    Some((format!("{classe}_e{qual}"), move || {
        estados[qual].to_owned()
    }))
}

/// Onde se escreve a leitura, em unidades da folha a partir da primeira via.
pub fn centro_da_leitura(classe: &str) -> Option<(f32, f32)> {
    Some(match classe {
        DIFERENCIAL => (6.0, 0.0),
        DE_VAZAO => (6.0, -5.0),
        // Por cima do tacómetro.
        DE_VAZAO_COM_MOTOR => (8.5, -0.17),
        _ => return None,
    })
}

/// A altura das letras da leitura.
pub fn letra_da_leitura(classe: &str) -> Option<f32> {
    match classe {
        DIFERENCIAL => Some(1.5),
        DE_VAZAO | DE_VAZAO_COM_MOTOR => Some(1.3),
        _ => None,
    }
}

/// Canto da TAG em relação à âncora, em unidades da folha.
pub(super) fn canto_da_tag(classe: &str) -> Option<(i32, i32)> {
    Some(match classe {
        DIFERENCIAL => (3, -7),
        INDICADOR => (4, -6),
        DE_VAZAO => (2, -11),
        DE_VAZAO_COM_MOTOR => (12, 3),
        _ => return None,
    })
}

#[cfg(test)]
mod tests;
