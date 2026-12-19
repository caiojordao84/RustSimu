//! Lista de peças: edição dos dados do utilizador e exportação em CSV.

use super::{CadeSimuApp, Message};
use crate::parts::build_rows_in;

impl CadeSimuApp {
    /// Linhas da lista com o estado atual de todas as folhas.
    pub fn parts_rows(&self) -> Vec<crate::parts::Row> {
        if self.active_page_index < self.pages.len() {
            let mut pages = self.pages.clone();
            pages[self.active_page_index].doc = self.doc.clone();
            build_rows_in(self.language, &pages, &self.parts)
        } else {
            build_rows_in(self.language, &self.pages, &self.parts)
        }
    }

    /// Páginas da lista para juntar ao PDF do projeto; nenhuma se a lista estiver vazia.
    pub fn parts_list_pdf_pages(&self) -> Vec<String> {
        let rows = self.parts_rows();
        if !self.print_include_parts || rows.iter().all(|r| r.data.excluded) {
            return Vec::new();
        }
        let title = self
            .pages
            .first()
            .map(|p| p.doc.title_block.title.trim().to_string())
            .filter(|t| !t.is_empty())
            .unwrap_or_else(|| self.parts_file_stem());
        crate::export::parts_list_svgs_in(self.language, &rows, &self.parts.currency, &title)
    }

    /// Nome sugerido para os ficheiros da lista, a partir do projeto.
    fn parts_file_stem(&self) -> String {
        self.current_file
            .as_deref()
            .and_then(|p| p.file_stem())
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| self.language.tr("Projeto").to_string())
    }

    pub(super) fn update_parts(&mut self, message: Message) -> iced::Task<Message> {
        match message {
            Message::ShowPartsList => {
                self.sync_active_page();
                self.show_parts_list = true;
                self.deselect_all();
                self.page_context_menu = None;
                self.status_msg = self
                    .language
                    .tr("Informe modelo, marca e preço. O total é calculado automaticamente.")
                    .to_string();
            }
            Message::PartsEdit(key, field, value) => {
                self.parts.entry_mut(&key).set(field, value);
                self.parts.prune();
                self.is_modified = true;
            }
            Message::PartsToggleExcluded(key, excluded) => {
                self.parts.entry_mut(&key).excluded = excluded;
                self.parts.prune();
                self.is_modified = true;
            }
            Message::PartsEditManual(index, field, value) => {
                if let Some(line) = self.parts.manual.get_mut(index) {
                    line.set(field, value);
                    self.is_modified = true;
                }
            }
            Message::PartsAddManual => {
                self.parts.manual.push(crate::parts::ManualLine {
                    quantity: "1".into(),
                    ..Default::default()
                });
                self.is_modified = true;
            }
            Message::PartsRemoveManual(index) => {
                if index < self.parts.manual.len() {
                    self.parts.manual.remove(index);
                    self.is_modified = true;
                }
            }
            Message::PartsCurrency(currency) => {
                self.parts.currency = currency;
                self.is_modified = true;
            }
            Message::ExportPartsCsv => {
                let dir = self.last_dir.clone();
                let name = self
                    .language
                    .format("{} - lista de peças.csv", &[&self.parts_file_stem()]);
                let lang = self.language;
                return iced::Task::perform(
                    async move {
                        rfd::AsyncFileDialog::new()
                            .set_title(lang.tr("Exportar lista de peças"))
                            .set_directory(&dir)
                            .set_file_name(&name)
                            .add_filter(lang.tr("CSV (planilha)"), &["csv"])
                            .save_file()
                            .await
                            .map(|h| h.path().to_path_buf())
                    },
                    Message::PartsCsvChosen,
                );
            }
            Message::PartsCsvChosen(path) => {
                let Some(mut path) = path else {
                    self.status_msg = self
                        .language
                        .tr("Exportação da lista cancelada.")
                        .to_string();
                    return iced::Task::none();
                };
                if path.extension().is_none() {
                    path.set_extension("csv");
                }
                self.status_msg = match self.write_parts_csv(&path) {
                    Ok(()) => self
                        .language
                        .format("Lista de peças exportada para '{}'.", &[&path.display()]),
                    Err(err) => self.language.format(
                        "Erro ao exportar a lista: {}",
                        &[&err.text_in(self.language)],
                    ),
                };
            }
            _ => {}
        }
        iced::Task::none()
    }

    pub fn write_parts_csv(&self, path: &std::path::Path) -> Result<(), crate::failure::Failure> {
        let csv = crate::parts::to_csv_in(self.language, &self.parts_rows(), &self.parts.currency);
        crate::io::atomic_write(path, csv)
    }
}
