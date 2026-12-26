//! A árvore das folhas, no lugar das peças ou por cima da folha no telemóvel. As regras (o que
//! vai em cada grupo e para onde vai cada folha) são do núcleo (`rustsimu_core::sheet::sheet_tree`).

use crate::app::link::{on, Link};
use std::collections::HashSet;

use slint::{ComponentHandle, Model, ModelRc, VecModel};

use crate::app::state::State;
use crate::sheet::edit::edited;
use crate::sheet::pages::set_page_frame;
use crate::sheet::screens;
use crate::windows::reports;
use crate::{AppWindow, GroupOp, Sheets, TreeRow};
use rustsimu_core::sheet::sheet_tree::{self, Group, Heading, Row};

#[derive(Default)]
pub struct Tree {
    rows: Vec<Row>,
    closed: HashSet<Heading>,
    /// Os relatórios à vista, depois das folhas; `None` com o título fechado.
    reports: Option<Vec<(usize, String)>>,
}

/// O nome da folha `index`, ou "Folha N" se não o tem.
pub fn page_name(s: &State, index: usize) -> String {
    match s.editor.pages[index].name.trim() {
        "" => s.lang.format("Folha {}", &[&(index + 1)]),
        name => name.to_string(),
    }
}

/// Põe `rows` numa lista do ecrã. Muda só as linhas que mudaram: refeita, o ecrã criava-as de
/// novo e perdia-se onde a barra ia.
pub fn fill<T: Clone + PartialEq + 'static>(
    shown: ModelRc<T>,
    rows: Vec<T>,
    set: impl FnOnce(ModelRc<T>),
) {
    let Some(list) = shown.as_any().downcast_ref::<VecModel<T>>() else {
        return set(ModelRc::new(VecModel::from(rows)));
    };
    while list.row_count() > rows.len() {
        list.remove(list.row_count() - 1);
    }
    for (i, row) in rows.into_iter().enumerate() {
        match list.row_data(i) {
            Some(old) if old == row => {}
            Some(_) => list.set_row_data(i, row),
            None => list.push(row),
        }
    }
}

/// Os separadores das folhas, com um risco onde começa outro grupo, e a árvore.
pub fn refresh(ui: &AppWindow, s: &mut State) {
    let pages = &s.editor.pages;
    let names: Vec<slint::SharedString> =
        (0..pages.len()).map(|i| page_name(s, i).into()).collect();
    let groups: Vec<Group> = pages.iter().map(Group::of).collect();
    let starts: Vec<bool> = (0..groups.len())
        .map(|i| i > 0 && groups[i] != groups[i - 1])
        .collect();
    fill(ui.app().get_page_starts(), starts, |m| {
        ui.app().set_page_starts(m)
    });
    fill(ui.app().get_pages(), names, |m| ui.app().set_pages(m));

    s.tree.rows = sheet_tree::rows(pages, &s.tree.closed);
    if s.tree.reports.is_some() {
        s.tree.reports = Some(reports::available(s));
    }
    let mut rows: Vec<TreeRow> = (s.tree.rows.iter())
        .map(|row| match row {
            Row::Heading {
                heading,
                depth,
                count,
                open,
            } => TreeRow {
                kind: 0,
                depth: *depth as i32,
                name: heading.name().into(),
                count: *count as i32,
                open: *open,
                ..Default::default()
            },
            Row::Sheet { page, depth } => TreeRow {
                kind: 1,
                depth: *depth as i32,
                name: page_name(s, *page).into(),
                number: (page + 1).to_string().into(),
                page: *page as i32,
                ..Default::default()
            },
        })
        .collect();
    let g = ui.global::<Sheets>();
    g.set_sheet_rows(rows.len() as i32);
    g.set_grouped(groups.iter().any(|g| !g.is_empty()));
    rows.push(TreeRow {
        kind: 2,
        name: s.lang.tr("Relatórios").into(),
        open: s.tree.reports.is_some(),
        ..Default::default()
    });
    rows.extend(s.tree.reports.iter().flatten().map(|(_, name)| TreeRow {
        kind: 3,
        depth: 1,
        name: name.into(),
        ..Default::default()
    }));
    fill(g.get_rows(), rows, |m| g.set_rows(m));
}

pub fn show(ui: &AppWindow, s: &mut State) {
    refresh(ui, s);
    ui.global::<Sheets>().set_open(true);
}

/// Abre os títulos que tapam a folha que passou a estar à vista.
pub fn reveal(s: &mut State) {
    for heading in sheet_tree::above(&s.editor.pages[s.editor.active]) {
        s.tree.closed.remove(&heading);
    }
}

