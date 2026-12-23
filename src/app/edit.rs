//! Edição do desenho: seleção, arraste, desfazer, transformações e textos.

use super::*;

impl CadeSimuApp {
    pub(super) fn push_undo(&mut self) {
        self.record_undo(self.doc.clone());
    }

    /// Guarda no histórico a folha como estava antes de uma alteração já feita.
    pub(super) fn record_undo(&mut self, before: SchematicDocument) {
        if self.undo_stack.len() >= 50 {
            self.undo_stack.remove(0);
        }
        self.undo_stack.push(before);
        self.redo_stack.clear();
    }

    pub(super) fn open_text_editor_modal(&mut self, item_id: i32, is_new: bool) {
        let Some(item) = self
            .doc
            .items
            .iter()
            .find(|i| i.id == item_id && i.tipo == 8)
        else {
            return;
        };
        let initial_text = if is_new {
            String::new()
        } else {
            item.trailing_str.clone()
        };
        self.show_text_editor_modal = true;
        self.text_editor_item_id = Some(item_id);
        self.text_editor_is_new = is_new;
        self.text_editor_content = text_editor::Content::with_text(&initial_text);
        self.text_editor_subvariant = item.subvariant;
        self.text_editor_size_world = item.text_world_height();
        self.text_editor_bold = item.text_is_bold();
        self.text_editor_orientation = item.orientation.rem_euclid(4);
        self.text_editor_color = item.color;
    }

    pub(super) fn close_text_editor_modal(&mut self) {
        if self.text_editor_is_new {
            if let Some(id) = self.text_editor_item_id {
                self.doc.items.retain(|i| i.id != id);
                self.undo_stack.pop();
                if self.selected_id == Some(id) {
                    self.selected_id = None;
                }
                self.selected_ids.remove(&id);
            }
            self.status_msg = self.language.tr("Inserção de texto cancelada.").to_string();
        } else {
            self.status_msg = self.language.tr("Edição de texto cancelada.").to_string();
        }
        self.show_text_editor_modal = false;
        self.text_editor_item_id = None;
        self.text_editor_is_new = false;
    }

    pub(super) fn confirm_text_editor_modal(&mut self) {
        let raw = self.text_editor_content.text().replace("\r\n", "\n");
        let trimmed_end = raw.trim_end_matches('\n').to_string();
        let Some(id) = self.text_editor_item_id else {
            self.show_text_editor_modal = false;
            return;
        };
        if trimmed_end.trim().is_empty() && self.text_editor_is_new {
            self.close_text_editor_modal();
            return;
        }
        if !self.text_editor_is_new {
            self.push_undo();
        }
        if let Some(item) = self
            .doc
            .items
            .iter_mut()
            .find(|i| i.id == id && i.tipo == 8)
        {
            item.trailing_str = if trimmed_end.trim().is_empty() {
                "Texto".to_string()
            } else {
                trimmed_end
            };
            item.subvariant = self.text_editor_subvariant;
            item.set_text_world_height(self.text_editor_size_world);
            item.set_text_bold(self.text_editor_bold);
            item.orientation = self.text_editor_orientation.rem_euclid(4);
            item.color = self.text_editor_color;
            item.sync_text_bounds();
            self.is_modified = true;
            self.status_msg = self.language.format("Texto #{} atualizado.", &[&id]);
        }
        self.show_text_editor_modal = false;
        self.text_editor_item_id = None;
        self.text_editor_is_new = false;
    }

    /// Desloca elementos levando os cabos ligados aos seus bornes, conforme "Desconectar ao mover".
    pub(super) fn translate_connected(&mut self, moved: HashSet<i32>, dx: i32, dy: i32) {
        let mut attachments = match self.drag_attachments.take() {
            Some(a) if a.is_for(&moved) => a,
            _ => DragAttachments::capture(&self.doc.items, moved),
        };
        if self.auto_disconnect {
            attachments.disconnect(&mut self.doc.items);
        }
        attachments.translate(&mut self.doc.items, dx, dy);
        self.drag_attachments = Some(attachments);
        self.is_modified = true;
    }

