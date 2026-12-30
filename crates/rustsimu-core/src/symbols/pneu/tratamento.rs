//! Compressores, reservatórios e o tratamento do ar: as peças, as vias e o desenho de cada estado.
//!
//! Os desenhos são os ficheiros de `desenhos/fontes-ar`. Nos que só mudam numa parte (a gaveta da
//! válvula de partida e os engates do distribuidor) há um só ficheiro, e a parte muda-se aqui.

use crate::symbols::canonical::CanonicalKind;
use crate::symbols::dictionary::{CanonicalConcept, SimulationDomain};
use crate::symbols::pneu::symbols::TerminalSimbolo;

pub const FONTE: &str = "PPE1";
pub const COMPRESSOR: &str = "ACOMP";
pub const COMPRESSOR_VARIAVEL: &str = "ACOMV";
pub const UNIDADE: &str = "PRV";
pub const UNIDADE_SIMPLES: &str = "PPE2";
pub const VALVULA_DE_PARTIDA: &str = "AARPR";
pub const DISTRIBUIDOR: &str = "ACOLE";
pub const RESERVATORIO: &str = "ADEP1";
pub const RESERVATORIO_DE_PASSAGEM: &str = "ADEP2";
pub const FILTRO: &str = "AFILT";
pub const FILTRO_MANUAL: &str = "AFILM";
pub const FILTRO_AUTOMATICO: &str = "AFILA";
pub const SEPARADOR_MANUAL: &str = "APURM";
pub const SEPARADOR_AUTOMATICO: &str = "APURA";
pub const LUBRIFICADOR: &str = "ALUBR";
pub const RESFRIADOR: &str = "AARRF";
pub const SECADOR: &str = "ASECA";

/// Quantas saídas tem o distribuidor.
pub const SAIDAS: usize = 8;

/// As peças só nossas: classe, conceito, vias, nome em português e em inglês. A fonte e as duas
/// unidades de conservação têm o conceito em `fluidsim_kb`.
type Peca = (
    &'static str,
    &'static str,
    &'static [&'static str],
    [&'static str; 2],
);

const PECAS: &[Peca] = &[
    (
        COMPRESSOR,
        "pneu.compressor",
        &["2", "1"],
        ["Compressor", "Compressor"],
    ),
    (
        COMPRESSOR_VARIAVEL,
        "pneu.compressor.variable",
        &["2", "1"],
        ["Compressor de vazão variável", "Variable compressor"],
    ),
    (
        VALVULA_DE_PARTIDA,
        "pneu.startup.unit",
        &["1", "2"],
        [
            "Válvula de partida com filtro e reguladora",
            "Start-up valve with filter regulator",
        ],
    ),
    (
        DISTRIBUIDOR,
        "pneu.manifold",
        &["1", "2.1", "2.2", "2.3", "2.4", "2.5", "2.6", "2.7", "2.8"],
        ["Distribuidor de ar de 8 saídas", "8-outlet air manifold"],
    ),
    (
        RESERVATORIO,
        "pneu.reservoir",
        &["1"],
        ["Reservatório de ar", "Air reservoir"],
    ),
    (
        RESERVATORIO_DE_PASSAGEM,
        "pneu.reservoir.inline",
        &["1", "2"],
        ["Reservatório de ar de passagem", "In-line air reservoir"],
    ),
    (
        FILTRO,
        "pneu.filter",
        &["1", "2"],
        ["Filtro de ar", "Air filter"],
    ),
    (
        FILTRO_MANUAL,
        "pneu.filter.drain.manual",
        &["1", "2", "D"],
        ["Filtro com dreno manual", "Filter with manual drain"],
    ),
    (
        FILTRO_AUTOMATICO,
        "pneu.filter.drain.automatic",
        &["1", "2", "D"],
        ["Filtro com dreno automático", "Filter with automatic drain"],
    ),
    (
        SEPARADOR_MANUAL,
        "pneu.separator.drain.manual",
        &["1", "2", "D"],
        [
            "Separador de água com dreno manual",
            "Water separator with manual drain",
        ],
    ),
    (
        SEPARADOR_AUTOMATICO,
        "pneu.separator.drain.automatic",
        &["1", "2", "D"],
        [
            "Separador de água com dreno automático",
            "Water separator with automatic drain",
        ],
    ),
    (
        LUBRIFICADOR,
        "pneu.lubricator",
        &["1", "2"],
        ["Lubrificador", "Lubricator"],
    ),
    (
        RESFRIADOR,
        "pneu.cooler",
        &["1", "2"],
        ["Resfriador de ar", "Air cooler"],
    ),
    (
        SECADOR,
        "pneu.dryer",
        &["1", "2"],
        ["Secador de ar", "Air dryer"],
    ),
];

