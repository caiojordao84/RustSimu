//! Janelas de abrir e salvar do sistema, no computador (`rfd`, como no programa Iced).
//!
//! Correm sem bloquear a interface (`slint::spawn_local`); o estado só é lido antes de
//! abrir a janela e outra vez quando o utilizador escolheu.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::{Rc, Weak};

use rfd::AsyncFileDialog;
use slint::ComponentHandle;

use crate::state::State;
use crate::AppWindow;

/// Pasta onde as janelas abrem: a do projeto aberto, senão a dos projetos.
fn start_dir(s: &State) -> PathBuf {
    s.file
        .as_deref()
        .and_then(Path::parent)
        .filter(|d| d.is_dir())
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
                ui.invoke_received(path.into(), "".into());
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
    let name = format!("{}.toml", crate::screens::stem(&s.name));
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
        let path = with_extension(path);
        if copy {
            let status = match s.write(&path) {
                Ok(()) => {
                    s.remember(&path);
                    s.lang.format("Cópia salva em {}", &[&path.display()])
                }
                Err(e) => s.lang.format("Não salvou: {}", &[&e.text_in(s.lang)]),
            };
            ui.set_status(status.into());
        } else if crate::save_to(&ui, s, &path) {
            if let Some(next) = s.pending.take() {
                crate::proceed(&ui, s, next);
            }
        }
    });
}

/// Uma exportação já escrita em `made` vai para onde o utilizador escolher; depois de
/// salva, abre-se o endereço `then` (a issue do relatório).
pub fn hand_over(
    ui: &AppWindow,
    lang: rustsimu_core::i18n::AppLanguage,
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
        let status = match std::fs::copy(&made, &to) {
            Ok(_) => {
                if let Some(url) = &then {
                    let _ = open_document(std::path::Path::new(url));
                }
                lang.format("Salvo em {}", &[&to.display()])
            }
            Err(e) => lang.format("Não salvou: {}", &[&e]),
        };
        if let Some(ui) = weak.upgrade() {
            ui.set_status(status.into());
        }
    });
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
pub fn pick_images(ui: &AppWindow, lang: rustsimu_core::i18n::AppLanguage) {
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
                ui.invoke_report_image(file.path().display().to_string().into());
            }
        }
    });
}

/// Inserir › Imagem...: uma imagem para pôr na folha.
pub fn pick_sheet_image(ui: &AppWindow, lang: rustsimu_core::i18n::AppLanguage) {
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
            ui.invoke_sheet_image(file.path().display().to_string().into());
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sem_extensao_sai_em_toml() {
        assert_eq!(with_extension("a/b".into()), PathBuf::from("a/b.toml"));
        assert_eq!(with_extension("a/b.JSON".into()), PathBuf::from("a/b.JSON"));
        assert_eq!(with_extension("a/b.qet".into()), PathBuf::from("a/b.qet"));
        assert_eq!(
            with_extension("a/v1.2".into()),
            PathBuf::from("a/v1.2.toml")
        );
    }
}
