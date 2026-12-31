//! Pôr o desenho da folha no ecrã, pela placa gráfica ou pela thread do desenho.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use web_time::{Duration, Instant};

use slint::{ComponentHandle, SharedPixelBuffer};

use crate::app::state::State;
use crate::app::worker::{Area, Drawn, Worker};
use crate::app::{gpu, pace};
use crate::sheet::{self, simulation, Frame, View};
use crate::AppWindow;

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
        let drawing = (ui.app().get_compact() && !state.whole_sheet)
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
    ui.app().set_view_zoom(view.zoom);
    ui.app().set_view_x(view.pan_x);
    ui.app().set_view_y(view.pan_y);
    ui.app().set_zoom_text(
        format!(
            "{} %",
            rustsimu_core::sheet::viewport::zoom_percent(view.zoom)
        )
        .into(),
    );
    // A folha na placa gráfica não depende destas propriedades: pede-se a imagem.
    if ui.app().get_gpu() {
        ui.window().request_redraw();
    }
}

/// Pede o desenho da folha; volta a exportá-la se ela pode ter mudado.
pub(crate) fn redraw(ui: &AppWindow, state: &mut State, reexport: bool) {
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
pub(crate) fn view_moved(ui: &AppWindow, st: &Rc<RefCell<State>>) {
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

pub(crate) fn pixels(frame: &Frame) -> SharedPixelBuffer<slint::Rgba8Pixel> {
    let mut buffer = SharedPixelBuffer::new(frame.width, frame.height);
    buffer.make_mut_bytes().copy_from_slice(&frame.rgba);
    buffer
}

/// O tempo do último desenho da folha na placa gráfica, o do mais lento e o das formas, e as imagens
/// que apareceram no ecrã, desde a última vez que se mostrou.
#[derive(Clone, Copy, Default)]
struct Times {
    last: Duration,
    worst: Duration,
    frames: u32,
    built: Duration,
}

impl Times {
    /// Como se lê na barra de baixo. Com a folha a mexer, as imagens por segundo; a folha só se redesenha
    /// quando o arrasto sai da margem ou o zoom muda, e então mostra-se quanto demorou.
    fn text(self) -> String {
        let ms = |d: Duration| d.as_secs_f32() * 1000.0;
        if self.frames <= 1 {
            return format!("{:.1} ms", ms(self.last));
        }
        let start = format!("{} img/s · folha {:.1} ms", self.frames * 2, ms(self.last));
        if self.worst.is_zero() {
            return start;
        }
        let (built, worst) = (ms(self.built), ms(self.worst));
        format!("{start} ({built:.1} formas) · máx {worst:.1}")
    }
}

/// A textura pronta: a vista e o tamanho da folha com que foi desenhada, e a margem à volta, em
/// píxeis lógicos.
#[derive(Clone, Copy)]
struct Texture {
    view: View,
    size: (f32, f32),
    margin: (f32, f32),
}

/// A folha desenhada na placa gráfica.
struct GpuDrawing {
    sheet: Option<gpu::GpuSheet>,
    texture: Option<Texture>,
    /// O último zoom visto e quando mudou: durante um gesto de zoom a textura só se estica.
    zoom_seen: (f32, Instant),
    times: Rc<Cell<Times>>,
    /// Para medir: o tempo de cada imagem na saída de erros.
    log_times: bool,
}

impl GpuDrawing {
    /// Contexto novo (por exemplo, ao voltar de outra aplicação no Android): a textura antiga já
    /// não existe.
    fn setup(&mut self, api: &slint::GraphicsAPI) {
        self.texture = None;
        self.sheet = gpu::GpuSheet::on(api);
    }

    /// Com o zoom a mudar várias vezes seguidas (dois dedos, roda do rato), as letras mudariam de
    /// tamanho em cada imagem e o femtovg teria de as preparar todas: estica-se a textura pronta e
    /// a folha nítida vem quando o gesto para.
    fn zooming(&mut self, zoom: f32) -> bool {
        let now = Instant::now();
        let changed = zoom != self.zoom_seen.0;
        let zooming = changed && now.duration_since(self.zoom_seen.1) < Duration::from_millis(120);
        if changed {
            self.zoom_seen = (zoom, now);
        }
        zooming
    }

    /// Antes de cada imagem: desenha a folha, se a textura pronta já não servir.
    fn draw(&mut self, ui: &AppWindow, s: &mut State) {
        let size = (ui.get_sheet_width(), ui.get_sheet_height());
        let view = s.view;
        // A textura cobre a vista com meia vista de margem para cada lado: ao arrastar dentro
        // dela, a imagem só se desloca (`gpu-drawn-*` no Slint).
        let covers = self.texture.is_some_and(|t| {
            t.view.zoom == view.zoom
                && t.size == size
                && (view.pan_x - t.view.pan_x).abs() <= t.margin.0
                && (view.pan_y - t.view.pan_y).abs() <= t.margin.1
        });
        let stretch =
            self.zooming(view.zoom) && !s.gpu_dirty && self.texture.is_some_and(|t| t.size == size);
        if stretch {
            let weak = ui.as_weak();
            slint::Timer::single_shot(Duration::from_millis(150), move || {
                if let Some(ui) = weak.upgrade() {
                    ui.window().request_redraw();
                }
            });
        }
        let mut times = self.times.get();
        times.frames += 1;
        self.times.set(times);
        if (covers || stretch) && !s.gpu_dirty {
            return;
        }
        s.gpu_dirty = false;
        // Dentro da margem a textura fica onde está, e só se refaz nela o que mudou.
        let at = self.texture.filter(|_| covers).map_or(view, |t| t.view);
        self.render(ui, s, at, size);
    }

    /// Desenha a textura toda, com a margem, e diz à janela onde ela fica.
    fn render(&mut self, ui: &AppWindow, s: &State, view: View, (w, h): (f32, f32)) {
        let Some(gpu) = &mut self.sheet else {
            return;
        };
        let start = Instant::now();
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
        let shapes = sheet_shapes(s, around, tw, th);
        let built = start.elapsed();
        let same_place = self
            .texture
            .is_some_and(|t| t.view == view && t.size == (w, h));
        let (pw, ph) = ((tw * dpr).round() as u32, (th * dpr).round() as u32);
        let app = ui.app();
        if let Some(image) = gpu.render(shapes, same_place, pw, ph, dpr) {
            app.set_gpu_sheet(image);
        }
        self.texture = Some(Texture {
            view,
            size: (w, h),
            margin: (mx, my),
        });
        app.set_gpu_drawn_zoom(view.zoom);
        app.set_gpu_drawn_x(view.pan_x + mx);
        app.set_gpu_drawn_y(view.pan_y + my);
        app.set_gpu_width(tw);
        app.set_gpu_height(th);
        let times = self.times.get();
        let last = start.elapsed();
        self.times.set(Times {
            last,
            worst: times.worst.max(last),
            built,
            ..times
        });
        if self.log_times {
            eprintln!("imagem {:.2} ms", start.elapsed().as_secs_f32() * 1000.0);
        }
    }
}

/// Desenha a folha na placa gráfica a cada imagem, se o Slint desenhar com OpenGL.
pub(crate) fn draw_on_gpu(ui: &AppWindow, state: &Rc<RefCell<State>>) {
    use slint::RenderingState;
    let times = Rc::new(Cell::new(Times::default()));
    let mut drawing = GpuDrawing {
        sheet: None,
        texture: None,
        zoom_seen: (0.0, Instant::now()),
        times: times.clone(),
        log_times: measuring(),
    };
    let (weak, st) = (ui.as_weak(), Rc::downgrade(state));
    let result = ui
        .window()
        .set_rendering_notifier(move |when, api| match when {
            RenderingState::RenderingSetup => {
                drawing.setup(api);
                if drawing.sheet.is_none() {
                    return;
                }
                if let (Some(ui), Some(st)) = (weak.upgrade(), st.upgrade()) {
                    st.borrow_mut().gpu = true;
                    ui.app().set_gpu(true);
                }
            }
            RenderingState::BeforeRendering => {
                if drawing.sheet.is_none() {
                    return;
                }
                if let (Some(ui), Some(st)) = (weak.upgrade(), st.upgrade()) {
                    if let Ok(mut s) = st.try_borrow_mut() {
                        drawing.draw(&ui, &mut s);
                    }
                }
            }
            RenderingState::AfterRendering => {
                if let (Some(ui), Some(st)) = (weak.upgrade(), st.upgrade()) {
                    simulation::seen(&ui, &st);
                }
                if !pace::on() {
                    return;
                }
                // Depois de esta ir para o ecrã: regista-a e pede a seguinte.
                let weak = weak.clone();
                slint::Timer::single_shot(Duration::ZERO, move || {
                    pace::note("imagem", Duration::ZERO);
                    if let Some(ui) = weak.upgrade() {
                        ui.window().request_redraw();
                    }
                });
            }
            RenderingState::RenderingTeardown => {
                drawing.sheet = None;
                drawing.texture = None;
            }
            _ => {}
        });
    if result.is_ok() && measuring() {
        show_times(ui, times);
    }
}

/// Com `RUSTSIMU_TEMPOS=1`, o tempo de cada imagem vê-se na barra de baixo e na saída de erros. É para
/// quem afina o desenho; quem usa o programa não o vê.
fn measuring() -> bool {
    #[cfg(target_arch = "wasm32")]
    return crate::app::desktop::mede() > 0;
    #[cfg(not(target_arch = "wasm32"))]
    std::env::var_os("RUSTSIMU_TEMPOS").is_some()
}

/// O tempo vai para a interface fora do desenho, para não pedir outra imagem.
fn show_times(ui: &AppWindow, times: Rc<Cell<Times>>) {
    let weak = ui.as_weak();
    let timer = slint::Timer::default();
    timer.start(
        slint::TimerMode::Repeated,
        Duration::from_millis(500),
        move || {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            if !ui.app().get_gpu() {
                return;
            }
            let now = times.get();
            times.set(Times {
                worst: Duration::ZERO,
                frames: 0,
                ..now
            });
            ui.app().set_drawing_busy(now.frames > 1);
            let text = now.text();
            if ui.app().get_render_text() != text.as_str() {
                ui.app().set_render_text(text.into());
            }
        },
    );
    std::mem::forget(timer);
}

/// As formas da folha vista com `at`, pelo desenho do núcleo, numa área de
/// `width` × `height` píxeis lógicos.
fn sheet_shapes(
    s: &State,
    at: View,
    width: f32,
    height: f32,
) -> Vec<rustsimu_core::base::scene::Shape> {
    use rustsimu_core::base::scene;
    use rustsimu_core::sheet::sheet_view::{SheetTokens, SheetView};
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
        language: s.lang,
        zoom: at.zoom,
        pan: scene::Vector::new(at.pan_x, at.pan_y),
        ..SheetView::new(s.doc(), &s.editor.chosen, &s.look.colors)
    };
    let size = scene::Size::new(width, height);
    let mut frame = scene::Frame::new(size);
    view.draw(&mut frame);
    frame.shapes
}

/// Entrega à interface o que a thread do desenho acabou.
pub(crate) fn start_worker(ui: &AppWindow) -> Worker {
    let weak = ui.as_weak();
    Worker::new(move |drawn| {
        // Copia os píxeis aqui, fora da thread da interface.
        let shown = match drawn {
            Drawn::Visible(frame, area, took) => {
                let buffer = pixels(&frame);
                weak.upgrade_in_event_loop(move |ui| {
                    ui.app()
                        .set_sheet(slint::Image::from_rgba8_premultiplied(buffer));
                    ui.app().set_drawn_zoom(area.view.zoom);
                    ui.app().set_drawn_x(area.view.pan_x);
                    ui.app().set_drawn_y(area.view.pan_y);
                    ui.app().set_drawn_width(area.width);
                    ui.app().set_drawn_height(area.height);
                    if measuring() {
                        ui.app()
                            .set_render_text(format!("{} ms", took.as_millis()).into());
                    }
                })
            }
            Drawn::Overview(frame) => {
                let buffer = pixels(&frame);
                weak.upgrade_in_event_loop(move |ui| {
                    ui.app()
                        .set_overview(slint::Image::from_rgba8_premultiplied(buffer));
                })
            }
        };
        // Só falha quando a aplicação já está a fechar.
        let _ = shown;
    })
}
