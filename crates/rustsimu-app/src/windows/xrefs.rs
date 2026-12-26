//! Janela das referências cruzadas: procurar um aparelho pela TAG em todas as folhas e
//! ir até uma das peças dele. A procura é a do núcleo (`ProjectXrefDirectory::find`).

use crate::app::link::{on, Link};
use slint::{ModelRc, VecModel};

use crate::app::state::State;
use crate::sheet::{panel, view};
use crate::{AppWindow, XrefRow};
use rustsimu_core::project::xref::{collect_project_xrefs, XrefEntryKind};

/// Linhas a mostrar no máximo, para a janela não pesar num projeto grande.
const MAX_ROWS: usize = 400;

/// Abre a janela, com a procura vazia.
pub fn open(ui: &AppWindow, s: &mut State) {
    ui.app().set_xref_query("".into());
    search(ui, s, "");
    ui.app().set_xref_open(true);
}

/// Mostra os aparelhos cuja TAG contém `query`.
pub fn search(ui: &AppWindow, s: &mut State, query: &str) {
    let lang = s.lang;
    let e = &s.editor;
    let dir = collect_project_xrefs(&e.pages, e.active, e.doc());
    let groups = dir.find(query);
    let mut rows = Vec::new();
    let mut targets = Vec::new();
    for group in &groups {
        let warn = if group.is_orphan_contact {
            lang.tr("Sem Bobina")
        } else if group.has_duplicate_primary {
            lang.tr("Bobina Duplicada")
        } else {
            ""
        };
        rows.push(XrefRow {
            heading: true,
            text: group.tag.trim().into(),
            warn: warn.into(),
            ..Default::default()
        });
        targets.push(None);
        for (kind, item) in group.entries() {
            let pins: Vec<&str> = item.pins.iter().map(|p| p.trim()).collect();
            let pins: Vec<&str> = pins.into_iter().filter(|p| !p.is_empty()).collect();
            let place = lang.format("Folha {} ({})", &[&(item.page_index + 1), &item.grid_ref]);
            let detail = match pins.as_slice() {
                [] => place,
                _ => format!("{place} · {}", pins.join("-")),
            };
            rows.push(XrefRow {
                heading: false,
                text: format!("{} · {}", lang.tr(kind.label()), lang.tr(&item.symbol_name)).into(),
                detail: detail.into(),
                warn: "".into(),
                apparatus: kind == XrefEntryKind::Apparatus,
            });
            targets.push(Some((item.page_index, item.id)));
        }
        if rows.len() >= MAX_ROWS {
            break;
        }
    }
    let summary = if groups.is_empty() {
        lang.tr("Nenhum aparelho encontrado com esta TAG.")
            .to_string()
    } else {
        let key = if groups.len() == 1 {
            "{} tag · {} folhas"
        } else {
            "{} tags · {} folhas"
        };
        lang.format(key, &[&groups.len(), &dir.total_pages])
    };
    ui.app().set_xref_summary(summary.into());
    ui.app().set_xref_rows(ModelRc::new(VecModel::from(rows)));
    s.xref_targets = targets;
}

/// Tocou-se numa peça da lista: fecha a janela, mostra-a e abre as ligações dela.
pub fn go(ui: &AppWindow, s: &mut State, index: usize) {
    let Some(&Some((page, id))) = s.xref_targets.get(index) else {
        return;
    };
    ui.app().set_xref_open(false);
    panel::go(ui, s, page, id);
    view::center_on_selected(ui, s);
}

/// Liga a janela.
pub(crate) fn connect(ui: &AppWindow, link: &Link) {
    on!(ui.app(), link, on_xref_dialog, |ui, s| open(ui, s));
    on!(ui.app(), link, on_xref_search, |ui, s, query| search(
        ui, s, &query
    ));
    on!(ui.app(), link, on_xref_go, |ui, s, index| go(
        ui,
        s,
        index as usize
    ));
}
