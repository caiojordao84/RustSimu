//! O que está escolhido, e o que se lhe faz de uma vez.

use std::collections::HashSet;

use super::place::STEP;
use super::{Editor, ElementInfo};
use rustsimu_core::editing::drag::DragAttachments;
use rustsimu_core::editing::selection::{self, Paste};
use rustsimu_core::editing::transform::{self, Op};
use rustsimu_core::editing::{self, align};
use rustsimu_core::model::SchematicItem;

impl Editor {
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
    pub(super) fn forget_missing(&mut self) {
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
    pub(super) fn shape_end(
        &self,
        shape: editing::Shape,
        from: (i32, i32),
        to: (i32, i32),
    ) -> (i32, i32) {
        editing::constrain_shape(shape.is_line(), from, to, self.constrain)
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
        self.edit_within(|pages, page| ids = selection::paste(pages, page, pieces, how));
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

    /// Roda ou espelha a seleção à volta do seu centro.
    pub fn transform(&mut self, op: Op) -> bool {
        if self.chosen.is_empty() {
            return false;
        }
        let chosen = self.chosen.clone();
        let loose = DragAttachments::capture(&self.doc().items, chosen.clone())
            .loose_part()
            .filter(|_| self.wiring.connect);
        self.edit(|doc| {
            transform::transform_selection(doc, &chosen, op, STEP);
            if let Some(id) = loose {
                align::settle_moved(doc, id, true);
            }
        })
    }

    /// Apaga a seleção; devolve quantas peças. O fio onde uma peça estava intercalada
    /// fecha-se, com a mesma opção que o corta.
    pub fn delete_selected(&mut self) -> usize {
        let chosen = std::mem::take(&mut self.chosen);
        self.selected = None;
        let count = chosen.len();
        if count > 0 {
            let close = self.wiring.connect;
            self.edit(|doc| {
                rustsimu_core::editing::splice::remove_items(doc, &chosen, close);
            });
        }
        count
    }
}
