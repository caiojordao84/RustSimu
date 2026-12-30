//! Os projetos abertos ao mesmo tempo, cada um no seu separador.
//!
//! O que está à vista vive nos campos do [`State`]; os outros ficam aqui parados, com a folha, a
//! vista, o que se pode desfazer e a simulação como estavam. Trocar de separador troca os campos.

use crate::app::link::{on, Link};
use std::path::{Path, PathBuf};

use slint::{ComponentHandle, SharedString};

use crate::app::state::{Pending, State};
use crate::sheet::editor::{self, Editor};
use crate::sheet::{panel, View};
use crate::{AppWindow, ProjectTab, Projects};
use rustsimu_core::files::recovery::RecoverySession;
use rustsimu_core::model::ProjectDocument;

/// Um projeto aberto que não está à vista.
struct Parked {
    editor: Editor,
    file: Option<PathBuf>,
    name: String,
    spare: bool,
    running: bool,
    paused: bool,
    started_once: bool,
    sim_all_pages: bool,
    view: View,
    zoom_history: rustsimu_core::sheet::viewport::ZoomHistory,
    moved: bool,
    whole_sheet: bool,
    tree: crate::sheet::tree::Tree,
    recovery: Option<RecoverySession>,
}

/// Um separador; o do projeto à vista não tem nada parado.
struct Slot {
    id: u64,
    parked: Option<Box<Parked>>,
}

/// Os separadores, pela ordem em que estão no ecrã.
pub struct Desk {
    slots: Vec<Slot>,
    active: usize,
    next: u64,
    /// A sair do programa: projetos cujas alterações já se decidiu deitar fora.
    given_up: Vec<u64>,
}

impl Default for Desk {
    fn default() -> Self {
        Self {
            slots: vec![Slot {
                id: 0,
                parked: None,
            }],
            active: 0,
            next: 1,
            given_up: Vec::new(),
        }
    }
}

impl Desk {
    /// O projeto à vista, para uma janela do sistema saber de qual falava quando o utilizador
    /// escolher.
    pub fn current(&self) -> u64 {
        self.slots[self.active].id
    }

    pub fn active(&self) -> usize {
        self.active
    }

    fn position(&self, id: u64) -> Option<usize> {
        self.slots.iter().position(|slot| slot.id == id)
    }
}

/// Tira o projeto à vista dos campos do estado.
fn park(s: &mut State) -> Box<Parked> {
    s.settle();
    let mut empty = Editor::new(Vec::new(), 0, Default::default());
    empty.follow(&s.editor);
    Box::new(Parked {
        editor: std::mem::replace(&mut s.editor, empty),
        file: s.file.take(),
        name: std::mem::take(&mut s.name),
        spare: std::mem::take(&mut s.spare),
        running: std::mem::take(&mut s.running),
        paused: std::mem::take(&mut s.paused),
        started_once: std::mem::take(&mut s.started_once),
        sim_all_pages: s.sim_all_pages,
        view: s.view,
        zoom_history: std::mem::take(&mut s.zoom_history),
        moved: s.moved,
        whole_sheet: s.whole_sheet,
        tree: std::mem::take(&mut s.tree),
        recovery: s.recovery.take(),
    })
}

/// Põe um projeto parado nos campos do estado. As escolhas de quem desenha (os fios, a grelha, a
/// língua) valem para todos e ficam as de agora.
fn unpark(s: &mut State, project: Box<Parked>) {
    let p = *project;
    let before = std::mem::replace(&mut s.editor, p.editor);
    s.editor.follow(&before);
    s.file = p.file;
    s.name = p.name;
    s.spare = p.spare;
    s.running = p.running;
    s.paused = p.paused;
    s.started_once = p.started_once;
    s.sim_all_pages = p.sim_all_pages;
    s.view = p.view;
    s.zoom_history = p.zoom_history;
    s.moved = p.moved;
    s.whole_sheet = p.whole_sheet;
    s.tree = p.tree;
    s.recovery = p.recovery;
}

