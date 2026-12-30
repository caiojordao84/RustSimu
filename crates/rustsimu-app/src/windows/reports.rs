//! Janela "Relatórios do projeto": escolher os relatórios e se as folhas do esquema vão com
//! eles, ver as páginas e levá-las em PDF, para a impressora, em Excel ou em CSV. Os
//! relatórios e as páginas são do núcleo (`rustsimu_core::export::project_reports`).

use crate::app::link::{on, Link};
use slint::{ComponentHandle, ModelRc, VecModel};

use crate::app::state::State;
use crate::sheet::screens::{hand_over, spawn_export, stem};
use crate::{AppWindow, ReportRow};
use rustsimu_core::export::project_reports::{Kind, Page, Project, Report};
use rustsimu_core::export::{
    export_to_svg, project_reports as reports, render_svg_to_fit, svgs_to_pdf, ExportOptions,
};
use rustsimu_core::model::ProjectPage;
use rustsimu_core::project::parts;

/// A linha das folhas do esquema, depois dos relatórios.
const SHEETS: usize = Kind::ALL.len();

pub struct Reports {
    /// O que vai no conjunto: cada relatório, pela ordem de [`Kind::ALL`], e as folhas. Fica
    /// para a próxima vez que se abre a janela.
    on: [bool; SHEETS + 1],
    tables: Vec<Report>,
    /// As fotografias dos artigos da lista de peças.
    photos: rustsimu_core::library::articles::Photos,
    book: Vec<Page>,
    page: usize,
    /// Espaço para a página na janela, sem contar com a densidade do ecrã.
    room: (f32, f32),
}

impl Default for Reports {
    fn default() -> Self {
        Self {
            on: [true; SHEETS + 1],
            tables: Vec::new(),
            photos: Default::default(),
            book: Vec::new(),
            page: 0,
            room: (0.0, 0.0),
        }
    }
}

impl Reports {
    fn chosen(&self) -> Vec<&Report> {
        let tables = self.tables.iter().zip(self.on);
        tables
            .filter(|(t, on)| *on && !t.is_empty())
            .map(|(t, _)| t)
            .collect()
    }
}

/// A linha da lista a que pertence uma página.
fn row_of(page: &Page) -> usize {
    match page {
        Page::Report(kind, _) => Kind::ALL.iter().position(|k| k == kind).unwrap_or(0),
        Page::Sheet(_) => SHEETS,
    }
}

fn project(s: &State) -> Project<'_> {
    Project {
        lang: s.lang,
        pages: &s.editor.pages,
        parts: &s.editor.parts,
        colors: s.look.colors,
        photos: &s.reports.photos,
        name: stem(&s.name),
    }
}

pub fn open(ui: &AppWindow, s: &mut State) {
    let rows = parts::build_rows_in(s.lang, &s.editor.pages, &s.editor.parts);
    s.reports.photos = crate::windows::articles::photos(s, &rows);
    let project = project(s);
    let tables = Kind::ALL
        .iter()
        .map(|k| reports::build(&project, *k))
        .collect();
    s.reports.tables = tables;
    s.reports.page = 0;
    refresh(ui, s);
    ui.app().set_reports_open(true);
}

/// Os relatórios que têm alguma coisa, com a sua linha na janela.
pub fn available(s: &State) -> Vec<(usize, String)> {
    let project = project(s);
    (Kind::ALL.iter().enumerate())
        .map(|(row, kind)| (row, reports::build(&project, *kind)))
        .filter(|(_, report)| !report.is_empty())
        .map(|(row, report)| (row, report.title))
        .collect()
}

/// Volta a paginar o que está escolhido.
fn refresh(ui: &AppWindow, s: &mut State) {
    let book = reports::layout(&project(s), &s.reports.chosen(), s.reports.on[SHEETS]);
    s.reports.book = book;
    turn(ui, s, s.reports.page);
}

/// Mostra a página `page`.
pub fn turn(ui: &AppWindow, s: &mut State, page: usize) {
    s.reports.page = page.min(s.reports.book.len().saturating_sub(1));
    let r = &s.reports;
    let current = r.book.get(r.page).map(row_of);
    let pages = |row: usize| r.book.iter().filter(|p| row_of(p) == row).count();
    let rows: Vec<ReportRow> = (0..=SHEETS)
        .map(|row| {
            let table = r.tables.get(row);
            let empty = table.is_some_and(|t| t.is_empty());
            let detail = match pages(row) {
                _ if empty => s.lang.tr("Vazio").to_string(),
                0 => String::new(),
                1 => s.lang.tr("1 página").to_string(),
                n => s.lang.format("{} páginas", &[&n]),
            };
            let name = s.lang.tr("Folhas do esquema");
            ReportRow {
                name: table.map_or(name, |t| &t.title).into(),
                detail: detail.into(),
                on: r.on[row],
                empty,
                current: current == Some(row),
            }
        })
        .collect();
    let caption = match (r.book.get(r.page), current) {
        (Some(page), Some(row)) => {
            let name = match page {
                Page::Sheet(i) => s.editor.pages[*i].name.trim().to_string(),
                Page::Report(..) => rows[row].name.to_string(),
            };
            format!("{name} · {} / {}", r.page + 1, r.book.len())
        }
        _ => String::new(),
    };
    ui.app()
        .set_reports_rows(ModelRc::new(VecModel::from(rows)));
    ui.app().set_reports_caption(caption.into());
    ui.app().set_reports_index(r.page as i32);
    ui.app().set_reports_count(r.book.len() as i32);
    ui.app().set_reports_tables(!r.chosen().is_empty());
    draw_page(ui, s);
}

