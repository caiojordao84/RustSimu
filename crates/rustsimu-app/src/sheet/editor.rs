//! O projeto aberto e a sua edição: ferramenta, seleção, traçado de fios, arrasto e
//! desfazer. Não sabe nada do Slint; as regras vêm de `rustsimu_core::editing`.

mod drag;
mod history;
mod place;
mod selection;
mod sheets;

use std::collections::HashSet;

use drag::Drag;
use history::Snapshot;

use rustsimu_core::editing;
use rustsimu_core::editing::circuits::{Filling, Ready};
use rustsimu_core::library::articles::Article;
use rustsimu_core::library::LibraryPart;
use rustsimu_core::model::parts_list::PartsList;
use rustsimu_core::model::{title_block, ProjectPage, SchematicDocument, SchematicItem};
use rustsimu_core::project::cables::{self, CableChange};
use rustsimu_core::project::rulers;
use rustsimu_core::sheet::parts_table;
use rustsimu_core::sim::fluids::mark_held;
use rustsimu_core::text::i18n::AppLanguage;

pub use place::Landing;
pub use sheets::blank_page;

/// TAG, valor e bornes de uma peça, copiados para outra.
pub type ElementInfo = (String, String, [String; 9]);

/// O bloco pronto que se está a pôr na folha, com as TAGs e os valores que vai ter.
#[derive(Debug, Clone, PartialEq)]
pub struct Held {
    pub circuit: Ready,
    pub filling: Filling,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Tool {
    Select,
    /// Fio ou tubo, com o código do tipo (fase, neutro, ar, óleo…).
    Wire(i32),
    Text,
    Place(LibraryPart),
    /// Um bloco pronto, de uma vez.
    Circuit(Held),
    /// Nó de conexão: cada toque põe um.
    Junction,
    /// Forma ou campo de texto: dois toques (início e fim) ou um arrasto.
    Shape(editing::Shape),
    /// Balde: pinta o retângulo ou a elipse que se toca.
    Fill,
}

/// Como os fios reagem a colocar e mover peças (janela "Propriedades do projeto").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Wiring {
    /// Ligar os fios a uma peça posta sobre os bornes deles.
    pub connect: bool,
    /// Ao mover uma peça, os fios ligados a ela saem em vez de a seguirem.
    pub disconnect: bool,
}

impl Default for Wiring {
    fn default() -> Self {
        Self {
            connect: true,
            disconnect: false,
        }
    }
}

/// O que um toque na folha fez.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tapped {
    Nothing,
    /// Mudou só a seleção ou o ponto de partida do fio.
    Selection,
    Changed,
    /// Colocou um texto novo: falta escrevê-lo.
    NewText(i32),
    /// Traçou um cabo: falta dizer o tipo e o comprimento.
    NewCable,
}

pub struct Editor {
    /// Folhas do projeto, nunca vazio, e a que está à vista.
    pub pages: Vec<ProjectPage>,
    pub active: usize,
    pub parts: PartsList,
    pub tool: Tool,
    /// O artigo do catálogo da peça ou do cabo que se está a pôr na folha.
    pub article: Option<Article>,
    /// A peça principal da seleção: a das propriedades. Mudá-la com [`Editor::select`].
    pub selected: Option<i32>,
    /// Toda a seleção, com a principal e os grupos inteiros.
    pub chosen: HashSet<i32>,
    /// Há alterações por guardar.
    pub modified: bool,
    undo: Vec<Snapshot>,
    redo: Vec<Snapshot>,
    /// Ponta do fio a meio e os cantos já feitos.
    wire_from: Option<(i32, i32)>,
    wire_run: Vec<(i32, i32)>,
    drag: Option<Drag>,
    /// Campo em que se está a escrever: ver [`Editor::edit_merged`].
    typing: Option<String>,
    pub wiring: Wiring,
    /// Língua dos textos de partida (campo de texto).
    pub lang: AppLanguage,
    /// Cor do balde: a última que se deu a um elemento.
    pub fill_color: i32,
    /// O ficheiro do projeto, para a legenda; vazio antes de o salvar.
    pub file_name: String,
    /// Exibir › Ajustar à grade: o que se põe e se arrasta cai na grelha.
    pub grid_snap: bool,
    /// Shift ao desenhar uma forma: linha a direito ou a 45°, quadrado ou círculo.
    pub constrain: bool,
}

