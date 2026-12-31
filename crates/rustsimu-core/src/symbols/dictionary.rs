//! O dicionário das peças: o conceito de cada uma, igual venha ela do nosso catálogo ou de outro
//! programa.

mod concepts;
mod names;

use crate::base::disk as fs;
use crate::base::disk::OnDisk as _;
use crate::base::tables::HashMap;
use std::path::Path;
use std::sync::OnceLock;

use concepts::builtin_concepts;
use names::{compute_pin_remap, extract_qet_stem, infer_concept_id_from_tokens};
use serde::{Deserialize, Serialize};

use crate::model::SchematicItem;
use crate::symbols::canonical::CanonicalKind;

pub use names::normalize_qet_key;

/// Domínio funcional ao qual um símbolo canônico do RustSimu pertence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SimulationDomain {
    ElectricPower,
    ElectricCommand,
    Pneumatic,
    Electropneumatic,
    Hydraulic,
    PanelBlock,
    Annotation,
}

impl SimulationDomain {}

/// Forma de contato elétrico/lógico de atuadores e contatos auxiliares.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContactForm {
    No,
    Nc,
    NoNc,
    Changeover,
    ThreeWay,
}

/// Regime temporal/mecânico de bobinas e acionamentos.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CoilBehavior {
    Instantaneous,
    OnDelay,
    OffDelay,
    Cyclic,
    Latching,
}

/// Nível de certeza com que o parser resolveu um elemento externo para o conceito canônico.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ResolutionConfidence {
    SemanticLexical,
    ExactQetAlias,
    ExactCadeTipo,
    ExactSymbolId,
    ExactConceptId,
}

/// Conceito semântico único do RustSimu (língua franca entre formatos internos e externos).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CanonicalConcept {
    pub concept_id: String,
    pub domain: SimulationDomain,
    pub kind: CanonicalKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contact_form: Option<ContactForm>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub coil_behavior: Option<CoilBehavior>,
    pub poles: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_symbol_id: Option<String>,
    #[serde(default)]
    pub variant_symbol_ids: Vec<String>,
    pub default_tag_prefix: String,
    pub canonical_pins: Vec<String>,
    pub name_pt: String,
    pub name_en: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cade_tipo: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub qet_primary_path: Option<String>,
    #[serde(default)]
    pub qet_aliases: Vec<String>,
    /// Classe `OCO(...)` do FluidSIM (`ep.kb`), quando o conceito veio do catálogo pneumático.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fluidsim_class: Option<String>,
    /// Se o motor pneumático v1 deve simular este conceito.
    #[serde(default = "default_simular_true")]
    pub simular: bool,
}

fn default_simular_true() -> bool {
    true
}

/// Resultado da resolução semântica de um item ou assinatura externa.
#[derive(Debug, Clone)]
pub struct ResolvedConcept<'a> {
    pub concept: &'a CanonicalConcept,
    pub confidence: ResolutionConfidence,
    /// Mapeamento posicional `(índice_pino, nome_canônico)` quando os pinos externos diferem do padrão.
    pub pin_remap: Vec<(usize, String)>,
}

/// Arquivo JSON opcional `concepts.json` para extensão declarativa do dicionário.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ConceptExtensionFile {
    #[serde(default)]
    pub schema_version: u32,
    #[serde(default)]
    pub concepts: Vec<CanonicalConcept>,
}

/// Dicionário e parser bidirecional entre formatos externos (`.cad`, `.qet`, futuros domínios)
/// e o modelo conceitual unificado do RustSimu.
pub struct ConceptDictionary {
    concepts: Vec<CanonicalConcept>,
    by_concept_id: HashMap<String, usize>,
    by_cade_tipo: HashMap<i32, usize>,
    by_symbol_id: HashMap<String, usize>,
    by_qet_alias: HashMap<String, usize>,
    by_fluidsim_class: HashMap<String, usize>,
}

