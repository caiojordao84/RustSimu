//! RustSimu para tablet e telemóvel (Fase 11).
//!
//! Abre, edita, simula e salva projetos. A folha é desenhada pelo núcleo com o
//! `tiny-skia`; a lógica vem toda de `rustsimu-core`. Aqui liga-se ao Slint: `state` tem
//! o que está aberto, `screens` enche a biblioteca, a lista e os formulários, `panel` as propriedades, e `touch`
//! traduz os dedos.

pub mod bundled;
pub mod catalog;
mod conductors;
#[cfg(not(target_os = "android"))]
mod desktop;
mod drive;
pub mod editor;
mod gpu;
mod help;
mod panel;
#[cfg(target_os = "android")]
mod picker;
pub mod projects;
pub mod properties;
mod recover;
mod report;
mod screens;
pub mod sheet;
mod state;
mod touch;
mod view;
pub mod worker;
mod xrefs;

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

use rustsimu_core::i18n::AppLanguage;
use rustsimu_core::model::ProjectDocument;
use rustsimu_core::selection::Paste;
use rustsimu_core::sim::commands;
use rustsimu_core::transform::Op;
use slint::{ComponentHandle, Model, ModelRc, SharedPixelBuffer, SharedString, VecModel};

use editor::{Editor, Tool};
use sheet::{Frame, Pinch, View};
use state::{Folders, Pending, State};
use worker::{Area, Drawn, Worker};

slint::include_modules!();

/// A partida direta que vem com a aplicação.
fn example(lang: AppLanguage) -> ProjectDocument {
    ProjectDocument::from_single_document(
        lang.tr("Partida direta"),
        rustsimu_core::io::build_dol_starter_preset(),
    )
}

