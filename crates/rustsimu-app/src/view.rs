//! Exibir: tema, grelha, encaixe, grade de texto e fundo da folha. No computador vêm do
//! menu Exibir; no tablet e no telemóvel, da janela "Configurações...".

use rustsimu_core::model::GridDensity;
use rustsimu_core::pages::SHEET_BACKGROUNDS;

use slint::Model;

use rustsimu_core::wires::WIRE_THICKNESSES;

use crate::state::State;
use crate::{edited, redraw, AppWindow};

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
    ui.set_grid_shown(s.look.grid.show);
    ui.set_grid_snap(s.editor.grid_snap);
    let density = GridDensity::ALL
        .iter()
        .position(|d| *d == s.look.grid.density);
    ui.set_grid_density(density.unwrap_or(1) as i32);
    ui.set_text_grid(s.look.grid.text);
    let g = s.look.grid;
    ui.set_cell_bounds(g.cells);
    ui.set_align_guides(g.guides);
    ui.set_crosshair(g.crosshair);
    ui.set_keep_headers(g.headers);
    ui.set_show_texts(g.texts);
    ui.set_show_pin_numbers(g.pin_numbers);
    ui.set_show_cajetin(g.cajetin);
    ui.set_library_shown(g.library);
    show_headers(ui, s);
    ui.set_sheet_background(background_index(s) as i32);
    ui.set_wire_thickness(s.doc().settings.line_thickness);
}

/// Aplica uma escolha e diz na barra de estado o que mudou.
pub fn apply(ui: &AppWindow, s: &mut State, choice: Choice) {
    let lang = s.lang;
    let status = match choice {
        Choice::Grid(on) => {
            s.look.grid.show = on;
            lang.tr(if on {
                "Grade visível."
            } else {
                "Grade oculta."
            })
            .to_string()
        }
        Choice::Snap(on) => {
            s.editor.grid_snap = on;
            lang.tr(if on {
                "Ajuste à grade ativado."
            } else {
                "Ajuste à grade desativado."
            })
            .to_string()
        }
        Choice::Density(density) => {
            s.look.grid.density = density;
            lang.format("Densidade da grade: {}.", &[&lang.tr(density.label())])
        }
        Choice::TextGrid(on) => {
            s.look.grid.text = on;
            lang.tr(if on {
                "Grade de alinhamento de texto visível."
            } else {
                "Grade de alinhamento de texto oculta."
            })
            .to_string()
        }
        Choice::Cells(on) => {
            s.look.grid.cells = on;
            lang.tr(if on {
                "Limites internos das células da grade visíveis."
            } else {
                "Limites das células da grade ocultos."
            })
            .to_string()
        }
        Choice::Guides(on) => {
            s.look.grid.guides = on;
            if !on {
                ui.set_guides(Default::default());
            }
            lang.tr(if on {
                "Guias de alinhamento entre elementos ativadas."
            } else {
                "Guias de alinhamento desativadas."
            })
            .to_string()
        }
        Choice::Crosshair(on) => {
            s.look.grid.crosshair = on;
            lang.tr(if on {
                "Mira em toda a folha ativada."
            } else {
                "Mira em toda a folha desativada."
            })
            .to_string()
        }
        Choice::Headers(on) => {
            s.look.grid.headers = on;
            lang.tr(if on {
                "Cabeçalhos da grade mantidos visíveis ao rolar."
            } else {
                "Cabeçalhos fixos da grade desativados."
            })
            .to_string()
        }
        Choice::Texts(on) => {
            s.look.grid.texts = on;
            lang.tr(if on {
                "Textos e nomes visíveis."
            } else {
                "Textos e nomes ocultos."
            })
            .to_string()
        }
        Choice::PinNumbers(on) => {
            s.look.grid.pin_numbers = on;
            lang.tr(if on {
                "Indicadores de bornes/terminais visíveis."
            } else {
                "Indicadores de bornes/terminais ocultos."
            })
            .to_string()
        }
        Choice::Cajetin(on) => {
            s.look.grid.cajetin = on;
            lang.tr(if on {
                "Carimbo da folha visível."
            } else {
                "Carimbo da folha oculto."
            })
            .to_string()
        }
        Choice::Library(on) => {
            s.look.grid.library = on;
            lang.tr(if on {
                "Painéis laterais restaurados."
            } else {
                "Biblioteca recolhida."
            })
            .to_string()
        }
        Choice::SheetOnly(on) => {
            ui.set_sheet_only(on);
            if on {
                crate::panel::close(ui, s);
            }
            lang.tr(if on {
                "Apenas a folha. Esc restaura os painéis."
            } else {
                "Painéis laterais restaurados."
            })
            .to_string()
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
    ui.set_status(status.into());
    redraw(ui, s, true);
}

/// O rato em `(x, y)` (píxeis da folha): as coordenadas na barra de estado e, a simular,
/// a leitura do tubo que passa por ali.
pub fn pointer_at(ui: &AppWindow, s: &mut State, x: f32, y: f32) {
    let (wx, wy) = s.view.to_world(x, y);
    s.cursor_world = Some((wx, wy));
    // Como no Iced: o ponto da grelha, onde estão os fios e os tubos.
    let at = s.editor.grid_point(wx, wy);
    ui.set_cursor_text(format!("X {} · Y {}", at.0, at.1).into());
    let tube = if s.running {
        rustsimu_core::sheet_view::tube_reading_at(s.doc(), at).unwrap_or_default()
    } else {
        String::new()
    };
    if tube.is_empty() && ui.get_tube_text().is_empty() {
        return;
    }
    ui.set_tube_x(x);
    ui.set_tube_y(y);
    ui.set_tube_text(tube.into());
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
    crate::show_view(ui, s.view);
    ui.set_status(status.into());
    redraw(ui, s, false);
}

pub fn zoom(ui: &AppWindow, s: &mut State, op: ZoomOp) {
    use rustsimu_core::viewport::{real_size_zoom, ZOOM_100};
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
                    &[&rustsimu_core::viewport::zoom_percent(view.zoom)],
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
                ui.set_status(lang.tr("A folha não tem peças.").into());
                return;
            }
        },
        ZoomOp::Area => {
            s.zoom_area = true;
            let text = lang.tr("Zoom Janela: arraste um retângulo sobre a área a ampliar.");
            ui.set_status(text.into());
            return;
        }
        ZoomOp::Previous => {
            let text = match s.zoom_history.pop() {
                Some(previous) => {
                    s.view = previous;
                    s.moved = true;
                    crate::show_view(ui, s.view);
                    redraw(ui, s, false);
                    lang.tr("Zoom anterior restaurado.")
                }
                None => lang.tr("Nenhum histórico de zoom anterior."),
            };
            ui.set_status(text.into());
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
    let (x1, y1, x2, y2) = rustsimu_core::transform::item_bounds(item);
    let (tx, ty) = ((x1 + x2) as f32 / 2.0, (y1 + y2) as f32 / 2.0);
    let (w, h) = (ui.get_sheet_width(), ui.get_sheet_height());
    let mut view = s.view;
    view.center_on(tx, ty, w, h);
    let status = ui.get_status().to_string();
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
        None => ui.set_status(s.lang.tr("Área pequena demais para ampliar.").into()),
    }
}

