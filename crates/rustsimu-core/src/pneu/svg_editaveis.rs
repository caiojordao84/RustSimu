//! Central hidráulica, válvulas de óleo e medição desenhadas em SVG editável
//! (`Docs/Estilo-Valvulas-SVG/hidraulica` e `sensores-medicao`).
//!
//! Os bornes saem dos círculos `qet-terminal` do ficheiro, em px (8 px = 1 u). As vias de ar e de
//! óleo têm o nome no próprio desenho (`data-name` e o texto em `Port_Names`). Os bornes elétricos
//! dos pressostatos e do conversor não têm texto: o nome vem das propriedades da peça
//! (`item.pins`, a começar nos nomes de [`nomes_eletricos`]), e é a folha que o escreve.

use super::{hidraulica as h, TerminalSimbolo};

macro_rules! svg {
    ($ficheiro:literal) => {
        include_str!(concat!("../../../../Docs/Estilo-Valvulas-SVG/", $ficheiro))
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
        "PEW" => (
            svg!("sensores-medicao/pressure_electric_converter_rest.svg"),
            svg!("sensores-medicao/pressure_electric_converter_act.svg"),
        ),
        _ => return None,
    })
}

/// Vacuostatos nativos (`7576` NA e `7588` NF): bornes `+`, `-` e `Q` por cima, tomada de vácuo `1`
/// por baixo. Os nomes elétricos vêm das propriedades, como nas outras peças nativas.
pub const VACUOSTATO_NA_REPOUSO: &str =
    "Docs/Estilo-Valvulas-SVG/sensores-medicao/air_vacuum_switch_no_rest.svg";
pub const VACUOSTATO_NA_ATIVO: &str =
    "Docs/Estilo-Valvulas-SVG/sensores-medicao/air_vacuum_switch_no_act.svg";
pub const VACUOSTATO_NF_REPOUSO: &str =
    "Docs/Estilo-Valvulas-SVG/sensores-medicao/air_vacuum_switch_nc_rest.svg";
pub const VACUOSTATO_NF_ATIVO: &str =
    "Docs/Estilo-Valvulas-SVG/sensores-medicao/air_vacuum_switch_nc_act.svg";

/// Bornes de um vacuostato: `+`, `-` e `Q` (PNP) a 3 u uns dos outros por cima do corpo, e a
/// tomada de vácuo `1` na âncora. Os nomes ficam à direita de cada borne.
pub fn pinos_vacuostato() -> Vec<crate::symbols::SymbolPin> {
    [("+", -3, -9), ("-", 0, -9), ("Q", 3, -9), ("1", 0, 0)]
        .into_iter()
        .enumerate()
        .map(|(index, (default_label, x, y))| crate::symbols::SymbolPin {
            index,
            default_label,
            conn_pos: (x, y),
            // A tomada tem o nome abaixo do "V" da linha de vácuo.
            label_pos: (x + 1, if y == 0 { y } else { y - 1 }),
        })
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
        "PSW1" => &["13", "14"],
        "PEW" => &["A1", "A2"],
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

/// Centro do visor de um manómetro, em unidades a partir do borne.
pub const CENTRO_MANOMETRO: (f32, f32) = (0.0, -4.5);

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
fn bornes(svg: &str, eletricos: &[&str]) -> Vec<TerminalSimbolo> {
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

/// Bornes elétricos de uma peça de fluidos desenhada aqui: índice do borne, nome a escrever (o das
/// propriedades, ou o de origem) e canto do nome, em unidades a partir da âncora, sem rotação.
pub fn rotulos_eletricos(classe: &str, pins: &[String; 9]) -> Vec<(usize, String, (i32, i32))> {
    let nomes = nomes_eletricos(classe);
    if nomes.is_empty() {
        return Vec::new();
    }
    let Some((repouso, _)) = ficheiros(classe) else {
        return Vec::new();
    };
    bornes(repouso, nomes)
        .into_iter()
        .enumerate()
        .filter(|(_, b)| nomes.contains(&b.nome.as_str()))
        .map(|(i, b)| {
            let proprio = pins.get(i).map(|p| p.trim()).filter(|p| !p.is_empty());
            let nome = proprio.unwrap_or(&b.nome).to_string();
            (i, nome, (b.x + 1, b.y - 1))
        })
        .collect()
}

/// Bornes elétricos cujo nome se edita nas propriedades: índice e nome de origem.
pub fn bornes_editaveis(item: &crate::model::SchematicItem) -> Vec<(usize, &'static str)> {
    let Some(classe) = crate::sim::fluids::fluidsim_class_of(item) else {
        return Vec::new();
    };
    let nomes = nomes_eletricos(&classe);
    let Some((repouso, _)) = ficheiros(&classe) else {
        return Vec::new();
    };
    bornes(repouso, nomes)
        .into_iter()
        .enumerate()
        .filter_map(|(i, b)| Some((i, *nomes.iter().find(|n| **n == b.nome)?)))
        .collect()
}

/// Como [`rotulos_eletricos`], para uma peça da folha: só os bornes visíveis, com o canto do nome
/// já rodado e em coordenadas da folha.
pub fn rotulos_eletricos_da_peca(item: &crate::model::SchematicItem) -> Vec<(String, (i32, i32))> {
    let Some(classe) = crate::sim::fluids::fluidsim_class_of(item) else {
        return Vec::new();
    };
    rotulos_eletricos(&classe, &item.pins)
        .into_iter()
        .filter(|(i, _, _)| item.pin_visibility.get(*i).copied().unwrap_or(1) == 1)
        .map(|(_, nome, (x, y))| {
            let (dx, dy) = crate::model::transform_offset(x, y, item.orientation);
            (nome, (item.x1 + dx, item.y1 + dy))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bornes_saem_do_desenho() {
        let (_, b) = svg(h::BOMBA, 0.0).unwrap();
        let b: Vec<_> = b.iter().map(|t| (t.nome.as_str(), t.x, t.y)).collect();
        assert_eq!(b, [("P", 0, 0), ("S", 0, 9)]);
        let (_, b) = svg("PSW1", 1.0).unwrap();
        let b: Vec<_> = b.iter().map(|t| (t.nome.as_str(), t.x, t.y)).collect();
        assert_eq!(b, [("1", 0, 0), ("13", -3, -9), ("14", 3, -9)]);
    }

    #[test]
    fn manometro_em_simulacao_nao_tem_ponteiro() {
        let (repouso, _) = svg("152841", 0.0).unwrap();
        let (leitura, _) = svg("152841", 1.0).unwrap();
        assert!(repouso.contains("Pointer"));
        assert!(!leitura.contains("Pointer"));
    }

    #[test]
    fn nomes_eletricos_vem_das_propriedades() {
        let mut pins: [String; 9] = Default::default();
        pins[1] = "23".into();
        let r = rotulos_eletricos("PSW1", &pins);
        assert_eq!(r[0], (1, "23".to_string(), (-2, -10)));
        assert_eq!(r[1], (2, "14".to_string(), (4, -10)));
    }
}