    /// Conclui a transação de arraste de um componente ou fio no Canvas.
    /// O snapshot do documento anterior ao início do movimento é registrado no histórico de desfazer (Undo)
    /// somente uma vez ao soltar o mouse, caso a posição final seja diferente da inicial.
    /// Roda ou espelha a seleção à volta do seu centro; sem seleção, a peça a colocar.
    fn transform_selected(&mut self, op: crate::transform::Op) {
        use crate::transform::Op;
        let targets: HashSet<i32> = if !self.selected_ids.is_empty() {
            self.selected_ids.clone()
        } else {
            self.selected_id.into_iter().collect()
        };
        let (verb, verbs) = match op {
            Op::RotateCw => (self.language.tr("girado"), self.language.tr("girados")),
            Op::RotateCcw => (
                self.language.tr("girado no sentido anti-horário"),
                self.language.tr("girados no sentido anti-horário"),
            ),
            Op::MirrorH => (
                self.language.tr("espelhado na horizontal"),
                self.language.tr("espelhados na horizontal"),
            ),
            Op::MirrorV => (
                self.language.tr("espelhado na vertical"),
                self.language.tr("espelhados na vertical"),
            ),
        };
        if targets.is_empty() {
            self.placement_orientation = crate::transform::compose(op, self.placement_orientation);
            self.status_msg = self.language.format("Elemento a inserir: {}.", &[&verb]);
            return;
        }
        let snapshot = self.doc.clone();
        let step = self.grid_density.step();
        if crate::transform::transform_selection(&mut self.doc, &targets, op, step) {
            if self.undo_stack.len() >= 50 {
                self.undo_stack.remove(0);
            }
            self.undo_stack.push(snapshot);
            self.redo_stack.clear();
            self.is_modified = true;
            self.status_msg = if targets.len() > 1 {
                self.language.format(
                    "{} elementos {} pelo centro do conjunto.",
                    &[&targets.len(), &verbs],
                )
            } else {
                self.language.format("Elemento {} pelo centro.", &[&verb])
            };
        }
    }

    pub(super) fn commit_drag_undo(&mut self) {
        self.drag_attachments = None;
        // Um arraste pode ter deixado fios na diagonal: ganham um canto.
        if crate::wires::straighten(&mut self.doc) > 0 {
            self.is_modified = true;
        }
        if let Some(snapshot) = self.drag_undo_snapshot.take() {
            if self.doc != snapshot {
                if self.undo_stack.len() >= 50 {
                    self.undo_stack.remove(0);
                }
                self.undo_stack.push(snapshot);
                self.redo_stack.clear();
                self.is_modified = true;
                let count = self.selected_ids.len();
                self.status_msg = if count > 1 {
                    self.language.format("{} elementos movidos.", &[&count])
                } else {
                    self.language.tr("Elemento movido.").to_string()
                };
            }
        }
    }

    /// Seleciona um único elemento exclusivamente. Se pertencer a um grupo,
    /// todos os membros do grupo são selecionados em conjunto.
    pub fn select_single(&mut self, id: Option<i32>) {
        self.selected_ids = match id {
            Some(i) => crate::selection::group_of(&self.doc.items, i)
                .into_iter()
                .collect(),
            None => HashSet::new(),
        };
        self.selected_id = id;
    }

    /// Seleciona múltiplos elementos (substitui ou adiciona conforme `additive`).
    /// Se qualquer elemento pertencer a um grupo, expande para incluir todos os membros do grupo.
    pub fn select_multiple(&mut self, ids: impl IntoIterator<Item = i32>, additive: bool) {
        let chosen = crate::selection::with_groups(&self.doc.items, ids);
        if !additive {
            self.selected_ids.clear();
        }
        self.selected_ids.extend(chosen);
        self.sync_primary_selected_id();
    }

    /// Alterna a presença de um item na seleção (Shift-click ou Ctrl-click).
    /// Se o item pertencer a um grupo, todos os elementos do grupo são alternados em conjunto.
    pub fn toggle_selection(&mut self, id: i32) {
        crate::selection::toggle(&self.doc.items, &mut self.selected_ids, id);
        self.sync_primary_selected_id();
    }

    /// Anula completamente a seleção atual.
    pub fn deselect_all(&mut self) {
        self.selected_ids.clear();
        self.selected_id = None;
    }