fn show_example(ui: &AppWindow, state: &mut State) {
    let lang = state.lang;
    show_project(ui, state, lang.tr("Partida direta"), None, example(lang));
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// A língua na posição `index` da lista do núcleo.
fn language(index: i32) -> AppLanguage {
    let listed = usize::try_from(index)
        .ok()
        .and_then(|i| AppLanguage::ALL.get(i));
    listed.copied().unwrap_or_default()
}

/// Passa a língua à interface, que refaz os textos dela.
fn show_language(ui: &AppWindow, state: &State) {
    let index = |lang| AppLanguage::ALL.iter().position(|l| *l == lang);
    ui.global::<I18n>()
        .set_lang(index(state.lang).unwrap_or(0) as i32);
    let choice = state.saved_language().and_then(index).map_or(0, |i| i + 1);
    ui.set_language_choice(choice as i32);
    ui.set_hint(
        state
            .lang
            .tr(if cfg!(target_os = "android") {
                "Também pode tocar nos botões diretamente na folha. Dois dedos ampliam; um dedo arrasta."
            } else {
                "Você também pode manter um botão pressionado na folha."
            })
            .into(),
    );
}

/// Refaz o que vem traduzido deste lado.
pub(crate) fn language_changed(ui: &AppWindow, state: &mut State) {
    state.editor.lang = state.lang;
    show_language(ui, state);
    ui.set_pages(page_names(state));
    screens::refresh_library(ui, state);
    screens::refresh_used(ui, state);
    screens::refresh_list(ui, state);
    refresh_panel(ui, state);
    refresh_edit(ui, state);
    panel::rebuild(ui, state);
}

/// Troca o projeto aberto, com a simulação parada.
fn show_project(
    ui: &AppWindow,
    state: &mut State,
    name: &str,
    file: Option<PathBuf>,
    project: ProjectDocument,
) {
    state.stop();
    state.started_once = false;
    let wiring = state.editor.wiring;
    state.editor = Editor::new(project.pages, project.active_page_index, project.parts);
    state.editor.wiring = wiring;
    state.editor.lang = state.lang;
    state.file = file;
    state.name = name.to_string();
    state.set_clock();
    ui.set_screen(0);
    ui.set_file_name(name.into());
    show_page(ui, state, state.editor.active);
    edited(ui, state);
}

/// Passa para outra folha do projeto; a simulação continua.
fn show_page(ui: &AppWindow, state: &mut State, index: usize) {
    state.release_held();
    state.editor.show_page(index);
    page_changed(ui, state);
    after_sim_change(ui, state);
    refresh_edit(ui, state);
}

fn page_names(state: &State) -> ModelRc<SharedString> {
    let names: Vec<SharedString> = state
        .editor
        .pages
        .iter()
        .enumerate()
        .map(|(i, p)| match p.name.trim() {
            "" => state.lang.format("Folha {}", &[&(i + 1)]).into(),
            name => name.into(),
        })
        .collect();
    ModelRc::new(VecModel::from(names))
}

/// Prepara a vista para a folha que passou a ser a atual.
fn page_changed(ui: &AppWindow, state: &mut State) {
    ui.set_sheet_background(view::background_index(state) as i32);
    ui.set_wire_thickness(state.doc().settings.line_thickness);
    view::show_headers(ui, state);
    state.fitted = false;
    state.whole_sheet = false;
    state.svg.clear();
    ui.set_pages(page_names(state));
    let (w, h) = sheet::sheet_size(state.doc());
    ui.set_page_width(w);
    ui.set_page_height(h);
    ui.set_active_page(state.editor.active as i32);
    // A imagem da folha anterior não serve a esta.
    ui.set_overview(slint::Image::default());
    ui.set_sheet(slint::Image::default());
}

/// Abre um ficheiro. Se falhar, o projeto que estava aberto continua.
fn open_file(ui: &AppWindow, state: &mut State, path: &Path) -> bool {
    match rustsimu_core::io::load_project(path) {
        Ok(project) => {
            show_project(ui, state, &file_name(path), Some(path.into()), project);
            report::opened(ui, state, path, path.to_path_buf());
            state.remember(path);
            refresh_projects(ui, state);
            true
        }
        Err(e) => {
            not_opened(ui, state, path, &e);
            false
        }
    }
}

fn not_opened(ui: &AppWindow, state: &State, path: &Path, error: &rustsimu_core::failure::Failure) {
    let reason = error.text_in(state.lang);
    let text = (state.lang).format("Não abriu {}: {}", &[&file_name(path), &reason]);
    ui.set_status(text.into());
}

/// O nome de um exemplo: o do ficheiro, sem a extensão.
fn example_name(path: &Path) -> String {
    path.file_stem()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// Abre uma cópia de um exemplo. Fica sem ficheiro: os exemplos podem estar numa pasta do
/// sistema, e o Salvar pergunta onde guardar.
fn open_sample(ui: &AppWindow, state: &mut State, path: &Path) {
    match rustsimu_core::io::load_project(path) {
        Ok(project) => {
            show_project(ui, state, &example_name(path), None, project);
            report::opened(ui, state, path, path.to_path_buf());
        }
        Err(e) => not_opened(ui, state, path, &e),
    }
}

/// Abre o ficheiro que o seletor do aparelho devolveu; só fica na lista o que abriu.
fn open_received(ui: &AppWindow, state: &mut State, path: &Path) {
    if !open_file(ui, state, path) {
        let _ = std::fs::remove_file(path);
        return;
    }
    match projects::keep(path, &state.folders.projects) {
        Ok(kept) => {
            // O ficheiro original do relatório mudou de pasta.
            if let Some((_, original)) = state.report.as_mut().and_then(|r| r.original.as_mut()) {
                if original == path {
                    *original = kept.clone();
                }
            }
            state.file = Some(kept)
        }
        Err(e) => {
            state.file = None;
            ui.set_status(
                state
                    .lang
                    .format("Abriu, mas não ficou na lista: {}", &[&e])
                    .into(),
            );
        }
    }
    refresh_projects(ui, state);
}

/// Troca de projeto, perguntando antes se há alterações por salvar.
fn request(ui: &AppWindow, state: &mut State, next: Pending) {
    if state.editor.modified {
        state.pending = Some(next);
        ui.set_unsaved_open(true);
    } else {
        proceed(ui, state, next);
    }
}

pub(crate) fn proceed(ui: &AppWindow, state: &mut State, next: Pending) {
    state.editor.modified = false;
    match next {
        Pending::Open(path) => {
            open_file(ui, state, &path);
        }
        Pending::Sample(path) => open_sample(ui, state, &path),
        Pending::Received(path) => open_received(ui, state, &path),
        Pending::Example => show_example(ui, state),
        Pending::Quit => {
            // Descartou ou salvou: não fica cópia de recuperação para a próxima vez.
            state.store_recovery();
            let _ = ui.hide();
        }
        Pending::New => {
            let lang = state.lang;
            let project = ProjectDocument::new(vec![editor::blank_page(lang, 1)], 0);
            show_project(ui, state, lang.tr("Projeto novo"), None, project);
        }
    }
}

/// Salva o projeto. Sem ficheiro próprio pede um nome e devolve `false`.
fn save(ui: &AppWindow, state: &mut State) -> bool {
    match state.own_file() {
        Some(path) => save_to(ui, state, &path),
        None if state.folders.device => {
            screens::ask_name(ui, state);
            false
        }
        None => {
            // No computador, a janela do sistema; chama-se depois, fora deste empréstimo.
            let weak = ui.as_weak();
            slint::Timer::single_shot(Duration::ZERO, move || {
                if let Some(ui) = weak.upgrade() {
                    ui.invoke_save_outside();
                }
            });
            false
        }
    }
}

pub(crate) fn save_to(ui: &AppWindow, state: &mut State, path: &Path) -> bool {
    if let Err(e) = state.write(path) {
        let e = e.text_in(state.lang);
        ui.set_status(state.lang.format("Não salvou: {}", &[&e]).into());
        return false;
    }
    state.file = Some(path.into());
    state.name = file_name(path);
    state.saved();
    state.remember(path);
    ui.set_file_name(state.name.as_str().into());
    ui.set_modified(false);
    ui.set_status(state.lang.format("Salvo: {}", &[&state.name]).into());
    refresh_projects(ui, state);
    true
}

/// Atualiza a lista de projetos do menu: no computador, primeiro os recentes.
fn refresh_projects(ui: &AppWindow, state: &mut State) {
    let mut listed = state.recents();
    let recents: Vec<SharedString> = listed.iter().map(|p| file_name(p).into()).collect();
    ui.set_recents(ModelRc::new(VecModel::from(recents)));
    let in_folder = if state.folders.device || state.folders.listed {
        projects::list(&state.folders.projects)
    } else {
        Vec::new()
    };
    for path in in_folder {
        let same = std::fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
        if !listed.contains(&same) {
            listed.push(path);
        }
    }
    state.listed = listed;
    let names: Vec<SharedString> = state.listed.iter().map(|p| file_name(p).into()).collect();
    ui.set_projects(ModelRc::new(VecModel::from(names)));
}

/// Os comandos de todas as folhas: carrega-se no botão de uma e vê-se o efeito noutra.
fn command_rows(state: &State) -> Vec<Command> {
    let lang = state.lang;
    let e = &state.editor;
    let simulated =
        rustsimu_core::sim::simulated_pages(e.pages.len(), e.active, state.sim_all_pages);
    let several = simulated.len() > 1;
    let mut rows = Vec::new();
    for (page, sheet) in e
        .pages
        .iter()
        .enumerate()
        .skip(simulated.start)
        .take(simulated.len())
    {
        let (controls, protections) = commands::sheet_commands(&sheet.doc);
        let title = match sheet.name.trim() {
            "" => state.lang.format("Folha {}", &[&(page + 1)]),
            name => format!("{} · {name}", page + 1),
        };
        let mut sheet_title = several.then(|| title.to_uppercase());
        let drives = commands::sheet_drives(&sheet.doc);
        for (items, group) in [(controls, 0), (protections, 1), (drives, 2)] {
            for (i, item) in items.into_iter().enumerate() {
                let name = ["Comandos", "Proteções", "Variadores"][group];
                let heading = match (i, group) {
                    (0, 0) => sheet_title.take().unwrap_or(lang.tr(name).to_uppercase()),
                    (0, _) => match sheet_title.take() {
                        Some(title) => format!("{title} · {}", lang.tr(name).to_uppercase()),
                        None => lang.tr(name).to_uppercase(),
                    },
                    _ => String::new(),
                };
                let on = sheet.doc.sim.get(item.id).manual_latched;
                let key = match group {
                    0 => commands::control_label(item, on),
                    1 => commands::protection_label(item, on),
                    _ => "Abrir",
                };
                let test = commands::SimTest::of(item).map_or("", |t| lang.tr(t.label()));
                rows.push(Command {
                    page: page as i32,
                    id: item.id,
                    heading: heading.into(),
                    tag: item.tag.trim().into(),
                    name: state.lang.part_name(item).into(),
                    label: state.lang.tr(key).into(),
                    on: on && group < 2,
                    test: test.into(),
                    drive: group == 2,
                    alert: on && group == 1,
                });
            }
        }
    }
    rows
}

/// Copia `rows` para o modelo, mexendo só nas linhas que mudaram. Assim os elementos
/// do Slint não são recriados a cada passo, e um botão mantido premido continua a
/// receber o "soltar" do dedo.
fn sync_model<T: Clone + PartialEq + 'static>(model: &VecModel<T>, rows: Vec<T>) {
    if model.row_count() != rows.len() {
        model.set_vec(rows);
        return;
    }
    for (i, row) in rows.into_iter().enumerate() {
        if model.row_data(i).as_ref() != Some(&row) {
            model.set_row_data(i, row);
        }
    }
}

/// Os modelos do painel, criados uma vez e atualizados no lugar.
struct PanelModels {
    commands: Rc<VecModel<Command>>,
    readings: Rc<VecModel<Reading>>,
}

impl PanelModels {
    fn attach(ui: &AppWindow) -> Self {
        let models = Self {
            commands: Rc::new(VecModel::default()),
            readings: Rc::new(VecModel::default()),
        };
        ui.set_commands(ModelRc::from(models.commands.clone()));
        ui.set_readings(ModelRc::from(models.readings.clone()));
        models
    }
}

/// Atualiza o painel dos comandos e o estado dos aparelhos da folha à vista.
fn refresh_panel(ui: &AppWindow, state: &State) {
    ui.set_running(state.running);
    ui.set_paused(state.paused);
    if !state.running {
        return;
    }
    sync_model(&state.panel.commands, command_rows(state));
    drive::show(ui, state);
    let readings: Vec<Reading> = commands::readings(state.lang, state.doc(), 30)
        .into_iter()
        .map(|r| Reading {
            id: r.id,
            tag: r.tag.into(),
            value: r.value.into(),
            timer: r.timer,
            active: r.active,
        })
        .collect();
    sync_model(&state.panel.readings, readings);
}

/// Tempo sem movimento ao fim do qual se pede o desenho nítido.
const SETTLE: Duration = Duration::from_millis(70);

/// Área visível da folha, ou `None` antes de a janela ter tamanho.
fn visible_area(ui: &AppWindow, state: &mut State) -> Option<Area> {
    let (width, height) = (ui.get_sheet_width(), ui.get_sheet_height());
    if width < 1.0 || height < 1.0 {
        return None;
    }
    if !state.fitted {
        let (sw, sh) = sheet::sheet_size(state.doc());
        let drawing = (ui.get_compact() && !state.whole_sheet)
            .then(|| sheet::drawing_area(state.doc()))
            .flatten();
        state.view = match drawing {
            Some(area) => View::fit_area(area, width, height),
            None => View::fit(sw, sh, width, height),
        };
        state.fitted = true;
        state.moved = false;
    }
    Some(Area {
        view: state.view,
        width,
        height,
        dpr: ui.window().scale_factor(),
    })
}

/// Põe a vista na interface: as imagens que já existem movem-se e esticam logo.
pub(crate) fn show_view(ui: &AppWindow, view: View) {
    ui.set_view_zoom(view.zoom);
    ui.set_view_x(view.pan_x);
    ui.set_view_y(view.pan_y);
    ui.set_zoom_text(format!("{} %", rustsimu_core::viewport::zoom_percent(view.zoom)).into());
    // A folha na placa gráfica não depende destas propriedades: pede-se a imagem.
    if ui.get_gpu() {
        ui.window().request_redraw();
    }
}

/// Pede o desenho da folha; volta a exportá-la se ela pode ter mudado.
fn redraw(ui: &AppWindow, state: &mut State, reexport: bool) {
    let Some(area) = visible_area(ui, state) else {
        return;
    };
    show_view(ui, state.view);
    if state.gpu {
        // O projeto ou o aspeto podem ter mudado: a textura volta a ser desenhada.
        state.gpu_dirty = true;
        ui.window().request_redraw();
        return;
    }
    let sheet = (reexport || state.svg.is_empty())
        .then(|| sheet::export_sheet(state.doc(), state.look))
        .filter(|svg| *svg != state.svg)
        .map(|svg| {
            state.svg.clone_from(&svg);
            (svg, sheet::sheet_size(state.doc()))
        });
    if reexport && sheet.is_none() {
        return;
    }
    state.worker.request(sheet, area);
}

/// Durante um gesto: move já as imagens e deixa o desenho nítido para quando abrandar.
fn view_moved(ui: &AppWindow, st: &Rc<RefCell<State>>) {
    let mut s = st.borrow_mut();
    s.moved = true;
    show_view(ui, s.view);
    let (weak, st) = (ui.as_weak(), Rc::downgrade(st));
    s.settle
        .start(slint::TimerMode::SingleShot, SETTLE, move || {
            if let (Some(ui), Some(st)) = (weak.upgrade(), st.upgrade()) {
                redraw(&ui, &mut st.borrow_mut(), false);
            }
        });
}

fn pixels(frame: &Frame) -> SharedPixelBuffer<slint::Rgba8Pixel> {
    let mut buffer = SharedPixelBuffer::new(frame.width, frame.height);
    buffer.make_mut_bytes().copy_from_slice(&frame.rgba);
    buffer
}

/// Desenha a folha na placa gráfica a cada imagem, se o Slint desenhar com OpenGL.
/// Mostra o tempo de cada imagem (formas e desenho) no canto, como a thread do desenho.
fn draw_on_gpu(ui: &AppWindow, state: &Rc<RefCell<State>>) {
    use slint::{GraphicsAPI, RenderingState};
    let weak = ui.as_weak();
    let st = Rc::downgrade(state);
    let mut sheet: Option<gpu::GpuSheet> = None;
    // Último desenho da textura, o mais lento, imagens no ecrã e tempo das formas,
    // desde a última vez que se mostrou.
    let took = Rc::new(std::cell::Cell::new((
        Duration::ZERO,
        Duration::ZERO,
        0u32,
        Duration::ZERO,
    )));
    let shown = took.clone();
    // A vista com que a textura foi desenhada e a margem à volta, em píxeis lógicos.
    let mut drawn: Option<(View, f32, f32, f32, f32)> = None;
    // O último zoom visto e quando mudou: durante um gesto de zoom a textura só se estica.
    let mut zoom_seen = (0.0f32, std::time::Instant::now());
    // Para medir: o tempo de cada imagem na saída de erros.
    let log_times = std::env::var_os("RUSTSIMU_TEMPOS").is_some();
    let result = ui
        .window()
        .set_rendering_notifier(move |when, api| match when {
            RenderingState::RenderingSetup => {
                // Contexto novo (por exemplo, ao voltar de outra aplicação no Android):
                // a textura antiga já não existe.
                drawn = None;
                if let GraphicsAPI::NativeOpenGL { get_proc_address } = api {
                    // SAFETY: a função vem do contexto OpenGL do Slint, atual neste aviso.
                    sheet = unsafe { gpu::GpuSheet::new(get_proc_address) };
                }
                if let (Some(ui), Some(st), true) = (weak.upgrade(), st.upgrade(), sheet.is_some())
                {
                    st.borrow_mut().gpu = true;
                    ui.set_gpu(true);
                }
            }
            RenderingState::BeforeRendering => {
                let (Some(ui), Some(st), Some(gpu)) =
                    (weak.upgrade(), st.upgrade(), sheet.as_mut())
                else {
                    return;
                };
                let Ok(mut s) = st.try_borrow_mut() else {
                    return;
                };
                let (w, h) = (ui.get_sheet_width(), ui.get_sheet_height());
                let view = s.view;
                // A textura cobre a vista com meia vista de margem para cada lado: ao
                // arrastar dentro dela, a imagem só se desloca (`gpu-drawn-*` no Slint).
                let covers = drawn.is_some_and(|(at, dw, dh, mx, my)| {
                    at.zoom == view.zoom
                        && (dw, dh) == (w, h)
                        && (view.pan_x - at.pan_x).abs() <= mx
                        && (view.pan_y - at.pan_y).abs() <= my
                });
                // Com o zoom a mudar várias vezes seguidas (dois dedos, roda do rato), as
                // letras mudariam de tamanho em cada imagem e o femtovg teria de as preparar
                // todas: estica-se a textura pronta e a folha nítida vem quando o gesto para.
                let now = std::time::Instant::now();
                let zooming = view.zoom != zoom_seen.0
                    && now.duration_since(zoom_seen.1) < Duration::from_millis(120);
                if view.zoom != zoom_seen.0 {
                    zoom_seen = (view.zoom, now);
                }
                let stretch = zooming
                    && !s.gpu_dirty
                    && drawn.is_some_and(|(_, dw, dh, _, _)| (dw, dh) == (w, h));
                if stretch {
                    let weak = ui.as_weak();
                    slint::Timer::single_shot(Duration::from_millis(150), move || {
                        if let Some(ui) = weak.upgrade() {
                            ui.window().request_redraw();
                        }
                    });
                }
                let (last, worst, frames, built) = took.get();
                took.set((last, worst, frames + 1, built));
                if (covers || stretch) && !s.gpu_dirty {
                    return;
                }
                s.gpu_dirty = false;
                let start = std::time::Instant::now();
                let dpr = ui.window().scale_factor();
                let limit = gpu.max_texture_size() as f32 / dpr;
                let mx = (w / 2.0).min(((limit - w) / 2.0).max(0.0)).floor();
                let my = (h / 2.0).min(((limit - h) / 2.0).max(0.0)).floor();
                let around = View {
                    pan_x: view.pan_x + mx,
                    pan_y: view.pan_y + my,
                    ..view
                };
                let (tw, th) = (w + 2.0 * mx, h + 2.0 * my);
                let shapes = sheet_shapes(&s, around, tw, th);
                let built = start.elapsed();
                let (pw, ph) = ((tw * dpr).round() as u32, (th * dpr).round() as u32);
                if let Some(image) = gpu.render(&shapes, pw, ph, dpr) {
                    ui.set_gpu_sheet(image);
                }
                drawn = Some((view, w, h, mx, my));
                ui.set_gpu_drawn_zoom(view.zoom);
                ui.set_gpu_drawn_x(view.pan_x + mx);
                ui.set_gpu_drawn_y(view.pan_y + my);
                ui.set_gpu_width(tw);
                ui.set_gpu_height(th);
                let (_, worst, frames, _) = took.get();
                let now = start.elapsed();
                took.set((now, worst.max(now), frames, built));
                if log_times {
                    eprintln!("imagem {:.2} ms", start.elapsed().as_secs_f32() * 1000.0);
                }
            }
            RenderingState::RenderingTeardown => {
                sheet = None;
                drawn = None;
            }
            _ => {}
        });
    if result.is_err() {
        return;
    }
    // O tempo vai para a interface fora do desenho, para não pedir outra imagem.
    let weak = ui.as_weak();
    let timer = slint::Timer::default();
    timer.start(
        slint::TimerMode::Repeated,
        Duration::from_millis(500),
        move || {
            if let Some(ui) = weak.upgrade() {
                if ui.get_gpu() {
                    let (last, worst, frames, built) = shown.get();
                    shown.set((last, Duration::ZERO, 0, built));
                    ui.set_drawing_busy(frames > 1);
                    let ms = |d: Duration| d.as_secs_f32() * 1000.0;
                    let text = if frames > 1 {
                        // Imagens no ecrã; a folha só se redesenha quando o arrasto sai da
                        // margem ou o zoom muda, e então mostra-se quanto demorou.
                        if worst.is_zero() {
                            format!("{} img/s · folha {:.1} ms", frames * 2, ms(last))
                        } else {
                            format!(
                                "{} img/s · folha {:.1} ms ({:.1} formas) · máx {:.1}",
                                frames * 2,
                                ms(last),
                                ms(built),
                                ms(worst)
                            )
                        }
                    } else {
                        format!("{:.1} ms", ms(last))
                    };
                    if ui.get_render_text() != text.as_str() {
                        ui.set_render_text(text.into());
                    }
                }
            }
        },
    );
    std::mem::forget(timer);
}

/// As formas da folha vista com `at`, pelo desenho do núcleo, numa área de
/// `width` × `height` píxeis lógicos.
fn sheet_shapes(s: &State, at: View, width: f32, height: f32) -> Vec<rustsimu_core::scene::Shape> {
    use rustsimu_core::scene;
    use rustsimu_core::sheet_view::{Overlay, SheetTokens, SheetView};
    let view = SheetView {
        doc: s.doc(),
        selected_id: s.editor.selected,
        sim_running: s.look.simulation,
        is_dark: s.look.dark,
        tokens: if s.look.dark {
            SheetTokens::dark()
        } else {
            SheetTokens::light()
        },
        plain_wires: s.look.plain_wires,
        show_grid: s.look.grid.show,
        grid_density: s.look.grid.density,
        show_text_grid: s.look.grid.text,
        show_cell_bounds: s.look.grid.cells,
        show_texts: s.look.grid.texts,
        show_pin_numbers: s.look.grid.pin_numbers,
        show_terminals: s.look.grid.pin_numbers,
        show_cajetin: s.look.grid.cajetin,
        snap_to_grid: s.editor.grid_snap,
        language: s.lang,
        zoom: at.zoom,
        pan: scene::Vector::new(at.pan_x, at.pan_y),
        ..SheetView::new(s.doc(), &s.editor.chosen, &s.look.colors)
    };
    let size = scene::Size::new(width, height);
    let mut frame = scene::Frame::new(size);
    view.draw(&mut frame, &Overlay::default());
    frame.shapes
}

/// Entrega à interface o que a thread do desenho acabou.
fn start_worker(ui: &AppWindow) -> Worker {
    let weak = ui.as_weak();
    Worker::new(move |drawn| {
        // Copia os píxeis aqui, fora da thread da interface.
        let shown = match drawn {
            Drawn::Visible(frame, area, took) => {
                let buffer = pixels(&frame);
                weak.upgrade_in_event_loop(move |ui| {
                    ui.set_sheet(slint::Image::from_rgba8_premultiplied(buffer));
                    ui.set_drawn_zoom(area.view.zoom);
                    ui.set_drawn_x(area.view.pan_x);
                    ui.set_drawn_y(area.view.pan_y);
                    ui.set_drawn_width(area.width);
                    ui.set_drawn_height(area.height);
                    ui.set_render_text(format!("{} ms", took.as_millis()).into());
                })
            }
            Drawn::Overview(frame) => {
                let buffer = pixels(&frame);
                weak.upgrade_in_event_loop(move |ui| {
                    ui.set_overview(slint::Image::from_rgba8_premultiplied(buffer));
                })
            }
        };
        // Só falha quando a aplicação já está a fechar.
        let _ = shown;
    })
}

/// Depois de premir, soltar ou avançar a simulação: painel e folha.
fn after_sim_change(ui: &AppWindow, state: &mut State) {
    refresh_panel(ui, state);
    redraw(ui, state, true);
}

/// Mostra a ferramenta, a seleção e o que se pode fazer a seguir.
fn refresh_edit(ui: &AppWindow, state: &mut State) {
    panel::follow_selection(ui, state);
    let e = &state.editor;
    ui.set_modified(e.modified);
    ui.set_can_undo(e.can_undo());
    ui.set_can_redo(e.can_redo());
    ui.set_tool(match e.tool {
        Tool::Select => 0,
        Tool::Wire(tipo) if state::is_tube(tipo) => 2,
        Tool::Wire(_) => 1,
        Tool::Text => 3,
        Tool::Place(_) => 4,
        Tool::Junction => 5,
        Tool::Shape(shape) => 6 + shape_index(shape),
        Tool::Fill => 11,
    });
    let boxes: Vec<WirePiece> = (e.doc().items.iter())
        .filter(|i| e.chosen.contains(&i.id))
        .map(|i| {
            let (x1, y1, x2, y2) = rustsimu_core::transform::item_bounds(i);
            let [x1, y1, x2, y2] = [x1, y1, x2, y2].map(|v| v as f32);
            WirePiece { x1, y1, x2, y2 }
        })
        .collect();
    ui.set_has_selection(!boxes.is_empty());
    ui.set_can_paste(!state.clipboard.is_empty());
    ui.set_can_paste_info(state.copied_info.is_some());
    if state.gpu && state.drawn_choice != e.chosen {
        // As peças selecionadas mudam de cor na folha.
        state.drawn_choice.clone_from(&e.chosen);
        state.gpu_dirty = true;
        ui.window().request_redraw();
    }
    ui.set_selection(std::rc::Rc::new(slint::VecModel::from(boxes)).into());
    show_wire(ui, state, Vec::new());
    screens::refresh_chips(ui, state);
    ui.set_status(state.status().into());
}

/// O fio a meio: a ponta de onde sai e o caminho até ao dedo.
fn show_wire(ui: &AppWindow, state: &State, route: Vec<rustsimu_core::wires::Segment>) {
    let start = state.editor.wire_from().map(|p| (p, p));
    let pieces: Vec<WirePiece> = start
        .into_iter()
        .chain(route)
        .map(|(a, b)| WirePiece {
            x1: a.0 as f32,
            y1: a.1 as f32,
            x2: b.0 as f32,
            y2: b.1 as f32,
        })
        .collect();
    if pieces.is_empty() && ui.get_wire_preview().row_count() == 0 {
        return;
    }
    ui.set_wire_preview(ModelRc::new(VecModel::from(pieces)));
}

/// Depois de alterar o projeto: folha, peças usadas e lista.
fn edited(ui: &AppWindow, state: &mut State) {
    refresh_edit(ui, state);
    ui.set_sheet_background(view::background_index(state) as i32);
    ui.set_wire_thickness(state.doc().settings.line_thickness);
    view::show_headers(ui, state);
    redraw(ui, state, true);
    screens::refresh_used(ui, state);
    screens::refresh_list(ui, state);
}

/// Copiar, colar, selecionar, agrupar e mover a seleção, pelos menus e pelas teclas.
fn edit_op(ui: &AppWindow, state: &mut State, op: EditOp) {
    if state.running {
        return;
    }
    let lang = state.lang;
    let e = &mut state.editor;
    let count = e.chosen.len();
    let say: Option<String> = match op {
        EditOp::Copy | EditOp::Cut if count > 0 => {
            state.clipboard = e.copy();
            if op == EditOp::Cut {
                e.delete_selected();
                Some(lang.format("{} elemento(s) recortado(s).", &[&count]))
            } else {
                Some(lang.format("{} elemento(s) copiado(s).", &[&count]))
            }
        }
        EditOp::Paste | EditOp::PasteInPlace => {
            let pieces = state.clipboard.clone();
            if op == EditOp::Paste {
                let n = e.paste(pieces, Paste::Shifted(10));
                (n > 0).then(|| lang.format("{} elemento(s) colado(s).", &[&n]))
            } else {
                let n = e.paste(pieces, Paste::InPlace);
                (n > 0).then(|| lang.format("{} elemento(s) colado(s) na posição original.", &[&n]))
            }
        }
        EditOp::Duplicate => {
            let n = e.duplicate();
            (n > 0).then(|| lang.format("{} elemento(s) duplicado(s).", &[&n]))
        }
        EditOp::SelectAll => {
            e.select_all();
            let n = e.chosen.len();
            Some(lang.format("Todos os elementos selecionados (total: {}).", &[&n]))
        }
        EditOp::Deselect => {
            e.select(None);
            Some(lang.tr("Seleção anulada.").to_string())
        }
        EditOp::Invert => {
            e.invert_selection();
            let n = e.chosen.len();
            Some(lang.format("Seleção invertida ({} elementos).", &[&n]))
        }
        EditOp::Group => Some(match e.group() {
            Some(gid) => lang.format("{} elementos agrupados no Grupo #{}.", &[&count, &gid]),
            None => lang
                .tr("Selecione ao menos 2 elementos para agrupar (Ctrl+G).")
                .to_string(),
        }),
        EditOp::Ungroup => Some(match e.ungroup() {
            0 => lang
                .tr("Nenhum grupo encontrado na seleção atual (Ctrl+Shift+G).")
                .to_string(),
            n => lang.format(
                "Grupo(s) desagrupado(s) ({} elementos tornaram-se independentes).",
                &[&n],
            ),
        }),
        EditOp::RotateCcw => {
            e.transform(Op::RotateCcw);
            None
        }
        EditOp::MirrorV => {
            e.transform(Op::MirrorV);
            None
        }
        EditOp::Align if count > 0 => Some(if e.align_to_grid() {
            lang.tr("Elemento alinhado à grade.").to_string()
        } else {
            lang.tr("A seleção já está alinhada à grade.").to_string()
        }),
        EditOp::Left | EditOp::Right | EditOp::Up | EditOp::Down => {
            nudge(e, op, 1);
            None
        }
        EditOp::LeftFar | EditOp::RightFar | EditOp::UpFar | EditOp::DownFar => {
            nudge(e, op, 5);
            None
        }
        EditOp::CopyInfo => e.copy_info().map(|info| {
            state.copied_info = Some(info);
            let id = e.selected.unwrap_or_default();
            lang.format("Informações do elemento #{} copiadas.", &[&id])
        }),
        EditOp::PasteInfo => match &state.copied_info {
            Some(info) if e.paste_info(info) => {
                let id = e.selected.unwrap_or_default();
                Some(lang.format("Informações coladas no elemento #{}.", &[&id]))
            }
            _ => None,
        },
        _ => None,
    };
    edited(ui, state);
    if let Some(text) = say {
        ui.set_status(text.into());
    }
}

fn nudge(e: &mut Editor, op: EditOp, step: i32) {
    let (dx, dy) = match op {
        EditOp::Left | EditOp::LeftFar => (-step, 0),
        EditOp::Right | EditOp::RightFar => (step, 0),
        EditOp::Up | EditOp::UpFar => (0, -step),
        _ => (0, step),
    };
    e.nudge(dx, dy);
}

/// O separador da folha `index` foi arrastado `steps` posições.
fn page_moved(ui: &AppWindow, state: &mut State, index: usize, steps: i32) {
    if state.running || steps == 0 {
        return;
    }
    let last = state.editor.pages.len().saturating_sub(1) as i64;
    let to = (index as i64 + i64::from(steps)).clamp(0, last) as usize;
    let before = (state.editor.active, state.editor.pages.len());
    if state.editor.move_page(index, to) {
        pages_edited(ui, state, before);
        let text = state
            .lang
            .format("Folha movida para a posição {}.", &[&(to + 1)]);
        ui.set_status(text.into());
    }
}

/// Uma operação do menu do separador ou do menu Folha sobre a folha `index`.
fn page_op(ui: &AppWindow, state: &mut State, op: PageOp, index: usize) {
    use rustsimu_core::pages::{change_grid, grid_text, Grid, GridChange};
    if state.running || index >= state.editor.pages.len() {
        return;
    }
    let lang = state.lang;
    let before = (state.editor.active, state.editor.pages.len());
    let say = match op {
        PageOp::Rename => return screens::ask_page_name(ui, state, index),
        PageOp::Renumber => return screens::ask_page_number(ui, state, index),
        PageOp::Properties => {
            if index != state.editor.active {
                show_page(ui, state, index);
            }
            return screens::ask_page_properties(ui, state);
        }
        PageOp::InsertBefore | PageOp::InsertAfter => {
            let at = index + usize::from(op == PageOp::InsertAfter);
            state.editor.insert_page(at, lang);
            let at = state.editor.active + 1;
            if op == PageOp::InsertAfter {
                lang.format("Nova folha inserida na posição {}.", &[&at])
            } else {
                lang.format("Nova folha inserida antes da posição {}.", &[&at])
            }
        }
        PageOp::Delete if state.editor.pages.len() == 1 => {
            // Apagar a única folha é fechar o projeto, como no programa do computador.
            return request(ui, state, Pending::New);
        }
        PageOp::Delete => {
            if !state.editor.delete_page(index) {
                return;
            }
            lang.format("Folha {} excluída.", &[&(index + 1)])
        }
        PageOp::AddRow | PageOp::RemoveRow | PageOp::AddColumn | PageOp::RemoveColumn => {
            let change = match op {
                PageOp::AddRow => Grid::AddRow,
                PageOp::RemoveRow => Grid::RemoveRow,
                PageOp::AddColumn => Grid::AddColumn,
                _ => Grid::RemoveColumn,
            };
            let mut result = GridChange::Limit;
            state
                .editor
                .edit(|doc| result = change_grid(&mut doc.settings, change));
            grid_text(change, result, lang)
        }
    };
    pages_edited(ui, state, before);
    ui.set_status(say.into());
}

/// Depois de mudar as folhas: os separadores, a folha à vista e o desenho.
pub(crate) fn pages_edited(ui: &AppWindow, state: &mut State, before: (usize, usize)) {
    if before != (state.editor.active, state.editor.pages.len()) {
        page_changed(ui, state);
    } else {
        page_frame(ui, state);
    }
    edited(ui, state);
}

/// Nomes das folhas e tamanho da que está à vista, que mudam com as propriedades.
fn page_frame(ui: &AppWindow, state: &State) {
    ui.set_pages(page_names(state));
    let (w, h) = sheet::sheet_size(state.doc());
    ui.set_page_width(w);
    ui.set_page_height(h);
}

/// Desfazer ou refazer; a alteração pode ser noutra folha.
fn travel(ui: &AppWindow, state: &mut State, back: bool) {
    let page = state.editor.active;
    let count = state.editor.pages.len();
    let open = state.props.as_ref().map(|p| p.id);
    if back {
        state.editor.undo();
    } else {
        state.editor.redo();
    }
    if state.editor.active != page || state.editor.pages.len() != count {
        page_changed(ui, state);
    } else {
        page_frame(ui, state);
        if let Some(id) = open.filter(|id| state.editor.item(*id).is_some()) {
            // Com o painel aberto vê-se nele o que se desfez.
            state.editor.select(Some(id));
        }
    }
    edited(ui, state);
    panel::rebuild(ui, state);
}

fn toggle_sim(ui: &AppWindow, state: &mut State) {
    if state.running {
        state.stop();
        state.drive = None;
        ui.set_drive_open(false);
    } else {
        state.editor.set_tool(Tool::Select);
        ui.set_screen(0);
        state.start();
    }
    if ui.get_compact() {
        // A área da folha muda de tamanho.
        state.fitted = false;
        state.moved = false;
    }
    state.look.simulation = state.running;
    after_sim_change(ui, state);
    refresh_edit(ui, state);
    if state.fitted {
        return;
    }
    redraw(ui, state, false);
}

/// As formas pela ordem do menu Inserir: ferramentas 6 a 10.
const SHAPES: [rustsimu_core::editing::Shape; 5] = {
    use rustsimu_core::editing::Shape;
    [
        Shape::TextField,
        Shape::Line,
        Shape::Rect,
        Shape::Circle,
        Shape::Arc,
    ]
};

fn shape_index(shape: rustsimu_core::editing::Shape) -> i32 {
    SHAPES.iter().position(|s| *s == shape).unwrap_or(0) as i32
}

/// 0 selecionar, 1 fio, 2 tubo, 3 texto, 5 nó, 6 campo de texto, 7 linha, 8 retângulo,
/// 9 círculo, 10 arco, 11 balde (4 é colocar uma peça, que se escolhe na biblioteca).
fn pick_tool(ui: &AppWindow, state: &mut State, index: i32) {
    let tool = match index {
        1 => Tool::Wire(state.wire_kind),
        2 => Tool::Wire(state.tube_kind),
        3 => Tool::Text,
        5 => Tool::Junction,
        6..=10 => Tool::Shape(SHAPES[(index - 6) as usize]),
        11 => Tool::Fill,
        _ => Tool::Select,
    };
    state.editor.set_tool(tool);
    refresh_edit(ui, state);
}

/// Cria a janela e liga tudo. Serve ao computador e ao Android.
fn build(path: Option<PathBuf>, folders: Folders) -> Result<AppWindow, slint::PlatformError> {
    let ui = AppWindow::new()?;
    let state = Rc::new(RefCell::new(State::new(
        folders,
        PanelModels::attach(&ui),
        start_worker(&ui),
    )));

    if std::env::var("RUSTSIMU_GPU").as_deref() != Ok("0") {
        draw_on_gpu(&ui, &state);
    }

    let texts = ui.global::<I18n>();
    texts.on_translate(|key, lang| language(lang).tr(&key).into());
    texts.on_fill(|key, value, lang| language(lang).format(&key, &[&value]).into());
    let own = AppLanguage::ALL.iter().map(|l| l.label());
    let names = std::iter::once("").chain(own).map(SharedString::from);
    ui.set_languages(ModelRc::new(VecModel::from(names.collect::<Vec<_>>())));
    {
        let mut s = state.borrow_mut();
        s.lang = s.saved_language().unwrap_or_else(AppLanguage::from_system);
        s.editor.lang = s.lang;
        show_language(&ui, &s);
        ui.set_theme_mode(view::saved_mode(&s));
        s.look.dark = ui.get_dark();
        s.look.plain_wires = s.saved_plain_wires();
        s.look.colors = s.saved_wire_colors();
        s.load_editing();
        wiring_shown(&ui, &s);
        view::show(&ui, &s);
        ui.set_wire_colors(!s.look.plain_wires);
        refresh_projects(&ui, &mut s);
        show_example(&ui, &mut s);
        if let Some(path) = path {
            open_file(&ui, &mut s, &path);
        }
        s.start_recovery();
        recover::ask(&ui, &s);
        screens::refresh_library(&ui, &mut s);
    }

    // Cada callback só precisa da janela e do estado.
    macro_rules! on {
        ($connect:ident, |$ui:ident, $s:ident $(, $arg:ident)*| $body:expr) => {{
            let (weak, st) = (ui.as_weak(), state.clone());
            ui.$connect(move |$($arg),*| {
                if let Some($ui) = weak.upgrade() {
                    let $s = &mut *st.borrow_mut();
                    $body;
                }
            });
        }};
    }

    on!(on_show_page, |ui, s, index| show_page(
        &ui,
        s,
        index.max(0) as usize
    ));
    on!(on_sheet_resized, |ui, s| {
        if !s.moved {
            s.fitted = false;
        }
        redraw(&ui, s, false)
    });
    on!(on_fit, |ui, s| {
        // Já ajustada: num ecrã pequeno, alterna entre o desenho e a folha inteira.
        if !s.moved {
            s.whole_sheet = !s.whole_sheet;
        }
        s.fitted = false;
        redraw(&ui, s, false)
    });
    on!(on_screen_changed, |ui, s| {
        if ui.get_screen() != 0 {
            panel::close(&ui, s);
        }
        screens::refresh_list(&ui, s)
    });
    on!(on_wire_colors_toggled, |ui, s| {
        let plain = !s.look.plain_wires;
        s.set_plain_wires(plain);
        ui.set_wire_colors(!plain);
        redraw(&ui, s, true)
    });
    on!(on_theme_changed, |ui, s| {
        s.set_theme(ui.get_dark());
        redraw(&ui, s, true);
        screens::refresh_library(&ui, s);
        screens::refresh_chips(&ui, s)
    });

    on!(on_theme_picked, |ui, s| view::theme_picked(&ui, s));
    on!(on_view_option, |ui, s, kind, value| {
        if let Some(choice) = view::Choice::from_ui(kind, value) {
            view::apply(&ui, s, choice);
        }
    });
    on!(on_view_dialog, |ui, s| screens::ask_view(&ui, s));
    on!(on_xref_dialog, |ui, s| xrefs::open(&ui, s));
    on!(on_wire_colors_dialog, |ui, s| conductors::open(&ui, s));
    on!(on_help_dialog, |ui, s| help::open_help(&ui, s));
    on!(on_about_dialog, |ui, s| help::open_about(&ui, s));
    on!(on_wire_color_hex, |ui, s, row, text| conductors::hex(
        &ui,
        s,
        row as usize,
        &text
    ));
    on!(on_wire_color_pick, |ui, s, row, swatch| conductors::pick(
        &ui,
        s,
        row as usize,
        swatch as usize
    ));
    on!(on_wire_color_swap, |ui, s| conductors::swap(&ui, s));
    on!(on_wire_colors_reset, |ui, s| conductors::reset(&ui, s));
    on!(on_xref_search, |ui, s, query| xrefs::search(&ui, s, &query));
    on!(on_xref_go, |ui, s, index| xrefs::go(&ui, s, index as usize));
    on!(on_zoom_op, |ui, s, op| {
        if let Some(op) = view::ZoomOp::from_ui(op) {
            view::zoom(&ui, s, op);
        }
    });
    // O rato passa pela folha sem botão carregado: guias a partir do ponto da grelha.
    // O rato passa pela folha sem botão carregado: coordenadas, leitura do tubo e guias.
    on!(on_sheet_hover, |ui, s, x, y| {
        view::pointer_at(&ui, s, x, y);
        if s.look.grid.guides && matches!(s.gesture, touch::Gesture::Idle) {
            let (wx, wy) = s.view.to_world(x, y);
            let at = s.editor.grid_point(wx, wy);
            view::show_guides(&ui, s, Some(at), &Default::default());
        }
    });
    on!(on_sheet_left, |ui, s| {
        ui.set_tube_text("".into());
        view::show_guides(&ui, s, None, &Default::default())
    });

    // Simulação
    on!(on_toggle_sim, |ui, s| toggle_sim(&ui, s));
    on!(on_pause_sim, |ui, s| {
        s.paused = !s.paused;
        ui.set_status(s.status().into());
        refresh_panel(&ui, s)
    });
    on!(on_step_sim, |ui, s| {
        s.paused = true;
        s.step(s.tick_ms());
        ui.set_status(s.status().into());
        after_sim_change(&ui, s)
    });
    on!(on_command_pressed, |ui, s, page, id| {
        if drive::open(&ui, s, page as usize, id) {
            return;
        }
        s.press(page as usize, id);
        after_sim_change(&ui, s)
    });
    on!(on_command_test, |ui, s, page, id| drive::test(
        &ui,
        s,
        page as usize,
        id
    ));
    on!(on_drive_setpoint_changed, |ui, s, value| drive::set_point(
        &ui, s, value
    ));
    on!(on_drive_mode_chosen, |ui, s, mode| drive::set_mode(
        &ui, s, mode
    ));
    on!(on_sim_all_pages_toggled, |ui, s| {
        s.sim_all_pages = !s.sim_all_pages;
        ui.set_sim_all_pages(s.sim_all_pages);
        let key = if s.sim_all_pages {
            "Simulação multipágina ativada."
        } else {
            "Simulação restrita à folha atual."
        };
        ui.set_status(s.lang.tr(key).into());
        after_sim_change(&ui, s)
    });
    on!(on_command_released, |ui, s, page, id| {
        s.release(page as usize, id);
        after_sim_change(&ui, s)
    });
    on!(on_reading_reset, |ui, s, id| {
        s.reset_timer(id);
        let text = s
            .lang
            .tr("Temporizador reiniciado para o início da contagem.");
        ui.set_status(text.into());
        after_sim_change(&ui, s)
    });

    // Edição
    on!(on_pick_tool, |ui, s, index| {
        // Esc, ou outra ferramenta, desiste do zoom numa área.
        s.zoom_area = false;
        pick_tool(&ui, s, index)
    });
    on!(on_pick_chip, |ui, s, index| screens::pick_chip(
        &ui,
        s,
        index as usize
    ));
    on!(on_undo, |ui, s| travel(&ui, s, true));
    on!(on_redo, |ui, s| travel(&ui, s, false));
    on!(on_rotate, |ui, s| {
        s.editor.transform(Op::RotateCw);
        edited(&ui, s)
    });
    on!(on_mirror, |ui, s| {
        s.editor.transform(Op::MirrorH);
        edited(&ui, s)
    });
    on!(on_delete_selected, |ui, s| {
        s.editor.delete_selected();
        edited(&ui, s)
    });
    on!(on_edit_op, |ui, s, op| edit_op(&ui, s, op));
    on!(on_edit_selected, |ui, s| panel::open(&ui, s));
    on!(on_props_close, |ui, s| panel::close(&ui, s));
    on!(on_props_tab, |ui, s, links| panel::pick_tab(&ui, s, links));
    on!(on_props_typed, |ui, s, i, second, text| panel::typed(
        &ui,
        s,
        i as usize,
        second,
        text.into()
    ));
    on!(on_props_accepted, |ui, s| panel::rebuild(&ui, s));
    on!(on_props_chosen, |ui, s, i, choice| panel::chosen(
        &ui,
        s,
        i as usize,
        choice as usize
    ));
    on!(on_add_page, |ui, s| {
        s.editor.add_page(s.lang);
        page_changed(&ui, s);
        edited(&ui, s)
    });
    on!(on_page_moved, |ui, s, index, steps| page_moved(
        &ui,
        s,
        index as usize,
        steps
    ));
    on!(on_page_op, |ui, s, op, index| page_op(
        &ui,
        s,
        op,
        index as usize
    ));

    // Biblioteca, lista e formulários
    on!(on_library_pick_domain, |ui, s, domain| {
        s.catalog.domain = domain as u8;
        s.catalog.open = None;
        screens::refresh_library(&ui, s)
    });
    on!(on_library_search, |ui, s, query| {
        s.catalog.query = query.into();
        screens::refresh_library(&ui, s)
    });
    on!(on_library_row, |ui, s, i| screens::pick_row(
        &ui, s, i as usize
    ));
    on!(on_library_used, |ui, s, i| screens::pick_used(
        &ui, s, i as usize
    ));
    on!(on_part_toggled, |ui, s, i| screens::toggle_line(
        &ui, s, i as usize
    ));
    on!(on_part_clicked, |ui, s, i| screens::ask_line(
        &ui, s, i as usize
    ));
    on!(on_edit_currency, |ui, s| screens::ask_currency(&ui, s));
    on!(on_add_line, |ui, s| screens::add_line(&ui, s));
    on!(on_export_csv, |ui, s| screens::export_csv(&ui, s));
    on!(on_form_accept, |ui, s| screens::accept(&ui, s));
    on!(on_form_extra_clicked, |ui, s| screens::form_extra(&ui, s));
    on!(on_print_dialog, |ui, s| screens::print_dialog(&ui, s));
    on!(on_project_properties, |ui, s| screens::ask_project(&ui, s));
    on!(on_repeat_part, |ui, s| screens::repeat_part(&ui, s));
    on!(on_insert_image, |ui, s| screens::insert_image(&ui, s));
    on!(on_sheet_image, |ui, s, path| screens::sheet_image(
        &ui,
        s,
        PathBuf::from(path.as_str())
    ));
    on!(on_library_dropped, |ui, s, index, x, y| screens::drop_part(
        &ui,
        s,
        index as usize,
        x,
        y
    ));
    on!(on_recovery_chosen, |ui, s, choice| recover::chosen(
        &ui, s, choice
    ));
    on!(on_wiring_toggled, |ui, s, which| toggle_wiring(
        &ui, s, which
    ));
    on!(on_report_send, |ui, s| report::send(&ui, s));
    on!(on_report_pick_images, |ui, s| report::pick_images(&ui, s));
    on!(on_report_remove_image, |ui, s, i| report::remove_image(
        &ui,
        s,
        i.max(0) as usize
    ));
    on!(on_report_image, |ui, s, path| report::add_image(
        &ui,
        s,
        PathBuf::from(path.as_str())
    ));
    on!(on_form_choice_changed, |ui, s, i| {
        screens::form_choice_changed(&ui, s, i)
    });
    on!(on_export_dialog, |ui, s| screens::export_dialog(&ui, s));
    on!(on_export_region, |ui, s, f| screens::export_region(
        &ui, s, f
    ));
    on!(on_export_done, |ui, s, path, error, print| {
        screens::export_done(&ui, s, &path, &error, print)
    });

    // Projetos
    on!(on_save, |ui, s| {
        s.pending = None;
        save(&ui, s)
    });
    on!(on_new_project, |ui, s| request(&ui, s, Pending::New));
    on!(on_quit_requested, |ui, s| request(&ui, s, Pending::Quit));
    {
        let (weak, st) = (ui.as_weak(), state.clone());
        ui.on_save_outside(move || {
            let Some(ui) = weak.upgrade() else { return };
            if st.borrow().folders.device {
                screens::save_outside(&ui, &mut st.borrow_mut());
            } else {
                #[cfg(not(target_os = "android"))]
                desktop::save_as(&ui, &st, false);
            }
        });
        #[cfg(not(target_os = "android"))]
        {
            let (weak, st) = (ui.as_weak(), state.clone());
            ui.on_save_copy(move || {
                if let Some(ui) = weak.upgrade() {
                    desktop::save_as(&ui, &st, true);
                }
            });
            let (weak, st) = (ui.as_weak(), state.clone());
            ui.on_pick_file(move || {
                if let Some(ui) = weak.upgrade() {
                    desktop::open(&ui, &st);
                }
            });
        }
    }
    on!(on_forget_recent, |ui, s, index| {
        let path = usize::try_from(index)
            .ok()
            .and_then(|i| s.listed.get(i).cloned());
        if path.is_some_and(|p| s.forget(&p)) {
            refresh_projects(&ui, s);
            ui.set_status(s.lang.tr("Projeto removido da lista recente.").into());
        }
    });
    on!(on_clear_recents, |ui, s| {
        s.clear_recents();
        refresh_projects(&ui, s);
        ui.set_status(s.lang.tr("Lista de últimos arquivos limpa.").into());
    });
    on!(on_open_project, |ui, s, index| {
        // Índice negativo: o exemplo.
        let next = match usize::try_from(index) {
            Ok(i) => s.listed.get(i).cloned().map(Pending::Open),
            Err(_) => Some(Pending::Example),
        };
        if let Some(next) = next {
            request(&ui, s, next);
        }
    });
    on!(on_open_example, |ui, s, index| {
        let path = usize::try_from(index)
            .ok()
            .and_then(|i| s.folders.examples.get(i).cloned());
        if let Some(path) = path {
            request(&ui, s, Pending::Sample(path));
        }
    });
    on!(on_received, |ui, s, path, error| {
        let path = PathBuf::from(path.as_str());
        if screens::wants_sheet_image(s, &path) {
            if error.is_empty() {
                screens::sheet_image(&ui, s, path);
            }
        } else if report::wants_image(&ui, s) {
            if error.is_empty() {
                report::add_image(&ui, s, path);
            }
        } else if error.is_empty() && !s.folders.device {
            // No computador abre-se o próprio ficheiro, sem cópia.
            request(&ui, s, Pending::Open(path));
        } else if error.is_empty() {
            request(&ui, s, Pending::Received(path));
        } else {
            ui.set_status(
                (s.lang)
                    .format("Não abriu o arquivo: {}", &[&s.lang.tr(&error)])
                    .into(),
            );
        }
    });
    on!(on_exported, |ui, s, error| {
        // O .zip do relatório foi salvo: segue-se a issue.
        let then = s.open_after.borrow_mut().take();
        if let Some(url) = then.filter(|_| error.is_empty()) {
            report::open_url(&ui, s, url);
        }
        let status = if error.is_empty() {
            s.lang.tr("Salvo no aparelho.").to_string()
        } else {
            s.lang.format("Não salvou: {}", &[&s.lang.tr(&error)])
        };
        ui.set_status(status.into());
    });
    on!(on_language_picked, |ui, s, choice| {
        // A primeira opção segue o sistema.
        let picked = usize::try_from(choice - 1)
            .ok()
            .and_then(|i| AppLanguage::ALL.get(i).copied());
        s.set_language(picked);
        language_changed(&ui, s)
    });
    on!(on_unsaved_save, |ui, s| {
        ui.set_unsaved_open(false);
        if save(&ui, s) {
            if let Some(next) = s.pending.take() {
                proceed(&ui, s, next);
            }
        }
    });
    on!(on_unsaved_discard, |ui, s| {
        ui.set_unsaved_open(false);
        if let Some(next) = s.pending.take() {
            proceed(&ui, s, next);
        }
    });

    touch::connect(&ui, &state);

    // Relógio da simulação, ao ritmo definido na folha.
    let (weak, st) = (ui.as_weak(), Rc::downgrade(&state));
    let period = Duration::from_millis(state.borrow().tick_ms().max(10));
    let tick = move || {
        if let (Some(ui), Some(st)) = (weak.upgrade(), st.upgrade()) {
            let s = &mut *st.borrow_mut();
            if s.running && !s.paused {
                s.step(s.tick_ms());
                after_sim_change(&ui, s);
            }
        }
    };
    let (weak, st) = (ui.as_weak(), Rc::downgrade(&state));
    let ticks = std::cell::Cell::new(0u32);
    let keep = move || {
        if let Some(st) = st.upgrade() {
            st.borrow_mut().store_recovery();
            ticks.set(ticks.get().wrapping_add(1));
            if ticks.get().is_multiple_of(state::AUTO_SAVE_TICKS) {
                if let Some(ui) = weak.upgrade() {
                    auto_save(&ui, &mut st.borrow_mut());
                }
            }
        }
    };
    let s = state.borrow();
    s.clock.start(slint::TimerMode::Repeated, period, tick);
    s.recovery_clock
        .start(slint::TimerMode::Repeated, state::RECOVERY_PERIOD, keep);
    drop(s);

    Ok(ui)
}

/// Mostra nos menus como os fios reagem a colocar e mover peças.
pub(crate) fn wiring_shown(ui: &AppWindow, s: &State) {
    ui.set_wire_connect(s.editor.wiring.connect);
    ui.set_wire_disconnect(s.editor.wiring.disconnect);
}

/// Editar › Conectar fios ao inserir (0) ou Desconectar fios ao mover (1), com as
/// mensagens do programa Iced.
fn toggle_wiring(ui: &AppWindow, s: &mut State, which: i32) {
    let lang = s.lang;
    let w = &mut s.editor.wiring;
    let text = if which == 0 {
        w.connect = !w.connect;
        let on = if w.connect { "Ativada" } else { "Desativada" };
        lang.format("Autoconexão de terminais: {}", &[&lang.tr(on)])
    } else {
        w.disconnect = !w.disconnect;
        let on = if w.disconnect {
            "Ativado"
        } else {
            "Desativado"
        };
        lang.format("Desconectar ao mover: {}", &[&lang.tr(on)])
    };
    s.save_editing();
    wiring_shown(ui, s);
    ui.set_status(text.into());
}

/// Gravação automática: um projeto com ficheiro próprio e alterações salva-se sozinho,
/// fora da simulação. Um projeto sem ficheiro fica na cópia de recuperação.
fn auto_save(ui: &AppWindow, s: &mut State) {
    if !s.auto_save || !s.editor.modified || s.running {
        return;
    }
    let Some(path) = s.own_file() else {
        return;
    };
    if save_to(ui, s, &path) {
        let text = s.lang.format("Salvo automaticamente em {}.", &[&s.name]);
        ui.set_status(text.into());
    }
}

/// Abre a aplicação no computador, com um projeto ou uma pasta de projetos.
pub fn run(path: Option<PathBuf>) -> Result<(), slint::PlatformError> {
    use rustsimu_core::paths;
    let examples = paths::find_bundled_projects_dir();
    let listed = path.is_some();
    let (file, dir) = match path {
        Some(p) if p.is_dir() => (None, p),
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
    // Preferências, recentes e cópias de recuperação, à parte das do programa Iced.
    let private = rustsimu_core::recovery::state_dir().join("slint");
    if let Err(e) = std::fs::create_dir_all(&private) {
        eprintln!("Sem pasta para as preferências: {e}");
    }
    let folders = Folders {
        projects: dir,
        private: Some(private),
        device: false,
        listed,
        examples: projects::examples(&examples),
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
    ui.set_examples(ModelRc::new(VecModel::from(names)));
    ui.set_can_pick(true);
    // `RUSTSIMU_APARELHO=1` mostra a interface dos aparelhos (sem barra de menus), para a ver
    // sem um tablet.
    ui.set_desktop(std::env::var_os("RUSTSIMU_APARELHO").is_none());
    // Fechar a janela com alterações por salvar pergunta primeiro, como trocar de projeto.
    let weak = ui.as_weak();
    ui.window().on_close_requested(move || {
        let Some(ui) = weak.upgrade() else {
            return slint::CloseRequestResponse::HideWindow;
        };
        if ui.get_modified() {
            ui.invoke_quit_requested();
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
    ui.set_can_pick(true);
    let weak = ui.as_weak();
    let activity = app.clone();
    ui.on_export_file(move |path, name| {
        if let Err(e) = picker::export(&activity, &path, &name) {
            if let Some(ui) = weak.upgrade() {
                ui.invoke_exported(e.to_string().into());
            }
        }
    });
    let weak = ui.as_weak();
    let activity = app.clone();
    ui.on_pick_image(move || {
        if let Err(e) = picker::show_images(&activity) {
            if let Some(ui) = weak.upgrade() {
                ui.invoke_received("".into(), e.to_string().into());
            }
        }
    });
    let weak = ui.as_weak();
    let activity = app.clone();
    ui.on_open_url(move |url| {
        if let Err(e) = picker::open_url(&activity, &url) {
            if let Some(ui) = weak.upgrade() {
                ui.set_status(e.to_string().into());
            }
        }
    });
    let weak = ui.as_weak();
    let activity = app.clone();
    ui.on_print_file(move |path, name| {
        if let Err(e) = picker::print(&activity, &path, &name) {
            if let Some(ui) = weak.upgrade() {
                ui.invoke_exported(e.to_string().into());
            }
        }
    });
    let weak = ui.as_weak();
    ui.on_pick_file(move || {
        if let Err(e) = picker::show(&app) {
            if let Some(ui) = weak.upgrade() {
                ui.invoke_received("".into(), e.to_string().into());
            }
        }
    });
    picker::attach(&ui);
    ui.run().expect("ciclo de eventos");
}
