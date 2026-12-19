//! Traçado do fio: clique num borne começa, clique no vazio faz um canto, clique noutro
//! borne ou num fio termina e liga; `Backspace` desfaz o último canto; `Esc` larga o fio.
//! Todos os troços ficam a 90°.

use super::CadeSimuApp;
use crate::model::SchematicItem;

impl CadeSimuApp {
    /// Clique na folha com a ferramenta Fio.
    pub(super) fn wire_click(&mut self, tipo: i32, x: i32, y: i32) {
        let what = if matches!(
            tipo,
            crate::model::TUBO | crate::model::FERRAMENTA_TUBO_OLEO
        ) {
            self.language.tr("Tubo")
        } else {
            self.language.tr("Fio")
        };
        let on_connection = crate::wires::is_connection_point(&self.doc.items, x, y);
        let Some(anchor) = self.wire_anchor else {
            self.wire_anchor = Some((x, y));
            self.wire_run.clear();
            self.status_msg = if on_connection {
                self.language.format(
                    "{} iniciado. Clique para criar um canto ou em outro borne para terminar.",
                    &[&what],
                )
            } else {
                self.language.format("{} iniciado fora de um borne. Clique para criar cantos e termine em um borne ou fio.", &[&what])
            };
            return;
        };
        if anchor == (x, y) {
            return;
        }
        let route = crate::wires::orthogonal_route(anchor, (x, y));
        self.push_undo();
        // Começar a meio de um fio liga-o: o nó só se desenha no primeiro troço.
        if self.wire_run.is_empty()
            && crate::wires::needs_junction(&self.doc.items, anchor.0, anchor.1)
        {
            let id = self.doc.next_id();
            self.doc
                .items
                .push(SchematicItem::new_junction(id, anchor.0, anchor.1));
        }
        let ends_on_wire = on_connection && crate::wires::needs_junction(&self.doc.items, x, y);
        for (a, b) in route {
            self.add_wire_segment(tipo, a, b);
        }
        if ends_on_wire {
            let id = self.doc.next_id();
            self.doc.items.push(SchematicItem::new_junction(id, x, y));
        }
        self.doc.sim.invalidate_cache();
        self.is_modified = true;
        self.wire_run.push(anchor);
        if on_connection {
            self.wire_anchor = None;
            self.wire_run.clear();
            self.status_msg = self.language.format(
                "{} conectado. Clique em outro borne para começar outro. Esc volta a Selecionar.",
                &[&what],
            );
        } else {
            self.wire_anchor = Some((x, y));
            self.status_msg =
                self.language.tr("Canto criado. Backspace desfaz o último canto. Esc ou botão direito para terminar.")
                    .to_string();
        }
    }

    fn add_wire_segment(&mut self, tipo: i32, a: (i32, i32), b: (i32, i32)) {
        let id = self.doc.next_id();
        let oil = tipo == crate::model::FERRAMENTA_TUBO_OLEO;
        let tipo = if oil { crate::model::TUBO } else { tipo };
        let mut wire = SchematicItem::new_wire(id, tipo, a.0, a.1, b.0, b.1);
        if oil {
            wire.subvariant = 1;
        }
        if self.doc.settings.auto_number != 0 && !wire.is_tube() {
            let used: std::collections::HashSet<u32> = self
                .doc
                .items
                .iter()
                .filter(|i| i.is_wire())
                .filter_map(|i| i.tag.trim().parse::<u32>().ok())
                .collect();
            wire.tag = (1..).find(|n| !used.contains(n)).unwrap_or(1).to_string();
            wire.show_tag = 1;
        }
        self.doc.items.push(wire);
    }

    /// `Backspace` com um fio a meio: tira o último canto. Devolve `false` se não havia fio.
    pub(super) fn wire_backspace(&mut self) -> bool {
        if self.wire_anchor.is_none() {
            return false;
        }
        match self.wire_run.pop() {
            Some(previous) => {
                if let Some(snapshot) = self.undo_stack.pop() {
                    self.doc = snapshot;
                }
                self.wire_anchor = Some(previous);
                self.status_msg = self.language.tr("Último canto desfeito.").to_string();
            }
            None => {
                self.wire_anchor = None;
                self.status_msg = self.language.tr("Traçado concluído.").to_string();
            }
        }
        true
    }

    /// Larga o fio em curso. Devolve `false` se não havia fio (o `Esc` segue então o seu caminho).
    pub(super) fn drop_wire(&mut self) -> bool {
        if self.wire_anchor.take().is_none() {
            return false;
        }
        self.wire_run.clear();
        self.status_msg = self
            .language
            .tr("Traçado concluído. Esc volta a Selecionar.")
            .to_string();
        true
    }
}
