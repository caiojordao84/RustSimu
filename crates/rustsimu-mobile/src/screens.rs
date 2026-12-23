//! A biblioteca, a lista de peças e os formulários: o que mostram e o que mudam.

use std::path::PathBuf;

use rustsimu_core::library::{self, LibraryPart};
use rustsimu_core::model::{FERRAMENTA_TUBO_OLEO, TUBO};
use rustsimu_core::parts::{self, Field, ManualLine};
use rustsimu_core::properties::{apply, Change};
use slint::{Model, ModelRc, VecModel};

use crate::catalog::Row;
use crate::editor::Tool;
use crate::state::{is_tube, State};
use crate::{edited, projects, refresh_edit, save_to};
use crate::{AppWindow, Chip, FormField, LibraryRow, PartLine};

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
}

fn model<T: Clone + 'static>(rows: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(rows))
}

// --- Biblioteca -----------------------------------------------------------------------------

pub fn refresh_library(ui: &AppWindow, s: &mut State) {
    let rows = s.catalog.rows(s.lang);
    let dark = s.look.dark;
    let shown = rows.iter().map(|row| match row {
        Row::Group { name, count, open } => LibraryRow {
            kind: 0,
            name: name.into(),
            count: *count as i32,
            open: *open,
            ..Default::default()
        },
        Row::Part { name, part } => LibraryRow {
            kind: 1,
            name: name.into(),
            icon: s.catalog.icon(part, dark),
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
}

/// Toque numa linha: abre ou fecha o grupo, ou pega na peça para a pôr na folha.
pub fn pick_row(ui: &AppWindow, s: &mut State, index: usize) {
    match s.library_rows.get(index).cloned() {
        Some(Row::Group { name, open, .. }) => {
            s.catalog.open = (!open).then_some(name);
            refresh_library(ui, s);
        }
        Some(Row::Part { name, part }) => hold_part(ui, s, &name, part),
        _ => {}
    }
}

pub fn pick_used(ui: &AppWindow, s: &mut State, index: usize) {
    if let Some((name, part)) = s.used.get(index).cloned() {
        hold_part(ui, s, &name, part);
    }
}

fn hold_part(ui: &AppWindow, s: &mut State, name: &str, part: LibraryPart) {
    s.editor.set_tool(Tool::Place(part));
    ui.set_screen(0);
    refresh_edit(ui, s);
    ui.set_status(
        s.lang
            .format("Toque na folha para colocar: {}", &[&name])
            .into(),
    );
}

/// Peças mais usadas no projeto, para as repetir sem procurar.
pub fn refresh_used(ui: &AppWindow, s: &mut State) {
    let used = library::used_in_project(s.lang, s.editor.pages.iter().map(|p| &p.doc));
    if used != s.used {
        s.used = used;
        ui.set_used_parts(model(used_chips(s)));
    }
    refresh_chips(ui, s);
}

fn used_chips(s: &State) -> Vec<Chip> {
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
            }
        })
        .collect()
}

/// A linha por baixo das ferramentas: os tipos de fio ou de tubo, ou as peças usadas.
pub fn refresh_chips(ui: &AppWindow, s: &State) {
    let (title, chips) = match s.editor.tool {
        Tool::Wire(tipo) => {
            let kinds = if is_tube(tipo) { &TUBES[..] } else { &WIRES };
            let chips = kinds.iter().map(|(name, kind)| Chip {
                text: s.lang.tr(name).into(),
                on: *kind == tipo,
            });
            ("Tipo", chips.collect())
        }
        _ => ("Usadas", used_chips(s)),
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

pub fn remove_line(ui: &AppWindow, s: &mut State) {
    if let Some(Form::Manual(i)) = s.form.take() {
        ui.set_form_open(false);
        if i < s.editor.parts.manual.len() {
            s.editor.parts.manual.remove(i);
            list_changed(ui, s);
        }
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
    let dir = match &s.folders.private {
        Some(dir) => dir.join("exportar"),
        None => s.folders.projects.clone(),
    };
    let path = dir.join(name);
    let made = std::fs::create_dir_all(&dir)
        .map_err(|e| e.to_string())
        .and_then(|()| write(&path));
    match made {
        Err(e) => ui.set_status(s.lang.format("Não salvou: {}", &[&e]).into()),
        Ok(()) if s.folders.private.is_some() => {
            ui.invoke_export_file(path.to_string_lossy().as_ref().into(), name.into());
        }
        Ok(()) => {
            let status = s.lang.format("Salvo em {}", &[&path.display()]);
            ui.set_status(status.into())
        }
    }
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

fn stem(name: &str) -> &str {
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
    let extra = matches!(form, Form::Manual(_));
    let extra = if extra { "Remover linha" } else { "" };
    ui.set_form_extra(s.lang.tr(extra).into());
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
    }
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
    let values: Vec<String> = ui
        .get_form_fields()
        .iter()
        .map(|f| f.value.into())
        .collect();
    ui.set_form_open(false);
    match form {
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
        s.editor.selected = None;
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
