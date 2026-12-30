//! A biblioteca, a lista de peças e os formulários: o que mostram e o que mudam.

mod export;
mod images;
mod library;
mod numbers;
mod pages;
mod parts;
mod print;
mod settings;

use std::path::PathBuf;

use export::{export, export_choice, scope_field, scopes};
use numbers::{accept_numbers, remove_numbers};
use pages::{page_fields, read_page_fields};
use parts::{line_fields, list_changed, LINE_FIELDS};
use print::{print, print_choice, print_preview};
use settings::{accept_project, accept_view};
use slint::{Model, ModelRc, VecModel};

use crate::app::files::save_to;
use crate::app::link::{on, Link};
use crate::app::projects;
use crate::app::state::State;
use crate::sheet::edit::edited;
use crate::sheet::pages::pages_edited;
use crate::sheet::panel;
use crate::{AppWindow, FormField};
use rustsimu_core::editing::circuits::Circuit;
use rustsimu_core::editing::properties::{apply, Change};
use rustsimu_core::export::ExportFormat;
use rustsimu_core::sheet::sheet_tree::{self, Group, Heading};

pub(crate) use export::{delivered, export_dir, hand_over, spawn_export, stem};
pub use export::{export_dialog, export_done, export_region, save_outside, ExportChoice};
pub use images::{insert_image, insert_parts_table, sheet_image, wants_sheet_image};
pub(crate) use library::hold;
pub use library::{
    drag_part, drop_part, held_circuit, hide_landing, leave_landing, pick_chip, pick_row,
    pick_used, refresh_chips, refresh_library, refresh_used, repeat_part, show_landing,
};
pub use numbers::{numbers_dialog, NumberChoice};
pub use pages::{
    ask_group, ask_heading, ask_page_name, ask_page_number, ask_page_properties, PageField,
};
pub use parts::{
    add_article_line, add_line, ask_currency, ask_line, export_csv, export_excel, refresh_list,
    remove_line, toggle_line,
};
pub(crate) use print::image_of;
pub use print::{print_dialog, PrintChoice};
pub use settings::{ask_project, ask_view};

/// O formulário aberto e o que ele altera.
pub enum Form {
    /// Nome do ficheiro onde salvar.
    Name,
    /// Apagar um projeto guardado dentro da aplicação: só pergunta.
    Delete(PathBuf),
    /// Texto acabado de pôr na folha.
    Text(i32),
    /// Linha da lista gerada do esquema, pela chave.
    Line(String),
    Manual(usize),
    Currency,
    PageName(usize),
    PageNumber(usize),
    /// Local e função: da folha e, se se quiser, das que se lhe seguem no grupo.
    Group(usize),
    /// Nome de um título da árvore.
    Heading(Heading),
    /// As propriedades da folha: que campo é cada linha.
    PageProperties(Vec<PageField>),
    Export,
    Print,
    Project,
    /// Numerar os fios.
    Numbers,
    /// Guardar a seleção como bloco pronto. O nome é o que já está ocupado, à espera de se dizer
    /// se é para o substituir.
    Circuit(Box<Circuit>, Option<String>),
    /// Configurações... (língua, tema, gravação automática e o menu Exibir).
    View,
}

fn model<T: Clone + 'static>(rows: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(rows))
}

/// O botão à esquerda do formulário.
pub fn form_extra(ui: &AppWindow, s: &mut State) {
    match s.form {
        Some(Form::Line(_)) => {
            if let Some(Form::Line(key)) = s.form.take() {
                ui.app().set_form_open(false);
                crate::windows::articles::choose_for_line(ui, s, key);
            }
        }
        Some(Form::Manual(_)) => remove_line(ui, s),
        Some(Form::PageProperties(_)) => {
            // O que já se escreveu fica na folha, para os modelos o mostrarem.
            accept(ui, s);
            crate::windows::title_blocks::show(ui, s);
        }
        Some(Form::Print) => {
            s.form = None;
            let fields: Vec<FormField> = ui.app().get_form_fields().iter().collect();
            ui.app().set_form_open(false);
            let (choice, page) = print_choice(s, &fields);
            s.print = choice;
            print(ui, s, choice, page, false);
        }
        Some(Form::Numbers) => {
            s.form = None;
            let fields: Vec<FormField> = ui.app().get_form_fields().iter().collect();
            ui.app().set_form_open(false);
            remove_numbers(ui, s, &fields);
        }
        _ => {}
    }
}

