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
use crate::symbols::pneu::{
    alimentacao_oleo, atuadores_oleo, blocos, bloqueio_oleo, caudal_oleo, cilindro, giratorios,
    medida_oleo, medidores, musculos, proporcionais, sensores, vacuo,
};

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
    if let Some(svg) = crate::symbols::pneu::tratamento::svg(classe, pos) {
        return Some(svg);
    }
    if let Some(svg) = crate::symbols::pneu::bloqueio::svg(classe, pos) {
        return Some(svg);
    }
    if let Some(svg) = vacuo::svg(classe, pos).or_else(|| blocos::svg(classe, pos)) {
        return Some(svg);
    }
    if let Some(svg) = cilindro::svg_cilindro(classe, pos)
        .or_else(|| giratorios::svg(classe, pos))
        .or_else(|| musculos::svg(classe, pos))
        .or_else(|| medidores::svg(classe, pos))
        .or_else(|| alimentacao_oleo::svg(classe, pos))
        .or_else(|| bloqueio_oleo::svg(classe, pos))
        .or_else(|| caudal_oleo::svg(classe, pos))
        .or_else(|| atuadores_oleo::svg(classe, pos))
        .or_else(|| medida_oleo::svg(classe, pos))
        .or_else(|| sensores::svg(classe, pos))
        .or_else(|| proporcionais::svg(classe, pos))
    {
        return Some(svg);
    }
    if let Some(svg) = crate::symbols::pneu::regua::svg(classe) {
        return Some(svg);
    }
    if let Some(svg) = crate::symbols::pneu::instrumentos::svg(classe).or_else(|| svg_polo(classe))
    {
        return Some(svg);
    }
    if let Some(svg) = crate::symbols::pneu::valvulas_ar::svg_valvula_ar(classe) {
        return Some(svg);
    }
    let cat = catalogo_pic();
    let rec = por_nome(cat, &nome_pic(classe))?;
    let terms = terminais_para_conceito(classe, rec);
    let svg = svg_pic_cade_com_terminais(rec, None, &terms);
    Some((svg, terms))
}

/// Classe desenhada com uma posição contínua (cilindros e válvulas) durante a simulação.
fn classe_animada(classe: &str) -> bool {
    use crate::symbols::pneu::{hidraulica as h, valvulas_fixas};
    cilindro::tem_curso(classe)
        || classe == h::ACUMULADOR
        || classe == crate::symbols::pneu::tratamento::VALVULA_DE_PARTIDA
        || classe.starts_with("PVW")
        || matches!(
            classe,
            valvulas_fixas::IMAN | valvulas_fixas::AMPLIFICADOR | "PSG1"
        )
        || valvulas_fixas::DIRECIONAIS_DE_OLEO.contains(&classe)
        || crate::symbols::pneu::valvula::e_configuravel(classe)
}

/// Manómetros, reservatórios e medidores de vazão: durante a simulação mostram a leitura.
pub fn classe_manometro(classe: &str) -> bool {
    matches!(
        classe,
        medidores::MANOMETRO | medidores::DIFERENCIAL | crate::symbols::pneu::hidraulica::MANOMETRO
    ) || medidores::e_de_vazao(classe)
        || medida_oleo::tem_leitura(classe)
        || sensores::e_sensor(classe)
        || classe == alimentacao_oleo::DISTRIBUIDOR_COM_MANOMETRO
        || crate::symbols::pneu::tratamento::e_reservatorio(classe)
        || classe == crate::symbols::pneu::bloqueio::COM_MANOMETRO
}

/// O estado de um manómetro de ar com esta pressão (kPa), que abaixo da atmosfera é negativa.
pub fn estado_do_manometro(kpa: f64) -> u64 {
    (kpa.round() as i64).cast_unsigned()
}

/// Leitura de um manómetro (ar em MPa, óleo em bar) ou de um medidor de vazão.
pub fn leitura_manometro(classe: &str, kpa: u64) -> String {
    use crate::symbols::pneu::bloqueio;
    match classe {
        crate::symbols::pneu::hidraulica::MANOMETRO
        | alimentacao_oleo::DISTRIBUIDOR_COM_MANOMETRO => format!("{:.0}", kpa as f64 / 100.0),
        c if medidores::e_de_vazao(c) => medidores::texto_da_vazao(kpa),
        c if medida_oleo::tem_leitura(c) => medida_oleo::texto_da_leitura(c, kpa),
        bloqueio::COM_MANOMETRO => format!("{:.2}", bloqueio::kpa_do_estado(kpa) as f32 / 1000.0),
        // Aos centésimos, para um vácuo muito pequeno não sair «-0.00».
        _ => format!(
            "{:.2}",
            (kpa.cast_signed() as f64 / 10.0).round() / 100.0 + 0.0
        ),
    }
}

