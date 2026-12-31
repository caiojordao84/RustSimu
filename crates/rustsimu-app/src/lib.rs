//! O RustSimu, para computador, tablet e telemóvel, em Slint.
//!
//! Abre, edita, simula e salva projetos. A lógica e o desenho da folha vêm de `rustsimu-core`; aqui
//! liga-se tudo ao Slint. Este ficheiro só abre a janela: [`run`] no computador e `android_main` no
//! Android; numa página é `start`, em `app/web.rs`. O resto está em três pastas:
//!
//! - [`app`]: o arranque, o que está aberto, os ficheiros e a língua;
//! - [`sheet`]: ver, editar e simular a folha, com os painéis de cada lado;
//! - [`windows`]: as janelas, uma por ficheiro.

pub mod app;
pub mod sheet;
pub mod windows;

use rustsimu_core::base::disk::OnDisk as _;
use std::path::{Path, PathBuf};

use app::files::example_name;
use app::projects;
use app::start::build;
use app::state::Folders;
#[cfg(target_os = "android")]
use app::{bundled, picker};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

slint::include_modules!();

impl AppWindow {
    /// O que a janela principal mostra e os botões dela (`ui/app/state.slint`).
    pub(crate) fn app(&self) -> App<'_> {
        self.global()
    }
}

/// A data de hoje, como a legenda a escreve.
pub(crate) fn today() -> String {
    chrono::Local::now().format("%d/%m/%Y").to_string()
}

