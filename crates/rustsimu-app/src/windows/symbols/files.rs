//! Trazer desenhos e bibliotecas de ficheiros, e exportá-las.

use std::path::{Path, PathBuf};

use slint::ComponentHandle;

use super::change::{change_symbol, CHOOSE_PART};
use super::list::Item;
use super::{failed, flush, go_to, say};
use crate::app::state::State;
use crate::sheet::screens;
use crate::{AppWindow, Symbols};
use rustsimu_core::library::libraries::{Incoming, Merged};
use rustsimu_core::model::symbol::Symbol;
use rustsimu_core::text::failure::Failure;
use rustsimu_core::text::i18n::AppLanguage;

/// Um ficheiro que se pediu ao utilizador.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Picking {
    /// Uma biblioteca exportada.
    Library,
    /// Desenhos para símbolos novos da biblioteca com esta chave.
    Svg(String),
    /// Outro desenho para um símbolo; `true`: o da peça acionada.
    Drawing(String, String, bool),
}

pub fn import(ui: &AppWindow, s: &mut State) {
    pick(ui, s, Picking::Library);
}

pub fn import_svg(ui: &AppWindow, s: &mut State) {
    if let Item::Library(key) = s.symbols.current.clone() {
        pick(ui, s, Picking::Svg(key));
    }
}

pub fn pick_drawing(ui: &AppWindow, s: &mut State, active: bool) {
    if let Item::Symbol(key, id) = s.symbols.current.clone() {
        pick(ui, s, Picking::Drawing(key, id, active));
    }
}

fn pick(ui: &AppWindow, s: &mut State, what: Picking) {
    flush(ui, s);
    say(ui, "");
    #[cfg(not(target_os = "android"))]
    if !s.folders.device {
        let (title, zip) = match &what {
            Picking::Library => ("Importar biblioteca de símbolos", true),
            Picking::Svg(_) => ("Importar .svg", false),
            Picking::Drawing(..) => ("Desenho do símbolo", false),
        };
        let several = matches!(what, Picking::Svg(_));
        crate::app::desktop::pick_symbols(ui, s.lang, title, zip, several);
        s.symbols.picking = Some(what);
        return;
    }
    s.shelf.forget_picking();
    s.picking_sheet_image = false;
    s.symbols.picking = Some(what);
    ui.app().invoke_pick_file();
}

/// O ficheiro que o seletor do Android devolveu foi pedido por esta janela? Se foi, usa-se
/// (`None`: não se conseguiu ler).
pub fn received(ui: &AppWindow, s: &mut State, path: Option<&Path>) -> bool {
    let open = ui.global::<Symbols>().get_open();
    if !s.folders.device || !open || s.symbols.picking.is_none() {
        return false;
    }
    let paths: Vec<PathBuf> = path.into_iter().map(Path::to_path_buf).collect();
    files_picked(ui, s, &paths);
    true
}

pub fn files_picked(ui: &AppWindow, s: &mut State, paths: &[PathBuf]) {
    let (Some(what), Some(first)) = (s.symbols.picking.take(), paths.first()) else {
        return;
    };
    match what {
        Picking::Library => match rustsimu_core::base::disk::read(first).map_err(Failure::from) {
            Ok(bytes) => library_picked(ui, s, &bytes),
            Err(e) => failed(ui, s.lang, &e),
        },
        Picking::Svg(key) => svgs_picked(ui, s, &key, paths),
        Picking::Drawing(key, id, active) => {
            s.symbols.current = Item::Symbol(key, id);
            change_symbol(ui, s, |symbol| {
                let text = rustsimu_core::base::disk::read_to_string(first)?;
                match active {
                    true => symbol.with_active(&text),
                    false => symbol.redrawn(&text),
                }
            });
        }
    }
}