/// Acaba o que estava a meio no projeto à vista, antes de ele sair do ecrã.
fn leave(ui: &AppWindow, s: &mut State) {
    panel::close(ui, s);
    ui.app().set_drive_open(false);
    s.drive = None;
    crate::windows::meters::close(ui, s);
    s.release_held();
    s.editor.cancel();
    s.store_recovery();
}

/// Abre um projeto num separador novo, a seguir aos outros, ou no lugar do que está à vista se
/// ele é o exemplo de partida ou uma folha em branco em que não se mexeu.
pub fn add(
    ui: &AppWindow,
    s: &mut State,
    name: &str,
    file: Option<PathBuf>,
    project: ProjectDocument,
) {
    let take_place = s.spare && !s.editor.modified && s.file.is_none();
    leave(ui, s);
    if !take_place {
        let recovery = s.recovery.is_some();
        let parked = park(s);
        let desk = &mut s.desk;
        desk.slots[desk.active].parked = Some(parked);
        desk.slots.push(Slot {
            id: desk.next,
            parked: None,
        });
        desk.next += 1;
        desk.active = desk.slots.len() - 1;
        if recovery {
            s.recovery = s.another_session();
        }
    }
    s.stop();
    s.started_once = false;
    s.spare = false;
    s.sim_all_pages = true;
    s.moved = false;
    s.zoom_history = Default::default();
    s.tree = Default::default();
    let mut editor = Editor::new(project.pages, project.active_page_index, project.parts);
    editor.follow(&s.editor);
    editor.file_name = file
        .as_deref()
        .map(crate::app::files::file_name)
        .unwrap_or_default();
    s.editor = editor;
    s.file = file;
    s.name = name.to_string();
    shown(ui, s);
}

/// Um projeto com uma folha em branco. O nome leva um número se já há outro igual aberto.
pub fn add_blank(ui: &AppWindow, s: &mut State) {
    let lang = s.lang;
    let plain = lang.tr("Projeto novo").to_string();
    // Se o que está à vista ainda é uma folha em branco, fica, e abre-se outra ao lado.
    if !s.name.is_empty() && s.editor.pages.iter().all(|p| p.doc.items.is_empty()) {
        s.spare = false;
    }
    let taken: Vec<String> = names(s);
    let name = (1..)
        .map(|n| match n {
            1 => plain.clone(),
            n => format!("{plain} {n}"),
        })
        .find(|name| !taken.contains(name))
        .unwrap_or(plain);
    let project = ProjectDocument::new(vec![editor::blank_page(lang, 1)], 0);
    add(ui, s, &name, None, project);
    s.spare = true;
}

/// Mostra o projeto que passou a estar nos campos do estado, com a vista em que se deixou.
fn shown(ui: &AppWindow, s: &mut State) {
    s.drawing.forget_part();
    s.set_clock();
    s.look.simulation = s.running;
    ui.app().set_screen(0);
    ui.app().set_drive_open(false);
    ui.app().set_file_name(s.name.as_str().into());
    ui.app().set_sim_all_pages(s.sim_all_pages);
    let (moved, view, whole) = (s.moved, s.view, s.whole_sheet);
    crate::sheet::pages::page_changed(ui, s);
    s.whole_sheet = whole;
    if moved {
        s.view = view;
        s.fitted = true;
    }
    crate::sheet::simulation::after_sim_change(ui, s);
    crate::sheet::edit::edited(ui, s);
    refresh(ui, s);
}

/// Vai para o separador `index`.
pub fn show(ui: &AppWindow, s: &mut State, index: usize) {
    if index == s.desk.active {
        ui.app().set_screen(0);
        return;
    }
    if index >= s.desk.slots.len() {
        return;
    }
    leave(ui, s);
    let parked = park(s);
    let desk = &mut s.desk;
    desk.slots[desk.active].parked = Some(parked);
    desk.active = index;
    if let Some(next) = desk.slots[index].parked.take() {
        unpark(s, next);
    }
    shown(ui, s);
}

/// Volta ao projeto `id`, se ainda está aberto.
#[cfg(not(any(target_os = "android", target_arch = "wasm32")))]
pub fn show_id(ui: &AppWindow, s: &mut State, id: u64) -> bool {
    let Some(index) = s.desk.position(id) else {
        return false;
    };
    if index != s.desk.active {
        show(ui, s, index);
    }
    true
}