    /// Sincroniza o item principal em foco (`selected_id`) com o conjunto `selected_ids`.
    pub fn sync_primary_selected_id(&mut self) {
        if let Some(cur) = self.selected_id {
            if !self.selected_ids.contains(&cur) {
                self.selected_id = self.selected_ids.iter().next().copied();
            }
        } else {
            self.selected_id = self.selected_ids.iter().next().copied();
        }
    }

    /// A seleção, ou só a peça principal se o conjunto está vazio.
    fn targets(&self) -> HashSet<i32> {
        if self.selected_ids.is_empty() {
            self.selected_id.into_iter().collect()
        } else {
            self.selected_ids.clone()
        }
    }

    /// Cola `pieces` na folha e seleciona-as; devolve os números novos.
    fn paste_pieces(
        &mut self,
        pieces: Vec<SchematicItem>,
        how: crate::selection::Paste,
    ) -> Vec<i32> {
        if pieces.is_empty() {
            return Vec::new();
        }
        self.push_undo();
        let new_ids = crate::selection::paste(&mut self.doc, pieces, how);
        self.selected_ids = new_ids.iter().copied().collect();
        self.sync_primary_selected_id();
        self.is_modified = true;
        new_ids
    }

    /// Duplica a seleção deslocada de `offset` e seleciona as cópias.
    /// Devolve os pares (original, cópia).
    pub(super) fn duplicate_selection(&mut self, offset: i32) -> Vec<(i32, i32)> {
        let pieces = crate::selection::copy(&self.doc.items, &self.targets());
        let old: Vec<i32> = pieces.iter().map(|i| i.id).collect();
        let new = self.paste_pieces(pieces, crate::selection::Paste::Duplicate(offset));
        old.into_iter().zip(new).collect()
    }

    /// Junta ou tira uma linha ou uma coluna da grelha de referências.
    fn change_grid(&mut self, change: crate::pages::Grid) {
        let before = self.doc.clone();
        let result = crate::pages::change_grid(&mut self.doc.settings, change);
        if matches!(result, crate::pages::GridChange::Now(_)) {
            self.record_undo(before);
            self.is_modified = true;
        }
        self.status_msg = crate::pages::grid_text(change, result, self.language);
    }

    pub(super) fn clear_history(&mut self) {
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.drag_undo_snapshot = None;
        self.drag_attachments = None;
    }

