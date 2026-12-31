//! Os sensores de medida: a parte de ar ou de óleo, que lê a pressão ou a vazão e a passa à parte
//! elétrica com a mesma TAG.
//!
//! O que cada um lê fica no estado da peça ([`Shown`]) e escreve-se por cima do desenho.

use super::estados::{conceito, desenhos, Peca};
use crate::model::transform_offset_f32;
use crate::symbols::canonical::CanonicalKind;
use crate::symbols::dictionary::{CanonicalConcept, SimulationDomain};
use crate::symbols::pneu::symbols::TerminalSimbolo;
use crate::symbols::sensors::{composed, Shown};

pub const DE_PRESSAO: &str = "PSAN";
pub const DE_PRESSAO_COM_INDICADOR: &str = "PSANI";
pub const DE_VAZAO: &str = "PVAZA";
/// Duas tomadas de ar, e uma saída de comutação para cada uma.
pub const DUAS_SAIDAS: &str = "PSWD";
pub const COM_VISOR: &str = "PSWA";
/// Vazão e volume, com duas saídas de comutação e uma contínua.
pub const VAZAO_E_VOLUME: &str = "PVAZS";
pub const DE_PRESSAO_DE_OLEO: &str = "HSAN";
pub const PRESSOSTATO_DE_OLEO: &str = "HPRESE";
pub const DE_VAZAO_DE_OLEO: &str = "HVAZA";

/// As de ar e as de óleo, pela ordem da biblioteca.
pub const DE_AR: &[&str] = &[
    DE_PRESSAO,
    DE_PRESSAO_COM_INDICADOR,
    DUAS_SAIDAS,
    COM_VISOR,
    DE_VAZAO,
    VAZAO_E_VOLUME,
];
pub const DE_OLEO: &[&str] = &[DE_PRESSAO_DE_OLEO, PRESSOSTATO_DE_OLEO, DE_VAZAO_DE_OLEO];

const PECAS: &[Peca] = &[
    (
        DE_PRESSAO,
        "pneu.sensor.pressure.analog",
        &["1"],
        ["Sensor analógico de pressão", "Analog pressure sensor"],
    ),
    (
        DE_PRESSAO_COM_INDICADOR,
        "pneu.sensor.pressure.analog.gauge",
        &["1"],
        [
            "Sensor analógico de pressão com indicador",
            "Analog pressure sensor with indicator",
        ],
    ),
    (
        DUAS_SAIDAS,
        "pneu.sensor.pressure.two_outputs",
        &["1", "2"],
        [
            "Sensor de pressão com duas saídas",
            "Pressure sensor with two outputs",
        ],
    ),
    (
        COM_VISOR,
        "pneu.sensor.pressure.display",
        &["1"],
        [
            "Sensor de pressão com visor",
            "Pressure sensor with display",
        ],
    ),
    (
        DE_VAZAO,
        "pneu.sensor.flow.analog",
        &["1", "2"],
        ["Medidor analógico de vazão", "Analog flow meter"],
    ),
    (
        VAZAO_E_VOLUME,
        "pneu.sensor.flow",
        &["1", "2"],
        ["Sensor de vazão", "Flow sensor"],
    ),
    (
        DE_PRESSAO_DE_OLEO,
        "hyd.sensor.pressure.analog",
        &["1"],
        [
            "Sensor analógico de pressão de óleo",
            "Hydraulic analog pressure sensor",
        ],
    ),
    (
        PRESSOSTATO_DE_OLEO,
        "hyd.sensor.pressure_switch.electronic",
        &["1"],
        [
            "Pressostato eletrônico de óleo",
            "Electronic hydraulic pressure switch",
        ],
    ),
    (
        DE_VAZAO_DE_OLEO,
        "hyd.sensor.flow.analog",
        &["1", "2"],
        [
            "Medidor analógico de vazão de óleo",
            "Hydraulic analog flow meter",
        ],
    ),
];

pub(crate) fn conceitos() -> impl Iterator<Item = CanonicalConcept> {
    PECAS.iter().map(|peca| {
        let meio = match e_de_oleo(peca.0) {
            true => SimulationDomain::Hydraulic,
            false => SimulationDomain::Pneumatic,
        };
        conceito(peca, meio, CanonicalKind::Passive, "-B")
    })
}

pub fn e_sensor(classe: &str) -> bool {
    DE_AR.contains(&classe) || e_de_oleo(classe)
}

pub fn e_de_oleo(classe: &str) -> bool {
    DE_OLEO.contains(&classe)
}

/// Os que o ar ou o óleo atravessa; os outros só leem a pressão.
pub fn e_de_vazao(classe: &str) -> bool {
    matches!(classe, DE_VAZAO | VAZAO_E_VOLUME | DE_VAZAO_DE_OLEO)
}

/// A segunda tomada pode ficar à atmosfera.
pub fn via_opcional(classe: &str, via: &str) -> bool {
    classe == DUAS_SAIDAS && via == "2"
}