impl Editor {
    pub fn new(mut pages: Vec<ProjectPage>, active: usize, parts: PartsList) -> Self {
        if pages.is_empty() {
            pages.push(blank_page(AppLanguage::default(), 1));
        }
        title_block::stamp(&mut pages, None);
        Self {
            active: active.min(pages.len() - 1),
            pages,
            parts,
            tool: Tool::Select,
            article: None,
            selected: None,
            chosen: HashSet::new(),
            modified: false,
            undo: Vec::new(),
            redo: Vec::new(),
            wire_from: None,
            constrain: false,
            wire_run: Vec::new(),
            drag: None,
            typing: None,
            wiring: Wiring::default(),
            lang: AppLanguage::default(),
            fill_color: rustsimu_core::editing::properties::DEFAULT_FILL_COLOR,
            grid_snap: true,
            file_name: String::new(),
        }
    }

    /// Passa a desenhar como se desenha em `other`: estas escolhas valem para todos os projetos.
    pub fn follow(&mut self, other: &Editor) {
        self.wiring = other.wiring;
        self.grid_snap = other.grid_snap;
        self.fill_color = other.fill_color;
        self.lang = other.lang;
    }

    pub fn doc(&self) -> &SchematicDocument {
        &self.pages[self.active].doc
    }

    pub fn doc_mut(&mut self) -> &mut SchematicDocument {
        &mut self.pages[self.active].doc
    }

    pub fn item(&self, id: i32) -> Option<&SchematicItem> {
        self.doc().items.iter().find(|i| i.id == id)
    }

    pub fn selected_item(&self) -> Option<&SchematicItem> {
        self.item(self.selected?)
    }

    /// Junta uma tabela de peças com o centro em `center` e seleciona-a.
    pub fn insert_parts_table(&mut self, center: (f32, f32)) {
        self.set_tool(Tool::Select);
        let (lang, page, parts) = (self.lang, self.active, self.parts.clone());
        let mut id = 0;
        self.edit_pages(|pages| {
            id = parts_table::place(lang, pages, &parts, page, center);
            true
        });
        self.select(Some(id));
    }

    /// Refaz as tabelas de peças das folhas com o esquema como está, encaixa as réguas nos cilindros
    /// e conta as folhas para as legendas. Diz se alguma coisa mudou.
    pub fn refresh_tables(&mut self) -> bool {
        let counted = title_block::stamp(&mut self.pages, Some(&self.file_name));
        let seated = rulers::refresh(&mut self.pages);
        let seated = mark_held(&mut self.pages) || seated;
        parts_table::refresh(self.lang, &mut self.pages, &self.parts) || counted || seated
    }

    /// Larga o que estiver a meio: seleção, fio e arrasto.
    pub fn cancel(&mut self) {
        self.cancel_drag();
        self.select(None);
        self.end_wire();
    }

    pub fn set_tool(&mut self, tool: Tool) {
        self.cancel();
        self.tool = tool;
        self.article = None;
    }

    /// Muda o cabo do traço `id`, em todas as folhas onde está. Com `key`, alterações seguidas
    /// são um só passo do histórico.
    pub fn change_cable(&mut self, id: i32, change: &CableChange, key: Option<&str>) {
        let page = self.active;
        let set = |pages: &mut [ProjectPage]| cables::change(pages, page, id, change);
        match key {
            Some(key) => self.edit_pages_merged(key, set),
            None => {
                let before = self.pages.clone();
                self.edit_pages(|pages| {
                    set(pages);
                    *pages != before[..]
                });
            }
        }
    }

    /// Os fios escolhidos, se `id` for um deles; senão, só ele.
    pub fn wires_with(&self, id: i32) -> Vec<i32> {
        if !self.chosen.contains(&id) {
            return vec![id];
        }
        let wire = |id: &i32| self.item(*id).is_some_and(SchematicItem::is_conductor);
        self.chosen.iter().copied().filter(wire).collect()
    }

    /// O ponto da grelha, ou o mais próximo com "Ajustar à grade" desligado.
    pub fn grid_point(&self, x: f32, y: f32) -> (i32, i32) {
        editing::snap_point(x, y, self.grid_snap)
    }

    fn snap(&self, x: f32, y: f32, reach: f32) -> (i32, i32) {
        editing::nearest_connection(&self.doc().items, x, y, reach)
            .unwrap_or_else(|| self.grid_point(x, y))
    }
}

#[cfg(test)]
mod tests;
