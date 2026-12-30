//! Janelas de abrir e salvar do sistema, no computador (`rfd`).
//!
//! Correm sem bloquear a interface (`slint::spawn_local`); o estado só é lido antes de
//! abrir a janela e outra vez quando o utilizador escolheu.

use crate::app::link::Link;
use rustsimu_core::base::disk::OnDisk as _;
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::{Rc, Weak};

use rfd::AsyncFileDialog;
use slint::ComponentHandle;

use crate::app::state::State;
use crate::AppWindow;

/// Pasta onde as janelas abrem: a do projeto aberto, senão a dos projetos.
fn start_dir(s: &State) -> PathBuf {
    s.file
        .as_deref()
        .and_then(Path::parent)
        .filter(|d| d.is_folder())
        .map(Path::to_path_buf)
        .unwrap_or_else(|| s.folders.projects.clone())
}

fn spawn(task: impl std::future::Future<Output = ()> + 'static) {
    if let Err(e) = slint::spawn_local(task) {
        eprintln!("Janela de ficheiros: {e}");
    }
}

/// "Abrir…": o ficheiro escolhido chega por `received`, como no Android.
pub fn open(ui: &AppWindow, state: &Rc<RefCell<State>>) {
    let s = state.borrow();
    let lang = s.lang;
    let dialog = AsyncFileDialog::new()
        .set_title(lang.tr("Abrir Projeto (.cad, .json, .toml, .qet, .ct)"))
        .set_directory(start_dir(&s))
        .add_filter(
            lang.tr("Todos os Projetos (*.cad, *.json, *.toml, *.qet, *.ct)"),
            &[
                "toml", "json", "qet", "cad", "ct", "TOML", "JSON", "QET", "CAD", "CT",
            ],
        );
    drop(s);
    let weak = ui.as_weak();
    spawn(async move {
        if let Some(file) = dialog.pick_file().await {
            if let Some(ui) = weak.upgrade() {
                let path = file.path().display().to_string();
                ui.app().invoke_received(path.into(), "".into());
            }
        }
    });
}

/// "Salvar como…" (o projeto passa a ser o ficheiro escolhido) ou "Salvar uma cópia…".
/// Num "Salvar como…" pedido antes de abrir outro projeto, segue-se para esse projeto;
/// cancelar desiste dele.
pub fn save_as(ui: &AppWindow, state: &Rc<RefCell<State>>, copy: bool) {
    let s = state.borrow();
    let lang = s.lang;
    let project = s.desk.current();
    let name = format!("{}.toml", crate::sheet::screens::stem(&s.name));
    let title = if copy {
        "Salvar uma cópia do projeto"
    } else {
        "Salvar projeto como"
    };
    let dialog = AsyncFileDialog::new()
        .set_title(lang.tr(title))
        .set_directory(start_dir(&s))
        .set_file_name(&name)
        .add_filter(lang.tr("Projeto TOML (*.toml)"), &["toml"])
        .add_filter(lang.tr("Projeto JSON (*.json)"), &["json"])
        .add_filter(lang.tr("Projeto QElectroTech (*.qet)"), &["qet"]);
    drop(s);
    let (weak, st): (_, Weak<RefCell<State>>) = (ui.as_weak(), Rc::downgrade(state));
    spawn(async move {
        let picked = dialog.save_file().await.map(|f| f.path().to_path_buf());
        let (Some(ui), Some(st)) = (weak.upgrade(), st.upgrade()) else {
            return;
        };
        let s = &mut *st.borrow_mut();
        let Some(path) = picked else {
            if !copy {
                s.pending = None;
            }
            return;
        };
        // Com a janela do sistema aberta pode ter-se mudado de projeto.
        if !crate::app::open::show_id(&ui, s, project) {
            return;
        }
        let path = with_extension(path);
        if copy {
            let status = match s.write(&path) {
                Ok(()) => {
                    s.remember(&path);
                    s.lang.format("Cópia salva em {}", &[&path.display()])
                }
                Err(e) => s.lang.format("Não salvou: {}", &[&e.text_in(s.lang)]),
            };
            ui.app().set_status(status.into());
        } else if crate::app::files::save_to(&ui, s, &path) {
            if let Some(next) = s.pending.take() {
                crate::app::files::proceed(&ui, s, next);
            }
        }
    });
}

