//! O que está aberto: o projeto, a simulação, a vista da folha e onde tudo se guarda.

use rustsimu_core::base::disk::OnDisk as _;
use std::path::{Path, PathBuf};
use web_time::{Duration, Instant};

use crate::app::engine::Engine;
use crate::app::worker::Worker;
use crate::sheet::catalog::{self, Catalog};
use crate::sheet::editor::{Editor, Held, Tool};
use crate::sheet::panel::Panel;
use crate::sheet::screens::Form;
use crate::sheet::simulation::PanelModels;
use crate::sheet::touch::Gesture;
use crate::sheet::{Look, Pinch, View};
use rustsimu_core::editing::{self, Shape};
use rustsimu_core::files::recents;
use rustsimu_core::files::recovery::RecoverySession;
use rustsimu_core::library::articles::{Article, OnSheet};
use rustsimu_core::library::LibraryPart;
use rustsimu_core::model::{
    GridDensity, ProjectDocument, SchematicDocument, FERRAMENTA_TUBO_OLEO, TUBO,
};
use rustsimu_core::project::parts;
use rustsimu_core::project::wires::WireColors;
use rustsimu_core::sim;
use rustsimu_core::text::failure::Failure;
use rustsimu_core::text::i18n::AppLanguage;

/// O Android pode fechar a aplicação sem avisar: não se perde mais do que isto.
pub const RECOVERY_PERIOD: Duration = Duration::from_secs(3);
/// A gravação automática faz-se a cada tantas cópias de recuperação (30 s).
pub const AUTO_SAVE_TICKS: u32 = 10;

/// Pastas da aplicação. `private` guarda tema, língua, recentes, recuperação e exportação;
/// sem ela (nos testes) nada disso fica guardado.
#[derive(Debug, Default, Clone)]
pub struct Folders {
    pub projects: PathBuf,
    pub private: Option<PathBuf>,
    /// Os ficheiros passam pelo seletor do aparelho (Android), que entrega cópias. No
    /// computador abrem-se e salvam-se no próprio sítio, com as janelas do sistema.
    pub device: bool,
    /// Numa página não há pastas do computador: os projetos ficam guardados no navegador, e os
    /// ficheiros entram e saem pelas janelas dele.
    pub browser: bool,
    /// O menu também mostra os projetos da pasta: ela foi escolhida por quem abriu o programa.
    pub listed: bool,
    /// Os exemplos que vêm com o programa.
    pub examples: Vec<PathBuf>,
}

impl Folders {
    /// Os projetos ficam dentro da aplicação: guardar pede só um nome, abrir faz uma cópia, e o menu
    /// mostra todos em vez dos recentes.
    pub fn inside(&self) -> bool {
        self.device || self.browser
    }
}

/// Quantos ficheiros recentes o menu mostra no computador.
const RECENTS: usize = recents::MAX;
/// Largura de partida dos painéis à esquerda e à direita da folha.
const PANELS: (f32, f32) = (281.0, 320.0);

/// O que fazer depois de tratar das alterações por salvar do projeto à vista.
pub enum Pending {
    /// Fechar o separador; com um projeto, estavam a fechar-se todos menos esse.
    Close(Option<u64>),
    /// Sair do programa.
    Quit,
}

/// O ficheiro onde o projeto se guarda sem perder nada. Um `.cad` só leva uma folha e
/// um `.qet` traz coisas que aqui não se guardam: passam para um `.toml` novo, o formato base.
pub fn own_file(file: Option<&Path>, inside: bool) -> Option<PathBuf> {
    // No computador o `.qet` também é um formato do projeto; dentro da
    // aplicação passa a um `.toml` novo, para não perder nada.
    let own: &[&str] = if inside {
        &["json", "toml"]
    } else {
        &["json", "toml", "qet"]
    };
    let file = file?;
    let ext = file
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default();
    own.contains(&ext.to_ascii_lowercase().as_str())
        .then(|| file.to_path_buf())
}

