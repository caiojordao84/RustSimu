//! Folhas do projeto: criar, mover, renomear e propriedades.

use super::*;

impl CadeSimuApp {
    /// Reorganiza os IDs sequenciais das folhas (1..=N) mantendo consistência visual e estrutural.
    pub fn renumber_pages(&mut self) {
        for (idx, page) in self.pages.iter_mut().enumerate() {
            page.id = idx + 1;
        }
    }

    /// Reordena uma folha de `from_idx` para `to_idx`, preservando a folha ativa e a numeração sequencial.
    pub(super) fn move_page(&mut self, from_idx: usize, to_idx: usize) -> bool {
        if from_idx >= self.pages.len() || to_idx >= self.pages.len() || from_idx == to_idx {
            return false;
        }
        self.pages[self.active_page_index].doc = self.doc.clone();
        let moved = self.pages.remove(from_idx);
        self.pages.insert(to_idx, moved);
        if self.active_page_index == from_idx {
            self.active_page_index = to_idx;
        } else if from_idx < self.active_page_index && to_idx >= self.active_page_index {
            self.active_page_index -= 1;
        } else if from_idx > self.active_page_index && to_idx <= self.active_page_index {
            self.active_page_index += 1;
        }
        self.doc = self.pages[self.active_page_index].doc.clone();
        self.renumber_pages();
        self.is_modified = true;
        true
    }

    /// Reinicia a área de trabalho para uma única folha limpa sem arquivo vinculado.
    pub(super) fn reset_to_blank_workspace(&mut self, status_msg: String) {
        self.clear_history();
        self.sim_running = false;
        self.sim_paused = false;
        self.doc = Self::blank(self.language);
        self.pages = vec![crate::model::ProjectPage::new(
            1,
            self.language.tr("Folha 1"),
            self.doc.clone(),
        )];
        self.active_page_index = 0;
        self.current_file = None;
        self.file_path.clear();
        self.qet_project = None;
        self.parts = Default::default();
        self.show_parts_list = false;
        self.selected_id = None;
        self.selected_ids.clear();
        self.is_modified = false;
        self.editing_page_name = None;
        self.editing_page_target = None;
        self.editing_page_number = None;
        self.last_page_tab_click = None;
        self.page_context_menu = None;
        self.show_close_last_page_modal = false;
        self.pending_close_after_save = false;
        self.status_msg = status_msg;
    }

    /// Sincroniza o documento em edição com a página ativa na lista de páginas.
    pub fn sync_active_page(&mut self) {
        if self.active_page_index < self.pages.len() {
            self.pages[self.active_page_index].doc = self.doc.clone();
        }
    }

    /// Mostra outra folha do projeto. A simulação continua: as folhas correm em conjunto.
    fn activate_page(&mut self, idx: usize) {
        self.show_parts_list = false;
        if idx == self.active_page_index || idx >= self.pages.len() {
            return;
        }
        self.sync_active_page();
        self.active_page_index = idx;
        self.doc = self.pages[idx].doc.clone();
        if let Some(project) = &mut self.qet_project {
            project.active_diagram_index = idx;
        }
        self.deselect_all();
        self.active_drive_popup_id = None;
        self.editing_page_name = None;
        self.editing_page_target = None;
        self.editing_page_number = None;
        self.page_context_menu = None;
        self.status_msg = self
            .language
            .format("Folha {} ativa: {}", &[&(idx + 1), &self.pages[idx].name]);
    }

