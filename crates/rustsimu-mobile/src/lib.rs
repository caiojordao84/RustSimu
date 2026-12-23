//! RustSimu para tablet e telemóvel (Fase 11).
//!
//! Abre, edita, simula e salva projetos. A folha é desenhada pelo núcleo com o
//! `tiny-skia`; a lógica vem toda de `rustsimu-core`. Aqui liga-se ao Slint: `state` tem
//! o que está aberto, `screens` enche a biblioteca, a lista e os formulários, `panel` as propriedades, e `touch`
//! traduz os dedos.

pub mod bundled;
pub mod catalog;
pub mod editor;
mod panel;
#[cfg(target_os = "android")]
mod picker;
pub mod projects;
pub mod properties;
mod screens;
pub mod sheet;
mod state;
mod touch;
pub mod worker;

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

use rustsimu_core::i18n::AppLanguage;
use rustsimu_core::model::ProjectDocument;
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
            .tr("Também pode tocar nos botões diretamente na folha. Dois dedos ampliam; um dedo arrasta.")
            .into(),
    );
}

/// Refaz o que vem traduzido deste lado.
fn language_changed(ui: &AppWindow, state: &mut State) {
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
    state.editor = Editor::new(project.pages, project.active_page_index, project.parts);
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
            true
        }
        Err(e) => {
            ui.set_status(
                (state.lang)
                    .format(
                        "Não abriu {}: {}",
                        &[&file_name(path), &e.text_in(state.lang)],
                    )
                    .into(),
            );
            false
        }
    }
}

