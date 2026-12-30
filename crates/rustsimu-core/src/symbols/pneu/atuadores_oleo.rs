//! Os atuadores de óleo que não são um cilindro só: os simuladores de carga e o rotativo.
//!
//! Os cilindros estão em [`super::cilindro`]. O rotativo é o desenho do de ar, com as vias `A` e `B`.

use super::estados::{conceito, desenhos, entre, juntos, Peca};
use super::giratorios::{rotativo, ROTATIVO_DE_OLEO};
use crate::symbols::canonical::CanonicalKind;
use crate::symbols::dictionary::{CanonicalConcept, SimulationDomain};
use crate::symbols::pneu::symbols::TerminalSimbolo;

/// Dois cilindros frente a frente com a mesma haste, com as quatro vias livres.
pub const SIMULADOR_DE_CARGA: &str = "HCAR";
/// O mesmo, com limitadoras entre os lados da haste.
pub const SIMULADOR_COM_LIMITADORAS: &str = "HCARL";

/// As peças desta família, pela ordem da biblioteca.
pub const CLASSES: &[&str] = &[
    SIMULADOR_COM_LIMITADORAS,
    SIMULADOR_DE_CARGA,
    ROTATIVO_DE_OLEO,
];

/// As vias de um simulador: o lado do êmbolo e o da haste de cada cilindro.
const QUATRO: &[&str] = &["A1", "B1", "B2", "A2"];

const PECAS: &[Peca] = &[
    (
        SIMULADOR_COM_LIMITADORAS,
        "hyd.load_simulator.relief",
        QUATRO,
        [
            "Simulador de carga com limitadoras",
            "Load simulator with relief valves",
        ],
    ),
    (
        SIMULADOR_DE_CARGA,
        "hyd.load_simulator",
        QUATRO,
        ["Simulador de carga", "Load simulator"],
    ),
    (
        ROTATIVO_DE_OLEO,
        "hyd.semi_rotary",
        &["A", "B"],
        ["Atuador rotativo de óleo", "Hydraulic semi-rotary actuator"],
    ),
];

pub(crate) fn conceitos() -> impl Iterator<Item = CanonicalConcept> {
    PECAS.iter().map(|peca| {
        let kind = CanonicalKind::PneumaticCylinder;
        conceito(peca, SimulationDomain::Hydraulic, kind, "-A")
    })
}

pub fn e_simulador(classe: &str) -> bool {
    matches!(classe, SIMULADOR_DE_CARGA | SIMULADOR_COM_LIMITADORAS)
}

/// Quanto o corpo de um simulador está acima do de um cilindro só (px).
pub(super) fn acima(classe: &str) -> f64 {
    match classe {
        SIMULADOR_COM_LIMITADORAS => 120.0,
        _ => 24.0,
    }
}

/// Com as limitadoras, o óleo do lado da haste já tem para onde ir.
pub fn via_opcional(classe: &str, via: &str) -> bool {
    classe == SIMULADOR_COM_LIMITADORAS && via.starts_with('B')
}

/// Cada unidade do estado que a simulação deixa num simulador, acima do curso em milésimos: um bit
/// por limitadora aberta, a do primeiro cilindro e a do segundo.
const UMA_LIMITADORA: u64 = 2000;

/// O estado de um simulador com a haste aqui (em milésimos) e estas limitadoras abertas.
pub fn estado_do_simulador(pos_pm: u64, abertas: [bool; 2]) -> u64 {
    let [primeira, segunda] = abertas.map(u64::from);
    pos_pm.min(1000) + UMA_LIMITADORA * (primeira + 2 * segunda)
}

/// O curso, em milésimos, que está neste estado. O de um cilindro é só o curso.
pub fn curso_do_estado(n: u64) -> u64 {
    n % UMA_LIMITADORA
}

/// Recolhido, avançado, e o óleo a passar por cada limitadora.
fn estados(classe: &str) -> Option<&'static [&'static str]> {
    Some(match classe {
        SIMULADOR_DE_CARGA => desenhos!(
            "cilindros-motores": "hydraulic_load_simulator_rest", "hydraulic_load_simulator_act"
        ),
        SIMULADOR_COM_LIMITADORAS => desenhos!(
            "cilindros-motores":
            "hydraulic_load_simulator_relief_rest",
            "hydraulic_load_simulator_relief_act",
            "hydraulic_load_simulator_relief_left",
            "hydraulic_load_simulator_relief_right",
        ),
        _ => return None,
    })
}

/// O desenho com a peça a `pos` do curso (de 0 a 1), e as vias dela.
pub fn svg(classe: &str, pos: f64) -> Option<(String, Vec<TerminalSimbolo>)> {
    if classe == ROTATIVO_DE_OLEO {
        return Some(rotativo(pos, false, ["A", "B"]));
    }
    let estados = estados(classe)?;
    let svg = entre(estados[0], estados[1], pos);
    let bornes = super::svg_editaveis::bornes(&svg, &[]);
    Some((svg, bornes))
}

/// A chave do desenho de um simulador neste estado, e como o fazer.
pub fn estado(classe: &str, n: u64) -> Option<(String, impl FnOnce() -> String)> {
    let estados = estados(classe)?;
    let pos = super::cilindro::posicao_desenhada(curso_do_estado(n));
    let abertas = match estados.len() {
        4 => (n / UMA_LIMITADORA).min(3),
        _ => 0,
    };
    let desenho = move || {
        let andou = entre(estados[0], estados[1], pos as f64 / 1000.0);
        let passam = (2..4).filter(|k| abertas >> (k - 2) & 1 == 1);
        let passam: Vec<&str> = passam.map(|k| estados[k]).collect();
        juntos(estados[0], &andou, &passam)
    };
    Some((format!("{classe}_p{pos}_{abertas}"), desenho))
}

/// Canto da TAG em relação à âncora, por cima do corpo.
pub(super) fn canto_da_tag(classe: &str) -> Option<(i32, i32)> {
    Some(match classe {
        SIMULADOR_COM_LIMITADORAS => (-3, -30),
        SIMULADOR_DE_CARGA => (-3, -18),
        ROTATIVO_DE_OLEO => (-4, -15),
        _ => return None,
    })
}

#[cfg(test)]
mod tests;
