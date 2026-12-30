//! Exportar e entregar um ficheiro, no computador ou no aparelho.

use std::path::PathBuf;

use slint::ComponentHandle;

use super::print::print_ready;
use super::{choice, open_form, toggle, Form};
use crate::app::state::State;
use crate::{AppWindow, FormField};
use rustsimu_core::export::{ExportFormat, ExportJob, ExportOptions, ExportScope};
use rustsimu_core::project::parts;

/// Onde se escreve um ficheiro antes de o entregar: na pasta privada da aplicação, ou
/// na dos projetos quando não há outra.
pub(crate) fn export_dir(s: &State) -> PathBuf {
    match &s.folders.private {
        Some(dir) => dir.join("exportar"),
        None => s.folders.projects.clone(),
    }
}

/// Entrega um ficheiro ao utilizador: no Android escolhe onde; no computador fica na
/// pasta dos projetos.
pub(crate) fn hand_over(
    ui: &AppWindow,
    s: &State,
    name: &str,
    write: impl FnOnce(&std::path::Path) -> Result<(), String>,
) {
    let dir = export_dir(s);
    let path = dir.join(name);
    let made = rustsimu_core::base::disk::create_dir_all(&dir)
        .map_err(|e| e.to_string())
        .and_then(|()| write(&path));
    delivered(ui, s, path, made);
}

/// Mostra ou entrega o ficheiro escrito em `path`.
pub(crate) fn delivered(ui: &AppWindow, s: &State, path: PathBuf, made: Result<(), String>) {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    match made {
        Err(e) => ui
            .app()
            .set_status(s.lang.format("Não salvou: {}", &[&e]).into()),
        Ok(()) if s.folders.device => {
            s.open_after.replace(None);
            ui.app()
                .invoke_export_file(path.to_string_lossy().as_ref().into(), name.as_str().into());
        }
        #[cfg(not(target_os = "android"))]
        Ok(()) if s.folders.private.is_some() => {
            // Já não está a exportar, mesmo que se cancele a escolha do sítio.
            ui.app().set_status(String::new().into());
            crate::app::desktop::hand_over(ui, s.lang, path, None)
        }
        Ok(()) => {
            let status = s.lang.format("Salvo em {}", &[&path.display()]);
            ui.app().set_status(status.into())
        }
    }
}

/// O que se escolheu na janela Exportar; fica para a próxima vez.
#[derive(Debug, Clone, Copy)]
pub struct ExportChoice {
    pub format: ExportFormat,
    pub scope: ExportScope,
    pub cajetin: bool,
    pub terminals: bool,
    pub monochrome: bool,
}

impl Default for ExportChoice {
    fn default() -> Self {
        Self {
            format: ExportFormat::Pdf,
            scope: ExportScope::Page,
            cajetin: true,
            terminals: false,
            monochrome: false,
        }
    }
}

pub(super) fn scopes(s: &State, format: ExportFormat) -> Vec<ExportScope> {
    ExportScope::valid_scopes(format, s.editor.pages.len() > 1)
}

/// Os campos da janela: formato, conteúdo, folha (havendo várias) e as três caixas.
pub fn ask_export(ui: &AppWindow, s: &mut State) {
    let c = s.export;
    let lang = s.lang;
    let formats = ExportFormat::ALL.map(|f| lang.tr(&f.to_string()).to_string());
    let format = ExportFormat::ALL.iter().position(|f| *f == c.format);
    let mut fields = vec![
        choice(
            s,
            "Formato de exportação",
            formats.to_vec(),
            format.unwrap_or(0),
        ),
        scope_field(s, c.format, c.scope),
    ];
    if s.editor.pages.len() > 1 {
        let names = s.editor.pages.iter().map(|p| p.name.clone()).collect();
        fields.push(choice(
            s,
            "Selecione a folha a exportar",
            names,
            s.editor.active,
        ));
    }
    fields.extend([
        toggle(
            s,
            "Incluir moldura e carimbo (margens, réguas e dados)",
            c.cajetin,
        ),
        toggle(
            s,
            "Mostrar bornes de conexão (pontos vermelhos)",
            c.terminals,
        ),
        toggle(s, "Monocromático (alto contraste)", c.monochrome),
    ]);
    open_form(ui, s, Form::Export, "Exportar esquema elétrico", fields);
}

pub(super) fn scope_field(s: &State, format: ExportFormat, scope: ExportScope) -> FormField {
    let valid = scopes(s, format);
    let labels = valid
        .iter()
        .map(|v| s.lang.tr(v.label()).to_string())
        .collect();
    let at = valid.iter().position(|v| *v == scope).unwrap_or(0);
    choice(s, "Conteúdo", labels, at)
}

/// Lê a janela Exportar: as escolhas e a folha.
pub(super) fn export_choice(s: &State, fields: &[FormField]) -> (ExportChoice, usize) {
    let format = ExportFormat::ALL[(fields[0].choice.max(0) as usize).min(6)];
    let valid = scopes(s, format);
    let scope = valid[(fields[1].choice.max(0) as usize).min(valid.len() - 1)];
    let n = fields.len();
    let page = if n == 6 {
        fields[2].choice.max(0) as usize
    } else {
        s.editor.active
    };
    let on = |i: usize| fields[i].choice == 1;
    let choice = ExportChoice {
        format,
        scope,
        cajetin: on(n - 3),
        terminals: on(n - 2),
        monochrome: on(n - 1),
    };
    (choice, page)
}

pub fn export_dialog(ui: &AppWindow, s: &mut State) {
    if s.editor.pages.is_empty() {
        return;
    }
    ask_export(ui, s);
}