/// A folha e a exportação usam a mesma seta para o sentido em que um motor gira.
pub fn chave_ativa(classe: &str, sentido: i8) -> String {
    let motor = classe == crate::symbols::pneu::hidraulica::MOTOR || giratorios::e_motor(classe);
    if motor && sentido < 0 {
        format!("{classe}_reverse")
    } else {
        format!("{classe}_active")
    }
}

/// A chave, depois de guardar o desenho dela se ainda lá não estiver.
fn do_cache(chave: String, desenho: impl FnOnce() -> String) -> Option<String> {
    use crate::symbols::svg_symbol::{get_parsed_svg, parse_svg_content, register_parsed_svg};
    if get_parsed_svg(&chave).is_none() {
        register_parsed_svg(&chave, parse_svg_content(&desenho()).ok()?);
    }
    Some(chave)
}

/// Chave no cache de SVG do desenho de uma peça na posição `pos_permille`, gerado se faltar.
/// `None` se a classe não tiver posição contínua.
pub fn chave_animada(classe: &str, pos_permille: u64) -> Option<String> {
    use crate::symbols::pneu::valvulas_fixas;
    if let Some(chave) = crate::symbols::pneu::regua::a_mexer(classe, pos_permille) {
        return Some(chave);
    }
    if let Some((chave, desenho)) = crate::symbols::pneu::tratamento::estado(classe, pos_permille) {
        return do_cache(chave, desenho);
    }
    if let Some((chave, desenho)) = crate::symbols::pneu::bloqueio::estado(classe, pos_permille) {
        return do_cache(chave, desenho);
    }
    if let Some((chave, desenho)) = vacuo::estado(classe, pos_permille) {
        return do_cache(chave, desenho);
    }
    if let Some((chave, desenho)) = blocos::estado(classe, pos_permille) {
        return do_cache(chave, desenho);
    }
    if let Some((chave, desenho)) = medidores::estado(classe, pos_permille) {
        return do_cache(chave, desenho);
    }
    if let Some((chave, desenho)) = bloqueio_oleo::estado(classe, pos_permille) {
        return do_cache(chave, desenho);
    }
    if let Some((chave, desenho)) = caudal_oleo::estado(classe, pos_permille) {
        return do_cache(chave, desenho);
    }
    if let Some((chave, desenho)) = atuadores_oleo::estado(classe, pos_permille) {
        return do_cache(chave, desenho);
    }
    if let Some((chave, desenho)) = medida_oleo::estado(classe, pos_permille) {
        return do_cache(chave, desenho);
    }
    if let Some((chave, desenho)) = sensores::estado(classe, pos_permille) {
        return do_cache(chave, desenho);
    }
    if let Some((chave, desenho)) = proporcionais::estado(classe, pos_permille) {
        return do_cache(chave, desenho);
    }
    if let Some((chave, desenho)) = alimentacao_oleo::estado(classe, pos_permille) {
        return do_cache(chave, desenho);
    }
    if !classe_animada(classe) {
        return None;
    }
    let pos = if cilindro::tem_curso(classe) {
        cilindro::posicao_desenhada(pos_permille)
    } else if classe == valvulas_fixas::AMPLIFICADOR {
        // Leva a posição dos dois canais.
        pos_permille.min(1000)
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

/// Chave do desenho de uma peça com a simulação parada: o cilindro com o êmbolo onde vai começar,
/// e as outras em repouso ou atuadas, como a peça diz.
pub fn chave_parada(item: &crate::model::SchematicItem, slug: &str) -> String {
    use crate::symbols::pneu::valvulas_fixas;
    let variante = valvulas_fixas::desenho_da_peca(item, slug);
    if crate::symbols::pneu::regua::e_regua(item) {
        return variante.into_owned();
    }
    if variante != slug && !cilindro::e_cilindro(slug) {
        let pos = if item.symbol_state == Some('1') {
            1000
        } else {
            0
        };
        return chave_animada(&variante, pos).unwrap_or_else(|| slug.to_string());
    }
    let parado = crate::symbols::pneu::bloqueio::estado_parado(item, slug)
        .or_else(|| vacuo::estado_parado(item, slug))
        .or_else(|| blocos::estado_parado(item, slug))
        .or_else(|| bloqueio_oleo::estado_parado(item, slug));
    if let Some(chave) = parado.and_then(|n| chave_animada(slug, n)) {
        return chave;
    }
    if cilindro::tem_curso(slug) {
        let inicio = u64::from(cilindro::inicio_pm(item));
        let outro = inicio > 0 || variante != slug;
        if let Some(chave) = outro.then(|| chave_animada(&variante, inicio)).flatten() {
            return chave;
        }
    }
    let ativa = chave_ativa(slug, 0);
    let usa = item.symbol_state == Some('1')
        && crate::symbols::svg_symbol::get_parsed_svg(&ativa).is_some();
    if usa {
        ativa
    } else {
        slug.to_string()
    }
}

/// Canto da TAG em relação à âncora, em unidades de folha, ao lado do símbolo e fora dos tubos.
pub fn posicao_rotulo(item: &crate::model::SchematicItem) -> (i32, i32) {
    use crate::symbols::pneu::{bloqueio as b, hidraulica as h, tratamento as t};
    let slug = item.symbol_id_or_slug().unwrap_or_default();
    // Válvulas: por baixo, à esquerda dos bornes de baixo, fora dos tubos.
    if crate::symbols::pneu::valvula::ConfigValvula::de_codigo(slug).is_some() {
        return crate::model::transform_offset(-9, 12, item.orientation);
    }
    if let Some(x) = crate::symbols::pneu::valvulas_fixas::primeira_via(slug) {
        return crate::model::transform_offset(x - 9, 12, item.orientation);
    }
    let (x, y) = match slug {
        c if cilindro::e_cilindro(c) => cilindro::canto_da_tag(item, c),
        h::CILINDRO_DUPLO | h::CILINDRO_SIMPLES => (-2, -14),
        h::MOTOR => (4, 1),
        c if giratorios::e_motor(c) => (4, 1),
        // Por cima do corpo e da seta do giro.
        giratorios::ROTATIVO => (-4, -15),
        giratorios::ROTATIVO_COM_CARGA => (-7, -18),
        c if musculos::e_musculo(c) => musculos::canto_da_tag(c),
        medidores::DIFERENCIAL => (3, -7),
        medidores::INDICADOR => (4, -6),
        medidores::DE_VAZAO => (2, -11),
        medidores::DE_VAZAO_COM_VISOR => (2, -12),
        // Desenhos de `svg_editaveis`: à direita do corpo, fora da mola e dos bornes elétricos.
        h::BOMBA => (4, 6),
        h::LIMITADORA => (7, 3),
        h::REGULADORA_RETENCAO => (5, 3),
        h::REGULADORA => (3, 3),
        h::RETENCAO => (2, 3),
        h::RESERVATORIO => (5, 2),
        h::MANOMETRO | medidores::MANOMETRO => (4, -7),
        h::PRESSOSTATO | "PSW1" | "PEW" | b::VACUOSTATO => (6, -7),
        // Por cima do corpo, ou ao lado dele nas que têm vias por cima.
        c if c.starts_with(b::REGULADORA) || c.starts_with(b::RETENCAO) => (1, -6),
        b::BOCAL | b::ESTRANGULADORA | b::ORIFICIO | b::ORIFICIO_VARIAVEL => (1, -5),
        b::CONTADOR | b::TEMPORIZADOR_NF | b::TEMPORIZADOR_NA => (-14, -2),
        c if b::e_reguladora_de_pressao(c) || b::e_compensador(c) => (8, 1),
        b::SENSOR_DE_ANEL => (5, 3),
        // Por cima do corpo, longe dos tubos.
        vacuo::GERADOR_COM_SOPRO => (2, -19),
        c if vacuo::e_gerador(c) => (2, -7),
        vacuo::VENTOSA => (7, 5),
        vacuo::ECONOMIZADORA => (8, 5),
        c if blocos::e_comutada(c) => (-19, -3),
        c if blocos::e_temporizador(c) => (-28, -4),
        c if blocos::e_modulo_de_passo(c) => (2, -4),
        blocos::SEQUENCIADOR => (1, -9),
        blocos::BIMANUAL => (1, -4),
        blocos::SEGURANCA_5_2 => (-18, -4),
        blocos::SEGURANCA_3_2 => (-42, -4),
        h::ACUMULADOR => (3, -8),
        // Ao lado do corpo, ou por cima dele.
        t::COMPRESSOR | t::COMPRESSOR_VARIAVEL => (6, 7),
        t::RESERVATORIO => (4, -9),
        t::DISTRIBUIDOR => (28, -4),
        t::VALVULA_DE_PARTIDA => (1, -15),
        c => alimentacao_oleo::canto_da_tag(c)
            .or_else(|| bloqueio_oleo::canto_da_tag(c))
            .or_else(|| caudal_oleo::canto_da_tag(c))
            .or_else(|| atuadores_oleo::canto_da_tag(c))
            .or_else(|| medida_oleo::canto_da_tag(c))
            .or_else(|| sensores::canto_da_tag(c))
            .or_else(|| proporcionais::canto_da_tag(c))
            .unwrap_or((-6, -6)),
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
        "PSG1" => &["2", "1", "12"],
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
