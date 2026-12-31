//! A biblioteca de peças: escolher, arrastar para a folha e repetir.

use slint::Model;

use super::model;
use crate::app::state::{is_tube, Last, State};
use crate::sheet::catalog::Row;
use crate::sheet::edit::refresh_edit;
use crate::sheet::editor::Tool;
use crate::{AppWindow, Chip, LibraryRow, WirePiece};
use rustsimu_core::editing::Shape;
use rustsimu_core::library;
use rustsimu_core::library::articles::{Article, OnSheet};
use rustsimu_core::model::{FERRAMENTA_3F, FERRAMENTA_3F_N, FERRAMENTA_TUBO_OLEO, SINAL, TUBO};

const WIRES: [(&str, i32); 8] = [
    ("Fase", 4000),
    ("Neutro", 4009),
    ("Terra", 4010),
    ("CC+", 4003),
    ("CC−", 4004),
    ("3F", FERRAMENTA_3F),
    ("3F+N", FERRAMENTA_3F_N),
    ("Sinal", SINAL),
];
const TUBES: [(&str, i32); 2] = [("Ar", TUBO), ("Óleo", FERRAMENTA_TUBO_OLEO)];

pub fn refresh_library(ui: &AppWindow, s: &mut State) {
    let rows = (s.catalog).rows_with(s.lang, &s.shelf.catalog, &s.symbols.libraries);
    let circuits = s.circuits.entries(s.lang);
    let rows = s.catalog.with_circuits(rows, s.lang, circuits);
    let dark = s.look.dark;
    let desktop = !s.folders.device;
    let shown = rows.iter().map(|row| match row {
        Row::Group { name, count, open }
        | Row::Library {
            name, count, open, ..
        } => LibraryRow {
            kind: 0,
            name: name.into(),
            count: *count as i32,
            open: *open,
            ..Default::default()
        },
        Row::Part { name, part, note } => LibraryRow {
            kind: 1,
            name: name.into(),
            note: note.into(),
            icon: s.catalog.icon(part, dark),
            // No computador, ao passar o rato: a peça a preto num cartão branco.
            preview: if desktop {
                s.catalog.icon(part, false)
            } else {
                Default::default()
            },
            ..Default::default()
        },
        Row::Article { name, note, on, .. } => LibraryRow {
            kind: 1,
            name: name.into(),
            note: note.into(),
            icon: crate::windows::articles::icon(&mut s.catalog, on, dark),
            preview: if desktop {
                crate::windows::articles::icon(&mut s.catalog, on, false)
            } else {
                Default::default()
            },
            ..Default::default()
        },
        Row::Circuit { entry, note } => {
            let (icon, preview) = crate::windows::circuits::icons(ui, s, &entry.ready, desktop);
            LibraryRow {
                kind: 1,
                name: entry.name().into(),
                note: note.into(),
                icon,
                preview,
                ..Default::default()
            }
        }
        Row::Note(text) => LibraryRow {
            kind: 2,
            name: text.into(),
            ..Default::default()
        },
    });
    ui.app().set_library_rows(model(shown.collect()));
    ui.app().set_library_domain(s.catalog.domain.into());
    s.library_rows = rows;
    show_held(ui, s);
}

/// Destaca na lista a peça que se está a pôr na folha.
fn show_held(ui: &AppWindow, s: &State) {
    let e = &s.editor;
    let held = match (&e.tool, &e.article) {
        (Tool::Place(_) | Tool::Shape(Shape::Cable), Some(article)) => (s.library_rows.iter())
            .position(|r| matches!(r, Row::Article { id, .. } if *id == article.id)),
        (Tool::Place(held), None) => (s.library_rows.iter())
            .position(|r| matches!(r, Row::Part { part, .. } if part == held)),
        (Tool::Circuit(held), _) => (s.library_rows.iter()).position(|r| {
            matches!(r, Row::Circuit { entry, .. } if std::sync::Arc::ptr_eq(&entry.ready, &held.circuit))
        }),
        _ => None,
    };
    ui.app().set_library_held(held.map_or(-1, |i| i as i32));
}