/// O projeto seguinte (`by` 1) ou o anterior (-1), à roda.
pub fn step(ui: &AppWindow, s: &mut State, by: i32) {
    let count = s.desk.slots.len() as i32;
    if count > 1 {
        let to = (s.desk.active as i32 + by).rem_euclid(count);
        show(ui, s, to as usize);
    }
}

/// O separador onde `path` já está aberto.
pub fn find(s: &State, path: &Path) -> Option<usize> {
    let real =
        |p: &Path| rustsimu_core::base::disk::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    let wanted = real(path);
    files(s).position(|file| file.is_some_and(|f| real(f) == wanted))
}

/// Fecha um separador, perguntando antes se tem alterações por salvar.
pub fn close(ui: &AppWindow, s: &mut State, index: usize) {
    let Some(slot) = s.desk.slots.get(index) else {
        return;
    };
    let modified = match &slot.parked {
        Some(p) => p.editor.modified,
        None => s.editor.modified,
    };
    if modified {
        // Vê-se de que projeto se está a falar.
        show(ui, s, index);
        ask(ui, s, Pending::Close(None));
    } else {
        remove(ui, s, index);
    }
}

fn ask(ui: &AppWindow, s: &mut State, then: Pending) {
    s.pending = Some(then);
    ui.app().set_unsaved_open(true);
}

/// Fecha o projeto à vista sem perguntar: salvou-se ou deitaram-se fora as alterações. Com `keep`
/// estavam a fechar-se todos menos esse, e segue-se o próximo.
pub fn close_current(ui: &AppWindow, s: &mut State, keep: Option<u64>) {
    s.editor.modified = false;
    remove(ui, s, s.desk.active);
    if let Some(index) = keep.and_then(|id| s.desk.position(id)) {
        close_others(ui, s, index);
    }
}

fn remove(ui: &AppWindow, s: &mut State, index: usize) {
    if index != s.desk.active {
        s.desk.slots.remove(index);
        if index < s.desk.active {
            s.desk.active -= 1;
        }
        return refresh(ui, s);
    }
    leave(ui, s);
    if s.desk.slots.len() == 1 {
        // Fica sempre um aberto: uma folha em branco, no mesmo lugar.
        s.file = None;
        s.name.clear();
        s.spare = true;
        return add_blank(ui, s);
    }
    s.desk.slots.remove(index);
    s.desk.active = index.min(s.desk.slots.len() - 1);
    let active = s.desk.active;
    if let Some(next) = s.desk.slots[active].parked.take() {
        unpark(s, next);
    }
    shown(ui, s);
}

/// Deixa aberto só o separador `index`; pergunta por cada um que tenha alterações.
pub fn close_others(ui: &AppWindow, s: &mut State, index: usize) {
    show(ui, s, index);
    let keep = s.desk.current();
    let clean = |slot: &Slot| slot.parked.as_ref().is_none_or(|p| !p.editor.modified);
    s.desk.slots.retain(|slot| slot.id == keep || !clean(slot));
    s.desk.active = s.desk.position(keep).unwrap_or(0);
    refresh(ui, s);
    if let Some(next) = s.desk.slots.iter().position(|slot| slot.id != keep) {
        show(ui, s, next);
        ask(ui, s, Pending::Close(Some(keep)));
    }
}

/// Vai-se sair do programa: pergunta por cada projeto com alterações por salvar.
pub fn start_quit(ui: &AppWindow, s: &mut State) {
    s.desk.given_up.clear();
    quit(ui, s);
}

/// As alterações do projeto à vista deitam-se fora ao sair.
pub fn give_up(s: &mut State) {
    let id = s.desk.current();
    s.desk.given_up.push(id);
}

