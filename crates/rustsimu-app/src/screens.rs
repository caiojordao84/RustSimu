//! A biblioteca, a lista de peças e os formulários: o que mostram e o que mudam.

use rustsimu_core::wires::WIRE_THICKNESSES;
use std::path::PathBuf;

use rustsimu_core::editing;
use rustsimu_core::library::{self, LibraryPart};
use rustsimu_core::model::GridDensity;
use rustsimu_core::model::{FERRAMENTA_TUBO_OLEO, TUBO};
use rustsimu_core::pages::SHEET_BACKGROUNDS;
use rustsimu_core::parts::{self, Field, ManualLine};
use rustsimu_core::properties::{apply, Change};
use slint::{ComponentHandle, Model, ModelRc, VecModel};

use crate::catalog::Row;
use crate::editor::Tool;
use crate::state::{is_tube, State};
use crate::{edited, pages_edited, projects, refresh_edit, save_to};
use crate::{AppWindow, Chip, FormField, LibraryRow, PartLine};
use rustsimu_core::export::{ExportFormat, ExportJob, ExportOptions, ExportScope};
use rustsimu_core::pages::PageProperties;

const WIRES: [(&str, i32); 5] = [
    ("Fase", 4000),
    ("Neutro", 4009),
    ("Terra", 4010),
    ("CC+", 4003),
    ("CC−", 4004),
];
const TUBES: [(&str, i32); 2] = [("Ar", TUBO), ("Óleo", FERRAMENTA_TUBO_OLEO)];

const LINE_FIELDS: [(&str, Field); 5] = [
    ("Descrição", Field::Description),
    ("Quantidade", Field::Quantity),
    ("Modelo", Field::Model),
    ("Marca", Field::Brand),
    ("Preço unitário", Field::Price),
];

/// O formulário aberto e o que ele altera.
pub enum Form {
    /// Nome do ficheiro onde salvar.
    Name,
    /// Texto acabado de pôr na folha.
    Text(i32),
    /// Linha da lista gerada do esquema, pela chave.
    Line(String),
    Manual(usize),
    Currency,
    PageName(usize),
    PageNumber(usize),
    PageProperties,
    Export,
    Print,
    Project,
    /// Configurações... (língua, tema, gravação automática e o menu Exibir).
    View,
}

fn model<T: Clone + 'static>(rows: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(rows))
}

// --- Biblioteca -----------------------------------------------------------------------------

pub fn refresh_library(ui: &AppWindow, s: &mut State) {
    let rows = s.catalog.rows(s.lang);
    let dark = s.look.dark;
    let desktop = !s.folders.device;
    let shown = rows.iter().map(|row| match row {
        Row::Group { name, count, open } => LibraryRow {
            kind: 0,
            name: name.into(),
            count: *count as i32,
            open: *open,
            ..Default::default()
        },
        Row::Part { name, part, note } => LibraryRow {
            kind: 1,
            name: name.into(),
            note: note.into(),
            icon: s.catalog.icon(part, dark),
            // No computador, ao passar o rato: a peça a preto num cartão branco.
            preview: if desktop {
                s.catalog.icon(part, false)
            } else {
                Default::default()
            },
            ..Default::default()
        },
        Row::Note(text) => LibraryRow {
            kind: 2,
            name: text.into(),
            ..Default::default()
        },
    });
    ui.set_library_rows(model(shown.collect()));
    ui.set_library_domain(s.catalog.domain.into());
    s.library_rows = rows;
    show_held(ui, s);
}

/// Destaca na lista a peça que se está a pôr na folha.
fn show_held(ui: &AppWindow, s: &State) {
    let held = match &s.editor.tool {
        Tool::Place(held) => s
            .library_rows
            .iter()
            .position(|r| matches!(r, Row::Part { part, .. } if part == held)),
        _ => None,
    };
    ui.set_library_held(held.map_or(-1, |i| i as i32));
}

/// Toque numa linha: abre ou fecha o grupo, ou pega na peça para a pôr na folha.
pub fn pick_row(ui: &AppWindow, s: &mut State, index: usize) {
    match s.library_rows.get(index).cloned() {
        Some(Row::Group { name, open, .. }) => {
            s.catalog.open = (!open).then_some(name);
            refresh_library(ui, s);
        }
        Some(Row::Part { name, part, .. }) => hold_part(ui, s, &name, part),
        _ => {}
    }
}

/// A peça da linha `index` foi arrastada da biblioteca e largada em `(x, y)` da folha.
pub fn drop_part(ui: &AppWindow, s: &mut State, index: usize, x: f32, y: f32) {
    if s.running {
        return;
    }
    let Some(Row::Part { name, part, .. }) = s.library_rows.get(index).cloned() else {
        return;
    };
    hold_part(ui, s, &name, part);
    let (wx, wy) = s.view.to_world(x, y);
    if s.editor.tap(wx, wy, 3.0) == crate::editor::Tapped::Changed {
        // Uma folha a ser desenhada não volta a ajustar-se sozinha.
        s.moved = true;
        crate::edited(ui, s);
    }
}

pub fn pick_used(ui: &AppWindow, s: &mut State, index: usize) {
    if let Some((name, part)) = s.used.get(index).cloned() {
        hold_part(ui, s, &name, part);
    }
}

fn hold_part(ui: &AppWindow, s: &mut State, name: &str, part: LibraryPart) {
    s.last_part = Some((name.to_string(), part.clone()));
    ui.set_has_last_part(true);
    s.editor.set_tool(Tool::Place(part));
    ui.set_screen(0);
    refresh_edit(ui, s);
    ui.set_status(
        s.lang
            .format("Toque na folha para colocar: {}", &[&name])
            .into(),
    );
}

