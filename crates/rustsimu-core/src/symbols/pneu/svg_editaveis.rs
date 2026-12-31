//! Central hidráulica, válvulas de óleo e medição desenhadas em SVG editável
//! (`desenhos/hidraulica` e `sensores-medicao`).
//!
//! Os bornes saem dos círculos `qet-terminal` do ficheiro, em px (8 px = 1 u). As vias de ar e de
//! óleo têm o nome no próprio desenho (`data-name` e o texto em `Port_Names`). Os bornes elétricos
//! dos pressostatos e do conversor não têm texto: o nome vem das propriedades da peça
//! (`item.pins`, a começar nos nomes de [`nomes_eletricos`]), e é a folha que o escreve.

use super::{hidraulica as h, TerminalSimbolo};
use crate::model::transform_offset_f32;

macro_rules! svg {
    ($ficheiro:literal) => {
        include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/desenhos/", $ficheiro))
    };
}

/// Repouso e acionado de cada classe. As que só têm um estado repetem o ficheiro.
fn ficheiros(classe: &str) -> Option<(&'static str, &'static str)> {
    Some(match classe {
        h::RESERVATORIO => {
            let r = svg!("hidraulica/hydraulic_reservoir_rest.svg");
            (r, r)
        }
        h::BOMBA => (
            svg!("hidraulica/hydraulic_pump_rest.svg"),
            svg!("hidraulica/hydraulic_pump_act.svg"),
        ),
        h::ACUMULADOR => (
            svg!("hidraulica/hydraulic_accumulator_rest.svg"),
            svg!("hidraulica/hydraulic_accumulator_act.svg"),
        ),
        h::LIMITADORA => (
            svg!("hidraulica/hydraulic_pressure_relief_rest.svg"),
            svg!("hidraulica/hydraulic_pressure_relief_act.svg"),
        ),
        h::RETENCAO => (
            svg!("hidraulica/hydraulic_check_valve_rest.svg"),
            svg!("hidraulica/hydraulic_check_valve_act.svg"),
        ),
        h::REGULADORA => {
            let r = svg!("hidraulica/hydraulic_flow_control_rest.svg");
            (r, r)
        }
        h::REGULADORA_RETENCAO => (
            svg!("hidraulica/hydraulic_flow_control_check_rest.svg"),
            svg!("hidraulica/hydraulic_flow_control_check_act.svg"),
        ),
        "152841" => {
            let r = svg!("sensores-medicao/air_pressure_gauge_rest.svg");
            (r, r)
        }
        h::MANOMETRO => {
            let r = svg!("sensores-medicao/hydraulic_pressure_gauge_rest.svg");
            (r, r)
        }
        "PSW1" => (
            svg!("sensores-medicao/air_pressure_switch_rest.svg"),
            svg!("sensores-medicao/air_pressure_switch_act.svg"),
        ),
        h::PRESSOSTATO => (
            svg!("sensores-medicao/hydraulic_pressure_switch_rest.svg"),
            svg!("sensores-medicao/hydraulic_pressure_switch_act.svg"),
        ),
        super::bloqueio::VACUOSTATO => (
            svg!("sensores-medicao/air_vacuum_switch_rest.svg"),
            svg!("sensores-medicao/air_vacuum_switch_act.svg"),
        ),
        "PEW" => (
            svg!("sensores-medicao/pressure_electric_converter_rest.svg"),
            svg!("sensores-medicao/pressure_electric_converter_act.svg"),
        ),
        _ => return None,
    })
}

/// Vacuostatos nativos (`7576` NA e `7588` NF): bornes `+`, `-` e `Q` por cima, tomada de vácuo `1`
/// por baixo. Os nomes elétricos vêm das propriedades, como nas outras peças nativas.
pub const VACUOSTATO_NA_REPOUSO: &str = "desenhos/sensores-medicao/air_vacuum_switch_no_rest.svg";
pub const VACUOSTATO_NA_ATIVO: &str = "desenhos/sensores-medicao/air_vacuum_switch_no_act.svg";
pub const VACUOSTATO_NF_REPOUSO: &str = "desenhos/sensores-medicao/air_vacuum_switch_nc_rest.svg";
pub const VACUOSTATO_NF_ATIVO: &str = "desenhos/sensores-medicao/air_vacuum_switch_nc_act.svg";

