//! O `.qet` do QElectroTech: abrir, gravar e voltar a gravar por cima de um ficheiro de lá.

mod attributes;
mod definitions;
mod our_elements;
mod parts;
mod read;
mod text;
mod to_diagram;
mod to_document;
mod write;
mod xml;

use std::collections::{BTreeMap, HashMap};

use attributes::{own_attributes, wire_key};

use crate::model::{DocumentSettings, TitleBlock};

pub use parts::parts_from_elements;
pub use read::{dangling_conductors, load_qet_file, load_qet_from_str};
pub use text::{clean_html_text, format_hex_color, parse_hex_color};
pub use to_diagram::{document_to_diagram, make_qet_uuid, update_diagram_from_document};
pub use to_document::diagram_to_document;
pub use write::{export_doc_to_qet, export_pages_to_qet, save_qet_file};
pub use xml::serialize_qet_xml;

/// Projeto completo do QElectroTech (.qet), suportando múltiplas páginas (folhas/diagramas).
#[derive(Debug, Clone, Default)]
pub struct QetProject {
    pub title: String,
    pub version: String,
    pub raw_properties: Option<String>,
    pub raw_newdiagrams: Option<String>,
    pub raw_collection: Option<String>,
    pub diagrams: Vec<QetDiagram>,
    pub active_diagram_index: usize,
    pub element_definitions: HashMap<String, QetDefinition>,
    pub terminal_coords: HashMap<(String, String), (f32, f32)>,
    /// Lista de peças do RustSimu, numa propriedade do projeto que o QElectroTech ignora.
    pub parts: crate::model::parts_list::PartsList,
    /// Símbolos das bibliotecas do utilizador que as folhas usam. Ver [`crate::library::libraries`].
    pub symbols: Vec<crate::model::symbol::Symbol>,
    /// Os modelos de legenda das folhas, os nossos e os que vieram no ficheiro.
    pub title_blocks: Vec<crate::model::title_block::Template>,
    /// Os que vieram no ficheiro, tal como estavam.
    pub raw_title_blocks: Vec<(String, String)>,
}

/// Página individual (diagrama/folio) do QElectroTech.
#[derive(Debug, Clone, Default)]
pub struct QetDiagram {
    pub order: i32,
    pub title: String,
    pub author: String,
    pub date: String,
    pub filename: String,
    pub rows: i32,
    pub cols: i32,
    pub rowsize: f32,
    pub colsize: f32,
    pub height: f32,
    pub width: f32,
    pub elements: Vec<QetElementInstance>,
    pub conductors: Vec<QetConductor>,
    pub inputs: Vec<QetInput>,
    pub images: Vec<QetImage>,
    pub raw_attributes: HashMap<String, String>,
    /// Os campos personalizados da legenda.
    pub custom: BTreeMap<String, String>,
    /// Identificador da folha, que o QElectroTech conserva.
    pub uuid: String,
    /// O que o RustSimu sabe da folha e o formato não prevê.
    pub data: Option<PageData>,
}

/// O que é nosso numa folha e o QElectroTech não conhece. Os atributos `cade_*` perdem-se quando
/// ele grava o ficheiro, mas as propriedades do projeto e os campos de um elemento ficam: os das
/// folhas e dos fios vão em [`PAGES_PROPERTY`] e os de cada peça no campo [`INFO_DATA`] dela.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct PageData {
    uuid: String,
    order: i32,
    /// Nome da folha: se já não for este, foi mudado no outro programa.
    name: String,
    attributes: BTreeMap<String, String>,
    settings: DocumentSettings,
    title_block: TitleBlock,
    /// Os atributos de cada fio que não seja um condutor comum, pelas suas ligações.
    wires: BTreeMap<String, BTreeMap<String, String>>,
}