/// Os nomes e o meio de cada coluna e linha, em unidades da folha, para os cabeçalhos
/// que ficam à vista quando a margem sai do ecrã.
pub fn show_headers(ui: &AppWindow, s: &State) {
    use rustsimu_core::xref::CellGrid;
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
    ui.set_header_cols(ModelRc::new(VecModel::from(cols)));
    ui.set_header_rows(ModelRc::new(VecModel::from(rows)));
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
    if lines.is_empty() && ui.get_guides().row_count() == 0 {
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
    ui.set_guides(ModelRc::new(VecModel::from(pieces)));
}

/// Tema: 0 o do sistema, 1 claro, 2 escuro. Fica guardado.
pub fn theme_picked(ui: &AppWindow, s: &mut State) {
    let mode = ui.get_theme_mode();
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escolhas_do_menu_exibir() {
        assert_eq!(Choice::from_ui(0, 0), Some(Choice::Grid(false)));
        assert_eq!(Choice::from_ui(1, 1), Some(Choice::Snap(true)));
        assert_eq!(
            Choice::from_ui(2, 2),
            Some(Choice::Density(GridDensity::Coarse))
        );
        assert_eq!(Choice::from_ui(3, 1), Some(Choice::TextGrid(true)));
        assert_eq!(Choice::from_ui(4, 3), Some(Choice::Background(3)));
        assert_eq!(Choice::from_ui(4, 4), None);
        assert_eq!(Choice::from_ui(2, 3), None);
        assert_eq!(Choice::from_ui(5, 1), Some(Choice::Cells(true)));
        assert_eq!(Choice::from_ui(6, 0), Some(Choice::Guides(false)));
        assert_eq!(Choice::from_ui(7, 1), Some(Choice::Crosshair(true)));
        assert_eq!(Choice::from_ui(8, 1), Some(Choice::Headers(true)));
        assert_eq!(Choice::from_ui(9, 0), Some(Choice::Texts(false)));
        assert_eq!(Choice::from_ui(10, 1), Some(Choice::PinNumbers(true)));
        assert_eq!(Choice::from_ui(11, 0), Some(Choice::Cajetin(false)));
        assert_eq!(Choice::from_ui(12, 2), Some(Choice::Thickness(2)));
        assert_eq!(Choice::from_ui(12, 3), None);
        assert_eq!(Choice::from_ui(13, 0), Some(Choice::Library(false)));
        assert_eq!(Choice::from_ui(14, 1), Some(Choice::SheetOnly(true)));
        assert_eq!(Choice::from_ui(15, 0), None);
        assert_eq!(ZoomOp::from_ui(4), Some(ZoomOp::Previous));
        assert_eq!(ZoomOp::from_ui(8), None);
    }
}