pub fn write(e: &Editor, path: &Path) -> Result<(), Failure> {
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        rustsimu_core::base::disk::create_dir_all(dir)?;
    }
    rustsimu_core::files::io::save_project_with_parts(path, &e.pages, e.active, &e.parts)
}

pub fn is_tube(tipo: i32) -> bool {
    matches!(tipo, TUBO | FERRAMENTA_TUBO_OLEO)
}

/// O que se pôs na folha pela última vez.
#[derive(Debug, Clone)]
pub enum Last {
    /// Uma peça ou um cabo, com o nome e o artigo do catálogo.
    Part(String, OnSheet, Option<Article>),
    /// Um bloco pronto; `fresh`: com TAGs que o projeto ainda não tinha.
    Circuit { held: Held, fresh: bool },
}

pub struct State {
    pub lang: AppLanguage,
    pub editor: Editor,
    /// De onde veio o projeto e o nome que se mostra.
    pub file: Option<PathBuf>,
    pub name: String,
    /// É o exemplo de partida ou uma folha em branco: sem alterações, dá o lugar ao que se abrir.
    pub spare: bool,
    /// Os separadores dos projetos abertos; os campos do estado são os do que está à vista.
    pub desk: crate::app::open::Desk,
    pub folders: Folders,
    /// Projetos do menu, pela mesma ordem.
    pub listed: Vec<PathBuf>,
    pub pending: Option<Pending>,

    pub running: bool,
    /// Simular todas as folhas (o normal) ou só a que está à vista.
    pub sim_all_pages: bool,
    /// O variador com a janela aberta: folha e peça.
    pub drive: Option<(usize, i32)>,
    /// O aparelho de medida com a janela aberta.
    pub meter: crate::windows::meters::Shown,
    /// Já se simulou alguma vez (muda a frase da barra de estado).
    pub started_once: bool,
    pub paused: bool,

    pub view: View,
    /// Vistas anteriores, para "Zoom anterior".
    pub zoom_history: rustsimu_core::sheet::viewport::ZoomHistory,
    /// O próximo arrasto na folha escolhe a área a ampliar.
    pub zoom_area: bool,
    /// A peça de cada linha da janela das referências cruzadas (`None` num título).
    pub xref_targets: Vec<Option<(usize, i32)>>,
    pub checks: crate::windows::checks::Shown,
    pub tree: crate::sheet::tree::Tree,
    /// Último ponto da folha por onde o rato passou, para "Centrar no cursor".
    pub cursor_world: Option<(f32, f32)>,
    pub fitted: bool,
    /// O utilizador já arrastou ou ampliou: mudar o tamanho da janela não mexe na vista.
    pub moved: bool,
    /// Num ecrã pequeno ajusta-se ao desenho, salvo se se pediu a folha inteira.
    pub whole_sheet: bool,
    pub pinch: Option<Pinch>,
    pub gesture: Gesture,
    pub pointer: crate::sheet::touch::Pointer,
    /// Peças copiadas ou recortadas, para colar neste projeto ou noutro.
    pub clipboard: Vec<rustsimu_core::model::SchematicItem>,
    pub copied_info: Option<crate::sheet::editor::ElementInfo>,
    /// A seleção com que a folha foi desenhada na placa gráfica.
    pub drawn_choice: std::collections::HashSet<i32>,
    pub look: Look,
    /// Último SVG pedido, para só redesenhar quando a folha muda.
    pub svg: String,
    pub worker: Worker,
    /// A folha é desenhada na placa gráfica (`gpu.rs`), não pela thread do desenho.
    pub gpu: bool,
    /// A folha mudou desde a última textura.
    pub gpu_dirty: bool,
    /// Pede o desenho nítido quando o gesto abranda.
    pub settle: slint::Timer,
    pub clock: slint::Timer,
    pub engine: Engine,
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
    /// Escolhas da janela Exportar.
    pub export: crate::sheet::screens::ExportChoice,
    /// Janela dos relatórios do projeto.
    pub reports: crate::windows::reports::Reports,
    /// Relatório de conversão à vista (ou o último).
    pub report: Option<crate::windows::report::Reported>,
    /// Android: endereço a abrir quando o ficheiro entregue estiver salvo.
    pub open_after: std::cell::RefCell<Option<String>>,
    /// Salvar sozinho, de vez em quando, um projeto que já tem ficheiro.
    pub auto_save: bool,
    /// Largura dos painéis à esquerda e à direita da folha.
    pub panels: (f32, f32),
    /// O seletor do Android foi aberto para pôr uma imagem na folha.
    pub picking_sheet_image: bool,
    /// Cópias de sessões anteriores à espera de "Recuperar", "Decidir depois" ou "Descartar".
    pub left: Vec<rustsimu_core::files::recovery::PendingRecovery>,
    /// Ponto da grelha onde se está a mostrar a peça por colocar.
    pub landing: Option<(i32, i32)>,
    /// O que se pôs na folha pela última vez, para o repetir (Enter).
    pub last_part: Option<Last>,
    /// O catálogo de artigos e a sua janela.
    pub shelf: crate::windows::articles::Shelf,
    /// As bibliotecas de símbolos e a sua janela.
    pub symbols: crate::windows::symbols::Shelf,
    /// O editor de símbolos.
    pub drawing: crate::windows::symbol_editor::Board,
    /// Os blocos prontos do utilizador e a janela deles.
    pub circuits: crate::windows::circuits::Bench,
    /// Os modelos de legenda do utilizador, a janela deles e o editor.
    pub blocks: crate::windows::title_blocks::Bench,
    /// Escolhas da janela Imprimir.
    pub print: crate::sheet::screens::PrintChoice,
    pub numbers: crate::sheet::screens::NumberChoice,
    /// Painel de propriedades aberto.
    pub props: Option<Panel>,
    /// Conta o tempo do dedo parado na folha.
    pub hold: slint::Timer,
    /// Último toque na folha, para reconhecer dois seguidos.
    pub last_tap: Option<(Instant, f32, f32)>,

