//! O projeto aberto e a sua edição: ferramenta, seleção, traçado de fios, arrasto e
//! desfazer. Não sabe nada do Slint; as regras vêm de `rustsimu_core::editing`, as
//! mesmas do programa do computador.

use std::collections::HashSet;

use rustsimu_core::drag::DragAttachments;
use rustsimu_core::editing;
use rustsimu_core::i18n::AppLanguage;
use rustsimu_core::library::LibraryPart;
use rustsimu_core::model::{ProjectPage, SchematicDocument, SchematicItem};
use rustsimu_core::pages::{self, PageProperties};
use rustsimu_core::parts::PartsList;
use rustsimu_core::selection::{self, Paste};
use rustsimu_core::transform::{self, Op};
use rustsimu_core::wires;

/// TAG, valor e bornes de uma peça, copiados para outra.
pub type ElementInfo = (String, String, [String; 9]);

const UNDO_LEVELS: usize = 50;
/// Passo com que as peças andam na folha: o mesmo que serve ao encaixe dos fios.
const STEP: i32 = 3;

#[derive(Debug, Clone, PartialEq)]
pub enum Tool {
    Select,
    /// Fio ou tubo, com o código do tipo (fase, neutro, ar, óleo…).
    Wire(i32),
    Text,
    Place(LibraryPart),
    /// Nó de conexão: cada toque põe um.
    Junction,
    /// Forma ou campo de texto: dois toques (início e fim) ou um arrasto.
    Shape(editing::Shape),
    /// Balde: pinta o retângulo ou a elipse que se toca.
    Fill,
}

