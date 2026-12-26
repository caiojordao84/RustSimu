//! A janela do catálogo de artigos: a lista, o artigo à vista e o que se faz com ele no projeto.
//! As regras estão em [`rustsimu_core::library::articles`].

mod files;
mod list;
mod project;

use std::collections::HashMap;
use std::path::Path;

use files::{ask, Picking};
use list::{current, derived, entry, refresh};
use project::{target_row, Purpose};
use slint::{ComponentHandle, Image, Model, ModelRc, VecModel};

use crate::app::link::{on, Link};
use crate::app::state::State;
use crate::sheet::{catalog, screens};
use crate::windows::prices;
use crate::{AppWindow, Articles};
use rustsimu_core::library::articles::{self, Article, Catalog, Incoming, OnSheet};

pub use files::{
    export, import_decided, import_picked, merged_text, open_link, photo_picked, photos,
    pick_import, pick_photo, received, remove_photo,
};
pub use project::{
    collect, keep_device, part_picked, pick_part, refresh_project, search_parts, unassign,
    use_current,
};

/// O catálogo e o que a janela mostra dele.
#[derive(Default)]
pub struct Shelf {
    pub catalog: Catalog,
    purpose: Purpose,
    current: Option<u32>,
    /// O artigo de cada linha (`None` num título).
    shown: Vec<Option<u32>>,
    /// As peças da biblioteca à escolha.
    parts: Vec<OnSheet>,
    pictures: HashMap<(String, u32), Image>,
    /// Para que se abriu o seletor do Android.
    picking: Option<Picking>,
    /// O catálogo a importar, à espera de se decidir o que fazer com os dados diferentes.
    incoming: Option<Incoming>,
    /// A tabela de preços aberta.
    pub prices: Option<prices::Import>,
}

impl Shelf {
    /// O seletor abriu-se agora para outra coisa.
    pub fn forget_picking(&mut self) {
        self.picking = None;
    }
}

impl Drop for Shelf {
    fn drop(&mut self) {
        if let Err(e) = self.catalog.save() {
            eprintln!("O catálogo de artigos não foi salvo: {e}");
        }
    }
}

pub fn model<T: Clone + 'static>(rows: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(rows))
}

/// Um cabo: a bainha por cima de três fios.
fn cable_icon(dark: bool) -> Image {
    let ink = if dark { "#e6e6e6" } else { "#1a1a1a" };
    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 48 48" fill="none" stroke="{ink}" stroke-width="1.4"><path d="M14 6v36M24 6v36M34 6v36"/><ellipse cx="24" cy="24" rx="17" ry="4.5"/></svg>"#
    );
    Image::load_from_svg_data(svg.as_bytes()).unwrap_or_default()
}

/// O desenho do que o artigo põe na folha.
pub fn icon(catalog: &mut catalog::Catalog, on: &OnSheet, dark: bool) -> Image {
    match on {
        OnSheet::Part(part) => catalog.icon(part, dark),
        OnSheet::Cable => cable_icon(dark),
        OnSheet::Nothing => Image::default(),
    }
}

/// Abre o catálogo guardado na pasta da aplicação.
pub fn start(ui: &AppWindow, s: &mut State) {
    let Some(dir) = s.folders.private.as_ref().map(|p| p.join("catalogo")) else {
        return;
    };
    let (catalog, error) = Catalog::open(dir);
    s.shelf.catalog = catalog;
    if let Some(error) = error {
        ui.app().set_status(error.text_in(s.lang).into());
    }
}

/// Guarda o que mudou no catálogo.
pub fn store(ui: &AppWindow, s: &mut State) {
    if let Err(e) = s.shelf.catalog.save() {
        let error = e.text_in(s.lang);
        let text = s.lang.format("Não salvou: {}", &[&error]);
        say(ui, text.clone());
        ui.app().set_status(text.into());
    }
}

/// A mensagem por baixo da lista: a barra de estado está tapada.
pub fn say(ui: &AppWindow, text: impl Into<slint::SharedString>) {
    ui.global::<Articles>().set_message(text.into());
}

/// O resultado de entregar um ficheiro: na barra de estado e, se a janela está aberta, nela.
pub fn report(ui: &AppWindow, text: String) {
    crate::windows::symbols::report(ui, &text);
    if ui.global::<Articles>().get_open() {
        say(ui, text.as_str());
    }
    ui.app().set_status(text.into());
}

pub fn browse(ui: &AppWindow, s: &mut State) {
    open(ui, s, Purpose::Browse);
}

/// Escolher o artigo do elemento selecionado.
pub fn choose_for(ui: &AppWindow, s: &mut State, id: i32) {
    let page = s.editor.active;
    open(ui, s, Purpose::Device { page, id });
}

/// Escolher o artigo de uma linha da lista de peças.
pub fn choose_for_line(ui: &AppWindow, s: &mut State, key: String) {
    open(ui, s, Purpose::Line(key));
}

fn open(ui: &AppWindow, s: &mut State, purpose: Purpose) {
    if s.running {
        return;
    }
    s.shelf.catalog.reload();
    let choosing = purpose != Purpose::Browse;
    s.shelf.purpose = purpose;
    s.shelf.current = None;
    let title = match target_row(s) {
        Some(row) => {
            let name = format!("{} {}", row.tags_label(), row.name);
            s.lang.format("Artigo de {}", &[&name.trim()])
        }
        None => s.lang.tr("Catálogo de artigos").to_string(),
    };
    let g = ui.global::<Articles>();
    g.set_title(title.into());
    g.set_choosing(choosing);
    g.set_picking_part(false);
    g.set_query("".into());
    g.set_message("".into());
    ask(ui, s, None);
    g.set_scroll(0.0);
    refresh(ui, s);
    g.set_open(true);
}

