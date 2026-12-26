//! O SVG de cada peça de ar ou de óleo, com os bornes na nossa grelha.
//!
//! SVG em espaço de **pixels a 300 DPI** (`GRID_MODULE_PX_300DPI` = 48), com
//! `data-generator="cade2svg"` e bornes `class="qet-terminal"`. O canvas aplica
//! escala 0.125 (48 px → 6 unidades de grade).
//!
//! [`TerminalSimbolo`] usa **unidades de grade** (`GRID_MODULE_UNITS` = 6),
//! iguais a `SymbolDef.pins` / `world_pins`.

mod pic;

use std::sync::OnceLock;

use ct_parser::escala::{nome_pic, por_nome, terminais};
use ct_parser::pic::{parse_pic_bin, Registro, PIC_BIN, UN_POR_GRADE};

use crate::model::{GRID_MODULE_PX_300DPI, GRID_MODULE_UNITS, TERMINAL_RADIUS_PX_300DPI};

pub use pic::svg_pic_cade_com_terminais;

static PIC: OnceLock<Vec<Registro>> = OnceLock::new();

/// Catálogo `PIC.BIN` embutido.
pub fn catalogo_pic() -> &'static [Registro] {
    PIC.get_or_init(|| parse_pic_bin(PIC_BIN).expect("PIC.BIN embutido deve decodificar"))
}

/// FluidSIM unidades → px a 300 DPI.
#[inline]
fn un_para_px(u: f64) -> f64 {
    u * f64::from(GRID_MODULE_PX_300DPI) / UN_POR_GRADE
}

/// px → unidades de grade do canvas (múltiplos de [`GRID_MODULE_UNITS`]).
#[inline]
fn px_para_world(px: f64) -> i32 {
    let g = f64::from(GRID_MODULE_UNITS);
    let world = px * g / f64::from(GRID_MODULE_PX_300DPI);
    (world / g).round() as i32 * GRID_MODULE_UNITS as i32
}

/// Snap de coordenada SVG (px @300 DPI) ao módulo de 48 px da padronização.
#[inline]
fn snap_svg_px(px: f64) -> f64 {
    let g = f64::from(GRID_MODULE_PX_300DPI);
    (px / g).round() * g
}

/// Coords do adaptador (múltiplos de 24 px) → unidades de grade (múltiplos de 3).
#[inline]
pub fn px_adaptador_para_world(px: i32) -> i32 {
    px * GRID_MODULE_UNITS as i32 / GRID_MODULE_PX_300DPI as i32
}

#[derive(Debug, Clone, PartialEq)]
pub struct TerminalSimbolo {
    pub nome: String,
    /// Offset em unidades de grade, relativo à âncora.
    pub x: i32,
    pub y: i32,
}

/// SVG (cade2svg) + bornes em unidades de grade.
pub fn svg_v1_classe(classe: &str, acionado: bool) -> Option<(String, Vec<TerminalSimbolo>)> {
    let pos = if acionado { 1.0 } else { 0.0 };
    svg_v1_classe_pos(classe, pos)
}

/// Como [`svg_v1_classe`], com posição contínua do êmbolo (`pos ∈ [0, 1]`).
pub fn svg_v1_classe_pos(classe: &str, pos: f64) -> Option<(String, Vec<TerminalSimbolo>)> {
    let pos = pos.clamp(0.0, 1.0);
    if crate::symbols::pneu::valvula::e_configuravel(classe) {
        return crate::symbols::pneu::valvula::svg(classe, pos >= 0.5);
    }
    if let Some(svg) = crate::symbols::pneu::hidraulica::svg_hidraulico(classe, pos) {
        return Some(svg);
    }
    if let Some(svg) = crate::symbols::pneu::svg_editaveis::svg(classe, pos) {
        return Some(svg);
    }
    if let Some(svg) = crate::symbols::pneu::cilindro::svg_cilindro(classe, pos) {
        return Some(svg);
    }
    if let Some(svg) = crate::symbols::pneu::instrumentos::svg(classe).or_else(|| svg_polo(classe))
    {
        return Some(svg);
    }
    if let Some(svg) = crate::symbols::pneu::valvulas_ar::svg_valvula_ar(classe, pos) {
        return Some(svg);
    }
    let cat = catalogo_pic();
    let rec = por_nome(cat, &nome_pic(classe))?;
    let terms = terminais_para_conceito(classe, rec);
    let haste = (classe == "152841").then_some(pos);
    let svg = svg_pic_cade_com_terminais(rec, haste, &terms);
    Some((svg, terms))
}

