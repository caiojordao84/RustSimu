//! No navegador: a página dá os ficheiros que o utilizador escolhe e recebe os que ele guarda.
//!
//! As mesmas funções de `desktop.rs`. O disco é em memória, e a página guarda na base de dados do
//! navegador o que muda nele, para lá estar na visita seguinte (`packaging/web/guarda.js`):
//!
//! - `/projetos` e `/estado` ficam guardados: os projetos, as preferências, as bibliotecas e as cópias de
//!   recuperação;
//! - `/recebidos`, `/estado/exportar` e `/rustsimu` só duram a visita: os ficheiros escolhidos, os que se
//!   descarregam e o que vem com o programa.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::{Rc, Weak};
use std::time::Duration;

use rustsimu_core::base::{disk, paths};
use rustsimu_core::text::i18n::AppLanguage;
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};
use wasm_bindgen::prelude::*;
use web_time::{SystemTime, UNIX_EPOCH};

use crate::app::files::{example_name, file_name, refresh_projects};
use crate::app::link::Link;
use crate::app::projects;
use crate::app::start::build;
use crate::app::state::{Folders, State};
use crate::sheet::screens;
use crate::AppWindow;

const PROJECTS: &str = "/projetos";
const STATE: &str = "/estado";
/// Onde se escreve um ficheiro antes de o descarregar.
const OUT: &str = "/estado/exportar";
const RECEIVED: &str = "/recebidos";

#[wasm_bindgen]
extern "C" {
    /// `[[nome, bytes], …]`; vazio se desistiu.
    #[wasm_bindgen(js_namespace = rustsimu)]
    fn escolhe(extensoes: &str, varios: bool) -> js_sys::Promise;
    #[wasm_bindgen(js_namespace = rustsimu)]
    fn descarrega(nome: &str, bytes: &[u8]);
    #[wasm_bindgen(js_namespace = rustsimu)]
    fn mostra(nome: &str, bytes: &[u8]);
    #[wasm_bindgen(js_namespace = rustsimu)]
    fn visita(endereco: &str);
    /// O ficheiro mudou, ou desapareceu: fica guardado para a próxima visita.
    #[wasm_bindgen(js_namespace = rustsimu)]
    fn guarda(caminho: &str, bytes: Option<&[u8]>, quando: f64);
    #[wasm_bindgen(js_namespace = rustsimu)]
    pub(crate) fn erro(texto: &str);
    #[wasm_bindgen(js_namespace = rustsimu)]
    pub(crate) fn mede() -> u8;
    /// Uma linha do registo da fluidez.
    #[wasm_bindgen(js_namespace = rustsimu)]
    pub(crate) fn regista(linha: &str);
}

type Open = (slint::Weak<AppWindow>, Weak<RefCell<State>>);

thread_local! {
    /// A janela e o estado, para o que a página avisa.
    static OPEN: RefCell<Option<Open>> = const { RefCell::new(None) };
}

/// Corre `what` com a janela e o estado, se estiverem livres.
fn with_open(what: impl FnOnce(&AppWindow, &mut State)) {
    let open = OPEN.with_borrow(|open| {
        let (ui, state) = open.as_ref()?;
        Some((ui.upgrade()?, state.upgrade()?))
    });
    if let Some((ui, state)) = open {
        if let Ok(mut state) = state.try_borrow_mut() {
            what(&ui, &mut state);
        };
    }
}

/// Abre a aplicação na página, com os símbolos e os exemplos de `data` e o que ficou guardado, em
/// `[[caminho, bytes, quando], …]`. Num ecrã de toque, `touch`, mostra a interface dos aparelhos.
#[wasm_bindgen]
pub fn start(data: &[u8], kept: js_sys::Array, touch: bool) -> Result<(), JsValue> {
    std::panic::set_hook(Box::new(|info| erro(&info.to_string())));
    let fail = |e: String| JsValue::from(e);
    disk::unpack(data, Path::new("/rustsimu")).map_err(|e| fail(e.to_string()))?;
    for dir in [PROJECTS, STATE] {
        disk::create_dir_all(dir).map_err(|e| fail(e.to_string()))?;
    }
    for file in kept.iter() {
        let file = js_sys::Array::from(&file);
        if let Some(path) = file.get(0).as_string() {
            let bytes = js_sys::Uint8Array::new(&file.get(1)).to_vec();
            let when = time(file.get(2).as_f64().unwrap_or_default());
            disk::put_back(Path::new(&path), Some((bytes, when)));
        }
    }
    disk::on_change(|path, now| {
        if is_kept(path) {
            let when = now.and_then(|(_, t)| t.duration_since(UNIX_EPOCH).ok());
            let when = when.unwrap_or_default().as_millis() as f64;
            guarda(&path.to_string_lossy(), now.map(|(bytes, _)| bytes), when);
        }
    });
    let folders = Folders {
        projects: PROJECTS.into(),
        private: Some(STATE.into()),
        browser: true,
        examples: projects::examples(&paths::find_bundled_projects_dir()),
        ..Default::default()
    };
    let names = folders.examples.iter().map(|p| example_name(p).into());
    let names: Vec<SharedString> = names.collect();
    let ui = build(None, folders).map_err(|e| fail(e.to_string()))?;
    ui.app().set_examples(ModelRc::new(VecModel::from(names)));
    ui.app().set_can_pick(true);
    ui.app().set_browser(true);
    ui.app().set_desktop(!touch);
    ui.app().set_fingers(touch);
    ui.run().map_err(|e| fail(e.to_string()))
}