pub fn close(ui: &AppWindow, s: &mut State) {
    ui.global::<Articles>().set_open(false);
    s.shelf.current = None;
    s.shelf.incoming = None;
    prices::close(ui, s);
    s.shelf.catalog.drop_blank();
    s.shelf.pictures.clear();
    store(ui, s);
    screens::refresh_library(ui, s);
}

pub fn search(ui: &AppWindow, s: &mut State) {
    ui.global::<Articles>().set_scroll(0.0);
    refresh(ui, s);
}

/// Tocou-se numa linha; -1 volta à lista.
pub fn picked(ui: &AppWindow, s: &mut State, index: i32) {
    let row = usize::try_from(index)
        .ok()
        .and_then(|i| s.shelf.shown.get(i));
    s.shelf.current = row.copied().flatten();
    let blank = current(s).is_some_and(|a| a.is_blank());
    if !blank {
        s.shelf.catalog.drop_blank();
    }
    ui.global::<Articles>().set_picking_part(false);
    say(ui, "");
    refresh(ui, s);
}

/// Um artigo novo: em branco, ou com o que se sabe do aparelho para que se está a escolher.
pub fn add(ui: &AppWindow, s: &mut State) {
    s.shelf.catalog.reload();
    s.shelf.catalog.drop_blank();
    let article = target_row(s).map_or_else(Article::default, |row| {
        articles::draft(&s.editor.pages, &row)
    });
    s.shelf.current = Some(s.shelf.catalog.add(article));
    let g = ui.global::<Articles>();
    g.set_picking_part(false);
    g.set_query("".into());
    say(ui, "");
    refresh(ui, s);
}

/// Escreveu-se num campo.
pub fn typed(ui: &AppWindow, s: &mut State) {
    let Some(id) = s.shelf.current else {
        return;
    };
    s.shelf.catalog.reload();
    let g = ui.global::<Articles>();
    s.shelf.catalog.edit(id, |a| {
        a.reference = g.get_reference().into();
        a.brand = g.get_brand().into();
        a.description = g.get_description().into();
        a.price = g.get_price().into();
        a.unit = g.get_unit().into();
        a.value = g.get_value().into();
        a.link = g.get_link().into();
    });
    line_changed(ui, s);
}

/// Atualiza a linha do artigo à vista, sem a mudar de sítio enquanto se escreve.
fn line_changed(ui: &AppWindow, s: &mut State) {
    let Some(article) = current(s) else {
        // Foi apagado noutra janela do programa.
        refresh(ui, s);
        return;
    };
    derived(ui, s, &article);
    let g = ui.global::<Articles>();
    if let Ok(at) = usize::try_from(g.get_current()) {
        let row = entry(s, &article);
        g.get_rows().set_row_data(at, row);
    }
}

pub fn remove(ui: &AppWindow, s: &mut State) {
    if let Some(id) = s.shelf.current.take() {
        s.shelf.catalog.remove(id);
        refresh(ui, s);
    }
}

/// Volta a mostrar a lista de artigos.
pub fn reload_list(ui: &AppWindow, s: &mut State) {
    refresh(ui, s);
}

/// Liga a janela.
pub(crate) fn connect(ui: &AppWindow, link: &Link) {
    let g = ui.global::<Articles>();
    on!(g, link, on_show, |ui, s| browse(ui, s));
    on!(g, link, on_close, |ui, s| close(ui, s));
    on!(g, link, on_search, |ui, s, _query| search(ui, s));
    on!(g, link, on_picked, |ui, s, i| picked(ui, s, i));
    on!(g, link, on_add, |ui, s| add(ui, s));
    on!(g, link, on_edited, |ui, s| typed(ui, s));
    on!(g, link, on_remove, |ui, s| remove(ui, s));
    on!(g, link, on_use, |ui, s| use_current(ui, s));
    on!(g, link, on_pick_part, |ui, s| pick_part(ui, s));
    on!(g, link, on_part_search, |ui, s, query| search_parts(
        ui, s, &query
    ));
    on!(g, link, on_part_picked, |ui, s, i| part_picked(
        ui, s, i as usize
    ));
    on!(g, link, on_pick_photo, |ui, s| pick_photo(ui, s));
    on!(g, link, on_photo_picked, |ui, s, path| photo_picked(
        ui,
        s,
        Path::new(path.as_str())
    ));
    on!(g, link, on_remove_photo, |ui, s| remove_photo(ui, s));
    on!(g, link, on_open_link, |ui, s| open_link(ui, s));
    on!(g, link, on_collect, |ui, s| collect(ui, s));
    on!(g, link, on_refresh_project, |ui, s| refresh_project(ui, s));
    on!(g, link, on_export, |ui, s| export(ui, s));
    on!(g, link, on_pick_import, |ui, s| pick_import(ui, s, false));
    on!(g, link, on_pick_prices, |ui, s| pick_import(ui, s, true));
    on!(g, link, on_import_picked, |ui, s, path| import_picked(
        ui,
        s,
        Path::new(path.as_str())
    ));
    on!(g, link, on_import_decided, |ui, s, choice| {
        import_decided(ui, s, choice)
    });
}