/// O desenho em repouso.
fn repouso(classe: &str) -> Option<&'static str> {
    let ficheiros: &[&str] = match classe {
        DE_PRESSAO => desenhos!("sensores-medicao": "air_pressure_sensor_rest"),
        DE_PRESSAO_COM_INDICADOR => {
            desenhos!("sensores-medicao": "air_pressure_sensor_gauge_rest")
        }
        DUAS_SAIDAS => desenhos!("sensores-medicao": "air_pressure_sensor_two_outputs_rest"),
        COM_VISOR => desenhos!("sensores-medicao": "air_pressure_sensor_display_rest"),
        DE_VAZAO => desenhos!("sensores-medicao": "analog_flow_meter_rest"),
        VAZAO_E_VOLUME => desenhos!("sensores-medicao": "flow_sensor_rest"),
        DE_PRESSAO_DE_OLEO => desenhos!("sensores-medicao": "hydraulic_pressure_sensor_rest"),
        PRESSOSTATO_DE_OLEO => {
            desenhos!("sensores-medicao": "hydraulic_electronic_pressure_switch_rest")
        }
        DE_VAZAO_DE_OLEO => desenhos!("sensores-medicao": "hydraulic_analog_flow_meter_rest"),
        _ => return None,
    };
    ficheiros.first().copied()
}

/// O desenho com a saída contínua em `pos` (de 0 a 1), e as vias dele. No fim da escala, com as
/// saídas de comutação ligadas.
pub fn svg(classe: &str, pos: f64) -> Option<(String, Vec<TerminalSimbolo>)> {
    let mostra = Shown {
        level: pos,
        on: [pos >= 1.0; 2],
        ..Shown::default()
    };
    let svg = composed(repouso(classe)?, mostra);
    let bornes = super::svg_editaveis::bornes(&svg, &[]);
    Some((svg, bornes))
}

/// A chave do desenho de um sensor neste estado, e como o fazer.
pub fn estado(classe: &str, n: u64) -> Option<(String, impl FnOnce() -> String)> {
    let repouso = repouso(classe)?;
    let mostra = Shown::unpack(n);
    Some((format!("{classe}_s{}", mostra.look()), move || {
        composed(repouso, mostra)
    }))
}

/// A nossa peça em que entra uma classe do `.ct` com outro nome.
pub fn da_classe_do_ct(classe: &str) -> Option<&'static str> {
    (classe == "PressSenseProp").then_some(DE_PRESSAO)
}

/// O que se escreve no visor, com a unidade: a pressão em bar ou a vazão em l/min.
fn texto(classe: &str, valor: f64) -> String {
    let (unidade, inteiro) = match e_de_vazao(classe) {
        true => ("l/min", 10.0),
        false => ("bar", 100.0),
    };
    // O zero nunca leva sinal.
    let decimos = (valor * 10.0).round() / 10.0 + 0.0;
    match decimos.abs() < inteiro {
        true => format!("{decimos:.1} {unidade}"),
        false => format!("{valor:.0} {unidade}"),
    }
}

/// Cada número do visor e o sítio dele, em unidades da folha a partir da primeira via. Numa peça
/// deitada o texto continua na horizontal e não cabe no visor: fica por baixo do corpo.
pub fn leituras(classe: &str, orientacao: i32, n: u64) -> Option<Vec<((f32, f32), String)>> {
    // Os lados do corpo e a altura do meio dele, com a peça em pé.
    let (lugares, lados, meio): (&[(f32, f32)], [f32; 2], f32) = match classe {
        DE_PRESSAO | DE_PRESSAO_DE_OLEO => (&[(0.0, -8.75)], [-4.5, 4.5], -4.5),
        DE_PRESSAO_COM_INDICADOR => (&[(0.0, -8.75)], [-3.0, 10.5], -4.5),
        DUAS_SAIDAS => (&[(0.5, -5.75), (5.5, -5.75)], [-3.0, 9.0], -4.75),
        COM_VISOR | PRESSOSTATO_DE_OLEO => (&[(0.0, -5.75)], [-5.25, 5.25], -4.75),
        DE_VAZAO | DE_VAZAO_DE_OLEO => (&[(6.0, -11.75)], [1.5, 10.5], -7.5),
        VAZAO_E_VOLUME => (&[(6.0, -8.75)], [0.75, 11.25], -7.75),
        _ => return None,
    };
    let lugar = |k: usize| {
        let [a, b] = lados.map(|x| transform_offset_f32(x, meio, orientacao));
        // Em pé ou ao contrário, os dois lados ficam à mesma altura.
        if (a.1 - b.1).abs() < 0.1 {
            return transform_offset_f32(lugares[k].0, lugares[k].1, orientacao);
        }
        (a.0, a.1.max(b.1) + 1.3 + 1.6 * k as f32)
    };
    let lidos = Shown::unpack(n).reads.map(|valor| texto(classe, valor));
    Some((0..lugares.len()).map(lugar).zip(lidos).collect())
}

/// A altura das letras do visor.
pub fn letra_da_leitura(classe: &str) -> Option<f32> {
    match classe {
        DUAS_SAIDAS => Some(1.15),
        c if e_sensor(c) => Some(1.4),
        _ => None,
    }
}

/// Canto da TAG em relação à âncora, em unidades da folha: à direita do corpo.
pub(super) fn canto_da_tag(classe: &str) -> Option<(i32, i32)> {
    Some(match classe {
        DE_PRESSAO | DE_PRESSAO_DE_OLEO => (5, -5),
        DE_PRESSAO_COM_INDICADOR => (11, -6),
        DUAS_SAIDAS => (10, -5),
        COM_VISOR | PRESSOSTATO_DE_OLEO => (6, -5),
        DE_VAZAO | DE_VAZAO_DE_OLEO | VAZAO_E_VOLUME => (12, -8),
        _ => return None,
    })
}

#[cfg(test)]
mod tests;