/// Classe desenhada com uma posição contínua (cilindros e válvulas) durante a simulação.
fn classe_animada(classe: &str) -> bool {
    use crate::symbols::pneu::hidraulica as h;
    matches!(
        classe,
        "PAL1" | "PAL2" | h::CILINDRO_DUPLO | h::CILINDRO_SIMPLES | h::ACUMULADOR
    ) || classe.starts_with("PVW")
        || classe.starts_with("HV4")
        || crate::symbols::pneu::valvula::e_configuravel(classe)
        || crate::symbols::pneu::valvulas_ar::animada(classe)
}

/// Manómetros: durante a simulação mostram a leitura no lugar do ponteiro.
pub fn classe_manometro(classe: &str) -> bool {
    matches!(
        classe,
        "152841" | crate::symbols::pneu::hidraulica::MANOMETRO
    )
}

/// Leitura de um manómetro: ar em MPa, óleo em bar.
pub fn leitura_manometro(classe: &str, kpa: u64) -> String {
    if classe == crate::symbols::pneu::hidraulica::MANOMETRO {
        format!("{:.0}", kpa as f64 / 100.0)
    } else {
        format!("{:.2}", kpa as f32 / 1000.0)
    }
}

/// A folha e a exportação usam a mesma seta para o sentido calculado pelo motor de óleo.
pub fn chave_ativa(classe: &str, sentido: i8) -> String {
    if classe == crate::symbols::pneu::hidraulica::MOTOR && sentido < 0 {
        format!("{classe}_reverse")
    } else {
        format!("{classe}_active")
    }
}

/// Chave no cache de SVG do desenho de uma peça na posição `pos_permille`, gerado se faltar.
/// `None` se a classe não tiver posição contínua.
pub fn chave_animada(classe: &str, pos_permille: u64) -> Option<String> {
    if !classe_animada(classe) {
        return None;
    }
    let pos = if crate::symbols::pneu::cilindro::e_cilindro(classe) {
        crate::symbols::pneu::cilindro::posicao_desenhada(pos_permille)
    } else {
        (pos_permille.min(1000) / 20) * 20
    };
    if crate::symbols::pneu::valvula::e_configuravel(classe) {
        let chave = format!("{classe}_q{pos}");
        crate::symbols::svg_symbol::get_parsed_svg(&chave)?;
        return Some(chave);
    }
    let chave = format!("{classe}_p{pos}");
    if crate::symbols::svg_symbol::get_parsed_svg(&chave).is_none() {
        let (svg, _) = svg_v1_classe_pos(classe, pos as f64 / 1000.0)?;
        let parsed = crate::symbols::svg_symbol::parse_svg_content(&svg).ok()?;
        crate::symbols::svg_symbol::register_parsed_svg(&chave, parsed);
    }
    Some(chave)
}

/// Canto da TAG em relação à âncora, em unidades de folha, ao lado do símbolo e fora dos tubos.
pub fn posicao_rotulo(item: &crate::model::SchematicItem) -> (i32, i32) {
    use crate::symbols::pneu::hidraulica as h;
    let slug = item.symbol_id_or_slug().unwrap_or_default();
    // Válvulas: por baixo, à esquerda dos bornes de baixo, fora dos tubos.
    if crate::symbols::pneu::valvula::ConfigValvula::de_codigo(slug).is_some() {
        return crate::model::transform_offset(-9, 12, item.orientation);
    }
    if let Some(x) = crate::symbols::pneu::valvulas_fixas::primeira_via(slug) {
        return crate::model::transform_offset(x - 9, 12, item.orientation);
    }
    let (x, y) = match slug {
        "PVS4" => (1, -5),
        h::CILINDRO_DUPLO | h::CILINDRO_SIMPLES | "PAL1" | "PAL2" => (-2, -14),
        h::MOTOR | "PAR2" => (4, 1),
        // Desenhos de `svg_editaveis`: à direita do corpo, fora da mola e dos bornes elétricos.
        h::BOMBA => (4, 6),
        h::LIMITADORA => (7, 3),
        h::REGULADORA_RETENCAO => (5, 3),
        h::REGULADORA => (3, 3),
        h::RETENCAO => (2, 3),
        h::RESERVATORIO => (5, 2),
        h::MANOMETRO | "152841" => (4, -7),
        h::PRESSOSTATO | "PSW1" | "PEW" => (6, -7),
        h::ACUMULADOR => (3, -8),
        _ => return (-6, -6),
    };
    crate::model::transform_offset(x, y, item.orientation)
}