/// Mudou o formato: só ficam os conteúdos que ele aceita.
pub fn form_choice_changed(ui: &AppWindow, s: &mut State, index: i32) {
    if matches!(s.form, Some(Form::Print)) {
        let fields: Vec<FormField> = ui.app().get_form_fields().iter().collect();
        let (choice, page) = print_choice(s, &fields);
        print_preview(ui, s, choice, page);
        return;
    }
    if let Some(Form::PageProperties(keys)) = &s.form {
        // Outro formato ou outro modelo pedem outros campos.
        let fields: Vec<FormField> = ui.app().get_form_fields().iter().collect();
        let (props, group) = read_page_fields(s, keys, &fields);
        let (keys, fields) = page_fields(s, &props, &group).into_iter().unzip();
        s.form = Some(Form::PageProperties(keys));
        ui.app().set_form_fields(model(fields));
        return;
    }
    if !matches!(s.form, Some(Form::Export)) || index != 0 {
        return;
    }
    let model = ui.app().get_form_fields();
    let all: Vec<FormField> = model.iter().collect();
    let format = ExportFormat::ALL[(all[0].choice.max(0) as usize).min(6)];
    let old = scopes(s, s.export.format);
    let was = old
        .get(all[1].choice.max(0) as usize)
        .copied()
        .unwrap_or(s.export.scope);
    model.set_row_data(1, scope_field(s, format, was));
}

pub(crate) fn open_form(
    ui: &AppWindow,
    s: &mut State,
    form: Form,
    title: &str,
    fields: Vec<FormField>,
) {
    let (extra, accept) = match form {
        Form::Manual(_) => ("Remover linha", "Aceitar"),
        Form::Line(_) if !s.running => ("Escolher no catálogo...", "Aceitar"),
        Form::Print => ("Salvar PDF...", "Imprimir"),
        Form::Project => ("", "Aplicar ao projeto"),
        Form::Delete(_) => ("", "Apagar"),
        Form::Numbers => ("Remover", "Numerar"),
        Form::Circuit(_, None) => ("", "Salvar"),
        Form::Circuit(_, Some(_)) => ("", "Substituir"),
        Form::PageProperties(_) => ("Modelos de carimbo...", "Aceitar"),
        _ => ("", "Aceitar"),
    };
    ui.app().set_form_extra(s.lang.tr(extra).into());
    ui.app().set_form_accept_text(s.lang.tr(accept).into());
    if !matches!(form, Form::Print) {
        ui.app().set_form_preview(Default::default());
    }
    ui.app().set_form_title(s.lang.tr(title).into());
    ui.app().set_form_fields(model(fields));
    ui.app().set_form_open(true);
    s.form = Some(form);
}