/// Inserir › Repetir a última peça (Enter): volta a pegar na última peça escolhida.
pub fn repeat_part(ui: &AppWindow, s: &mut State) {
    let Some((name, part)) = s.last_part.clone() else {
        return;
    };
    hold_part(ui, s, &name, part);
    let text = s
        .lang
        .format("Última peça: {}. Clique na folha para inserir.", &[&name]);
    ui.set_status(text.into());
}

/// Inserir › Imagem...: abre o seletor de imagens.
pub fn insert_image(ui: &AppWindow, s: &mut State) {
    if s.running {
        return;
    }
    #[cfg(not(target_os = "android"))]
    if !s.folders.device {
        crate::desktop::pick_sheet_image(ui, s.lang);
        return;
    }
    s.picking_sheet_image = true;
    ui.invoke_pick_image();
}

/// Extensões que contam como imagem a pôr na folha.
const IMAGE_TYPES: [&str; 6] = ["png", "jpg", "jpeg", "bmp", "svg", "webp"];

/// O ficheiro que o seletor do Android devolveu é a imagem pedida para a folha?
/// Cancelar o seletor não avisa a aplicação: um projeto que chegue depois abre-se.
pub fn wants_sheet_image(s: &mut State, path: &std::path::Path) -> bool {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default();
    std::mem::take(&mut s.picking_sheet_image)
        && IMAGE_TYPES.contains(&ext.to_ascii_lowercase().as_str())
}

/// Põe a imagem `path` no centro da folha que está à vista. No aparelho, o ficheiro do
/// seletor é uma cópia temporária: guarda-se outra na pasta privada da aplicação.
pub fn sheet_image(ui: &AppWindow, s: &mut State, path: std::path::PathBuf) {
    if s.running {
        return;
    }
    let path = match (&s.folders.private, s.folders.device) {
        (Some(private), true) => {
            let dir = private.join("imagens");
            let kept = dir.join(path.file_name().unwrap_or_default());
            let copied = std::fs::create_dir_all(&dir).and_then(|_| std::fs::copy(&path, &kept));
            if let Err(e) = copied {
                let text = s.lang.format("Não abriu o arquivo: {}", &[&e]);
                ui.set_status(text.into());
                return;
            }
            kept
        }
        _ => path,
    };
    let size = std::fs::read(&path)
        .map(|bytes| editing::image_size(&bytes))
        .unwrap_or((48, 36));
    let (cx, cy) = s
        .view
        .to_world(ui.get_sheet_width() / 2.0, ui.get_sheet_height() / 2.0);
    let at = s
        .editor
        .grid_point(cx - size.0 as f32 / 2.0, cy - size.1 as f32 / 2.0);
    let mut id = 0;
    s.editor.set_tool(Tool::Select);
    s.editor
        .edit(|doc| id = editing::place_image(doc, &path, at, size));
    s.editor.select(Some(id));
    s.moved = true;
    crate::edited(ui, s);
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let text = s.lang.format("Imagem '{}' inserida na folha.", &[&name]);
    ui.set_status(text.into());
}

/// Peças mais usadas no projeto, para as repetir sem procurar.
pub fn refresh_used(ui: &AppWindow, s: &mut State) {
    let used = library::used_in_project(s.lang, s.editor.pages.iter().map(|p| &p.doc));
    s.used = used;
    refresh_chips(ui, s);
}

fn used_chips(s: &mut State) -> Vec<Chip> {
    let (dark, device) = (s.look.dark, s.folders.device);
    s.used
        .iter()
        .map(|(name, part)| {
            // Nomes compridos cortam-se: a pastilha é um atalho, não a descrição.
            let text = if name.chars().count() > 22 {
                let start: String = name.chars().take(21).collect();
                format!("{}…", start.trim_end())
            } else {
                name.clone()
            };
            Chip {
                text: text.into(),
                on: matches!(&s.editor.tool, Tool::Place(p) if p == part),
                name: name.into(),
                // Nos aparelhos mostra-se o nome: não há rato para o ver.
                icon: if device {
                    Default::default()
                } else {
                    s.catalog.icon(part, dark)
                },
            }
        })
        .collect()
}

/// As peças usadas na biblioteca e a linha por baixo das ferramentas: os tipos de fio ou de
/// tubo, ou as peças usadas.
pub fn refresh_chips(ui: &AppWindow, s: &mut State) {
    show_held(ui, s);
    let used = used_chips(s);
    if !ui.get_used_parts().iter().eq(used.iter().cloned()) {
        ui.set_used_parts(model(used.clone()));
    }
    let (title, chips) = match s.editor.tool {
        Tool::Wire(tipo) => {
            let kinds = if is_tube(tipo) { &TUBES[..] } else { &WIRES };
            let chips = kinds.iter().map(|(name, kind)| Chip {
                text: s.lang.tr(name).into(),
                on: *kind == tipo,
                ..Default::default()
            });
            ("Tipo", chips.collect())
        }
        _ => ("Usadas", used),
    };
    ui.set_chips_title(s.lang.tr(title).to_uppercase().into());
    // Só troca o que mudou: um modelo novo voltaria a linha ao princípio.
    if !ui.get_chips().iter().eq(chips.iter().cloned()) {
        ui.set_chips(model(chips));
    }
}

pub fn pick_chip(ui: &AppWindow, s: &mut State, index: usize) {
    let Tool::Wire(tipo) = s.editor.tool else {
        return pick_used(ui, s, index);
    };
    let kinds = if is_tube(tipo) { &TUBES[..] } else { &WIRES };
    if let Some((_, kind)) = kinds.get(index) {
        if is_tube(*kind) {
            s.tube_kind = *kind;
        } else {
            s.wire_kind = *kind;
        }
        s.editor.set_tool(Tool::Wire(*kind));
        refresh_edit(ui, s);
    }
}