/// As peças desta família, pela ordem da biblioteca.
pub const CLASSES: &[&str] = &[
    COMPRESSOR,
    COMPRESSOR_VARIAVEL,
    UNIDADE_SIMPLES,
    VALVULA_DE_PARTIDA,
    DISTRIBUIDOR,
    RESERVATORIO,
    RESERVATORIO_DE_PASSAGEM,
    FILTRO,
    FILTRO_MANUAL,
    FILTRO_AUTOMATICO,
    SEPARADOR_MANUAL,
    SEPARADOR_AUTOMATICO,
    LUBRIFICADOR,
    RESFRIADOR,
    SECADOR,
];

pub(crate) fn conceitos() -> impl Iterator<Item = CanonicalConcept> {
    PECAS
        .iter()
        .map(|(classe, id, vias, [pt, en])| CanonicalConcept {
            concept_id: (*id).into(),
            domain: SimulationDomain::Pneumatic,
            kind: CanonicalKind::PneumaticSource,
            contact_form: None,
            coil_behavior: None,
            poles: vias.len() as u8,
            default_symbol_id: None,
            variant_symbol_ids: Vec::new(),
            default_tag_prefix: "-Z".into(),
            canonical_pins: vias.iter().map(|v| (*v).to_string()).collect(),
            name_pt: (*pt).into(),
            name_en: (*en).into(),
            cade_tipo: None,
            qet_primary_path: None,
            qet_aliases: Vec::new(),
            fluidsim_class: Some((*classe).into()),
            simular: true,
        })
}

/// O reservatório dos `.ct`, com uma ou com as duas vias em uso.
pub const RESERVATORIO_DO_CT: &str = "AccPneu2";

/// As nossas peças em que uma classe do `.ct` pode entrar, quando não é a do mesmo nome.
pub fn da_classe_do_ct(classe: &str) -> &'static [&'static str] {
    match classe {
        RESERVATORIO_DO_CT => &[RESERVATORIO, RESERVATORIO_DE_PASSAGEM],
        _ => &[],
    }
}

pub fn e_compressor(classe: &str) -> bool {
    matches!(classe, COMPRESSOR | COMPRESSOR_VARIAVEL)
}

/// Mostra a pressão dentro do corpo durante a simulação.
pub fn e_reservatorio(classe: &str) -> bool {
    matches!(classe, RESERVATORIO | RESERVATORIO_DE_PASSAGEM)
}

/// As que têm um dreno que se abre carregando na peça.
pub fn dreno_manual(classe: &str) -> bool {
    matches!(
        classe,
        UNIDADE | UNIDADE_SIMPLES | FILTRO_MANUAL | SEPARADOR_MANUAL
    )
}

pub fn dreno_automatico(classe: &str) -> bool {
    matches!(classe, FILTRO_AUTOMATICO | SEPARADOR_AUTOMATICO)
}

/// Uma via que pode ficar sem tubo: um compressor aspira da atmosfera, um dreno despeja nela e uma
/// saída do distribuidor fecha-se.
pub fn via_opcional(classe: &str, via: &str) -> bool {
    match classe {
        c if e_compressor(c) => via == "1",
        DISTRIBUIDOR => via.starts_with("2."),
        _ => via == "D",
    }
}

macro_rules! desenhos {
    ($($nome:literal),+) => {
        &[$(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/desenhos/fontes-ar/",
            $nome,
            ".svg"
        ))),+]
    };
}

/// Os desenhos de cada estado: em repouso, com água no copo e com o dreno aberto; ou em repouso e a
/// trabalhar; ou um só.
fn estados(classe: &str) -> Option<&'static [&'static str]> {
    Some(match classe {
        COMPRESSOR => desenhos!("air_compressor_rest", "air_compressor_act"),
        COMPRESSOR_VARIAVEL => {
            desenhos!(
                "air_compressor_variable_rest",
                "air_compressor_variable_act"
            )
        }
        UNIDADE => desenhos!(
            "air_service_unit_rest",
            "air_service_unit_water",
            "air_service_unit_act"
        ),
        UNIDADE_SIMPLES => desenhos!(
            "air_service_unit_simplified_rest",
            "air_service_unit_simplified_act"
        ),
        VALVULA_DE_PARTIDA => desenhos!("air_startup_unit"),
        DISTRIBUIDOR => desenhos!("air_manifold"),
        RESERVATORIO => desenhos!("air_reservoir"),
        RESERVATORIO_DE_PASSAGEM => desenhos!("air_reservoir_inline"),
        FILTRO => desenhos!("air_filter"),
        FILTRO_MANUAL => desenhos!(
            "air_filter_manual_drain_rest",
            "air_filter_manual_drain_water",
            "air_filter_manual_drain_act"
        ),
        FILTRO_AUTOMATICO => desenhos!(
            "air_filter_automatic_drain_rest",
            "air_filter_automatic_drain_water",
            "air_filter_automatic_drain_act"
        ),
        SEPARADOR_MANUAL => desenhos!(
            "air_drain_manual_rest",
            "air_drain_manual_water",
            "air_drain_manual_act"
        ),
        SEPARADOR_AUTOMATICO => desenhos!(
            "air_drain_automatic_rest",
            "air_drain_automatic_water",
            "air_drain_automatic_act"
        ),
        LUBRIFICADOR => desenhos!("air_lubricator_rest", "air_lubricator_act"),
        RESFRIADOR => desenhos!("air_cooler"),
        SECADOR => desenhos!("air_dryer"),
        _ => return None,
    })
}

