//! Folhas do projeto: criar, mover, renomear e propriedades.

use super::*;

impl CadeSimuApp {
    /// Reorganiza os IDs sequenciais das folhas (1..=N) mantendo consistência visual e estrutural.
    pub fn renumber_pages(&mut self) {
        crate::pages::renumber(&mut self.pages);
    }

    /// Reordena uma folha de `from_idx` para `to_idx`, preservando a folha ativa e a numeração sequencial.
    pub(super) fn move_page(&mut self, from_idx: usize, to_idx: usize) -> bool {
        self.sync_active_page();
        let Some(active) =
            crate::pages::move_to(&mut self.pages, self.active_page_index, from_idx, to_idx)
        else {
            return false;
        };
        self.active_page_index = active;
        self.doc = self.pages[active].doc.clone();
        self.is_modified = true;
        true
    }

    /// Insere uma folha em branco em `at` e mostra-a.
    fn insert_blank_page(&mut self, at: usize) -> usize {
        self.sync_active_page();
        let new_id = self.pages.len() + 1;
        let page = crate::pages::blank(
            self.language.format("Folha {}", &[&new_id]),
            Self::blank(self.language),
        );
        let at = crate::pages::insert(&mut self.pages, at, page);
        self.active_page_index = at;
        self.doc = self.pages[at].doc.clone();
        self.deselect_all();
        self.sim_running = false;
        self.is_modified = true;
        self.editing_page_name = None;
        self.editing_page_target = None;
        self.editing_page_number = None;
        self.page_context_menu = None;
        at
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
                let insert_idx = self.insert_blank_page(idx);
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
                let insert_idx = self.insert_blank_page(idx + 1);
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
                    self.sync_active_page();
                    let active = crate::pages::remove(&mut self.pages, self.active_page_index, idx);
                    self.active_page_index = active.unwrap_or(self.active_page_index);
                    self.doc = self.pages[self.active_page_index].doc.clone();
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
                        if let Some(target_num) = crate::pages::parse_number(&raw, self.pages.len())
                        {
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
                self.sync_active_page();
                let p = match self.pages.get(self.active_page_index) {
                    Some(page) => crate::pages::PageProperties::of(page),
                    None => crate::pages::PageProperties {
                        name: self.language.tr("Folha 1").to_string(),
                        ..crate::pages::PageProperties::of(&crate::model::ProjectPage::new(
                            1,
                            "",
                            self.doc.clone(),
                        ))
                    },
                };
                self.page_prop_name = p.name;
                self.page_prop_title = p.title;
                self.page_prop_subtitle = p.subtitle;
                self.page_prop_entity = p.entity;
                self.page_prop_author = p.drawn_by;
                self.page_prop_width_mm = p.width_mm;
                self.page_prop_height_mm = p.height_mm;
                self.page_prop_format = p.format;
                self.page_prop_cajetin_style = p.cajetin;
                self.page_prop_checked_by = p.checked_by;
                self.page_prop_checked_date = p.checked_date;
                self.page_prop_drawn_date = p.drawn_date;
                self.page_prop_sheet = p.sheet;
                self.page_prop_file_ref = p.file_ref;
                self.page_prop_signature = p.signature;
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
                let mut p = crate::pages::PageProperties {
                    width_mm: std::mem::take(&mut self.page_prop_width_mm),
                    height_mm: std::mem::take(&mut self.page_prop_height_mm),
                    ..Default::default()
                };
                p.pick_format(fmt);
                self.page_prop_format = fmt;
                self.page_prop_width_mm = p.width_mm;
                self.page_prop_height_mm = p.height_mm;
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
                let props = crate::pages::PageProperties {
                    name: self.page_prop_name.clone(),
                    title: self.page_prop_title.clone(),
                    subtitle: self.page_prop_subtitle.clone(),
                    entity: self.page_prop_entity.clone(),
                    drawn_by: self.page_prop_author.clone(),
                    drawn_date: self.page_prop_drawn_date.clone(),
                    checked_by: self.page_prop_checked_by.clone(),
                    checked_date: self.page_prop_checked_date.clone(),
                    sheet: self.page_prop_sheet.clone(),
                    file_ref: self.page_prop_file_ref.clone(),
                    signature: self.page_prop_signature.clone(),
                    format: self.page_prop_format,
                    width_mm: self.page_prop_width_mm.clone(),
                    height_mm: self.page_prop_height_mm.clone(),
                    cajetin: self.page_prop_cajetin_style,
                };
                self.sync_active_page();
                if let Some(page) = self.pages.get_mut(self.active_page_index) {
                    props.apply(page);
                    self.doc = page.doc.clone();
                }
                self.show_cajetin =
                    self.doc.settings.cajetin_style() != crate::model::CajetinStyle::None;
                self.is_modified = true;
                self.show_page_properties_modal = false;
                self.status_msg = self
                    .language
                    .tr("Propriedades da folha e do carimbo atualizadas.")
                    .to_string();
            }
            Message::OpenProjectPropertiesModal => {
                self.sync_active_page();
                let info = crate::pages::ProjectInfo::of(&self.pages, self.active_page_index);
                self.proj_prop_title = info.title;
                self.proj_prop_entity = info.entity;
                self.proj_prop_author = info.author;
                self.proj_prop_version = info.revision;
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
                self.sync_active_page();
                let info = crate::pages::ProjectInfo {
                    title: self.proj_prop_title.clone(),
                    entity: self.proj_prop_entity.clone(),
                    author: self.proj_prop_author.clone(),
                    revision: self.proj_prop_version.clone(),
                };
                info.apply(&mut self.pages);
                if let Some(page) = self.pages.get(self.active_page_index) {
                    self.doc.title_block = page.doc.title_block.clone();
                }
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