// --- Lista de peças -------------------------------------------------------------------------

/// Refaz a lista, se estiver à vista.
pub fn refresh_list(ui: &AppWindow, s: &mut State) {
    if ui.get_screen() != 2 {
        return;
    }
    let list = &s.editor.parts;
    let rows = parts::build_rows_in(s.lang, &s.editor.pages, list);
    let lines = rows.iter().map(|r| PartLine {
        tags: r.tags_label().into(),
        description: r.description.as_str().into(),
        quantity: r.data_quantity().into(),
        model: r.data.model.as_str().into(),
        brand: r.data.brand.as_str().into(),
        price: r.data.price.as_str().into(),
        included: !r.data.excluded,
        bad_price: r.bad_price(),
    });
    ui.set_part_lines(model(lines.collect()));
    ui.set_currency(list.currency.as_str().into());
    ui.set_missing_prices(parts::missing_prices(&rows) as i32);
    let total = parts::total_cents(&rows);
    ui.set_total(parts::format_money_in(s.lang, total, &list.currency).into());
    s.part_rows = rows;
}

fn list_changed(ui: &AppWindow, s: &mut State) {
    s.editor.parts.prune();
    s.editor.modified = true;
    refresh_edit(ui, s);
    refresh_list(ui, s);
}

pub fn toggle_line(ui: &AppWindow, s: &mut State, index: usize) {
    let Some(row) = s.part_rows.get(index) else {
        return;
    };
    let list = &mut s.editor.parts;
    let data = match row.manual {
        Some(i) => list.manual.get_mut(i).map(|line| &mut line.data),
        None => Some(list.entry_mut(&row.key)),
    };
    if let Some(data) = data {
        data.excluded = !data.excluded;
        list_changed(ui, s);
    }
}

pub fn add_line(ui: &AppWindow, s: &mut State) {
    s.editor.parts.manual.push(ManualLine {
        quantity: "1".into(),
        ..Default::default()
    });
    list_changed(ui, s);
    ask_line(ui, s, s.part_rows.len() - 1);
}

/// O botão à esquerda do formulário.
pub fn form_extra(ui: &AppWindow, s: &mut State) {
    match s.form {
        Some(Form::Manual(_)) => remove_line(ui, s),
        Some(Form::Print) => {
            s.form = None;
            let fields: Vec<FormField> = ui.get_form_fields().iter().collect();
            ui.set_form_open(false);
            let (choice, page) = print_choice(s, &fields);
            s.print = choice;
            print(ui, s, choice, page, false);
        }
        _ => {}
    }
}

pub fn remove_line(ui: &AppWindow, s: &mut State) {
    if let Some(Form::Manual(i)) = s.form.take() {
        ui.set_form_open(false);
        if i < s.editor.parts.manual.len() {
            s.editor.parts.manual.remove(i);
            list_changed(ui, s);
        }
    }
}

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
fn hand_over(
    ui: &AppWindow,
    s: &State,
    name: &str,
    write: impl FnOnce(&std::path::Path) -> Result<(), String>,
) {
    let dir = export_dir(s);
    let path = dir.join(name);
    let made = std::fs::create_dir_all(&dir)
        .map_err(|e| e.to_string())
        .and_then(|()| write(&path));
    delivered(ui, s, path, made);
}

/// Mostra ou entrega o ficheiro escrito em `path`.
fn delivered(ui: &AppWindow, s: &State, path: PathBuf, made: Result<(), String>) {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    match made {
        Err(e) => ui.set_status(s.lang.format("Não salvou: {}", &[&e]).into()),
        Ok(()) if s.folders.device => {
            s.open_after.replace(None);
            ui.invoke_export_file(path.to_string_lossy().as_ref().into(), name.as_str().into());
        }
        #[cfg(not(target_os = "android"))]
        Ok(()) if s.folders.private.is_some() => crate::desktop::hand_over(ui, s.lang, path, None),
        Ok(()) => {
            let status = s.lang.format("Salvo em {}", &[&path.display()]);
            ui.set_status(status.into())
        }
    }
}

// --- Exportar ------------------------------------------------------------------------------

/// O que se escolheu na janela Exportar; fica para a próxima vez, como no programa Iced.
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

