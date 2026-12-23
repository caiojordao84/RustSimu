//! O que está aberto: o projeto, a simulação, a vista da folha e onde tudo se guarda.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use rustsimu_core::failure::Failure;
use rustsimu_core::i18n::AppLanguage;
use rustsimu_core::library::LibraryPart;
use rustsimu_core::model::{ProjectDocument, SchematicDocument, FERRAMENTA_TUBO_OLEO, TUBO};
use rustsimu_core::parts;
use rustsimu_core::recovery::RecoverySession;
use rustsimu_core::sim;

use crate::catalog::{self, Catalog};
use crate::editor::{Editor, Tool};
use crate::panel::Panel;
use crate::screens::Form;
use crate::sheet::{Look, Pinch, View};
use crate::touch::Gesture;
use crate::worker::Worker;
use crate::PanelModels;

/// O Android pode fechar a aplicação sem avisar: não se perde mais do que isto.
pub const RECOVERY_PERIOD: Duration = Duration::from_secs(3);

/// Pastas da aplicação. `private` só existe no Android: tema, recuperação e exportação.
#[derive(Debug, Default, Clone)]
pub struct Folders {
    pub projects: PathBuf,
    pub private: Option<PathBuf>,
}

/// Projeto a abrir depois de tratar das alterações por guardar.
pub enum Pending {
    Open(PathBuf),
    Received(PathBuf),
    Example,
    New,
}

pub fn is_tube(tipo: i32) -> bool {
    matches!(tipo, TUBO | FERRAMENTA_TUBO_OLEO)
}

pub struct State {
    pub lang: AppLanguage,
    pub editor: Editor,
    /// De onde veio o projeto e o nome que se mostra.
    pub file: Option<PathBuf>,
    pub name: String,
    pub folders: Folders,
    /// Projetos do menu, pela mesma ordem.
    pub listed: Vec<PathBuf>,
    pub pending: Option<Pending>,

    pub running: bool,
    /// Já se simulou alguma vez (muda a frase da barra de estado).
    pub started_once: bool,
    pub paused: bool,

    pub view: View,
    pub fitted: bool,
    /// O utilizador já arrastou ou ampliou: mudar o tamanho da janela não mexe na vista.
    pub moved: bool,
    /// Num ecrã pequeno ajusta-se ao desenho, salvo se se pediu a folha inteira.
    pub whole_sheet: bool,
    pub pinch: Option<Pinch>,
    pub gesture: Gesture,
    pub look: Look,
    /// Último SVG pedido, para só redesenhar quando a folha muda.
    pub svg: String,
    pub worker: Worker,
    /// Pede o desenho nítido quando o gesto abranda.
    pub settle: slint::Timer,
    pub clock: slint::Timer,
    pub recovery_clock: slint::Timer,
    pub panel: PanelModels,

    /// Último tipo de fio e de tubo escolhido.
    pub wire_kind: i32,
    pub tube_kind: i32,
    pub catalog: Catalog,
    pub library_rows: Vec<catalog::Row>,
    pub used: Vec<(String, LibraryPart)>,
    pub part_rows: Vec<parts::Row>,
    pub form: Option<Form>,
    /// Painel de propriedades aberto.
    pub props: Option<Panel>,
    /// Conta o tempo do dedo parado na folha.
    pub hold: slint::Timer,
    /// Último toque na folha, para reconhecer dois seguidos.
    pub last_tap: Option<(Instant, f32, f32)>,

    recovery: Option<RecoverySession>,
}

impl State {
    pub fn new(folders: Folders, panel: PanelModels, worker: Worker) -> Self {
        Self {
            lang: AppLanguage::default(),
            editor: Editor::new(Vec::new(), 0, Default::default()),
            file: None,
            name: String::new(),
            folders,
            listed: Vec::new(),
            pending: None,
            running: false,
            started_once: false,
            paused: false,
            view: View::default(),
            fitted: false,
            moved: false,
            whole_sheet: false,
            pinch: None,
            gesture: Gesture::Idle,
            look: Look::default(),
            svg: String::new(),
            worker,
            settle: slint::Timer::default(),
            clock: slint::Timer::default(),
            recovery_clock: slint::Timer::default(),
            panel,
            wire_kind: 4000,
            tube_kind: TUBO,
            catalog: Catalog::default(),
            library_rows: Vec::new(),
            used: Vec::new(),
            part_rows: Vec::new(),
            form: None,
            props: None,
            hold: slint::Timer::default(),
            last_tap: None,
            recovery: None,
        }
    }