/// Exporta a área desenhada da folha à vista, sem perguntar (`format` 0 PNG, 2 BMP).
pub fn export_region(ui: &AppWindow, s: &mut State, format: i32) {
    let format = if format == 2 {
        ExportFormat::Bmp
    } else {
        ExportFormat::Png
    };
    let choice = ExportChoice {
        format,
        scope: ExportScope::DrawnRegion,
        cajetin: false,
        ..s.export
    };
    export(ui, s, choice, s.editor.active);
}

/// Uma exportação com tudo o que precisa, para ser feita noutra thread.
pub(super) struct Job {
    pub(super) pages: Vec<rustsimu_core::model::ProjectPage>,
    pub(super) page: usize,
    pub(super) format: ExportFormat,
    pub(super) scope: ExportScope,
    pub(super) options: ExportOptions,
    pub(super) selection: Vec<i32>,
    pub(super) parts_pages: Vec<String>,
}

impl Job {
    fn job(&self) -> ExportJob<'_> {
        ExportJob {
            pages: &self.pages,
            page: self.page,
            format: self.format,
            scope: self.scope,
            options: self.options,
            selection: &self.selection,
            parts_pages: &self.parts_pages,
        }
    }

    pub(super) fn spawn(self, ui: &AppWindow, s: &State, print: bool) {
        let name = self.job().file_name(s.lang, stem(&s.name));
        spawn_export(ui, s, name, print, move || self.job().render());
    }
}

/// Faz e escreve o ficheiro noutra thread (um PDF de várias folhas demora) e depois
/// entrega-o: para guardar, ou para imprimir com `print`.
pub(crate) fn spawn_export(
    ui: &AppWindow,
    s: &State,
    name: String,
    print: bool,
    make: impl FnOnce() -> Result<Vec<u8>, rustsimu_core::text::failure::Failure> + Send + 'static,
) {
    let lang = s.lang;
    let path = export_dir(s).join(&name);
    ui.app()
        .set_status(lang.format("Exportando {}...", &[&name]).into());
    let weak = ui.as_weak();
    crate::app::background(move || {
        let made = path
            .parent()
            .map_or(Ok(()), rustsimu_core::base::disk::create_dir_all)
            .map_err(|e| e.to_string())
            .and_then(|()| make().map_err(|e| e.text_in(lang)))
            .and_then(|bytes| {
                rustsimu_core::base::paths::atomic_write(&path, bytes).map_err(|e| e.text_in(lang))
            });
        let error = made.err().unwrap_or_default();
        let path = path.to_string_lossy().into_owned();
        let _ = weak.upgrade_in_event_loop(move |ui| {
            ui.app()
                .invoke_export_done(path.into(), error.into(), print);
        });
    });
}

/// Escreve a exportação noutra thread e depois entrega-a.
pub(super) fn export(ui: &AppWindow, s: &mut State, c: ExportChoice, page: usize) {
    let lang = s.lang;
    let selection: Vec<i32> = {
        let mut ids: Vec<i32> = s.editor.chosen.iter().copied().collect();
        ids.sort_unstable();
        ids
    };
    if c.scope == ExportScope::Selection && selection.is_empty() {
        let text = lang.tr("Selecione um elemento antes de exportar a seleção.");
        ui.app().set_status(text.into());
        return;
    }
    let pages = s.editor.pages.clone();
    let parts_pages = if c.scope == ExportScope::Project && c.format == ExportFormat::Pdf {
        parts_pdf_pages(s)
    } else {
        Vec::new()
    };
    let options = ExportOptions {
        language: lang,
        include_cajetin: c.cajetin,
        show_terminals: c.terminals,
        monochrome: c.monochrome,
        ..Default::default()
    };
    Job {
        pages,
        page,
        format: c.format,
        scope: c.scope,
        options,
        selection,
        parts_pages,
    }
    .spawn(ui, s, false);
}

/// Páginas da lista de peças no fim do PDF do projeto, se há linhas na lista.
pub(super) fn parts_pdf_pages(s: &State) -> Vec<String> {
    let rows = parts::build_rows_in(s.lang, &s.editor.pages, &s.editor.parts);
    if rows.iter().all(|r| r.data.excluded) {
        return Vec::new();
    }
    let title = s
        .editor
        .pages
        .first()
        .map(|p| p.doc.title_block.title.trim().to_string())
        .filter(|t| !t.is_empty())
        .unwrap_or_else(|| stem(&s.name).to_string());
    let photos = crate::windows::articles::photos(s, &rows);
    let currency = &s.editor.parts.currency;
    rustsimu_core::export::parts_list_svgs_with(s.lang, &rows, currency, &title, &photos)
}

/// A thread acabou de escrever a exportação.
pub fn export_done(ui: &AppWindow, s: &mut State, path: &str, error: &str, print: bool) {
    if !error.is_empty() {
        let text = s.lang.format("Erro ao exportar arquivo: {}", &[&error]);
        ui.app().set_status(text.into());
    } else if print {
        print_ready(ui, s, PathBuf::from(path));
    } else {
        delivered(ui, s, PathBuf::from(path), Ok(()));
    }
}

/// Salva o projeto onde o utilizador escolher, no formato base.
pub fn save_outside(ui: &AppWindow, s: &mut State) {
    let name = format!("{}.toml", stem(&s.name));
    hand_over(ui, s, &name, |path| {
        s.write(path).map_err(|e| e.text_in(s.lang))
    });
}

pub(crate) fn stem(name: &str) -> &str {
    ["json", "toml", "qet", "cad", "ct"]
        .iter()
        .find_map(|ext| {
            let cut = name.len().checked_sub(ext.len() + 1)?;
            let end = name.get(cut..)?;
            (end[..1] == *"." && end[1..].eq_ignore_ascii_case(ext)).then(|| &name[..cut])
        })
        .unwrap_or(name)
}
