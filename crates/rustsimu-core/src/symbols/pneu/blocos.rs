//! Os blocos de válvulas de ar: as que uma pressão comuta, os temporizadores com reservatório, os
//! módulos de passo, o sequenciador, o comando bimanual e os blocos redundantes.

use super::estados::{conceito, desenhos, entre, entre_duas, Peca};
use crate::symbols::canonical::CanonicalKind;
use crate::symbols::dictionary::{CanonicalConcept, SimulationDomain};
use crate::symbols::params::{self, blocks};
use crate::symbols::pneu::symbols::TerminalSimbolo;
use crate::symbols::pneu::valvulas_fixas::{canais_do_permil, permil_dos_canais};

pub const COMUTADA_POR_VACUO: &str = "PVG1V";
pub const DE_SEQUENCIA: &str = "PVG1";
pub const TEMPORIZADOR_NF: &str = "PVG2";
pub const TEMPORIZADOR_NA: &str = "PVG3";
pub const PASSO_A: &str = "PG1";
pub const PASSO_B: &str = "PG2";
pub const SEQUENCIADOR: &str = "PSEQ";
pub const BIMANUAL: &str = "PBIM";
pub const SEGURANCA_5_2: &str = "PSEG5";
pub const SEGURANCA_3_2: &str = "PSEG3";

/// Os passos do sequenciador.
pub const PASSOS: usize = 12;

const PECAS: &[Peca] = &[
    (
        SEQUENCIADOR,
        "pneu.logic.sequencer",
        &[
            "P", "MAN", "AUTO", "L", "A1", "A2", "A3", "A4", "A5", "A6", "A7", "A8", "A9", "A10",
            "A11", "A12", "X1", "X2", "X3", "X4", "X5", "X6", "X7", "X8", "X9", "X10", "X11",
            "X12",
        ],
        ["Sequenciador de 12 passos", "12-step sequencer"],
    ),
    (
        BIMANUAL,
        "pneu.logic.two_hand",
        &["11", "12", "2", "3"],
        ["Bloco de comando bimanual", "Two-hand control block"],
    ),
    (
        SEGURANCA_5_2,
        "epneu.valve.safety.5_2",
        &["4", "2", "5", "1", "3"],
        [
            "Bloco de segurança 5/2, redundante",
            "5/2 safety block, redundant",
        ],
    ),
    (
        SEGURANCA_3_2,
        "epneu.valve.safety.3_2",
        &["2", "1", "3"],
        [
            "Bloco de segurança 3/2, redundante",
            "3/2 safety block, redundant",
        ],
    ),
];

/// As peças desta família, pela ordem da biblioteca.
pub const CLASSES: &[&str] = &[
    COMUTADA_POR_VACUO,
    DE_SEQUENCIA,
    TEMPORIZADOR_NF,
    TEMPORIZADOR_NA,
    PASSO_A,
    PASSO_B,
    SEQUENCIADOR,
    BIMANUAL,
    SEGURANCA_5_2,
    SEGURANCA_3_2,
];

/// A nossa peça em que entra uma classe do `.ct` com outro nome, ou com as portas por outra ordem.
pub fn da_classe_do_ct(classe: &str) -> Option<&'static str> {
    Some(match classe {
        "QuickStepper" => SEQUENCIADOR,
        DE_SEQUENCIA => DE_SEQUENCIA,
        COMUTADA_POR_VACUO => COMUTADA_POR_VACUO,
        _ => return None,
    })
}

pub(crate) fn conceitos() -> impl Iterator<Item = CanonicalConcept> {
    PECAS.iter().map(|peca| {
        let (domain, kind) = match e_de_seguranca(peca.0) {
            true => (
                SimulationDomain::Electropneumatic,
                CanonicalKind::DirectionalValve,
            ),
            false => (
                SimulationDomain::Pneumatic,
                CanonicalKind::PressureLogicValve,
            ),
        };
        conceito(peca, domain, kind, "-V")
    })
}

/// As que uma pressão, ou o vácuo, comuta ao chegar ao ajuste.
pub fn e_comutada(classe: &str) -> bool {
    matches!(classe, COMUTADA_POR_VACUO | DE_SEQUENCIA)
}

pub fn e_temporizador(classe: &str) -> bool {
    matches!(classe, TEMPORIZADOR_NF | TEMPORIZADOR_NA)
}

pub fn e_modulo_de_passo(classe: &str) -> bool {
    matches!(classe, PASSO_A | PASSO_B)
}

/// Os de duas gavetas, que só dão ar com as duas atuadas.
pub fn e_de_seguranca(classe: &str) -> bool {
    matches!(classe, SEGURANCA_5_2 | SEGURANCA_3_2)
}

/// Onde estavam os bornes até à versão 7 da grelha, em unidades de folha, com os nomes de agora. Só
/// vinham de um `.ct`, com o desenho dele.
pub fn bornes_v7(classe: &str) -> &'static [(&'static str, i32, i32)] {
    match classe {
        c if e_comutada(c) => &[("2", 0, 0), ("12", -48, 66), ("1", 0, 66)],
        c if e_modulo_de_passo(c) => &[
            ("A", 0, 0),
            ("Yn", -96, 66),
            ("Yn+1", 42, 66),
            ("P", -96, 96),
            ("P'", 42, 96),
            ("Zn", -96, 102),
            ("Zn+1", 42, 102),
            ("L", -96, 114),
            ("L'", 42, 114),
            ("X", -84, 132),
        ],
        _ => &[],
    }
}

/// Os que têm comando manual: carrega-se e larga-se.
pub fn a_mao(classe: &str) -> bool {
    e_modulo_de_passo(classe) || e_de_seguranca(classe)
}

