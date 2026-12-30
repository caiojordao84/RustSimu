//! Ajuda: a lista dos atalhos, o guia do editor de símbolos e "Sobre o RustSimu". A lista é a
//! do núcleo (`rustsimu_core::text::help`); no tablet e no telemóvel começa pelos
//! gestos dos dedos e não mostra o rato. Com um editor aberto (o de símbolos ou o de legendas),
//! são os dele.

use crate::app::link::{on, Link};
use rustsimu_core::base::disk::OnDisk as _;
use std::path::Path;
use std::rc::Rc;

use slint::{ComponentHandle, ModelRc, VecModel};

use crate::app::state::State;
use crate::sheet::screens;
use crate::windows::{guide, symbol_editor};
use crate::{AppWindow, Blocks, Drawing, HelpRow};
use rustsimu_core::text::help::{
    self, ShortcutSection, BLOCKS, BLOCKS_TOUCH, DRAWING, DRAWING_TOUCH, SHORTCUTS, TOUCH,
};
use rustsimu_core::text::i18n::AppLanguage;

/// De que se mostram os atalhos: o que está aberto.
#[derive(Debug, Clone, Copy, PartialEq)]
enum About {
    Sheet,
    Symbol,
    TitleBlock,
}

fn rows(lang: AppLanguage, desktop: bool, browser: bool, about: About) -> Vec<HelpRow> {
    let (touch, keys): (_, &[ShortcutSection]) = match about {
        About::Sheet => (&TOUCH, &SHORTCUTS),
        About::Symbol => (&DRAWING_TOUCH, &DRAWING),
        About::TitleBlock => (&BLOCKS_TOUCH, &BLOCKS),
    };
    let mut sections: Vec<&ShortcutSection> = Vec::new();
    if !desktop {
        sections.push(touch);
    }
    sections.extend(keys.iter().filter(|sec| desktop || sec.title != "Mouse"));
    let mut rows = Vec::new();
    for sec in sections {
        rows.push(HelpRow {
            heading: true,
            keys: "".into(),
            text: lang.tr(sec.title).to_uppercase().into(),
        });
        // A procura fica com a edição, a seguir à área de transferência.
        let extra = (about == About::Sheet && sec.title == "Arquivo e área de transferência")
            .then_some([&help::XREF_SEARCH, &help::PROJECT_CHECK, &help::SHEET_TREE]);
        for item in sec.items.iter().chain(extra.into_iter().flatten()) {
            let keys = match browser {
                true => help::in_browser(item.keys),
                false => item.keys,
            };
            rows.push(HelpRow {
                heading: false,
                keys: lang.tr(keys).into(),
                text: lang.tr(item.action).into(),
            });
        }
    }
    rows
}

/// Parte a lista em duas colunas de altura parecida, sem separar um grupo.
fn columns(mut rows: Vec<HelpRow>) -> (Vec<HelpRow>, Vec<HelpRow>) {
    let half = rows.len() / 2;
    let cut = (1..rows.len())
        .filter(|&i| rows[i].heading)
        .min_by_key(|i| i.abs_diff(half))
        .unwrap_or(rows.len());
    let second = rows.split_off(cut);
    (rows, second)
}

pub fn open_help(ui: &AppWindow, s: &State) {
    let about = match s.drawing.is_open() {
        true => About::Symbol,
        false if ui.global::<Blocks>().get_editing() => About::TitleBlock,
        false => About::Sheet,
    };
    let (first, second) = columns(rows(
        s.lang,
        ui.app().get_desktop(),
        s.folders.browser,
        about,
    ));
    let model = |rows| ModelRc::from(Rc::new(VecModel::from(rows)));
    ui.app().set_help_rows(model(first));
    ui.app().set_help_more_rows(model(second));
    ui.app().set_help_open(true);
}

pub fn open_about(ui: &AppWindow, s: &State) {
    let lang = s.lang;
    let lines: Vec<slint::SharedString> = [
        help::ABOUT_TAGLINE,
        help::ABOUT_HEADING,
        help::ABOUT_FEATURES,
    ]
    .iter()
    .map(|key| lang.tr(key).into())
    .chain([help::version_line(lang, env!("CARGO_PKG_VERSION")).into()])
    .collect();
    ui.app()
        .set_about_lines(ModelRc::from(Rc::new(VecModel::from(lines))));
    ui.app().set_about_open(true);
}

/// Faz o guia na língua da aplicação e abre-o no leitor de PDF; num telemóvel, pergunta onde o
/// guardar.
pub fn open_guide(ui: &AppWindow, s: &mut State) {
    let lang = s.lang;
    let name = rustsimu_core::library::libraries::slug(lang.tr("Guia do editor de símbolos"));
    let path = screens::export_dir(s).join(format!("{name}.pdf"));
    say(ui, s, lang.tr("Preparando o guia…").to_string());
    let weak = ui.as_weak();
    crate::app::background(move || {
        let write = |bytes: Vec<u8>| {
            if let Some(dir) = path.parent() {
                rustsimu_core::base::disk::create_dir_all(dir)?;
            }
            rustsimu_core::base::paths::atomic_write(&path, bytes)
        };
        let error = match guide::pdf(lang).and_then(write) {
            // Aberto num leitor que não o larga, serve o que lá está.
            Err(e) if !path.is_document() => e.text_in(lang),
            _ => String::new(),
        };
        let path = path.to_string_lossy().into_owned();
        let _ = weak.upgrade_in_event_loop(move |ui| {
            let g = ui.global::<Drawing>();
            g.invoke_guide_ready(path.into(), error.into());
        });
    });
}

/// O guia está escrito em `path`, ou não se conseguiu e `error` diz porquê.
pub fn guide_ready(ui: &AppWindow, s: &mut State, path: &str, error: &str) {
    let lang = s.lang;
    if !error.is_empty() {
        let text = lang.format("Não foi possível fazer o guia: {}", &[&error]);
        return say(ui, s, text);
    }
    if s.folders.device {
        say(ui, s, String::new());
        return screens::delivered(ui, s, path.into(), Ok(()));
    }
    let shown = s.shown(Path::new(path));
    let text = match read(Path::new(path)) {
        true => lang.format("Guia aberto no leitor de PDF: {}", &[&shown]),
        false => lang.format("Salvo em {}", &[&shown]),
    };
    say(ui, s, text);
}

#[cfg(not(target_os = "android"))]
fn read(path: &Path) -> bool {
    crate::app::desktop::open_document(path).is_ok()
}

#[cfg(target_os = "android")]
fn read(_: &Path) -> bool {
    false
}

/// Diz o que se passa onde se está a olhar: no editor ou na barra da folha.
fn say(ui: &AppWindow, s: &mut State, text: String) {
    if !symbol_editor::notice(ui, s, &text) {
        ui.app().set_status(text.into());
    }
}

/// Liga a janela.
pub(crate) fn connect(ui: &AppWindow, link: &Link) {
    on!(ui.app(), link, on_help_dialog, |ui, s| open_help(ui, s));
    on!(ui.app(), link, on_about_dialog, |ui, s| open_about(ui, s));
}

#[cfg(test)]
mod tests;
