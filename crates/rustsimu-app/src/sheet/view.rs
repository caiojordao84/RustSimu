//! Exibir: tema, grelha, encaixe, grade de texto e fundo da folha. No computador vêm do
//! menu Exibir; no tablet e no telemóvel, da janela "Configurações...".

use slint::Model;

use crate::app::link::{on, Link};
use crate::app::state::State;
use crate::sheet::draw::redraw;
use crate::sheet::edit::{edited, show_wire};
use crate::sheet::editor::Tool;
use crate::sheet::{screens, touch, view};
use crate::AppWindow;
use rustsimu_core::model::GridDensity;
use rustsimu_core::project::wires::WIRE_THICKNESSES;
use rustsimu_core::sheet::pages::SHEET_BACKGROUNDS;

/// O que um item do menu Exibir muda.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Choice {
    Grid(bool),
    Snap(bool),
    Density(GridDensity),
    TextGrid(bool),
    /// Índice em [`SHEET_BACKGROUNDS`].
    Background(usize),
    Cells(bool),
    Guides(bool),
    Crosshair(bool),
    Headers(bool),
    Texts(bool),
    PinNumbers(bool),
    Cajetin(bool),
    /// Nível de `WIRE_THICKNESSES`.
    Thickness(i32),
    Library(bool),
    /// Só a folha, sem painéis; não fica guardado.
    SheetOnly(bool),
}

impl Choice {
    /// Do Slint: `kind` 0 grelha, 1 encaixe, 2 espaçamento, 3 grade de texto, 4 fundo,
    /// 5 limites das células, 6 guias, 7 mira, 8 cabeçalhos, 9 TAGs e textos,
    /// 10 números dos bornes, 11 carimbo, 12 espessura dos fios (o nível), 13 biblioteca,
    /// 14 só a folha.
    pub fn from_ui(kind: i32, value: i32) -> Option<Self> {
        let index = usize::try_from(value).ok()?;
        Some(match kind {
            0 => Choice::Grid(value != 0),
            1 => Choice::Snap(value != 0),
            2 => Choice::Density(*GridDensity::ALL.get(index)?),
            3 => Choice::TextGrid(value != 0),
            4 if index < SHEET_BACKGROUNDS.len() => Choice::Background(index),
            5 => Choice::Cells(value != 0),
            6 => Choice::Guides(value != 0),
            7 => Choice::Crosshair(value != 0),
            8 => Choice::Headers(value != 0),
            9 => Choice::Texts(value != 0),
            10 => Choice::PinNumbers(value != 0),
            11 => Choice::Cajetin(value != 0),
            13 => Choice::Library(value != 0),
            14 => Choice::SheetOnly(value != 0),
            12 if WIRE_THICKNESSES.iter().any(|(l, _)| *l == value) => Choice::Thickness(value),
            _ => return None,
        })
    }
}

/// Índice do fundo da folha à vista.
pub fn background_index(s: &State) -> usize {
    let now = s.doc().settings.sheet_bg_color;
    SHEET_BACKGROUNDS
        .iter()
        .position(|(color, _)| *color == now)
        .unwrap_or(0)
}

/// Mostra no menu o que está escolhido.
pub fn show(ui: &AppWindow, s: &State) {
    ui.app().set_grid_shown(s.look.grid.show);
    ui.app().set_grid_snap(s.editor.grid_snap);
    let density = GridDensity::ALL
        .iter()
        .position(|d| *d == s.look.grid.density);
    ui.app().set_grid_density(density.unwrap_or(1) as i32);
    ui.app().set_text_grid(s.look.grid.text);
    let g = s.look.grid;
    ui.app().set_cell_bounds(g.cells);
    ui.app().set_align_guides(g.guides);
    ui.app().set_crosshair(g.crosshair);
    ui.app().set_keep_headers(g.headers);
    ui.app().set_show_texts(g.texts);
    ui.app().set_show_pin_numbers(g.pin_numbers);
    ui.app().set_show_cajetin(g.cajetin);
    ui.app().set_library_shown(g.library);
    show_headers(ui, s);
    ui.app().set_sheet_background(background_index(s) as i32);
    ui.app().set_wire_thickness(s.doc().settings.line_thickness);
}

