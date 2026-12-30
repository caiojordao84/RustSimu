//! O caudal do óleo: bocais, orifícios, reguladoras compensadas, divisores e a válvula de lavagem.
//!
//! As duas reguladoras simples (`HREGB` e `HREGU`) são de antes desta família e estão em
//! [`super::hidraulica`].

use super::estados::{desenhos, Peca};
use super::hidraulica as h;
use crate::symbols::canonical::CanonicalKind;
use crate::symbols::dictionary::{CanonicalConcept, SimulationDomain};
use crate::symbols::pneu::symbols::TerminalSimbolo;

pub const BOCAL: &str = "HBOC";
pub const ORIFICIO: &str = "HORI";
pub const ORIFICIO_VARIAVEL: &str = "HORV";
pub const DE_2_VIAS: &str = "HRV2";
pub const DE_2_VIAS_RETENCAO: &str = "HRV2R";
pub const DE_3_VIAS: &str = "HRV3";
pub const DIVISOR: &str = "HDIV";
pub const DIVISOR_SOMADOR: &str = "HDIVJ";
pub const DIVISOR_COM_SINCRONISMO: &str = "HDIVS";
pub const LAVAGEM: &str = "HLAV";

/// Quantos passos do cursor são um por cento, ou um litro por minuto.
pub const PASSOS_DO_CURSOR: i32 = 100;

/// As peças desta família, pela ordem da biblioteca.
pub const CLASSES: &[&str] = &[
    BOCAL,
    ORIFICIO,
    ORIFICIO_VARIAVEL,
    DE_2_VIAS,
    DE_2_VIAS_RETENCAO,
    DE_3_VIAS,
    DIVISOR,
    DIVISOR_SOMADOR,
    DIVISOR_COM_SINCRONISMO,
    LAVAGEM,
];

#[rustfmt::skip]
const PECAS: &[Peca] = &[
    (BOCAL, "hyd.valve.nozzle", &["2", "1"], ["Bocal", "Nozzle"]),
    (ORIFICIO, "hyd.valve.orifice", &["2", "1"], ["Orifício", "Orifice"]),
    (ORIFICIO_VARIAVEL, "hyd.valve.orifice_variable", &["2", "1"], ["Orifício variável", "Variable orifice"]),
    (DE_2_VIAS, "hyd.valve.flow_regulator_2way", &["A", "P"], ["Reguladora de vazão de 2 vias", "2-way flow regulator"]),
    (DE_2_VIAS_RETENCAO, "hyd.valve.flow_regulator_2way_check", &["B", "A"], ["Reguladora de vazão de 2 vias, com retenção", "2-way flow regulator with check valve"]),
    (DE_3_VIAS, "hyd.valve.flow_regulator_3way", &["B", "T", "A"], ["Reguladora de vazão de 3 vias", "3-way flow regulator"]),
    (DIVISOR, "hyd.valve.flow_divider", &["A", "B", "P"], ["Divisor de vazão", "Flow divider"]),
    (DIVISOR_SOMADOR, "hyd.valve.flow_divider_combiner", &["A", "B", "P"], ["Divisor e somador de vazão", "Flow divider/combiner"]),
    (DIVISOR_COM_SINCRONISMO, "hyd.valve.flow_divider_combiner_sync", &["A", "B", "P"], ["Divisor e somador de vazão com sincronismo", "Synchronizing flow divider/combiner"]),
    (LAVAGEM, "hyd.valve.flushing", &["A", "B", "T"], ["Válvula de lavagem com limitadora", "Flushing valve with relief valve"]),
];

pub(crate) fn conceitos() -> impl Iterator<Item = CanonicalConcept> {
    let (oleo, valvula) = (SimulationDomain::Hydraulic, CanonicalKind::DirectionalValve);
    (PECAS.iter()).map(move |peca| super::estados::conceito(peca, oleo, valvula, "-V"))
}

/// As que se regulam com um cursor durante a simulação: a abertura ou o caudal.
pub fn e_regulavel(classe: &str) -> bool {
    e_compensada(classe) || classe == ORIFICIO_VARIAVEL || e_reguladora_simples(classe)
}

/// As que mantêm o caudal quando a carga muda.
pub fn e_compensada(classe: &str) -> bool {
    matches!(classe, DE_2_VIAS | DE_2_VIAS_RETENCAO | DE_3_VIAS)
}

/// As que regulam pela abertura ou, se assim se escolher, com um caudal certo.
pub fn e_reguladora_simples(classe: &str) -> bool {
    matches!(classe, h::REGULADORA | h::REGULADORA_RETENCAO)
}

/// A via por onde sai o óleo que a peça regula.
pub fn saida(classe: &str) -> &'static str {
    match classe {
        DE_2_VIAS => "A",
        DE_2_VIAS_RETENCAO | DE_3_VIAS => "B",
        LAVAGEM => "T",
        _ => "2",
    }
}

/// Os desenhos de cada estado: o repouso, e a retenção aberta ou o lado que tem mais pressão.
fn estados(classe: &str) -> Option<&'static [&'static str]> {
    Some(match classe {
        BOCAL => desenhos!("hidraulica": "hydraulic_nozzle_rest"),
        ORIFICIO => desenhos!("hidraulica": "hydraulic_orifice_rest"),
        ORIFICIO_VARIAVEL => desenhos!("hidraulica": "hydraulic_orifice_variable_rest"),
        DE_2_VIAS => desenhos!("hidraulica": "hydraulic_flow_regulator_2way_rest"),
        DE_2_VIAS_RETENCAO => desenhos!(
            "hidraulica":
            "hydraulic_flow_regulator_2way_check_rest",
            "hydraulic_flow_regulator_2way_check_free",
        ),
        DE_3_VIAS => desenhos!("hidraulica": "hydraulic_flow_regulator_3way_rest"),
        DIVISOR => desenhos!("hidraulica": "hydraulic_flow_divider_rest"),
        DIVISOR_SOMADOR => desenhos!("hidraulica": "hydraulic_flow_divider_combiner_rest"),
        DIVISOR_COM_SINCRONISMO => {
            desenhos!("hidraulica": "hydraulic_flow_divider_combiner_sync_rest")
        }
        LAVAGEM => desenhos!(
            "hidraulica":
            "hydraulic_flush_valve_rest",
            "hydraulic_flush_valve_left",
            "hydraulic_flush_valve_right",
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
    let n = (n as usize).min(estados.len() - 1);
    Some((format!("{classe}_e{n}"), move || estados[n].to_owned()))
}

/// Canto da TAG em relação à âncora, em unidades da folha: à direita do corpo.
pub(super) fn canto_da_tag(classe: &str) -> Option<(i32, i32)> {
    Some(match classe {
        BOCAL | ORIFICIO | ORIFICIO_VARIAVEL => (3, 3),
        DE_2_VIAS => (4, 3),
        DE_2_VIAS_RETENCAO => (7, 3),
        DE_3_VIAS => (6, 3),
        DIVISOR | DIVISOR_SOMADOR => (9, 3),
        DIVISOR_COM_SINCRONISMO => (9, 5),
        LAVAGEM => (16, 3),
        _ => return None,
    })
}

#[cfg(test)]
mod tests;