/// Um símbolo novo por ficheiro: só desenho, até se escolher de que peça.
fn svgs_picked(ui: &AppWindow, s: &mut State, key: &str, paths: &[PathBuf]) {
    let mut last = Item::Library(key.to_string());
    let (mut added, mut errors) = (0, Vec::new());
    for path in paths {
        let name = path.file_stem().unwrap_or_default().to_string_lossy();
        let read = rustsimu_core::base::disk::read_to_string(path).map_err(Failure::from);
        let made = read.and_then(|text| Symbol::from_svg(&text, &name, ""));
        match made.and_then(|symbol| s.symbols.libraries.put(key, None, symbol)) {
            Ok(id) => {
                added += 1;
                last = Item::Symbol(key.to_string(), id);
            }
            Err(e) => errors.push(format!("{name}: {}", e.text_in(s.lang))),
        }
    }
    if added != 1 {
        last = Item::Library(key.to_string());
    }
    go_to(ui, s, last);
    if added > 0 {
        errors.insert(0, s.lang.format("Símbolos novos: {}", &[&added]));
    }
    if added == 1 {
        errors.insert(1, s.lang.tr(CHOOSE_PART).to_string());
    }
    say(ui, errors.join("\n"));
}

fn library_picked(ui: &AppWindow, s: &mut State, bytes: &[u8]) {
    let incoming = match Incoming::read(bytes) {
        Ok(incoming) => incoming,
        Err(e) => return failed(ui, s.lang, &e),
    };
    s.symbols.libraries.reload();
    let different = s.symbols.libraries.compare(&incoming).different;
    if different == 0 {
        return join(ui, s, &incoming, false);
    }
    let question = s.lang.format(
        "Símbolos que já estão em {} com outro desenho ou outros dados: {}. Substituir pelos do arquivo?",
        &[&incoming.library.title(), &different],
    );
    s.symbols.incoming = Some(incoming);
    ui.global::<Symbols>().set_import_question(question.into());
}

/// Respondeu-se à pergunta: 0 desiste, 1 fica com os de cá, 2 substitui.
pub fn import_decided(ui: &AppWindow, s: &mut State, choice: i32) {
    ui.global::<Symbols>().set_import_question("".into());
    let incoming = s.symbols.incoming.take();
    if let Some(incoming) = incoming.filter(|_| choice > 0) {
        join(ui, s, &incoming, choice == 2);
    }
}

fn join(ui: &AppWindow, s: &mut State, incoming: &Incoming, replace: bool) {
    match s.symbols.libraries.import(incoming, replace) {
        Ok((key, done)) => {
            let mut text = merged_text(s.lang, &done);
            for problem in &incoming.library.problems {
                text += &format!("\n{}: {}", problem.name, problem.reason.text_in(s.lang));
            }
            go_to(ui, s, Item::Library(key));
            say(ui, text);
        }
        Err(e) => failed(ui, s.lang, &e),
    }
}

fn merged_text(lang: AppLanguage, done: &Merged) -> String {
    match (done.added, done.updated) {
        (0, 0) => lang.tr("A biblioteca já tinha estes símbolos.").to_string(),
        (added, 0) => lang.format("Símbolos novos: {}", &[&added]),
        (0, updated) => lang.format("Símbolos atualizados: {}", &[&updated]),
        (added, updated) => {
            lang.format("Símbolos novos: {} · Atualizados: {}", &[&added, &updated])
        }
    }
}

/// A biblioteca à vista num ficheiro, para onde o utilizador escolher.
pub fn export(ui: &AppWindow, s: &mut State) {
    flush(ui, s);
    say(ui, "");
    let Item::Library(key) = s.symbols.current.clone() else {
        return;
    };
    let made = s.symbols.libraries.export(&key);
    let lang = s.lang;
    screens::hand_over(ui, s, &format!("{key}.zip"), |path| {
        let bytes = made.map_err(|e| e.text_in(lang))?;
        rustsimu_core::base::disk::write(path, bytes).map_err(|e| e.to_string())
    });
}

pub fn open_folder(ui: &AppWindow, s: &mut State) {
    flush(ui, s);
    #[cfg(not(target_os = "android"))]
    if let Some(folder) = (s.symbols.current.group()).and_then(|k| s.symbols.libraries.folder(k)) {
        if let Err(e) = crate::app::desktop::open_document(&folder) {
            failed(ui, s.lang, &e.into());
        }
    }
    #[cfg(target_os = "android")]
    let _ = ui;
}