/// Passa ao projeto seguinte por decidir; decididos todos, sai.
pub fn quit(ui: &AppWindow, s: &mut State) {
    let undecided = |s: &State, slot: &Slot| {
        let modified = match &slot.parked {
            Some(p) => p.editor.modified,
            None => s.editor.modified,
        };
        modified && !s.desk.given_up.contains(&slot.id)
    };
    let active = &s.desk.slots[s.desk.active];
    let next = if undecided(s, active) {
        Some(s.desk.active)
    } else {
        s.desk.slots.iter().position(|slot| undecided(s, slot))
    };
    if let Some(index) = next {
        if index != s.desk.active {
            show(ui, s, index);
        }
        return ask(ui, s, Pending::Quit);
    }
    // Salvou ou descartou: não fica cópia de recuperação para a próxima vez.
    s.clear_recovery();
    for slot in &mut s.desk.slots {
        if let Some(session) = slot.parked.as_mut().and_then(|p| p.recovery.as_mut()) {
            session.clear();
        }
    }
    let _ = ui.hide();
}

/// Salva os projetos parados que têm ficheiro e alterações, na gravação automática.
pub fn auto_save(ui: &AppWindow, s: &mut State) {
    let inside = s.folders.inside();
    let mut any = false;
    for p in s.desk.slots.iter_mut().filter_map(|x| x.parked.as_mut()) {
        if !p.editor.modified || p.running {
            continue;
        }
        let Some(path) = crate::app::state::own_file(p.file.as_deref(), inside) else {
            continue;
        };
        match crate::app::state::write(&p.editor, &path) {
            Ok(()) => {
                p.editor.modified = false;
                any = true;
                if let Some(session) = &mut p.recovery {
                    session.clear();
                }
            }
            Err(e) => eprintln!("Gravação automática de {}: {e}", path.display()),
        }
    }
    if any {
        refresh(ui, s);
    }
}

fn files(s: &State) -> impl Iterator<Item = Option<&Path>> {
    s.desk.slots.iter().map(|slot| match &slot.parked {
        Some(p) => p.file.as_deref(),
        None => s.file.as_deref(),
    })
}

fn names(s: &State) -> Vec<String> {
    let names = s.desk.slots.iter().map(|slot| match &slot.parked {
        Some(p) => p.name.clone(),
        None => s.name.clone(),
    });
    names.collect()
}

/// O que cada separador escreve: o nome e, se há outro igual, a pasta do ficheiro.
fn labels(names: &[String], files: &[Option<&Path>]) -> Vec<String> {
    let folder = |file: &Option<&Path>| -> Option<String> {
        let folder = file.as_ref()?.parent()?.file_name()?;
        Some(folder.to_string_lossy().into_owned())
    };
    let label = |i: usize| {
        let twins = names.iter().filter(|n| **n == names[i]).count() > 1;
        match folder(&files[i]).filter(|_| twins) {
            Some(folder) => format!("{} ({folder})", names[i]),
            None => names[i].clone(),
        }
    };
    (0..names.len()).map(label).collect()
}

/// Põe os separadores no ecrã.
pub fn refresh(ui: &AppWindow, s: &State) {
    let g = ui.global::<Projects>();
    let files: Vec<Option<&Path>> = files(s).collect();
    let tabs: Vec<ProjectTab> = (labels(&names(s), &files).into_iter())
        .zip(&s.desk.slots)
        .map(|(name, slot)| ProjectTab {
            name: SharedString::from(name),
            // O do projeto à vista segue as propriedades da janela.
            modified: slot.parked.as_ref().is_some_and(|p| p.editor.modified),
            running: slot.parked.as_ref().is_some_and(|p| p.running),
        })
        .collect();
    g.set_others_unsaved(tabs.iter().any(|t| t.modified));
    crate::sheet::tree::fill(g.get_tabs(), tabs, |m| g.set_tabs(m));
    g.set_active(s.desk.active as i32);
}

/// Liga os separadores dos projetos abertos.
pub(crate) fn connect(ui: &AppWindow, link: &Link) {
    let g = ui.global::<Projects>();
    on!(g, link, on_show, |ui, s, i| show(ui, s, i.max(0) as usize));
    on!(g, link, on_close, |ui, s, i| close(
        ui,
        s,
        i.max(0) as usize
    ));
    on!(g, link, on_close_others, |ui, s, i| close_others(
        ui,
        s,
        i.max(0) as usize
    ));
    on!(g, link, on_step, |ui, s, i| step(ui, s, i));
}

#[cfg(test)]
mod tests;