impl ConceptDictionary {
    /// Constrói o dicionário com os conceitos nativos do RustSimu/CADe_SIMU, aliases QET base
    /// e âncoras multimodais (pneumática e hidráulica).
    pub fn build_builtin() -> Self {
        let mut dict = Self {
            concepts: Vec::new(),
            by_concept_id: HashMap::default(),
            by_cade_tipo: HashMap::default(),
            by_symbol_id: HashMap::default(),
            by_qet_alias: HashMap::default(),
            by_fluidsim_class: HashMap::default(),
        };
        for concept in builtin_concepts() {
            dict.register(concept);
        }
        // Catálogo FluidSIM: novos conceitos pneumáticos; elétricos já existentes
        // só ganham índice `fluidsim_class` (sem sobrescrever o conceito CADe).
        for concept in crate::symbols::fluidsim_kb::fluidsim_concepts() {
            if dict.by_concept_id.contains_key(&concept.concept_id) {
                if let Some(ref fc) = concept.fluidsim_class {
                    if let Some(&idx) = dict.by_concept_id.get(&concept.concept_id) {
                        (dict.by_fluidsim_class).insert(fc.trim().to_ascii_uppercase(), idx);
                    }
                }
                continue;
            }
            dict.register(concept);
        }
        for concept in crate::symbols::pneu::hidraulica::conceitos()
            .chain(crate::symbols::pneu::ar::conceitos())
            .chain(crate::symbols::pneu::tratamento::conceitos())
            .chain(crate::symbols::pneu::bloqueio::conceitos())
            .chain(crate::symbols::pneu::vacuo::conceitos())
            .chain(crate::symbols::pneu::blocos::conceitos())
            .chain(crate::symbols::pneu::cilindro::conceitos())
            .chain(crate::symbols::pneu::giratorios::conceitos())
            .chain(crate::symbols::pneu::musculos::conceitos())
            .chain(crate::symbols::pneu::medidores::conceitos())
            .chain(crate::symbols::pneu::alimentacao_oleo::conceitos())
            .chain(crate::symbols::pneu::bloqueio_oleo::conceitos())
            .chain(crate::symbols::pneu::caudal_oleo::conceitos())
            .chain(crate::symbols::pneu::atuadores_oleo::conceitos())
            .chain(crate::symbols::pneu::medida_oleo::conceitos())
            .chain(crate::symbols::pneu::sensores::conceitos())
            .chain(crate::symbols::pneu::proporcionais::conceitos())
        {
            dict.register(concept);
        }
        dict
    }

    /// Carrega extensões opcionais de `concepts.json` se presente junto ao catálogo.
    pub fn load_with_optional_file(concepts_json_path: Option<&Path>) -> Self {
        let mut dict = Self::build_builtin();
        if let Some(path) = concepts_json_path {
            if let Ok(content) = fs::read_to_string(path) {
                if let Ok(ext) = serde_json::from_str::<ConceptExtensionFile>(&content) {
                    for concept in ext.concepts {
                        dict.register(concept);
                    }
                }
            }
        }
        dict
    }

    /// Registra ou sobrescreve um conceito e atualiza todos os índices O(1).
    pub fn register(&mut self, concept: CanonicalConcept) {
        let idx = if let Some(&existing_idx) = self.by_concept_id.get(&concept.concept_id) {
            self.concepts[existing_idx] = concept;
            existing_idx
        } else {
            let idx = self.concepts.len();
            self.by_concept_id.insert(concept.concept_id.clone(), idx);
            self.concepts.push(concept);
            idx
        };

        let c = &self.concepts[idx];
        if let Some(tipo) = c.cade_tipo {
            self.by_cade_tipo.entry(tipo).or_insert(idx);
        }
        if let Some(ref sym_id) = c.default_symbol_id {
            self.by_symbol_id
                .insert(sym_id.trim().to_ascii_uppercase(), idx);
        }
        for var_id in &c.variant_symbol_ids {
            self.by_symbol_id
                .insert(var_id.trim().to_ascii_uppercase(), idx);
        }
        if let Some(ref primary) = c.qet_primary_path {
            self.by_qet_alias.insert(normalize_qet_key(primary), idx);
        }
        for alias in &c.qet_aliases {
            self.by_qet_alias.insert(normalize_qet_key(alias), idx);
        }
        if let Some(ref fc) = c.fluidsim_class {
            self.by_fluidsim_class
                .insert(fc.trim().to_ascii_uppercase(), idx);
        }
    }