/// Aplica uma escolha e diz na barra de estado o que mudou.
pub fn apply(ui: &AppWindow, s: &mut State, choice: Choice) {
    let lang = s.lang;
    let say = |on, yes, no| lang.tr(if on { yes } else { no }).to_string();
    let status = match choice {
        Choice::Grid(on) => {
            s.look.grid.show = on;
            say(on, "Grade visível.", "Grade oculta.")
        }
        Choice::Snap(on) => {
            s.editor.grid_snap = on;
            say(on, "Ajuste à grade ativado.", "Ajuste à grade desativado.")
        }
        Choice::Density(density) => {
            s.look.grid.density = density;
            lang.format("Densidade da grade: {}.", &[&lang.tr(density.label())])
        }
        Choice::TextGrid(on) => {
            s.look.grid.text = on;
            say(
                on,
                "Grade de alinhamento de texto visível.",
                "Grade de alinhamento de texto oculta.",
            )
        }
        Choice::Cells(on) => {
            s.look.grid.cells = on;
            say(
                on,
                "Limites internos das células da grade visíveis.",
                "Limites das células da grade ocultos.",
            )
        }
        Choice::Guides(on) => {
            s.look.grid.guides = on;
            if !on {
                ui.app().set_guides(Default::default());
            }
            say(
                on,
                "Guias de alinhamento entre elementos ativadas.",
                "Guias de alinhamento desativadas.",
            )
        }
        Choice::Crosshair(on) => {
            s.look.grid.crosshair = on;
            say(
                on,
                "Mira em toda a folha ativada.",
                "Mira em toda a folha desativada.",
            )
        }
        Choice::Headers(on) => {
            s.look.grid.headers = on;
            say(
                on,
                "Cabeçalhos da grade mantidos visíveis ao rolar.",
                "Cabeçalhos fixos da grade desativados.",
            )
        }
        Choice::Texts(on) => {
            s.look.grid.texts = on;
            say(on, "Textos e nomes visíveis.", "Textos e nomes ocultos.")
        }
        Choice::PinNumbers(on) => {
            s.look.grid.pin_numbers = on;
            say(
                on,
                "Indicadores de bornes/terminais visíveis.",
                "Indicadores de bornes/terminais ocultos.",
            )
        }
        Choice::Cajetin(on) => {
            s.look.grid.cajetin = on;
            say(on, "Carimbo da folha visível.", "Carimbo da folha oculto.")
        }
        Choice::Library(on) => {
            s.look.grid.library = on;
            say(on, "Painéis laterais restaurados.", "Biblioteca recolhida.")
        }
        Choice::SheetOnly(on) => {
            ui.app().set_sheet_only(on);
            if on {
                crate::sheet::panel::close(ui, s);
            }
            say(
                on,
                "Apenas a folha. Esc restaura os painéis.",
                "Painéis laterais restaurados.",
            )
        }
        Choice::Thickness(level) => {
            s.editor.edit(|doc| doc.settings.line_thickness = level);
            edited(ui, s);
            let name = WIRE_THICKNESSES
                .iter()
                .find(|(l, _)| *l == level)
                .map_or("", |(_, n)| n);
            lang.format("Espessura dos fios: {}.", &[&lang.tr(name)])
        }
        Choice::Background(index) => {
            let color = SHEET_BACKGROUNDS[index].0;
            s.editor.edit(|doc| doc.settings.sheet_bg_color = color);
            edited(ui, s);
            match color {
                None => lang
                    .tr("Cor de fundo da folha restaurada para o padrão do tema.")
                    .to_string(),
                Some(rgb) => lang.format(
                    "Cor de fundo da folha alterada para #{}.",
                    &[&format_args!("{rgb:06X}")],
                ),
            }
        }
    };
    if !matches!(choice, Choice::Background(_) | Choice::Thickness(_)) {
        s.save_editing();
    }
    show(ui, s);
    ui.app().set_status(status.into());
    redraw(ui, s, true);
}

