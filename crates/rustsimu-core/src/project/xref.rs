//! Referências cruzadas: onde está cada aparelho, os contactos dele e as réguas de bornes, em
//! todas as folhas.

mod directory;
mod element;
mod grid;
mod strips;

use crate::model::SchematicItem;
use crate::symbols::{classify_item_role, ApparatusRole};

pub use directory::{
    collect_project_xrefs, compute_connected_components, find_immediate_terminal_connections,
    resolve_symbol_name,
};
pub use element::{analyze_element_xref, analyze_pin_connections};
pub use grid::{
    calculate_grid_cell_with_grid, format_grid_ref_doc, sheet_dimensions, CellGrid, MARK_SIZE,
};
pub use strips::{renumber_all_strips, renumber_strip, strip_tags};

/// Classificação funcional de Réguas de Bornes segundo a norma IEC 81346.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum TerminalStripKind {
    /// XP ou X0: Bornes destinados à alimentação geral e motores (Potência / Força)
    Power,
    /// XC: Bornes para interligação de botoeiras, sensores e lógicas (Comando / Auxiliar)
    Control,
    /// XT: Bornes dedicados a transformadores e medição (Auxiliar)
    Measurement,
    /// X ou X1..Xn: Réguas gerais de bornes
    General,
}

impl TerminalStripKind {
    pub fn from_tag(tag: &str) -> Self {
        let clean = tag.trim().trim_start_matches('-').to_uppercase();
        if clean.starts_with("XP") || clean.starts_with("X0") {
            Self::Power
        } else if clean.starts_with("XC") {
            Self::Control
        } else if clean.starts_with("XT") {
            Self::Measurement
        } else {
            Self::General
        }
    }
}

/// Resumo de um elemento em uma folha para o diretório de referências cruzadas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct XrefItemSummary {
    pub id: i32,
    pub page_index: usize,
    pub page_name: String,
    pub grid_ref: String,
    pub pos: (i32, i32),
    pub tipo: i32,
    pub symbol_name: String,
    pub tag: String,
    pub role: ApparatusRole,
    pub pins: Vec<String>,
    pub is_active: bool,
}

/// Agrupamento de instâncias de aparelhos por etiqueta no projeto completo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApparatusXrefGroup {
    pub tag: String,
    pub primary: Option<XrefItemSummary>,
    pub contacts: Vec<XrefItemSummary>,
    pub other_instances: Vec<XrefItemSummary>,
    pub has_duplicate_primary: bool,
    pub is_orphan_contact: bool,
}

/// Tipo de ligação elétrica entre bornes de componentes na mesma folha.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ElectricalConnectionType {
    /// Ligação em paralelo (ambos os polos/terminais compartilham os mesmos nós equipotenciais)
    Parallel,
    /// Ligação em série (terminais em sequência na mesma cadeia)
    Series,
    /// Ligação direta / ramificação no mesmo nó condutor
    Direct,
}

impl ElectricalConnectionType {
    pub fn badge_label(&self) -> &'static str {
        match self {
            Self::Parallel => "Paralelo",
            Self::Series => "Série",
            Self::Direct => "Direto",
        }
    }
}

/// Alvo conectado a um borne específico.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConnectedTarget {
    pub item_id: i32,
    pub tag: String,
    pub pin_label: String,
    pub symbol_name: String,
    pub grid_ref: String,
    pub conn_type: ElectricalConnectionType,
}

/// Resumo de conexões elétricas de um borne do elemento selecionado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PinConnectionSummary {
    pub pin_index: usize,
    pub pin_label: String,
    pub is_connected: bool,
    pub targets: Vec<ConnectedTarget>,
}

/// Entrada de borne em uma régua de bornes (IEC 81346).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TerminalEntry {
    pub item_id: i32,
    pub page_index: usize,
    pub page_name: String,
    pub grid_ref: String,
    pub pos: (i32, i32),
    pub terminal_number: String,
    pub numeric_seq: Option<u32>,
    pub is_duplicate: bool,
    pub connected_targets: Vec<String>,
}