/// Bornes de um vacuostato: `+`, `-` e `Q` (PNP) a 3 u uns dos outros por cima do corpo, e a
/// tomada de vácuo `1` na âncora. Os nomes ficam à direita de cada borne.
pub fn pinos_vacuostato() -> Vec<crate::model::symbol::SymbolPin> {
    [("+", -3, -9), ("-", 0, -9), ("Q", 3, -9), ("1", 0, 0)]
        .into_iter()
        .enumerate()
        .map(
            |(index, (default_label, x, y))| crate::model::symbol::SymbolPin {
                index,
                default_label,
                conn_pos: (x, y),
                // A tomada tem o nome abaixo do "V" da linha de vácuo.
                label_pos: (x + 1, if y == 0 { y } else { y - 1 }),
            },
        )
        .collect()
}

/// Bornes de um vacuostato que mudaram com a versão 6 da grelha: `+`, `-` e `Q` ficavam à
/// esquerda e à direita de uma caixa, sem tomada de vácuo.
pub const VACUOSTATO_V5: [(i32, i32); 3] = [(0, 0), (0, 12), (6, 6)];

/// O desenho de um vacuostato, embutido para a instalação não depender da pasta `Docs`.
pub fn vacuostato(caminho: &str) -> Option<&'static str> {
    Some(match caminho {
        VACUOSTATO_NA_REPOUSO => svg!("sensores-medicao/air_vacuum_switch_no_rest.svg"),
        VACUOSTATO_NA_ATIVO => svg!("sensores-medicao/air_vacuum_switch_no_act.svg"),
        VACUOSTATO_NF_REPOUSO => svg!("sensores-medicao/air_vacuum_switch_nc_rest.svg"),
        VACUOSTATO_NF_ATIVO => svg!("sensores-medicao/air_vacuum_switch_nc_act.svg"),
        _ => return None,
    })
}

/// Nomes de origem dos bornes elétricos, pela ordem em que aparecem no desenho.
pub fn nomes_eletricos(classe: &str) -> &'static [&'static str] {
    match classe {
        "PSW1" | super::bloqueio::VACUOSTATO => &["13", "14"],
        "PEW" => &["A1", "A2"],
        super::proporcionais::REGULADORA_DE_AR => &[super::proporcionais::SINAL],
        _ => &[],
    }
}

/// Manómetros: durante a simulação a leitura ocupa o lugar do ponteiro.
fn sem_ponteiro(svg: &str) -> String {
    let Some(inicio) = svg.find("<g id=\"Pointer\">") else {
        return svg.to_owned();
    };
    let fim = svg[inicio..]
        .find("</g>")
        .map_or(svg.len(), |i| inicio + i + 4);
    format!("{}{}", &svg[..inicio], &svg[fim..])
}

/// Onde fica a leitura de um manómetro ou de um reservatório, em unidades da folha a partir do
/// borne, com a peça nesta orientação.
pub fn centro_da_leitura(classe: &str, orientacao: i32) -> (f32, f32) {
    let (x, y) = match classe {
        super::tratamento::RESERVATORIO => (0.0, -6.0),
        super::tratamento::RESERVATORIO_DE_PASSAGEM => (6.0, 0.0),
        // Fora do mostrador, onde não cabe: por cima, ou ao lado se a peça estiver deitada.
        super::bloqueio::COM_MANOMETRO => match orientacao.rem_euclid(8) {
            1 | 3 | 6 | 7 => (-6.75, -3.4),
            _ => (-6.75, -1.6),
        },
        super::alimentacao_oleo::DISTRIBUIDOR_COM_MANOMETRO => (15.0, 4.0),
        c => (super::medidores::centro_da_leitura(c))
            .or_else(|| super::medida_oleo::centro_da_leitura(c))
            .unwrap_or((0.0, -4.5)),
    };
    transform_offset_f32(x, y, orientacao)
}

/// O que a peça mostra durante a simulação, cada texto com o sítio dele, em unidades da folha a
/// partir do borne. Só um sensor de duas tomadas tem mais do que um.
pub fn leituras(classe: &str, orientacao: i32, n: u64) -> Vec<((f32, f32), String)> {
    if let Some(lidas) = super::sensores::leituras(classe, orientacao, n) {
        return lidas;
    }
    let texto = super::symbols::leitura_manometro(classe, n);
    vec![(centro_da_leitura(classe, orientacao), texto)]
}