/// Como estava o projeto antes de uma alteração.
enum Snapshot {
    /// O desenho de uma folha.
    Page {
        page: usize,
        doc: Box<SchematicDocument>,
    },
    /// Todas as folhas, quando se juntou, apagou, moveu ou mudou o nome de uma.
    Pages {
        pages: Vec<ProjectPage>,
        active: usize,
    },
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

struct Drag {
    /// A peça por onde se pegou; as outras da seleção andam com ela.
    id: i32,
    attachments: DragAttachments,
    before: SchematicDocument,
    /// Onde o dedo pegou, em relação à origem da peça.
    grip: (f32, f32),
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
}

pub struct Editor {
    /// Folhas do projeto, nunca vazio, e a que está à vista.
    pub pages: Vec<ProjectPage>,
    pub active: usize,
    pub parts: PartsList,
    pub tool: Tool,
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
    /// Exibir › Ajustar à grade: o que se põe e se arrasta cai na grelha.
    pub grid_snap: bool,
    /// Shift ao desenhar uma forma: linha a direito ou a 45°, quadrado ou círculo.
    pub constrain: bool,
}

pub fn blank_page(lang: AppLanguage, number: usize) -> ProjectPage {
    ProjectPage::new(
        number,
        lang.format("Folha {}", &[&number]),
        SchematicDocument::default(),
    )
}

impl Editor {
    pub fn new(mut pages: Vec<ProjectPage>, active: usize, parts: PartsList) -> Self {
        if pages.is_empty() {
            pages.push(blank_page(AppLanguage::default(), 1));
        }
        Self {
            active: active.min(pages.len() - 1),
            pages,
            parts,
            tool: Tool::Select,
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
            fill_color: rustsimu_core::properties::DEFAULT_FILL_COLOR,
            grid_snap: true,
        }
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

    pub fn show_page(&mut self, index: usize) {
        self.cancel();
        self.active = index.min(self.pages.len() - 1);
    }

    /// Junta uma folha em branco em `at` (no fim, se passar) e mostra-a.
    pub fn insert_page(&mut self, at: usize, lang: AppLanguage) {
        let page = blank_page(lang, self.pages.len() + 1);
        self.restructure(|pages, _| Some(pages::insert(pages, at, page)));
    }

    /// Junta uma folha em branco a seguir à que está à vista (Ctrl+T).
    pub fn add_page(&mut self, lang: AppLanguage) {
        self.insert_page(self.active + 1, lang);
    }

    /// Apaga a folha `index`; a última não se apaga.
    pub fn delete_page(&mut self, index: usize) -> bool {
        self.restructure(|pages, active| pages::remove(pages, active, index))
    }

    /// Leva a folha `from` para a posição `to`.
    pub fn move_page(&mut self, from: usize, to: usize) -> bool {
        self.restructure(|pages, active| pages::move_to(pages, active, from, to))
    }

    pub fn rename_page(&mut self, index: usize, name: &str) -> bool {
        let name = name.trim();
        if name.is_empty() || self.pages.get(index).is_none_or(|p| p.name == name) {
            return false;
        }
        self.restructure(|pages, active| {
            pages[index].name = name.to_string();
            Some(active)
        })
    }

    /// Escreve as propriedades da folha à vista; diz se mudou alguma coisa.
    pub fn set_page_properties(&mut self, props: &PageProperties) -> bool {
        let mut page = self.pages[self.active].clone();
        props.apply(&mut page);
        if page == self.pages[self.active] {
            return false;
        }
        page.doc.sim.invalidate_cache();
        self.restructure(|pages, active| {
            pages[active] = page;
            Some(active)
        })
    }

    /// Título, entidade, autor e revisão em todas as folhas; diz se alguma coisa mudou.
    pub fn set_project_info(&mut self, info: &rustsimu_core::pages::ProjectInfo) -> bool {
        self.restructure(|pages, active| info.apply(pages).then_some(active))
    }

    /// Altera peças de várias folhas sem mudar a seleção nem a folha à vista; tudo se
    /// desfaz de uma vez. `change` diz se mudou alguma coisa.
    pub fn edit_pages(&mut self, change: impl FnOnce(&mut [ProjectPage]) -> bool) -> bool {
        let before = self.pages.clone();
        if !change(&mut self.pages) {
            return false;
        }
        for page in &mut self.pages {
            page.doc.sim.invalidate_cache();
        }
        self.push_undo(Snapshot::Pages {
            pages: before,
            active: self.active,
        });
        true
    }

    /// Muda as folhas e guarda-as como estavam no histórico. `change` recebe as folhas
    /// e a que está à vista e devolve a que fica à vista, ou `None` se nada mudou.
    fn restructure(
        &mut self,
        change: impl FnOnce(&mut Vec<ProjectPage>, usize) -> Option<usize>,
    ) -> bool {
        self.cancel();
        let before = self.pages.clone();
        let Some(active) = change(&mut self.pages, self.active) else {
            return false;
        };
        self.push_undo(Snapshot::Pages {
            pages: before,
            active: self.active,
        });
        self.active = active.min(self.pages.len() - 1);
        true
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
    }

    fn record(&mut self, doc: SchematicDocument) {
        let page = self.active;
        let doc = Box::new(doc);
        self.push_undo(Snapshot::Page { page, doc });
    }

    fn push_undo(&mut self, snapshot: Snapshot) {
        if self.undo.len() >= UNDO_LEVELS {
            self.undo.remove(0);
        }
        self.undo.push(snapshot);
        self.redo.clear();
        self.typing = None;
        self.modified = true;
    }

    /// Altera a folha à vista e guarda-a no histórico, se mudou mesmo.
    pub fn edit(&mut self, change: impl FnOnce(&mut SchematicDocument)) -> bool {
        let before = self.doc().clone();
        change(self.doc_mut());
        let changed = *self.doc() != before;
        self.forget_missing();
        if changed {
            self.doc_mut().sim.invalidate_cache();
            self.record(before);
        }
        changed
    }

    /// Como `edit`, mas alterações seguidas com a mesma `key` são um só passo do
    /// histórico: escrever uma palavra desfaz-se de uma vez.
    pub fn edit_merged(&mut self, key: &str, change: impl FnOnce(&mut SchematicDocument)) {
        if self.typing.as_deref() == Some(key) {
            change(self.doc_mut());
            self.doc_mut().sim.invalidate_cache();
            self.modified = true;
        } else if self.edit(change) {
            self.typing = Some(key.to_string());
        }
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty() || self.wire_from.is_some()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    /// Repõe a folha anterior. Com um fio a meio, tira só o último canto.
    /// A alteração pode ser noutra folha, que passa a ser a que está à vista.
    pub fn undo(&mut self) -> bool {
        self.cancel_drag();
        if self.wire_from.is_some() {
            self.wire_from = self.wire_run.pop();
            if self.wire_from.is_none() {
                return true;
            }
        } else {
            self.select(None);
        }
        self.travel(true)
    }

    pub fn redo(&mut self) -> bool {
        self.cancel();
        self.travel(false)
    }

    fn travel(&mut self, back: bool) -> bool {
        let (from, to) = if back {
            (&mut self.undo, &mut self.redo)
        } else {
            (&mut self.redo, &mut self.undo)
        };
        let Some(snapshot) = from.pop() else {
            return false;
        };
        self.typing = None;
        match snapshot {
            Snapshot::Page { page, doc } => {
                let doc = Box::new(std::mem::replace(&mut self.pages[page].doc, *doc));
                to.push(Snapshot::Page { page, doc });
                self.active = page;
            }
            Snapshot::Pages { pages, active } => {
                let pages = std::mem::replace(&mut self.pages, pages);
                to.push(Snapshot::Pages {
                    pages,
                    active: self.active,
                });
                self.active = active.min(self.pages.len() - 1);
            }
        }
        self.forget_missing();
        self.modified = true;
        true
    }

    /// Peça ou fio debaixo do dedo. Um toque ao lado ainda conta, até `reach` unidades.
    pub fn hit(&self, x: f32, y: f32, reach: f32) -> Option<i32> {
        const AROUND: [(f32, f32); 9] = [
            (0.0, 0.0),
            (1.0, 0.0),
            (-1.0, 0.0),
            (0.0, 1.0),
            (0.0, -1.0),
            (0.7, 0.7),
            (-0.7, 0.7),
            (0.7, -0.7),
            (-0.7, -0.7),
        ];
        AROUND.iter().find_map(|(dx, dy)| {
            let (x, y) = (x + dx * reach, y + dy * reach);
            editing::hit_test(&self.doc().items, x.round() as i32, y.round() as i32)
        })
    }

    /// O ponto da grelha, ou o mais próximo com "Ajustar à grade" desligado.
    pub fn grid_point(&self, x: f32, y: f32) -> (i32, i32) {
        editing::snap_point(x, y, self.grid_snap)
    }

    fn snap(&self, x: f32, y: f32, reach: f32) -> (i32, i32) {
        editing::nearest_connection(&self.doc().items, x, y, reach)
            .unwrap_or_else(|| self.grid_point(x, y))
    }

    /// Seleciona só `id`, com o seu grupo; `None` larga a seleção.
    pub fn select(&mut self, id: Option<i32>) {
        let id = id.filter(|id| self.item(*id).is_some());
        self.selected = id;
        self.chosen = match id {
            Some(id) => selection::group_of(&self.doc().items, id)
                .into_iter()
                .collect(),
            None => HashSet::new(),
        };
    }

    /// Seleciona `ids` (com os grupos), em vez da seleção ou juntando-os a ela.
    pub fn select_many(&mut self, ids: impl IntoIterator<Item = i32>, add: bool) {
        let more = selection::with_groups(&self.doc().items, ids);
        if !add {
            self.chosen.clear();
        }
        self.chosen.extend(more);
        self.keep_primary();
    }

    /// Tira da seleção as peças que já não estão na folha.
    fn forget_missing(&mut self) {
        let doc = &self.pages[self.active].doc;
        self.chosen
            .retain(|id| doc.items.iter().any(|i| i.id == *id));
        self.keep_primary();
    }

    /// A principal tem de estar na seleção: senão passa a ser a primeira da folha.
    fn keep_primary(&mut self) {
        if self.selected.is_some_and(|id| self.chosen.contains(&id)) {
            return;
        }
        let chosen = &self.chosen;
        self.selected = self
            .doc()
            .items
            .iter()
            .map(|i| i.id)
            .find(|id| chosen.contains(id));
    }

    /// Seleciona o que está debaixo do dedo; `false` se não há lá nada.
    pub fn select_at(&mut self, x: f32, y: f32, reach: f32) -> bool {
        let hit = self.hit(x, y, reach);
        self.select(hit);
        hit.is_some()
    }

    /// O fim de uma forma, com o Shift a endireitá-la ([`Editor::constrain`]).
    fn shape_end(&self, shape: editing::Shape, from: (i32, i32), to: (i32, i32)) -> (i32, i32) {
        editing::constrain_shape(shape == editing::Shape::Line, from, to, self.constrain)
    }

    /// Alt + clique: seleciona a peça de baixo, quando estão umas por cima das outras.
    pub fn cycle_at(&mut self, x: f32, y: f32) -> bool {
        let at = (x.round() as i32, y.round() as i32);
        let hit = editing::cycle_hit(&self.doc().items, self.selected, at.0, at.1);
        self.select(hit);
        hit.is_some()
    }

    /// Ctrl + clique: põe ou tira da seleção o que está debaixo do rato.
    pub fn toggle_at(&mut self, x: f32, y: f32, reach: f32) -> bool {
        let Some(id) = self.hit(x, y, reach) else {
            return false;
        };
        let mut chosen = std::mem::take(&mut self.chosen);
        selection::toggle(&self.doc().items, &mut chosen, id);
        self.chosen = chosen;
        if self.chosen.contains(&id) {
            self.selected = Some(id);
        }
        self.keep_primary();
        true
    }

    /// Seleciona o que toca o retângulo de `a` a `b`, em unidades da folha.
    pub fn select_rect(&mut self, a: (f32, f32), b: (f32, f32), add: bool) {
        let round = |p: (f32, f32)| (p.0.round() as i32, p.1.round() as i32);
        let ids = selection::touching_rect(&self.doc().items, round(a), round(b));
        self.select_many(ids, add);
    }

    pub fn select_all(&mut self) {
        let ids: Vec<i32> = self.doc().items.iter().map(|i| i.id).collect();
        self.select_many(ids, false);
    }

    pub fn invert_selection(&mut self) {
        let ids: Vec<i32> = (self.doc().items.iter())
            .map(|i| i.id)
            .filter(|id| !self.chosen.contains(id))
            .collect();
        self.chosen.clear();
        self.chosen.extend(ids);
        self.keep_primary();
    }

    /// Cópias das peças selecionadas, para colar depois.
    pub fn copy(&self) -> Vec<SchematicItem> {
        selection::copy(&self.doc().items, &self.chosen)
    }

    /// Cola `pieces` e seleciona-as; devolve quantas.
    pub fn paste(&mut self, pieces: Vec<SchematicItem>, how: Paste) -> usize {
        if pieces.is_empty() {
            return 0;
        }
        self.cancel();
        let mut ids = Vec::new();
        self.edit(|doc| ids = selection::paste(doc, pieces, how));
        self.select_many(ids.iter().copied(), false);
        ids.len()
    }

    /// Duplica a seleção ao lado; devolve quantas peças.
    pub fn duplicate(&mut self) -> usize {
        let pieces = self.copy();
        self.paste(pieces, Paste::Duplicate(10))
    }

    /// Junta a seleção num grupo e devolve o seu número; precisa de duas peças.
    pub fn group(&mut self) -> Option<u32> {
        let chosen = self.chosen.clone();
        let mut made = None;
        self.edit(|doc| made = selection::group(doc, &chosen));
        made
    }

    /// Desfaz os grupos da seleção; devolve quantas peças ficaram soltas.
    pub fn ungroup(&mut self) -> usize {
        let chosen = self.chosen.clone();
        let mut count = 0;
        self.edit(|doc| count = selection::ungroup(doc, &chosen));
        count
    }

    /// TAG, valor e bornes da peça principal, para os pôr noutra (Ctrl+Alt+C).
    pub fn copy_info(&self) -> Option<ElementInfo> {
        let item = self.selected_item()?;
        Some((item.tag.clone(), item.value.clone(), item.pins.clone()))
    }

    /// Põe na peça principal a TAG, o valor e os bornes copiados (Ctrl+Alt+V).
    pub fn paste_info(&mut self, info: &ElementInfo) -> bool {
        let Some(id) = self.selected else {
            return false;
        };
        self.edit(|doc| {
            if let Some(item) = doc.items.iter_mut().find(|i| i.id == id) {
                item.tag.clone_from(&info.0);
                item.value.clone_from(&info.1);
                item.pins.clone_from(&info.2);
            }
        })
    }

    /// Move a seleção `dx`, `dy` passos, com os fios ligados.
    pub fn nudge(&mut self, dx: i32, dy: i32) -> bool {
        if self.chosen.is_empty() {
            return false;
        }
        let moved = self.chosen.clone();
        self.edit(|doc| {
            DragAttachments::capture(&doc.items, moved).translate(
                &mut doc.items,
                dx * STEP,
                dy * STEP,
            );
        })
    }

    /// Põe a seleção na grelha, alinhada pela primeira peça.
    pub fn align_to_grid(&mut self) -> bool {
        let moved = self.chosen.clone();
        match selection::grid_offset(&self.doc().items, &moved, STEP) {
            Some((dx, dy)) if (dx, dy) != (0, 0) => self.edit(|doc| {
                DragAttachments::capture(&doc.items, moved).translate(&mut doc.items, dx, dy);
            }),
            _ => false,
        }
    }

    /// Toque na folha em `(x, y)`, com a ferramenta atual. `reach` é a folga do dedo.
    pub fn tap(&mut self, x: f32, y: f32, reach: f32) -> Tapped {
        match self.tool.clone() {
            Tool::Select => {
                let hit = self.hit(x, y, reach);
                let alone: HashSet<i32> = hit
                    .map(|id| selection::group_of(&self.doc().items, id))
                    .into_iter()
                    .flatten()
                    .collect();
                if hit == self.selected && alone == self.chosen {
                    return Tapped::Nothing;
                }
                self.select(hit);
                Tapped::Selection
            }
            Tool::Wire(tipo) => {
                let at = self.snap(x, y, reach);
                self.wire_to(tipo, at)
            }
            Tool::Text => {
                let at = self.grid_point(x, y);
                let mut id = 0;
                self.edit(|doc| {
                    id = doc.next_id();
                    let mut item = SchematicItem::new_graphic(id, 8, at.0, at.1, at.0, at.1);
                    item.trailing_str = "Texto".into();
                    item.sync_text_bounds();
                    doc.items.push(item);
                });
                self.tool = Tool::Select;
                self.select(Some(id));
                Tapped::NewText(id)
            }
            Tool::Fill => {
                let Some(id) = editing::closed_shape_at(self.doc(), x, y) else {
                    return Tapped::Selection;
                };
                let color = self.fill_color;
                let filled = self.edit(|doc| {
                    if let Some(item) = doc.items.iter_mut().find(|i| i.id == id) {
                        rustsimu_core::model::apply_fill_bucket_to_item(item, color);
                    }
                });
                if filled {
                    Tapped::Changed
                } else {
                    Tapped::Selection
                }
            }
            Tool::Junction => {
                let at = self.grid_point(x, y);
                self.edit(|doc| {
                    editing::place_junction(doc, at);
                });
                Tapped::Changed
            }
            Tool::Shape(shape) => {
                let at = self.grid_point(x, y);
                // O primeiro toque marca o início, como o fio; o segundo desenha.
                let Some(from) = self.wire_from.take() else {
                    self.wire_from = Some(at);
                    return Tapped::Selection;
                };
                let at = self.shape_end(shape, from, at);
                let mut id = None;
                let lang = self.lang;
                self.edit(|doc| id = editing::place_shape(doc, lang, shape, from, at));
                self.select(id);
                match (shape, id) {
                    (_, None) => Tapped::Selection,
                    (editing::Shape::TextField, Some(id)) => {
                        self.tool = Tool::Select;
                        Tapped::NewText(id)
                    }
                    _ => Tapped::Changed,
                }
            }
            Tool::Place(part) => {
                let at = self.grid_point(x, y);
                let mut id = None;
                let connect = self.wiring.connect;
                self.edit(|doc| id = editing::place_part_wired(doc, &part, at, 0, connect));
                self.tool = Tool::Select;
                self.select(id);
                if id.is_some() {
                    Tapped::Changed
                } else {
                    Tapped::Nothing
                }
            }
        }
    }

    /// Começa o fio em `at`, ou leva-o até lá: num borne ou noutro fio liga e termina;
    /// no vazio faz um canto; no ponto de onde vem, larga-o.
    fn wire_to(&mut self, tipo: i32, at: (i32, i32)) -> Tapped {
        let Some(from) = self.wire_from else {
            self.wire_from = Some(at);
            return Tapped::Selection;
        };
        if from == at {
            self.end_wire();
            return Tapped::Selection;
        }
        let ends = wires::is_connection_point(&self.doc().items, at.0, at.1);
        let first = self.wire_run.is_empty();
        self.edit(|doc| editing::draw_wire(doc, tipo, from, at, first));
        if ends {
            self.end_wire();
        } else {
            self.wire_run.push(from);
            self.wire_from = Some(at);
        }
        Tapped::Changed
    }

    pub fn end_wire(&mut self) {
        self.wire_from = None;
        self.wire_run.clear();
    }

    /// Ponta do fio a meio, para a mostrar na folha.
    pub fn wire_from(&self) -> Option<(i32, i32)> {
        self.wire_from
    }

    /// Um arrasto com a ferramenta Fio só desenha se sair de um borne, de um fio ou da
    /// ponta que está a meio; de outro sítio move a folha.
    pub fn start_wire_drag(&mut self, x: f32, y: f32, reach: f32) -> bool {
        // Uma forma desenha-se a arrastar de onde se quiser.
        if matches!(self.tool, Tool::Shape(_)) {
            self.wire_from = Some(self.grid_point(x, y));
            return true;
        }
        if !matches!(self.tool, Tool::Wire(_)) {
            return false;
        }
        let near = |p: (i32, i32)| (p.0 as f32 - x).hypot(p.1 as f32 - y) <= reach;
        if self.wire_from.is_some_and(near) {
            return true;
        }
        let Some(at) = editing::nearest_connection(&self.doc().items, x, y, reach) else {
            return false;
        };
        self.end_wire();
        self.wire_from = Some(at);
        true
    }

    /// Caminho que o fio faria até ao dedo.
    pub fn wire_preview(&self, x: f32, y: f32, reach: f32) -> Vec<wires::Segment> {
        match (self.wire_from, &self.tool) {
            (Some(from), Tool::Shape(shape)) => {
                let to = self.shape_end(*shape, from, self.grid_point(x, y));
                if *shape == editing::Shape::Line {
                    return vec![(from, to)];
                }
                // As outras formas mostram a caixa onde ficam.
                let (a, b) = ((from.0, to.1), (to.0, from.1));
                vec![(from, a), (a, to), (to, b), (b, from)]
            }
            (Some(from), _) => wires::orthogonal_route(from, self.snap(x, y, reach)),
            (None, _) => Vec::new(),
        }
    }

    /// Começa a arrastar a seleção, se o dedo pegou numa das suas peças. Com o rato
    /// (`grab`) também se pega numa peça por selecionar, que passa a ser a seleção.
    pub fn start_drag(&mut self, x: f32, y: f32, reach: f32, grab: bool) -> bool {
        if self.tool != Tool::Select {
            return false;
        }
        let near = |item: &SchematicItem| {
            let (x1, y1, x2, y2) = transform::item_bounds(item);
            x >= x1 as f32 - reach
                && x <= x2 as f32 + reach
                && y >= y1 as f32 - reach
                && y <= y2 as f32 + reach
        };
        let held = self
            .selected_item()
            .filter(|i| near(i))
            .map(|i| i.id)
            .or_else(|| {
                let chosen = &self.chosen;
                let hit = self.hit(x, y, reach).filter(|id| chosen.contains(id));
                hit.or_else(|| {
                    (self.doc().items.iter())
                        .find(|i| chosen.contains(&i.id) && near(i))
                        .map(|i| i.id)
                })
            });
        let id = match held {
            Some(id) => id,
            None if grab => match self.hit(x, y, reach) {
                Some(id) => {
                    self.select(Some(id));
                    id
                }
                None => return false,
            },
            None => return false,
        };
        let Some(item) = self.item(id) else {
            return false;
        };
        let grip = (x - item.x1 as f32, y - item.y1 as f32);
        let moved = selection::with_groups(&self.doc().items, self.chosen.iter().copied());
        self.drag = Some(Drag {
            id,
            attachments: DragAttachments::capture(&self.doc().items, moved),
            before: self.doc().clone(),
            grip,
        });
        true
    }

    /// Ctrl + arrastar, como no Iced: a peça debaixo do rato (com a seleção, se for
    /// dela) é copiada no mesmo sítio e é a cópia que anda. Soltar e desfazer são um só
    /// passo; cancelar não deixa a cópia.
    pub fn start_copy_drag(&mut self, x: f32, y: f32, reach: f32) -> bool {
        if self.tool != Tool::Select {
            return false;
        }
        let Some(hit) = self.hit(x, y, reach) else {
            return false;
        };
        if !self.chosen.contains(&hit) {
            self.select(Some(hit));
        }
        let pieces = self.copy();
        let Some(index) = pieces.iter().position(|i| i.id == hit) else {
            return false;
        };
        let before = self.doc().clone();
        let ids = selection::paste(self.doc_mut(), pieces, Paste::Duplicate(0));
        let Some(&id) = ids.get(index) else {
            *self.doc_mut() = before;
            return false;
        };
        self.select_many(ids.iter().copied(), false);
        self.selected = Some(id);
        let Some(item) = self.item(id) else {
            return false;
        };
        let grip = (x - item.x1 as f32, y - item.y1 as f32);
        let moved = selection::with_groups(&self.doc().items, ids.iter().copied());
        self.drag = Some(Drag {
            id,
            attachments: DragAttachments::only(moved),
            before,
            grip,
        });
        true
    }

    /// Leva a peça para debaixo do dedo, com os fios ligados. Diz se andou.
    /// A peça que se está a arrastar e onde está a sua origem, para as guias.
    pub fn dragged_anchor(&self) -> Option<(i32, (i32, i32))> {
        let id = self.drag.as_ref()?.id;
        let item = self.item(id)?;
        Some((id, (item.x1, item.y1)))
    }

    pub fn drag_to(&mut self, x: f32, y: f32) -> bool {
        let Some(drag) = &self.drag else {
            return false;
        };
        let Some(item) = self.item(drag.id) else {
            return false;
        };
        let steps = |to: f32, at: i32| ((to - at as f32) / STEP as f32).round() as i32 * STEP;
        let dx = steps(x - drag.grip.0, item.x1);
        let dy = steps(y - drag.grip.1, item.y1);
        if (dx, dy) == (0, 0) {
            return false;
        }
        let mut attachments = drag.attachments.clone();
        if self.wiring.disconnect {
            // Os fios saem logo no primeiro passo; depois já não há o que levar.
            attachments.disconnect(&mut self.doc_mut().items);
            if let Some(drag) = &mut self.drag {
                drag.attachments = attachments.clone();
            }
        }
        attachments.translate(&mut self.doc_mut().items, dx, dy);
        true
    }

    pub fn end_drag(&mut self) {
        if let Some(drag) = self.drag.take() {
            // O arrasto pode ter deixado fios na diagonal: ganham um canto.
            wires::straighten(self.doc_mut());
            if *self.doc() != drag.before {
                self.doc_mut().sim.invalidate_cache();
                self.record(drag.before);
            }
        }
    }

    pub fn cancel_drag(&mut self) {
        if let Some(drag) = self.drag.take() {
            *self.doc_mut() = drag.before;
            // Uma cópia de Ctrl + arrastar já não existe.
            self.forget_missing();
        }
    }

    /// Roda ou espelha a seleção à volta do seu centro.
    pub fn transform(&mut self, op: Op) -> bool {
        if self.chosen.is_empty() {
            return false;
        }
        let chosen = self.chosen.clone();
        self.edit(|doc| {
            transform::transform_selection(doc, &chosen, op, STEP);
        })
    }

    /// Apaga a seleção; devolve quantas peças.
    pub fn delete_selected(&mut self) -> usize {
        let chosen = std::mem::take(&mut self.chosen);
        self.selected = None;
        let count = chosen.len();
        if count > 0 {
            self.edit(|doc| doc.items.retain(|i| !chosen.contains(&i.id)));
        }
        count
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn editor() -> Editor {
        Editor::new(Vec::new(), 0, PartsList::default())
    }

    fn place(e: &mut Editor, tipo: i32, x: f32, y: f32) -> i32 {
        e.set_tool(Tool::Place(LibraryPart::Native(tipo)));
        assert_eq!(e.tap(x, y, 2.0), Tapped::Changed);
        assert_eq!(e.tool, Tool::Select, "depois de colocar volta a selecionar");
        e.selected.expect("a peça nova fica selecionada")
    }

    #[test]
    fn escrever_uma_palavra_e_um_so_passo() {
        let mut e = editor();
        let id = place(&mut e, 9000, 30.0, 30.0);
        let write = |e: &mut Editor, key: &str, text: &str| {
            e.edit_merged(key, |doc| doc.items[0].tag = text.into());
        };
        let before = e.item(id).unwrap().tag.clone();
        for text in ["K", "KM", "KM7"] {
            write(&mut e, "nome", text);
        }
        write(&mut e, "outro campo", "KM8");
        e.undo();
        assert_eq!(e.item(id).unwrap().tag, "KM7");
        // Depois de desfazer, o que se escreve é um passo novo.
        write(&mut e, "nome", "KM9");
        e.undo();
        assert_eq!(e.item(id).unwrap().tag, "KM7");
        e.undo();
        assert_eq!(e.item(id).unwrap().tag, before);
    }

    #[test]
    fn colocar_ligar_mover_e_desfazer() {
        let mut e = editor();
        let button = place(&mut e, 8000, 60.0, 60.0);
        let pins = rustsimu_core::sim::graph::item_pin_points(e.item(button).unwrap());
        let (px, py) = pins[0];

        e.set_tool(Tool::Wire(4000));
        assert!(e.start_wire_drag(px as f32 + 1.0, py as f32, 3.0));
        let to = (px as f32 + 30.0, py as f32 - 30.0);
        assert_eq!(e.wire_preview(to.0, to.1, 3.0).len(), 2, "um canto");
        assert_eq!(e.tap(to.0, to.1, 3.0), Tapped::Changed);
        assert!(e.wire_from().is_some(), "acabou no vazio: continua");
        e.set_tool(Tool::Select);

        // Só se arrasta o que está selecionado, e os fios vão atrás.
        assert!(!e.start_drag(60.0, 60.0, 2.0, false));
        e.tap(px as f32, (py + pins[1].1) as f32 / 2.0, 2.0);
        assert_eq!(e.selected, Some(button));
        let before = e.doc().clone();
        assert!(e.start_drag(60.0, 66.0, 2.0, false));
        assert!(e.drag_to(72.0, 66.0));
        assert!(!e.drag_to(72.5, 66.0), "menos de um passo não mexe");
        e.end_drag();
        let moved = rustsimu_core::sim::graph::item_pin_points(e.item(button).unwrap())[0];
        assert_eq!(moved, (px + 12, py));
        assert!(wires::is_connection_point(
            &e.doc()
                .items
                .iter()
                .filter(|i| i.is_wire())
                .cloned()
                .collect::<Vec<_>>(),
            moved.0,
            moved.1
        ));
        assert!(e.undo());
        assert_eq!(*e.doc(), before);
        assert!(e.redo());
        assert!(e.undo() && e.undo() && e.undo());
        assert!(!e.undo() && e.doc().items.is_empty());
        assert!(e.modified);
    }

    #[test]
    fn nos_formas_e_campo_de_texto() {
        use rustsimu_core::editing::Shape;
        let mut e = editor();
        e.set_tool(Tool::Junction);
        assert_eq!(e.tap(30.0, 30.0, 2.0), Tapped::Changed);
        assert_eq!(e.tap(60.0, 30.0, 2.0), Tapped::Changed);
        assert_eq!(e.doc().items.iter().filter(|i| i.is_junction()).count(), 2);

        // Dois toques: o primeiro marca, o segundo desenha; a caixa mostra-se a meio.
        e.set_tool(Tool::Shape(Shape::Rect));
        assert_eq!(e.tap(90.0, 90.0, 2.0), Tapped::Selection);
        assert_eq!(e.wire_preview(150.0, 120.0, 2.0).len(), 4);
        assert_eq!(e.tap(150.0, 120.0, 2.0), Tapped::Changed);
        let rect = e.selected_item().unwrap();
        assert_eq!((rect.tipo, rect.x1, rect.y2), (2, 90, 120));
        assert_eq!(e.wire_from(), None);

        // O balde pinta o retângulo por dentro, com a última cor escolhida.
        let rect_id = rect.id;
        e.fill_color = 0x00E5_3935;
        e.set_tool(Tool::Fill);
        assert_eq!(e.tap(120.0, 105.0, 2.0), Tapped::Changed);
        let filled = e.item(rect_id).unwrap();
        assert_eq!((filled.tipo, filled.color), (4, 0x00E5_3935));
        assert_eq!(e.tap(400.0, 400.0, 2.0), Tapped::Selection);

        // A arrastar: a linha sai de onde se pegou.
        e.set_tool(Tool::Shape(Shape::Line));
        assert!(e.start_wire_drag(30.0, 150.0, 2.0));
        assert_eq!(e.wire_preview(90.0, 150.0, 2.0).len(), 1);
        assert_eq!(e.tap(90.0, 150.0, 2.0), Tapped::Changed);
        assert_eq!(e.selected_item().unwrap().tipo, 1);

        // Um toque duplo no mesmo sítio põe o campo de texto e pede o texto.
        e.set_tool(Tool::Shape(Shape::TextField));
        e.tap(200.0, 200.0, 2.0);
        assert!(matches!(e.tap(200.0, 200.0, 2.0), Tapped::NewText(_)));
        assert_eq!(e.tool, Tool::Select);
        let field = e.selected_item().unwrap();
        assert_eq!((field.tipo, field.subvariant), (8, 1));
        assert!(e.undo());
        assert!(e.selected_item().is_none_or(|i| i.tipo != 8));
    }

    #[test]
    fn ctrl_arrastar_leva_uma_copia() {
        let mut e = editor();
        let a = place(&mut e, 8000, 60.0, 60.0);
        let x0 = e.item(a).unwrap().x1;
        // Um fio ligado ao original não vai com a cópia.
        let (px, py) = rustsimu_core::sim::graph::item_pin_points(e.item(a).unwrap())[0];
        e.set_tool(Tool::Wire(4000));
        assert!(e.start_wire_drag(px as f32 + 1.0, py as f32, 3.0));
        e.tap(px as f32 + 30.0, py as f32 - 30.0, 3.0);
        e.set_tool(Tool::Select);
        let wires = |e: &Editor| -> Vec<SchematicItem> {
            e.doc()
                .items
                .iter()
                .filter(|i| i.is_wire())
                .cloned()
                .collect()
        };
        let drawn = wires(&e);
        let parts = e.doc().items.len();
        let grip = e
            .item(a)
            .map(|i| (i.x1 as f32 + 1.0, i.y1 as f32 + 1.0))
            .unwrap();
        e.select(None);
        assert!(e.start_copy_drag(grip.0, grip.1, 2.0));
        assert!(e.drag_to(grip.0 + 60.0, grip.1));
        e.end_drag();
        assert_eq!(e.doc().items.len(), parts + 1);
        assert_eq!(e.item(a).unwrap().x1, x0, "o original fica");
        assert_eq!(wires(&e), drawn, "os fios do original ficam");
        let copy = e.selected.unwrap();
        assert_ne!(copy, a);
        assert_eq!(e.item(copy).unwrap().x1, x0 + 60);
        assert_ne!(e.item(copy).unwrap().tag, e.item(a).unwrap().tag);
        assert!(e.undo());
        assert_eq!(e.doc().items.len(), parts, "um só passo");

        // Cancelado, não fica cópia nem seleção dela.
        assert!(e.start_copy_drag(grip.0, grip.1, 2.0));
        e.cancel_drag();
        assert_eq!(e.doc().items.len(), parts);
        assert!(e.chosen.iter().all(|id| e.item(*id).is_some()));
    }

    #[test]
    fn desligar_ao_mover_deixa_o_fio_para_tras() {
        let mut e = editor();
        e.wiring.disconnect = true;
        let button = place(&mut e, 8000, 60.0, 60.0);
        let pins = rustsimu_core::sim::graph::item_pin_points(e.item(button).unwrap());
        let (px, py) = pins[0];
        e.set_tool(Tool::Wire(4000));
        assert!(e.start_wire_drag(px as f32 + 1.0, py as f32, 3.0));
        e.tap(px as f32 + 30.0, py as f32 - 30.0, 3.0);
        e.set_tool(Tool::Select);
        let wires = |e: &Editor| e.doc().items.iter().filter(|i| i.is_wire()).count();
        let drawn = wires(&e);
        e.tap(px as f32, (py + pins[1].1) as f32 / 2.0, 2.0);
        assert!(e.start_drag(60.0, 66.0, 2.0, false));
        assert!(e.drag_to(72.0, 66.0));
        assert!(e.drag_to(84.0, 66.0));
        e.end_drag();
        // Sai o troço ligado à peça; o outro (depois do canto) fica onde estava.
        assert_eq!(wires(&e), drawn - 1, "o fio ligado sai");
        let pin = rustsimu_core::sim::graph::item_pin_points(e.item(button).unwrap())[0];
        let left: Vec<_> = e
            .doc()
            .items
            .iter()
            .filter(|i| i.is_wire())
            .cloned()
            .collect();
        assert!(!wires::is_connection_point(&left, pin.0, pin.1));
        assert!(e.undo());
        assert_eq!(wires(&e), drawn, "e volta ao desfazer");
    }

    #[test]
    fn propriedades_do_projeto_em_todas_as_folhas_e_desfazer() {
        let mut e = editor();
        e.add_page(AppLanguage::default());
        let titles: Vec<_> = e
            .pages
            .iter()
            .map(|p| p.doc.title_block.title.clone())
            .collect();
        let mut info = rustsimu_core::pages::ProjectInfo::of(&e.pages, e.active);
        info.title = "QCG-01".into();
        assert!(e.set_project_info(&info));
        assert!(!e.set_project_info(&info), "nada mudou");
        assert!(e.pages.iter().all(|p| p.doc.title_block.title == "QCG-01"));
        assert!(e.undo());
        let back: Vec<_> = e
            .pages
            .iter()
            .map(|p| p.doc.title_block.title.clone())
            .collect();
        assert_eq!(back, titles);
    }

    #[test]
    fn desfazer_com_um_fio_a_meio_tira_o_ultimo_canto() {
        let mut e = editor();
        e.set_tool(Tool::Wire(4000));
        for (x, y) in [(30.0, 30.0), (60.0, 30.0), (60.0, 60.0)] {
            e.tap(x, y, 2.0);
        }
        assert_eq!(e.doc().items.len(), 2);
        assert!(e.undo());
        assert_eq!((e.doc().items.len(), e.wire_from()), (1, Some((60, 30))));
        assert!(e.undo());
        assert_eq!((e.doc().items.len(), e.wire_from()), (0, Some((30, 30))));
        assert!(e.undo());
        assert_eq!(e.wire_from(), None);
        assert!(!e.can_undo());
    }

    #[test]
    fn desfazer_volta_a_folha_que_mudou() {
        let mut e = editor();
        place(&mut e, 8000, 60.0, 60.0);
        e.add_page(AppLanguage::default());
        assert_eq!((e.active, e.pages.len()), (1, 2));
        assert!(e.undo(), "tira a folha nova");
        assert_eq!((e.active, e.pages.len(), e.doc().items.len()), (0, 1, 1));
        assert!(e.undo());
        assert_eq!(e.active, 0);
        assert!(e.doc().items.is_empty());
    }

    #[test]
    fn um_arrasto_interrompido_nao_deixa_nada() {
        let mut e = editor();
        place(&mut e, 8000, 60.0, 60.0);
        let before = e.doc().clone();
        assert!(e.start_drag(60.0, 60.0, 3.0, false) && e.drag_to(90.0, 60.0));
        e.cancel_drag();
        assert_eq!(*e.doc(), before);
        assert!(e.transform(Op::RotateCw) && e.delete_selected() > 0);
        assert!(e.doc().items.is_empty() && e.selected.is_none());
    }

    #[test]
    fn varias_pecas_copiar_colar_e_mover() {
        let mut e = editor();
        let a = place(&mut e, 8000, 60.0, 60.0);
        let b = place(&mut e, 8000, 150.0, 60.0);
        let far = place(&mut e, 8000, 400.0, 300.0);

        // Retângulo à volta das duas primeiras e Ctrl + clique na terceira.
        e.select_rect((40.0, 40.0), (170.0, 90.0), false);
        assert_eq!(e.chosen, HashSet::from([a, b]));
        let at = e
            .item(far)
            .map(|i| (i.x1 as f32 + 1.0, i.y1 as f32 + 1.0))
            .unwrap();
        assert!(e.toggle_at(at.0, at.1, 3.0));
        assert_eq!(e.chosen.len(), 3);
        assert!(e.toggle_at(at.0, at.1, 3.0));
        assert_eq!(e.chosen, HashSet::from([a, b]));

        // Arrastar uma leva as duas.
        let x_b = e.item(b).unwrap().x1;
        let grip = e
            .item(a)
            .map(|i| (i.x1 as f32 + 1.0, i.y1 as f32 + 1.0))
            .unwrap();
        assert!(e.start_drag(grip.0, grip.1, 2.0, false));
        assert!(e.drag_to(grip.0 + 30.0, grip.1));
        e.end_drag();
        assert_eq!(e.item(b).unwrap().x1, x_b + 30);

        // Copiar e colar: peças novas, com outra TAG, e a seleção passa para elas.
        let pieces = e.copy();
        assert_eq!(e.paste(pieces, Paste::Shifted(10)), 2);
        assert_eq!(e.doc().items.len(), 5);
        assert!(!e.chosen.contains(&a) && e.chosen.len() == 2);
        let tags: HashSet<_> = e.doc().items.iter().map(|i| i.tag.clone()).collect();
        assert_eq!(tags.len(), 5, "cada botão com a sua TAG");

        // Setas, agrupar, apagar e desfazer.
        let x0 = e.selected_item().unwrap().x1;
        assert!(e.nudge(1, 0));
        assert_eq!(e.selected_item().unwrap().x1, x0 + STEP);
        assert!(e.group().is_some());
        let first = *e.chosen.iter().next().unwrap();
        e.select(Some(first));
        assert_eq!(e.chosen.len(), 2, "o grupo seleciona-se inteiro");
        assert_eq!(e.delete_selected(), 2);
        assert_eq!(e.doc().items.len(), 3);
        e.undo();
        assert_eq!(e.doc().items.len(), 5);
        e.select_all();
        assert_eq!(e.chosen.len(), 5);
        e.invert_selection();
        assert!(e.chosen.is_empty() && e.selected.is_none());
    }

    #[test]
    fn folhas_inserir_mover_apagar_e_desfazer() {
        let mut e = editor();
        let lang = AppLanguage::default();
        place(&mut e, 8000, 60.0, 60.0);
        e.add_page(lang);
        e.insert_page(0, lang);
        let names = |e: &Editor| e.pages.iter().map(|p| p.name.clone()).collect::<Vec<_>>();
        assert_eq!(e.active, 0);
        assert_eq!(e.pages.iter().map(|p| p.id).collect::<Vec<_>>(), [1, 2, 3]);
        assert!(e.rename_page(0, " Capa "));
        assert!(!e.rename_page(0, "  "));
        assert!(e.move_page(0, 2));
        assert_eq!((e.active, names(&e)[2].as_str()), (2, "Capa"));
        assert_eq!(e.pages[0].doc.items.len(), 1, "o desenho vai com a folha");
        assert!(e.delete_page(0));
        assert_eq!(e.pages.len(), 2);
        assert!(e.undo());
        assert_eq!(e.pages.len(), 3);
        assert_eq!(e.pages[0].doc.items.len(), 1);
        assert!(e.redo());
        assert!(e.delete_page(0) && !e.delete_page(0), "a última fica");

        let mut props = PageProperties::of(&e.pages[e.active]);
        props.title = "Prensa".into();
        assert!(e.set_page_properties(&props));
        assert!(!e.set_page_properties(&props), "igual não conta");
        assert_eq!(e.doc().title_block.title, "Prensa");
    }
}