impl QetDiagram {
    /// Os dados da folha, com os fios que ela tem agora.
    fn page_data(&self) -> Option<PageData> {
        let mut data = self.data.clone()?;
        data.uuid.clone_from(&self.uuid);
        data.order = self.order;
        data.name.clone_from(&self.title);
        data.attributes = own_attributes(&self.raw_attributes);
        data.wires.clear();
        for cond in &self.conductors {
            let mut own = own_attributes(&cond.raw_attributes);
            own.remove("cade_id");
            own.retain(|k, v| k != "cade_tipo" || v != "4000");
            if !own.is_empty() {
                data.wires.insert(wire_key(cond), own);
            }
        }
        Some(data)
    }

    /// Devolve à folha e aos fios os atributos que o outro programa não gravou.
    fn restore(&mut self, data: PageData) {
        for (name, value) in &data.attributes {
            let entry = self.raw_attributes.entry(name.clone());
            entry.or_insert_with(|| value.clone());
        }
        for cond in &mut self.conductors {
            let own = data.wires.get(&wire_key(cond));
            for (name, value) in own.into_iter().flatten() {
                let entry = cond.raw_attributes.entry(name.clone());
                entry.or_insert_with(|| value.clone());
            }
            let tipo = cond.raw_attributes.entry("cade_tipo".into());
            tipo.or_insert_with(|| "4000".into());
        }
        self.data = Some(data);
    }
}

/// Instância de um elemento em um diagrama QET.
#[derive(Debug, Clone, Default)]
pub struct QetElementInstance {
    pub uuid: String,
    pub element_type: String,
    pub x: f32,
    pub y: f32,
    pub orientation: i32,
    pub z: i32,
    pub prefix: String,
    pub labels: Vec<String>,
    pub raw_attributes: HashMap<String, String>,
    /// Outros campos `elementInformation` (fabricante, referência...).
    pub infos: Vec<(String, String)>,
}

/// Condutor elétrico (cabo/conexão) ligando terminais entre elementos no QET.
#[derive(Debug, Clone, Default)]
pub struct QetConductor {
    pub element1: String,
    pub terminal1: String,
    pub element2: String,
    pub terminal2: String,
    pub color: Option<String>,
    pub num: Option<String>,
    pub formula: Option<String>,
    pub segments: Vec<QetConductorSegment>,
    pub raw_attributes: HashMap<String, String>,
}

/// Segmento de roteamento do condutor (horizontal ou vertical com comprimento).
#[derive(Debug, Clone, Default)]
pub struct QetConductorSegment {
    pub orientation: String,
    pub length: f32,
}

/// Texto gráfico / anotação em um diagrama QET.
#[derive(Debug, Clone, Default)]
pub struct QetInput {
    pub x: f32,
    pub y: f32,
    pub text: String,
    pub font: String,
    pub rotation: i32,
    /// `#rrggbb`; sem ela, o texto é preto.
    pub color: Option<String>,
    /// O que é nosso: a moldura, a largura dela e o alinhamento.
    pub raw_attributes: HashMap<String, String>,
}

/// Uma imagem posta na folha.
#[derive(Debug, Clone, Default)]
pub struct QetImage {
    /// O canto antes de rodar e de aumentar, que se fazem à volta do centro.
    pub x: f32,
    pub y: f32,
    pub rotation: i32,
    /// Unidades da folha por píxel.
    pub size: f32,
    /// O ficheiro, em base64.
    pub data: String,
    pub raw_attributes: HashMap<String, String>,
}

/// Metadados de definição (.elmt) de um elemento embutido no `<collection>`.
#[derive(Debug, Clone, Default)]
pub struct QetDefinition {
    pub name: String,
    pub width: f32,
    pub height: f32,
    pub hotspot_x: f32,
    pub hotspot_y: f32,
    pub terminals: Vec<QetTerminalDef>,
}

/// Terminal de conexão definido dentro de um elemento (.elmt).
#[derive(Debug, Clone, Default)]
pub struct QetTerminalDef {
    pub uuid: String,
    pub name: String,
    pub x: f32,
    pub y: f32,
    pub orientation: String,
}