/// As vias que podem ficar sem tubo: os escapes, as entradas e as saídas de um passo que não se
/// usa, e o lado de um módulo de passo que não encosta a outro.
pub fn via_opcional(classe: &str, via: &str) -> bool {
    match classe {
        SEQUENCIADOR => via != "P",
        c if e_modulo_de_passo(c) => !matches!(via, "A" | "P"),
        c if CLASSES.contains(&c) => matches!(via, "3" | "5"),
        _ => false,
    }
}

/// Os desenhos de cada estado. Os dos blocos de segurança são o repouso, só a gaveta `a` e só a `b`;
/// do sequenciador bastam os dois primeiros passos.
fn estados(classe: &str) -> Option<&'static [&'static str]> {
    Some(match classe {
        COMUTADA_POR_VACUO => {
            desenhos!("vacuo-blocos-ar": "vacuum_actuator_valve_rest", "vacuum_actuator_valve_act")
        }
        DE_SEQUENCIA => desenhos!(
            "vacuo-blocos-ar": "pressure_sequence_valve_rest", "pressure_sequence_valve_act"
        ),
        TEMPORIZADOR_NF => {
            desenhos!("vacuo-blocos-ar": "time_delay_nc_rest", "time_delay_nc_act")
        }
        TEMPORIZADOR_NA => {
            desenhos!("vacuo-blocos-ar": "time_delay_no_rest", "time_delay_no_act")
        }
        PASSO_A => desenhos!(
            "vacuo-blocos-ar":
            "stepper_module_a_rest", "stepper_module_a_act", "stepper_module_a_done",
        ),
        PASSO_B => desenhos!(
            "vacuo-blocos-ar":
            "stepper_module_b_rest", "stepper_module_b_act", "stepper_module_b_done",
        ),
        SEQUENCIADOR => desenhos!("vacuo-blocos-ar": "sequencer_12_rest", "sequencer_12_act"),
        BIMANUAL => desenhos!(
            "vacuo-blocos-ar":
            "two_hand_control_rest", "two_hand_control_act", "two_hand_control_closed",
        ),
        SEGURANCA_5_2 => desenhos!(
            "vacuo-blocos-ar":
            "safety_block_52_rest", "safety_block_52_left", "safety_block_52_right",
        ),
        SEGURANCA_3_2 => desenhos!(
            "vacuo-blocos-ar":
            "safety_block_32_rest", "safety_block_32_left", "safety_block_32_right",
        ),
        _ => return None,
    })
}

/// As que têm uma gaveta que desliza de um estado para o outro.
pub fn com_gaveta(classe: &str) -> bool {
    e_comutada(classe) || e_temporizador(classe)
}

/// O desenho com a peça a `pos` do último estado (de 0 a 1), e as vias dela.
pub fn svg(classe: &str, pos: f64) -> Option<(String, Vec<TerminalSimbolo>)> {
    let ultimo = match classe {
        SEQUENCIADOR => (PASSOS - 1) as f64,
        c if com_gaveta(c) || e_de_seguranca(c) => 1000.0,
        c => (estados(c)?.len() - 1) as f64,
    };
    let (_, desenho) = estado(classe, (pos * ultimo).round() as u64)?;
    let svg = desenho();
    let bornes = super::svg_editaveis::bornes(&svg, &[]);
    Some((svg, bornes))
}

/// A chave do desenho do estado `n` e como o fazer. `n` é o que a simulação deixa na peça: o número
/// do estado ou do passo, onde vai a gaveta (de 0 a 1000), ou onde vão as duas
/// ([`permil_dos_canais`]).
pub fn estado(classe: &str, n: u64) -> Option<(String, impl FnOnce() -> String)> {
    let estados = estados(classe)?;
    let de_seguranca = e_de_seguranca(classe);
    let gaveta = com_gaveta(classe);
    let n = match classe {
        // Desenha-se de 20 em 20, para não guardar mais desenhos do que os que se distinguem.
        _ if gaveta => n.min(1000) / 20 * 20,
        _ if de_seguranca => permil_dos_canais(canais_do_permil(n)),
        SEQUENCIADOR => n.min(PASSOS as u64 - 1),
        _ => n.min(estados.len() as u64 - 1),
    };
    let sequenciador = classe == SEQUENCIADOR;
    let desenho = move || match *estados {
        [repouso, atuado] if sequenciador => entre(repouso, atuado, n as f64),
        [repouso, atuado] => entre(repouso, atuado, n as f64 / 1000.0),
        [repouso, a, b] if de_seguranca => {
            let canais = canais_do_permil(n).map(|p| p as f64 / 1000.0);
            entre_duas([repouso, a, b], canais)
        }
        _ => estados[n as usize].to_owned(),
    };
    Some((format!("{classe}_e{n}"), desenho))
}

/// Se um módulo de passo começa ligado.
pub fn comeca_ligado(item: &crate::model::SchematicItem) -> bool {
    match params::number(item, params::valves::HELD_POSITION) {
        Some(held) if held >= 1.0 => held.round() as u32 == 2,
        _ => params::choice(item, blocks::INITIAL_POSITION) == Some(blocks::RIGHT),
    }
}

/// O estado com que a peça se desenha com a simulação parada, se não for o de repouso: um módulo de
/// passo que começa ligado.
pub fn estado_parado(item: &crate::model::SchematicItem, classe: &str) -> Option<u64> {
    (e_modulo_de_passo(classe) && comeca_ligado(item)).then_some(1)
}

#[cfg(test)]
mod tests;