    pub fn get_by_fluidsim_class(&self, classe: &str) -> Option<&CanonicalConcept> {
        self.by_fluidsim_class
            .get(&classe.trim().to_ascii_uppercase())
            .map(|&idx| &self.concepts[idx])
    }

    pub fn concepts(&self) -> &[CanonicalConcept] {
        &self.concepts
    }

    pub fn get_by_id(&self, concept_id: &str) -> Option<&CanonicalConcept> {
        self.by_concept_id
            .get(concept_id.trim())
            .map(|&idx| &self.concepts[idx])
    }

    pub fn get_by_cade_tipo(&self, tipo: i32) -> Option<&CanonicalConcept> {
        self.by_cade_tipo.get(&tipo).map(|&idx| &self.concepts[idx])
    }

    /// Resolve um `SchematicItem` para o conceito canônico único do RustSimu seguindo
    /// precedência determinística: `concept_id` -> `symbol_id` -> `cade_tipo` -> `qet_type`.
    pub fn resolve_item(&self, item: &SchematicItem) -> Option<ResolvedConcept<'_>> {
        if let Some(ref cid) = item.concept_id {
            if let Some(concept) = self.get_by_id(cid) {
                return Some(ResolvedConcept {
                    concept,
                    confidence: ResolutionConfidence::ExactConceptId,
                    pin_remap: compute_pin_remap(&item.pins, &concept.canonical_pins),
                });
            }
        }

        if let Some(ref sym_id) = item.symbol_id {
            let key = sym_id.trim().to_ascii_uppercase();
            if let Some(&idx) = self
                .by_symbol_id
                .get(&key)
                .or_else(|| self.by_fluidsim_class.get(&key))
            {
                let concept = &self.concepts[idx];
                return Some(ResolvedConcept {
                    concept,
                    confidence: ResolutionConfidence::ExactSymbolId,
                    pin_remap: compute_pin_remap(&item.pins, &concept.canonical_pins),
                });
            }
        }

        if item.tipo != 20000 && !item.is_wire() && !item.is_junction() && !item.is_graphic() {
            if let Some(concept) = self.get_by_cade_tipo(item.tipo) {
                return Some(ResolvedConcept {
                    concept,
                    confidence: ResolutionConfidence::ExactCadeTipo,
                    pin_remap: compute_pin_remap(&item.pins, &concept.canonical_pins),
                });
            }
        }

        if let Some(qet_or_slug) = item.symbol_id_or_slug() {
            return self.resolve_external_qet(qet_or_slug, None, &item.pins);
        }

        if item.tipo == 20000 && !item.trailing_str.trim().is_empty() {
            return self.resolve_external_qet(&item.trailing_str, None, &item.pins);
        }