/// O rato em `(x, y)` (píxeis da folha): as coordenadas na barra de estado e, a simular,
/// a leitura do tubo que passa por ali.
pub fn pointer_at(ui: &AppWindow, s: &mut State, x: f32, y: f32) {
    let (wx, wy) = s.view.to_world(x, y);
    s.cursor_world = Some((wx, wy));
    // O ponto da grelha, onde estão os fios e os tubos.
    let at = s.editor.grid_point(wx, wy);
    ui.app()
        .set_cursor_text(format!("X {} · Y {}", at.0, at.1).into());
    let tube = if s.running {
        rustsimu_core::sheet::sheet_view::tube_reading_at(s.doc(), at).unwrap_or_default()
    } else {
        String::new()
    };
    if tube.is_empty() && ui.app().get_tube_text().is_empty() {
        return;
    }
    ui.app().set_tube_x(x);
    ui.app().set_tube_y(y);
    ui.app().set_tube_text(tube.into());
}

/// Comandos de zoom do menu Exibir.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ZoomOp {
    /// 100 %.
    Reset,
    /// O tamanho que a folha tem no papel.
    RealSize,
    /// As peças e os fios a encher a área.
    Drawing,
    /// O próximo arrasto escolhe a área.
    Area,
    Previous,
    /// O último ponto do rato (ou a peça escolhida) no meio.
    Center,
    In,
    Out,
}

impl ZoomOp {
    pub fn from_ui(op: i32) -> Option<Self> {
        use ZoomOp::*;
        [Reset, RealSize, Drawing, Area, Previous, Center, In, Out]
            .get(usize::try_from(op).ok()?)
            .copied()
    }
}

/// Muda a vista e mostra-a (a imagem estica logo; o desenho nítido vem depois).
fn set_view(ui: &AppWindow, s: &mut State, view: crate::sheet::View, status: String) {
    s.zoom_history.push(s.view);
    s.view = view;
    s.moved = true;
    crate::sheet::draw::show_view(ui, s.view);
    ui.app().set_status(status.into());
    redraw(ui, s, false);
}

pub fn zoom(ui: &AppWindow, s: &mut State, op: ZoomOp) {
    use rustsimu_core::sheet::viewport::{real_size_zoom, ZOOM_100};
    let (w, h) = (ui.get_sheet_width(), ui.get_sheet_height());
    if w < 1.0 || h < 1.0 {
        return;
    }
    let lang = s.lang;
    let mut view = s.view;
    let status = match op {
        ZoomOp::Reset | ZoomOp::RealSize | ZoomOp::In | ZoomOp::Out => {
            let zoom = match op {
                ZoomOp::Reset => ZOOM_100,
                ZoomOp::RealSize => real_size_zoom(),
                ZoomOp::In => view.zoom * 1.15,
                _ => view.zoom / 1.15,
            };
            view.zoom_around(zoom, w / 2.0, h / 2.0);
            match op {
                ZoomOp::RealSize => lang
                    .tr("A folha no tamanho do papel (aproximado).")
                    .to_string(),
                _ => lang.format(
                    "Zoom: {} %",
                    &[&rustsimu_core::sheet::viewport::zoom_percent(view.zoom)],
                ),
            }
        }
        ZoomOp::Drawing => match crate::sheet::drawing_area(s.doc()) {
            Some(area) => {
                view = crate::sheet::View::fit_area(area, w, h);
                lang.tr("Zoom ajustado ao conteúdo dos elementos.")
                    .to_string()
            }
            None => {
                ui.app()
                    .set_status(lang.tr("A folha não tem peças.").into());
                return;
            }
        },
        ZoomOp::Area => {
            s.zoom_area = true;
            let text = lang.tr("Zoom Janela: arraste um retângulo sobre a área a ampliar.");
            ui.app().set_status(text.into());
            return;
        }
        ZoomOp::Previous => {
            let text = match s.zoom_history.pop() {
                Some(previous) => {
                    s.view = previous;
                    s.moved = true;
                    crate::sheet::draw::show_view(ui, s.view);
                    redraw(ui, s, false);
                    lang.tr("Zoom anterior restaurado.")
                }
                None => lang.tr("Nenhum histórico de zoom anterior."),
            };
            ui.app().set_status(text.into());
            return;
        }
        ZoomOp::Center => {
            let (sw, sh) = crate::sheet::sheet_size(s.doc());
            let chosen = s
                .editor
                .selected
                .and_then(|id| s.doc().items.iter().find(|i| i.id == id))
                .map(|i| (i.x1 as f32, i.y1 as f32));
            let (tx, ty) = s.cursor_world.or(chosen).unwrap_or((sw / 2.0, sh / 2.0));
            view.center_on(tx, ty, w, h);
            lang.format(
                "Visualização centralizada em ({}, {}).",
                &[&format_args!("{tx:.0}"), &format_args!("{ty:.0}")],
            )
        }
    };
    set_view(ui, s, view, status);
}

