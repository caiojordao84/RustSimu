//! A lista e o artigo escolhido.

use std::collections::HashSet;

use slint::{ComponentHandle, Image, SharedPixelBuffer};

use super::files::PHOTO;
use super::project::Purpose;
use super::{icon, model};
use crate::app::state::State;
use crate::{AppWindow, ArticleRow, Articles};
use rustsimu_core::library::articles::{self, Article, OnSheet};
use rustsimu_core::project::parts::{self, Row};

/// Artigos mostrados de cada vez; para ver os outros, procura-se.
const MAX_ROWS: usize = 100;
/// Lado das fotografias na lista e no artigo, para um ecrã de densidade dupla.
const THUMB: u32 = 88;

pub(super) fn row_of(s: &State, key: &str) -> Option<Row> {
    let rows = parts::build_rows_in(s.lang, &s.editor.pages, &s.editor.parts);
    rows.into_iter().find(|r| r.key == key)
}

/// As peças da biblioteca que o aparelho em causa usa: os artigos delas aparecem primeiro.
fn wanted(s: &State) -> HashSet<String> {
    let pages = &s.editor.pages;
    let mains = match &s.shelf.purpose {
        Purpose::Browse => Vec::new(),
        Purpose::Line(key) => parts::devices_of(pages, key),
        Purpose::Device { page, id } => vec![(*page, *id)],
    };
    let mut codes = HashSet::new();
    for (page, id) in mains {
        let items = pages.get(page).map(|p| &p.doc.items);
        let Some(main) = items.and_then(|i| i.iter().find(|i| i.id == id)) else {
            continue;
        };
        codes.insert(OnSheet::of(main).code());
        let all = pages.iter().flat_map(|p| &p.doc.items);
        let own = all.filter(|i| parts::same_device(main, i));
        codes.extend(own.map(|i| OnSheet::of(i).code()));
    }
    codes.remove("");
    codes
}

/// Volta a encher a lista e o artigo à vista.
pub(super) fn refresh(ui: &AppWindow, s: &mut State) {
    let g = ui.global::<Articles>();
    let lang = s.lang;
    let wanted = wanted(s);
    let found: Vec<Article> = (s.shelf.catalog.search(&g.get_query()).into_iter())
        .cloned()
        .collect();
    let count = found.len();
    let (first, rest): (Vec<_>, Vec<_>) =
        (found.into_iter()).partition(|a| wanted.contains(&a.part));
    let (mut rows, mut shown) = (Vec::new(), Vec::new());
    let titles = ["Para esta peça", "Outros artigos"];
    for (title, articles) in titles.into_iter().zip([&first, &rest]) {
        if !first.is_empty() && !articles.is_empty() {
            rows.push(ArticleRow {
                heading: true,
                name: lang.tr(title).into(),
                ..Default::default()
            });
            shown.push(None);
        }
        for article in articles.iter() {
            if shown.iter().flatten().count() == MAX_ROWS {
                break;
            }
            rows.push(entry(s, article));
            shown.push(Some(article.id));
        }
    }
    let note = if s.shelf.catalog.is_empty() {
        lang.tr("Ainda não há artigos.").to_string()
    } else if count == 0 {
        lang.tr("Nenhum artigo encontrado.").to_string()
    } else if count > MAX_ROWS {
        let more = count - MAX_ROWS;
        lang.format("Mais {} · Digite mais para filtrar", &[&more])
    } else {
        String::new()
    };
    s.shelf.shown = shown;
    g.set_can_export(!s.shelf.catalog.is_empty());
    g.set_rows(model(rows));
    g.set_note(note.into());
    fill(ui, s);
}

/// A linha de um artigo na lista.
pub(super) fn entry(s: &mut State, article: &Article) -> ArticleRow {
    let name = article.name();
    let photo = picture(s, article, THUMB);
    ArticleRow {
        heading: false,
        name: match name.as_str() {
            "" => s.lang.tr("Artigo novo").into(),
            name => name.into(),
        },
        detail: article.description.as_str().into(),
        price: article.price.as_str().into(),
        photo: photo.is_some(),
        picture: match photo {
            Some(photo) => photo,
            None => icon(&mut s.catalog, &article.on_sheet(), s.look.dark),
        },
    }
}

/// A fotografia do artigo, guardada depois de lida.
fn picture(s: &mut State, article: &Article, side: u32) -> Option<Image> {
    if article.photo.is_empty() {
        return None;
    }
    let key = (article.photo.clone(), side);
    if let Some(image) = s.shelf.pictures.get(&key) {
        return Some(image.clone());
    }
    let (w, h, rgb) = s.shelf.catalog.picture(article, side)?;
    let image = Image::from_rgb8(SharedPixelBuffer::clone_from_slice(&rgb, w, h));
    s.shelf.pictures.insert(key, image.clone());
    Some(image)
}

pub(super) fn current(s: &State) -> Option<Article> {
    s.shelf.catalog.get(s.shelf.current?).cloned()
}

/// Mostra o artigo escolhido.
pub(super) fn fill(ui: &AppWindow, s: &mut State) {
    let g = ui.global::<Articles>();
    let Some(article) = current(s) else {
        g.set_current(-1);
        return;
    };
    g.set_reference(article.reference.as_str().into());
    g.set_brand(article.brand.as_str().into());
    g.set_description(article.description.as_str().into());
    g.set_price(article.price.as_str().into());
    g.set_unit(article.unit.as_str().into());
    g.set_value(article.value.as_str().into());
    g.set_link(article.link.as_str().into());
    let on = article.on_sheet();
    g.set_part_name(on.name(s.lang).into());
    g.set_part_icon(icon(&mut s.catalog, &on, s.look.dark));
    g.set_photo(picture(s, &article, PHOTO).unwrap_or_default());
    derived(ui, s, &article);
    let at = s.shelf.shown.iter().position(|a| *a == s.shelf.current);
    g.set_current(at.map_or(-1, |i| i as i32));
}

/// O que depende do que está escrito.
pub(super) fn derived(ui: &AppWindow, s: &State, article: &Article) {
    let g = ui.global::<Articles>();
    let bad_price =
        !article.price.trim().is_empty() && parts::parse_price(&article.price).is_none();
    let warning = if bad_price {
        "O preço não é um número."
    } else if s.shelf.catalog.is_repeated(article) {
        "Já há outro artigo com esta marca e esta referência."
    } else {
        ""
    };
    g.set_warning(s.lang.tr(warning).into());
    g.set_can_open_link(articles::web_address(&article.link).is_some());
    let named = !article.reference.trim().is_empty();
    let (text, ready) = match (&s.shelf.purpose, article.on_sheet()) {
        (Purpose::Browse, OnSheet::Part(_)) => ("Colocar na folha", named),
        (Purpose::Browse, OnSheet::Cable) => ("Desenhar na folha", named),
        (Purpose::Browse, OnSheet::Nothing) => (
            "Juntar à lista",
            named || !article.description.trim().is_empty(),
        ),
        _ => ("Usar este artigo", named),
    };
    g.set_use_text(s.lang.tr(text).into());
    g.set_can_use(ready);
}
