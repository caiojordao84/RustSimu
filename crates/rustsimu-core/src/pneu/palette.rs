//! Paleta v1 (23 classes), peças hidráulicas e registro de SVG no cache do canvas.

use crate::dictionary::global_concept_dictionary;
use crate::pneu::hidraulica;
use crate::pneu::symbols::{chave_ativa, svg_v1_classe};
use crate::svg_symbol::{parse_svg_content, register_parsed_svg};
use std::sync::{Mutex, MutexGuard, PoisonError};

/// Fica trancado durante o registro, para ninguém ver o cache a meio.
static REGISTROU: Mutex<bool> = Mutex::new(false);

fn registrou() -> MutexGuard<'static, bool> {
    REGISTROU.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Classes do conjunto v1 (`simular: true` no catálogo FluidSIM).
pub const V1_CLASSES: &[&str] = &[
    "PPE1", "PRV", "PVP1", "PAL1", "PAL2", "PVWM1", "PVWM3", "PVWM8", "PSG1", "PVWP1", "PVWP3",
    "PVWP4", "PVWE1", "PVWE3", "PVWE4", "PVS1", "PVS3", "PVS2", "E_Y001", "E_S011", "E_S031",
    "PSW1", "PEW",
];

/// Classes P7.2 com comportamento mínimo no motor + SVG na paleta.
pub const P72_CLASSES: &[&str] = &["PVG2", "PVG3", "PVS4", "PAV1", "PAV1S", "PAR2"];

/// Pólos DC + instrumentos elétricos dos TP111 analógicos (P8).
pub const P8_ELETRICO: &[&str] = &[
    "pol1",
    "pol2",
    "Generator",
    "VMeter",
    "LoopController",
    "LoopControllerPID",
];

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
        .chain(P8_ELETRICO.iter().copied())
        .chain(crate::pneu::ar::VALVULAS_53.iter().copied())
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
                    crate::dictionary::SimulationDomain::Pneumatic => "pneumatic".into(),
                    crate::dictionary::SimulationDomain::Electropneumatic
                    | crate::dictionary::SimulationDomain::ElectricCommand => {
                        "electropneumatic".into()
                    }
                    crate::dictionary::SimulationDomain::Hydraulic => "hydraulic".into(),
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
        crate::pneu::valvula::ConfigValvula::predefinicoes()
            .into_iter()
            .map(|(nome, c)| (&*Box::leak(c.codigo().into_boxed_str()), nome))
            .collect()
    })
}

fn entrada_configuravel(classe: &'static str) -> Option<EntradaPaleta> {
    let (_, nome) = codigos_configuraveis().iter().find(|(c, _)| *c == classe)?;
    let cfg = crate::pneu::valvula::ConfigValvula::de_codigo(classe)?;
    Some(EntradaPaleta {
        classe,
        concept_id: "fl.valv.cfg".into(),
        name_pt: (*nome).to_string(),
        domain: match cfg.meio {
            crate::pneu::valvula::Meio::Ar if cfg.solenoides().is_empty() => "pneumatic".into(),
            crate::pneu::valvula::Meio::Ar => "electropneumatic".into(),
            crate::pneu::valvula::Meio::Oleo => "hydraulic".into(),
        },
        pins: cfg.bornes(),
        tag_prefix: "1V".into(),
    })
}

/// Garante SVG idle/ativo no cache (`get_parsed_svg("PVWM8")` etc.).
///
/// Registra o conjunto v1/P7/P8 e ainda qualquer classe FluidSIM do dicionário
/// que tenha PIC/`svg_v1_classe` (circuitos de potência / só-visuais).
pub fn ensure_svg_registrados() {
    let mut feito = registrou();
    if *feito {
        return;
    }
    let mut classes: Vec<String> = V1_CLASSES
        .iter()
        .chain(P72_CLASSES.iter())
        .chain(P8_ELETRICO.iter())
        .chain(crate::pneu::ar::VALVULAS_53.iter())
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
    *feito = true;
}

/// Força re-registro (útil após hot-reload de símbolos em testes).
pub fn force_reregister_svgs() {
    *registrou() = false;
    ensure_svg_registrados();
}