fn time(milliseconds: f64) -> SystemTime {
    UNIX_EPOCH + Duration::from_millis(milliseconds.max(0.0) as u64)
}

/// Fica para a próxima visita. As reservas das cópias de recuperação são só desta.
fn is_kept(path: &Path) -> bool {
    let ours = path.starts_with(PROJECTS) || path.starts_with(STATE);
    ours && !path.starts_with(OUT) && path.extension().is_none_or(|e| e != "lock")
}

/// Outro separador guardou ou apagou um ficheiro: passa a estar assim neste também.
#[wasm_bindgen]
pub fn changed_elsewhere(path: &str, bytes: Option<Vec<u8>>, when: f64) {
    let path = Path::new(path);
    if !is_kept(path) {
        return;
    }
    disk::put_back(path, bytes.map(|b| (b, time(when))));
    if path.starts_with(PROJECTS) {
        with_open(refresh_projects);
    }
}

/// A página vai ficar escondida, e o navegador pode não voltar a ela: guarda já o que está por salvar.
#[wasm_bindgen]
pub fn store_now() {
    with_open(|ui, s| {
        s.store_recovery();
        crate::windows::articles::store(ui, s);
        crate::windows::symbol_editor::store(s);
    });
}

/// O navegador não deixa guardar nada (janela privada, disco cheio): quem usa tem de o saber.
#[wasm_bindgen]
pub fn not_kept() {
    with_open(|ui, s| {
        let text = "O navegador não deixa guardar aqui. Antes de fechar, use Salvar uma cópia.";
        ui.app().set_status(s.lang.tr(text).into());
    });
}

/// Há alterações que se perdem ao fechar a página?
#[wasm_bindgen]
pub fn unsaved() -> bool {
    let mut any = false;
    with_open(|ui, _| {
        let others = ui.global::<crate::Projects>().get_others_unsaved();
        any = ui.app().get_modified() || others;
    });
    any
}

/// Escolhe ficheiros e chama `then` com os caminhos deles no disco em memória.
fn pick(
    ui: &AppWindow,
    extensions: &'static str,
    several: bool,
    then: impl FnOnce(&AppWindow, Vec<String>) + 'static,
) {
    let weak = ui.as_weak();
    let chosen = wasm_bindgen_futures::JsFuture::from(escolhe(extensions, several));
    let task = async move {
        let Ok(files) = chosen.await else { return };
        let mut paths = Vec::new();
        for file in js_sys::Array::from(&files).iter() {
            let file = js_sys::Array::from(&file);
            let Some(name) = file.get(0).as_string() else {
                continue;
            };
            let bytes = js_sys::Uint8Array::new(&file.get(1)).to_vec();
            let path = format!("{RECEIVED}/{name}");
            if disk::write(&path, bytes).is_ok() {
                paths.push(path);
            }
        }
        if let Some(ui) = weak.upgrade().filter(|_| !paths.is_empty()) {
            then(&ui, paths);
        }
    };
    if let Err(e) = slint::spawn_local(task) {
        erro(&e.to_string());
    }
}

/// Entrega ao utilizador um ficheiro que o programa escreveu.
fn deliver(path: &Path) -> std::io::Result<()> {
    descarrega(&file_name(path), &disk::read(path)?);
    Ok(())
}

pub fn open(ui: &AppWindow, _: &Rc<RefCell<State>>) {
    pick(ui, ".toml,.json,.qet,.cad,.ct", false, |ui, paths| {
        ui.app()
            .invoke_received(paths[0].as_str().into(), "".into());
    });
}

/// Salvar como: outro nome, dentro do navegador. Uma cópia (e, num ecrã de toque, "no aparelho") é um
/// ficheiro descarregado.
pub fn save_as(ui: &AppWindow, state: &Rc<RefCell<State>>, copy: bool) {
    let s = &mut *state.borrow_mut();
    if copy || !ui.app().get_desktop() {
        screens::save_outside(ui, s);
    } else {
        screens::ask_name(ui, s);
    }
}

