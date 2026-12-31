//! O painel de propriedades aberto: abrir, escrever, escolher, fechar. O que ele mostra
//! está em `properties`; aqui passa-se isso ao Slint e o que se muda ao projeto.

use crate::app::link::{on, Link};
use slint::{Color, Model, ModelRc, VecModel};

use crate::app::state::State;
use crate::sheet::draw::{redraw, show_view};
use crate::sheet::edit::{edited, refresh_edit};
use crate::sheet::pages::show_page;
use crate::sheet::properties::{self as content, Act, ArticleAct, Input, Row};
use crate::sheet::View;
use crate::windows::articles;
use crate::{AppWindow, PropBand, PropChoice, PropRow};
use rustsimu_core::editing::properties;
use rustsimu_core::library::libraries;
use rustsimu_core::project::numbering::{self, WireChange};
use rustsimu_core::project::xref;
use rustsimu_core::sim::solver::{follow, followers, At};
use rustsimu_core::symbols::identity::item_bounds;

/// Elemento com o painel aberto.
pub struct Panel {
    pub id: i32,
    /// No separador "Contactos e ligações".
    links: bool,
    rows: Vec<Row>,
    /// A vista mudou para o elemento não ficar tapado: como ficou e como estava.
    shifted: Option<(View, View)>,
    /// As partes elétricas que leem desta peça, com a TAG que tinham antes de se mudar a dela.
    followers: Option<Vec<(At, String)>>,
}