/// Tocou-se num título, que abre ou fecha, ou num relatório, que se mostra na sua janela.
pub fn clicked(ui: &AppWindow, s: &mut State, index: usize) {
    let sheets = s.tree.rows.len();
    if let Some(Row::Heading { heading, open, .. }) = s.tree.rows.get(index).cloned() {
        if open {
            s.tree.closed.insert(heading);
        } else {
            s.tree.closed.remove(&heading);
        }
    } else if index == sheets {
        s.tree.reports = match s.tree.reports {
            Some(_) => None,
            None => Some(Vec::new()),
        };
    } else {
        let list = s.tree.reports.as_ref();
        let report = list.and_then(|r| r.get(index.checked_sub(sheets + 1)?));
        if let Some(row) = report.map(|r| r.0) {
            reports::open(ui, s);
            reports::show(ui, s, row);
        }
        return;
    }
    refresh(ui, s);
}

pub fn heading_op(ui: &AppWindow, s: &mut State, op: GroupOp, index: usize) {
    let Some(Row::Heading { heading, .. }) = s.tree.rows.get(index).cloned() else {
        return;
    };
    match op {
        GroupOp::Rename => screens::ask_heading(ui, s, heading),
        GroupOp::Up | GroupOp::Down => {
            if s.editor.shift_group(&heading, op == GroupOp::Up) {
                regrouped(ui, s, String::new());
            }
        }
        GroupOp::Ungroup => {
            let which = sheet_tree::sheets_of(&s.editor.pages, &heading);
            // Desfazer uma função deixa as folhas no seu local.
            let done = s.editor.regroup(&which, |g| match heading {
                Heading::Location(_) => Group::default(),
                Heading::Function(_) => Group::new(&g.location, ""),
            });
            if done {
                let text = s.lang.format("Grupo desfeito: {}.", &[&heading.name()]);
                regrouped(ui, s, text);
            }
        }
    }
}

/// A folha `page` foi largada por cima da linha `at`.
pub fn dropped(ui: &AppWindow, s: &mut State, page: usize, at: usize) {
    let rows = std::mem::take(&mut s.tree.rows);
    let before = s.editor.pages.get(page).map(Group::of);
    let moved = s.editor.drop_page(page, &rows, at);
    s.tree.rows = rows;
    let Some(to) = moved else {
        return;
    };
    let text = s
        .lang
        .format("Folha movida para a posição {}.", &[&(to + 1)]);
    regrouped(ui, s, moved_text(s, text, before, to));
}

/// Junta ao texto o grupo em que a folha ficou, se mudou.
pub fn moved_text(s: &State, text: String, before: Option<Group>, to: usize) -> String {
    let now = Group::of(&s.editor.pages[to]);
    if before.as_ref() == Some(&now) {
        return text;
    }
    match now.label() {
        label if label.is_empty() => text,
        label => format!("{text} {label}."),
    }
}

/// Dá um grupo às folhas `which`.
pub fn regroup(ui: &AppWindow, s: &mut State, which: &[usize], group: &Group) {
    if !s.editor.regroup(which, |_| group.clone()) {
        return;
    }
    let label = match group.label() {
        label if label.is_empty() => s.lang.tr("sem local nem função").to_string(),
        label => label,
    };
    let text = match which {
        [one] => s.lang.format("Folha {}: {}.", &[&(one + 1), &label]),
        _ => s.lang.format("{} folhas: {}.", &[&which.len(), &label]),
    };
    regrouped(ui, s, text);
}

/// Depois de as folhas mudarem de grupo ou de ordem. A que está à vista é a mesma, e a vista
/// fica como estava.
pub fn regrouped(ui: &AppWindow, s: &mut State, text: String) {
    reveal(s);
    set_page_frame(ui, s);
    edited(ui, s);
    ui.app().set_status(text.into());
}

/// Liga a janela.
pub(crate) fn connect(ui: &AppWindow, link: &Link) {
    let g = ui.global::<Sheets>();
    on!(g, link, on_show, |ui, s| show(ui, s));
    on!(g, link, on_clicked, |ui, s, row| clicked(
        ui,
        s,
        row as usize
    ));
    on!(g, link, on_heading_op, |ui, s, op, row| {
        heading_op(ui, s, op, row as usize)
    });
    on!(g, link, on_dropped, |ui, s, page, at| {
        dropped(ui, s, page as usize, at as usize)
    });
}
