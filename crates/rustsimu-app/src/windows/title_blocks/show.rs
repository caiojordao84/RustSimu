//! Mostrar o modelo que se está a mudar.

use slint::{ComponentHandle, ModelRc, VecModel};

use super::Open;
use crate::app::models::sync_model;
use crate::app::state::State;
use crate::{AppWindow, BlockEntry, BlockLine, BlockLogo, Blocks};
use rustsimu_core::model::title_block::{Align, Template, VAlign, Width, UNITS};
use rustsimu_core::sheet::title_block::editor::{cell_name, column_name};
use rustsimu_core::sheet::title_block::{
    layout_in, own_fields, room, sample, shown, Layout, FIELDS,
};
use rustsimu_core::text::i18n::AppLanguage;

/// Um texto pode ter várias linhas; na caixa de uma só, a mudança escreve-se assim.
pub(super) const BREAK: char = '¶';

/// Décimos como se escrevem na língua: "30" ou "30,5".
pub(super) fn number(lang: AppLanguage, tenths: i32) -> String {
    let text = format!("{}.{}", tenths / 10, tenths % 10);
    let text = text.strip_suffix(".0").unwrap_or(&text);
    match lang {
        AppLanguage::En => text.to_string(),
        _ => text.replace('.', ","),
    }
}

pub(super) fn as_typed(lang: AppLanguage, text: &str) -> String {
    shown(lang, text).replace('\n', &BREAK.to_string())
}

/// Os campos à escolha: os do programa e os que o modelo ou o projeto já inventaram.
pub(super) fn fields(s: &State, template: &Template) -> Vec<String> {
    let mut all: Vec<String> = FIELDS
        .iter()
        .map(|(_, l)| s.lang.tr(l).to_string())
        .collect();
    let extra = (s.editor.pages.iter()).flat_map(|p| p.doc.title_block.extra.keys().cloned());
    for name in own_fields(template).into_iter().chain(extra) {
        if !all.iter().any(|k| k.to_lowercase() == name.to_lowercase()) {
            all.push(name);
        }
    }
    all
}

/// Uma frase da barra de baixo quando não há nada de novo a dizer.
fn idle(s: &State, template: &Template) -> String {
    let size = format!(
        "{} × {} mm",
        number(
            s.lang,
            (template.width_in(room(s.doc())) / UNITS).round() as i32
        ),
        number(s.lang, template.rows.iter().sum()),
    );
    let tip = s
        .lang
        .tr("Escreva direto na célula. Um campo da folha fica entre chaves.");
    format!("{size} · {tip}")
}

/// Mostra tudo. A caixa em que se está a escrever (`typing`) fica como está.
pub(super) fn refresh(ui: &AppWindow, s: &mut State, typing: Option<BlockEntry>) {
    let lang = s.lang;
    let Some(open) = &s.blocks.open else {
        return;
    };
    let t = open.editor.template().clone();
    let total = t.width_in(room(s.doc()));
    let layout = layout_in(&t, &sample(s.doc(), &t, lang), (0.0, 0.0), total, lang);
    show_selection(ui, s, open, &layout, total);
    show_choices(ui, s, open);
    show_entries(ui, lang, open, typing);
    show_sizes(ui, s, open, total);
    let logo = open.editor.current().logo;
    show_picture(s, &t, &layout, &logo);
}

/// O tamanho da legenda, onde está a seleção e como se chama.
fn show_selection(ui: &AppWindow, s: &State, open: &Open, layout: &Layout, total: f32) {
    let lang = s.lang;
    let t = open.editor.template();
    let at = open.editor.selection();
    let (xs, ys) = (t.column_edges(total), t.row_edges());
    let g = ui.global::<Blocks>();
    g.set_wide(layout.area[2]);
    g.set_tall(layout.area[3]);
    g.set_at_x(xs[at.col]);
    g.set_at_y(ys[at.row]);
    g.set_at_w(xs[at.col + at.cols] - xs[at.col]);
    g.set_at_h(ys[at.row + at.rows] - ys[at.row]);
    let first = cell_name(at.row, at.col);
    let block = t.block_at(at.row, at.col) == (at.row, at.col, at.rows, at.cols);
    g.set_cell(match block {
        true => first.into(),
        false => {
            let last = cell_name(at.row + at.rows - 1, at.col + at.cols - 1);
            format!("{first}:{last}").into()
        }
    });
    let heading = |one: &str, many: &str, from: String, to: String| match from == to {
        true => lang.format(one, &[&from]),
        false => lang.format(many, &[&from, &to]),
    };
    let (from, to) = (column_name(at.col), column_name(at.col + at.cols - 1));
    g.set_column_heading(heading("Coluna {}", "Colunas {}–{}", from, to).into());
    let (from, to) = ((at.row + 1).to_string(), (at.row + at.rows).to_string());
    g.set_row_heading(heading("Linha {}", "Linhas {}–{}", from, to).into());
    g.set_several_columns(at.cols > 1);
}