/// Uma exportação já escrita em `made` vai para onde o utilizador escolher; depois de
/// salva, abre-se o endereço `then` (a issue do relatório).
pub fn hand_over(
    ui: &AppWindow,
    lang: rustsimu_core::text::i18n::AppLanguage,
    made: PathBuf,
    then: Option<String>,
) {
    let name = made
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let ext = made
        .extension()
        .map(|e| e.to_string_lossy().into_owned())
        .unwrap_or_default();
    let mut dialog = AsyncFileDialog::new()
        .set_title(lang.tr("Exportar"))
        .set_file_name(&name);
    if let Some(dir) = dirs_documents() {
        dialog = dialog.set_directory(dir);
    }
    if !ext.is_empty() {
        dialog = dialog.add_filter(ext.to_uppercase(), &[ext.as_str()]);
    }
    let weak = ui.as_weak();
    spawn(async move {
        let Some(file) = dialog.save_file().await else {
            return;
        };
        let to = file.path().to_path_buf();
        let status = match rustsimu_core::base::disk::copy(&made, &to) {
            Ok(_) => {
                if let Some(url) = &then {
                    let _ = open_address(url);
                }
                lang.format("Salvo em {}", &[&to.display()])
            }
            Err(e) => lang.format("Não salvou: {}", &[&e]),
        };
        if let Some(ui) = weak.upgrade() {
            crate::windows::articles::report(&ui, status);
        }
    });
}

/// Abre um endereço no navegador.
pub fn open_address(url: &str) -> std::io::Result<()> {
    // Na linha de comandos do Windows, um `&` do endereço começava outro comando.
    #[cfg(target_os = "windows")]
    return std::process::Command::new("rundll32")
        .args(["url.dll,FileProtocolHandler", url])
        .spawn()
        .map(|_| ());
    #[cfg(not(target_os = "windows"))]
    open_document(std::path::Path::new(url))
}

/// Abre um documento no programa do sistema (o PDF a imprimir, no visualizador).
pub fn open_document(path: &std::path::Path) -> std::io::Result<()> {
    #[cfg(target_os = "windows")]
    let mut command = {
        let mut c = std::process::Command::new("cmd");
        c.args(["/C", "start", ""]);
        c
    };
    #[cfg(target_os = "macos")]
    let mut command = std::process::Command::new("open");
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let mut command = std::process::Command::new("xdg-open");
    command.arg(path).spawn().map(|_| ())
}

/// Imagens para o relatório de conversão; cada uma chega por `report_image`.
pub fn pick_images(ui: &AppWindow, lang: rustsimu_core::text::i18n::AppLanguage) {
    let exts = [
        "png", "jpg", "jpeg", "bmp", "gif", "webp", "PNG", "JPG", "JPEG",
    ];
    let mut dialog = AsyncFileDialog::new()
        .set_title(lang.tr("Juntar imagens das peças..."))
        .add_filter(lang.tr("Imagens"), &exts);
    if let Some(dir) = dirs_documents() {
        dialog = dialog.set_directory(dir);
    }
    let weak = ui.as_weak();
    spawn(async move {
        let Some(files) = dialog.pick_files().await else {
            return;
        };
        if let Some(ui) = weak.upgrade() {
            for file in files {
                ui.app()
                    .invoke_report_image(file.path().display().to_string().into());
            }
        }
    });
}

/// Inserir › Imagem...: uma imagem para pôr na folha.
pub fn pick_sheet_image(ui: &AppWindow, lang: rustsimu_core::text::i18n::AppLanguage) {
    let exts = [
        "png", "jpg", "jpeg", "bmp", "svg", "PNG", "JPG", "JPEG", "BMP", "SVG",
    ];
    let mut dialog = AsyncFileDialog::new()
        .set_title(lang.tr("Inserir Imagem no Esquema"))
        .add_filter(
            lang.tr("Imagens (*.png, *.jpg, *.jpeg, *.bmp, *.svg)"),
            &exts,
        );
    if let Some(dir) = dirs_documents() {
        dialog = dialog.set_directory(dir);
    }
    let weak = ui.as_weak();
    spawn(async move {
        let file = dialog.pick_file().await;
        if let (Some(file), Some(ui)) = (file, weak.upgrade()) {
            ui.app()
                .invoke_sheet_image(file.path().display().to_string().into());
        }
    });
}

