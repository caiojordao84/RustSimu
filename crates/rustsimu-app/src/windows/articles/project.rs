//! Os artigos nas peças do projeto.

use slint::ComponentHandle;

use super::list::{current, fill, refresh, row_of};
use super::{close, icon, line_changed, model, say, store};
use crate::app::state::State;
use crate::sheet::edit::edited;
use crate::sheet::{catalog, panel, properties, screens};
use crate::{AppWindow, ArticlePart, Articles};
use rustsimu_core::library;
use rustsimu_core::library::articles::{self, Article, OnSheet};
use rustsimu_core::project::parts::{self, Row};

/// Peças da biblioteca mostradas de cada vez.
const MAX_PARTS: usize = 60;

/// Para que se abriu a janela.
#[derive(Debug, Clone, Default, PartialEq)]
pub(super) enum Purpose {
    #[default]
    Browse,
    /// Escolher o artigo do aparelho deste elemento da folha.
    Device { page: usize, id: i32 },
    /// Escolher o artigo de uma linha da lista de peças.
    Line(String),
}

/// A linha da lista de peças para que se está a escolher o artigo.
pub(super) fn target_row(s: &State) -> Option<Row> {
    let key = match &s.shelf.purpose {
        Purpose::Browse => return None,
        Purpose::Line(key) => key.clone(),
        Purpose::Device { page, id } => {
            let items = &s.editor.pages.get(*page)?.doc.items;
            properties::part_key(&s.editor, items.iter().find(|i| i.id == *id)?)?
        }
    };
    row_of(s, &key)
}

pub fn pick_part(ui: &AppWindow, s: &mut State) {
    let g = ui.global::<Articles>();
    g.set_part_query("".into());
    search_parts(ui, s, "");
    g.set_picking_part(true);
}

/// Sem nada escrito, as peças já usadas no projeto; senão, as de toda a biblioteca.
pub fn search_parts(ui: &AppWindow, s: &mut State, query: &str) {
    let lang = s.lang;
    let query = query.trim().to_lowercase();
    let mut found: Vec<(String, OnSheet)> = vec![
        (lang.tr("Nenhuma").to_string(), OnSheet::Nothing),
        (OnSheet::Cable.name(lang), OnSheet::Cable),
    ];
    if query.is_empty() {
        let docs = s.editor.pages.iter().map(|p| &p.doc);
        let used = library::used_in_project(lang, docs).into_iter();
        found.extend(used.map(|(name, part)| (name, OnSheet::Part(part))));
    } else {
        found.retain(|(name, _)| name.to_lowercase().contains(&query));
        for domain in 0..3 {
            let library = catalog::Catalog::searching(domain, &query);
            found.extend(library.rows(lang).into_iter().filter_map(|r| match r {
                catalog::Row::Part { name, part, .. } => Some((name, OnSheet::Part(part))),
                _ => None,
            }));
        }
    }
    found.truncate(MAX_PARTS);
    let dark = s.look.dark;
    let rows = found.iter().map(|(name, on)| ArticlePart {
        name: name.into(),
        icon: icon(&mut s.catalog, on, dark),
    });
    ui.global::<Articles>().set_parts(model(rows.collect()));
    s.shelf.parts = found.into_iter().map(|(_, on)| on).collect();
}

pub fn part_picked(ui: &AppWindow, s: &mut State, index: usize) {
    let (Some(on), Some(id)) = (s.shelf.parts.get(index).cloned(), s.shelf.current) else {
        return;
    };
    s.shelf.catalog.edit(id, |a| {
        a.part = on.code();
        // Um cabo compra-se ao metro.
        if on == OnSheet::Cable && a.unit.trim().is_empty() {
            a.unit = "m".into();
        }
    });
    ui.global::<Articles>().set_picking_part(false);
    fill(ui, s);
    line_changed(ui, s);
}

/// O botão principal: pôr na folha, juntar à lista ou dar o artigo ao aparelho.
pub fn use_current(ui: &AppWindow, s: &mut State) {
    let Some(article) = current(s) else {
        return;
    };
    let purpose = std::mem::take(&mut s.shelf.purpose);
    close(ui, s);
    match purpose {
        Purpose::Browse => match article.on_sheet() {
            OnSheet::Nothing => screens::add_article_line(ui, s, &article),
            on => screens::hold(ui, s, &article.name(), on, Some(article.clone())),
        },
        Purpose::Device { page, id } => {
            s.editor
                .edit_pages(|pages| articles::assign(pages, page, id, Some(&article)));
            adopted(ui, s, &article);
        }
        Purpose::Line(key) => {
            s.editor
                .edit_pages(|pages| articles::assign_row(pages, &key, Some(&article)));
            adopted(ui, s, &article);
        }
    }
}

