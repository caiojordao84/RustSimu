//! Arrastar o que está escolhido, ou uma ponta de um fio.

use super::place::{segments, STEP};
use super::{Editor, Tool};
use rustsimu_core::editing::drag::DragAttachments;
use rustsimu_core::editing::selection::{self, Paste};
use rustsimu_core::editing::{self, align};
use rustsimu_core::model::{SchematicDocument, SchematicItem};
use rustsimu_core::project::wires;

pub(super) struct Drag {
    /// A peça por onde se pegou; as outras da seleção andam com ela.
    pub(super) id: i32,
    attachments: DragAttachments,
    pub(super) before: SchematicDocument,
    /// Onde o dedo pegou, em relação à origem da peça.
    pub(super) grip: (f32, f32),
    /// Só esta ponta anda, numa figura, num cabo ou num fio (0 ou 1).
    end: Option<usize>,
}

/// O fim de um arrasto: os fios que ficaram na diagonal ganham um canto, e a peça liga-se ao
/// que tem em linha.
fn settle_drag(doc: &mut SchematicDocument, drag: &Drag) -> Vec<align::Link> {
    let wire = doc.items.iter().find(|i| i.id == drag.id && i.is_wire());
    if let (Some(end), Some(wire)) = (drag.end, wire) {
        let at = [(wire.x1, wire.y1), (wire.x2, wire.y2)][end];
        editing::settle_wire_end(doc, at);
        wires::straighten(doc);
        return Vec::new();
    }
    wires::straighten(doc);
    align::settle_moved(doc, drag.id, drag.attachments.loose_part().is_some())
}

impl Editor {
    /// Começa a arrastar a seleção, se o dedo pegou numa das suas peças. Com o rato
    /// (`grab`) também se pega numa peça por selecionar, que passa a ser a seleção.
    pub fn start_drag(&mut self, x: f32, y: f32, reach: f32, grab: bool) -> bool {
        if self.tool != Tool::Select {
            return false;
        }
        let near = |item: &SchematicItem| {
            let (x1, y1, x2, y2) = rustsimu_core::symbols::identity::item_bounds(item);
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
        // Um fio por selecionar anda inteiro; só depois de selecionado se puxa por uma ponta.
        let known = held.is_some();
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
        let end = (self.chosen.len() == 1 && (known || !item.is_wire()))
            .then(|| editing::held_end(item, x, y, reach))
            .flatten();
        let moved = selection::with_groups(&self.doc().items, self.chosen.iter().copied());
        self.drag = Some(Drag {
            id,
            attachments: DragAttachments::capture(&self.doc().items, moved),
            before: self.doc().clone(),
            grip,
            end,
        });
        true
    }

    /// Ctrl + arrastar: a peça debaixo do rato (com a seleção, se for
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
        let ids = selection::paste(&mut self.pages, self.active, pieces, Paste::Duplicate(0));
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
            end: None,
        });
        true
    }

    /// Os fios que vão aparecer ao largar a peça que se está a arrastar.
    pub fn drag_preview(&self) -> Vec<wires::Segment> {
        let Some(drag) = &self.drag else {
            return Vec::new();
        };
        if !self.wiring.connect || self.chosen.len() != 1 || *self.doc() == drag.before {
            return Vec::new();
        }
        let mut doc = self.doc().clone();
        segments(settle_drag(&mut doc, drag))
    }

    /// A peça que se está a arrastar e onde está a sua origem, para as guias.
    pub fn dragged_anchor(&self) -> Option<(i32, (i32, i32))> {
        let id = self.drag.as_ref()?.id;
        let item = self.item(id)?;
        Some((id, (item.x1, item.y1)))
    }

    /// Leva a peça para debaixo do dedo, com os fios ligados. Diz se andou.
    pub fn drag_to(&mut self, x: f32, y: f32) -> bool {
        let Some(drag) = &self.drag else {
            return false;
        };
        if let Some(end) = drag.end {
            return self.stretch(drag.id, end, x, y);
        }
        let Some(item) = self.item(drag.id) else {
            return false;
        };
        let steps = |v: f32| (v / STEP as f32).round() as i32 * STEP;
        let to = (x - drag.grip.0, y - drag.grip.1);
        let mut dx = steps(to.0 - item.x1 as f32);
        let mut dy = steps(to.1 - item.y1 as f32);
        // Uma peça que estava fora da grade volta a ela assim que anda.
        if self.grid_snap && (dx, dy) != (0, 0) {
            (dx, dy) = (steps(to.0) - item.x1, steps(to.1) - item.y1);
        }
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

    /// Leva só uma ponta da figura, do cabo ou do fio `id`; com Shift, um traço fica direito e
    /// um retângulo quadrado.
    fn stretch(&mut self, id: i32, end: usize, x: f32, y: f32) -> bool {
        let at = self.grid_point(x, y);
        if self.item(id).is_some_and(SchematicItem::is_wire) {
            // Perto de um borne agarra-se a ele, mesmo fora da grade.
            let parts = (self.doc().items.iter())
                .filter(|i| !(i.is_graphic() || i.is_wire() || i.is_junction()));
            let pins = parts.flat_map(rustsimu_core::sim::graph::item_pin_points);
            let far = |p: &(i32, i32)| (p.0 as f32 - x).hypot(p.1 as f32 - y);
            let near = pins.filter(|p| far(p) <= STEP as f32);
            let at = near.min_by(|a, b| far(a).total_cmp(&far(b))).unwrap_or(at);
            return editing::move_wire_end(self.doc_mut(), id, end, at);
        }
        let shift = self.constrain;
        let Some(item) = self.doc_mut().items.iter_mut().find(|i| i.id == id) else {
            return false;
        };
        let ends = [(item.x1, item.y1), (item.x2, item.y2)];
        let line = item.tipo == 1 || item.is_cable();
        let at = editing::constrain_shape(line, ends[1 - end], at, shift);
        if at == ends[0] || at == ends[1] {
            return false;
        }
        match end {
            0 => (item.x1, item.y1) = at,
            _ => (item.x2, item.y2) = at,
        }
        true
    }

    pub fn end_drag(&mut self) {
        if let Some(drag) = self.drag.take() {
            if *self.doc() != drag.before {
                // Um grupo já feito muda de sítio como está: só uma peça se liga às outras.
                if self.wiring.connect && self.chosen.len() == 1 {
                    settle_drag(self.doc_mut(), &drag);
                } else {
                    wires::straighten(self.doc_mut());
                }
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
}