/// A fotografia de um artigo do catálogo.
pub fn pick_photo(ui: &AppWindow, lang: rustsimu_core::text::i18n::AppLanguage) {
    let exts = ["png", "jpg", "jpeg", "bmp", "PNG", "JPG", "JPEG", "BMP"];
    let mut dialog = AsyncFileDialog::new()
        .set_title(lang.tr("Foto do artigo"))
        .add_filter(lang.tr("Imagens"), &exts);
    if let Some(dir) = dirs_documents() {
        dialog = dialog.set_directory(dir);
    }
    let weak = ui.as_weak();
    spawn(async move {
        let file = dialog.pick_file().await;
        if let (Some(file), Some(ui)) = (file, weak.upgrade()) {
            let path = file.path().display().to_string();
            ui.global::<crate::Articles>()
                .invoke_photo_picked(path.into());
        }
    });
}

/// O ficheiro de um catálogo de artigos exportado ou, com `prices`, de uma tabela de preços.
pub fn pick_catalog(ui: &AppWindow, lang: rustsimu_core::text::i18n::AppLanguage, prices: bool) {
    let mut dialog = match prices {
        false => AsyncFileDialog::new()
            .set_title(lang.tr("Importar catálogo de artigos"))
            .add_filter("ZIP", &["zip", "ZIP"]),
        true => AsyncFileDialog::new()
            .set_title(lang.tr("Importar tabela de preços"))
            .add_filter(
                "Excel, CSV",
                &["xlsx", "xlsm", "csv", "txt", "XLSX", "XLSM", "CSV", "TXT"],
            ),
    };
    if let Some(dir) = dirs_documents() {
        dialog = dialog.set_directory(dir);
    }
    let weak = ui.as_weak();
    spawn(async move {
        let file = dialog.pick_file().await;
        if let (Some(file), Some(ui)) = (file, weak.upgrade()) {
            let path = file.path().display().to_string();
            ui.global::<crate::Articles>()
                .invoke_import_picked(path.into());
        }
    });
}

/// Os ficheiros que a janela das bibliotecas pediu: uma biblioteca (`zip`) ou desenhos.
pub fn pick_symbols(
    ui: &AppWindow,
    lang: rustsimu_core::text::i18n::AppLanguage,
    title: &'static str,
    zip: bool,
    several: bool,
) {
    let (name, exts) = match zip {
        true => ("ZIP", ["zip", "ZIP"]),
        false => ("SVG", ["svg", "SVG"]),
    };
    let mut dialog = AsyncFileDialog::new()
        .set_title(lang.tr(title))
        .add_filter(name, &exts);
    if let Some(dir) = dirs_documents() {
        dialog = dialog.set_directory(dir);
    }
    let weak = ui.as_weak();
    spawn(async move {
        let files = match several {
            true => dialog.pick_files().await.unwrap_or_default(),
            false => dialog.pick_file().await.into_iter().collect(),
        };
        if let Some(ui) = weak.upgrade().filter(|_| !files.is_empty()) {
            let paths = files.iter().map(|f| f.path().display().to_string().into());
            let paths = crate::windows::articles::model(paths.collect());
            ui.global::<crate::Symbols>().invoke_files_picked(paths);
        }
    });
}

/// Um modelo de legenda ou, com `logo`, a imagem de um logótipo.
pub fn pick_title_block(ui: &AppWindow, lang: rustsimu_core::text::i18n::AppLanguage, logo: bool) {
    let mut dialog = match logo {
        true => AsyncFileDialog::new()
            .set_title(lang.tr("Importar logotipo"))
            .add_filter(
                lang.tr("Imagens"),
                &[
                    "svg", "png", "jpg", "jpeg", "bmp", "SVG", "PNG", "JPG", "JPEG", "BMP",
                ],
            ),
        false => AsyncFileDialog::new()
            .set_title(lang.tr("Importar modelo de carimbo"))
            .add_filter(
                lang.tr("Modelos de carimbo (*.toml, *.titleblock)"),
                &["toml", "titleblock", "TOML", "TITLEBLOCK"],
            ),
    };
    if let Some(dir) = dirs_documents() {
        dialog = dialog.set_directory(dir);
    }
    let weak = ui.as_weak();
    spawn(async move {
        let file = dialog.pick_file().await;
        if let (Some(file), Some(ui)) = (file, weak.upgrade()) {
            let path = file.path().display().to_string();
            ui.global::<crate::Blocks>().invoke_file_picked(path.into());
        }
    });
}