fn adopted(ui: &AppWindow, s: &mut State, article: &Article) {
    articles::adopt(&mut s.editor.parts, article);
    project_changed(ui, s);
}

fn project_changed(ui: &AppWindow, s: &mut State) {
    s.editor.modified = true;
    edited(ui, s);
    panel::rebuild(ui, s);
    screens::refresh_list(ui, s);
}

/// O aparelho do elemento `id` deixa de ter artigo.
pub fn unassign(ui: &AppWindow, s: &mut State, id: i32) {
    let page = s.editor.active;
    if s.editor
        .edit_pages(|pages| articles::assign(pages, page, id, None))
    {
        project_changed(ui, s);
    }
}

/// Junta ao catálogo o que está escrito nas linhas dadas. Devolve quantas ficaram lá.
fn keep_rows(s: &mut State, rows: &[Row]) -> usize {
    s.shelf.catalog.reload();
    let mut list = std::mem::take(&mut s.editor.parts);
    let catalog = &mut s.shelf.catalog;
    let mut kept = 0;
    s.editor.edit_pages(|pages| {
        let before = pages.to_vec();
        for row in rows {
            kept += usize::from(articles::keep(catalog, pages, &mut list, row).is_some());
        }
        *pages != before[..]
    });
    s.editor.parts = list;
    kept
}

/// Guarda no catálogo o que o painel tem escrito do aparelho do elemento `id`.
pub fn keep_device(ui: &AppWindow, s: &mut State, id: i32) {
    let key = s.editor.item(id);
    let key = key.and_then(|i| properties::part_key(&s.editor, i));
    let Some(row) = key.and_then(|k| row_of(s, &k)) else {
        return;
    };
    let text = if keep_rows(s, std::slice::from_ref(&row)) == 0 {
        s.lang.tr("Escreva primeiro o modelo.").to_string()
    } else {
        project_changed(ui, s);
        store(ui, s);
        screens::refresh_library(ui, s);
        let name = format!("{} {}", row.data.brand.trim(), row.data.model.trim());
        s.lang.format("No catálogo de artigos: {}", &[&name.trim()])
    };
    ui.app().set_status(text.into());
}

/// Traz para o catálogo todos os modelos escritos neste projeto.
pub fn collect(ui: &AppWindow, s: &mut State) {
    let rows = parts::build_rows_in(s.lang, &s.editor.pages, &s.editor.parts);
    let before = s.shelf.catalog.search("").len();
    let kept = keep_rows(s, &rows);
    let new = s.shelf.catalog.search("").len().saturating_sub(before);
    if kept > 0 {
        project_changed(ui, s);
    }
    ui.global::<Articles>().set_query("".into());
    refresh(ui, s);
    let text = match (kept, new) {
        (0, _) => s
            .lang
            .tr("Nenhuma peça deste projeto tem o modelo escrito.")
            .into(),
        (_, 0) => s
            .lang
            .tr("Os modelos deste projeto já estavam no catálogo.")
            .into(),
        _ => s.lang.format("Artigos novos no catálogo: {}", &[&new]),
    };
    say(ui, text);
}

/// Traz do catálogo os preços e o resto dos dados das peças deste projeto.
pub fn refresh_project(ui: &AppWindow, s: &mut State) {
    s.shelf.catalog.reload();
    let rows = |s: &State| parts::build_rows_in(s.lang, &s.editor.pages, &s.editor.parts);
    let before = rows(s);
    let any = articles::refresh(&mut s.editor.parts, &s.shelf.catalog) > 0;
    if any {
        project_changed(ui, s);
    }
    // Só contam as linhas que se veem: o projeto pode ter dados de peças já apagadas.
    let same = |r: &Row| before.iter().any(|b| b == r);
    let changed = rows(s).iter().filter(|r| !same(r)).count();
    let text = match changed {
        0 => (s.lang.tr("O projeto já estava igual ao catálogo.")).into(),
        n => (s.lang).format("Linhas atualizadas na lista de peças: {}", &[&n]),
    };
    say(ui, text);
}