pub fn svg(classe: &str, pos: f64) -> Option<(String, Vec<TerminalSimbolo>)> {
    let (repouso, ativo) = ficheiros(classe)?;
    let acionado = pos >= 0.5;
    let svg = match classe {
        "152841" | h::MANOMETRO if acionado => sem_ponteiro(repouso),
        _ if acionado => ativo.to_owned(),
        _ => repouso.to_owned(),
    };
    let bornes = bornes(&svg, nomes_eletricos(classe));
    Some((svg, bornes))
}

/// Bornes do desenho, pela ordem do ficheiro, em unidades da folha.
pub(super) fn bornes(svg: &str, eletricos: &[&str]) -> Vec<TerminalSimbolo> {
    let mut eletricos = eletricos.iter();
    svg.split("<circle")
        .skip(1)
        .filter_map(|resto| {
            let tag = &resto[..resto.find('>')?];
            if !tag.contains("qet-terminal") {
                return None;
            }
            let atributo = |nome: &str| {
                let chave = format!(" {nome}=\"");
                let i = tag.find(&chave)? + chave.len();
                Some(&tag[i..i + tag[i..].find('"')?])
            };
            let px = |nome: &str| atributo(nome).and_then(|v| v.parse::<f64>().ok());
            let (x, y) = (px("cx")?, px("cy")?);
            debug_assert!(x % 24.0 == 0.0 && y % 24.0 == 0.0, "borne fora da grelha");
            let nome = match atributo("data-kind") {
                Some("electric") => eletricos.next().copied().unwrap_or_default().to_string(),
                _ => atributo("data-name").unwrap_or_default().to_string(),
            };
            Some(TerminalSimbolo {
                nome,
                x: (x / 8.0).round() as i32,
                y: (y / 8.0).round() as i32,
            })
        })
        .collect()
}

/// Os bornes elétricos de uma peça de fluidos ou de um instrumento: índice, nome de origem e canto
/// do nome, em unidades a partir da âncora, sem rotação.
fn eletricos(classe: &str) -> Vec<(usize, &'static str, (i32, i32))> {
    let instrumento = super::instrumentos::nomes(classe);
    if !instrumento.is_empty() {
        return (instrumento.iter().enumerate())
            .map(|(i, &(nome, canto))| (i, nome, canto))
            .collect();
    }
    let nomes = nomes_eletricos(classe);
    if nomes.is_empty() {
        return Vec::new();
    }
    let todos = svg(classe, 0.0).or_else(|| super::proporcionais::svg(classe, 0.0));
    let todos = todos.map_or(Vec::new(), |(_, bornes)| bornes);
    (todos.into_iter().enumerate())
        .filter_map(|(i, b)| {
            let nome = nomes.iter().find(|n| **n == b.nome)?;
            Some((i, *nome, (b.x + 1, b.y - 1)))
        })
        .collect()
}

/// O que [`eletricos`] diz, com o nome das propriedades quando ele lá está.
pub fn rotulos_eletricos(classe: &str, pins: &[String; 9]) -> Vec<(usize, String, (i32, i32))> {
    (eletricos(classe).into_iter())
        .map(|(i, nome, canto)| {
            let proprio = pins.get(i).map(|p| p.trim()).filter(|p| !p.is_empty());
            (i, proprio.unwrap_or(nome).to_string(), canto)
        })
        .collect()
}

/// Bornes elétricos cujo nome se edita nas propriedades: índice e nome de origem.
pub fn bornes_editaveis(item: &crate::model::SchematicItem) -> Vec<(usize, &'static str)> {
    let classe = crate::symbols::pneu::classe::fluidsim_class_of(item);
    (classe.map_or(Vec::new(), |c| eletricos(&c)).into_iter())
        .map(|(i, nome, _)| (i, nome))
        .collect()
}

/// Como [`rotulos_eletricos`], para uma peça da folha: só os bornes visíveis, com o canto do nome
/// em unidades a partir da âncora, sem rotação (a folha pede-o a `labels::fluid_pin_labels`).
pub fn rotulos_eletricos_da_peca(item: &crate::model::SchematicItem) -> Vec<(String, (i32, i32))> {
    let Some(classe) = crate::symbols::pneu::classe::fluidsim_class_of(item) else {
        return Vec::new();
    };
    rotulos_eletricos(&classe, &item.pins)
        .into_iter()
        .filter(|(i, _, _)| item.pin_visibility.get(*i).copied().unwrap_or(1) == 1)
        .map(|(_, nome, canto)| (nome, canto))
        .collect()
}

#[cfg(test)]
mod tests;