        None
    }

    /// Resolve uma assinatura externa vinda de `.qet`/`.elmt` ou slug de biblioteca para um conceito.
    pub fn resolve_external_qet(
        &self,
        qet_path_or_slug: &str,
        name_hint: Option<&str>,
        source_pins: &[String],
    ) -> Option<ResolvedConcept<'_>> {
        let norm = normalize_qet_key(qet_path_or_slug);
        if let Some(&idx) = self.by_qet_alias.get(&norm) {
            let concept = &self.concepts[idx];
            return Some(ResolvedConcept {
                concept,
                confidence: ResolutionConfidence::ExactQetAlias,
                pin_remap: compute_pin_remap(source_pins, &concept.canonical_pins),
            });
        }

        if let Some(concept_id) =
            infer_concept_id_from_tokens(qet_path_or_slug, name_hint, source_pins)
        {
            if let Some(concept) = self.get_by_id(concept_id) {
                return Some(ResolvedConcept {
                    concept,
                    confidence: ResolutionConfidence::SemanticLexical,
                    pin_remap: compute_pin_remap(source_pins, &concept.canonical_pins),
                });
            }
        }

        if let Some(stem) = extract_qet_stem(&norm) {
            if let Some(&idx) = self.by_qet_alias.get(&stem) {
                let concept = &self.concepts[idx];
                return Some(ResolvedConcept {
                    concept,
                    confidence: ResolutionConfidence::ExactQetAlias,
                    pin_remap: compute_pin_remap(source_pins, &concept.canonical_pins),
                });
            }
        }

        None
    }

    /// Retorna o código `tipo` equivalente no CADe_SIMU 4.0 ao exportar um item.
    /// Retorna `None` para itens de domínios sem representação nativa no `.cad` (ex.: pneumática).
    pub fn resolve_for_cade_export(&self, item: &SchematicItem) -> Option<i32> {
        if item.tipo != 20000 && !item.is_wire() && !item.is_junction() {
            return Some(item.tipo);
        }
        self.resolve_item(item).and_then(|r| r.concept.cade_tipo)
    }
}

/// Dicionário global em memória para resolução semântica O(1).
pub fn global_concept_dictionary() -> &'static ConceptDictionary {
    static GLOBAL_CONCEPTS: OnceLock<ConceptDictionary> = OnceLock::new();
    GLOBAL_CONCEPTS.get_or_init(|| {
        let custom_path = crate::symbols::canonical::global_dictionary()
            .map(|d| d.base_dir.join("concepts.json"))
            .filter(|p| p.on_disk());
        ConceptDictionary::load_with_optional_file(custom_path.as_deref())
    })
}

/// Tipo nativo que substitui esta peça, se houver.
pub fn native_for(item: &SchematicItem) -> Option<i32> {
    if item.tipo != 20000 {
        return None;
    }
    let dict = crate::symbols::dictionary::global_concept_dictionary();
    if let Some(class) = item.symbol_id.as_deref() {
        if let Some(t) = dict.get_by_fluidsim_class(class).and_then(|c| c.cade_tipo) {
            return Some(t);
        }
    }
    let qet = item.qet_type.as_deref()?;
    let pins: Vec<String> = item
        .pins
        .iter()
        .filter(|p| !p.is_empty())
        .cloned()
        .collect();
    // Só com correspondência exata: pelo caminho do elemento ou pelo nome do ficheiro.
    let stem = qet
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(qet)
        .trim_end_matches(".elmt");
    [qet, stem]
        .into_iter()
        .filter_map(|key| dict.resolve_external_qet(key, None, &pins))
        .find(|r| r.confidence == ResolutionConfidence::ExactQetAlias)
        .and_then(|r| r.concept.cade_tipo)
}

/// A peça nossa equivalente a um elemento do QElectroTech, pelo nome do ficheiro.
pub fn native_for_slug(slug: &str) -> Option<i32> {
    use std::cell::RefCell;
    thread_local! {
        static CACHE: RefCell<HashMap<String, Option<i32>>> = RefCell::new(HashMap::default());
    }
    CACHE.with(|c| {
        *c.borrow_mut().entry(slug.to_string()).or_insert_with(|| {
            crate::symbols::dictionary::global_concept_dictionary()
                .resolve_external_qet(slug, None, &[])
                .filter(|r| r.confidence == ResolutionConfidence::ExactQetAlias)
                .and_then(|r| r.concept.cade_tipo)
        })
    })
}

/// `true` se o elemento do QElectroTech (pelo nome do ficheiro) tem uma peça nossa
/// equivalente: na procura fica só a nossa.
pub fn qet_slug_has_native(slug: &str) -> bool {
    native_for_slug(slug).is_some()
}

#[cfg(test)]
mod tests;
