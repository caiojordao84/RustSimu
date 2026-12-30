//! O projeto e as folhas dele.

use serde::{Deserialize, Serialize};

use super::item::SchematicItem;
use super::settings::{DocumentSettings, TitleBlock};
use super::state::{Potential, SimState};

/// Página individual de um projeto esquemático multipáginas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProjectPage {
    pub id: usize,
    pub name: String,
    pub doc: SchematicDocument,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin_index: Option<usize>,
}

impl ProjectPage {
    pub fn new(id: usize, name: impl Into<String>, doc: SchematicDocument) -> Self {
        Self {
            id,
            name: name.into(),
            doc,
            origin_index: None,
        }
    }

    pub fn with_origin(
        id: usize,
        name: impl Into<String>,
        doc: SchematicDocument,
        origin_index: Option<usize>,
    ) -> Self {
        Self {
            id,
            name: name.into(),
            doc,
            origin_index,
        }
    }
}

/// Versão corrente suportada do formato de projeto RustSimu.
pub const CURRENT_PROJECT_VERSION: u32 = 1;

fn default_project_version() -> u32 {
    CURRENT_PROJECT_VERSION
}

/// Projeto esquemático completo (mono ou multipáginas), formato nativo RustSimu (.json / .toml).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(from = "StoredProject")]
pub struct ProjectDocument {
    #[serde(default = "default_project_version")]
    pub version: u32,
    pub pages: Vec<ProjectPage>,
    #[serde(default)]
    pub active_page_index: usize,
    /// Modelos, marcas e preços da lista de peças.
    #[serde(
        default,
        skip_serializing_if = "crate::model::parts_list::PartsList::is_empty"
    )]
    pub parts: crate::model::parts_list::PartsList,
    /// Os símbolos das bibliotecas do utilizador que as folhas usam. Ver [`crate::library::libraries`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub symbols: Vec<crate::model::symbol::Symbol>,
    /// Os modelos de legenda do utilizador que as folhas usam. Ver [`crate::sheet::title_block`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub title_blocks: Vec<crate::model::title_block::Template>,
}

/// O projeto tal como está no ficheiro, com as peças ainda por ligar aos símbolos delas e as
/// folhas aos modelos de legenda.
#[derive(Deserialize)]
pub(crate) struct StoredProject {
    #[serde(default = "default_project_version")]
    pub(crate) version: u32,
    pub(crate) pages: Vec<ProjectPage>,
    #[serde(default)]
    pub(crate) active_page_index: usize,
    #[serde(default)]
    pub(crate) parts: crate::model::parts_list::PartsList,
    #[serde(default)]
    pub(crate) symbols: Vec<crate::model::symbol::Symbol>,
    #[serde(default)]
    pub(crate) title_blocks: Vec<crate::model::title_block::Template>,
}

impl ProjectDocument {
    pub fn new(mut pages: Vec<ProjectPage>, active_page_index: usize) -> Self {
        Self {
            version: 1,
            symbols: crate::model::symbol::gather(&mut pages),
            title_blocks: crate::model::title_block::gather(&mut pages),
            pages,
            active_page_index,
            parts: Default::default(),
        }
    }

    pub fn from_single_document(title: impl Into<String>, doc: SchematicDocument) -> Self {
        Self::new(vec![ProjectPage::new(1, title, doc)], 0)
    }
}

/// Documento completo do CADe_SIMU (compatível com `.cad`, `.json` e `.toml`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SchematicDocument {
    /// Geometria dos bornes com que a folha foi desenhada. Ausente (`0`) em ficheiros antigos,
    /// cujos cabos são religados ao abrir (`grid_migration`).
    #[serde(default)]
    pub pin_grid_version: u32,
    pub items: Vec<SchematicItem>,
    pub settings: DocumentSettings,
    pub title_block: TitleBlock,
    /// Estado dinâmico de simulação da folha (desacoplado do modelo puro do circuito).
    #[serde(skip)]
    pub sim: SimState,
    /// Desenho das tabelas de peças e dos cabos da folha, refeito a partir do esquema.
    #[serde(skip)]
    pub tables: crate::model::tables::Tables,
    /// O número da folha no projeto e o nome do ficheiro, para a legenda.
    #[serde(skip)]
    pub place: crate::model::title_block::Place,
    /// Identificadores/UUIDs de elementos e condutores importados originalmente (ex: QET).
    /// Usado para rastrear remoções com segurança no salvamento.
    #[serde(skip)]
    pub imported_uuids: std::collections::HashSet<String>,
    /// Peças de um `.qet` trocadas pelas nossas: quanto o ponto de inserção do elemento
    /// original estava desviado do da nossa, para o gravar de volta no sítio certo.
    #[serde(skip)]
    pub qet_anchor_offsets: std::collections::HashMap<String, (i32, i32)>,
}

/// Versão atual da geometria dos bornes: 1 = símbolos da biblioteca na grade de 3 u;
/// 2 = disjuntores 6000/6003/6004 à altura dos contactos;
/// 3 = cilindro de ar de duplo efeito com os bornes a 15 u;
/// 4 = válvulas direcionais a metade do tamanho;
/// 5 = atuadores com eletroválvula embutida com as vias de ar;
/// 6 = central hidráulica, válvulas de óleo, pressostatos e vacuostatos redesenhados;
/// 7 = gerador, voltímetro e controladores de malha redesenhados;
/// 8 = unidade de conservação simplificada e blocos de válvulas redesenhados;
/// 9 = cilindros de ar com medidas próprias, as de sempre nos que já existiam;
/// 10 = direcionais de óleo com resistência e forças, as de sempre nas que já existiam;
/// 11 = limitadora, retenção e pressostato de óleo com ajustes, os de sempre nos que já existiam;
/// 12 = reguladoras de caudal, cilindros e motor de óleo com ajustes, os de sempre nos que já
/// existiam (ver `grid_migration`).
pub const CURRENT_PIN_GRID_VERSION: u32 = 12;

impl Default for SchematicDocument {
    fn default() -> Self {
        Self {
            pin_grid_version: CURRENT_PIN_GRID_VERSION,
            items: Vec::new(),
            settings: DocumentSettings::default(),
            title_block: TitleBlock::default(),
            sim: SimState::default(),
            tables: Default::default(),
            place: Default::default(),
            imported_uuids: std::collections::HashSet::new(),
            qet_anchor_offsets: std::collections::HashMap::new(),
        }
    }
}

impl SchematicDocument {
    pub fn next_id(&self) -> i32 {
        self.items.iter().map(|i| i.id).max().unwrap_or(0) + 1
    }

    /// Reinicia todos os estados de simulação da folha.
    pub fn reset_simulation_state(&mut self) {
        self.sim.reset();
    }

    /// Retorna se o item está ativo na simulação.
    #[inline]
    pub fn sim_active(&self, id: i32) -> bool {
        self.sim.is_active(id)
    }

    /// Retorna o potencial elétrico do item.
    #[inline]
    pub fn sim_potential(&self, id: i32) -> Potential {
        self.sim.get(id).potential
    }
}
