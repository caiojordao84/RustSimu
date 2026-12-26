//! Os modelos em ficheiro: abrir, guardar, apagar e entregar.

use std::path::Path;
use std::sync::Arc;

use slint::ComponentHandle;

use super::fields::Entry;
use super::show::refresh;
use super::{chosen, list, name_of, say};
use crate::app::state::State;
use crate::sheet::edit::edited;
use crate::sheet::screens;
use crate::{AppWindow, Blocks};
use rustsimu_core::model::title_block::{Logo, Template};
use rustsimu_core::model::ProjectPage;
use rustsimu_core::sheet::title_block::{self, gallery, write_template};

/// Um ficheiro que se pediu ao utilizador.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Picking {
    Template,
    Logo,
}

pub(super) fn delete(ui: &AppWindow, s: &mut State) {
    ui.global::<Blocks>().set_deleting(false);
    let Some(Entry::Own(t)) = chosen(ui, s) else {
        return;
    };
    let text = match s.blocks.shelf.delete(&t.name) {
        Ok(()) => s.lang.format(
            "“{}” excluído. As folhas que o usam continuam com ele.",
            &[&t.name],
        ),
        Err(e) => e.text_in(s.lang),
    };
    list(ui, s, None);
    say(ui, text);
}

/// O modelo escolhido num ficheiro, para onde o utilizador disser.
pub(super) fn hand_over(ui: &AppWindow, s: &mut State) {
    let Some(entry) = chosen(ui, s) else {
        return;
    };
    let Some(template) = entry.template() else {
        return;
    };
    say(ui, "");
    let name = name_of(s.lang, template);
    let template = template.localized(s.lang, name.clone());
    #[cfg(not(target_os = "android"))]
    if !s.folders.device && s.folders.private.is_some() {
        return crate::app::desktop::save_title_block(ui, s.lang, name, template);
    }
    let lang = s.lang;
    let file = format!("{}.toml", name.replace(['/', '\\', ':'], "-"));
    screens::hand_over(ui, s, &file, |path| {
        write_template(path, &template).map_err(|e| e.text_in(lang))
    });
}

pub(super) fn pick_file(ui: &AppWindow, s: &mut State, what: Picking) {
    say(ui, "");
    s.blocks.picking = Some(what);
    #[cfg(not(target_os = "android"))]
    if !s.folders.device {
        return crate::app::desktop::pick_title_block(ui, s.lang, what == Picking::Logo);
    }
    s.shelf.forget_picking();
    s.picking_sheet_image = false;
    ui.app().invoke_pick_file();
}

/// O ficheiro que o seletor do Android devolveu foi pedido por estas janelas? Se foi, usa-se
/// (`None`: não se conseguiu ler).
pub fn received(ui: &AppWindow, s: &mut State, path: Option<&Path>) -> bool {
    let g = ui.global::<Blocks>();
    let open = g.get_open() || g.get_editing();
    if !s.folders.device || !open || s.blocks.picking.is_none() {
        return false;
    }
    match path {
        Some(path) => file_picked(ui, s, path),
        None => s.blocks.picking = None,
    }
    true
}

pub(super) fn file_picked(ui: &AppWindow, s: &mut State, path: &Path) {
    match s.blocks.picking.take() {
        Some(Picking::Template) => {
            let done = s.blocks.shelf.import(path);
            match done {
                Ok(t) => {
                    list(ui, s, Some(&t.name));
                    say(ui, s.lang.format("Modelo importado: {}", &[&t.name]));
                }
                Err(e) => say(ui, e.text_in(s.lang)),
            }
        }
        Some(Picking::Logo) => {
            let lang = s.lang;
            let Some(open) = &mut s.blocks.open else {
                return;
            };
            match Logo::read(path) {
                Ok(logo) => {
                    open.editor.add_logo(logo);
                    open.message.clear();
                }
                Err(e) => open.message = e.text_in(lang),
            }
            refresh(ui, s, None);
        }
        None => {}
    }
}

/// Um nome que nem o utilizador nem o programa usam.
pub(super) fn free_name(s: &State, name: &str) -> String {
    let ours = gallery();
    let taken =
        |n: &str| s.blocks.shelf.get(n).is_some() || ours.iter().any(|t| s.lang.tr(&t.name) == n);
    if !taken(name) {
        return name.to_string();
    }
    (2..)
        .map(|n| format!("{name} ({n})"))
        .find(|n| !taken(n))
        .unwrap_or_default()
}

/// Salva o modelo na pasta do utilizador e passa-o às folhas. Diz se conseguiu.
pub(super) fn save(ui: &AppWindow, s: &mut State) -> bool {
    let lang = s.lang;
    let Some(open) = &mut s.blocks.open else {
        return false;
    };
    let mut template = open.editor.template().clone();
    template.name = template.name.trim().to_string();
    let taken = template.name != open.known_as && s.blocks.shelf.get(&template.name).is_some();
    let problem = match template.name.as_str() {
        "" => Some("Dê um nome ao modelo antes de salvar."),
        _ if taken => Some("Já existe um modelo com este nome."),
        _ => None,
    };
    if let Some(problem) = problem {
        open.message = lang.tr(problem).to_string();
        refresh(ui, s, None);
        return false;
    }
    let saved = match s.blocks.shelf.save(template, &open.known_as) {
        Ok(saved) => saved,
        Err(e) => {
            open.message = e.text_in(lang);
            refresh(ui, s, None);
            return false;
        }
    };
    open.editor.mark_saved();
    open.known_as.clone_from(&saved.name);
    open.fresh = false;
    let (scope, original) = (open.scope, open.original.replace(saved.clone()));
    let count = hand_out(ui, s, &saved, original.as_deref(), scope);
    if let Some(open) = &mut s.blocks.open {
        open.message = match count {
            0 => lang.tr("Modelo salvo.").to_string(),
            n => lang.format("Modelo salvo. Folhas com ele: {}", &[&n]),
        };
    }
    refresh(ui, s, None);
    true
}

/// O modelo salvo passa a ser o das folhas que tinham o antigo e das que o `scope` disser.
/// Devolve quantas folhas o têm.
fn hand_out(
    ui: &AppWindow,
    s: &mut State,
    saved: &Arc<Template>,
    original: Option<&Template>,
    scope: i32,
) -> usize {
    let active = s.editor.active;
    let entry = Entry::Own(saved.clone());
    let changed = s.editor.edit_pages(|pages| {
        let mut changed = false;
        for (i, page) in pages.iter_mut().enumerate() {
            let doc = &mut page.doc;
            let design = doc.title_block.design.as_ref().and_then(|d| d.template());
            let had = design
                .zip(original)
                .is_some_and(|(d, o)| d.name == o.name && d.same_design(o));
            if scope == 1 || (scope == 0 && i == active) {
                changed |= entry.give(doc);
            } else if had && design.is_some_and(|d| **d != **saved) {
                // Uma folha sem legenda à vista continua sem ela.
                let style = doc.settings.cajetin_style();
                title_block::set(doc, style, Some(saved.clone()));
                doc.settings.set_cajetin_style(style);
                changed = true;
            }
        }
        changed
    });
    if changed {
        s.editor.modified = true;
        edited(ui, s);
    }
    let has = |p: &&ProjectPage| entry.is_of(&p.doc);
    s.editor.pages.iter().filter(has).count()
}
