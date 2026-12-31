//! As peças de ar e de óleo que a biblioteca mostra, com os desenhos prontos a usar na folha.

use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::symbols::dictionary::global_concept_dictionary;
use crate::symbols::pneu::hidraulica;
use crate::symbols::pneu::symbols::{chave_ativa, svg_v1_classe};
use crate::symbols::pneu::valvulas_fixas::DIRECIONAIS_DE_AR;
use crate::symbols::svg_symbol::{parse_svg_content, register_parsed_svg};

/// Fica trancado durante o registro, para ninguém ver o cache a meio.
static REGISTROU: Mutex<bool> = Mutex::new(false);

fn registrou() -> MutexGuard<'static, bool> {
    REGISTROU.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Classes do conjunto v1 (`simular: true` no catálogo FluidSIM), menos as direcionais.
pub const V1_CLASSES: &[&str] = &[
    "PPE1", "PRV", "PVP1", "PSG1", "PVS1", "PVS3", "PVS2", "E_Y001", "E_S011", "E_S031", "PSW1",
    "PEW",
];

/// Classes P7.2 com comportamento mínimo no motor + SVG na paleta.
pub const P72_CLASSES: &[&str] = &["PVS4"];

#[derive(Debug, Clone)]
pub struct EntradaPaleta {
    pub classe: &'static str,
    pub concept_id: String,
    pub name_pt: String,
    pub domain: String,
    pub pins: Vec<String>,
    pub tag_prefix: String,
}

/// Entradas da paleta Pneumática / Eletropneumática (v1 + P7.2).
pub fn entradas_v1() -> Vec<EntradaPaleta> {
    let dict = global_concept_dictionary();
    V1_CLASSES
        .iter()
        .copied()
        .chain(P72_CLASSES.iter().copied())
        .chain(DIRECIONAIS_DE_AR.iter().copied())
        .chain(super::bloqueio::CLASSES.iter().copied())
        .chain(super::vacuo::CLASSES.iter().copied())
        .chain(super::blocos::CLASSES.iter().copied())
        .chain(super::tratamento::CLASSES.iter().copied())
        .chain(super::cilindro::CLASSES.iter().copied())
        .chain(super::giratorios::CLASSES.iter().copied())
        .chain(super::musculos::CLASSES.iter().copied())
        .chain(super::medidores::CLASSES.iter().copied())
        .chain(super::sensores::DE_AR.iter().copied())
        .chain(std::iter::once(super::regua::REGUA))
        .chain(super::proporcionais::DE_AR.iter().copied())
        .chain(super::alimentacao_oleo::CLASSES.iter().copied())
        .chain(super::bloqueio_oleo::CLASSES.iter().copied())
        .chain(super::caudal_oleo::CLASSES.iter().copied())
        .chain(super::cilindro::CLASSES_DE_OLEO.iter().copied())
        .chain(super::atuadores_oleo::CLASSES.iter().copied())
        .chain(super::medida_oleo::CLASSES.iter().copied())
        .chain(super::sensores::DE_OLEO.iter().copied())
        .chain(super::proporcionais::DE_OLEO.iter().copied())
        .chain(hidraulica::PECAS.iter().map(|p| p.classe))
        .chain(codigos_configuraveis().iter().map(|(c, _)| *c))
        .filter_map(|c| {
            if let Some(e) = entrada_configuravel(c) {
                return Some(e);
            }
            let concept = dict.get_by_fluidsim_class(c)?;
            Some(EntradaPaleta {
                classe: c,
                concept_id: concept.concept_id.clone(),
                name_pt: concept.name_pt.clone(),
                domain: match concept.domain {
                    crate::symbols::dictionary::SimulationDomain::Pneumatic => "pneumatic".into(),
                    crate::symbols::dictionary::SimulationDomain::Electropneumatic
                    | crate::symbols::dictionary::SimulationDomain::ElectricCommand => {
                        "electropneumatic".into()
                    }
                    crate::symbols::dictionary::SimulationDomain::Hydraulic => "hydraulic".into(),
                    _ => "pneumatic".into(),
                },
                pins: concept.canonical_pins.clone(),
                tag_prefix: concept.default_tag_prefix.clone(),
            })
        })
        .collect()
}

/// Códigos das válvulas configuráveis da biblioteca, com o nome; feitos uma vez e guardados.
fn codigos_configuraveis() -> &'static [(&'static str, &'static str)] {
    static CODIGOS: std::sync::OnceLock<Vec<(&'static str, &'static str)>> =
        std::sync::OnceLock::new();
    CODIGOS.get_or_init(|| {
        crate::symbols::pneu::valvula::ConfigValvula::predefinicoes()
            .into_iter()
            .map(|(nome, c)| (&*Box::leak(c.codigo().into_boxed_str()), nome))
            .collect()
    })
}

