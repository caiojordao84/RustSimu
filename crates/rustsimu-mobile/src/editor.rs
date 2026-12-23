//! O projeto aberto e a sua edição: ferramenta, seleção, traçado de fios, arrasto e
//! desfazer. Não sabe nada do Slint; as regras vêm de `rustsimu_core::editing`, as
//! mesmas do programa do computador.

use std::collections::HashSet;

use rustsimu_core::drag::DragAttachments;
use rustsimu_core::editing;
use rustsimu_core::i18n::AppLanguage;
use rustsimu_core::library::LibraryPart;
use rustsimu_core::model::{ProjectPage, SchematicDocument, SchematicItem};
use rustsimu_core::parts::PartsList;
use rustsimu_core::transform::{self, Op};
use rustsimu_core::wires;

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
}

/// Uma folha como estava antes de uma alteração.
struct Snapshot {
    page: usize,
    doc: SchematicDocument,
}

struct Drag {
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
    pub selected: Option<i32>,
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
            modified: false,
            undo: Vec::new(),
            redo: Vec::new(),
            wire_from: None,
            wire_run: Vec::new(),
            drag: None,
            typing: None,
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

    /// Junta uma folha em branco no fim e mostra-a.
    pub fn add_page(&mut self, lang: AppLanguage) {
        self.cancel();
        self.pages.push(blank_page(lang, self.pages.len() + 1));
        self.active = self.pages.len() - 1;
        self.modified = true;
    }

    /// Larga o que estiver a meio: seleção, fio e arrasto.
    pub fn cancel(&mut self) {
        self.cancel_drag();
        self.selected = None;
        self.end_wire();
    }

    pub fn set_tool(&mut self, tool: Tool) {
        self.cancel();
        self.tool = tool;
    }

    fn record(&mut self, doc: SchematicDocument) {
        if self.undo.len() >= UNDO_LEVELS {
            self.undo.remove(0);
        }
        self.undo.push(Snapshot {
            page: self.active,
            doc,
        });
        self.redo.clear();
        self.typing = None;
        self.modified = true;
    }

    /// Altera a folha à vista e guarda-a no histórico, se mudou mesmo.
    pub fn edit(&mut self, change: impl FnOnce(&mut SchematicDocument)) -> bool {
        let before = self.doc().clone();
        change(self.doc_mut());
        let changed = *self.doc() != before;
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
            self.selected = None;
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
        let Some(Snapshot { page, doc }) = from.pop() else {
            return false;
        };
        self.typing = None;
        let doc = std::mem::replace(&mut self.pages[page].doc, doc);
        to.push(Snapshot { page, doc });
        self.active = page;
        self.modified = true;
        true
    }

    /// Peça ou fio debaixo do dedo. Um toque ao lado ainda conta, até `reach` unidades.
    fn hit(&self, x: f32, y: f32, reach: f32) -> Option<i32> {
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

    fn snap(&self, x: f32, y: f32, reach: f32) -> (i32, i32) {
        editing::nearest_connection(&self.doc().items, x, y, reach)
            .unwrap_or_else(|| editing::snap_to_grid(x, y))
    }

    /// Seleciona o que está debaixo do dedo; `false` se não há lá nada.
    pub fn select_at(&mut self, x: f32, y: f32, reach: f32) -> bool {
        self.selected = self.hit(x, y, reach);
        self.selected.is_some()
    }

    /// Toque na folha em `(x, y)`, com a ferramenta atual. `reach` é a folga do dedo.
    pub fn tap(&mut self, x: f32, y: f32, reach: f32) -> Tapped {
        match self.tool.clone() {
            Tool::Select => {
                let hit = self.hit(x, y, reach);
                if hit == self.selected {
                    return Tapped::Nothing;
                }
                self.selected = hit;
                Tapped::Selection
            }
            Tool::Wire(tipo) => {
                let at = self.snap(x, y, reach);
                self.wire_to(tipo, at)
            }
            Tool::Text => {
                let at = editing::snap_to_grid(x, y);
                let mut id = 0;
                self.edit(|doc| {
                    id = doc.next_id();
                    let mut item = SchematicItem::new_graphic(id, 8, at.0, at.1, at.0, at.1);
                    item.trailing_str = "Texto".into();
                    item.sync_text_bounds();
                    doc.items.push(item);
                });
                self.tool = Tool::Select;
                self.selected = Some(id);
                Tapped::NewText(id)
            }
            Tool::Place(part) => {
                let at = editing::snap_to_grid(x, y);
                let mut id = None;
                self.edit(|doc| id = editing::place_part(doc, &part, at, 0));
                self.tool = Tool::Select;
                self.selected = id;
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
        match self.wire_from {
            Some(from) => wires::orthogonal_route(from, self.snap(x, y, reach)),
            None => Vec::new(),
        }
    }

    /// Começa a arrastar a peça selecionada, se o dedo pegou nela.
    pub fn start_drag(&mut self, x: f32, y: f32, reach: f32) -> bool {
        if self.tool != Tool::Select {
            return false;
        }
        let Some(item) = self.selected_item() else {
            return false;
        };
        let (x1, y1, x2, y2) = transform::item_bounds(item);
        let inside = x >= x1 as f32 - reach
            && x <= x2 as f32 + reach
            && y >= y1 as f32 - reach
            && y <= y2 as f32 + reach;
        if !inside {
            return false;
        }
        let id = item.id;
        let grip = (x - item.x1 as f32, y - item.y1 as f32);
        // Um grupo anda junto.
        let moved: HashSet<i32> = match item.group_id {
            None => HashSet::from([id]),
            group => {
                let same = self.doc().items.iter().filter(|i| i.group_id == group);
                same.map(|i| i.id).collect()
            }
        };
        self.drag = Some(Drag {
            id,
            attachments: DragAttachments::capture(&self.doc().items, moved),
            before: self.doc().clone(),
            grip,
        });
        true
    }

    /// Leva a peça para debaixo do dedo, com os fios ligados. Diz se andou.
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
        let attachments = drag.attachments.clone();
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
        }
    }

    pub fn transform(&mut self, op: Op) -> bool {
        let Some(id) = self.selected else {
            return false;
        };
        self.edit(|doc| {
            transform::transform_selection(doc, &HashSet::from([id]), op, STEP);
        })
    }

    pub fn delete_selected(&mut self) -> bool {
        let Some(id) = self.selected.take() else {
            return false;
        };
        self.edit(|doc| doc.items.retain(|i| i.id != id))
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
        assert!(!e.start_drag(60.0, 60.0, 2.0));
        e.tap(px as f32, (py + pins[1].1) as f32 / 2.0, 2.0);
        assert_eq!(e.selected, Some(button));
        let before = e.doc().clone();
        assert!(e.start_drag(60.0, 66.0, 2.0));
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
        assert!(e.undo());
        assert_eq!(e.active, 0);
        assert!(e.doc().items.is_empty());
    }

    #[test]
    fn um_arrasto_interrompido_nao_deixa_nada() {
        let mut e = editor();
        place(&mut e, 8000, 60.0, 60.0);
        let before = e.doc().clone();
        assert!(e.start_drag(60.0, 60.0, 3.0) && e.drag_to(90.0, 60.0));
        e.cancel_drag();
        assert_eq!(*e.doc(), before);
        assert!(e.transform(Op::RotateCw) && e.delete_selected());
        assert!(e.doc().items.is_empty() && e.selected.is_none());
    }
}