/// Põe a peça escolhida no meio da folha, sem mudar o zoom.
pub fn center_on_selected(ui: &AppWindow, s: &mut State) {
    let Some(item) = s.editor.selected_item() else {
        return;
    };
    let (x1, y1, x2, y2) = rustsimu_core::symbols::identity::item_bounds(item);
    let at = ((x1 + x2) as f32 / 2.0, (y1 + y2) as f32 / 2.0);
    center(ui, s, s.view, at);
}

/// Põe um ponto da folha ao centro, ampliado se a folha estiver pequena.
pub fn look_at(ui: &AppWindow, s: &mut State, at: (f32, f32)) {
    let mut view = s.view;
    view.zoom = view.zoom.max(rustsimu_core::sheet::viewport::ZOOM_100);
    center(ui, s, view, at);
}

fn center(ui: &AppWindow, s: &mut State, mut view: crate::sheet::View, at: (f32, f32)) {
    let (w, h) = (ui.get_sheet_width(), ui.get_sheet_height());
    view.center_on(at.0, at.1, w, h);
    let status = ui.app().get_status().to_string();
    set_view(ui, s, view, status);
}

/// Fim do arrasto de "Zoom numa área", entre dois pontos do ecrã.
pub fn zoom_to_area(ui: &AppWindow, s: &mut State, a: (f32, f32), b: (f32, f32)) {
    s.zoom_area = false;
    let (w, h) = (ui.get_sheet_width(), ui.get_sheet_height());
    match s.view.zoom_to_rect(a, b, w, h) {
        Some(view) => {
            let text = s.lang.tr("Zoom na área escolhida.").to_string();
            set_view(ui, s, view, text);
        }
        None => ui
            .app()
            .set_status(s.lang.tr("Área pequena demais para ampliar.").into()),
    }
}

/// Os nomes e o meio de cada coluna e linha, em unidades da folha, para os cabeçalhos
/// que ficam à vista quando a margem sai do ecrã.
pub fn show_headers(ui: &AppWindow, s: &State) {
    use rustsimu_core::project::xref::CellGrid;
    use slint::{ModelRc, VecModel};
    let cells = CellGrid::of(s.doc());
    let label = |pos: f32, text: String| crate::HeaderLabel {
        pos,
        text: text.into(),
    };
    let cols: Vec<_> = (0..cells.cols)
        .map(|c| label(cells.col_center(c), CellGrid::col_label(c)))
        .collect();
    let rows: Vec<_> = (0..cells.rows)
        .map(|r| label(cells.row_center(r), CellGrid::row_label(r)))
        .collect();
    ui.app().set_header_cols(ModelRc::new(VecModel::from(cols)));
    ui.app().set_header_rows(ModelRc::new(VecModel::from(rows)));
}

/// Guias de alinhamento a partir de `at` (unidades da folha), sem os elementos `skip`.
pub fn show_guides(
    ui: &AppWindow,
    s: &State,
    at: Option<(i32, i32)>,
    skip: &std::collections::HashSet<i32>,
) {
    use slint::{ModelRc, VecModel};
    let lines = match at {
        Some(at) if s.look.grid.guides && !s.running => {
            rustsimu_core::editing::alignment_guides(&s.doc().items, at, skip)
        }
        _ => Vec::new(),
    };
    if lines.is_empty() && ui.app().get_guides().row_count() == 0 {
        return;
    }
    let pieces: Vec<crate::WirePiece> = lines
        .into_iter()
        .map(|(a, b)| crate::WirePiece {
            x1: a.0 as f32,
            y1: a.1 as f32,
            x2: b.0 as f32,
            y2: b.1 as f32,
        })
        .collect();
    ui.app().set_guides(ModelRc::new(VecModel::from(pieces)));
}