    pub fn doc(&self) -> &SchematicDocument {
        self.editor.doc()
    }

    pub fn start(&mut self) {
        self.running = true;
        self.paused = false;
        self.started_once = true;
        self.set_clock();
        self.step(0);
    }

    pub fn stop(&mut self) {
        self.running = false;
        self.paused = false;
        self.look.simulation = false;
        self.gesture = Gesture::Idle;
        for page in &mut self.editor.pages {
            page.doc.reset_simulation_state();
        }
    }

    /// Avança todas as folhas: uma bobina numa delas aciona os contactos nas outras.
    pub fn step(&mut self, dt_ms: u64) {
        sim::step_simulation_pages(&mut self.editor.pages, dt_ms);
    }

    pub fn press(&mut self, page: usize, id: i32) {
        if !self.running {
            return;
        }
        if let Some(page) = self.editor.pages.get_mut(page) {
            sim::press_component_on_sim(&mut page.doc, id);
            self.step(0);
        }
    }

    /// Solta um comando, se for dos que só atuam enquanto premidos.
    pub fn release(&mut self, page: usize, id: i32) {
        if !self.running {
            return;
        }
        let Some(page) = self.editor.pages.get_mut(page) else {
            return;
        };
        let mut items = page.doc.items.iter();
        if items.any(|i| i.id == id && sim::is_item_momentary(i)) {
            sim::release_component_on_sim(&mut page.doc, id);
            self.step(0);
        }
    }

    /// Solta os botões que ainda estejam premidos, em qualquer folha.
    pub fn release_held(&mut self) {
        self.gesture = Gesture::Idle;
        let held: Vec<(usize, i32)> = (self.editor.pages.iter().enumerate())
            .flat_map(|(page, sheet)| {
                let items = sheet.doc.items.iter();
                items
                    .filter(|i| sim::is_item_momentary(i) && sheet.doc.sim.is_latched(i.id))
                    .map(move |i| (page, i.id))
            })
            .collect();
        for (page, id) in held {
            self.release(page, id);
        }
    }

    pub fn tick_ms(&self) -> u64 {
        self.doc().settings.sim_tick_period_ms()
    }

    /// Cada folha define o ritmo da simulação.
    pub fn set_clock(&self) {
        self.clock
            .set_interval(Duration::from_millis(self.tick_ms().max(10)));
    }

    /// Frase da barra de estado: o que se passa ou o que fazer a seguir.
    pub fn status(&self) -> String {
        let e = &self.editor;
        let text = match (self.running, self.paused) {
            (true, true) => "Simulação pausada.",
            (true, false) => "Simulação ativa. Toque nos botões e interruptores para acioná-los.",
            _ => match &e.tool {
                Tool::Select if e.selected.is_some() => "Arraste a peça para movê-la.",
                Tool::Select if self.started_once => "Simulação parada e estados reiniciados.",
                Tool::Select => "Toque em uma peça ou em um fio para selecionar.",
                Tool::Wire(_) if e.wire_from().is_some() => {
                    "Toque em outro borne para ligar; no vazio faz um canto."
                }
                Tool::Wire(_) => "Arraste de borne a borne, ou toque em um e depois no outro.",
                Tool::Text => "Toque na folha para pôr o texto.",
                Tool::Place(_) => "Toque na folha para colocar a peça.",
            },
        };
        self.lang.tr(text).to_string()
    }

    /// O ficheiro onde o projeto se guarda sem perder nada. Um `.cad` só leva uma folha e
    /// um `.qet` traz coisas que aqui não se guardam: passam para um `.toml` novo, o formato base.
    pub fn own_file(&self) -> Option<PathBuf> {
        self.file.clone().filter(|p| {
            let ext = p.extension().and_then(|e| e.to_str()).unwrap_or_default();
            ["json", "toml"].contains(&ext.to_ascii_lowercase().as_str())
        })
    }

