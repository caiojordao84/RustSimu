//! Janela "Verificação do projeto": a lista do que ficou por ligar ou por acabar, e ir até cada
//! peça. As regras são do núcleo (`rustsimu_core::project::checks`).

use crate::app::link::{on, Link};
use slint::{ComponentHandle, ModelRc, VecModel};

use crate::app::state::State;
use crate::sheet::{panel, view};
use crate::{AppWindow, CheckRow, Checks};
use rustsimu_core::project::checks::{inspect, Finding};
use rustsimu_core::text::i18n::AppLanguage;

/// Avisos a mostrar de cada tipo, no máximo: um projeto importado pode ter centenas de um só.
const MAX_OF_KIND: usize = 50;

/// O que está na janela.
#[derive(Default)]
pub struct Shown {
    found: Vec<Finding>,
    /// O aviso de cada linha (`None` num título).
    rows: Vec<Option<usize>>,
    /// O último a que se foi, para o reconhecer ao voltar à lista.
    last: Option<(rustsimu_core::project::checks::Kind, usize, i32)>,
}

/// Verifica o projeto e mostra o que há para rever, onde a lista tinha ficado.
pub fn open(ui: &AppWindow, s: &mut State) {
    s.checks.found = inspect(s.lang, &s.editor.pages);
    let shown = &mut s.checks;
    let still = |f: &Finding| Some((f.kind, f.page, f.item)) == shown.last;
    let last = shown.found.iter().position(still);
    let (rows, targets) = list(s.lang, &shown.found, last);
    shown.rows = targets;
    let errors = shown.found.iter().filter(|f| f.kind.is_error()).count();
    let summary = summary(
        s.lang,
        errors,
        shown.found.len() - errors,
        s.editor.pages.len(),
    );
    let g = ui.global::<Checks>();
    if last.is_none() {
        g.set_scroll(0.0);
    }
    g.set_summary(summary.into());
    g.set_rows(ModelRc::new(VecModel::from(rows)));
    g.set_open(true);
}

fn summary(lang: AppLanguage, errors: usize, others: usize, pages: usize) -> String {
    let sheets = match pages {
        1 => lang.tr("1 folha verificada").to_string(),
        n => lang.format("{} folhas verificadas", &[&n]),
    };
    let mut parts = Vec::new();
    if errors > 0 {
        parts.push(lang.format("{} a corrigir", &[&errors]));
    }
    if others > 0 {
        parts.push(lang.format("{} a confirmar", &[&others]));
    }
    parts.push(sheets);
    parts.join(" · ")
}

/// As linhas da lista, com um título por tipo, e o aviso de cada uma.
fn list(
    lang: AppLanguage,
    found: &[Finding],
    last: Option<usize>,
) -> (Vec<CheckRow>, Vec<Option<usize>>) {
    let (mut rows, mut targets) = (Vec::new(), Vec::new());
    let mut start = 0;
    for group in found.chunk_by(|a, b| a.kind == b.kind) {
        let kind = group[0].kind;
        rows.push(CheckRow {
            heading: true,
            text: lang.tr(kind.label()).into(),
            count: group.len().to_string().into(),
            error: kind.is_error(),
            ..Default::default()
        });
        targets.push(None);
        for (k, finding) in group.iter().enumerate().take(MAX_OF_KIND) {
            rows.push(CheckRow {
                text: finding.title.as_str().into(),
                detail: finding.detail.as_str().into(),
                place: place(lang, finding).into(),
                last: last == Some(start + k),
                ..Default::default()
            });
            targets.push(Some(start + k));
        }
        if group.len() > MAX_OF_KIND {
            let more = lang.format("E mais {}", &[&(group.len() - MAX_OF_KIND)]);
            rows.push(CheckRow {
                heading: true,
                detail: more.into(),
                ..Default::default()
            });
            targets.push(None);
        }
        start += group.len();
    }
    (rows, targets)
}

fn place(lang: AppLanguage, finding: &Finding) -> String {
    lang.format("Folha {} ({})", &[&(finding.page + 1), &finding.place])
}

/// Tocou-se num aviso: fecha a janela, mostra a peça e diz em baixo o que há com ela.
pub fn go(ui: &AppWindow, s: &mut State, row: usize) {
    let found = s.checks.rows.get(row).copied().flatten();
    let Some(finding) = found.and_then(|i| s.checks.found.get(i)).cloned() else {
        return;
    };
    s.checks.last = Some((finding.kind, finding.page, finding.item));
    ui.global::<Checks>().set_open(false);
    ui.app().set_screen(0);
    panel::select(ui, s, finding.page, finding.item);
    view::look_at(ui, s, (finding.at.0 as f32, finding.at.1 as f32));
    let mut text = format!("{}: {}", s.lang.tr(finding.kind.label()), finding.title);
    if !finding.detail.is_empty() {
        text = format!("{text} · {}", finding.detail);
    }
    ui.app().set_status(text.into());
}

/// Liga a janela.
pub(crate) fn connect(ui: &AppWindow, link: &Link) {
    let g = ui.global::<Checks>();
    on!(g, link, on_show, |ui, s| open(ui, s));
    on!(g, link, on_go, |ui, s, row| go(ui, s, row as usize));
    on!(g, link, on_close, |ui, _s| ui
        .global::<Checks>()
        .set_open(false));
}

#[cfg(test)]
mod tests;