/// Toque numa linha: abre ou fecha o grupo, ou pega na peça para a pôr na folha.
pub fn pick_row(ui: &AppWindow, s: &mut State, index: usize) {
    match s.library_rows.get(index).cloned() {
        Some(
            Row::Group { name, open, .. }
            | Row::Library {
                group: name, open, ..
            },
        ) => {
            s.catalog.open = (!open).then_some(name);
            refresh_library(ui, s);
        }
        Some(Row::Part { name, part, .. }) => hold(ui, s, &name, OnSheet::Part(part), None),
        Some(Row::Article { id, on, .. }) => {
            if let Some(article) = s.shelf.catalog.get(id).cloned() {
                hold(ui, s, &article.name(), on, Some(article));
            }
        }
        Some(Row::Circuit { entry, .. }) => crate::windows::circuits::pick(ui, s, &entry.ready),
        _ => {}
    }
}

/// Mostra onde a peça ou o bloco de `tool` vai cair em `(x, y)` da folha, e os fios que vai
/// trazer.
pub fn show_landing(ui: &AppWindow, s: &mut State, tool: &Tool, x: f32, y: f32) {
    let (wx, wy) = s.view.to_world(x, y);
    // Só muda quando se passa a outro ponto da grelha.
    let at = s.editor.grid_point(wx, wy);
    if s.landing.replace(at) == Some(at) {
        return;
    }
    let landing = s.editor.preview(tool, wx, wy);
    if let (Tool::Circuit(held), Some(landing)) = (tool, &landing) {
        crate::windows::circuits::show_ghost(ui, s, held, (landing.area.0, landing.area.1));
    }
    let (area, wires) = landing.map_or((None, Vec::new()), |l| (Some(l.area), l.wires));
    let boxes = area.into_iter().map(|(x1, y1, x2, y2)| WirePiece {
        x1: x1 as f32,
        y1: y1 as f32,
        x2: x2 as f32,
        y2: y2 as f32,
    });
    ui.app().set_landing(model(boxes.collect()));
    crate::sheet::edit::show_wire(ui, s, wires);
}

/// Apaga o que [`show_landing`] mostrou; os fios em prévia são apagados por quem chama.
pub fn hide_landing(ui: &AppWindow, s: &mut State) {
    if s.landing.take().is_some() {
        ui.app().set_landing(Default::default());
        crate::windows::circuits::hide_ghost(ui);
    }
}

/// A peça saiu da folha sem ser largada.
pub fn leave_landing(ui: &AppWindow, s: &mut State) {
    if s.landing.is_some() {
        hide_landing(ui, s);
        crate::sheet::edit::show_wire(ui, s, Vec::new());
    }
}

/// A peça da linha `index` está a ser arrastada por cima da folha, em `(x, y)`.
pub fn drag_part(ui: &AppWindow, s: &mut State, index: usize, x: f32, y: f32) {
    if s.running {
        return;
    }
    let tool = match s.library_rows.get(index).cloned() {
        Some(
            Row::Part { part, .. }
            | Row::Article {
                on: OnSheet::Part(part),
                ..
            },
        ) => Tool::Place(part),
        Some(Row::Circuit { entry, .. }) => crate::windows::circuits::tool(s, &entry.ready),
        _ => return,
    };
    show_landing(ui, s, &tool, x, y);
}

/// A peça da linha `index` foi arrastada da biblioteca e largada em `(x, y)` da folha.
pub fn drop_part(ui: &AppWindow, s: &mut State, index: usize, x: f32, y: f32) {
    if s.running {
        return;
    }
    let row = s.library_rows.get(index);
    if matches!(row, None | Some(Row::Group { .. } | Row::Library { .. })) {
        return;
    }
    pick_row(ui, s, index);
    // Um cabo desenha-se de um lado ao outro dos fios: fica na mão.
    if !matches!(s.editor.tool, Tool::Place(_) | Tool::Circuit(_)) {
        return;
    }
    let (wx, wy) = s.view.to_world(x, y);
    let circuit = held_circuit(s);
    if s.editor.tap(wx, wy, 3.0) == crate::sheet::editor::Tapped::Changed {
        // Uma folha a ser desenhada não volta a ajustar-se sozinha.
        s.moved = true;
        crate::sheet::edit::edited(ui, s);
        if let Some(name) = circuit {
            crate::windows::circuits::placed(ui, s, &name);
        }
    }
}

/// O nome do bloco pronto que se está a pôr na folha.
pub fn held_circuit(s: &State) -> Option<String> {
    match &s.editor.tool {
        Tool::Circuit(held) => Some(held.circuit.card.name.clone()),
        _ => None,
    }
}

pub fn pick_used(ui: &AppWindow, s: &mut State, index: usize) {
    if let Some((name, part)) = s.used.get(index).cloned() {
        hold(ui, s, &name, OnSheet::Part(part), None);
    }
}