    /// As cópias de recuperação do projeto à vista.
    pub recovery: Option<RecoverySession>,
}

impl State {
    pub fn new(folders: Folders, panel: PanelModels, worker: Worker) -> Self {
        Self {
            lang: AppLanguage::default(),
            editor: Editor::new(Vec::new(), 0, Default::default()),
            file: None,
            name: String::new(),
            spare: true,
            desk: Default::default(),
            folders,
            listed: Vec::new(),
            pending: None,
            running: false,
            sim_all_pages: true,
            drive: None,
            meter: Default::default(),
            started_once: false,
            paused: false,
            view: View::default(),
            zoom_history: Default::default(),
            zoom_area: false,
            xref_targets: Vec::new(),
            checks: Default::default(),
            tree: Default::default(),
            reports: Default::default(),
            cursor_world: None,
            fitted: false,
            moved: false,
            whole_sheet: false,
            pinch: None,
            gesture: Gesture::Idle,
            pointer: Default::default(),
            clipboard: Vec::new(),
            copied_info: None,
            drawn_choice: Default::default(),
            look: Look::default(),
            svg: String::new(),
            worker,
            gpu: false,
            gpu_dirty: true,
            settle: slint::Timer::default(),
            clock: slint::Timer::default(),
            engine: Engine::default(),
            recovery_clock: slint::Timer::default(),
            panel,
            wire_kind: 4000,
            tube_kind: TUBO,
            catalog: Catalog::default(),
            library_rows: Vec::new(),
            used: Vec::new(),
            part_rows: Vec::new(),
            form: None,
            export: Default::default(),
            print: Default::default(),
            numbers: Default::default(),
            auto_save: false,
            panels: PANELS,
            picking_sheet_image: false,
            left: Vec::new(),
            landing: None,
            last_part: None,
            shelf: Default::default(),
            symbols: Default::default(),
            drawing: Default::default(),
            circuits: Default::default(),
            blocks: Default::default(),
            report: None,
            open_after: Default::default(),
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
        self.store_recovery();
        self.running = true;
        self.paused = false;
        self.started_once = true;
        self.engine.forget();
        self.set_clock();
        self.step(0);
    }

    pub fn stop(&mut self) {
        self.engine.forget();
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
        self.settle();
        let (active, all) = (self.editor.active, self.sim_all_pages);
        sim::step_project(&mut self.editor.pages, active, all, dt_ms);
    }

    pub fn press(&mut self, page: usize, id: i32) {
        if !self.running {
            return;
        }
        self.settle();
        if let Some(page) = self.editor.pages.get_mut(page) {
            sim::press_component_on_sim(&mut page.doc, id);
            self.step(0);
        }
    }

    /// O temporizador `id` da folha à vista volta a contar do princípio.
    pub fn reset_timer(&mut self, id: i32) {
        if !self.running {
            return;
        }
        self.settle();
        let active = self.editor.active;
        if let Some(page) = self.editor.pages.get_mut(active) {
            sim::timers::reset_timer(page.doc.sim.get_mut(id));
            self.step(0);
        }
    }

    /// Solta um comando, se for dos que só atuam enquanto premidos.
    pub fn release(&mut self, page: usize, id: i32) {
        if !self.running {
            return;
        }
        self.settle();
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
                Tool::Select if e.selected_item().is_some_and(editing::can_stretch) => {
                    "Arraste para mover, ou por uma das pontas para esticar."
                }
                Tool::Select if e.selected.is_some() => "Arraste a peça para movê-la.",
                Tool::Select if self.started_once => "Simulação parada e estados reiniciados.",
                Tool::Select => "Toque em uma peça ou em um fio para selecionar.",
                Tool::Wire(tipo) if !editing::bundle(*tipo).is_empty() => {
                    if e.wire_from().is_some() {
                        "Toque onde os fios acabam."
                    } else {
                        "Arraste do borne da primeira fase até o da outra peça: as fases vão juntas."
                    }
                }
                Tool::Wire(_) if e.wire_from().is_some() => {
                    "Toque em outro borne para ligar; no vazio faz um canto."
                }
                Tool::Wire(_) => "Arraste de borne a borne, ou toque em um e depois no outro.",
                Tool::Text => "Toque na folha para pôr o texto.",
                Tool::Place(_) => "Toque na folha para colocar a peça.",
                Tool::Circuit(_) => "Toque na folha para colocar o bloco.",
                Tool::Junction => "Toque na folha para pôr um nó de conexão.",
                Tool::Fill => "Toque num retângulo ou numa elipse para os pintar.",
                Tool::Shape(Shape::Cable) => {
                    "Arraste por cima dos fios que vão no cabo, de um lado ao outro."
                }
                Tool::Shape(_) if e.wire_from().is_some() => "Toque onde a forma acaba.",
                Tool::Shape(_) => "Arraste na folha, ou toque no início e depois no fim.",
            },
        };
        self.lang.tr(text).to_string()
    }

    pub fn own_file(&self) -> Option<PathBuf> {
        own_file(self.file.as_deref(), self.folders.inside())
    }

    pub fn write(&self, path: &Path) -> Result<(), Failure> {
        write(&self.editor, path)
    }

    pub fn saved(&mut self) {
        self.editor.modified = false;
        self.store_recovery();
    }

    /// Começa a guardar cópias; o que a sessão anterior deixou por guardar fica em
    /// `left`, da cópia mais recente para a mais antiga, até o utilizador escolher.
    pub fn start_recovery(&mut self) {
        let Some(dir) = self.folders.private.as_ref().map(|p| p.join("recuperacao")) else {
            return;
        };
        match RecoverySession::start(&dir) {
            Ok((session, left)) => {
                self.recovery = Some(session);
                self.left = left;
            }
            Err(e) => eprintln!("Sem cópias de recuperação: {e}"),
        }
    }

    /// As cópias de mais um projeto que se abriu.
    pub fn another_session(&self) -> Option<RecoverySession> {
        let dir = self.folders.private.as_ref()?.join("recuperacao");
        RecoverySession::another(&dir)
            .inspect_err(|e| eprintln!("Sem cópias de recuperação: {e}"))
            .ok()
    }

    /// Deita fora a cópia do projeto à vista.
    pub fn clear_recovery(&mut self) {
        if let Some(session) = &mut self.recovery {
            session.clear();
        }
    }

    /// Já há uma cópia desta sessão em disco?
    pub fn has_recovery_copy(&self) -> bool {
        self.recovery
            .as_ref()
            .is_some_and(RecoverySession::has_copy)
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
            .and_then(|path| rustsimu_core::base::disk::read_to_string(path).ok())
            .is_some_and(|text| text.trim() == "desligadas")
    }

    fn conductor_colors_file(&self) -> Option<PathBuf> {
        Some(self.folders.private.as_ref()?.join("cores-condutores"))
    }

    /// As cores dos condutores escolhidas (as de partida, se nunca se mudaram).
    pub fn saved_wire_colors(&self) -> WireColors {
        self.conductor_colors_file()
            .and_then(|path| rustsimu_core::base::disk::read_to_string(path).ok())
            .map_or_else(WireColors::default, |text| WireColors::from_text(&text))
    }

    pub fn set_wire_colors(&mut self, colors: WireColors) {
        self.look.colors = colors;
        self.svg.clear();
        if let Some(path) = self.conductor_colors_file() {
            let _ = rustsimu_core::base::disk::write(path, colors.to_text());
        }
    }

    pub fn set_plain_wires(&mut self, plain: bool) {
        self.look.plain_wires = plain;
        self.svg.clear();
        if let Some(path) = self.wire_ink_file() {
            let _ = rustsimu_core::base::disk::write(
                path,
                if plain { "desligadas" } else { "ligadas" },
            );
        }
    }

    fn editing_file(&self) -> Option<PathBuf> {
        Some(self.folders.private.as_ref()?.join("edicao"))
    }

    /// Lê as escolhas de "Propriedades do projeto" que valem para todos os projetos: fios
    /// ao colocar e mover, e a gravação automática.
    pub fn load_editing(&mut self) {
        let Some(text) = self
            .editing_file()
            .and_then(|p| rustsimu_core::base::disk::read_to_string(p).ok())
        else {
            return;
        };
        for line in text.lines() {
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let on = value.trim() == "sim";
            match key.trim() {
                "ligar" => self.editor.wiring.connect = on,
                "desligar" => self.editor.wiring.disconnect = on,
                "gravar" => self.auto_save = on,
                "esquerda" => self.panels.0 = value.trim().parse().unwrap_or(PANELS.0),
                "direita" => self.panels.1 = value.trim().parse().unwrap_or(PANELS.1),
                "grade" => self.look.grid.show = on,
                "ajustar" => self.editor.grid_snap = on,
                "texto" => self.look.grid.text = on,
                "celulas" => self.look.grid.cells = on,
                "guias" => self.look.grid.guides = on,
                "mira" => self.look.grid.crosshair = on,
                "cabecalhos" => self.look.grid.headers = on,
                "textos" => self.look.grid.texts = on,
                "bornes" => self.look.grid.pin_numbers = on,
                "carimbo" => self.look.grid.cajetin = on,
                "biblioteca" => self.look.grid.library = on,
                "passo" => {
                    let density = GridDensity::from_code(value.trim());
                    self.look.grid.density = density.unwrap_or_default();
                }
                _ => {}
            }
        }
    }

    pub fn save_editing(&self) {
        let yes = |on: bool| if on { "sim" } else { "nao" };
        let w = self.editor.wiring;
        let g = self.look.grid;
        let text = format!(
            "ligar={}\ndesligar={}\ngravar={}\ngrade={}\najustar={}\npasso={}\ntexto={}\n\
             celulas={}\nguias={}\nmira={}\ncabecalhos={}\ntextos={}\nbornes={}\ncarimbo={}\nbiblioteca={}\n\
             esquerda={}\ndireita={}\n",
            yes(w.connect),
            yes(w.disconnect),
            yes(self.auto_save),
            yes(g.show),
            yes(self.editor.grid_snap),
            g.density.code(),
            yes(g.text),
            yes(g.cells),
            yes(g.guides),
            yes(g.crosshair),
            yes(g.headers),
            yes(g.texts),
            yes(g.pin_numbers),
            yes(g.cajetin),
            yes(g.library),
            self.panels.0.round(),
            self.panels.1.round(),
        );
        if let Some(path) = self.editing_file() {
            let _ = rustsimu_core::base::disk::write(path, text);
        }
    }

    fn recents_file(&self) -> Option<PathBuf> {
        Some(self.folders.private.as_ref()?.join("recentes"))
    }

    /// Os ficheiros abertos ou salvos há menos tempo, que ainda existem (no computador).
    pub fn recents(&self) -> Vec<PathBuf> {
        let mut list = self.saved_recents();
        list.retain(|p| p.is_document());
        list.truncate(RECENTS);
        list
    }

    fn saved_recents(&self) -> Vec<PathBuf> {
        self.recents_file()
            .and_then(|p| rustsimu_core::base::disk::read_to_string(p).ok())
            .map(|text| recents::parse(&text))
            .unwrap_or_default()
    }

    fn save_recents(&self, list: &[PathBuf]) {
        if let Some(file) = self.recents_file() {
            let _ = rustsimu_core::base::disk::write(file, recents::to_text(list));
        }
    }

    /// Põe um ficheiro no topo dos recentes.
    pub fn remember(&self, path: &Path) {
        if self.folders.inside() {
            return;
        }
        let path =
            rustsimu_core::base::disk::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
        let mut list = self.recents();
        recents::remember(&mut list, &path);
        self.save_recents(&list);
    }

    /// Como se diz a quem usa onde ficou um ficheiro. O navegador não mostra pastas: só o nome.
    pub fn shown(&self, path: &Path) -> String {
        match self.folders.browser {
            true => crate::app::files::file_name(path),
            false => path.display().to_string(),
        }
    }

    /// Tira um ficheiro dos recentes (o ficheiro fica); diz se estava lá.
    pub fn forget(&self, path: &Path) -> bool {
        let mut list = self.saved_recents();
        let gone = recents::forget(&mut list, path);
        self.save_recents(&list);
        gone
    }

    /// Esvazia a lista dos recentes.
    pub fn clear_recents(&self) {
        self.save_recents(&[]);
    }

    fn language_file(&self) -> Option<PathBuf> {
        Some(self.folders.private.as_ref()?.join("idioma"))
    }

    /// Língua que o utilizador escolheu; `None` segue a do sistema.
    pub fn saved_language(&self) -> Option<AppLanguage> {
        let text = rustsimu_core::base::disk::read_to_string(self.language_file()?).ok()?;
        let mut all = AppLanguage::ALL.into_iter();
        all.find(|l| l.code() == text.trim())
    }

    pub fn set_language(&mut self, picked: Option<AppLanguage>) {
        self.lang = picked.unwrap_or_else(AppLanguage::from_system);
        if let Some(path) = self.language_file() {
            let _ = match picked {
                Some(lang) => rustsimu_core::base::disk::write(path, lang.code()),
                None => rustsimu_core::base::disk::remove_file(path),
            };
        }
    }

    /// Tema que o utilizador escolheu, se escolheu.
    pub fn saved_theme(&self) -> Option<bool> {
        let text = rustsimu_core::base::disk::read_to_string(self.theme_file()?).ok()?;
        Some(text.trim() == "escuro")
    }

    pub fn set_theme(&mut self, dark: bool) {
        self.look.dark = dark;
        self.svg.clear();
    }

    /// Guarda o tema escolhido: `None` volta a seguir o do sistema.
    pub fn save_theme(&self, dark: Option<bool>) {
        if let Some(path) = self.theme_file() {
            let _ = match dark {
                Some(dark) => {
                    rustsimu_core::base::disk::write(path, if dark { "escuro" } else { "claro" })
                }
                None => rustsimu_core::base::disk::remove_file(path),
            };
        }
    }
}
