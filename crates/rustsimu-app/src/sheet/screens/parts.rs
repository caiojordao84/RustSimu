//! A lista de peças, com as linhas feitas à mão, a moeda e os ficheiros.

use super::export::{hand_over, stem};
use super::{field, model, open_form, Form};
use crate::app::state::State;
use crate::sheet::edit::refresh_edit;
use crate::{AppWindow, PartLine};
use rustsimu_core::library::articles::Article;
use rustsimu_core::model::parts_list::ManualLine;
use rustsimu_core::project::parts::{self, Field};

pub(super) const LINE_FIELDS: [(&str, Field); 6] = [
    ("Descrição", Field::Description),
    ("Quantidade", Field::Quantity),
    ("Modelo", Field::Model),
    ("Marca", Field::Brand),
    ("Preço unitário", Field::Price),
    ("Unidade", Field::Unit),
];

/// O que se escreve numa linha gerada do esquema: a descrição e a quantidade vêm da folha, e com
/// um artigo do catálogo também o modelo e a marca estão escolhidos.
pub(super) fn line_fields(key: &str) -> &'static [(&'static str, Field)] {
    match rustsimu_core::model::parts_list::is_article_key(key) {
        true => &LINE_FIELDS[4..],
        false => &LINE_FIELDS[2..],
    }
}

/// Refaz a lista, se estiver à vista.
pub fn refresh_list(ui: &AppWindow, s: &mut State) {
    if ui.app().get_screen() != 2 {
        return;
    }
    let list = &s.editor.parts;
    let rows = parts::build_rows_in(s.lang, &s.editor.pages, list);
    let lines = rows.iter().map(|r| PartLine {
        tags: r.tags_label().into(),
        description: r.description.as_str().into(),
        quantity: format!("{} {}", r.data_quantity(), r.data.unit.trim())
            .trim()
            .into(),
        model: r.data.model.as_str().into(),
        brand: r.data.brand.as_str().into(),
        price: r.data.price.as_str().into(),
        included: !r.data.excluded,
        bad_price: r.bad_price(),
    });
    ui.app().set_part_lines(model(lines.collect()));
    ui.app().set_currency(list.currency.as_str().into());
    ui.app()
        .set_missing_prices(parts::missing_prices(&rows) as i32);
    let total = parts::total_cents(&rows);
    ui.app()
        .set_total(parts::format_money_in(s.lang, total, &list.currency).into());
    s.part_rows = rows;
}

pub(super) fn list_changed(ui: &AppWindow, s: &mut State) {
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

/// Junta à lista uma linha com um artigo que não se desenha na folha, e pergunta a quantidade.
pub fn add_article_line(ui: &AppWindow, s: &mut State, article: &Article) {
    s.editor.parts.manual.push(article.manual_line());
    ui.app().set_screen(2);
    list_changed(ui, s);
    ask_line(ui, s, s.part_rows.len() - 1);
}

pub fn remove_line(ui: &AppWindow, s: &mut State) {
    if let Some(Form::Manual(i)) = s.form.take() {
        ui.app().set_form_open(false);
        if i < s.editor.parts.manual.len() {
            s.editor.parts.manual.remove(i);
            list_changed(ui, s);
        }
    }
}

pub fn export_csv(ui: &AppWindow, s: &mut State) {
    let csv = rustsimu_core::export::project_reports::to_csv_in(
        s.lang,
        &s.part_rows,
        &s.editor.parts.currency,
    );
    let name = s.lang.format("{} - lista de peças.csv", &[&stem(&s.name)]);
    hand_over(ui, s, &name, |path| {
        rustsimu_core::base::disk::write(path, csv).map_err(|e| e.to_string())
    });
}

/// A lista de peças em Excel, com o subtotal e o total em fórmulas.
pub fn export_excel(ui: &AppWindow, s: &mut State) {
    use rustsimu_core::export::project_reports as reports;
    let list = reports::parts_list(s.lang, &s.part_rows, &s.editor.parts.currency);
    let made = reports::to_xlsx(s.lang, &[&list]).map_err(|e| e.text_in(s.lang));
    let name = format!("{} - {}.xlsx", stem(&s.name), list.title.to_lowercase());
    hand_over(ui, s, &name, |path| {
        rustsimu_core::base::disk::write(path, made?).map_err(|e| e.to_string())
    });
}

pub fn ask_currency(ui: &AppWindow, s: &mut State) {
    let fields = vec![field(s, "Símbolo", &s.editor.parts.currency)];
    open_form(ui, s, Form::Currency, "Moeda", fields);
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
        row.data.unit.clone(),
    ];
    let all = LINE_FIELDS.iter().zip(&values);
    let fields = all.map(|((label, _), value)| field(s, label, value));
    match row.manual {
        Some(i) => {
            let fields = fields.collect();
            open_form(ui, s, Form::Manual(i), "Linha manual", fields);
        }
        None => {
            let known = LINE_FIELDS.len() - line_fields(&row.key).len();
            let fields = fields.skip(known).collect();
            let title = format!("{} {}", row.tags_label(), row.description);
            open_form(ui, s, Form::Line(row.key), title.trim(), fields);
        }
    }
}