/// O espaço para a página mudou (a janela, ou ampliou-se).
pub fn sized(ui: &AppWindow, s: &mut State, room: (f32, f32)) {
    if s.reports.room != room {
        s.reports.room = room;
        draw_page(ui, s);
    }
}

fn draw_page(ui: &AppWindow, s: &State) {
    let r = &s.reports;
    let density = ui.window().scale_factor();
    let room = (r.room.0 * density, r.room.1 * density);
    let image = (r.book.get(r.page))
        .and_then(|page| preview(page, &s.editor.pages, options(s), room))
        .unwrap_or_default();
    ui.app().set_reports_page(image);
}

/// Junta ou tira um relatório; ao juntá-lo, mostra-o.
pub fn toggle(ui: &AppWindow, s: &mut State, row: usize) {
    let Some(on) = s.reports.on.get_mut(row) else {
        return;
    };
    *on = !*on;
    let added = *on;
    refresh(ui, s);
    if added {
        show(ui, s, row);
    }
}

/// Mostra a primeira página de um relatório, juntando-o se não estava escolhido.
pub fn show(ui: &AppWindow, s: &mut State, row: usize) {
    if s.reports.on.get(row) == Some(&false) {
        return toggle(ui, s, row);
    }
    let first = s.reports.book.iter().position(|p| row_of(p) == row);
    if let Some(page) = first {
        turn(ui, s, page);
    }
}

/// As folhas saem como na última exportação.
fn options(s: &State) -> ExportOptions {
    ExportOptions {
        language: s.lang,
        include_cajetin: s.export.cajetin,
        show_terminals: s.export.terminals,
        monochrome: s.export.monochrome,
        ..Default::default()
    }
}

fn draw(page: &Page, sheets: &[ProjectPage], options: ExportOptions) -> String {
    match page {
        Page::Report(_, svg) => svg.clone(),
        Page::Sheet(i) => export_to_svg(&sheets[*i].doc, None, options),
    }
}

/// A página desenhada para caber em `room` pixels.
fn preview(
    page: &Page,
    sheets: &[ProjectPage],
    options: ExportOptions,
    room: (f32, f32),
) -> Option<slint::Image> {
    if room.0 < 1.0 || room.1 < 1.0 {
        return None;
    }
    let svg = draw(page, sheets, options);
    let pixmap = render_svg_to_fit(&svg, room.0, room.1).ok()?;
    Some(crate::sheet::screens::image_of(&pixmap))
}

fn file_name(s: &State, ext: &str) -> String {
    let stem = stem(&s.name);
    match &s.reports.chosen()[..] {
        [one] if ext != "pdf" => format!("{stem} - {}.{ext}", one.title.to_lowercase()),
        _ => s.lang.format("{} - relatórios.{}", &[&stem, &ext]),
    }
}

/// O conjunto em PDF, para guardar ou para imprimir.
pub fn pdf(ui: &AppWindow, s: &mut State, print: bool) {
    if s.reports.book.is_empty() {
        return;
    }
    ui.app().set_reports_open(false);
    let (book, options) = (std::mem::take(&mut s.reports.book), options(s));
    let sheets = s.editor.pages.clone();
    let name = file_name(s, "pdf");
    spawn_export(ui, s, name, print, move || {
        let svgs: Vec<String> = book.iter().map(|p| draw(p, &sheets, options)).collect();
        svgs_to_pdf(&svgs)
    });
}

/// Um ficheiro de Excel com um relatório por folha.
pub fn excel(ui: &AppWindow, s: &mut State) {
    let made = reports::to_xlsx(s.lang, &s.reports.chosen());
    give(ui, s, "xlsx", made.map_err(|e| e.text_in(s.lang)));
}

/// Um relatório num CSV; vários, num zip com um CSV cada.
pub fn csv(ui: &AppWindow, s: &mut State) {
    let chosen = s.reports.chosen();
    if let [one] = chosen[..] {
        let made = reports::to_csv(s.lang, one).into_bytes();
        return give(ui, s, "csv", Ok(made));
    }
    let files: Vec<(String, Vec<u8>)> = (chosen.iter())
        .map(|r| {
            let name = format!("{}.csv", r.title.to_lowercase());
            (name, reports::to_csv(s.lang, r).into_bytes())
        })
        .collect();
    let made = rustsimu_core::base::archive::zip(&files).map_err(|e| e.to_string());
    give(ui, s, "zip", made);
}

fn give(ui: &AppWindow, s: &State, ext: &str, made: Result<Vec<u8>, String>) {
    if s.reports.chosen().is_empty() {
        return;
    }
    ui.app().set_reports_open(false);
    hand_over(ui, s, &file_name(s, ext), |path| {
        rustsimu_core::base::disk::write(path, made?).map_err(|e| e.to_string())
    });
}

/// Liga a janela.
pub(crate) fn connect(ui: &AppWindow, link: &Link) {
    on!(ui.app(), link, on_reports_dialog, |ui, s| open(ui, s));
    on!(ui.app(), link, on_reports_toggled, |ui, s, row| toggle(
        ui,
        s,
        row as usize
    ));
    on!(ui.app(), link, on_reports_shown, |ui, s, row| show(
        ui,
        s,
        row as usize
    ));
    on!(ui.app(), link, on_reports_turned, |ui, s, page| turn(
        ui,
        s,
        page as usize
    ));
    on!(ui.app(), link, on_reports_sized, |ui, s, w, h| sized(
        ui,
        s,
        (w, h)
    ));
    on!(ui.app(), link, on_reports_excel, |ui, s| excel(ui, s));
    on!(ui.app(), link, on_reports_csv, |ui, s| csv(ui, s));
    on!(ui.app(), link, on_reports_pdf, |ui, s, print| pdf(
        ui, s, print
    ));
}