    pub(super) fn update_edit(&mut self, message: Message) -> iced::Task<Message> {
        match message {
            Message::RotateSelectedOrTool => {
                return self.update_edit(Message::RotateClockwise);
            }
            Message::MirrorSelectedOrTool => {
                return self.update_edit(Message::MirrorHorizontal);
            }
            Message::BackspacePressed => {
                if !self.wire_backspace() {
                    return self.update_edit(Message::DeleteSelected);
                }
            }
            Message::DeleteSelected => {
                if self.left_dock_tab == 1 {
                    if let Some(ref path) = self.selected_recent_project {
                        return self.update(Message::RequestDeleteRecentProject(path.clone()));
                    }
                }

                let target_ids: Vec<i32> = if !self.selected_ids.is_empty() {
                    self.selected_ids.iter().copied().collect()
                } else if let Some(id) = self.selected_id {
                    vec![id]
                } else {
                    Vec::new()
                };

                if !target_ids.is_empty() {
                    self.push_undo();
                    let count = target_ids.len();
                    self.doc.items.retain(|i| !target_ids.contains(&i.id));
                    self.deselect_all();
                    self.is_modified = true;
                    self.status_msg = self
                        .language
                        .format("{} elemento(s) excluído(s).", &[&count]);
                }
            }
            Message::CancelAction => {
                if !self.pending_recoveries.is_empty() {
                    self.pending_recoveries.clear();
                    return iced::Task::none();
                }
                if self.show_close_last_page_modal {
                    self.show_close_last_page_modal = false;
                    self.pending_close_after_save = false;
                    self.status_msg = self
                        .language
                        .tr("Exclusão da última folha cancelada.")
                        .to_string();
                    return iced::Task::none();
                }
                if self.editing_page_name.is_some() || self.editing_page_number.is_some() {
                    self.editing_page_name = None;
                    self.editing_page_target = None;
                    self.editing_page_number = None;
                    self.status_msg = self.language.tr("Edição da aba cancelada.").to_string();
                    return iced::Task::none();
                }
                if self.show_confirm_delete_modal {
                    self.show_confirm_delete_modal = false;
                    self.project_to_delete = None;
                    self.status_msg = self.language.tr("Exclusão cancelada.").to_string();
                    return iced::Task::none();
                }
                if self.lib_editor.open_editor {
                    self.lib_editor.open_editor = false;
                    return iced::Task::none();
                }
                if self.lib_editor.open_manager {
                    self.lib_editor.open_manager = false;
                    return iced::Task::none();
                }
                if self.show_color_modal {
                    self.show_color_modal = false;
                    return iced::Task::none();
                }
                if self.show_text_editor_modal {
                    self.close_text_editor_modal();
                    return iced::Task::none();
                }
                if self.show_export_modal {
                    self.show_export_modal = false;
                    return iced::Task::none();
                }
                if self.show_page_properties_modal {
                    self.show_page_properties_modal = false;
                    return iced::Task::none();
                }
                if self.show_project_properties_modal {
                    self.show_project_properties_modal = false;
                    return iced::Task::none();
                }
                if self.show_settings_modal {
                    self.show_settings_modal = false;
                    return iced::Task::none();
                }
                if self.show_shortcuts_modal {
                    self.show_shortcuts_modal = false;
                    return iced::Task::none();
                }
                if self.show_print_modal {
                    self.show_print_modal = false;
                    return iced::Task::none();
                }
                if self.show_about_modal {
                    self.show_about_modal = false;
                    return iced::Task::none();
                }
                if self.drop_wire() {
                    return iced::Task::none();
                }
                if self.focus_canvas {
                    self.focus_canvas = false;
                }
                if let Some(snapshot) = self.drag_undo_snapshot.take() {
                    self.doc = snapshot;
                    self.status_msg = self.language.tr("Movimento cancelado.").to_string();
                } else {
                    self.status_msg = self
                        .language
                        .tr("Ação cancelada. Modo de seleção ativado.")
                        .to_string();
                }
                self.open_menu = None;
                self.open_submenu = None;
                self.tool = EditorTool::Select;
                self.dragging_symbol = None;
                self.dragging_canonical_id = None;
            }
            Message::GlobalMouseReleased => {
                self.dragging_symbol = None;
                self.dragging_canonical_id = None;
                self.commit_drag_undo();
            }
            Message::Undo => {
                self.drag_undo_snapshot = None;
                if let Some(prev) = self.undo_stack.pop() {
                    self.redo_stack.push(self.doc.clone());
                    self.doc = prev;
                    self.is_modified = true;
                    self.status_msg = self.language.tr("Desfazer executado.").to_string();
                } else {
                    self.status_msg = self.language.tr("Nenhuma ação para desfazer.").to_string();
                }
            }
            Message::Redo => {
                self.drag_undo_snapshot = None;
                if let Some(next) = self.redo_stack.pop() {
                    self.undo_stack.push(self.doc.clone());
                    self.doc = next;
                    self.is_modified = true;
                    self.status_msg = self.language.tr("Refazer executado.").to_string();
                } else {
                    self.status_msg = self.language.tr("Nenhuma ação para refazer.").to_string();
                }
            }
            Message::Cut => {
                let targets = self.targets();
                if !targets.is_empty() {
                    let cut_items = crate::selection::copy(&self.doc.items, &targets);
                    let count = cut_items.len();
                    self.clipboard = Some(cut_items);
                    self.push_undo();
                    self.doc.items.retain(|i| !targets.contains(&i.id));
                    self.deselect_all();
                    self.is_modified = true;
                    self.status_msg = self
                        .language
                        .format("{} elemento(s) recortado(s).", &[&count]);
                }
            }
            Message::Copy => {
                let targets = self.targets();
                if !targets.is_empty() {
                    let copied_items = crate::selection::copy(&self.doc.items, &targets);
                    let count = copied_items.len();
                    self.clipboard = Some(copied_items);
                    self.status_msg = self
                        .language
                        .format("{} elemento(s) copiado(s).", &[&count]);
                }
            }
            Message::Paste => {
                let pieces = self.clipboard.clone().unwrap_or_default();
                if !self
                    .paste_pieces(pieces, crate::selection::Paste::Shifted(10))
                    .is_empty()
                {
                    self.status_msg = self
                        .language
                        .format("{} elemento(s) colado(s).", &[&self.selected_ids.len()]);
                }
            }
            Message::Duplicate => {
                if !self.duplicate_selection(10).is_empty() {
                    self.status_msg = self
                        .language
                        .format("{} elemento(s) duplicado(s).", &[&self.selected_ids.len()]);
                }
            }
            Message::RotateClockwise => self.transform_selected(crate::transform::Op::RotateCw),
            Message::RotateCounterClockwise => {
                self.transform_selected(crate::transform::Op::RotateCcw)
            }
            Message::MirrorHorizontal => self.transform_selected(crate::transform::Op::MirrorH),
            Message::MirrorVertical => self.transform_selected(crate::transform::Op::MirrorV),
            Message::AlignToGrid => {
                let target_ids = self.targets();
                let step = self.grid_density.step();
                // O conjunto desloca-se em bloco, alinhado pelo primeiro elemento.
                let delta = crate::selection::grid_offset(&self.doc.items, &target_ids, step);
                match delta {
                    None => {}
                    Some((0, 0)) => {
                        self.status_msg = self
                            .language
                            .tr("A seleção já está alinhada à grade.")
                            .to_string();
                    }
                    Some((dx, dy)) => {
                        self.push_undo();
                        let count = target_ids.len();
                        self.drag_attachments = None;
                        self.translate_connected(target_ids, dx, dy);
                        self.drag_attachments = None;
                        self.status_msg = if count > 1 {
                            self.language
                                .format("{} elementos alinhados à grade em conjunto.", &[&count])
                        } else {
                            self.language.tr("Elemento alinhado à grade.").to_string()
                        };
                    }
                }
            }
            Message::FitToPage => {
                self.zoom = 2.8;
                self.pan = Vector::new(20.0, 10.0);
                self.status_msg = self
                    .language
                    .tr("Visualização ajustada à página.")
                    .to_string();
            }
            Message::PasteAtOriginalPos => {
                let pieces = self.clipboard.clone().unwrap_or_default();
                if !self
                    .paste_pieces(pieces, crate::selection::Paste::InPlace)
                    .is_empty()
                {
                    self.status_msg = self.language.format(
                        "{} elemento(s) colado(s) na posição original.",
                        &[&self.selected_ids.len()],
                    );
                }
            }
            Message::SelectAll => {
                self.selected_ids = self.doc.items.iter().map(|i| i.id).collect();
                self.selected_id = self.selected_ids.iter().next().copied();
                self.status_msg = self.language.format(
                    "Todos os elementos selecionados (total: {}).",
                    &[&self.selected_ids.len()],
                );
            }
            Message::DeselectAll => {
                self.deselect_all();
                self.status_msg = self.language.tr("Seleção anulada.").to_string();
            }
            Message::InvertSelection => {
                let all_ids: std::collections::HashSet<i32> =
                    self.doc.items.iter().map(|i| i.id).collect();
                self.selected_ids = all_ids.difference(&self.selected_ids).copied().collect();
                self.sync_primary_selected_id();
                self.status_msg = self.language.format(
                    "Seleção invertida ({} elementos).",
                    &[&self.selected_ids.len()],
                );
            }
            Message::GroupSelected => {
                if self.selected_ids.len() < 2 {
                    self.status_msg = self
                        .language
                        .tr("Selecione ao menos 2 elementos para agrupar (Ctrl+G).")
                        .to_string();
                } else {
                    self.push_undo();
                    let count = self.selected_ids.len();
                    if let Some(new_gid) =
                        crate::selection::group(&mut self.doc, &self.selected_ids)
                    {
                        self.is_modified = true;
                        self.status_msg = self
                            .language
                            .format("{} elementos agrupados no Grupo #{}.", &[&count, &new_gid]);
                    }
                }
            }
            Message::UngroupSelected => {
                let before = self.doc.clone();
                let count = crate::selection::ungroup(&mut self.doc, &self.selected_ids);
                if count == 0 {
                    self.status_msg = self
                        .language
                        .tr("Nenhum grupo encontrado na seleção atual (Ctrl+Shift+G).")
                        .to_string();
                } else {
                    self.record_undo(before);
                    self.is_modified = true;
                    self.status_msg = self.language.format(
                        "Grupo(s) desagrupado(s) ({} elementos tornaram-se independentes).",
                        &[&count],
                    );
                }
            }
            Message::NudgeSelection(sx, sy) => {
                if self.sim_running {
                    return iced::Task::none();
                }
                let mut moved = self.selected_ids.clone();
                if let Some(id) = self.selected_id {
                    moved.insert(id);
                }
                if moved.is_empty() {
                    return iced::Task::none();
                }
                // Os esquemas do QElectroTech têm os bornes de 10 em 10; os nativos, de 3 em 3.
                let step = if self.doc.title_block.entity == "QElectroTech Native Import" {
                    10
                } else {
                    3
                };
                self.push_undo();
                self.translate_connected(moved, sx * step, sy * step);
            }
            Message::InsertLastElement => {
                if let Some(sym) = self.last_placed_sym.or(self.selected_collection_sym) {
                    self.tool = EditorTool::PlaceSymbol(sym);
                    let name = find_symbol(sym)
                        .map(|s| self.language.tr(s.name))
                        .unwrap_or(self.language.tr("símbolo"));
                    self.status_msg = self
                        .language
                        .format("Última peça: {}. Clique na folha para inserir.", &[&name]);
                }
            }
            Message::CopyElementInfo => {
                if let Some(id) = self.selected_id {
                    if let Some(item) = self.doc.items.iter().find(|i| i.id == id) {
                        self.copied_info =
                            Some((item.tag.clone(), item.value.clone(), item.pins.clone()));
                        self.status_msg = self
                            .language
                            .format("Informações do elemento #{} copiadas.", &[&id]);
                    }
                }
            }
            Message::PasteElementInfo => {
                let info_opt = self.copied_info.clone();
                if let Some((tag, val, pins)) = info_opt {
                    if let Some(id) = self.selected_id {
                        self.push_undo();
                        if let Some(item) = self.doc.items.iter_mut().find(|i| i.id == id) {
                            item.tag = tag;
                            item.value = val;
                            item.pins = pins;
                            self.is_modified = true;
                            self.status_msg = self
                                .language
                                .format("Informações coladas no elemento #{}.", &[&id]);
                        }
                    }
                }
            }
            Message::ColorElement => {
                let targets = if !self.selected_ids.is_empty() {
                    self.selected_ids.iter().copied().collect::<Vec<_>>()
                } else if let Some(id) = self.selected_id {
                    vec![id]
                } else {
                    Vec::new()
                };

                if targets.is_empty() {
                    self.status_msg = self
                        .language
                        .tr("Selecione ao menos um elemento para colorir.")
                        .to_string();
                } else {
                    let initial_color = targets
                        .iter()
                        .find_map(|id| self.doc.items.iter().find(|i| i.id == *id).map(|i| i.color))
                        .unwrap_or(0);
                    self.pending_color_int = initial_color;
                    self.pending_color_hex = if initial_color != 0 {
                        format!("#{:06X}", initial_color & 0xFFFFFF)
                    } else {
                        "#000000".to_string()
                    };
                    self.show_color_modal = true;
                }
            }
            Message::CloseColorModal => {
                self.show_color_modal = false;
            }
            Message::SelectColor(color_code) => {
                self.pending_color_int = color_code;
                if color_code != 0 {
                    self.active_fill_color = color_code;
                }
                self.pending_color_hex = if color_code != 0 {
                    format!("#{:06X}", color_code & 0xFFFFFF)
                } else {
                    "#000000".to_string()
                };
            }
            Message::InputColorHex(hex) => {
                let clean = hex.trim().trim_start_matches('#').to_string();
                if clean.len() <= 6 {
                    self.pending_color_hex = if hex.starts_with('#') {
                        hex
                    } else {
                        format!("#{clean}")
                    };
                    if clean.len() == 6 {
                        if let Ok(val) = i32::from_str_radix(&clean, 16) {
                            self.pending_color_int = val;
                        }
                    }
                }
            }
            Message::ApplyColor(color_code) => {
                self.pending_color_int = color_code;
                if color_code != 0 {
                    self.active_fill_color = color_code;
                }
                let targets = if !self.selected_ids.is_empty() {
                    self.selected_ids.iter().copied().collect::<Vec<_>>()
                } else if let Some(id) = self.selected_id {
                    vec![id]
                } else {
                    Vec::new()
                };

                if !targets.is_empty() {
                    self.push_undo();
                    for item in &mut self.doc.items {
                        if targets.contains(&item.id) {
                            item.color = color_code;
                        }
                    }
                    self.is_modified = true;
                    self.status_msg = if color_code == 0 {
                        self.language.format(
                            "Cor padrão restaurada para {} elemento(s).",
                            &[&targets.len()],
                        )
                    } else {
                        self.language.format(
                            "Cor #{} aplicada a {} elemento(s).",
                            &[
                                &format_args!("{:06X}", color_code & 0xFFFFFF),
                                &targets.len(),
                            ],
                        )
                    };
                }
                self.show_color_modal = false;
            }
            Message::ConfirmColorModal => {
                let color_code = self.pending_color_int;
                let targets = if !self.selected_ids.is_empty() {
                    self.selected_ids.iter().copied().collect::<Vec<_>>()
                } else if let Some(id) = self.selected_id {
                    vec![id]
                } else {
                    Vec::new()
                };

                if !targets.is_empty() {
                    self.push_undo();
                    for item in &mut self.doc.items {
                        if targets.contains(&item.id) {
                            item.color = color_code;
                        }
                    }
                    self.is_modified = true;
                    self.status_msg = if color_code == 0 {
                        self.language.format(
                            "Cor padrão restaurada para {} elemento(s).",
                            &[&targets.len()],
                        )
                    } else {
                        self.language.format(
                            "Cor #{} aplicada a {} elemento(s).",
                            &[
                                &format_args!("{:06X}", color_code & 0xFFFFFF),
                                &targets.len(),
                            ],
                        )
                    };
                }
                self.show_color_modal = false;
            }
            Message::InsertImageDialog => {
                let start_dir = self.last_dir.clone();
                self.status_msg = self
                    .language
                    .tr("Selecione uma imagem (PNG, JPG, BMP ou SVG) para inserir na folha...")
                    .to_string();
                let lang = self.language;
                return iced::Task::perform(
                    async move {
                        rfd::AsyncFileDialog::new()
                            .set_title(lang.tr("Inserir Imagem no Esquema"))
                            .set_directory(&start_dir)
                            .add_filter(
                                lang.tr("Imagens (*.png, *.jpg, *.jpeg, *.bmp, *.svg)"),
                                &[
                                    "png", "PNG", "jpg", "JPG", "jpeg", "JPEG", "bmp", "BMP",
                                    "svg", "SVG",
                                ],
                            )
                            .pick_file()
                            .await
                            .map(|h| h.path().to_path_buf())
                    },
                    Message::ImageFileSelected,
                );
            }
            Message::ImageFileSelected(maybe_path) => {
                let Some(path) = maybe_path else {
                    self.status_msg = self
                        .language
                        .tr("Inserção de imagem cancelada.")
                        .to_string();
                    return iced::Task::none();
                };
                if let Some(parent) = path.parent() {
                    self.last_dir = parent.to_path_buf();
                }
                self.push_undo();
                let at = if self.cursor_world != (0, 0) {
                    self.cursor_world
                } else {
                    (60, 48)
                };
                let size = std::fs::read(&path)
                    .map(|bytes| crate::editing::image_size(&bytes))
                    .unwrap_or((48, 36));
                let new_id = crate::editing::place_image(&mut self.doc, &path, at, size);
                self.select_single(Some(new_id));
                self.tool = EditorTool::Select;
                self.is_modified = true;
                self.status_msg = self
                    .language
                    .format("Imagem '{}' inserida na folha.", &[&path.display()]);
            }
            Message::AddGridRow => self.change_grid(crate::pages::Grid::AddRow),
            Message::RemoveGridRow => self.change_grid(crate::pages::Grid::RemoveRow),
            Message::AddGridCol => self.change_grid(crate::pages::Grid::AddColumn),
            Message::RemoveGridCol => self.change_grid(crate::pages::Grid::RemoveColumn),
            _ => {}
        }
        iced::Task::none()
    }
}