/// Um modelo de legenda num ficheiro nosso ou, pela extensão, no formato do QElectroTech.
pub fn save_title_block(
    ui: &AppWindow,
    lang: rustsimu_core::text::i18n::AppLanguage,
    name: String,
    template: rustsimu_core::model::title_block::Template,
) {
    let mut dialog = AsyncFileDialog::new()
        .set_title(lang.tr("Exportar modelo de carimbo"))
        .set_file_name(format!("{name}.toml"))
        .add_filter(lang.tr("Modelo de carimbo (*.toml)"), &["toml"])
        .add_filter("QElectroTech (*.titleblock)", &["titleblock"]);
    if let Some(dir) = dirs_documents() {
        dialog = dialog.set_directory(dir);
    }
    let weak = ui.as_weak();
    spawn(async move {
        let Some(file) = dialog.save_file().await else {
            return;
        };
        let mut path = file.path().to_path_buf();
        if path.extension().is_none() {
            path.set_extension("toml");
        }
        let status = match rustsimu_core::sheet::title_block::write_template(&path, &template) {
            Ok(()) => lang.format("Salvo em {}", &[&path.display()]),
            Err(e) => lang.format("Não salvou: {}", &[&e.text_in(lang)]),
        };
        if let Some(ui) = weak.upgrade() {
            crate::windows::title_blocks::report(&ui, &status);
        }
    });
}

/// Um bloco pronto ou um projeto, de que se tira a primeira folha com peças.
pub fn pick_circuit(ui: &AppWindow, lang: rustsimu_core::text::i18n::AppLanguage) {
    let mut dialog = AsyncFileDialog::new()
        .set_title(lang.tr("Importar bloco"))
        .add_filter(
            lang.tr("Blocos e projetos"),
            &[
                "toml", "json", "qet", "cad", "ct", "TOML", "JSON", "QET", "CAD", "CT",
            ],
        );
    if let Some(dir) = dirs_documents() {
        dialog = dialog.set_directory(dir);
    }
    let weak = ui.as_weak();
    spawn(async move {
        let file = dialog.pick_file().await;
        if let (Some(file), Some(ui)) = (file, weak.upgrade()) {
            let path = file.path().display().to_string();
            ui.global::<crate::Circuits>()
                .invoke_file_picked(path.into());
        }
    });
}

/// Escolhe onde guardar um bloco pronto e escreve-o.
pub fn save_circuit(
    ui: &AppWindow,
    lang: rustsimu_core::text::i18n::AppLanguage,
    name: String,
    circuit: rustsimu_core::editing::circuits::Ready,
) {
    use rustsimu_core::base::shelf::Kept;
    let mut dialog = AsyncFileDialog::new()
        .set_title(lang.tr("Exportar bloco"))
        .set_file_name(format!("{name}.toml"))
        .add_filter(lang.tr("Bloco (*.toml)"), &["toml"]);
    if let Some(dir) = dirs_documents() {
        dialog = dialog.set_directory(dir);
    }
    let weak = ui.as_weak();
    spawn(async move {
        let Some(file) = dialog.save_file().await else {
            return;
        };
        let mut path = file.path().to_path_buf();
        if path.extension().is_none() {
            path.set_extension("toml");
        }
        let status = match circuit.write(&path) {
            Ok(()) => lang.format("Salvo em {}", &[&path.display()]),
            Err(e) => lang.format("Não salvou: {}", &[&e.text_in(lang)]),
        };
        if let Some(ui) = weak.upgrade() {
            crate::windows::circuits::report(&ui, &status);
        }
    });
}

/// A pasta pessoal, para as exportações; o sistema pode lembrar outra.
fn dirs_documents() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
}

/// Sem extensão, o projeto sai em `.toml`, o formato base.
fn with_extension(path: PathBuf) -> PathBuf {
    let known = path
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| ["toml", "json", "qet"].contains(&e.to_ascii_lowercase().as_str()));
    if known {
        path
    } else {
        let mut name = path.into_os_string();
        name.push(".toml");
        name.into()
    }
}

/// Liga as janelas de abrir e salvar do sistema.
pub(crate) fn connect(ui: &AppWindow, link: &Link) {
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

#[cfg(test)]
mod tests;