    pub fn write(&self, path: &Path) -> Result<(), Failure> {
        if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
            std::fs::create_dir_all(dir)?;
        }
        let e = &self.editor;
        rustsimu_core::io::save_project_with_parts(path, &e.pages, e.active, &e.parts)
    }

    pub fn saved(&mut self) {
        self.editor.modified = false;
        self.store_recovery();
    }

    /// Começa a guardar cópias e devolve o que a sessão anterior deixou por guardar.
    pub fn start_recovery(&mut self) -> Option<(ProjectDocument, Option<PathBuf>)> {
        let dir = self.folders.private.as_ref()?.join("recuperacao");
        let (session, left) = match RecoverySession::start(&dir) {
            Ok(started) => started,
            Err(e) => {
                eprintln!("Sem cópias de recuperação: {e}");
                return None;
            }
        };
        self.recovery = Some(session);
        let last = left.into_iter().next()?;
        let (project, file) = (last.copy.project.clone(), last.copy.original_path.clone());
        // Só se apaga a cópia antiga depois de haver outra.
        let kept = self.recovery.as_mut()?.store(project.clone(), file.clone());
        if kept.is_ok() {
            last.discard();
        }
        Some((project, file))
    }

    /// Guarda uma cópia das alterações por guardar, ou apaga-a se já não as há.
    pub fn store_recovery(&mut self) {
        let Some(session) = &mut self.recovery else {
            return;
        };
        let e = &self.editor;
        if !e.modified {
            session.clear();
        } else if !self.running {
            let mut project = ProjectDocument::new(e.pages.clone(), e.active);
            project.parts = e.parts.clone();
            if let Err(e) = session.store(project, self.file.clone()) {
                eprintln!("Cópia de recuperação falhou: {e}");
            }
        }
    }

    fn theme_file(&self) -> Option<PathBuf> {
        Some(self.folders.private.as_ref()?.join("tema"))
    }

    fn wire_ink_file(&self) -> Option<PathBuf> {
        Some(self.folders.private.as_ref()?.join("cores"))
    }

    /// O utilizador desligou as cores dos condutores?
    pub fn saved_plain_wires(&self) -> bool {
        self.wire_ink_file()
            .and_then(|path| std::fs::read_to_string(path).ok())
            .is_some_and(|text| text.trim() == "desligadas")
    }

    pub fn set_plain_wires(&mut self, plain: bool) {
        self.look.plain_wires = plain;
        self.svg.clear();
        if let Some(path) = self.wire_ink_file() {
            let _ = std::fs::write(path, if plain { "desligadas" } else { "ligadas" });
        }
    }

    fn language_file(&self) -> Option<PathBuf> {
        Some(self.folders.private.as_ref()?.join("idioma"))
    }

    /// Língua que o utilizador escolheu; `None` segue a do sistema.
    pub fn saved_language(&self) -> Option<AppLanguage> {
        let text = std::fs::read_to_string(self.language_file()?).ok()?;
        let mut all = AppLanguage::ALL.into_iter();
        all.find(|l| l.code() == text.trim())
    }

    pub fn set_language(&mut self, picked: Option<AppLanguage>) {
        self.lang = picked.unwrap_or_else(AppLanguage::from_system);
        if let Some(path) = self.language_file() {
            let _ = match picked {
                Some(lang) => std::fs::write(path, lang.code()),
                None => std::fs::remove_file(path),
            };
        }
    }

    /// Tema que o utilizador escolheu, se escolheu.
    pub fn saved_theme(&self) -> Option<bool> {
        let text = std::fs::read_to_string(self.theme_file()?).ok()?;
        Some(text.trim() == "escuro")
    }

    pub fn set_theme(&mut self, dark: bool) {
        self.look.dark = dark;
        self.svg.clear();
    }

    pub fn save_theme(&self) {
        if let Some(path) = self.theme_file() {
            let _ = std::fs::write(path, if self.look.dark { "escuro" } else { "claro" });
        }
    }
}