/// Pega no que se vai pôr na folha, com o artigo do catálogo se o tiver.
pub(crate) fn hold(
    ui: &AppWindow,
    s: &mut State,
    name: &str,
    on: OnSheet,
    article: Option<Article>,
) {
    let tool = match &on {
        OnSheet::Part(part) => Tool::Place(part.clone()),
        OnSheet::Cable => Tool::Shape(Shape::Cable),
        OnSheet::Nothing => return,
    };
    let placed = matches!(on, OnSheet::Part(_));
    s.last_part = Some(Last::Part(name.to_string(), on, article.clone()));
    ui.app().set_has_last_part(true);
    s.editor.set_tool(tool);
    s.editor.article = article;
    ui.app().set_screen(0);
    refresh_edit(ui, s);
    if placed {
        let text = s.lang.format("Toque na folha para colocar: {}", &[&name]);
        ui.app().set_status(text.into());
    }
}

/// Inserir › Repetir a última peça (Enter): volta a pegar na última peça escolhida.
pub fn repeat_part(ui: &AppWindow, s: &mut State) {
    let (name, on, article) = match s.last_part.clone() {
        Some(Last::Part(name, on, article)) => (name, on, article),
        Some(Last::Circuit { held, fresh }) => {
            return crate::windows::circuits::repeat(ui, s, held, fresh)
        }
        None => return,
    };
    let placed = matches!(on, OnSheet::Part(_));
    hold(ui, s, &name, on, article);
    if !placed {
        return;
    }
    let text = s
        .lang
        .format("Última peça: {}. Clique na folha para inserir.", &[&name]);
    ui.app().set_status(text.into());
}

/// Peças mais usadas no projeto, para as repetir sem procurar.
pub fn refresh_used(ui: &AppWindow, s: &mut State) {
    let used = library::used_in_project(s.lang, s.editor.pages.iter().map(|p| &p.doc));
    s.used = used;
    refresh_chips(ui, s);
}

fn used_chips(s: &mut State) -> Vec<Chip> {
    let (dark, device) = (s.look.dark, s.folders.device);
    s.used
        .iter()
        .map(|(name, part)| {
            // Nomes compridos cortam-se: a pastilha é um atalho, não a descrição.
            let text = if name.chars().count() > 22 {
                let start: String = name.chars().take(21).collect();
                format!("{}…", start.trim_end())
            } else {
                name.clone()
            };
            Chip {
                text: text.into(),
                on: matches!(&s.editor.tool, Tool::Place(p) if p == part),
                name: name.into(),
                // Nos aparelhos mostra-se o nome: não há rato para o ver.
                icon: if device {
                    Default::default()
                } else {
                    s.catalog.icon(part, dark)
                },
            }
        })
        .collect()
}

/// As peças usadas na biblioteca e a linha por baixo das ferramentas: os tipos de fio ou de
/// tubo, ou as peças usadas.
pub fn refresh_chips(ui: &AppWindow, s: &mut State) {
    show_held(ui, s);
    let used = used_chips(s);
    if !ui.app().get_used_parts().iter().eq(used.iter().cloned()) {
        ui.app().set_used_parts(model(used.clone()));
    }
    let (title, chips) = match s.editor.tool {
        Tool::Wire(tipo) => {
            let kinds = if is_tube(tipo) { &TUBES[..] } else { &WIRES };
            let chips = kinds.iter().map(|(name, kind)| Chip {
                text: s.lang.tr(name).into(),
                on: *kind == tipo,
                ..Default::default()
            });
            ("Tipo", chips.collect())
        }
        _ => ("Usadas", used),
    };
    ui.app()
        .set_chips_title(s.lang.tr(title).to_uppercase().into());
    // Só troca o que mudou: um modelo novo voltaria a linha ao princípio.
    if !ui.app().get_chips().iter().eq(chips.iter().cloned()) {
        ui.app().set_chips(model(chips));
    }
}

pub fn pick_chip(ui: &AppWindow, s: &mut State, index: usize) {
    let Tool::Wire(tipo) = s.editor.tool else {
        return pick_used(ui, s, index);
    };
    let kinds = if is_tube(tipo) { &TUBES[..] } else { &WIRES };
    if let Some((_, kind)) = kinds.get(index) {
        if is_tube(*kind) {
            s.tube_kind = *kind;
        } else {
            s.wire_kind = *kind;
        }
        s.editor.set_tool(Tool::Wire(*kind));
        refresh_edit(ui, s);
    }
}
