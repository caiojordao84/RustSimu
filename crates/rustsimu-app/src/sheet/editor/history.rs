//! Mudar o projeto com a hipótese de desfazer.

use super::Editor;
use rustsimu_core::model::{ProjectPage, SchematicDocument};
use rustsimu_core::project::{cables, numbering};

const UNDO_LEVELS: usize = 50;

/// Como estava o projeto antes de uma alteração.
pub(super) enum Snapshot {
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

impl Editor {
    /// Guarda no histórico como estava a folha à vista. Antes dá nome aos cabos novos e, com a
    /// numeração automática, acerta os números dos fios, que podem mudar também noutra folha.
    pub(super) fn record(&mut self, doc: SchematicDocument) {
        let page = self.active;
        cables::name_new(&mut self.pages);
        if numbering::is_automatic(&self.pages) {
            let mut pages = self.pages.clone();
            pages[page].doc = doc;
            let touched = numbering::settle(&pages, &mut self.pages);
            if touched.iter().any(|p| *p != page) {
                self.push_undo(Snapshot::Pages {
                    pages,
                    active: page,
                });
            } else {
                let doc = Box::new(pages.swap_remove(page).doc);
                self.push_undo(Snapshot::Page { page, doc });
            }
            return;
        }
        let doc = Box::new(doc);
        self.push_undo(Snapshot::Page { page, doc });
    }

    pub(super) fn push_undo(&mut self, snapshot: Snapshot) {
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
        self.edit_within(|pages, page| change(&mut pages[page].doc))
    }

    /// Como `edit`, para uma alteração que precisa de ver as outras folhas: recebe-as todas e o
    /// número da que está à vista, a única que pode mudar.
    pub(super) fn edit_within(&mut self, change: impl FnOnce(&mut [ProjectPage], usize)) -> bool {
        let before = self.doc().clone();
        change(&mut self.pages, self.active);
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

    /// Muda um ajuste da folha `page` com a simulação a correr. No histórico fica a folha parada:
    /// desfazer não traz de volta um instante da simulação.
    pub fn edit_running(
        &mut self,
        page: usize,
        key: &str,
        change: impl FnOnce(&mut SchematicDocument),
    ) {
        if self.typing.as_deref() != Some(key) {
            let mut doc = Box::new(self.pages[page].doc.clone());
            doc.reset_simulation_state();
            self.push_undo(Snapshot::Page { page, doc });
            self.typing = Some(key.to_string());
        }
        let doc = &mut self.pages[page].doc;
        change(doc);
        doc.sim.invalidate_cache();
        self.modified = true;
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
}
