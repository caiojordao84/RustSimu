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
                crate::recovery::append_log(&err);
                self.status_msg = format!("Cópia de recuperação indisponível: {err}");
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
                        crate::recovery::append_log(&err);
                        self.status_msg = format!("Falha na cópia de recuperação: {err}");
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
                    self.status_msg =
                        "Salve o projeto atual antes de recuperar a cópia.".to_string();
                    return;
                }
                let pending = self.pending_recoveries.remove(0);
                let name = pending.copy.display_name();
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
                self.file_path = format!("{name} (recuperado)");
                self.is_modified = true;
                self.status_msg = format!("'{name}' recuperado. Salve para guardar as alterações.");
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
                self.status_msg = "Cópia de recuperação descartada.".to_string();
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
        let report =
            crate::conversion::after_import(format!("Importação de {name}"), &self.pages, dropped);
        self.status_msg.push(' ');
        self.status_msg.push_str(&report.summary());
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
            self.status_msg.push_str(&format!(
                " Atenção: {count} peça(s) já não suportada(s) aparecem só como bloco e ficam guardadas no projeto."
            ));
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

    pub(super) fn write_project_to_path(&mut self, path: &std::path::Path) -> Result<(), String> {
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
    pub fn build_print_pdf_bytes(&self) -> Result<Vec<u8>, String> {
        let opts = crate::export::ExportOptions {
            include_cajetin: self.print_include_cajetin,
            show_terminals: false,
            monochrome: self.print_monochrome,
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
                self.reset_to_blank_workspace("Novo diagrama em branco criado.".to_string());
            }
            Message::LoadPresetDol => {
                self.clear_history();
                self.sim_running = false;
                self.doc = build_dol_starter_preset();
                self.pages = vec![crate::model::ProjectPage::new(
                    1,
                    "Partida Direta Trifásica",
                    self.doc.clone(),
                )];
                self.active_page_index = 0;
                self.parts = Default::default();
                self.show_parts_list = false;
                self.current_file = None;
                self.file_path = "Partida Direta Trifásica".to_string();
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
                self.status_msg =
                    "Circuito de Partida Direta Trifásica com Selo recarregado.".to_string();
            }
            Message::OpenFileDialog => {
                let start_dir = self.last_dir.clone();
                self.status_msg =
                    "Aguardando seleção de arquivo na janela do sistema...".to_string();
                return iced::Task::perform(
                    async move {
                        rfd::AsyncFileDialog::new()
                            .set_title("Abrir Projeto (.cad, .json, .toml, .qet, .ct)")
                            .set_directory(&start_dir)
                            .add_filter(
                                "Todos os Projetos (*.cad, *.json, *.toml, *.qet, *.ct)",
                                &[
                                    "cad", "CAD", "json", "JSON", "toml", "TOML", "qet", "QET",
                                    "ct", "CT",
                                ],
                            )
                            .add_filter("FluidSIM Pneumático (*.ct)", &["ct", "CT"])
                            .add_filter("Projeto QElectroTech (*.qet)", &["qet", "QET"])
                            .add_filter("CADe_SIMU Original (*.cad)", &["cad", "CAD"])
                            .add_filter("Projeto JSON (*.json)", &["json", "JSON"])
                            .add_filter("Projeto TOML (*.toml)", &["toml", "TOML"])
                            .pick_file()
                            .await
                            .map(|h| h.path().to_path_buf())
                    },
                    Message::FileOpened,
                );
            }
            Message::FileOpened(maybe_path) => {
                let Some(path) = maybe_path else {
                    self.status_msg = "Abertura de arquivo cancelada.".to_string();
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
                                    format!("Folha {}", idx + 1)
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
                            self.status_msg = format!(
                                "Projeto QET '{}' aberto ({total_pages} folhas). Folha {}/{}: {} ({count} elementos).",
                                path.file_name()
                                    .map(|n| n.to_string_lossy().to_string())
                                    .unwrap_or_else(|| path.display().to_string()),
                                active_idx + 1,
                                total_pages,
                                page_title
                            );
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
                                    vec![format!(
                                        "{dangling} ligação(ões) com uma ponta num elemento que não existe"
                                    )]
                                } else {
                                    Vec::new()
                                };
                                self.show_import_report(&path, dropped);
                            }
                        }
                        Err(err) => {
                            (self.save_format, self.file_path, self.current_file) = previous_target;
                            self.status_msg =
                                format!("Erro ao abrir QET '{}': {err}", path.display());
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
                                .unwrap_or_else(|| "Principal".to_string());
                            self.push_recent_file(&path);
                            self.status_msg = if total_pages > 1 {
                                format!(
                                    "Projeto '{}' aberto ({total_pages} folhas). Folha {}/{}: {} ({count} elementos).",
                                    path.file_name()
                                        .map(|n| n.to_string_lossy().to_string())
                                        .unwrap_or_else(|| path.display().to_string()),
                                    self.active_page_index + 1,
                                    total_pages,
                                    page_title
                                )
                            } else {
                                format!(
                                    "Projeto '{}' aberto com sucesso ({count} elementos).",
                                    path.file_name()
                                        .map(|n| n.to_string_lossy().to_string())
                                        .unwrap_or_else(|| path.display().to_string())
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
                                    .map(|b| crate::ct::dropped_objects(&b))
                                    .unwrap_or_default();
                                self.show_import_report(&path, dropped);
                            } else if ext == "cad" {
                                self.show_import_report(&path, Vec::new());
                            }
                        }
                        Err(err) => {
                            (self.save_format, self.file_path, self.current_file) = previous_target;
                            self.status_msg = format!("Erro ao abrir '{}': {err}", path.display());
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
                self.status_msg = format!("Formato padrão de salvamento alterado para {}.", fmt);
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
                                "Pasta de origem é somente leitura; escolha onde salvar sua cópia do projeto."
                                    .to_string();
                            return task;
                        }
                        let path_clone = path.clone();
                        match self.write_project_to_path(&path_clone) {
                            Ok(()) => {
                                self.is_modified = false;
                                self.store_recovery();
                                self.push_recent_file(&path_clone);
                                self.status_msg = format!(
                                    "Projeto salvo com sucesso em '{}'.",
                                    path_clone.display()
                                );
                            }
                            Err(err) => {
                                self.status_msg =
                                    format!("Erro ao salvar '{}': {err}", path_clone.display());
                            }
                        }
                        return iced::Task::none();
                    }
                }
                // Se for a primeira vez salvando ou se for um arquivo .cad importado, solicita nome e formato (JSON padrão)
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
                    .unwrap_or("projeto_cadesimu");
                let default_name = format!("{}.{}", stem, preferred_fmt.extension());

                self.status_msg =
                    "Escolha onde salvar o projeto (.json, .toml ou .qet) na janela do sistema..."
                        .to_string();

                return iced::Task::perform(
                    pick_save_project_path(
                        "Salvar Projeto (.json, .toml, .qet)".to_string(),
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
                self.status_msg =
                    "Exportação: Escolha o formato (.png, .jpg, .bmp, .svg, .dxf, .cad, .ct ou .pdf) e a folha a exportar."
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
                    include_cajetin: self.export_include_cajetin,
                    show_terminals: self.export_show_terminals,
                    monochrome: self.export_monochrome,
                };
                let selected_id = self.selected_id;

                if scope == ExportScope::Selection && selected_id.is_none() {
                    self.status_msg = "Aviso: Nenhum elemento selecionado na folha para exportar a seleção. Selecione um elemento antes de exportar.".to_string();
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
                    "Folha 1".to_string()
                };

                let start_dir = crate::paths::writable_dir_or_fallback(&self.last_dir);
                let stem = self
                    .current_file
                    .as_ref()
                    .and_then(|p| p.file_stem())
                    .and_then(|s| s.to_str())
                    .unwrap_or("projeto");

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
                    ExportScope::Project => format!("{stem}_completo.{}", fmt.extension()),
                    ExportScope::Selection => format!(
                        "{stem}_{}_selecao.{}",
                        clean_title.trim_matches('_'),
                        fmt.extension()
                    ),
                    ExportScope::DrawnRegion => format!(
                        "{stem}_{}_recorte.{}",
                        clean_title.trim_matches('_'),
                        fmt.extension()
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

                return iced::Task::perform(
                    async move {
                        let dialog = rfd::AsyncFileDialog::new()
                            .set_title("Exportar Esquema Elétrico")
                            .set_directory(&start_dir)
                            .set_file_name(&default_name)
                            .add_filter(fmt.filter_label(), &[fmt.extension()]);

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
                    self.status_msg = "Exportação cancelada.".to_string();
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

                let res: Result<(), String> = match fmt {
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
                        self.status_msg = format!(
                            "Exportação de '{page_title}' concluída com sucesso ({fmt} - {}): '{}'",
                            scope.label(),
                            path.display()
                        );
                        if fmt == ExportFormat::Cad {
                            let report = crate::conversion::for_cad_export(
                                &doc,
                                self.pages.len(),
                                !self.parts.is_empty(),
                            );
                            if !report.is_clean() {
                                self.status_msg.push(' ');
                                self.status_msg.push_str(&report.summary());
                                self.conversion_report = Some(report);
                            }
                        }
                    }
                    Err(err) => {
                        self.status_msg = format!("Erro ao exportar arquivo: {err}");
                    }
                }
            }
            Message::FileSaved(maybe_path) => {
                let Some(mut path) = maybe_path else {
                    self.pending_close_after_save = false;
                    self.status_msg = "Salvamento cancelado.".to_string();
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
                            self.reset_to_blank_workspace(format!(
                                "Projeto salvo em '{}' e fechado.",
                                path.display()
                            ));
                        } else {
                            self.status_msg = format!(
                                "Projeto salvo com sucesso em '{}' ({}).",
                                path.display(),
                                self.save_format
                            );
                        }
                    }
                    Err(err) => {
                        self.pending_close_after_save = false;
                        self.status_msg = format!("Erro ao salvar '{}': {err}", path.display());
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
                            self.status_msg = format!(
                                "Projeto QET '{}' aberto ({total_pages} folhas). Folha {}/{}: {} ({count} elementos).",
                                path.file_name()
                                    .map(|n| n.to_string_lossy().to_string())
                                    .unwrap_or_else(|| path.display().to_string()),
                                active_idx + 1,
                                total_pages,
                                page_title
                            );
                        }
                        Err(err) => {
                            self.status_msg = format!("Erro ao abrir QET: {err}");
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
                            self.status_msg = format!(
                                "Arquivo '{}' carregado com sucesso ({count} elementos).",
                                path.display()
                            );
                        }
                        Err(err) => {
                            self.status_msg = format!("Erro ao abrir: {err}");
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
                        self.status_msg =
                            format!("Salvo em formato nativo JSON: '{}'", path.display());
                    }
                    Err(e) => self.status_msg = e,
                }
            }
            Message::SaveAsToml => {
                let mut path = PathBuf::from(self.file_path.trim());
                path.set_extension("toml");
                self.file_path = path.to_string_lossy().to_string();
                match save_document(&path, &self.doc) {
                    Ok(()) => {
                        self.status_msg =
                            format!("Salvo em formato nativo TOML: '{}'", path.display());
                    }
                    Err(e) => self.status_msg = e,
                }
            }
            Message::CloseDocument => {
                self.reset_to_blank_workspace("Esquema fechado.".to_string());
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
                    .unwrap_or("projeto_cadesimu");
                let default_name = format!("{}_copia.{}", stem, preferred_fmt.extension());
                self.status_msg = "Escolha onde salvar uma cópia do projeto...".to_string();
                return iced::Task::perform(
                    pick_save_project_path(
                        "Salvar Cópia do Projeto (.json, .toml, .qet)".to_string(),
                        start_dir,
                        default_name,
                        preferred_fmt,
                    ),
                    Message::FileCopySaved,
                );
            }
            Message::FileCopySaved(maybe_path) => {
                let Some(mut path) = maybe_path else {
                    self.status_msg = "Salvamento de cópia cancelado.".to_string();
                    return iced::Task::none();
                };
                if path.extension().is_none() {
                    path.set_extension(self.save_format.extension());
                }
                match self.write_project_to_path(&path) {
                    Ok(()) => {
                        self.push_recent_file(&path);
                        self.status_msg = format!(
                            "Cópia salva com sucesso em '{}' (arquivo original mantido).",
                            path.display()
                        );
                    }
                    Err(err) => {
                        self.status_msg =
                            format!("Erro ao salvar cópia '{}': {err}", path.display());
                    }
                }
            }
            Message::ClearRecentFiles => {
                self.recent_files.clear();
                self.selected_recent_project = None;
                self.status_msg = "Lista de últimos arquivos limpa.".to_string();
            }
            Message::PrintDocument | Message::OpenPrintModal | Message::OpenPrintPreview => {
                self.sync_active_page();
                self.show_print_modal = true;
                self.print_page_index = self.active_page_index;
                self.open_menu = None;
                self.open_submenu = None;
                self.status_msg =
                    "Apresentação Preliminar: verifique o layout vetorial antes de imprimir."
                        .to_string();
            }
            Message::ExportDrawnRegionImage(fmt) => {
                self.sync_active_page();
                if self.doc.items.is_empty() {
                    self.status_msg =
                        "Desenho vazio: adicione elementos antes de exportar a região.".to_string();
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
                            self.status_msg = format!("Erro ao preparar PDF de impressão: {err}");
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
                            "OS não suportado",
                        ));

                        match launch_res {
                            Ok(_) => {
                                self.status_msg = format!(
                                    "PDF de impressão gerado em '{}' e enviado ao visualizador do sistema.",
                                    tmp_pdf.display()
                                );
                            }
                            Err(_) => {
                                self.status_msg = format!(
                                    "PDF de impressão gerado em '{}' ({} bytes).",
                                    tmp_pdf.display(),
                                    pdf_bytes.len()
                                );
                            }
                        }
                    }
                    Err(err) => {
                        self.status_msg = format!("Erro ao gerar impressão PDF: {err}");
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
                self.status_msg = format!(
                    "Projeto recente selecionado: {path}. Pressione 'Delete' ou clique 'Apagar' para remover, ou duplo clique para abrir."
                );
            }
            Message::RequestDeleteRecentProject(path_str) => {
                self.project_to_delete = Some(path_str);
                self.show_confirm_delete_modal = true;
                self.status_msg = "Confirmar remoção de projeto recente...".to_string();
            }
            Message::ConfirmDeleteRecentProject => {
                if let Some(path_str) = self.project_to_delete.take() {
                    self.recent_files.retain(|p| p != &path_str);
                    if self.selected_recent_project.as_deref() == Some(&path_str) {
                        self.selected_recent_project = None;
                    }
                    self.status_msg = "Projeto removido da lista recente.".to_string();
                }
                self.show_confirm_delete_modal = false;
            }
            Message::CancelDeleteRecentProject => {
                self.project_to_delete = None;
                self.show_confirm_delete_modal = false;
                self.status_msg = "Exclusão de projeto recente cancelada.".to_string();
            }
            Message::DeleteRecentProject(path_str) => {
                self.recent_files.retain(|p| p != &path_str);
                if self.selected_recent_project.as_deref() == Some(&path_str) {
                    self.selected_recent_project = None;
                }
                self.status_msg = "Projeto removido da lista recente.".to_string();
            }
            Message::ExportDialog => {
                return self.update(Message::OpenExportModal);
            }
            _ => {}
        }
        iced::Task::none()
    }
}