/// O curso da gaveta da válvula de partida (px).
const CURSO_DA_GAVETA: f64 = 48.0;

/// O desenho com a peça a `pos` do estado de trabalho (de 0 a 1), e as vias dela.
pub fn svg(classe: &str, pos: f64) -> Option<(String, Vec<TerminalSimbolo>)> {
    let estados = estados(classe)?;
    let svg = match classe {
        VALVULA_DE_PARTIDA => com_a_gaveta_em(estados[0], pos * CURSO_DA_GAVETA),
        DISTRIBUIDOR => com_engates_abertos(estados[0], if pos >= 0.5 { u64::MAX } else { 0 }),
        _ => estados[(pos * (estados.len() - 1) as f64).round() as usize].to_owned(),
    };
    let bornes = super::svg_editaveis::bornes(&svg, &[]);
    Some((svg, bornes))
}

/// Para as peças com mais do que dois estados, a chave do desenho do estado `n` e como o fazer.
/// `n` é o que a simulação deixa na peça: 0, 1 ou 2 nos copos, e nos engates um bit por saída.
pub fn estado(classe: &str, n: u64) -> Option<(String, impl FnOnce() -> String)> {
    let copo =
        matches!(classe, UNIDADE) || classe.starts_with("AFIL") || classe.starts_with("APUR");
    let estados = estados(classe).filter(|e| (copo && e.len() == 3) || classe == DISTRIBUIDOR)?;
    let engates = classe == DISTRIBUIDOR;
    let n = if engates { n & 0xff } else { n.min(2) };
    let desenho = move || match engates {
        true => com_engates_abertos(estados[0], n),
        false => estados[n as usize].to_owned(),
    };
    Some((format!("{classe}_e{n}"), desenho))
}

/// Refaz as linhas de um grupo do desenho, pelo nome dele.
fn com_o_grupo(svg: &str, grupo: &str, muda: impl Fn(&str) -> String) -> String {
    let inicio = format!("<g id=\"{grupo}\">");
    let mut dentro = false;
    let mut novo = String::with_capacity(svg.len());
    for linha in svg.lines() {
        if dentro && linha.trim() == "</g>" {
            dentro = false;
        }
        match dentro {
            true => novo.push_str(&muda(linha)),
            false => novo.push_str(linha),
        }
        novo.push('\n');
        dentro |= linha.trim() == inicio;
    }
    novo
}

/// A gaveta e a alavanca descem juntas: desligada em 0, ligada no fim do curso.
fn com_a_gaveta_em(svg: &str, desce: f64) -> String {
    let muda = |linha: &str| desloca(linha, desce);
    com_o_grupo(&com_o_grupo(svg, "Spool", muda), "Lever_Detent", muda)
}

/// A mesma forma, `desce` px mais abaixo.
fn desloca(linha: &str, desce: f64) -> String {
    let soma = |v: &str| {
        v.parse::<f64>()
            .map_or(v.to_string(), |y| (y + desce).to_string())
    };
    let mut partes: Vec<String> = linha.split('"').map(String::from).collect();
    for i in (1..partes.len()).step_by(2) {
        let nome = partes[i - 1].trim_end_matches('=').rsplit(' ').next();
        partes[i] = match nome {
            Some("y" | "y1" | "y2" | "cy") => soma(&partes[i]),
            Some("points") => {
                let pontos = partes[i].split(' ').map(|p| match p.split_once(',') {
                    Some((x, y)) => format!("{x},{}", soma(y)),
                    None => p.to_string(),
                });
                pontos.collect::<Vec<_>>().join(" ")
            }
            _ => continue,
        };
    }
    partes.join("\"")
}

/// Nos engates com tubo (um bit por saída), a esfera sai da sede.
fn com_engates_abertos(svg: &str, ligados: u64) -> String {
    (0..SAIDAS)
        .filter(|k| ligados >> k & 1 == 1)
        .fold(svg.to_owned(), |svg, k| {
            com_o_grupo(&svg, &format!("Coupling_{}", k + 1), |linha| {
                linha
                    .replace("30.343", "24.343")
                    .replace("26.343", "20.343")
            })
        })
}

#[cfg(test)]
mod tests;
