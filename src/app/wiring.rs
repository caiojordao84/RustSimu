//! Traçado do fio: clique num borne começa, clique no vazio faz um canto, clique noutro
//! borne ou num fio termina e liga; `Backspace` desfaz o último canto; `Esc` larga o fio.
//! Todos os troços ficam a 90°.

use super::CadeSimuApp;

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
        self.push_undo();
        crate::editing::draw_wire(
            &mut self.doc,
            tipo,
            anchor,
            (x, y),
            self.wire_run.is_empty(),
        );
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