pub(crate) fn field(s: &State, label: &str, value: &str) -> FormField {
    FormField {
        label: s.lang.tr(label).into(),
        value: value.into(),
        heading: Default::default(),
        placeholder: Default::default(),
        half: false,
        multiline: false,
        choices: ModelRc::default(),
        choice: 0,
        toggle: false,
        focused: false,
        hints: ModelRc::default(),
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

pub fn ask_name(ui: &AppWindow, s: &mut State) {
    let name = stem(&s.name).to_string();
    let fields = vec![field(s, "Nome do projeto", &name)];
    open_form(ui, s, Form::Name, "Salvar projeto", fields);
}

/// Pergunta antes de apagar o projeto `path`.
pub fn ask_delete(ui: &AppWindow, s: &mut State, path: PathBuf) {
    let name = crate::app::files::file_name(&path);
    let title = (s.lang).format("Apagar “{}”? Não se pode desfazer.", &[&name]);
    open_form(ui, s, Form::Delete(path), &title, Vec::new());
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

pub fn accept(ui: &AppWindow, s: &mut State) {
    let Some(form) = s.form.take() else {
        return;
    };
    let all: Vec<FormField> = ui.app().get_form_fields().iter().collect();
    let values: Vec<String> = all.iter().map(|f| f.value.to_string()).collect();
    ui.app().set_form_open(false);
    let lang = s.lang;
    let before = (s.editor.active, s.editor.pages.len());
    match form {
        Form::PageName(index) => {
            if s.editor.rename_page(index, &values[0]) {
                let name = values[0].trim();
                pages_edited(ui, s, before);
                let text = lang.format("Folha {} renomeada para '{}'.", &[&(index + 1), &name]);
                ui.app().set_status(text.into());
            }
        }
        Form::Group(index) => {
            let group = Group::new(&values[0], &values[1]);
            let mut which = sheet_tree::following(&s.editor.pages, index);
            if all.get(2).is_none_or(|f| f.choice == 0) {
                which.truncate(1);
            }
            crate::sheet::tree::regroup(ui, s, &which, &group);
        }
        Form::Heading(heading) => {
            let name = values[0].trim();
            let which = sheet_tree::sheets_of(&s.editor.pages, &heading);
            let done = s.editor.regroup(&which, |group| match heading {
                Heading::Location(_) => Group::new(name, &group.function),
                Heading::Function(_) => Group::new(&group.location, name),
            });
            if done {
                crate::sheet::tree::regrouped(ui, s, String::new());
            }
        }
        Form::PageNumber(index) => {
            let count = s.editor.pages.len();
            match rustsimu_core::sheet::pages::parse_number(&values[0], count) {
                Some(n) => {
                    let group = s.editor.pages.get(index).map(Group::of);
                    if s.editor.move_page(index, n - 1) {
                        let text = lang.format("Folha movida para a posição {}.", &[&n]);
                        let text = crate::sheet::tree::moved_text(s, text, group, n - 1);
                        crate::sheet::tree::regrouped(ui, s, text);
                    }
                }
                None => ui
                    .app()
                    .set_status(lang.tr("Número de página inválido.").into()),
            }
        }
        Form::Project => accept_project(ui, s, &all),
        Form::View => accept_view(ui, s, &all),
        Form::Numbers => accept_numbers(ui, s, &all),
        Form::Print => {
            let (choice, page) = print_choice(s, &all);
            s.print = choice;
            print(ui, s, choice, page, true);
        }
        Form::Export => {
            let (choice, page) = export_choice(s, &all);
            s.export = choice;
            if choice.format == ExportFormat::Cad {
                // O .cad só leva uma folha e as peças do CADe_SIMU.
                let doc = &s.editor.pages[page.min(s.editor.pages.len() - 1)].doc;
                let total = s.editor.pages.len();
                let filled = !s.editor.parts.is_empty();
                let report =
                    rustsimu_core::files::conversion::for_cad_export_in(lang, doc, total, filled);
                if !report.is_clean() {
                    crate::windows::report::show(ui, s, report, None);
                }
            }
            export(ui, s, choice, page);
        }
        Form::PageProperties(keys) => {
            let (props, group) = read_page_fields(s, &keys, &all);
            if s.editor.set_page_properties(&props, &group) {
                pages_edited(ui, s, (usize::MAX, 0));
                let text = lang.tr("Propriedades da folha e do carimbo atualizadas.");
                ui.app().set_status(text.into());
            }
        }
        Form::Circuit(circuit, taken) => {
            crate::windows::circuits::keep(ui, s, circuit, taken, &values);
        }
        Form::Name => save_as(ui, s, &values[0]),
        Form::Delete(path) => crate::app::files::delete_project(ui, s, &path),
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
            for ((_, field), value) in line_fields(&key).iter().zip(values) {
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
            crate::app::files::proceed(ui, s, next);
        }
    }
}

/// Liga a biblioteca, a lista de peças e os formulários.
pub(crate) fn connect(ui: &AppWindow, link: &Link) {
    on!(ui.app(), link, on_screen_changed, |ui, s| {
        if ui.app().get_screen() != 0 {
            panel::close(ui, s);
        }
        refresh_list(ui, s)
    });
    on!(ui.app(), link, on_view_dialog, |ui, s| ask_view(ui, s));
    on!(ui.app(), link, on_pick_chip, |ui, s, index| pick_chip(
        ui,
        s,
        index as usize
    ));
    // Biblioteca, lista e formulários
    on!(ui.app(), link, on_library_pick_domain, |ui, s, domain| {
        s.catalog.domain = domain as u8;
        s.catalog.open = None;
        refresh_library(ui, s)
    });
    on!(ui.app(), link, on_library_search, |ui, s, query| {
        s.catalog.query = query.into();
        refresh_library(ui, s)
    });
    on!(ui.app(), link, on_library_row, |ui, s, i| pick_row(
        ui, s, i as usize
    ));
    on!(ui.app(), link, on_library_used, |ui, s, i| pick_used(
        ui, s, i as usize
    ));
    on!(ui.app(), link, on_part_toggled, |ui, s, i| toggle_line(
        ui, s, i as usize
    ));
    on!(ui.app(), link, on_part_clicked, |ui, s, i| ask_line(
        ui, s, i as usize
    ));
    on!(ui.app(), link, on_edit_currency, |ui, s| ask_currency(
        ui, s
    ));
    on!(ui.app(), link, on_add_line, |ui, s| add_line(ui, s));
    on!(ui.app(), link, on_export_csv, |ui, s| export_csv(ui, s));
    on!(ui.app(), link, on_export_excel, |ui, s| export_excel(ui, s));
    on!(ui.app(), link, on_form_accept, |ui, s| accept(ui, s));
    on!(ui.app(), link, on_form_extra_clicked, |ui, s| form_extra(
        ui, s
    ));
    on!(ui.app(), link, on_print_dialog, |ui, s| print_dialog(ui, s));
    on!(ui.app(), link, on_project_properties, |ui, s| ask_project(
        ui, s
    ));
    on!(ui.app(), link, on_numbers_dialog, |ui, s| numbers_dialog(
        ui, s
    ));
    on!(ui.app(), link, on_repeat_part, |ui, s| repeat_part(ui, s));
    on!(ui.app(), link, on_insert_image, |ui, s| insert_image(ui, s));
    on!(ui.app(), link, on_insert_parts_table, |ui, s| {
        insert_parts_table(ui, s)
    });
    on!(ui.app(), link, on_sheet_image, |ui, s, path| sheet_image(
        ui,
        s,
        PathBuf::from(path.as_str())
    ));
    on!(ui.app(), link, on_library_dragged, |ui, s, index, x, y| {
        drag_part(ui, s, index as usize, x, y)
    });
    on!(ui.app(), link, on_library_drag_left, |ui, s| leave_landing(
        ui, s
    ));
    on!(ui.app(), link, on_library_dropped, |ui, s, index, x, y| {
        drop_part(ui, s, index as usize, x, y)
    });
    on!(ui.app(), link, on_form_choice_changed, |ui, s, i| {
        form_choice_changed(ui, s, i)
    });
    on!(ui.app(), link, on_export_dialog, |ui, s| export_dialog(
        ui, s
    ));
    on!(ui.app(), link, on_export_region, |ui, s, f| export_region(
        ui, s, f
    ));
    on!(
        ui.app(),
        link,
        on_export_done,
        |ui, s, path, error, print| { export_done(ui, s, &path, &error, print) }
    );
}

#[cfg(test)]
mod tests;