    pub(super) fn update_pages(&mut self, message: Message) -> iced::Task<Message> {
        match message {
            Message::PrevFolio => {
                if let Some(idx) = self.active_page_index.checked_sub(1) {
                    self.activate_page(idx);
                }
            }
            Message::NextFolio => self.activate_page(self.active_page_index + 1),
            Message::SelectFolio(idx) => self.activate_page(idx),
            Message::SelectPage(idx) => {
                if idx < self.pages.len() {
                    let now = std::time::Instant::now();
                    let is_double_click =
                        self.last_page_tab_click
                            .is_some_and(|(last_idx, last_time)| {
                                last_idx == idx
                                    && now.duration_since(last_time)
                                        < std::time::Duration::from_millis(400)
                            });
                    self.last_page_tab_click = Some((idx, now));

                    self.activate_page(idx);

                    if is_double_click {
                        self.editing_page_target = Some(idx);
                        self.editing_page_name = Some(self.pages[idx].name.clone());
                        self.editing_page_number = None;
                        self.page_context_menu = None;
                        self.last_page_tab_click = None;
                        self.status_msg = self.language.format(
                            "Editando nome da folha {}: '{}'.",
                            &[&(idx + 1), &self.pages[idx].name],
                        );
                    }
                }
            }
            Message::AddPageBefore(idx) => {
                self.pages[self.active_page_index].doc = self.doc.clone();
                let insert_idx = idx.min(self.pages.len());
                let new_id = self.pages.len() + 1;
                let new_page = crate::model::ProjectPage::new(
                    new_id,
                    self.language.format("Folha {}", &[&new_id]),
                    Self::blank(self.language),
                );
                self.pages.insert(insert_idx, new_page);
                self.active_page_index = insert_idx;
                self.doc = self.pages[insert_idx].doc.clone();
                self.renumber_pages();
                self.deselect_all();
                self.sim_running = false;
                self.is_modified = true;
                self.editing_page_name = None;
                self.editing_page_target = None;
                self.editing_page_number = None;
                self.page_context_menu = None;
                self.status_msg = self.language.format(
                    "Nova folha inserida antes da posição {}.",
                    &[&(insert_idx + 1)],
                );
            }
            Message::AddPageAfter(raw_idx) => {
                let idx = if raw_idx == usize::MAX {
                    self.active_page_index
                } else {
                    raw_idx
                };
                self.pages[self.active_page_index].doc = self.doc.clone();
                let insert_idx = (idx + 1).min(self.pages.len());
                let new_id = self.pages.len() + 1;
                let new_page = crate::model::ProjectPage::new(
                    new_id,
                    self.language.format("Folha {}", &[&new_id]),
                    Self::blank(self.language),
                );
                self.pages.insert(insert_idx, new_page);
                self.active_page_index = insert_idx;
                self.doc = self.pages[insert_idx].doc.clone();
                self.renumber_pages();
                self.deselect_all();
                self.sim_running = false;
                self.is_modified = true;
                self.editing_page_name = None;
                self.editing_page_target = None;
                self.editing_page_number = None;
                self.page_context_menu = None;
                self.status_msg = self
                    .language
                    .format("Nova folha inserida na posição {}.", &[&(insert_idx + 1)]);
            }
            Message::DeletePage(raw_idx) => {
                let idx = if raw_idx == usize::MAX {
                    self.active_page_index
                } else {
                    raw_idx
                };
                if self.pages.len() <= 1 {
                    self.page_context_menu = None;
                    self.editing_page_name = None;
                    self.editing_page_target = None;
                    self.editing_page_number = None;
                    self.show_close_last_page_modal = true;
                    self.status_msg = self
                        .language
                        .tr("Aviso: excluir a única folha fechará o projeto atual.")
                        .to_string();
                } else if idx < self.pages.len() {
                    self.pages.remove(idx);
                    if self.active_page_index >= self.pages.len() {
                        self.active_page_index = self.pages.len() - 1;
                    } else if idx < self.active_page_index {
                        self.active_page_index -= 1;
                    }
                    self.doc = self.pages[self.active_page_index].doc.clone();
                    self.renumber_pages();
                    self.deselect_all();
                    self.sim_running = false;
                    self.is_modified = true;
                    self.editing_page_name = None;
                    self.editing_page_target = None;
                    self.editing_page_number = None;
                    self.page_context_menu = None;
                    self.status_msg = self.language.format("Folha {} excluída.", &[&(idx + 1)]);
                }
            }
            Message::SaveAndCloseLastPage => {
                self.show_close_last_page_modal = false;
                self.sync_active_page();
                if let Some(path) = self.current_file.clone() {
                    let ext = path
                        .extension()
                        .and_then(|e| e.to_str())
                        .map(|s| s.to_ascii_lowercase())
                        .unwrap_or_default();
                    if ext == "json" || ext == "toml" || ext == "qet" {
                        match self.write_project_to_path(&path) {
                            Ok(()) => {
                                self.push_recent_file(&path);
                                self.reset_to_blank_workspace(self.language.format(
                                    "Projeto salvo em '{}' e fechado.",
                                    &[&path.display()],
                                ));
                            }
                            Err(err) => {
                                self.status_msg = self.language.format(
                                    "Erro ao salvar '{}': {}",
                                    &[&path.display(), &err.text_in(self.language)],
                                );
                            }
                        }
                        return iced::Task::none();
                    }
                }
                self.pending_close_after_save = true;
                return self.update_file(Message::SaveFileDialog);
            }
            Message::ConfirmCloseLastPage => {
                self.reset_to_blank_workspace(
                    self.language
                        .tr("Projeto fechado após excluir última folha.")
                        .to_string(),
                );
            }
            Message::CancelCloseLastPage => {
                self.show_close_last_page_modal = false;
                self.pending_close_after_save = false;
                self.status_msg = self
                    .language
                    .tr("Exclusão da última folha cancelada.")
                    .to_string();
            }
            Message::MovePage(from_idx, to_idx) => {
                if self.move_page(from_idx, to_idx) {
                    self.editing_page_number = None;
                    self.page_context_menu = None;
                    self.status_msg = self
                        .language
                        .format("Folha movida para a posição {}.", &[&(to_idx + 1)]);
                }
            }
            Message::StartEditingPageName(idx) => {
                if idx < self.pages.len() {
                    self.editing_page_target = Some(idx);
                    self.editing_page_name = Some(self.pages[idx].name.clone());
                    self.editing_page_number = None;
                    self.page_context_menu = None;
                }
            }
            Message::UpdateEditingPageName(new_name) => {
                self.editing_page_name = Some(new_name);
            }
            Message::CommitEditingPageName => {
                let target_idx = self
                    .editing_page_target
                    .take()
                    .unwrap_or(self.active_page_index);
                if let Some(new_name) = self.editing_page_name.take() {
                    let trimmed = new_name.trim();
                    if !trimmed.is_empty() && target_idx < self.pages.len() {
                        self.pages[target_idx].name = trimmed.to_string();
                        self.is_modified = true;
                        self.status_msg = self.language.format(
                            "Folha {} renomeada para '{}'.",
                            &[&(target_idx + 1), &trimmed],
                        );
                    }
                }
            }
            Message::StartEditingPageNumber(idx) => {
                if self.pages.len() > 1 && idx < self.pages.len() {
                    self.editing_page_number = Some((idx, (idx + 1).to_string()));
                    self.editing_page_name = None;
                    self.editing_page_target = None;
                    self.page_context_menu = None;
                    self.status_msg = self.language.format(
                        "Informe o novo número (1..={}) para a folha '{}'.",
                        &[&self.pages.len(), &self.pages[idx].name],
                    );
                }
            }
            Message::UpdateEditingPageNumber(val) => {
                if let Some((idx, _)) = self.editing_page_number {
                    let filtered: String = val.chars().filter(|c| c.is_ascii_digit()).collect();
                    self.editing_page_number = Some((idx, filtered));
                }
            }
            Message::CommitEditingPageNumber => {
                if let Some((from_idx, raw)) = self.editing_page_number.take() {
                    if self.pages.len() > 1 && from_idx < self.pages.len() {
                        if let Ok(parsed) = raw.trim().parse::<usize>() {
                            let target_num = parsed.clamp(1, self.pages.len());
                            let to_idx = target_num - 1;
                            if self.move_page(from_idx, to_idx) {
                                self.status_msg = self.language.format(
                                    "Número da folha atualizado para posição {}.",
                                    &[&(to_idx + 1)],
                                );
                            }
                        } else {
                            self.status_msg =
                                self.language.tr("Número de página inválido.").to_string();
                        }
                    }
                }
            }
            Message::TogglePageContextMenu(idx) => {
                if self.page_context_menu == Some(idx) {
                    self.page_context_menu = None;
                } else {
                    self.page_context_menu = Some(idx);
                }
            }
            Message::ClosePageContextMenu => {
                self.page_context_menu = None;
            }
            Message::OpenPagePropertiesModal => {
                let page_name = self
                    .pages
                    .get(self.active_page_index)
                    .map(|p| p.name.clone())
                    .unwrap_or_else(|| self.language.tr("Folha 1").to_string());
                self.page_prop_name = page_name;
                self.page_prop_title = self.doc.title_block.title.clone();
                self.page_prop_subtitle = self.doc.title_block.subtitle.clone();
                self.page_prop_entity = self.doc.title_block.entity.clone();
                self.page_prop_author = self.doc.title_block.drawn_by.clone();
                self.page_prop_width_mm = self.doc.settings.custom_width_mm.to_string();
                self.page_prop_height_mm = self.doc.settings.custom_height_mm.to_string();
                self.page_prop_format = self.doc.settings.page_format();
                self.page_prop_cajetin_style = self.doc.settings.cajetin_style();
                self.page_prop_checked_by = self.doc.title_block.checked_by.clone();
                self.page_prop_checked_date = self.doc.title_block.checked_date.clone();
                self.page_prop_drawn_date = self.doc.title_block.drawn_date.clone();
                self.page_prop_sheet = self.doc.title_block.sheet.clone();
                self.page_prop_file_ref = self.doc.title_block.file_ref.clone();
                self.page_prop_signature = self.doc.title_block.signature.clone();
                self.show_page_properties_modal = true;
            }
            Message::ClosePagePropertiesModal => {
                self.show_page_properties_modal = false;
            }
            Message::EditPagePropName(v) => {
                self.page_prop_name = v;
            }
            Message::EditPagePropTitle(v) => {
                self.page_prop_title = v;
            }
            Message::EditPagePropSubtitle(v) => {
                self.page_prop_subtitle = v;
            }
            Message::EditPagePropEntity(v) => {
                self.page_prop_entity = v;
            }
            Message::EditPagePropAuthor(v) => {
                self.page_prop_author = v;
            }
            Message::EditPagePropWidthMm(v) => {
                self.page_prop_width_mm = v;
            }
            Message::EditPagePropHeightMm(v) => {
                self.page_prop_height_mm = v;
            }
            Message::SelectPagePropFormat(fmt) => {
                self.page_prop_format = fmt;
                if fmt != crate::model::PageFormat::Custom {
                    let (w_mm, h_mm) = fmt.dimensions_mm(0, 0);
                    self.page_prop_width_mm = (w_mm.round() as i32).to_string();
                    self.page_prop_height_mm = (h_mm.round() as i32).to_string();
                }
            }
            Message::SelectPagePropCajetinStyle(style) => {
                self.page_prop_cajetin_style = style;
            }
            Message::EditPagePropCheckedBy(v) => {
                self.page_prop_checked_by = v;
            }
            Message::EditPagePropCheckedDate(v) => {
                self.page_prop_checked_date = v;
            }
            Message::EditPagePropDrawnDate(v) => {
                self.page_prop_drawn_date = v;
            }
            Message::EditPagePropSheet(v) => {
                self.page_prop_sheet = v;
            }
            Message::EditPagePropFileRef(v) => {
                self.page_prop_file_ref = v;
            }
            Message::EditPagePropSignature(v) => {
                self.page_prop_signature = v;
            }
            Message::ApplyPageProperties => {
                self.push_undo();
                let new_name = self.page_prop_name.trim().to_string();
                if !new_name.is_empty() && self.active_page_index < self.pages.len() {
                    self.pages[self.active_page_index].name = new_name.clone();
                    self.doc.title_block.sheet = if self.page_prop_sheet.trim().is_empty() {
                        new_name
                    } else {
                        self.page_prop_sheet.clone()
                    };
                }
                self.doc.title_block.title = self.page_prop_title.clone();
                self.doc.title_block.subtitle = self.page_prop_subtitle.clone();
                self.doc.title_block.entity = self.page_prop_entity.clone();
                self.doc.title_block.drawn_by = self.page_prop_author.clone();
                self.doc.title_block.checked_by = self.page_prop_checked_by.clone();
                self.doc.title_block.checked_date = self.page_prop_checked_date.clone();
                self.doc.title_block.drawn_date = self.page_prop_drawn_date.clone();
                self.doc.title_block.file_ref = self.page_prop_file_ref.clone();
                self.doc.title_block.signature = self.page_prop_signature.clone();
                self.doc.settings.set_page_format(self.page_prop_format);
                self.doc
                    .settings
                    .set_cajetin_style(self.page_prop_cajetin_style);
                self.show_cajetin =
                    self.doc.settings.cajetin_style() != crate::model::CajetinStyle::None;
                if let Ok(w_mm) = self.page_prop_width_mm.trim().parse::<i32>() {
                    self.doc.settings.custom_width_mm = w_mm.clamp(100, 2000);
                }
                if let Ok(h_mm) = self.page_prop_height_mm.trim().parse::<i32>() {
                    self.doc.settings.custom_height_mm = h_mm.clamp(100, 2000);
                }
                self.sync_active_page();
                self.is_modified = true;
                self.show_page_properties_modal = false;
                self.status_msg = self
                    .language
                    .tr("Propriedades da folha e do carimbo atualizadas.")
                    .to_string();
            }
            Message::OpenProjectPropertiesModal => {
                self.proj_prop_title = self.doc.title_block.title.clone();
                self.proj_prop_entity = self.doc.title_block.entity.clone();
                self.proj_prop_author = self.doc.title_block.drawn_by.clone();
                self.proj_prop_version = if self.doc.title_block.signature.trim().is_empty() {
                    "Rev 1.0".to_string()
                } else {
                    self.doc.title_block.signature.clone()
                };
                self.show_project_properties_modal = true;
                self.open_menu = None;
                self.open_submenu = None;
            }
            Message::CloseProjectPropertiesModal => {
                self.show_project_properties_modal = false;
            }
            Message::EditProjectPropTitle(v) => {
                self.proj_prop_title = v;
            }
            Message::EditProjectPropEntity(v) => {
                self.proj_prop_entity = v;
            }
            Message::EditProjectPropAuthor(v) => {
                self.proj_prop_author = v;
            }
            Message::EditProjectPropVersion(v) => {
                self.proj_prop_version = v;
            }
            Message::ToggleProjectAutoSave(v) => {
                self.proj_prop_auto_save = v;
            }
            Message::ApplyProjectProperties => {
                self.push_undo();
                self.doc.title_block.title = self.proj_prop_title.clone();
                self.doc.title_block.entity = self.proj_prop_entity.clone();
                self.doc.title_block.drawn_by = self.proj_prop_author.clone();
                self.doc.title_block.signature = self.proj_prop_version.clone();
                for page in &mut self.pages {
                    page.doc.title_block.title = self.proj_prop_title.clone();
                    page.doc.title_block.entity = self.proj_prop_entity.clone();
                    page.doc.title_block.drawn_by = self.proj_prop_author.clone();
                    page.doc.title_block.signature = self.proj_prop_version.clone();
                }
                self.sync_active_page();
                self.is_modified = true;
                self.show_project_properties_modal = false;
                self.status_msg = self.language.format(
                    "Propriedades globais aplicadas a todas as {} folhas do projeto.",
                    &[&self.pages.len()],
                );
            }
            _ => {}
        }
        iced::Task::none()
    }
}