fn scopes(s: &State, format: ExportFormat) -> Vec<ExportScope> {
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

fn scope_field(s: &State, format: ExportFormat, scope: ExportScope) -> FormField {
    let valid = scopes(s, format);
    let labels = valid
        .iter()
        .map(|v| s.lang.tr(v.label()).to_string())
        .collect();
    let at = valid.iter().position(|v| *v == scope).unwrap_or(0);
    choice(s, "Conteúdo", labels, at)
}

/// Lê a janela Exportar: as escolhas e a folha.
fn export_choice(s: &State, fields: &[FormField]) -> (ExportChoice, usize) {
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

/// Mudou o formato: só ficam os conteúdos que ele aceita.
pub fn form_choice_changed(ui: &AppWindow, s: &mut State, index: i32) {
    if matches!(s.form, Some(Form::Print)) {
        let fields: Vec<FormField> = ui.get_form_fields().iter().collect();
        let (choice, page) = print_choice(s, &fields);
        print_preview(ui, s, choice, page);
        return;
    }
    if !matches!(s.form, Some(Form::Export)) || index != 0 {
        return;
    }
    let model = ui.get_form_fields();
    let all: Vec<FormField> = model.iter().collect();
    let format = ExportFormat::ALL[(all[0].choice.max(0) as usize).min(6)];
    let old = scopes(s, s.export.format);
    let was = old
        .get(all[1].choice.max(0) as usize)
        .copied()
        .unwrap_or(s.export.scope);
    model.set_row_data(1, scope_field(s, format, was));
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
struct Job {
    pages: Vec<rustsimu_core::model::ProjectPage>,
    page: usize,
    format: ExportFormat,
    scope: ExportScope,
    options: ExportOptions,
    selection: Vec<i32>,
    parts_pages: Vec<String>,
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

    /// Escreve o ficheiro noutra thread (um PDF de várias folhas demora) e depois
    /// entrega-o: para guardar, ou para imprimir com `print`.
    fn spawn(self, ui: &AppWindow, s: &State, print: bool) {
        let lang = s.lang;
        let name = self.job().file_name(lang, stem(&s.name));
        let path = export_dir(s).join(&name);
        ui.set_status(lang.format("Exportando {}...", &[&name]).into());
        let weak = ui.as_weak();
        std::thread::spawn(move || {
            let made = path
                .parent()
                .map_or(Ok(()), std::fs::create_dir_all)
                .map_err(|e| e.to_string())
                .and_then(|()| self.job().render().map_err(|e| e.text_in(lang)))
                .and_then(|bytes| {
                    rustsimu_core::io::atomic_write(&path, bytes).map_err(|e| e.text_in(lang))
                });
            let error = made.err().unwrap_or_default();
            let path = path.to_string_lossy().into_owned();
            let _ = weak.upgrade_in_event_loop(move |ui| {
                ui.invoke_export_done(path.into(), error.into(), print);
            });
        });
    }
}

/// Escreve a exportação noutra thread e depois entrega-a.
fn export(ui: &AppWindow, s: &mut State, c: ExportChoice, page: usize) {
    let lang = s.lang;
    let selection: Vec<i32> = {
        let mut ids: Vec<i32> = s.editor.chosen.iter().copied().collect();
        ids.sort_unstable();
        ids
    };
    if c.scope == ExportScope::Selection && selection.is_empty() {
        let text = lang.tr("Selecione um elemento antes de exportar a seleção.");
        ui.set_status(text.into());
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
fn parts_pdf_pages(s: &State) -> Vec<String> {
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
    rustsimu_core::export::parts_list_svgs_in(s.lang, &rows, &s.editor.parts.currency, &title)
}

/// A thread acabou de escrever a exportação.
pub fn export_done(ui: &AppWindow, s: &mut State, path: &str, error: &str, print: bool) {
    if !error.is_empty() {
        let text = s.lang.format("Erro ao exportar arquivo: {}", &[&error]);
        ui.set_status(text.into());
    } else if print {
        print_ready(ui, s, PathBuf::from(path));
    } else {
        delivered(ui, s, PathBuf::from(path), Ok(()));
    }
}

/// O PDF a imprimir está pronto: o Android mostra a impressão; o computador abre-o no
/// visualizador do sistema, que imprime.
fn print_ready(ui: &AppWindow, s: &State, path: PathBuf) {
    if s.folders.device {
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        ui.invoke_print_file(path.to_string_lossy().as_ref().into(), name.into());
        ui.set_status(String::new().into());
        return;
    }
    #[cfg(not(target_os = "android"))]
    {
        let text = match crate::desktop::open_document(&path) {
            Ok(()) => s.lang.format(
                "PDF de impressão gerado em '{}' e enviado ao visualizador do sistema.",
                &[&path.display()],
            ),
            Err(_) => s.lang.format("Salvo em {}", &[&path.display()]),
        };
        ui.set_status(text.into());
    }
}

// --- Propriedades do projeto --------------------------------------------------------------

/// Campos do carimbo comuns a todas as folhas, como no programa Iced.
const PROJECT_TEXTS: [&str; 4] = [
    "Título do projeto",
    "Entidade / Cliente:",
    "Autor / Projetista:",
    "Revisão / Assinatura Técnica:",
];

pub fn ask_project(ui: &AppWindow, s: &mut State) {
    let info = rustsimu_core::pages::ProjectInfo::of(&s.editor.pages, s.editor.active);
    let values = [&info.title, &info.entity, &info.author, &info.revision];
    let mut fields: Vec<FormField> = PROJECT_TEXTS
        .iter()
        .zip(values)
        .map(|(label, value)| field(s, label, value))
        .collect();
    let w = s.editor.wiring;
    fields.extend([
        toggle(
            s,
            "Autoconectar fios ao posicionar sobre terminais",
            w.connect,
        ),
        toggle(
            s,
            "Desconectar fios automaticamente ao mover elementos",
            w.disconnect,
        ),
        toggle(
            s,
            "Habilitar salvamento automático de segurança",
            s.auto_save,
        ),
    ]);
    open_form(ui, s, Form::Project, "Propriedades do projeto", fields);
}

/// Uma linha da janela "Configurações", pela ordem em que aparece.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Setting {
    Language,
    Theme,
    AutoSave,
    Grid,
    Snap,
    Density,
    TextGrid,
    Background,
    Guides,
    Cells,
    Headers,
    Crosshair,
    Texts,
    PinNumbers,
    Cajetin,
    Thickness,
    Library,
    SheetOnly,
}

const SETTINGS: [Setting; 18] = [
    Setting::Language,
    Setting::Theme,
    Setting::AutoSave,
    Setting::Grid,
    Setting::Snap,
    Setting::Density,
    Setting::TextGrid,
    Setting::Background,
    Setting::Guides,
    Setting::Cells,
    Setting::Headers,
    Setting::Crosshair,
    Setting::Texts,
    Setting::PinNumbers,
    Setting::Cajetin,
    Setting::Thickness,
    Setting::Library,
    Setting::SheetOnly,
];

/// Configurações...: língua, tema, gravação automática e o que o menu Exibir do
/// computador tem, numa janela (como a "Configurações gerais" do Iced).
pub fn ask_view(ui: &AppWindow, s: &mut State) {
    use rustsimu_core::i18n::AppLanguage;
    let tr = |key: &str| s.lang.tr(key).to_string();
    let g = s.look.grid;
    let fields = SETTINGS
        .iter()
        .map(|setting| match setting {
            Setting::Language => {
                let names = std::iter::once(tr("Idioma do sistema"))
                    .chain(AppLanguage::ALL.iter().map(|l| l.label().to_string()))
                    .collect();
                let chosen = s
                    .saved_language()
                    .and_then(|l| AppLanguage::ALL.iter().position(|o| *o == l))
                    .map_or(0, |i| i + 1);
                choice(s, "Idioma", names, chosen)
            }
            Setting::Theme => {
                let themes = ["Tema do sistema", "Tema claro", "Tema escuro"].map(tr);
                choice(s, "Tema", themes.into(), ui.get_theme_mode() as usize)
            }
            Setting::AutoSave => toggle(
                s,
                "Habilitar salvamento automático de segurança",
                s.auto_save,
            ),
            Setting::Grid => toggle(s, "Mostrar grade", g.show),
            Setting::Snap => toggle(s, "Ajustar à grade", s.editor.grid_snap),
            Setting::Density => {
                let names = GridDensity::ALL.map(|d| tr(d.short_label())).into();
                let at = GridDensity::ALL.iter().position(|d| *d == g.density);
                choice(s, "Espaçamento da grade", names, at.unwrap_or(1))
            }
            Setting::TextGrid => toggle(s, "Grade de texto", g.text),
            Setting::Background => {
                let names = SHEET_BACKGROUNDS.map(|(_, name)| tr(name)).into();
                let at = crate::view::background_index(s);
                choice(s, "Fundo da folha", names, at)
            }
            Setting::Guides => toggle(s, "Guias de alinhamento", g.guides),
            Setting::Cells => toggle(s, "Limites das células", g.cells),
            Setting::Headers => toggle(s, "Cabeçalhos sempre visíveis", g.headers),
            Setting::Crosshair => toggle(s, "Mira em toda a folha", g.crosshair),
            Setting::Texts => toggle(s, "TAGs e textos", g.texts),
            Setting::PinNumbers => toggle(s, "Números dos bornes", g.pin_numbers),
            Setting::Cajetin => toggle(s, "Carimbo da folha", g.cajetin),
            Setting::Thickness => {
                let names = WIRE_THICKNESSES.map(|(_, name)| tr(name)).into();
                let at = WIRE_THICKNESSES
                    .iter()
                    .position(|(l, _)| *l == s.doc().settings.line_thickness)
                    .unwrap_or(WIRE_THICKNESSES.len() - 1);
                choice(s, "Espessura dos fios", names, at)
            }
            Setting::Library => toggle(s, "Biblioteca", g.library),
            Setting::SheetOnly => toggle(s, "Apenas a folha", ui.get_sheet_only()),
        })
        .collect();
    open_form(ui, s, Form::View, "Configurações gerais", fields);
}

fn accept_view(ui: &AppWindow, s: &mut State, fields: &[FormField]) {
    use crate::view::{apply, Choice};
    let mut language = None;
    for (setting, field) in SETTINGS.iter().zip(fields) {
        let on = field.choice == 1;
        let at = usize::try_from(field.choice).unwrap_or(0);
        let g = &mut s.look.grid;
        match setting {
            Setting::Language => language = Some(at),
            Setting::Theme => {
                let mode = field.choice.clamp(0, 2);
                if mode != ui.get_theme_mode() {
                    ui.set_theme_mode(mode);
                    crate::view::theme_picked(ui, s);
                }
            }
            Setting::AutoSave => s.auto_save = on,
            Setting::Grid => g.show = on,
            Setting::Snap => s.editor.grid_snap = on,
            Setting::Density => g.density = GridDensity::ALL[at.min(2)],
            Setting::TextGrid => g.text = on,
            // O fundo é do projeto e desfaz-se; o resto é uma preferência.
            Setting::Background => {
                if at != crate::view::background_index(s) {
                    let index = at.min(SHEET_BACKGROUNDS.len() - 1);
                    apply(ui, s, Choice::Background(index));
                }
            }
            Setting::Guides => g.guides = on,
            Setting::Cells => g.cells = on,
            Setting::Headers => g.headers = on,
            Setting::Crosshair => g.crosshair = on,
            Setting::Texts => g.texts = on,
            Setting::PinNumbers => g.pin_numbers = on,
            Setting::Cajetin => g.cajetin = on,
            Setting::Thickness => {
                let level = WIRE_THICKNESSES[at.min(WIRE_THICKNESSES.len() - 1)].0;
                if level != s.doc().settings.line_thickness {
                    apply(ui, s, Choice::Thickness(level));
                }
            }
            Setting::Library => g.library = on,
            Setting::SheetOnly => {
                if on != ui.get_sheet_only() {
                    apply(ui, s, Choice::SheetOnly(on));
                }
            }
        }
    }
    s.save_editing();
    crate::view::show(ui, s);
    crate::redraw(ui, s, true);
    // A língua por último: refaz os textos da interface.
    if let Some(at) = language {
        let saved = s
            .saved_language()
            .and_then(|l| {
                rustsimu_core::i18n::AppLanguage::ALL
                    .iter()
                    .position(|o| *o == l)
            })
            .map_or(0, |i| i + 1);
        if at != saved {
            let picked = at
                .checked_sub(1)
                .and_then(|i| rustsimu_core::i18n::AppLanguage::ALL.get(i).copied());
            s.set_language(picked);
            crate::language_changed(ui, s);
        }
    }
}

fn accept_project(ui: &AppWindow, s: &mut State, fields: &[FormField]) {
    let text = |i: usize| fields[i].value.to_string();
    let info = rustsimu_core::pages::ProjectInfo {
        title: text(0),
        entity: text(1),
        author: text(2),
        revision: text(3),
    };
    s.editor.wiring.connect = fields[4].choice == 1;
    s.editor.wiring.disconnect = fields[5].choice == 1;
    s.auto_save = fields[6].choice == 1;
    s.save_editing();
    crate::wiring_shown(ui, s);
    if s.editor.set_project_info(&info) {
        pages_edited(ui, s, (usize::MAX, 0));
    }
    let count = s.editor.pages.len();
    let text = s.lang.format(
        "Propriedades globais aplicadas a todas as {} folhas do projeto.",
        &[&count],
    );
    ui.set_status(text.into());
}

// --- Imprimir ------------------------------------------------------------------------------

/// O que se escolheu na janela Imprimir; fica para a próxima vez.
#[derive(Debug, Clone, Copy)]
pub struct PrintChoice {
    pub whole: bool,
    pub cajetin: bool,
    pub parts: bool,
    pub monochrome: bool,
}

impl Default for PrintChoice {
    fn default() -> Self {
        Self {
            whole: false,
            cajetin: true,
            parts: true,
            monochrome: false,
        }
    }
}

/// Intervalo e folha (com várias folhas) e as três caixas, com a prévia por cima.
pub fn print_dialog(ui: &AppWindow, s: &mut State) {
    if s.editor.pages.is_empty() {
        return;
    }
    let c = s.print;
    let lang = s.lang;
    let mut fields = Vec::new();
    if s.editor.pages.len() > 1 {
        let ranges = [ExportScope::Page, ExportScope::Project]
            .map(|r| lang.tr(r.label()).to_string())
            .to_vec();
        fields.push(choice(s, "Intervalo de impressão", ranges, c.whole.into()));
        let names = s.editor.pages.iter().enumerate();
        let names = names
            .map(|(i, p)| lang.format("Folha {}: {}", &[&(i + 1), &p.name]))
            .collect();
        fields.push(choice(s, "Folha a imprimir", names, s.editor.active));
    }
    fields.extend([
        toggle(s, "Incluir moldura e carimbo", c.cajetin),
        toggle(
            s,
            "Incluir a lista de peças no fim (projeto completo)",
            c.parts,
        ),
        toggle(s, "Preto e branco (alto contraste)", c.monochrome),
    ]);
    open_form(ui, s, Form::Print, "Visualizar impressão", fields);
    print_preview(ui, s, c, s.editor.active);
}

fn print_choice(s: &State, fields: &[FormField]) -> (PrintChoice, usize) {
    let n = fields.len();
    let many = n == 5;
    let on = |i: usize| fields[i].choice == 1;
    let choice = PrintChoice {
        whole: many && on(0),
        cajetin: on(n - 3),
        parts: on(n - 2),
        monochrome: on(n - 1),
    };
    let page = if many {
        fields[1].choice.max(0) as usize
    } else {
        s.editor.active
    };
    (choice, page.min(s.editor.pages.len() - 1))
}

fn print_options(s: &State, c: PrintChoice) -> ExportOptions {
    ExportOptions {
        language: s.lang,
        include_cajetin: c.cajetin,
        monochrome: c.monochrome,
        ..Default::default()
    }
}

/// A folha escolhida como sai na impressão, pequena.
fn print_preview(ui: &AppWindow, s: &State, c: PrintChoice, page: usize) {
    use rustsimu_core::export::{export_to_svg, render_svg_to_pixmap, sheet_dimensions_cad};
    let doc = &s.editor.pages[page].doc;
    let svg = export_to_svg(doc, None, print_options(s, c));
    let (width, height) = sheet_dimensions_cad(doc);
    let scale = 720.0 / width.max(height).max(1.0);
    let Ok(pixmap) = render_svg_to_pixmap(&svg, scale) else {
        return;
    };
    let buffer = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(
        pixmap.data(),
        pixmap.width(),
        pixmap.height(),
    );
    ui.set_form_preview(slint::Image::from_rgba8_premultiplied(buffer));
}

/// Imprime (ou, sem `print`, guarda o PDF que se imprimiria).
fn print(ui: &AppWindow, s: &mut State, c: PrintChoice, page: usize, print: bool) {
    let pages = s.editor.pages.clone();
    let parts_pages = if c.parts {
        parts_pdf_pages(s)
    } else {
        Vec::new()
    };
    let options = print_options(s, c);
    let job = ExportJob::print(&pages, page, c.whole, options, &parts_pages);
    let (scope, options, with_parts) = (job.scope, job.options, !job.parts_pages.is_empty());
    Job {
        page,
        format: ExportFormat::Pdf,
        scope,
        options,
        selection: Vec::new(),
        parts_pages: if with_parts { parts_pages } else { Vec::new() },
        pages,
    }
    .spawn(ui, s, print);
}

pub fn export_csv(ui: &AppWindow, s: &mut State) {
    let csv = parts::to_csv_in(s.lang, &s.part_rows, &s.editor.parts.currency);
    let name = s.lang.format("{} - lista de peças.csv", &[&stem(&s.name)]);
    hand_over(ui, s, &name, |path| {
        std::fs::write(path, csv).map_err(|e| e.to_string())
    });
}

/// Salva o projeto onde o utilizador escolher, no formato base.
pub fn save_outside(ui: &AppWindow, s: &mut State) {
    let name = format!("{}.toml", stem(&s.name));
    hand_over(ui, s, &name, |path| {
        s.write(path).map_err(|e| e.text_in(s.lang))
    });
}

// --- Formulários ----------------------------------------------------------------------------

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

fn open_form(ui: &AppWindow, s: &mut State, form: Form, title: &str, fields: Vec<FormField>) {
    let (extra, accept) = match form {
        Form::Manual(_) => ("Remover linha", "Aceitar"),
        Form::Print => ("Salvar PDF...", "Imprimir"),
        Form::Project => ("", "Aplicar ao projeto"),
        _ => ("", "Aceitar"),
    };
    ui.set_form_extra(s.lang.tr(extra).into());
    ui.set_form_accept_text(s.lang.tr(accept).into());
    if !matches!(form, Form::Print) {
        ui.set_form_preview(Default::default());
    }
    ui.set_form_title(s.lang.tr(title).into());
    ui.set_form_fields(model(fields));
    ui.set_form_open(true);
    s.form = Some(form);
}

fn field(s: &State, label: &str, value: &str) -> FormField {
    FormField {
        label: s.lang.tr(label).into(),
        value: value.into(),
        multiline: false,
        choices: ModelRc::default(),
        choice: 0,
        toggle: false,
    }
}

/// Caixa a marcar.
fn toggle(s: &State, label: &str, on: bool) -> FormField {
    FormField {
        toggle: true,
        choice: on.into(),
        ..field(s, label, "")
    }
}

/// Campo em que se escolhe uma das `choices` (já traduzidas).
fn choice(s: &State, label: &str, choices: Vec<String>, chosen: usize) -> FormField {
    FormField {
        choices: model(choices.into_iter().map(Into::into).collect()),
        choice: chosen as i32,
        ..field(s, label, "")
    }
}

// --- Folhas ---------------------------------------------------------------------------------

pub fn ask_page_name(ui: &AppWindow, s: &mut State, index: usize) {
    let name = s.editor.pages[index].name.clone();
    let fields = vec![field(s, "Nome da folha", &name)];
    open_form(ui, s, Form::PageName(index), "Editar nome", fields);
}

pub fn ask_page_number(ui: &AppWindow, s: &mut State, index: usize) {
    let count = s.editor.pages.len();
    if count < 2 {
        return;
    }
    let label = s.lang.format(
        "Informe o novo número (1..={}) para a folha '{}'.",
        &[&count, &s.editor.pages[index].name],
    );
    let mut number = field(s, "Número da folha", &(index + 1).to_string());
    number.label = label.into();
    open_form(
        ui,
        s,
        Form::PageNumber(index),
        "Editar número",
        vec![number],
    );
}

/// Campos de texto da janela de propriedades da folha, pela ordem do programa Iced.
const PAGE_TEXTS: [&str; 5] = [
    "Nome da folha",
    "Título do carimbo",
    "Subtítulo:",
    "Entidade / Empresa:",
    "Autor / Projetista:",
];
const PAGE_MORE: [&str; 5] = [
    "Largura da Folha (mm):",
    "Altura da Folha (mm):",
    "Data do desenho",
    "Verificado por:",
    "Arquivo / Ref.:",
];

pub fn ask_page_properties(ui: &AppWindow, s: &mut State) {
    use rustsimu_core::model::{CajetinStyle, PageFormat};
    let p = PageProperties::of(&s.editor.pages[s.editor.active]);
    let texts = [&p.name, &p.title, &p.subtitle, &p.entity, &p.drawn_by];
    let more = [
        &p.width_mm,
        &p.height_mm,
        &p.drawn_date,
        &p.checked_by,
        &p.file_ref,
    ];
    let lang = s.lang;
    let formats = PageFormat::ALL
        .map(|f| lang.tr(f.label()).to_string())
        .to_vec();
    let styles = CajetinStyle::ALL
        .map(|c| lang.tr(c.label()).to_string())
        .to_vec();
    let at = |all: &[PageFormat]| all.iter().position(|f| *f == p.format).unwrap_or(0);
    let style = CajetinStyle::ALL
        .iter()
        .position(|c| *c == p.cajetin)
        .unwrap_or(0);
    let mut fields: Vec<FormField> = PAGE_TEXTS
        .iter()
        .zip(texts)
        .map(|(label, value)| field(s, label, value))
        .collect();
    fields.push(choice(s, "Formato da folha", formats, at(&PageFormat::ALL)));
    fields.push(choice(s, "Carimbo", styles, style));
    fields.extend(
        PAGE_MORE
            .iter()
            .zip(more)
            .map(|(label, value)| field(s, label, value)),
    );
    let title = "Propriedades da folha e do carimbo";
    open_form(ui, s, Form::PageProperties, title, fields);
}

/// Lê a janela de propriedades da folha.
fn page_properties(s: &State, fields: &[FormField]) -> PageProperties {
    use rustsimu_core::model::{CajetinStyle, PageFormat};
    let text = |i: usize| fields[i].value.to_string();
    let mut p = PageProperties::of(&s.editor.pages[s.editor.active]);
    let format = PageFormat::ALL[(fields[5].choice as usize).min(PageFormat::ALL.len() - 1)];
    // Um formato fixo tem as suas medidas; só o personalizado lê as dos campos.
    p.pick_format(format);
    if format == PageFormat::Custom {
        p.width_mm = text(7);
        p.height_mm = text(8);
    }
    p.cajetin = CajetinStyle::ALL[(fields[6].choice as usize).min(CajetinStyle::ALL.len() - 1)];
    [p.name, p.title, p.subtitle, p.entity, p.drawn_by] = [0, 1, 2, 3, 4].map(text);
    [p.drawn_date, p.checked_by, p.file_ref] = [9, 10, 11].map(text);
    p
}

pub fn ask_name(ui: &AppWindow, s: &mut State) {
    let name = stem(&s.name).to_string();
    let fields = vec![field(s, "Nome do projeto", &name)];
    open_form(ui, s, Form::Name, "Salvar projeto", fields);
}

pub fn ask_currency(ui: &AppWindow, s: &mut State) {
    let fields = vec![field(s, "Símbolo", &s.editor.parts.currency)];
    open_form(ui, s, Form::Currency, "Moeda", fields);
}

/// Pede o conteúdo de um texto novo.
pub fn ask_text(ui: &AppWindow, s: &mut State) {
    let Some(item) = s.editor.selected_item() else {
        return;
    };
    let mut text = field(s, "Texto", s.lang.tr(&item.trailing_str));
    text.multiline = true;
    let form = Form::Text(item.id);
    open_form(ui, s, form, "Texto", vec![text]);
}

pub fn ask_line(ui: &AppWindow, s: &mut State, index: usize) {
    let Some(row) = s.part_rows.get(index).cloned() else {
        return;
    };
    let values = [
        row.description.clone(),
        row.data_quantity(),
        row.data.model.clone(),
        row.data.brand.clone(),
        row.data.price.clone(),
    ];
    let all = LINE_FIELDS.iter().zip(&values);
    let fields = all.map(|((label, _), value)| field(s, label, value));
    match row.manual {
        Some(i) => {
            let fields = fields.collect();
            open_form(ui, s, Form::Manual(i), "Linha manual", fields);
        }
        None => {
            // A descrição e a quantidade vêm do esquema.
            let fields = fields.skip(2).collect();
            let title = format!("{} {}", row.tags_label(), row.description);
            open_form(ui, s, Form::Line(row.key), title.trim(), fields);
        }
    }
}

pub fn accept(ui: &AppWindow, s: &mut State) {
    let Some(form) = s.form.take() else {
        return;
    };
    let all: Vec<FormField> = ui.get_form_fields().iter().collect();
    let values: Vec<String> = all.iter().map(|f| f.value.to_string()).collect();
    ui.set_form_open(false);
    let lang = s.lang;
    let before = (s.editor.active, s.editor.pages.len());
    match form {
        Form::PageName(index) => {
            if s.editor.rename_page(index, &values[0]) {
                let name = values[0].trim();
                pages_edited(ui, s, before);
                let text = lang.format("Folha {} renomeada para '{}'.", &[&(index + 1), &name]);
                ui.set_status(text.into());
            }
        }
        Form::PageNumber(index) => {
            let count = s.editor.pages.len();
            match rustsimu_core::pages::parse_number(&values[0], count) {
                Some(n) => {
                    if s.editor.move_page(index, n - 1) {
                        pages_edited(ui, s, before);
                        let text = lang.format("Folha movida para a posição {}.", &[&n]);
                        ui.set_status(text.into());
                    }
                }
                None => ui.set_status(lang.tr("Número de página inválido.").into()),
            }
        }
        Form::Project => accept_project(ui, s, &all),
        Form::View => accept_view(ui, s, &all),
        Form::Print => {
            let (choice, page) = print_choice(s, &all);
            s.print = choice;
            print(ui, s, choice, page, true);
        }
        Form::Export => {
            let (choice, page) = export_choice(s, &all);
            s.export = choice;
            if choice.format == ExportFormat::Cad {
                // Como no Iced: o .cad só leva uma folha e as peças do CADe_SIMU.
                let doc = &s.editor.pages[page.min(s.editor.pages.len() - 1)].doc;
                let total = s.editor.pages.len();
                let filled = !s.editor.parts.is_empty();
                let report = rustsimu_core::conversion::for_cad_export_in(lang, doc, total, filled);
                if !report.is_clean() {
                    crate::report::show(ui, s, report, None);
                }
            }
            export(ui, s, choice, page);
        }
        Form::PageProperties => {
            let props = page_properties(s, &all);
            if s.editor.set_page_properties(&props) {
                pages_edited(ui, s, (usize::MAX, 0));
                let text = lang.tr("Propriedades da folha e do carimbo atualizadas.");
                ui.set_status(text.into());
            }
        }
        Form::Name => save_as(ui, s, &values[0]),
        Form::Currency => {
            s.editor.parts.currency = values[0].trim().to_string();
            list_changed(ui, s);
        }
        Form::Text(id) => {
            set_text(s, id, &values[0]);
            edited(ui, s);
        }
        Form::Line(key) => {
            let data = s.editor.parts.entry_mut(&key);
            for ((_, field), value) in LINE_FIELDS[2..].iter().zip(values) {
                data.set(*field, value.trim().to_string());
            }
            list_changed(ui, s);
        }
        Form::Manual(i) => {
            if let Some(line) = s.editor.parts.manual.get_mut(i) {
                for ((_, field), value) in LINE_FIELDS.iter().zip(values) {
                    line.set(*field, value.trim().to_string());
                }
            }
            list_changed(ui, s);
        }
    }
}

fn set_text(s: &mut State, id: i32, text: &str) {
    s.editor.edit(|doc| {
        if text.trim().is_empty() {
            // Um texto vazio não se vê nem se consegue selecionar.
            doc.items.retain(|i| i.id != id);
        } else if let Some(item) = doc.items.iter_mut().find(|i| i.id == id) {
            apply(item, Change::Text(text.to_string()));
        }
    });
    if s.editor.selected_item().is_none() {
        s.editor.select(None);
    }
}

fn save_as(ui: &AppWindow, s: &mut State, name: &str) {
    let path: PathBuf = projects::new_file(&s.folders.projects, name);
    if save_to(ui, s, &path) {
        // Salvou-se porque se ia abrir outro.
        if let Some(next) = s.pending.take() {
            crate::proceed(ui, s, next);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn o_nome_perde_so_a_extensao_de_projeto() {
        assert_eq!(stem("Prensa.JSON"), "Prensa");
        assert_eq!(stem("motor 1.5 kW"), "motor 1.5 kW");
        assert_eq!(stem("ç.cad"), "ç");
        assert_eq!(stem("é"), "é");
    }
}
