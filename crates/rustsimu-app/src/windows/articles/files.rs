//! Levar o catálogo para outro computador e trazê-lo, e as fotografias.

use std::path::Path;

use slint::ComponentHandle;

use super::list::{current, fill, refresh};
use super::{line_changed, say, store};
use crate::app::state::State;
use crate::sheet::screens;
use crate::windows::prices;
use crate::{AppWindow, Articles};
use rustsimu_core::library::articles::{self, Incoming, Merged, Photos, PriceTable};
use rustsimu_core::project::parts::Row;
use rustsimu_core::text::failure::Failure;
use rustsimu_core::text::i18n::AppLanguage;

pub(super) const PHOTO: u32 = 224;

/// Um ficheiro que a janela pediu ao seletor do Android.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Picking {
    Photo,
    Catalog,
}

pub fn pick_photo(ui: &AppWindow, s: &mut State) {
    #[cfg(not(target_os = "android"))]
    if !s.folders.device {
        crate::app::desktop::pick_photo(ui, s.lang);
        return;
    }
    s.picking_sheet_image = false;
    s.shelf.picking = Some(Picking::Photo);
    ui.app().invoke_pick_image();
}

/// O ficheiro que o seletor do Android devolveu foi pedido por esta janela? Se foi, usa-se
/// (`None`: não se conseguiu ler).
pub fn received(ui: &AppWindow, s: &mut State, path: Option<&Path>) -> bool {
    let picking = s.shelf.picking.take();
    let Some(picking) = picking.filter(|_| ui.global::<Articles>().get_open()) else {
        return false;
    };
    match (picking, path) {
        (_, None) => {}
        (Picking::Photo, Some(path)) => photo_picked(ui, s, path),
        (Picking::Catalog, Some(path)) => import_picked(ui, s, path),
    }
    true
}

pub fn photo_picked(ui: &AppWindow, s: &mut State, path: &Path) {
    let Some(id) = s.shelf.current else {
        return;
    };
    let read = rustsimu_core::base::disk::read(path).map_err(Into::into);
    match read.and_then(|bytes| s.shelf.catalog.set_photo(id, &bytes)) {
        Ok(()) => say(ui, ""),
        Err(e) => say(ui, e.text_in(s.lang)),
    }
    fill(ui, s);
    line_changed(ui, s);
}

pub fn remove_photo(ui: &AppWindow, s: &mut State) {
    if let Some(id) = s.shelf.current {
        s.shelf.catalog.remove_photo(id);
        fill(ui, s);
        line_changed(ui, s);
    }
}

pub fn open_link(ui: &AppWindow, s: &mut State) {
    if let Some(url) = current(s).and_then(|a| articles::web_address(&a.link)) {
        crate::windows::report::open_url(ui, s, url);
    }
}

/// As fotografias do catálogo para as linhas da lista.
pub fn photos(s: &State, rows: &[Row]) -> Photos {
    s.shelf.catalog.photos(rows)
}

/// O catálogo num ficheiro, para onde o utilizador escolher.
pub fn export(ui: &AppWindow, s: &mut State) {
    s.shelf.catalog.reload();
    say(ui, "");
    let name = format!("{}.zip", s.lang.tr("Catálogo de artigos"));
    let made = s.shelf.catalog.export();
    screens::hand_over(ui, s, &name, |path| {
        let bytes = made.map_err(|e| e.text_in(s.lang))?;
        rustsimu_core::base::disk::write(path, bytes).map_err(|e| e.to_string())
    });
}

/// Escolher o ficheiro de um catálogo exportado ou, com `prices`, de uma tabela de preços.
pub fn pick_import(ui: &AppWindow, s: &mut State, prices: bool) {
    #[cfg(not(target_os = "android"))]
    if !s.folders.device {
        crate::app::desktop::pick_catalog(ui, s.lang, prices);
        return;
    }
    #[cfg(target_os = "android")]
    let _ = prices;
    s.shelf.picking = Some(Picking::Catalog);
    ui.app().invoke_pick_file();
}

/// O ficheiro escolhido: um catálogo exportado ou uma tabela de preços, conforme o que lá está.
pub fn import_picked(ui: &AppWindow, s: &mut State, path: &Path) {
    let bytes = match rustsimu_core::base::disk::read(path) {
        Ok(bytes) => bytes,
        Err(e) => {
            say(ui, Failure::from(e).text_in(s.lang));
            return;
        }
    };
    match Incoming::read(&bytes) {
        Err(not_catalog) => match PriceTable::read(&bytes, s.lang) {
            Ok(table) => {
                say(ui, "");
                let name = path.file_name().unwrap_or_default().to_string_lossy();
                prices::open(ui, s, table, &name);
            }
            Err(not_table) => {
                let zip = path
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("zip"));
                let error = if zip { not_catalog } else { not_table };
                say(ui, error.text_in(s.lang));
            }
        },
        Ok(incoming) if incoming.is_empty() => {
            say(ui, s.lang.tr("O arquivo não tem nenhum artigo."));
        }
        Ok(incoming) => {
            s.shelf.catalog.reload();
            s.shelf.catalog.drop_blank();
            match s.shelf.catalog.compare(&incoming).different {
                0 => import(ui, s, &incoming, false),
                _ => ask(ui, s, Some(incoming)),
            }
        }
    }
}

/// Pergunta o que fazer aos artigos que existem dos dois lados com dados diferentes.
pub(super) fn ask(ui: &AppWindow, s: &mut State, incoming: Option<Incoming>) {
    let question = incoming.as_ref().map(|incoming| {
        let found = s.shelf.catalog.compare(incoming);
        s.lang.format(
            "Artigos que já estão no catálogo com outros dados: {}. Substituir pelos do arquivo?",
            &[&found.different],
        )
    });
    s.shelf.incoming = incoming;
    let g = ui.global::<Articles>();
    if question.is_some() {
        say(ui, "");
    }
    g.set_import_question(question.unwrap_or_default().into());
}

/// Respondeu-se à pergunta: 0 desiste, 1 fica com os de cá, 2 substitui.
pub fn import_decided(ui: &AppWindow, s: &mut State, choice: i32) {
    let incoming = s.shelf.incoming.take();
    ask(ui, s, None);
    if let Some(incoming) = incoming.filter(|_| choice > 0) {
        s.shelf.catalog.reload();
        import(ui, s, &incoming, choice == 2);
    }
}

fn import(ui: &AppWindow, s: &mut State, incoming: &Incoming, replace: bool) {
    let done = s.shelf.catalog.import(incoming, replace);
    s.shelf.pictures.clear();
    ui.global::<Articles>().set_query("".into());
    refresh(ui, s);
    let text = merged_text(s.lang, &done);
    say(ui, text);
    store(ui, s);
}

pub fn merged_text(lang: AppLanguage, done: &Merged) -> String {
    let mut text = match (done.added, done.updated) {
        (0, 0) => (lang.tr("O catálogo já tinha estes artigos.")).to_string(),
        (added, 0) => lang.format("Artigos novos no catálogo: {}", &[&added]),
        (0, updated) => lang.format("Artigos atualizados: {}", &[&updated]),
        (added, updated) => lang.format(
            "Artigos novos no catálogo: {} · Atualizados: {}",
            &[&added, &updated],
        ),
    };
    if done.lost_photos > 0 {
        text.push('\n');
        text += &lang.format("Fotos que não entraram: {}", &[&done.lost_photos]);
    }
    text
}