/// Abre o ficheiro que o seletor do aparelho devolveu; só fica na lista o que abriu.
fn open_received(ui: &AppWindow, state: &mut State, path: &Path) {
    if !open_file(ui, state, path) {
        let _ = std::fs::remove_file(path);
        return;
    }
    match projects::keep(path, &state.folders.projects) {
        Ok(kept) => state.file = Some(kept),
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

fn proceed(ui: &AppWindow, state: &mut State, next: Pending) {
    state.editor.modified = false;
    match next {
        Pending::Open(path) => {
            open_file(ui, state, &path);
        }
        Pending::Received(path) => open_received(ui, state, &path),
        Pending::Example => show_example(ui, state),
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
        None => {
            screens::ask_name(ui, state);
            false
        }
    }
}

fn save_to(ui: &AppWindow, state: &mut State, path: &Path) -> bool {
    if let Err(e) = state.write(path) {
        let e = e.text_in(state.lang);
        ui.set_status(state.lang.format("Não salvou: {}", &[&e]).into());
        return false;
    }
    state.file = Some(path.into());
    state.name = file_name(path);
    state.saved();
    ui.set_file_name(state.name.as_str().into());
    ui.set_modified(false);
    ui.set_status(state.lang.format("Salvo: {}", &[&state.name]).into());
    refresh_projects(ui, state);
    true
}

/// Atualiza a lista de projetos do menu.
fn refresh_projects(ui: &AppWindow, state: &mut State) {
    state.listed = projects::list(&state.folders.projects);
    let names: Vec<SharedString> = state.listed.iter().map(|p| file_name(p).into()).collect();
    ui.set_projects(ModelRc::new(VecModel::from(names)));
}

/// Os comandos de todas as folhas: carrega-se no botão de uma e vê-se o efeito noutra.
fn command_rows(state: &State) -> Vec<Command> {
    let lang = state.lang;
    let several = state.editor.pages.len() > 1;
    let mut rows = Vec::new();
    for (page, sheet) in state.editor.pages.iter().enumerate() {
        let (controls, protections) = commands::sheet_commands(&sheet.doc);
        let title = match sheet.name.trim() {
            "" => state.lang.format("Folha {}", &[&(page + 1)]),
            name => format!("{} · {name}", page + 1),
        };
        let mut sheet_title = several.then(|| title.to_uppercase());
        for (items, protection) in [(controls, false), (protections, true)] {
            for (i, item) in items.into_iter().enumerate() {
                let heading = match (i, protection) {
                    (0, false) => sheet_title
                        .take()
                        .unwrap_or(lang.tr("Comandos").to_uppercase()),
                    (0, true) => match sheet_title.take() {
                        Some(title) => {
                            format!("{title} · {}", lang.tr("Proteções").to_uppercase())
                        }
                        None => lang.tr("Proteções").to_uppercase(),
                    },
                    _ => String::new(),
                };
                let on = sheet.doc.sim.get(item.id).manual_latched;
                let key = if protection {
                    commands::protection_label(item, on)
                } else {
                    commands::control_label(item, on)
                };
                rows.push(Command {
                    page: page as i32,
                    id: item.id,
                    heading: heading.into(),
                    tag: item.tag.trim().into(),
                    name: state.lang.part_name(item).into(),
                    label: state.lang.tr(key).into(),
                    on,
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
    let readings: Vec<Reading> = commands::readings(state.lang, state.doc(), 30)
        .into_iter()
        .map(|(tag, value)| Reading {
            tag: tag.into(),
            value: value.into(),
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
fn show_view(ui: &AppWindow, view: View) {
    ui.set_view_zoom(view.zoom);
    ui.set_view_x(view.pan_x);
    ui.set_view_y(view.pan_y);
    ui.set_zoom_text(format!("{:.0} %", view.zoom * 100.0 / 3.0).into());
}

/// Pede o desenho da folha; volta a exportá-la se ela pode ter mudado.
fn redraw(ui: &AppWindow, state: &mut State, reexport: bool) {
    let Some(area) = visible_area(ui, state) else {
        return;
    };
    show_view(ui, state.view);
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
    });
    let bounds = e.selected_item().map(rustsimu_core::transform::item_bounds);
    ui.set_has_selection(bounds.is_some());
    if let Some((x1, y1, x2, y2)) = bounds {
        ui.set_selection_x(x1 as f32);
        ui.set_selection_y(y1 as f32);
        ui.set_selection_width((x2 - x1) as f32);
        ui.set_selection_height((y2 - y1) as f32);
    }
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
    redraw(ui, state, true);
    screens::refresh_used(ui, state);
    screens::refresh_list(ui, state);
}

/// Desfazer ou refazer; a alteração pode ser noutra folha.
fn travel(ui: &AppWindow, state: &mut State, back: bool) {
    let page = state.editor.active;
    let open = state.props.as_ref().map(|p| p.id);
    if back {
        state.editor.undo();
    } else {
        state.editor.redo();
    }
    if state.editor.active != page {
        page_changed(ui, state);
    } else if let Some(id) = open.filter(|id| state.editor.item(*id).is_some()) {
        // Com o painel aberto vê-se nele o que se desfez.
        state.editor.selected = Some(id);
    }
    edited(ui, state);
    panel::rebuild(ui, state);
}

fn toggle_sim(ui: &AppWindow, state: &mut State) {
    if state.running {
        state.stop();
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

fn pick_tool(ui: &AppWindow, state: &mut State, index: i32) {
    let tool = match index {
        1 => Tool::Wire(state.wire_kind),
        2 => Tool::Wire(state.tube_kind),
        3 => Tool::Text,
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

    let texts = ui.global::<I18n>();
    texts.on_translate(|key, lang| language(lang).tr(&key).into());
    texts.on_fill(|key, value, lang| language(lang).format(&key, &[&value]).into());
    let own = AppLanguage::ALL.iter().map(|l| l.label());
    let names = std::iter::once("").chain(own).map(SharedString::from);
    ui.set_languages(ModelRc::new(VecModel::from(names.collect::<Vec<_>>())));
    {
        let mut s = state.borrow_mut();
        s.lang = s.saved_language().unwrap_or_else(AppLanguage::from_system);
        show_language(&ui, &s);
        if let Some(dark) = s.saved_theme() {
            ui.set_dark(dark);
        }
        s.look.dark = ui.get_dark();
        s.look.plain_wires = s.saved_plain_wires();
        ui.set_wire_colors(!s.look.plain_wires);
        refresh_projects(&ui, &mut s);
        show_example(&ui, &mut s);
        if let Some(path) = path {
            open_file(&ui, &mut s, &path);
        }
        if let Some((project, file)) = s.start_recovery() {
            let (name, status) = match file.as_deref().map(file_name) {
                Some(name) => {
                    let status = s
                        .lang
                        .format("Recuperou as alterações por salvar de {}.", &[&name]);
                    (name, status)
                }
                None => (
                    s.lang.tr("Projeto recuperado").to_string(),
                    s.lang.tr("Recuperou as alterações por salvar.").to_string(),
                ),
            };
            show_project(&ui, &mut s, &name, file, project);
            s.editor.modified = true;
            refresh_edit(&ui, &mut s);
            ui.set_status(status.into());
        }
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
        screens::refresh_library(&ui, s)
    });

    on!(on_theme_picked, |ui, s| {
        s.look.dark = ui.get_dark();
        s.save_theme()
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
        s.press(page as usize, id);
        after_sim_change(&ui, s)
    });
    on!(on_command_released, |ui, s, page, id| {
        s.release(page as usize, id);
        after_sim_change(&ui, s)
    });

    // Edição
    on!(on_pick_tool, |ui, s, index| pick_tool(&ui, s, index));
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
    on!(on_form_extra_clicked, |ui, s| screens::remove_line(&ui, s));

    // Projetos
    on!(on_save, |ui, s| {
        s.pending = None;
        save(&ui, s)
    });
    on!(on_new_project, |ui, s| request(&ui, s, Pending::New));
    on!(on_save_outside, |ui, s| screens::save_outside(&ui, s));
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
    on!(on_received, |ui, s, path, error| {
        if error.is_empty() {
            request(&ui, s, Pending::Received(PathBuf::from(path.as_str())));
        } else {
            ui.set_status(
                (s.lang)
                    .format("Não abriu o arquivo: {}", &[&s.lang.tr(&error)])
                    .into(),
            );
        }
    });
    on!(on_exported, |ui, s, error| {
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
    let st = Rc::downgrade(&state);
    let keep = move || {
        if let Some(st) = st.upgrade() {
            st.borrow_mut().store_recovery();
        }
    };
    let s = state.borrow();
    s.clock.start(slint::TimerMode::Repeated, period, tick);
    s.recovery_clock
        .start(slint::TimerMode::Repeated, state::RECOVERY_PERIOD, keep);
    drop(s);

    Ok(ui)
}

/// Abre a aplicação no computador, com um projeto ou uma pasta de projetos.
pub fn run(path: Option<PathBuf>) -> Result<(), slint::PlatformError> {
    let (file, dir) = match path {
        Some(p) if p.is_dir() => (None, p),
        Some(p) => {
            let dir = p.parent().map(Path::to_path_buf).unwrap_or_default();
            (Some(p), dir)
        }
        None => (None, PathBuf::from(".")),
    };
    let folders = Folders {
        projects: dir,
        private: None,
    };
    let ui = build(file, folders)?;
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