/// Tema: 0 o do sistema, 1 claro, 2 escuro. Fica guardado.
pub fn theme_picked(ui: &AppWindow, s: &mut State) {
    let mode = ui.app().get_theme_mode();
    s.save_theme(match mode {
        1 => Some(false),
        2 => Some(true),
        _ => None,
    });
}

/// O tema guardado, para o arranque.
pub fn saved_mode(s: &State) -> i32 {
    match s.saved_theme() {
        Some(false) => 1,
        Some(true) => 2,
        None => 0,
    }
}

/// Liga o que muda a vista e o que o rato mostra ao passar.
pub(crate) fn connect(ui: &AppWindow, link: &Link) {
    on!(ui.app(), link, on_sheet_resized, |ui, s| {
        if !s.moved {
            s.fitted = false;
        }
        redraw(ui, s, false)
    });
    on!(ui.app(), link, on_panels_resized, |ui, s| {
        s.panels = (ui.app().get_left_width(), ui.app().get_right_width());
        s.save_editing();
    });
    on!(ui.app(), link, on_fit, |ui, s| {
        // Já ajustada: num ecrã pequeno, alterna entre o desenho e a folha inteira.
        if !s.moved {
            s.whole_sheet = !s.whole_sheet;
        }
        s.fitted = false;
        redraw(ui, s, false)
    });
    on!(ui.app(), link, on_wire_colors_toggled, |ui, s| {
        let plain = !s.look.plain_wires;
        s.set_plain_wires(plain);
        ui.app().set_wire_colors(!plain);
        redraw(ui, s, true)
    });
    on!(ui.app(), link, on_theme_changed, |ui, s| {
        s.set_theme(ui.app().get_dark());
        redraw(ui, s, true);
        screens::refresh_library(ui, s);
        screens::refresh_chips(ui, s)
    });
    on!(ui.app(), link, on_theme_picked, |ui, s| theme_picked(ui, s));
    on!(ui.app(), link, on_view_option, |ui, s, kind, value| {
        if let Some(choice) = view::Choice::from_ui(kind, value) {
            apply(ui, s, choice);
        }
    });
    on!(ui.app(), link, on_zoom_op, |ui, s, op| {
        if let Some(op) = view::ZoomOp::from_ui(op) {
            zoom(ui, s, op);
        }
    });
    // O rato passa pela folha sem botão carregado: coordenadas, leitura do tubo e guias.
    on!(ui.app(), link, on_sheet_hover, |ui, s, x, y| {
        pointer_at(ui, s, x, y);
        if matches!(s.editor.tool, Tool::Place(_) | Tool::Circuit(_)) && !s.running {
            let tool = s.editor.tool.clone();
            screens::show_landing(ui, s, &tool, x, y);
        }
        let idle = matches!(s.gesture, touch::Gesture::Idle) && !s.running;
        if idle && s.editor.wire_from().is_some() {
            // Entre dois cliques, o fio e as formas acompanham o rato.
            let (wx, wy) = s.view.to_world(x, y);
            let route = s.editor.wire_preview(wx, wy, s.reach());
            show_wire(ui, s, route);
        }
        if s.look.grid.guides && matches!(s.gesture, touch::Gesture::Idle) {
            let (wx, wy) = s.view.to_world(x, y);
            let at = s.editor.grid_point(wx, wy);
            show_guides(ui, s, Some(at), &Default::default());
        }
    });
    on!(ui.app(), link, on_sheet_left, |ui, s| {
        ui.app().set_tube_text("".into());
        screens::leave_landing(ui, s);
        if s.editor.wire_from().is_some() {
            show_wire(ui, s, Vec::new());
        }
        show_guides(ui, s, None, &Default::default())
    });
}

#[cfg(test)]
mod tests;
