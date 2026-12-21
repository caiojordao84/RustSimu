//! Abrir, gravar, exportar, imprimir e cópias de recuperação.

use super::*;

impl CadeSimuApp {
    /// Ativa as cópias de recuperação em `dir`.
    pub fn start_recovery(&mut self, dir: &std::path::Path) {
        match RecoverySession::start(dir) {
            Ok((session, pending)) => {
                self.recovery = Some(session);
                self.pending_recoveries = pending;
            }
            Err(err) => {
                crate::recovery::append_log(&err.to_string());
                self.status_msg = self.language.format(
                    "Cópia de recuperação indisponível: {}",
                    &[&err.text_in(self.language)],
                );
            }
        }
    }

    /// Mantém a cópia de recuperação igual ao projeto, ou apaga-a se tudo estiver salvo.
    pub(super) fn store_recovery(&mut self) {
        if self.recovery.is_none() {
            return;
        }
        let project = self.is_modified.then(|| {
            self.sync_active_page();
            let mut project =
                crate::model::ProjectDocument::new(self.pages.clone(), self.active_page_index);
            project.parts = self.parts.clone();
            project
        });
        let original = self.current_file.clone();
        if let Some(session) = self.recovery.as_mut() {
            match project {
                None => session.clear(),
                Some(project) => {
                    if let Err(err) = session.store(project, original) {
                        crate::recovery::append_log(&err.to_string());
                        self.status_msg = self.language.format(
                            "Falha na cópia de recuperação: {}",
                            &[&err.text_in(self.language)],
                        );
                    }
                }
            }
        }
    }

    pub(super) fn update_recovery(&mut self, message: Message) {
        match message {
            Message::RecoveryTick => self.store_recovery(),
            Message::RestoreRecovery if !self.pending_recoveries.is_empty() => {
                // Não perde o que já tenha sido desenhado nesta janela.
                if self.is_modified {
                    self.status_msg = self
                        .language
                        .tr("Salve o projeto atual antes de recuperar a cópia.")
                        .to_string();
                    return;
                }
                let pending = self.pending_recoveries.remove(0);
                let name = pending.copy.display_name_in(self.language);
                if let Some(dir) = pending
                    .copy
                    .original_path
                    .as_deref()
                    .and_then(std::path::Path::parent)
                    .filter(|d| d.is_dir())
                {
                    self.last_dir = dir.to_path_buf();
                }
                let project = pending.copy.project.clone();
                self.reset_to_blank_workspace(String::new());
                self.active_page_index = project
                    .active_page_index
                    .min(project.pages.len().saturating_sub(1));
                self.pages = project.pages;
                self.parts = project.parts;
                self.doc = self.pages[self.active_page_index].doc.clone();
                // Sem arquivo vinculado: salvar pergunta o destino e não substitui o original.
                self.file_path = self.language.format("{} (recuperado)", &[&name]);
                self.is_modified = true;
                self.status_msg = self.language.format(
                    "“{}” recuperado. Salve o projeto para manter as alterações.",
                    &[&name],
                );
                self.store_recovery();
                // A cópia antiga só sai depois de a nova existir em disco.
                if self
                    .recovery
                    .as_ref()
                    .is_some_and(RecoverySession::has_copy)
                {
                    pending.discard();
                }
            }
            Message::DiscardRecovery if !self.pending_recoveries.is_empty() => {
                self.pending_recoveries.remove(0).discard();
                self.status_msg = self
                    .language
                    .tr("Cópia de recuperação descartada.")
                    .to_string();
            }
            Message::PostponeRecovery => self.pending_recoveries.clear(),
            _ => {}
        }
    }

    /// Avisa, ao abrir um projeto, se ele tem peças que o programa já não suporta.
    /// Depois de abrir um ficheiro de outro programa: resume na barra de estado e, se alguma
    /// coisa ficou de fora ou só como desenho, abre o relatório.
    pub(super) fn show_import_report(&mut self, path: &std::path::Path, dropped: Vec<String>) {
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        let report = crate::conversion::after_import_in(
            self.language,
            self.language.format("Importação de {}", &[&name]),
            &self.pages,
            dropped,
        );
        self.status_msg.push(' ');
        self.status_msg.push_str(&report.summary_in(self.language));
        self.conversion_report = (!report.is_clean()).then_some(report);
    }

    pub(super) fn note_retired_items(&mut self) {
        let count = self
            .pages
            .iter()
            .flat_map(|p| &p.doc.items)
            .filter(|i| crate::symbols_retired::is_retired_item(i))
            .count();
        if count > 0 {
            self.status_msg.push_str(&self.language.format(" Atenção: {} peça(s) já não suportada(s) aparecem só como bloco e ficam guardadas no projeto.", &[&count]));
        }
    }

    /// Registra um arquivo no topo da lista dinâmica de "Últimos Arquivos".
    pub fn push_recent_file(&mut self, path: &std::path::Path) {
        let p_str = path.to_string_lossy().to_string();
        if p_str.is_empty() {
            return;
        }
        self.recent_files.retain(|x| x != &p_str);
        self.recent_files.insert(0, p_str);
        if self.recent_files.len() > 25 {
            self.recent_files.truncate(25);
        }
    }