fn color(rgb: u32) -> Color {
    Color::from_rgb_u8((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
}

fn choice_model(choices: &[content::Choice]) -> ModelRc<PropChoice> {
    let choices: Vec<PropChoice> = choices
        .iter()
        .map(|c| PropChoice {
            text: c.text.as_str().into(),
            on: c.on,
            swatch: c.color.is_some(),
            color: color(c.color.unwrap_or(0)),
        })
        .collect();
    ModelRc::new(VecModel::from(choices))
}

fn band_model(bands: &[content::Band]) -> ModelRc<PropBand> {
    let mut first = 0;
    let mut all = Vec::new();
    for band in bands {
        let swatches = band.choices.iter().map(|c| color(c.color.unwrap_or(0)));
        let names = band.choices.iter().map(|c| c.text.as_str().into());
        let chosen = band.choices.iter().position(|c| c.on);
        let now = chosen.map(|i| &band.choices[i]);
        all.push(PropBand {
            name: band.name.as_str().into(),
            colour_name: now.map_or("", |c| c.text.as_str()).into(),
            color: color(now.and_then(|c| c.color).unwrap_or(0)),
            swatches: ModelRc::new(VecModel::from_iter(swatches)),
            names: ModelRc::new(VecModel::from_iter(names)),
            chosen: chosen.map_or(-1, |i| i as i32),
            first,
        });
        first += band.choices.len() as i32;
    }
    ModelRc::new(VecModel::from(all))
}

fn to_slint(row: &Row) -> PropRow {
    let mut r = PropRow::default();
    match row {
        Row::Heading(text) => {
            r.kind = 0;
            r.label = text.into();
        }
        Row::Divider => r.kind = 1,
        Row::Note(text) => {
            r.kind = 2;
            r.label = text.into();
        }
        Row::Text(field) => {
            r.kind = 3;
            r.label = field.label.as_str().into();
            r.value = field.value.as_str().into();
            r.hint = field.hint.as_str().into();
            r.beside = field.beside || field.long_label;
            r.long_label = field.long_label;
            r.multiline = field.input == Input::Text;
        }
        Row::Pair(first, second) => {
            r.kind = 4;
            r.label = first.label.as_str().into();
            r.value = first.value.as_str().into();
            r.hint = first.hint.as_str().into();
            r.label_2 = second.label.as_str().into();
            r.value_2 = second.value.as_str().into();
            r.hint_2 = second.hint.as_str().into();
        }
        Row::Check { label, on, .. } => {
            r.kind = 5;
            r.label = label.into();
            r.on = *on;
        }
        Row::Choices { label, choices } => {
            r.kind = 6;
            r.label = label.into();
            r.choices = choice_model(choices);
        }
        Row::Bands(bands) => {
            r.kind = 9;
            r.bands = band_model(bands);
        }
        Row::Stepper { value, choices } => {
            r.kind = 8;
            r.value = value.into();
            r.choices = choice_model(choices);
        }
        Row::Actions { label, actions } => {
            r.kind = 6;
            r.label = label.into();
            let choices: Vec<PropChoice> = actions
                .iter()
                .map(|(text, _)| PropChoice {
                    text: text.as_str().into(),
                    ..Default::default()
                })
                .collect();
            r.choices = ModelRc::new(VecModel::from(choices));
        }
        Row::Link { text, detail, .. } => {
            r.kind = 7;
            r.label = text.into();
            r.value = detail.into();
        }
    }
    r
}

/// Linhas do separador à vista.
fn current_rows(s: &State, links: bool) -> Vec<Row> {
    match s.editor.selected_item() {
        Some(item) if links => content::links(s.lang, &s.editor, item),
        Some(item) => content::rows(s.lang, &s.editor, &s.symbols.libraries, item),
        None => Vec::new(),
    }
}

/// Abre o painel do elemento selecionado.
pub fn open(ui: &AppWindow, s: &mut State) {
    show(ui, s, false);
}

fn show(ui: &AppWindow, s: &mut State, links: bool) {
    if s.running {
        return;
    }
    let Some(item) = s.editor.selected_item() else {
        return;
    };
    if !content::has_properties(item) {
        let text = s.lang.tr("Este elemento não tem propriedades.");
        ui.app().set_status(text.into());
        return;
    }
    let (id, has_links) = (item.id, !item.is_wire() && !item.is_graphic());
    ui.app()
        .set_props_title(content::title(s.lang, item).into());
    ui.app().set_props_has_links(has_links);
    s.props = Some(Panel {
        id,
        links: links && has_links,
        rows: Vec::new(),
        shifted: None,
        followers: None,
    });
    ui.app().set_props_top(0.0);
    rebuild(ui, s);
    ui.app().set_screen(0);
    ui.app().set_props_open(true);
    reveal(ui, s);
}

/// Volta a encher o painel.
pub fn rebuild(ui: &AppWindow, s: &mut State) {
    let Some(links) = s.props.as_ref().map(|p| p.links) else {
        return;
    };
    let rows = current_rows(s, links);
    ui.app().set_props_links(links);
    ui.app().set_props_rows(ModelRc::new(VecModel::from(
        rows.iter().map(to_slint).collect::<Vec<_>>(),
    )));
    header(ui, s);
    if let Some(panel) = &mut s.props {
        panel.rows = rows;
    }
}

fn header(ui: &AppWindow, s: &State) {
    if let Some(item) = s.editor.selected_item() {
        ui.app()
            .set_props_place(content::place(&s.editor, item).into());
        ui.app().set_props_tag(item.tag.trim().into());
    }
}

/// Anda com a folha, se o elemento estiver tapado pelo painel ou fora do ecrã.
fn reveal(ui: &AppWindow, s: &mut State) {
    const EDGE: f32 = 24.0;
    let Some(item) = s.editor.selected_item() else {
        return;
    };
    let (x1, y1, x2, y2) = item_bounds(item);
    let before = s.view;
    let x = (x1 + x2) as f32 / 2.0 * before.zoom + before.pan_x;
    let y = (y1 + y2) as f32 / 2.0 * before.zoom + before.pan_y;
    let half = (x2 - x1) as f32 / 2.0 * before.zoom;
    let w = ui.get_sheet_width() - ui.app().get_props_cover();
    let h = ui.get_sheet_height();
    if w <= 2.0 * EDGE || h <= 2.0 * EDGE {
        return;
    }
    let side = (half + EDGE).min(w / 2.0);
    let dx = x.clamp(side, w - side) - x;
    let dy = y.clamp(EDGE, h - EDGE) - y;
    if dx == 0.0 && dy == 0.0 {
        return;
    }
    s.view.pan_by(dx, dy);
    if let Some(panel) = &mut s.props {
        panel.shifted = Some((s.view, before));
    }
    show_view(ui, s.view);
    redraw(ui, s, false);
}

/// Fecha o painel e, se foi ele que mexeu na folha, põe-na onde estava.
pub fn close(ui: &AppWindow, s: &mut State) {
    let Some(panel) = s.props.take() else {
        return;
    };
    ui.app().set_props_open(false);
    if let Some((after, before)) = panel.shifted {
        if s.view == after {
            s.view = before;
            show_view(ui, s.view);
            redraw(ui, s, false);
        }
    }
    // Um texto vazio não se vê nem se consegue selecionar.
    let empty =
        |i: &rustsimu_core::model::SchematicItem| i.tipo == 8 && i.trailing_str.trim().is_empty();
    if s.editor.item(panel.id).is_some_and(empty) {
        s.editor
            .edit(|doc| doc.items.retain(|i| i.id != panel.id || !empty(i)));
        s.editor.select(None);
        edited(ui, s);
    }
}

pub fn pick_tab(ui: &AppWindow, s: &mut State, links: bool) {
    if let Some(panel) = &mut s.props {
        panel.links = links;
        ui.app().set_props_top(0.0);
        rebuild(ui, s);
    }
}

/// Escreveu-se num campo: muda logo na folha, e tudo o que se escreve seguido no mesmo
/// campo desfaz-se de uma vez.
pub fn typed(ui: &AppWindow, s: &mut State, index: usize, second: bool, text: String) {
    let Some(panel) = &s.props else {
        return;
    };
    let field = match panel.rows.get(index) {
        Some(Row::Text(field)) => field,
        Some(Row::Pair(_, field)) if second => field,
        Some(Row::Pair(field, _)) => field,
        _ => return,
    };
    let (id, input) = (panel.id, field.input);
    let Some(item) = s.editor.item(id) else {
        return;
    };
    if let Input::Part(column) = input {
        if let Some(key) = content::part_key(&s.editor, item) {
            let parts = &mut s.editor.parts;
            parts.entry_mut(&key).set(column, text.trim().to_string());
            parts.prune();
            s.editor.modified = true;
            refresh_edit(ui, s);
        }
        return;
    }
    let key = format!("{id} {input:?}");
    if input == Input::WireNumber {
        let page = s.editor.active;
        s.editor.edit_pages_merged(&key, |pages| {
            numbering::rename(pages, page, id, &text);
        });
        edited(ui, s);
        update_others(ui, s, index);
        return;
    }
    let Some(change) = content::change_for(input, item, text) else {
        return;
    };
    // O primeiro número que se dá a um tubo mostra-se logo.
    let first_number = input == Input::Tag && item.is_wire() && item.tag.trim().is_empty();
    let wire = item.is_wire();
    if let properties::Change::Tag(tag) = &change {
        if !wire && rename_sensor(s, &key, id, tag) {
            edited(ui, s);
            update_others(ui, s, index);
            return;
        }
    }
    if let properties::Change::Cable(change) = &change {
        s.editor.change_cable(id, change, Some(&key));
        edited(ui, s);
        update_others(ui, s, index);
        return;
    }
    let wires = s.editor.wires_with(id);
    s.editor.edit_merged(&key, |doc| {
        if let properties::Change::Wire(change) = change {
            // O comprimento é de cada fio; a secção pode ser de todos os escolhidos.
            let ids = match &change {
                WireChange::Length(_) => vec![id],
                _ => wires,
            };
            numbering::change(&mut doc.items, &ids, &change);
        } else if let Some(item) = doc.items.iter_mut().find(|i| i.id == id) {
            properties::apply(item, change);
            if first_number && !item.tag.trim().is_empty() {
                item.show_tag = 1;
            }
        }
    });
    edited(ui, s);
    update_others(ui, s, index);
}

/// Muda o nome de um sensor na peça que mede e nas partes elétricas que leem dela. `false` se não
/// há nenhuma.
fn rename_sensor(s: &mut State, key: &str, id: i32, tag: &str) -> bool {
    let page = s.editor.active;
    let Some(panel) = &mut s.props else {
        return false;
    };
    // A meio da escrita a TAG pode ser a de outra peça: as partes são as de antes de começar.
    let units = (panel.followers).get_or_insert_with(|| followers(&s.editor.pages, page, id));
    if units.is_empty() {
        return false;
    }
    s.editor.edit_pages_merged(key, |pages| {
        if let Some(item) = pages[page].doc.items.iter_mut().find(|i| i.id == id) {
            item.tag = tag.to_string();
        }
        follow(pages, units, tag);
    });
    true
}

/// Atualiza as linhas que mudaram, menos aquela onde se está a escrever: trocá-la tirava
/// o teclado.
fn update_others(ui: &AppWindow, s: &mut State, typing: usize) {
    let Some(links) = s.props.as_ref().map(|p| p.links) else {
        return;
    };
    let rows = current_rows(s, links);
    header(ui, s);
    let shown = ui.app().get_props_rows();
    let Some(panel) = &mut s.props else {
        return;
    };
    if rows.len() != panel.rows.len() {
        return;
    }
    for (i, (new, old)) in rows.iter().zip(&panel.rows).enumerate() {
        if i != typing && new != old {
            shown.set_row_data(i, to_slint(new));
        }
    }
    panel.rows = rows;
}

/// Tocou-se numa caixa, numa opção ou numa ligação.
pub fn chosen(ui: &AppWindow, s: &mut State, index: usize, choice: usize) {
    let Some(panel) = &s.props else {
        return;
    };
    let act = match panel.rows.get(index) {
        Some(Row::Check { change, .. }) => Act::Change(change.clone()),
        Some(Row::Choices { choices, .. } | Row::Stepper { choices, .. }) => {
            match choices.get(choice) {
                Some(choice) => Act::Change(choice.change.clone()),
                None => return,
            }
        }
        Some(Row::Bands(bands)) => match bands.iter().flat_map(|b| &b.choices).nth(choice) {
            Some(choice) => Act::Change(choice.change.clone()),
            None => return,
        },
        Some(Row::Actions { actions, .. }) => match actions.get(choice) {
            Some((_, act)) => act.clone(),
            None => return,
        },
        Some(Row::Link { page, id, .. }) => Act::Go(*page, *id),
        _ => return,
    };
    let id = panel.id;
    match act {
        Act::Change(properties::Change::Cable(change)) => {
            s.editor.change_cable(id, &change, None);
            edited(ui, s);
            rebuild(ui, s);
        }
        Act::Change(properties::Change::Symbol(symbol)) => {
            let to = symbol.as_deref().and_then(libraries::known);
            s.editor.edit(|doc| {
                libraries::redraw(doc, id, to);
            });
            edited(ui, s);
            rebuild(ui, s);
        }
        Act::Change(change) => {
            if let properties::Change::Color(rgb @ 1..) = change {
                s.editor.fill_color = rgb;
            }
            let wires = s.editor.wires_with(id);
            s.editor.edit(|doc| {
                if let properties::Change::Wire(change) = change {
                    numbering::change(&mut doc.items, &wires, &change);
                } else if let Some(item) = doc.items.iter_mut().find(|i| i.id == id) {
                    properties::apply(item, change);
                }
            });
            edited(ui, s);
            rebuild(ui, s);
        }
        Act::Go(page, id) => go(ui, s, page, id),
        Act::Article(ArticleAct::Choose) => articles::choose_for(ui, s, id),
        Act::Article(ArticleAct::Keep) => articles::keep_device(ui, s, id),
        Act::Article(ArticleAct::Remove) => articles::unassign(ui, s, id),
        Act::Renumber(strip) => {
            let changed = s.editor.edit_pages(|pages| match &strip {
                Some(tag) => xref::renumber_strip(tag, pages),
                None => xref::renumber_all_strips(pages),
            });
            let lang = s.lang;
            let text = match (&strip, changed) {
                (_, false) => lang.tr("Os bornes já estavam numerados.").to_string(),
                (Some(tag), true) => {
                    lang.format("Régua de bornes '{}' renumerada sequencialmente.", &[tag])
                }
                (None, true) => lang
                    .tr("Todas as réguas de bornes do projeto foram renumeradas sequencialmente.")
                    .to_string(),
            };
            if changed {
                edited(ui, s);
                rebuild(ui, s);
            }
            ui.app().set_status(text.into());
        }
    }
}

/// Seleciona outra peça, noutra folha se for preciso, sem abrir o painel.
pub fn select(ui: &AppWindow, s: &mut State, page: usize, id: i32) {
    s.props = None;
    ui.app().set_props_open(false);
    if page != s.editor.active {
        show_page(ui, s, page);
    }
    s.editor.select(Some(id));
    refresh_edit(ui, s);
}

/// Mostra as ligações de outra peça, noutra folha se for preciso.
pub fn go(ui: &AppWindow, s: &mut State, page: usize, id: i32) {
    select(ui, s, page, id);
    show(ui, s, true);
    if s.props.is_none() {
        ui.app().set_props_open(false);
    }
}

/// Fecha o painel se já não é do que está selecionado.
pub fn follow_selection(ui: &AppWindow, s: &mut State) {
    if s.props
        .as_ref()
        .is_some_and(|p| s.editor.selected != Some(p.id))
    {
        close(ui, s);
    }
}

/// Liga o painel das propriedades.
pub(crate) fn connect(ui: &AppWindow, link: &Link) {
    on!(ui.app(), link, on_edit_selected, |ui, s| open(ui, s));
    on!(ui.app(), link, on_props_close, |ui, s| close(ui, s));
    on!(ui.app(), link, on_props_tab, |ui, s, links| pick_tab(
        ui, s, links
    ));
    on!(ui.app(), link, on_props_typed, |ui, s, i, second, text| {
        typed(ui, s, i as usize, second, text.into())
    });
    on!(ui.app(), link, on_props_accepted, |ui, s| rebuild(ui, s));
    on!(ui.app(), link, on_props_chosen, |ui, s, i, choice| chosen(
        ui,
        s,
        i as usize,
        choice as usize
    ));
}