fn entrada_configuravel(classe: &'static str) -> Option<EntradaPaleta> {
    let (_, nome) = codigos_configuraveis().iter().find(|(c, _)| *c == classe)?;
    let cfg = crate::symbols::pneu::valvula::ConfigValvula::de_codigo(classe)?;
    Some(EntradaPaleta {
        classe,
        concept_id: "fl.valv.cfg".into(),
        name_pt: (*nome).to_string(),
        domain: match cfg.meio {
            crate::symbols::pneu::valvula::Meio::Ar if cfg.solenoides().is_empty() => {
                "pneumatic".into()
            }
            crate::symbols::pneu::valvula::Meio::Ar => "electropneumatic".into(),
            crate::symbols::pneu::valvula::Meio::Oleo => "hydraulic".into(),
        },
        pins: cfg.bornes(),
        tag_prefix: "1V".into(),
    })
}

/// Garante SVG idle/ativo no cache (`get_parsed_svg("PVWM8")` etc.).
///
/// Além das peças da biblioteca, registra as que só chegam pela importação de um `.ct`: os
/// instrumentos e qualquer classe do dicionário que tenha desenho.
pub fn ensure_svg_registrados() {
    let mut feito = registrou();
    if *feito {
        return;
    }
    let mut classes: Vec<String> = V1_CLASSES
        .iter()
        .chain(P72_CLASSES.iter())
        .chain(DIRECIONAIS_DE_AR.iter())
        .chain(super::instrumentos::CLASSES.iter())
        .chain(super::bloqueio::CLASSES.iter())
        .chain(super::vacuo::CLASSES.iter())
        .chain(super::blocos::CLASSES.iter())
        .chain(super::tratamento::CLASSES.iter())
        .chain(super::cilindro::CLASSES.iter())
        .chain(super::giratorios::CLASSES.iter())
        .chain(super::musculos::CLASSES.iter())
        .chain(super::medidores::CLASSES.iter())
        .chain(super::alimentacao_oleo::CLASSES.iter())
        .chain(super::bloqueio_oleo::CLASSES.iter())
        .chain(super::caudal_oleo::CLASSES.iter())
        .chain(super::cilindro::CLASSES_DE_OLEO.iter())
        .chain(super::atuadores_oleo::CLASSES.iter())
        .chain(super::medida_oleo::CLASSES.iter())
        .chain(super::sensores::DE_AR.iter())
        .chain(std::iter::once(&super::regua::REGUA))
        .chain(super::proporcionais::DE_AR.iter())
        .chain(super::sensores::DE_OLEO.iter())
        .chain(super::proporcionais::DE_OLEO.iter())
        .copied()
        .chain(hidraulica::PECAS.iter().map(|p| p.classe))
        .map(str::to_string)
        .collect();
    for c in ct_parser::dicionario::catalogo() {
        if !classes.iter().any(|x| x == c.classe) {
            classes.push(c.classe.to_string());
        }
    }
    for classe in &classes {
        for acionado in [false, true] {
            let Some((svg, _)) = svg_v1_classe(classe, acionado) else {
                continue;
            };
            if let Ok(parsed) = parse_svg_content(&svg) {
                let key = if acionado {
                    chave_ativa(classe, 1)
                } else {
                    classe.clone()
                };
                register_parsed_svg(&key, parsed);
            }
        }
    }
    if let Some(svg) = super::motores::hidraulico_inverso() {
        if let Ok(parsed) = parse_svg_content(&svg) {
            register_parsed_svg(&chave_ativa(hidraulica::MOTOR, -1), parsed);
        }
    }
    for motor in super::giratorios::CLASSES {
        let inverso = super::giratorios::svg_do_motor(motor, -1);
        if let Some(parsed) = inverso.and_then(|svg| parse_svg_content(&svg).ok()) {
            register_parsed_svg(&chave_ativa(motor, -1), parsed);
        }
    }
    // Os outros desenhos do cilindro configurável: a folha pergunta pela caixa e pelos bornes.
    for variante in super::cilindro::desenhos_do_configuravel() {
        let desenho = svg_v1_classe(&variante, false);
        if let Some(parsed) = desenho.and_then(|(svg, _)| parse_svg_content(&svg).ok()) {
            register_parsed_svg(&variante, parsed);
        }
    }
    *feito = true;
}