/// Régua de bornes completa no projeto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TerminalStrip {
    pub strip_tag: String,
    pub kind: TerminalStripKind,
    pub terminals: Vec<TerminalEntry>,
    pub has_duplicates: bool,
}

/// Diretório global de referências cruzadas e réguas de bornes do projeto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectXrefDirectory {
    pub groups: Vec<ApparatusXrefGroup>,
    pub terminal_strips: Vec<TerminalStrip>,
    pub total_pages: usize,
    pub total_tags: usize,
    pub total_terminals: usize,
}

impl ProjectXrefDirectory {
    /// Os grupos cuja TAG contém `query`, sem ligar às maiúsculas nem ao hífen do início
    /// (`km1` encontra `-KM1`). Sem nada escrito, todos.
    pub fn find(&self, query: &str) -> Vec<&ApparatusXrefGroup> {
        let norm = |t: &str| t.trim().trim_start_matches('-').to_uppercase();
        let query = norm(query);
        self.groups
            .iter()
            .filter(|g| query.is_empty() || norm(&g.tag).contains(&query))
            .collect()
    }
}

/// O papel de uma peça dentro do seu grupo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum XrefEntryKind {
    /// A bobina ou o aparelho principal.
    Apparatus,
    Contact,
    /// Outra peça com a mesma TAG.
    Other,
}

impl XrefEntryKind {
    /// Nome por traduzir.
    pub fn label(self) -> &'static str {
        match self {
            Self::Apparatus => "Aparelho",
            Self::Contact => "Contato",
            Self::Other => "Instância",
        }
    }
}

impl ApparatusXrefGroup {
    /// Todas as peças do grupo: o aparelho, os contactos e as outras.
    pub fn entries(&self) -> impl Iterator<Item = (XrefEntryKind, &XrefItemSummary)> {
        let primary = self.primary.iter().map(|p| (XrefEntryKind::Apparatus, p));
        let contacts = self.contacts.iter().map(|c| (XrefEntryKind::Contact, c));
        let others = self
            .other_instances
            .iter()
            .map(|o| (XrefEntryKind::Other, o));
        primary.chain(contacts).chain(others)
    }
}

/// Contexto de referência cruzada de um elemento selecionado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ElementXrefContext {
    pub selected_item: XrefItemSummary,
    pub parent_apparatus: Option<XrefItemSummary>,
    pub sibling_contacts: Vec<XrefItemSummary>,
    pub pin_connections: Vec<PinConnectionSummary>,
    pub terminal_strip: Option<TerminalStrip>,
}

/// As TAGs a que o contacto `item` se pode vincular (bobinas, temporizadores ou relés
/// térmicos de qualquer folha), se nenhum aparelho com a TAG dele o aciona. `None` se já
/// está vinculado ou se a peça não é um contacto.
pub fn tags_for_loose_contact(
    pages: &[crate::model::ProjectPage],
    item: &SchematicItem,
) -> Option<Vec<String>> {
    let role = classify_item_role(item);
    let parent = role.required_parent_role()?;
    let tag = item.tag.trim();
    let mut tags: Vec<String> = Vec::new();
    for other in pages.iter().flat_map(|p| &p.doc.items) {
        let name = other.tag.trim();
        if name.is_empty() || !crate::symbols::identity::is_part(other) {
            continue;
        }
        let kind = classify_item_role(other);
        if name.eq_ignore_ascii_case(tag) && !kind.is_subordinate_contact() {
            return None;
        }
        // Um solenoide aciona uma válvula, não contactos.
        let solenoid = other.tipo == 9003 || name.to_uppercase().contains('Y');
        let known = tags.iter().any(|t| t.eq_ignore_ascii_case(name));
        if kind == parent && !solenoid && !known {
            tags.push(name.to_string());
        }
    }
    tags.sort_by(|a, b| crate::base::order::natural_cmp(a, b));
    Some(tags)
}

#[cfg(test)]
mod tests;