    pub(super) fn write_project_to_path(
        &mut self,
        path: &std::path::Path,
    ) -> Result<(), crate::failure::Failure> {
        self.sync_active_page();
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|s| s.to_ascii_lowercase())
            .unwrap_or_default();
        if ext == "qet" {
            crate::qet::export_pages_to_qet(
                &self.pages,
                self.active_page_index,
                path,
                self.qet_project.as_ref(),
                &self.parts,
            )
        } else {
            crate::io::save_project_with_parts(
                path,
                &self.pages,
                self.active_page_index,
                &self.parts,
            )
        }
    }

    /// Gera os bytes PDF vetoriais prontos para impressão conforme as opções do modal de impressão.
    pub fn build_print_pdf_bytes(&self) -> Result<Vec<u8>, crate::failure::Failure> {
        let opts = crate::export::ExportOptions {
            language: self.language,
            include_cajetin: self.print_include_cajetin,
            show_terminals: false,
            monochrome: self.print_monochrome,
            simulation: false,
            wires: Default::default(),
        };
        if self.print_scope == ExportScope::Project || self.pages.len() == 1 {
            let mut snapshot = self.pages.clone();
            if self.active_page_index < snapshot.len() {
                snapshot[self.active_page_index].doc = self.doc.clone();
            }
            crate::export::export_project_to_pdf_with(&snapshot, &self.parts_list_pdf_pages(), opts)
        } else {
            let page_idx = self
                .print_page_index
                .min(self.pages.len().saturating_sub(1));
            let doc_ref = if page_idx == self.active_page_index {
                &self.doc
            } else if page_idx < self.pages.len() {
                &self.pages[page_idx].doc
            } else {
                &self.doc
            };
            crate::export::export_doc_to_pdf(doc_ref, None, opts)
        }
    }

    pub(super) fn update_file(&mut self, message: Message) -> iced::Task<Message> {
        match message {
            Message::NewDocument => {
                self.reset_to_blank_workspace(
                    self.language
                        .tr("Novo diagrama em branco criado.")
                        .to_string(),
                );
            }
            Message::LoadPresetDol => {
                self.clear_history();
                self.sim_running = false;
                self.doc = Self::example(self.language);
                self.pages = vec![crate::model::ProjectPage::new(
                    1,
                    self.language.tr("Partida Direta Trifásica"),
                    self.doc.clone(),
                )];
                self.active_page_index = 0;
                self.parts = Default::default();
                self.show_parts_list = false;
                self.current_file = None;
                self.file_path = self.language.tr("Partida Direta Trifásica").to_string();
                self.qet_project = None;
                self.selected_id = None;
                self.selected_ids.clear();
                self.is_modified = false;
                self.editing_page_name = None;
                self.editing_page_target = None;
                self.editing_page_number = None;
                self.page_context_menu = None;
                self.show_close_last_page_modal = false;
                self.pending_close_after_save = false;
                self.status_msg = self
                    .language
                    .tr("Circuito de Partida Direta Trifásica com Selo recarregado.")
                    .to_string();
            }
            Message::OpenFileDialog => {
                let start_dir = self.last_dir.clone();
                self.status_msg = self
                    .language
                    .tr("Aguardando seleção de arquivo na janela do sistema...")
                    .to_string();
                let lang = self.language;
                return iced::Task::perform(
                    async move {
                        rfd::AsyncFileDialog::new()
                            .set_title(lang.tr("Abrir Projeto (.cad, .json, .toml, .qet, .ct)"))
                            .set_directory(&start_dir)
                            .add_filter(
                                lang.tr("Todos os Projetos (*.cad, *.json, *.toml, *.qet, *.ct)"),
                                &[
                                    "cad", "CAD", "json", "JSON", "toml", "TOML", "qet", "QET",
                                    "ct", "CT",
                                ],
                            )
                            .add_filter(lang.tr("FluidSIM Pneumático (*.ct)"), &["ct", "CT"])
                            .add_filter(lang.tr("Projeto QElectroTech (*.qet)"), &["qet", "QET"])
                            .add_filter(lang.tr("CADe_SIMU Original (*.cad)"), &["cad", "CAD"])
                            .add_filter(lang.tr("Projeto JSON (*.json)"), &["json", "JSON"])
                            .add_filter(lang.tr("Projeto TOML (*.toml)"), &["toml", "TOML"])
                            .pick_file()
                            .await
                            .map(|h| h.path().to_path_buf())
                    },
                    Message::FileOpened,
                );
            }
            Message::FileOpened(maybe_path) => {
                let Some(path) = maybe_path else {
                    self.status_msg = self
                        .language
                        .tr("Abertura de arquivo cancelada.")
                        .to_string();
                    return iced::Task::none();
                };
                if let Some(parent) = path.parent() {
                    self.last_dir = parent.to_path_buf();
                }
                // Se a abertura falhar, o projeto em edição mantém o seu próprio destino de gravação.
                let previous_target = (
                    self.save_format,
                    self.file_path.clone(),
                    self.current_file.clone(),
                );
                if let Some(fmt) = SaveFormat::from_path(&path) {
                    self.save_format = fmt;
                }
                self.file_path = path.to_string_lossy().to_string();
                self.current_file = Some(path.clone());

                let is_qet = path
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(|e| e.eq_ignore_ascii_case("qet"))
                    .unwrap_or(false);

                if is_qet {
                    match crate::qet::load_qet_file(&path) {
                        Ok(project) => {
                            self.sim_running = false;
                            let mut pages = Vec::new();
                            for (idx, diag) in project.diagrams.iter().enumerate() {
                                let page_doc = crate::qet::diagram_to_document(&project, idx);
                                let title = if diag.title.trim().is_empty() {
                                    self.language.format("Folha {}", &[&(idx + 1)])
                                } else {
                                    diag.title.clone()
                                };
                                pages.push(crate::model::ProjectPage::with_origin(
                                    idx + 1,
                                    title,
                                    page_doc,
                                    Some(idx),
                                ));
                            }
                            let active_idx = pages
                                .iter()
                                .position(|p| !p.doc.items.is_empty())
                                .unwrap_or(0);
                            self.doc = pages[active_idx].doc.clone();
                            self.pages = pages;
                            self.active_page_index = active_idx;
                            self.parts = if project.parts.is_empty() {
                                crate::qet::parts_from_elements(&project, &self.pages)
                            } else {
                                project.parts.clone()
                            };
                            self.show_parts_list = false;
                            self.qet_project = Some(project);
                            self.clear_history();
                            self.select_single(None);
                            self.is_modified = false;
                            self.editing_page_name = None;
                            self.page_context_menu = None;
                            let count = self.doc.items.len();
                            let total_pages = self.pages.len();
                            let page_title = self.pages[active_idx].name.clone();
                            self.push_recent_file(&path);
                            self.status_msg = self.language.format("Projeto QET '{}' aberto ({} folhas). Folha {}/{}: {} ({} elementos).", &[&path.file_name()
                                    .map(|n| n.to_string_lossy().to_string())
                                    .unwrap_or_else(|| path.display().to_string()), &total_pages, &(active_idx + 1), &total_pages, &page_title, &count]);
                            self.note_retired_items();
                            let from_rustsimu = self.qet_project.as_ref().is_some_and(|p| {
                                p.diagrams
                                    .iter()
                                    .any(|d| d.raw_attributes.contains_key("cade_scale"))
                            });
                            if !from_rustsimu {
                                let dangling = self
                                    .qet_project
                                    .as_ref()
                                    .map_or(0, crate::qet::dangling_conductors);
                                let dropped = if dangling > 0 {
                                    vec![self.language.format(
                                        "{} conexão(ões) com uma ponta em um elemento inexistente",
                                        &[&dangling],
                                    )]
                                } else {
                                    Vec::new()
                                };
                                self.show_import_report(&path, dropped);
                            }
                        }
                        Err(err) => {
                            (self.save_format, self.file_path, self.current_file) = previous_target;
                            self.status_msg = self.language.format(
                                "Erro ao abrir QET '{}': {}",
                                &[&path.display(), &err.text_in(self.language)],
                            );
                        }
                    }
                } else {
                    match crate::io::load_project(&path) {
                        Ok(project) => {
                            self.qet_project = None;
                            self.sim_running = false;
                            let total_pages = project.pages.len();
                            self.pages = project.pages;
                            self.parts = project.parts;
                            self.show_parts_list = false;
                            self.active_page_index = project
                                .active_page_index
                                .min(self.pages.len().saturating_sub(1));
                            self.doc = self
                                .pages
                                .get(self.active_page_index)
                                .map(|p| p.doc.clone())
                                .unwrap_or_default();
                            self.clear_history();
                            self.select_single(None);
                            self.is_modified = false;
                            self.editing_page_name = None;
                            self.page_context_menu = None;
                            let count = self.doc.items.len();
                            let page_title = self
                                .pages
                                .get(self.active_page_index)
                                .map(|p| p.name.clone())
                                .unwrap_or_else(|| self.language.tr("Principal").to_string());
                            self.push_recent_file(&path);
                            self.status_msg = if total_pages > 1 {
                                self.language.format("Projeto '{}' aberto ({} folhas). Folha {}/{}: {} ({} elementos).", &[&path.file_name()
                                        .map(|n| n.to_string_lossy().to_string())
                                        .unwrap_or_else(|| path.display().to_string()), &total_pages, &(self.active_page_index + 1), &total_pages, &page_title, &count])
                            } else {
                                self.language.format(
                                    "Projeto '{}' aberto com sucesso ({} elementos).",
                                    &[
                                        &path
                                            .file_name()
                                            .map(|n| n.to_string_lossy().to_string())
                                            .unwrap_or_else(|| path.display().to_string()),
                                        &count,
                                    ],
                                )
                            };
                            self.note_retired_items();
                            let ext = path
                                .extension()
                                .and_then(|e| e.to_str())
                                .unwrap_or_default()
                                .to_ascii_lowercase();
                            if ext == "ct" {
                                let dropped = std::fs::read(&path)
                                    .map(|b| crate::ct::dropped_objects(self.language, &b))
                                    .unwrap_or_default();
                                self.show_import_report(&path, dropped);
                            } else if ext == "cad" {
                                self.show_import_report(&path, Vec::new());
                            }
                        }
                        Err(err) => {
                            (self.save_format, self.file_path, self.current_file) = previous_target;
                            self.status_msg = self.language.format(
                                "Erro ao abrir '{}': {}",
                                &[&path.display(), &err.text_in(self.language)],
                            );
                        }
                    }
                }
            }
            Message::SelectSaveFormat(fmt) => {
                self.save_format = fmt;
                if let Some(ref mut cur) = self.current_file {
                    cur.set_extension(fmt.extension());
                    self.file_path = cur.to_string_lossy().to_string();
                }
                self.status_msg = self.language.format(
                    "Formato padrão de salvamento alterado para {}.",
                    &[&self.language.tr(&fmt.to_string())],
                );
            }
            Message::SaveDocument => {
                if let Some(ref path) = self.current_file {
                    let ext = path
                        .extension()
                        .and_then(|e| e.to_str())
                        .map(|s| s.to_ascii_lowercase())
                        .unwrap_or_default();
                    if ext == "json" || ext == "toml" || ext == "qet" {
                        let parent_writable = path
                            .parent()
                            .map(crate::paths::is_dir_writable)
                            .unwrap_or(false);
                        if !parent_writable {
                            self.last_dir = crate::paths::writable_dir_or_fallback(&self.last_dir);
                            let task = self.update(Message::SaveFileDialog);
                            self.status_msg =
                                self.language.tr("A pasta de origem é somente leitura. Escolha onde salvar a cópia.")
                                    .to_string();
                            return task;
                        }
                        let path_clone = path.clone();
                        match self.write_project_to_path(&path_clone) {
                            Ok(()) => {
                                self.is_modified = false;
                                self.store_recovery();
                                self.push_recent_file(&path_clone);
                                self.status_msg = self.language.format(
                                    "Projeto salvo com sucesso em '{}'.",
                                    &[&path_clone.display()],
                                );
                            }
                            Err(err) => {
                                self.status_msg = self.language.format(
                                    "Erro ao salvar '{}': {}",
                                    &[&path_clone.display(), &err.text_in(self.language)],
                                );
                            }
                        }
                        return iced::Task::none();
                    }
                }
                // Se for a primeira vez salvando ou se for um arquivo .cad importado, solicita nome e formato (TOML padrão)
                return self.update(Message::SaveFileDialog);
            }
            Message::SaveFileDialog => {
                let start_dir = crate::paths::writable_dir_or_fallback(&self.last_dir);
                let preferred_fmt = self.save_format;
                let stem = self
                    .current_file
                    .as_ref()
                    .and_then(|p| p.file_stem())
                    .and_then(|s| s.to_str())
                    .filter(|s| !s.is_empty())
                    .unwrap_or(self.language.tr("projeto_cadesimu"));
                let default_name = format!("{}.{}", stem, preferred_fmt.extension());

                self.status_msg =
                    self.language.tr("Escolha onde salvar o projeto (.json, .toml ou .qet) na janela do sistema...")
                        .to_string();

                return iced::Task::perform(
                    pick_save_project_path(
                        self.language,
                        self.language
                            .tr("Salvar Projeto (.json, .toml, .qet)")
                            .to_string(),
                        start_dir,
                        default_name,
                        preferred_fmt,
                    ),
                    Message::FileSaved,
                );
            }
            Message::OpenExportModal => {
                self.sync_active_page();
                self.show_export_modal = true;
                self.export_page_index = self.active_page_index;
                self.status_msg = self
                    .language
                    .tr("Escolha o formato e a folha para exportar.")
                    .to_string();
            }
            Message::CloseExportModal => {
                self.show_export_modal = false;
            }
            Message::SelectExportFormat(fmt) => {
                self.export_format = fmt;
                let valid_scopes = ExportScope::valid_scopes(fmt, self.pages.len() > 1);
                if !valid_scopes.contains(&self.export_scope) {
                    self.export_scope = valid_scopes[0];
                }
            }
            Message::SelectExportScope(scope) => {
                self.export_scope = scope;
            }
            Message::ToggleExportCajetin(enabled) => {
                self.export_include_cajetin = enabled;
            }
            Message::ToggleExportShowTerminals(enabled) => {
                self.export_show_terminals = enabled;
            }
            Message::ToggleExportMonochrome(enabled) => {
                self.export_monochrome = enabled;
            }
            Message::SelectExportPage(idx) => {
                self.export_page_index = idx;
            }
            Message::ConfirmExport => {
                self.show_export_modal = false;
                let fmt = self.export_format;
                let scope = self.export_scope;
                let export_options = crate::export::ExportOptions {
                    language: self.language,
                    include_cajetin: self.export_include_cajetin,
                    show_terminals: self.export_show_terminals,
                    monochrome: self.export_monochrome,
                    simulation: false,
                    wires: Default::default(),
                };
                let selected_id = self.selected_id;

                if scope == ExportScope::Selection && selected_id.is_none() {
                    self.status_msg = self
                        .language
                        .tr("Selecione um elemento antes de exportar a seleção.")
                        .to_string();
                    return iced::Task::none();
                }

                let page_idx = self
                    .export_page_index
                    .min(self.pages.len().saturating_sub(1));
                let doc_to_export = if page_idx == self.active_page_index {
                    self.doc.clone()
                } else if page_idx < self.pages.len() {
                    self.pages[page_idx].doc.clone()
                } else {
                    self.doc.clone()
                };

                let page_title = if page_idx < self.pages.len() {
                    self.pages[page_idx].name.clone()
                } else {
                    self.language.tr("Folha 1").to_string()
                };

                let start_dir = crate::paths::writable_dir_or_fallback(&self.last_dir);
                let stem = self
                    .current_file
                    .as_ref()
                    .and_then(|p| p.file_stem())
                    .and_then(|s| s.to_str())
                    .unwrap_or(self.language.tr("projeto"));

                let clean_title: String = page_title
                    .chars()
                    .map(|c| {
                        if c.is_alphanumeric() || c == '_' || c == '-' {
                            c
                        } else {
                            '_'
                        }
                    })
                    .collect();

                let default_name = match scope {
                    ExportScope::Project => self
                        .language
                        .format("{}_completo.{}", &[&stem, &fmt.extension()]),
                    ExportScope::Selection => self.language.format(
                        "{}_{}_selecao.{}",
                        &[&stem, &clean_title.trim_matches('_'), &fmt.extension()],
                    ),
                    ExportScope::DrawnRegion => self.language.format(
                        "{}_{}_recorte.{}",
                        &[&stem, &clean_title.trim_matches('_'), &fmt.extension()],
                    ),
                    ExportScope::Page => {
                        if self.pages.len() > 1 {
                            format!(
                                "{stem}_{}.{}",
                                clean_title.trim_matches('_'),
                                fmt.extension()
                            )
                        } else {
                            format!("{stem}.{}", fmt.extension())
                        }
                    }
                };

                let lang = self.language;

                return iced::Task::perform(
                    async move {
                        let dialog = rfd::AsyncFileDialog::new()
                            .set_title(lang.tr("Exportar esquema elétrico"))
                            .set_directory(&start_dir)
                            .set_file_name(&default_name)
                            .add_filter(lang.tr(fmt.filter_label()), &[fmt.extension()]);

                        dialog.save_file().await.map(|h| h.path().to_path_buf())
                    },
                    move |path| {
                        Message::FileExported(
                            path,
                            Box::new(doc_to_export.clone()),
                            page_title.clone(),
                            fmt,
                            scope,
                            export_options,
                            selected_id,
                        )
                    },
                );
            }
            Message::FileExported(
                maybe_path,
                doc,
                page_title,
                fmt,
                scope,
                export_options,
                selected_id,
            ) => {
                let Some(path) = maybe_path else {
                    self.status_msg = self.language.tr("Exportação cancelada.").to_string();
                    return iced::Task::none();
                };
                if let Some(parent) = path.parent() {
                    self.last_dir = parent.to_path_buf();
                }

                let filter_slice = if scope == ExportScope::Selection {
                    selected_id.map(|id| vec![id])
                } else if scope == ExportScope::DrawnRegion {
                    Some(doc.items.iter().map(|i| i.id).collect::<Vec<_>>())
                } else {
                    None
                };
                let items_filter = filter_slice.as_deref();
                let mut effective_options = export_options;
                if scope == ExportScope::DrawnRegion {
                    effective_options.include_cajetin = false;
                }

                let res: Result<(), crate::failure::Failure> = match fmt {
                    ExportFormat::Cad => {
                        let bytes =
                            crate::export::export_to_cad(&doc, effective_options.include_cajetin);
                        crate::io::atomic_write(&path, bytes)
                    }
                    ExportFormat::Svg => {
                        if scope == ExportScope::DrawnRegion {
                            crate::export::export_drawn_region_to_svg(&doc, effective_options)
                                .and_then(|svg| crate::io::atomic_write(&path, svg.as_bytes()))
                        } else {
                            let svg =
                                crate::export::export_to_svg(&doc, items_filter, effective_options);
                            crate::io::atomic_write(&path, svg.as_bytes())
                        }
                    }
                    ExportFormat::Dxf => {
                        let dxf =
                            crate::export::export_to_dxf(&doc, items_filter, effective_options);
                        crate::io::atomic_write(&path, dxf)
                    }
                    ExportFormat::Png => {
                        if scope == ExportScope::DrawnRegion {
                            crate::export::export_drawn_region_to_png(&doc, effective_options, None)
                                .and_then(|bytes| crate::io::atomic_write(&path, bytes))
                        } else {
                            crate::export::export_to_png(
                                &doc,
                                items_filter,
                                effective_options,
                                None,
                            )
                            .and_then(|bytes| crate::io::atomic_write(&path, bytes))
                        }
                    }
                    ExportFormat::Jpg => {
                        crate::export::export_to_jpg(&doc, items_filter, effective_options, None)
                            .and_then(|bytes| crate::io::atomic_write(&path, bytes))
                    }
                    ExportFormat::Bmp => {
                        if scope == ExportScope::DrawnRegion {
                            crate::export::export_drawn_region_to_bmp(&doc, effective_options, None)
                                .and_then(|bytes| crate::io::atomic_write(&path, bytes))
                        } else {
                            crate::export::export_to_bmp(
                                &doc,
                                items_filter,
                                effective_options,
                                None,
                            )
                            .and_then(|bytes| crate::io::atomic_write(&path, bytes))
                        }
                    }
                    ExportFormat::Pdf => {
                        let pdf_res = if scope == ExportScope::Project {
                            crate::export::export_project_to_pdf_with(
                                &self.pages,
                                &self.parts_list_pdf_pages(),
                                effective_options,
                            )
                        } else {
                            crate::export::export_doc_to_pdf(&doc, items_filter, effective_options)
                        };
                        pdf_res.and_then(|bytes| crate::io::atomic_write(&path, bytes))
                    }
                };

                match res {
                    Ok(()) => {
                        self.status_msg = self.language.format(
                            "Exportação de '{}' concluída com sucesso ({} - {}): '{}'",
                            &[
                                &page_title,
                                &self.language.tr(&fmt.to_string()),
                                &self.language.tr(scope.label()),
                                &path.display(),
                            ],
                        );
                        if fmt == ExportFormat::Cad {
                            let report = crate::conversion::for_cad_export_in(
                                self.language,
                                &doc,
                                self.pages.len(),
                                !self.parts.is_empty(),
                            );
                            if !report.is_clean() {
                                self.status_msg.push(' ');
                                self.status_msg.push_str(&report.summary_in(self.language));
                                self.conversion_report = Some(report);
                            }
                        }
                    }
                    Err(err) => {
                        self.status_msg = self.language.format(
                            "Erro ao exportar arquivo: {}",
                            &[&err.text_in(self.language)],
                        );
                    }
                }
            }
            Message::FileSaved(maybe_path) => {
                let Some(mut path) = maybe_path else {
                    self.pending_close_after_save = false;
                    self.status_msg = self.language.tr("Salvamento cancelado.").to_string();
                    return iced::Task::none();
                };
                if let Some(parent) = path.parent() {
                    self.last_dir = parent.to_path_buf();
                }
                // Se o caminho retornado pela janela do sistema não tiver extensão conhecida, aplica o formato escolhido
                if let Some(fmt) = SaveFormat::from_path(&path) {
                    self.save_format = fmt;
                } else {
                    path.set_extension(self.save_format.extension());
                }

                self.file_path = path.to_string_lossy().to_string();
                self.current_file = Some(path.clone());

                match self.write_project_to_path(&path) {
                    Ok(()) => {
                        self.is_modified = false;
                        self.store_recovery();
                        self.push_recent_file(&path);
                        if std::mem::take(&mut self.pending_close_after_save) {
                            self.reset_to_blank_workspace(
                                self.language
                                    .format("Projeto salvo em '{}' e fechado.", &[&path.display()]),
                            );
                        } else {
                            self.status_msg = self.language.format(
                                "Projeto salvo com sucesso em '{}' ({}).",
                                &[
                                    &path.display(),
                                    &self.language.tr(&self.save_format.to_string()),
                                ],
                            );
                        }
                    }
                    Err(err) => {
                        self.pending_close_after_save = false;
                        self.status_msg = self.language.format(
                            "Erro ao salvar '{}': {}",
                            &[&path.display(), &err.text_in(self.language)],
                        );
                    }
                }
            }
            Message::FilePathChanged(p) => {
                self.file_path = p;
            }
            Message::LoadFromPath => {
                let path = PathBuf::from(self.file_path.trim());
                if let Some(parent) = path.parent() {
                    if parent.is_dir() {
                        self.last_dir = parent.to_path_buf();
                    }
                }
                if let Some(fmt) = SaveFormat::from_path(&path) {
                    self.save_format = fmt;
                }
                self.current_file = Some(path.clone());

                let is_qet = path
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(|e| e.eq_ignore_ascii_case("qet"))
                    .unwrap_or(false);

                if is_qet {
                    match crate::qet::load_qet_file(&path) {
                        Ok(project) => {
                            self.sim_running = false;
                            let active_idx = project
                                .diagrams
                                .iter()
                                .position(|d| !d.elements.is_empty())
                                .unwrap_or(0);
                            let doc = crate::qet::diagram_to_document(&project, active_idx);
                            let count = doc.items.len();
                            let total_pages = project.diagrams.len();
                            let page_title = project
                                .diagrams
                                .get(active_idx)
                                .map(|d| d.title.clone())
                                .unwrap_or_default();
                            self.doc = doc;
                            self.qet_project = Some(project);
                            self.selected_id = None;
                            self.push_recent_file(&path);
                            self.status_msg = self.language.format("Projeto QET '{}' aberto ({} folhas). Folha {}/{}: {} ({} elementos).", &[&path.file_name()
                                    .map(|n| n.to_string_lossy().to_string())
                                    .unwrap_or_else(|| path.display().to_string()), &total_pages, &(active_idx + 1), &total_pages, &page_title, &count]);
                        }
                        Err(err) => {
                            self.status_msg = self
                                .language
                                .format("Erro ao abrir QET: {}", &[&err.text_in(self.language)]);
                        }
                    }
                } else {
                    self.qet_project = None;
                    match load_document(&path) {
                        Ok(loaded) => {
                            self.sim_running = false;
                            let count = loaded.items.len();
                            self.doc = loaded;
                            self.selected_id = None;
                            self.push_recent_file(&path);
                            self.status_msg = self.language.format(
                                "Arquivo '{}' carregado com sucesso ({} elementos).",
                                &[&path.display(), &count],
                            );
                        }
                        Err(err) => {
                            self.status_msg = self
                                .language
                                .format("Erro ao abrir: {}", &[&err.text_in(self.language)]);
                        }
                    }
                }
            }
            Message::SaveAsCad => {
                // Reclassificado conforme Decisão D1: .cad é formato de exportação de folha única
                return self.update(Message::OpenExportModal);
            }
            Message::SaveAsJson => {
                let mut path = PathBuf::from(self.file_path.trim());
                path.set_extension("json");
                self.file_path = path.to_string_lossy().to_string();
                match save_document(&path, &self.doc) {
                    Ok(()) => {
                        self.status_msg = self
                            .language
                            .format("Salvo em formato nativo JSON: '{}'", &[&path.display()]);
                    }
                    Err(e) => {
                        self.status_msg = self.language.format(
                            "Erro ao salvar '{}': {}",
                            &[&path.display(), &e.text_in(self.language)],
                        )
                    }
                }
            }
            Message::SaveAsToml => {
                let mut path = PathBuf::from(self.file_path.trim());
                path.set_extension("toml");
                self.file_path = path.to_string_lossy().to_string();
                match save_document(&path, &self.doc) {
                    Ok(()) => {
                        self.status_msg = self
                            .language
                            .format("Salvo em formato nativo TOML: '{}'", &[&path.display()]);
                    }
                    Err(e) => {
                        self.status_msg = self.language.format(
                            "Erro ao salvar '{}': {}",
                            &[&path.display(), &e.text_in(self.language)],
                        )
                    }
                }
            }
            Message::CloseDocument => {
                self.reset_to_blank_workspace(self.language.tr("Esquema fechado.").to_string());
            }
            Message::SaveAll => {
                // O projeto grava sempre todas as folhas num único arquivo.
                return self.update(Message::SaveDocument);
            }
            Message::SaveCopyDialog => {
                self.sync_active_page();
                let start_dir = crate::paths::writable_dir_or_fallback(&self.last_dir);
                let preferred_fmt = self.save_format;
                let stem = self
                    .current_file
                    .as_ref()
                    .and_then(|p| p.file_stem())
                    .and_then(|s| s.to_str())
                    .filter(|s| !s.is_empty())
                    .unwrap_or(self.language.tr("projeto_cadesimu"));
                let default_name = self
                    .language
                    .format("{}_copia.{}", &[&stem, &preferred_fmt.extension()]);
                self.status_msg = self
                    .language
                    .tr("Escolha onde salvar uma cópia do projeto...")
                    .to_string();
                return iced::Task::perform(
                    pick_save_project_path(
                        self.language,
                        self.language
                            .tr("Salvar Cópia do Projeto (.json, .toml, .qet)")
                            .to_string(),
                        start_dir,
                        default_name,
                        preferred_fmt,
                    ),
                    Message::FileCopySaved,
                );
            }
            Message::FileCopySaved(maybe_path) => {
                let Some(mut path) = maybe_path else {
                    self.status_msg = self
                        .language
                        .tr("Salvamento de cópia cancelado.")
                        .to_string();
                    return iced::Task::none();
                };
                if path.extension().is_none() {
                    path.set_extension(self.save_format.extension());
                }
                match self.write_project_to_path(&path) {
                    Ok(()) => {
                        self.push_recent_file(&path);
                        self.status_msg = self.language.format(
                            "Cópia salva com sucesso em '{}' (arquivo original mantido).",
                            &[&path.display()],
                        );
                    }
                    Err(err) => {
                        self.status_msg = self.language.format(
                            "Erro ao salvar cópia '{}': {}",
                            &[&path.display(), &err.text_in(self.language)],
                        );
                    }
                }
            }
            Message::ClearRecentFiles => {
                self.recent_files.clear();
                self.selected_recent_project = None;
                self.status_msg = self
                    .language
                    .tr("Lista de últimos arquivos limpa.")
                    .to_string();
            }
            Message::PrintDocument | Message::OpenPrintModal | Message::OpenPrintPreview => {
                self.sync_active_page();
                self.show_print_modal = true;
                self.print_page_index = self.active_page_index;
                self.open_menu = None;
                self.open_submenu = None;
                self.status_msg = self
                    .language
                    .tr("Confira a prévia antes de imprimir.")
                    .to_string();
            }
            Message::ExportDrawnRegionImage(fmt) => {
                self.sync_active_page();
                if self.doc.items.is_empty() {
                    self.status_msg = self
                        .language
                        .tr("Desenho vazio: adicione elementos antes de exportar a região.")
                        .to_string();
                    return iced::Task::none();
                }
                self.export_format = fmt;
                self.export_scope = ExportScope::DrawnRegion;
                self.export_page_index = self.active_page_index;
                self.export_include_cajetin = false;
                self.open_menu = None;
                self.open_submenu = None;
                return self.update(Message::ConfirmExport);
            }
            Message::ClosePrintModal => {
                self.show_print_modal = false;
            }
            Message::SelectPrintScope(scope) => {
                self.print_scope = scope;
            }
            Message::SelectPrintPage(idx) => {
                self.print_page_index = idx;
            }
            Message::TogglePrintCajetin(v) => {
                self.print_include_cajetin = v;
            }
            Message::TogglePrintParts(v) => {
                self.print_include_parts = v;
            }
            Message::TogglePrintMonochrome(v) => {
                self.print_monochrome = v;
            }
            Message::ConfirmPrint => {
                self.show_print_modal = false;
                match self.build_print_pdf_bytes() {
                    Ok(pdf_bytes) => {
                        let tmp_pdf = std::env::temp_dir().join("rustsimu_impressao.pdf");
                        if let Err(err) = crate::io::atomic_write(&tmp_pdf, &pdf_bytes) {
                            self.status_msg = self.language.format(
                                "Erro ao preparar PDF de impressão: {}",
                                &[&err.text_in(self.language)],
                            );
                            return iced::Task::none();
                        }
                        #[cfg(target_os = "linux")]
                        let launch_res =
                            std::process::Command::new("xdg-open").arg(&tmp_pdf).spawn();
                        #[cfg(target_os = "macos")]
                        let launch_res = std::process::Command::new("open").arg(&tmp_pdf).spawn();
                        #[cfg(target_os = "windows")]
                        let launch_res = std::process::Command::new("cmd")
                            .args(["/C", "start", ""])
                            .arg(&tmp_pdf)
                            .spawn();
                        #[cfg(not(any(
                            target_os = "linux",
                            target_os = "macos",
                            target_os = "windows"
                        )))]
                        let launch_res: Result<
                            std::process::Child,
                            std::io::Error,
                        > = Err(std::io::Error::new(
                            std::io::ErrorKind::Unsupported,
                            self.language.tr("Sistema operacional sem suporte"),
                        ));

                        match launch_res {
                            Ok(_) => {
                                self.status_msg = self.language.format("PDF de impressão gerado em '{}' e enviado ao visualizador do sistema.", &[&tmp_pdf.display()]);
                            }
                            Err(_) => {
                                self.status_msg = self.language.format(
                                    "PDF de impressão gerado em '{}' ({} bytes).",
                                    &[&tmp_pdf.display(), &pdf_bytes.len()],
                                );
                            }
                        }
                    }
                    Err(err) => {
                        self.status_msg = self.language.format(
                            "Erro ao gerar impressão PDF: {}",
                            &[&err.text_in(self.language)],
                        );
                    }
                }
            }
            Message::SavePrintPdf => {
                self.show_print_modal = false;
                self.export_format = ExportFormat::Pdf;
                self.export_scope = self.print_scope;
                self.export_page_index = self.print_page_index;
                self.export_include_cajetin = self.print_include_cajetin;
                self.export_monochrome = self.print_monochrome;
                self.export_show_terminals = false;
                return self.update(Message::ConfirmExport);
            }
            Message::RecentProjectSelected(path_str) => {
                let p = PathBuf::from(&path_str);
                return iced::Task::done(Message::FileOpened(Some(p)));
            }
            Message::SelectRecentProject(path) => {
                let now = std::time::Instant::now();
                let is_double_click =
                    if let Some((ref last_path, last_time)) = self.last_recent_project_click {
                        last_path == &path
                            && now.duration_since(last_time) < std::time::Duration::from_millis(400)
                    } else {
                        false
                    };
                self.last_recent_project_click = Some((path.clone(), now));
                self.selected_recent_project = Some(path.clone());

                if is_double_click {
                    return self.update(Message::RecentProjectSelected(path));
                }
                self.status_msg = self.language.format("Projeto recente selecionado: {}. Use Delete para remover ou clique duas vezes para abrir.", &[&path]);
            }
            Message::RequestDeleteRecentProject(path_str) => {
                self.project_to_delete = Some(path_str);
                self.show_confirm_delete_modal = true;
                self.status_msg = self
                    .language
                    .tr("Confirmar remoção de projeto recente...")
                    .to_string();
            }
            Message::ConfirmDeleteRecentProject => {
                if let Some(path_str) = self.project_to_delete.take() {
                    self.recent_files.retain(|p| p != &path_str);
                    if self.selected_recent_project.as_deref() == Some(&path_str) {
                        self.selected_recent_project = None;
                    }
                    self.status_msg = self
                        .language
                        .tr("Projeto removido da lista recente.")
                        .to_string();
                }
                self.show_confirm_delete_modal = false;
            }
            Message::CancelDeleteRecentProject => {
                self.project_to_delete = None;
                self.show_confirm_delete_modal = false;
                self.status_msg = self
                    .language
                    .tr("Exclusão de projeto recente cancelada.")
                    .to_string();
            }
            Message::DeleteRecentProject(path_str) => {
                self.recent_files.retain(|p| p != &path_str);
                if self.selected_recent_project.as_deref() == Some(&path_str) {
                    self.selected_recent_project = None;
                }
                self.status_msg = self
                    .language
                    .tr("Projeto removido da lista recente.")
                    .to_string();
            }
            Message::ExportDialog => {
                return self.update(Message::OpenExportModal);
            }
            _ => {}
        }
        iced::Task::none()
    }
}