/// TAG a desenhar junto da peça, com os solenoides ou o motor a que está ligada.
pub fn rotulo_com_vinculos(item: &crate::model::SchematicItem) -> String {
    let tem_vinculo = crate::symbols::pneu::classe::fluidsim_class_of(item)
        .is_some_and(|c| crate::symbols::pneu::vinculos_da_classe(&c).is_some());
    let vinculos: Vec<&str> = if tem_vinculo {
        item.fluid_links()
            .into_iter()
            .filter(|v| !v.is_empty())
            .collect()
    } else {
        Vec::new()
    };
    if vinculos.is_empty() {
        item.tag.clone()
    } else {
        format!("{} ({})", item.tag, vinculos.join(", "))
    }
}

/// Os polos de 24 V e 0 V de projetos antigos: hoje são as alimentações 3008 e 3009.
fn svg_polo(classe: &str) -> Option<(String, Vec<TerminalSimbolo>)> {
    let sinal = match classe {
        "pol1" => "0",
        "pol2" => "+",
        _ => return None,
    };
    let raio = TERMINAL_RADIUS_PX_300DPI;
    let svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" data-generator="cade2svg" data-standard="48px" viewBox="-10 -10 20 20" width="20" height="20">
  <g fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
    <rect x="-5" y="-3" width="9" height="6"/>
    <text x="0" y="4" text-anchor="middle" font-size="14" fill="black" stroke="none">{sinal}</text>
    <circle class="qet-terminal" cx="0" cy="0" r="{raio}" fill="black" stroke="none"/>
  </g>
</svg>
"##
    );
    let borne = TerminalSimbolo {
        nome: "1".into(),
        x: 0,
        y: 0,
    };
    Some((svg, vec![borne]))
}

/// Número ISO 5599 de um borne `gateN` do FluidSIM, que numera pela posição no desenho: primeiro
/// as saídas, depois a alimentação e por fim os comandos. Os escapes não têm borne.
fn borne_iso(classe: &str, gate: u32) -> Option<&'static str> {
    let nomes: &[&str] = match classe {
        "PVWP3" | "PVWP4" | "PVWE3" => &["4", "2", "1", "14", "12"],
        "PVG2" | "PVG3" | "PSG1" => &["2", "1", "12"],
        c if c.starts_with("PVW") => &["2", "1", "12"],
        _ => return None,
    };
    nomes.get((gate as usize).checked_sub(1)?).copied()
}

fn terminais_para_conceito(classe: &str, rec: &Registro) -> Vec<TerminalSimbolo> {
    let pins = crate::symbols::dictionary::global_concept_dictionary()
        .get_by_fluidsim_class(classe)
        .map(|c| c.canonical_pins.clone())
        .unwrap_or_default();
    let g = GRID_MODULE_UNITS as i32;
    let mut terms = terminais(rec);
    terms.sort_by_key(|t| t.numero);
    if terms.is_empty() {
        return pins
            .iter()
            .enumerate()
            .map(|(i, nome)| {
                let n = pins.len() as i32;
                let dx = (i as i32 - (n - 1) / 2) * g;
                TerminalSimbolo {
                    nome: nome.clone(),
                    x: dx,
                    y: 0,
                }
            })
            .collect();
    }
    let mut out = Vec::new();
    for t in &terms {
        let nome = borne_iso(classe, t.numero)
            .map(str::to_string)
            .or_else(|| pins.get((t.numero as usize).saturating_sub(1)).cloned())
            .unwrap_or_else(|| t.numero.to_string());
        // O solenoide liga-se pela TAG: o ponto de comando do desenho não é uma via de ar.
        if classe.starts_with("PVWE") && matches!(nome.as_str(), "12" | "14") {
            continue;
        }
        out.push(TerminalSimbolo {
            nome,
            x: px_para_world(t.x_px()),
            y: px_para_world(t.y_px()),
        });
    }
    if classe.starts_with("PVW") {
        for nome in &pins {
            if (*nome == "A1" || *nome == "A2") && !out.iter().any(|t| t.nome == *nome) {
                let dx = if *nome == "A1" { -g } else { g };
                out.push(TerminalSimbolo {
                    nome: nome.clone(),
                    x: dx,
                    y: -2 * g,
                });
            }
        }
    }
    out
}

#[cfg(test)]
mod tests;