pub fn hand_over(ui: &AppWindow, lang: AppLanguage, made: PathBuf, then: Option<String>) {
    let status = match deliver(&made) {
        Ok(()) => lang.format("Salvo em {}", &[&file_name(&made)]),
        Err(e) => lang.format("Não salvou: {}", &[&e]),
    };
    if let Some(url) = then {
        visita(&url);
    }
    crate::windows::articles::report(ui, status);
}

pub fn open_address(url: &str) -> std::io::Result<()> {
    visita(url);
    Ok(())
}

pub fn open_document(path: &Path) -> std::io::Result<()> {
    mostra(&file_name(path), &disk::read(path)?);
    Ok(())
}

pub fn pick_images(ui: &AppWindow, _: AppLanguage) {
    pick(ui, "image/*", true, |ui, paths| {
        for path in paths {
            ui.app().invoke_report_image(path.into());
        }
    });
}

pub fn pick_sheet_image(ui: &AppWindow, _: AppLanguage) {
    pick(ui, ".png,.jpg,.jpeg,.bmp,.svg,.webp", false, |ui, paths| {
        ui.app().invoke_sheet_image(paths[0].as_str().into());
    });
}

pub fn pick_photo(ui: &AppWindow, _: AppLanguage) {
    pick(ui, ".png,.jpg,.jpeg,.bmp", false, |ui, paths| {
        ui.global::<crate::Articles>()
            .invoke_photo_picked(paths[0].as_str().into());
    });
}

pub fn pick_catalog(ui: &AppWindow, _: AppLanguage, prices: bool) {
    let extensions = if prices {
        ".xlsx,.xlsm,.csv,.txt"
    } else {
        ".zip"
    };
    pick(ui, extensions, false, |ui, paths| {
        ui.global::<crate::Articles>()
            .invoke_import_picked(paths[0].as_str().into());
    });
}

pub fn pick_symbols(ui: &AppWindow, _: AppLanguage, _: &'static str, zip: bool, several: bool) {
    pick(
        ui,
        if zip { ".zip" } else { ".svg" },
        several,
        |ui, paths| {
            let paths = paths.into_iter().map(Into::into).collect();
            let paths = crate::windows::articles::model(paths);
            ui.global::<crate::Symbols>().invoke_files_picked(paths);
        },
    );
}

pub fn pick_title_block(ui: &AppWindow, _: AppLanguage, logo: bool) {
    let extensions = if logo {
        ".svg,.png,.jpg,.jpeg,.bmp"
    } else {
        ".toml,.titleblock"
    };
    pick(ui, extensions, false, |ui, paths| {
        ui.global::<crate::Blocks>()
            .invoke_file_picked(paths[0].as_str().into());
    });
}

/// Escreve o ficheiro com `write` e descarrega-o.
fn hand(
    lang: AppLanguage,
    name: &str,
    write: impl FnOnce(&Path) -> Result<(), rustsimu_core::text::failure::Failure>,
) -> String {
    let path = PathBuf::from(format!("{OUT}/{name}.toml"));
    match write(&path).and_then(|()| Ok(deliver(&path)?)) {
        Ok(()) => lang.format("Salvo em {}", &[&file_name(&path)]),
        Err(e) => lang.format("Não salvou: {}", &[&e.text_in(lang)]),
    }
}

pub fn save_title_block(
    ui: &AppWindow,
    lang: AppLanguage,
    name: String,
    template: rustsimu_core::model::title_block::Template,
) {
    let write = |path: &Path| rustsimu_core::sheet::title_block::write_template(path, &template);
    crate::windows::title_blocks::report(ui, &hand(lang, &name, write));
}

pub fn pick_circuit(ui: &AppWindow, _: AppLanguage) {
    pick(ui, ".toml,.json,.qet,.cad,.ct", false, |ui, paths| {
        ui.global::<crate::Circuits>()
            .invoke_file_picked(paths[0].as_str().into());
    });
}

pub fn save_circuit(
    ui: &AppWindow,
    lang: AppLanguage,
    name: String,
    circuit: rustsimu_core::editing::circuits::Ready,
) {
    use rustsimu_core::base::shelf::Kept;
    let status = hand(lang, &name, |path| circuit.write(path));
    crate::windows::circuits::report(ui, &status);
}

pub(crate) fn connect(ui: &AppWindow, link: &Link) {
    OPEN.set(Some((ui.as_weak(), Rc::downgrade(&link.state))));
    let (weak, st) = (ui.as_weak(), link.state.clone());
    ui.app().on_save_copy(move || {
        if let Some(ui) = weak.upgrade() {
            save_as(&ui, &st, true);
        }
    });
    let (weak, st) = (ui.as_weak(), link.state.clone());
    ui.app().on_pick_file(move || {
        if let Some(ui) = weak.upgrade() {
            open(&ui, &st);
        }
    });
}