/// Abre a aplicação no computador, com um projeto ou uma pasta de projetos.
pub fn run(path: Option<PathBuf>) -> Result<(), slint::PlatformError> {
    use rustsimu_core::base::paths;
    let examples = paths::find_bundled_projects_dir();
    let listed = path.is_some();
    let (file, dir) = match path {
        Some(p) if p.is_folder() => (None, p),
        Some(p) => {
            let dir = p.parent().map(Path::to_path_buf).unwrap_or_default();
            (Some(p), dir)
        }
        // Aberto pelo menu do sistema: a pasta de trabalho pode ser qualquer uma.
        None => {
            let dir = paths::default_writable_dir(Some(&examples));
            (None, dir)
        }
    };
    // Preferências, recentes e cópias de recuperação. A subpasta separava-as das da interface
    // antiga; o nome fica, para ninguém perder as suas.
    let private = rustsimu_core::files::recovery::state_dir().join("slint");
    if let Err(e) = rustsimu_core::base::disk::create_dir_all(&private) {
        eprintln!("Sem pasta para as preferências: {e}");
    }
    let folders = Folders {
        projects: dir,
        private: Some(private),
        listed,
        examples: projects::examples(&examples),
        ..Default::default()
    };
    let names: Vec<SharedString> = (folders.examples.iter())
        .map(|p| example_name(p).into())
        .collect();
    let ui = build(file, folders)?;
    // Igual ao StartupWMClass do `rustsimu.desktop`: o ambiente associa a janela ao ícone.
    // Só depois de criar a janela, que é quando o Slint escolhe a plataforma, e antes de a mostrar.
    if let Err(e) = slint::set_xdg_app_id("RustSimu") {
        eprintln!("Sem nome da aplicação para o ambiente: {e}");
    }
    ui.app().set_examples(ModelRc::new(VecModel::from(names)));
    ui.app().set_can_pick(true);
    // `RUSTSIMU_APARELHO=1` mostra a interface dos aparelhos (sem barra de menus), para a ver
    // sem um tablet. Com `dedo`, o rato também se porta como um dedo.
    let device = std::env::var("RUSTSIMU_APARELHO").ok();
    ui.app().set_desktop(device.is_none());
    ui.app().set_fingers(device.as_deref() == Some("dedo"));
    // Fechar a janela com alterações por salvar pergunta primeiro, como trocar de projeto.
    let weak = ui.as_weak();
    ui.window().on_close_requested(move || {
        let Some(ui) = weak.upgrade() else {
            return slint::CloseRequestResponse::HideWindow;
        };
        let unsaved = ui.app().get_modified() || ui.global::<Projects>().get_others_unsaved();
        let drawing = ui.global::<Drawing>().get_open() || ui.global::<Blocks>().get_editing();
        if unsaved || drawing {
            ui.app().invoke_quit_requested();
            slint::CloseRequestResponse::KeepWindowShown
        } else {
            slint::CloseRequestResponse::HideWindow
        }
    });
    // `RUSTSIMU_JANELA=390x844` abre com o tamanho de um telemóvel, para experimentar.
    if let Some((w, h)) = std::env::var("RUSTSIMU_JANELA").ok().and_then(|v| {
        let (w, h) = v.split_once('x')?;
        Some((w.parse().ok()?, h.parse().ok()?))
    }) {
        ui.window().set_size(slint::LogicalSize::new(w, h));
    }
    ui.run()
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: slint::android::AndroidApp) {
    // Os símbolos vêm no APK, mas o núcleo lê-os de uma pasta: copia-os uma vez para a
    // área privada da aplicação, antes de abrir qualquer folha.
    if let Some(dir) = app.internal_data_path() {
        // Um aparelho não tem variáveis de ambiente: na compilação de medida vêm deste ficheiro.
        if let Ok(value) = rustsimu_core::base::disk::read_to_string(dir.join("tempos")) {
            std::env::set_var("RUSTSIMU_TEMPOS", value.trim());
        }
        let assets = app.asset_manager();
        let installed = bundled::install_symbols(&dir, |name| {
            use std::io::Read;
            let path = std::ffi::CString::new(name)?;
            let mut asset = assets
                .open(&path)
                .ok_or_else(|| std::io::Error::other(format!("falta {name} no APK")))?;
            let mut bytes = Vec::new();
            asset.read_to_end(&mut bytes)?;
            Ok(bytes)
        });
        match installed {
            Ok(()) => std::env::set_var("RUSTSIMU_DATA_DIR", &dir),
            Err(e) => eprintln!("Símbolos não instalados: {e}"),
        }
    }
    slint::android::init(app.clone()).expect("backend Android do Slint");
    let folders = app.internal_data_path().map(|dir| Folders {
        projects: dir.join("projetos"),
        private: Some(dir),
        device: true,
        ..Default::default()
    });
    let ui = build(None, folders.unwrap_or_default()).expect("janela do RustSimu");
    ui.app().set_can_pick(true);
    let weak = ui.as_weak();
    let activity = app.clone();
    ui.app().on_export_file(move |path, name| {
        if let Err(e) = picker::export(&activity, &path, &name) {
            if let Some(ui) = weak.upgrade() {
                ui.app().invoke_exported(e.to_string().into());
            }
        }
    });
    let weak = ui.as_weak();
    let activity = app.clone();
    ui.app().on_pick_image(move || {
        if let Err(e) = picker::show_images(&activity) {
            if let Some(ui) = weak.upgrade() {
                ui.app().invoke_received("".into(), e.to_string().into());
            }
        }
    });
    let weak = ui.as_weak();
    let activity = app.clone();
    ui.app().on_open_url(move |url| {
        if let Err(e) = picker::open_url(&activity, &url) {
            if let Some(ui) = weak.upgrade() {
                ui.app().set_status(e.to_string().into());
            }
        }
    });
    let weak = ui.as_weak();
    let activity = app.clone();
    ui.app().on_print_file(move |path, name| {
        if let Err(e) = picker::print(&activity, &path, &name) {
            if let Some(ui) = weak.upgrade() {
                ui.app().invoke_exported(e.to_string().into());
            }
        }
    });
    let weak = ui.as_weak();
    ui.app().on_pick_file(move || {
        if let Err(e) = picker::show(&app) {
            if let Some(ui) = weak.upgrade() {
                ui.app().invoke_received("".into(), e.to_string().into());
            }
        }
    });
    picker::attach(&ui);
    ui.run().expect("ciclo de eventos");
}