/// O que se pode fazer e o que está escolhido, na barra e nos formulários.
fn show_choices(ui: &AppWindow, s: &State, open: &Open) {
    let lang = s.lang;
    let e = &open.editor;
    let (t, at, cell) = (e.template(), e.selection(), e.current());
    let g = ui.global::<Blocks>();
    g.set_can_undo(e.can_undo());
    g.set_can_redo(e.can_redo());
    g.set_can_merge(e.can_merge());
    g.set_can_split(e.can_split());
    g.set_can_paste(e.can_paste());
    g.set_can_delete_rows(e.can_delete_rows());
    g.set_can_delete_columns(e.can_delete_columns());
    g.set_bold(cell.bold);
    g.set_align(match cell.align {
        Align::Left => 0,
        Align::Center => 1,
        Align::Right => 2,
    });
    g.set_valign(match cell.valign {
        VAlign::Top => 0,
        VAlign::Center => 1,
        VAlign::Bottom => 2,
    });
    g.set_beside(cell.beside);
    g.set_kind(i32::from(!cell.logo.is_empty() || open.wants_logo));
    g.set_logo(cell.logo.as_str().into());
    let width = t.columns[at.col];
    g.set_unit(match width {
        Width::Mm(_) => 0,
        Width::Share(_) => 1,
        Width::Rest(_) => 2,
    });
    g.set_whole_width(i32::from(t.width > 0));
    g.set_scope(open.scope);
    g.set_modified(e.is_changed() || open.fresh);
    g.set_place(
        match open.known_as.is_empty() {
            true => lang.tr("Modelo novo"),
            false => lang.tr("Meus modelos"),
        }
        .into(),
    );
    let hint = match open.message.is_empty() {
        true => idle(s, t),
        false => open.message.clone(),
    };
    g.set_hint(hint.into());
}

/// Os textos das caixas, menos o da que se está a escrever.
fn show_entries(ui: &AppWindow, lang: AppLanguage, open: &Open, typing: Option<BlockEntry>) {
    let e = &open.editor;
    let (t, at, cell) = (e.template(), e.selection(), e.current());
    let width = t.columns[at.col];
    let g = ui.global::<Blocks>();
    let texts = [
        (BlockEntry::Text, as_typed(lang, &cell.text)),
        (BlockEntry::Label, cell.label.clone()),
        (BlockEntry::Size, number(lang, cell.size)),
        (BlockEntry::Column, number(lang, width.tenths())),
        (BlockEntry::Row, number(lang, t.rows[at.row])),
        (BlockEntry::Width, number(lang, t.width)),
        (BlockEntry::Name, t.name.clone()),
    ];
    for (entry, text) in texts {
        if typing == Some(entry) {
            continue;
        }
        let text = text.into();
        match entry {
            BlockEntry::Text => g.set_text(text),
            BlockEntry::Label => g.set_label(text),
            BlockEntry::Size => g.set_size(text),
            BlockEntry::Column => g.set_column_size(text),
            BlockEntry::Row => g.set_row_size(text),
            BlockEntry::Width => g.set_width_size(text),
            BlockEntry::Name => g.set_name(text),
        }
    }
}

/// As colunas e as linhas com a medida de cada uma, e os campos à escolha.
fn show_sizes(ui: &AppWindow, s: &State, open: &Open, total: f32) {
    let lang = s.lang;
    let t = open.editor.template();
    let at = open.editor.selection();
    let (xs, ys) = (t.column_edges(total), t.row_edges());
    let (cols, rows) = (at.col..at.col + at.cols, at.row..at.row + at.rows);
    let rests = (t.columns.iter()).filter(|w| matches!(w, Width::Rest(_)));
    let single = rests.count() == 1;
    let columns = t.columns.iter().enumerate().map(|(i, w)| BlockLine {
        name: column_name(i).into(),
        size: match w {
            Width::Mm(v) => format!("{} mm", number(lang, *v)),
            Width::Share(v) => format!("{} %", number(lang, *v)),
            Width::Rest(_) if single => lang.tr("resto").to_string(),
            Width::Rest(v) => lang.format("{} % do resto", &[&number(lang, *v)]),
        }
        .into(),
        from: xs[i],
        to: xs[i + 1],
        on: cols.contains(&i),
    });
    let lines = t.rows.iter().enumerate().map(|(i, v)| BlockLine {
        name: (i + 1).to_string().into(),
        size: number(lang, *v).into(),
        from: ys[i],
        to: ys[i + 1],
        on: rows.contains(&i),
    });
    sync_model(&s.blocks.columns, columns.collect());
    sync_model(&s.blocks.lines, lines.collect());
    let names = fields(s, t);
    let names: Vec<slint::SharedString> = names.into_iter().map(Into::into).collect();
    let g = ui.global::<Blocks>();
    if !slint::Model::iter(&g.get_fields()).eq(names.iter().cloned()) {
        g.set_fields(ModelRc::new(VecModel::from(names)));
    }
}

/// O desenho da legenda e as imagens que ela tem.
fn show_picture(s: &mut State, t: &Template, layout: &Layout, chosen: &str) {
    let (rules, texts, plates) = s.blocks.pieces(layout);
    sync_model(&s.blocks.rules, rules);
    sync_model(&s.blocks.texts, texts);
    sync_model(&s.blocks.plates, plates);
    let mut logos = Vec::new();
    for logo in &t.logos {
        if let Some(picture) = logo.picture() {
            logos.push(BlockLogo {
                name: logo.name.as_str().into(),
                picture: s.blocks.image(&picture),
                on: logo.name == chosen,
            });
        }
    }
    sync_model(&s.blocks.logos, logos);
}
