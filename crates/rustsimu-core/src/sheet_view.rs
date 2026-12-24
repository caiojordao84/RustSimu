//! Desenho de uma folha em formas (`scene`), sem interface gráfica.
//!
//! Veio do `canvas_view.rs` do programa Iced. Cada interface faz uma `SheetView`
//! com o estado dela, pede `draw` e reproduz as formas no seu motor.

use crate::model::{
    transform_offset, transform_offset_f32, CajetinStyle, GraphicLineStyle, Potential,
    SchematicDocument, SchematicItem,
};
use crate::scene::{
    Color, Font, Frame, Horizontal, LineCap, LineDash, Path, Point, Size, Stroke, Text, Vector,
    Vertical, Weight,
};
use crate::sim::timer_preset_ms;
use crate::symbols::{find_symbol_ref, parse_vector_cmd, VectorPrimitive};

/// Ferramenta ativa no editor esquemático.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EditorTool {
    Select,
    Pan,
    PlaceSymbol(i32),
    PlaceCanonicalSymbol(String),
    DrawWire(i32), // 4000=Fase, 4001=Neutro, 4002=PE, 4003=DC+, 4004=DC-
    DrawWire3Phase {
        horizontal: bool,
        with_neutral: bool,
    },
    PlaceJunction,
    PlaceText,
    PlaceTextField,
    DrawGraphicLine,
    DrawGraphicRect,
    DrawGraphicCircle,
    DrawGraphicArc,
    ZoomWindow,
    FillBucket,
    Delete,
}

/// Cores do tema que a folha usa.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SheetTokens {
    pub bg_canvas: Color,
    pub workspace: Color,
    pub grid: Color,
    pub s1: Color,
    pub s2: Color,
    pub border: Color,
    pub text: Color,
    pub text2: Color,
    pub primary: Color,
    pub danger: Color,
    pub amber: Color,
    pub focus: Color,
    pub w_cmd: Color,
    pub ink: Color,
    pub sheet: Color,
    pub sheet_line: Color,
    pub success: Color,
    /// Lâmpadas: verde, vermelha, amarela, azul, branca, laranja (códigos 1, 2, 3, 4, 0, 5).
    pub lamps: [Color; 6],
}

impl SheetTokens {
    /// As cores do tema escuro do programa (`theme.rs` do Iced).
    pub fn dark() -> Self {
        let c = Color::from_hex;
        Self {
            bg_canvas: c(0x121316),
            workspace: c(0x121316),
            grid: c(0x2A2C31),
            s1: c(0x1B1C20),
            s2: c(0x1E2024),
            border: c(0x2A2C31),
            text: c(0xE7E5E0),
            text2: c(0xA3A09A),
            primary: c(0x6E9BEA),
            danger: c(0xE5484D),
            amber: c(0xE0A23F),
            focus: c(0x6E9BEA),
            w_cmd: Color::from_rgb(0.94, 0.58, 0.50),
            ink: c(0xC9C6BF),
            sheet: c(0x1C1D21),
            sheet_line: c(0xC9C6BF),
            success: c(0x22C55E),
            lamps: [0x16A34A, 0xDC2626, 0xCA8A04, 0x2563EB, 0xF1F5F9, 0xEA580C].map(c),
        }
    }

    /// As cores do tema claro do programa.
    pub fn light() -> Self {
        let c = Color::from_hex;
        Self {
            bg_canvas: c(0xFFFFFF),
            workspace: c(0xE6E4DE),
            grid: c(0xDDDBD4),
            s1: c(0xF7F6F3),
            s2: c(0xFFFFFF),
            border: c(0xDAD8D1),
            text: c(0x1C1C1A),
            text2: c(0x5E5C55),
            primary: c(0x1D5FD1),
            danger: c(0xB42318),
            amber: c(0xA15C00),
            focus: c(0x1D5FD1),
            w_cmd: Color::from_rgb(0.55, 0.18, 0.12),
            ink: c(0x1C1C1A),
            sheet: c(0xFFFFFF),
            sheet_line: c(0x1C1C1A),
            success: c(0x16A34A),
            lamps: [0x16A34A, 0xDC2626, 0xCA8A04, 0x2563EB, 0xE2E8F0, 0xEA580C].map(c),
        }
    }

    pub fn lamp_color(&self, code: i32) -> Color {
        match code {
            2 => self.lamps[1],
            3 => self.lamps[2],
            4 => self.lamps[3],
            0 => self.lamps[4],
            5 => self.lamps[5],
            _ => self.lamps[0],
        }
    }
}

/// O que a interação junta ao desenho: cursor, fio a meio, retângulo de seleção.
#[derive(Debug, Clone, Copy, Default)]
pub struct Overlay {
    pub hover_world: (i32, i32),
    pub wire_start: Option<(i32, i32)>,
    pub is_shift_pressed: bool,
    pub marquee_start: Option<Point>,
    pub marquee_current: Option<Point>,
    /// `(id, dx, dy)` da peça a ser arrastada.
    pub dragging_item: Option<(i32, i32, i32)>,
    /// Cursor dentro da área da folha, em pixels.
    pub cursor: Option<Point>,
}

/// O projeto sem o que a vista esconde (TAGs e textos, números dos bornes, carimbo), para
/// quem desenha a folha pela exportação. Sem nada escondido, é o próprio projeto.
pub fn hide_for_view(
    doc: &SchematicDocument,
    texts: bool,
    pin_numbers: bool,
    cajetin: bool,
) -> std::borrow::Cow<'_, SchematicDocument> {
    if texts && pin_numbers && cajetin {
        return std::borrow::Cow::Borrowed(doc);
    }
    let mut copy = doc.clone();
    let flags = &mut copy.settings.view_flags;
    if !texts {
        flags[0] = 0;
        flags[2] = 0;
    }
    if !texts || !pin_numbers {
        flags[1] = 0;
    }
    if !cajetin {
        flags[3] = 0;
    }
    std::borrow::Cow::Owned(copy)
}

/// Leitura do tubo que passa no ponto `at` (unidades da folha), durante a simulação:
/// pressão, vácuo ou mistura. Sem ar nem óleo no tubo, nada.
pub fn tube_reading_at(doc: &SchematicDocument, at: (i32, i32)) -> Option<String> {
    let (hx, hy) = at;
    let reading = doc.items.iter().filter(|i| i.is_wire()).find_map(|i| {
        crate::sim::graph::point_on_segment(hx, hy, i.x1, i.y1, i.x2, i.y2)
            .then(|| doc.sim.tube_reading(i.id))
            .flatten()
            .filter(|l| l.estado != crate::pneu::NoFluido::SemPressao || l.vacuo || l.misturado)
    })?;
    Some(crate::pneu::pressao::texto(reading))
}

/// Cor de um tubo de óleo fora da simulação.
pub const OIL_TUBE_INK: Color = Color::from_rgb(0.48, 0.29, 0.07);

/// Contorno para um fio que se confunde com o fundo, ou `None` se se vê bem.
pub fn halo_for(wire: Color, sheet: Color) -> Option<Color> {
    crate::wires::halo_for(wire.hex(), sheet.hex()).map(Color::from_hex)
}

/// Estado da vista de uma folha: documento, ferramenta, zoom e opções de exibição.
#[derive(Clone)]
pub struct SheetView<'a> {
    pub language: crate::i18n::AppLanguage,
    pub doc: &'a SchematicDocument,
    pub tool: EditorTool,
    pub selected_id: Option<i32>,
    pub selected_ids: &'a std::collections::HashSet<i32>,
    pub is_shift_pressed: bool,
    pub is_ctrl_pressed: bool,
    pub is_alt_pressed: bool,
    pub sim_running: bool,
    pub show_grid: bool,
    pub snap_to_grid: bool,
    pub grid_density: crate::model::GridDensity,
    /// TAGs, valores e números dos bornes.
    pub show_texts: bool,
    /// Os números dos bornes, mesmo com os textos à vista.
    pub show_pin_numbers: bool,
    pub show_terminals: bool,
    pub show_cajetin: bool,
    pub show_full_crosshair: bool,
    pub show_text_grid: bool,
    pub show_alignment_guides: bool,
    pub keep_headers_visible: bool,
    pub show_cell_bounds: bool,
    pub is_dark: bool,
    /// Cores do tema para a folha.
    pub tokens: SheetTokens,
    pub auto_connect: bool,
    pub auto_disconnect: bool,
    pub zoom: f32,
    pub pan: Vector,
    pub placement_orientation: i32,
    pub dragging_symbol: Option<i32>,
    pub dragging_canonical_symbol: Option<&'a str>,
    pub is_blocked: bool,
    /// Cores dos condutores escolhidas pelo utilizador.
    pub wire_colors: &'a crate::wires::WireColors,
    /// Fios todos com a tinta do desenho; na simulação só os que têm tensão ganham cor.
    pub plain_wires: bool,
    /// Ponto onde o fio em curso continua.
    pub wire_anchor: Option<(i32, i32)>,
}

/// Como se pinta um fio: cor, largura, contorno, tracejado da terra e brilho com tensão.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WirePaint {
    pub color: Color,
    pub width: f32,
    pub halo: Option<Color>,
    pub stripe: Option<Color>,
    pub glow: bool,
}

const DARK_PAPER: [f32; 3] = [0x1c as f32, 0x1d as f32, 0x21 as f32];
const LIGHT_INK: [f32; 3] = [0xd2 as f32, 0xcf as f32, 0xc8 as f32];

/// Uma cor escolhida para papel claro, levada para o papel escuro: os cinzentos invertem-se
/// entre a tinta clara e o papel, e as cores ganham luz que chegue para se lerem sem mudar
/// de tom (as mais escuras continuam mais escuras que as claras).
pub fn ink_on_dark(rgb: [u8; 3]) -> [u8; 3] {
    let c = rgb.map(f32::from);
    let max = c.iter().copied().fold(0.0, f32::max);
    let min = c.iter().copied().fold(255.0, f32::min);
    let light = (max + min) / 510.0;
    let result = if max - min < 48.0 {
        std::array::from_fn(|i| LIGHT_INK[i] + (DARK_PAPER[i] - LIGHT_INK[i]) * light)
    } else {
        // Fundos claros ficam escuros; o resto fica com luz que chegue para se ler.
        // As mais escuras continuam mais escuras: a cor de um tubo diz a pressão.
        let target = if light > 0.8 {
            0.22
        } else {
            0.46 + 0.42 * light
        };
        // Afasta cada componente do meio na mesma proporção: a luz muda, o tom fica.
        let room = |l: f32| (1.0 - (2.0 * l - 1.0).abs()).max(0.01);
        let scale = room(target) / room(light);
        c.map(|v| target * 255.0 + (v - light * 255.0) * scale.min(1.0))
    };
    result.map(|v| v.round().clamp(0.0, 255.0) as u8)
}

impl<'a> SheetView<'a> {
    /// Vista sem ferramenta nem seleção, com as opções por omissão do programa.
    pub fn new(
        doc: &'a SchematicDocument,
        selected_ids: &'a std::collections::HashSet<i32>,
        wire_colors: &'a crate::wires::WireColors,
    ) -> Self {
        Self {
            language: Default::default(),
            doc,
            tool: EditorTool::Select,
            selected_id: None,
            selected_ids,
            is_shift_pressed: false,
            is_ctrl_pressed: false,
            is_alt_pressed: false,
            sim_running: false,
            show_grid: true,
            snap_to_grid: true,
            grid_density: Default::default(),
            show_texts: true,
            show_pin_numbers: true,
            show_terminals: true,
            show_cajetin: true,
            show_full_crosshair: false,
            show_text_grid: false,
            show_alignment_guides: false,
            keep_headers_visible: false,
            show_cell_bounds: false,
            is_dark: true,
            tokens: SheetTokens::dark(),
            auto_connect: false,
            auto_disconnect: false,
            zoom: 1.0,
            pan: Vector::new(0.0, 0.0),
            placement_orientation: 0,
            dragging_symbol: None,
            dragging_canonical_symbol: None,
            is_blocked: false,
            wire_colors,
            plain_wires: false,
            wire_anchor: None,
        }
    }

    pub fn tokens(&self) -> SheetTokens {
        self.tokens
    }

    pub fn screen_to_world(&self, pt: Point) -> (f32, f32) {
        let wx = (pt.x - self.pan.x) / self.zoom;
        let wy = (pt.y - self.pan.y) / self.zoom;
        (wx, wy)
    }

    pub fn snap_to_grid(wx: f32, wy: f32) -> (i32, i32) {
        crate::editing::snap_to_grid(wx, wy)
    }

    pub fn snap_world(&self, wx: f32, wy: f32) -> (i32, i32) {
        crate::editing::snap_point(wx, wy, self.snap_to_grid)
    }

    /// Ponto de ligação mais próximo do cursor (borne, ponta de cabo ou nó), se estiver ao alcance.
    pub fn nearest_connection(&self, wx: f32, wy: f32) -> Option<(i32, i32)> {
        // Nos esquemas do QElectroTech uma unidade é um pixel e os bornes estão de 10 em 10.
        let reach = if self.doc.title_block.entity == "QElectroTech Native Import" {
            5.0
        } else {
            2.2
        };
        crate::editing::nearest_connection(&self.doc.items, wx, wy, reach)
    }

    /// Posição do cursor para a ferramenta atual: os cabos e os nós agarram-se aos bornes.
    pub fn snap_cursor(&self, wx: f32, wy: f32) -> (i32, i32) {
        let connects = matches!(
            self.tool,
            EditorTool::DrawWire(_) | EditorTool::DrawWire3Phase { .. } | EditorTool::PlaceJunction
        );
        connects
            .then(|| self.nearest_connection(wx, wy))
            .flatten()
            .unwrap_or_else(|| self.snap_world(wx, wy))
    }

    pub fn world_to_screen(&self, wx: f32, wy: f32) -> Point {
        Point::new(wx * self.zoom + self.pan.x, wy * self.zoom + self.pan.y)
    }

    /// A cor que o utilizador deu a uma peça ou a um texto; no tema escuro ganha luz.
    pub fn user_color(&self, rgb: i32) -> Color {
        let rgb = [(rgb >> 16) & 0xFF, (rgb >> 8) & 0xFF, rgb & 0xFF].map(|c| c as u8);
        let [r, g, b] = if self.is_dark { ink_on_dark(rgb) } else { rgb };
        Color::from_rgb8(r, g, b)
    }

    pub fn resolve_graphic_color(
        &self,
        item: &SchematicItem,
        is_selected: bool,
        focus: Color,
        default: Color,
    ) -> Color {
        if is_selected {
            focus
        } else if item.color != 0 {
            self.user_color(item.color)
        } else {
            default
        }
    }

    pub fn graphic_stroke(
        color: Color,
        item: &SchematicItem,
        is_selected: bool,
    ) -> Stroke<'static> {
        let base_w = item.graphic_stroke_width();
        let width = if is_selected {
            (base_w + 0.7).max(2.0)
        } else {
            base_w
        };
        let segments: &'static [f32] = match item.graphic_line_style() {
            GraphicLineStyle::Solid => &[],
            GraphicLineStyle::Dash => &[6.0, 4.0],
            GraphicLineStyle::Dot => &[2.0, 3.0],
            GraphicLineStyle::DashDot => &[8.0, 3.0, 2.0, 3.0],
        };
        let mut stroke = Stroke::default().with_color(color).with_width(width);
        if !segments.is_empty() {
            stroke.line_dash = LineDash {
                segments,
                offset: 0,
            };
        }
        stroke
    }

    pub fn apply_graphic_shift_constraint(
        is_line: bool,
        sx: i32,
        sy: i32,
        tx: i32,
        ty: i32,
        shift: bool,
    ) -> (i32, i32) {
        crate::editing::constrain_shape(is_line, (sx, sy), (tx, ty), shift)
    }

    pub fn draw_graphic_handles(&self, frame: &mut Frame, item: &SchematicItem, tok: &SheetTokens) {
        for (hx, hy) in [(item.x1, item.y1), (item.x2, item.y2)] {
            let pt = self.world_to_screen(hx as f32, hy as f32);
            let half = 3.5;
            let tl = Point::new(pt.x - half, pt.y - half);
            let sz = Size::new(half * 2.0, half * 2.0);
            frame.fill_rectangle(tl, sz, tok.sheet);
            frame.stroke(
                &Path::rectangle(tl, sz),
                Stroke::default().with_color(tok.focus).with_width(1.5),
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn stroke_graphic_arc_world(
        &self,
        frame: &mut Frame,
        cx: f32,
        cy: f32,
        rx: f32,
        ry: f32,
        start_deg: f32,
        sweep_deg: f32,
        stroke: Stroke,
    ) {
        let steps = 32;
        let path = Path::new(|builder| {
            for i in 0..=steps {
                let frac = i as f32 / steps as f32;
                let ang = (start_deg + sweep_deg * frac).to_radians();
                let pt = self.world_to_screen(cx + rx * ang.cos(), cy - ry * ang.sin());
                if i == 0 {
                    builder.move_to(pt);
                } else {
                    builder.line_to(pt);
                }
            }
        });
        frame.stroke(&path, stroke);
    }

    pub fn stroke_graphic_ellipse_world(
        &self,
        frame: &mut Frame,
        cx: f32,
        cy: f32,
        rx: f32,
        ry: f32,
        stroke: Stroke,
    ) {
        let steps = 48;
        let path = Path::new(|builder| {
            for i in 0..steps {
                let ang = (i as f32 / steps as f32) * std::f32::consts::TAU;
                let pt = self.world_to_screen(cx + rx * ang.cos(), cy - ry * ang.sin());
                if i == 0 {
                    builder.move_to(pt);
                } else {
                    builder.line_to(pt);
                }
            }
            builder.close();
        });
        frame.stroke(&path, stroke);
    }

    /// Retorna os limites da caixa delimitadora do elemento no espaço do mundo `(min_x, min_y, max_x, max_y)`.
    pub fn item_bounds(item: &SchematicItem) -> (i32, i32, i32, i32) {
        crate::transform::item_bounds(item)
    }

    /// Lista todos os itens sob `(wx, wy)`, de cima para baixo.
    pub fn hit_test_all(&self, wx: i32, wy: i32) -> Vec<i32> {
        crate::editing::hit_test_all(&self.doc.items, wx, wy)
    }

    /// Seleciona o próximo objeto sob `(wx, wy)` abaixo do item atualmente selecionado (Alt + Clique).
    pub fn hit_test_cycle(&self, wx: i32, wy: i32) -> Option<i32> {
        crate::editing::cycle_hit(&self.doc.items, self.selected_id, wx, wy)
    }

    /// Encontra o elemento, cabo ou objeto vetorial mais acima sob `(wx, wy)`.
    pub fn hit_test(&self, wx: i32, wy: i32) -> Option<i32> {
        crate::editing::hit_test(&self.doc.items, wx, wy)
    }

    pub fn draw_sheet_and_cajetin(&self, frame: &mut Frame) {
        // Folha A4 na escala nativa `.cad` (ex: 330 x 240) ou dimensões personalizadas / QET
        let (sheet_w, sheet_h) = crate::xref::sheet_dimensions(self.doc);
        let p0 = self.world_to_screen(0.0, 0.0);
        let size = Size::new(sheet_w * self.zoom, sheet_h * self.zoom);

        let tok = self.tokens();
        let paper_color = self
            .doc
            .settings
            .sheet_bg_color
            .map(|c| {
                let r = ((c >> 16) & 0xFF) as u8;
                let g = ((c >> 8) & 0xFF) as u8;
                let b = (c & 0xFF) as u8;
                Color::from_rgb8(r, g, b)
            })
            .unwrap_or(tok.sheet);
        let grid_color = tok.grid;
        let border_color = tok.sheet_line;
        let text_color = tok.text2;

        // Sombra e fundo da folha
        frame.fill_rectangle(
            Point::new(p0.x + 4.0, p0.y + 4.0),
            size,
            Color::from_rgba(0.0, 0.0, 0.0, 0.22),
        );
        frame.fill_rectangle(p0, size, paper_color);

        // Grade de linhas suaves conforme densidade selecionada (Módulo 4 mm / Meio Módulo 2 mm)
        if self.show_grid {
            let step = self.grid_density.step();
            let half = crate::model::SUB_GRID_UNITS as i32;
            // As peças encaixam de 3 em 3 unidades em qualquer densidade: com espaço no ecrã, as
            // linhas intermédias também se veem, senão uma peça encaixada parece desalinhada.
            let spacing = if half as f32 * self.zoom >= 7.0 {
                half
            } else {
                step
            };
            let faded = |alpha: f32, width: f32| {
                Stroke::default()
                    .with_color(Color {
                        a: grid_color.a * alpha,
                        ..grid_color
                    })
                    .with_width(width)
            };
            let stroke_at = |v: i32| {
                if v % step != 0 {
                    faded(0.3, 0.6)
                } else if v % (crate::model::GRID_MODULE_UNITS as i32) == 0 {
                    faded(1.0, 1.0)
                } else {
                    faded(0.45, 0.7)
                }
            };
            let lines = |limit: f32| {
                (spacing..)
                    .step_by(spacing as usize)
                    .take_while(move |v| (*v as f32) < limit)
            };
            for gx in lines(sheet_w - 6.0) {
                let a = self.world_to_screen(gx as f32, 6.0);
                let b = self.world_to_screen(gx as f32, sheet_h - 6.0);
                frame.stroke(&Path::line(a, b), stroke_at(gx));
            }
            for gy in lines(sheet_h - 6.0) {
                let a = self.world_to_screen(6.0, gy as f32);
                let b = self.world_to_screen(sheet_w - 6.0, gy as f32);
                frame.stroke(&Path::line(a, b), stroke_at(gy));
            }
        }

        // Grelha fina adicional para alinhamento de textos e legendas
        if self.show_text_grid {
            let txt_grid_color = Color {
                a: 0.16,
                ..tok.primary
            };
            let txt_stroke = Stroke::default().with_color(txt_grid_color).with_width(0.6);
            let mut tx = 8.0_f32;
            while tx < sheet_w - 6.0 {
                let a = self.world_to_screen(tx, 6.0);
                let b = self.world_to_screen(tx, sheet_h - 6.0);
                frame.stroke(&Path::line(a, b), txt_stroke);
                tx += 2.0;
            }
            let mut ty = 8.0_f32;
            while ty < sheet_h - 6.0 {
                let a = self.world_to_screen(6.0, ty);
                let b = self.world_to_screen(sheet_w - 6.0, ty);
                frame.stroke(&Path::line(a, b), txt_stroke);
                ty += 2.0;
            }
        }

        // Moldura externa e interna da folha A4
        let border_stroke = Stroke::default().with_color(border_color).with_width(1.5);
        frame.stroke(&Path::rectangle(p0, size), border_stroke);

        let inner_p0 = self.world_to_screen(6.0, 6.0);
        let inner_size = Size::new((sheet_w - 12.0) * self.zoom, (sheet_h - 12.0) * self.zoom);
        frame.stroke(&Path::rectangle(inner_p0, inner_size), border_stroke);

        // Referências dinâmicas de colunas (1..cols) e linhas (A..rows)
        let cells = crate::xref::CellGrid::of(self.doc);

        if self.show_cell_bounds {
            let mut cell_stroke = Stroke::default()
                .with_color(Color {
                    a: 0.28,
                    ..border_color
                })
                .with_width(0.8);
            cell_stroke.line_dash = LineDash {
                segments: &[3.0, 3.0],
                offset: 0,
            };
            for col in 1..cells.cols {
                let x = cells.col_edge(col);
                let a = self.world_to_screen(x, 6.0);
                let b = self.world_to_screen(x, sheet_h - 6.0);
                frame.stroke(&Path::line(a, b), cell_stroke);
            }
            for row in 1..cells.rows {
                let y = cells.row_edge(row);
                let a = self.world_to_screen(6.0, y);
                let b = self.world_to_screen(sheet_w - 6.0, y);
                frame.stroke(&Path::line(a, b), cell_stroke);
            }
        }

        for col in 0..cells.cols {
            let pos = self.world_to_screen(cells.col_center(col), 1.2);
            frame.fill_text(Text {
                content: crate::xref::CellGrid::col_label(col),
                position: pos,
                color: text_color,
                size: (3.2 * self.zoom).clamp(8.0, 14.0),
                ..Text::default()
            });
        }
        for row in 0..cells.rows {
            let pos = self.world_to_screen(1.5, cells.row_center(row));
            frame.fill_text(Text {
                content: crate::xref::CellGrid::row_label(row),
                position: pos,
                color: text_color,
                size: (3.2 * self.zoom).clamp(8.0, 14.0),
                ..Text::default()
            });
        }

        // Cajetín (Bloco de legenda no canto inferior direito: Nenhum / Compacto / Completo ISO)
        let caj_style = self.doc.settings.cajetin_style();
        if self.show_cajetin && caj_style != CajetinStyle::None {
            let caj_w = if caj_style == CajetinStyle::Cajetin2 {
                (sheet_w - 12.0).max(115.0)
            } else {
                115.0
            };
            let caj_h = if caj_style == CajetinStyle::Cajetin2 {
                24.0
            } else {
                22.0
            };
            let caj_x = sheet_w - caj_w - 6.0;
            let caj_y = sheet_h - caj_h - 6.0;
            let cp = self.world_to_screen(caj_x, caj_y);
            let cs = Size::new(caj_w * self.zoom, caj_h * self.zoom);
            let caj_bg = tok.s1;
            frame.fill_rectangle(cp, cs, caj_bg);
            frame.stroke(&Path::rectangle(cp, cs), border_stroke);

            let tb = &self.doc.title_block;
            let font_sz = (3.0 * self.zoom).clamp(7.0, 13.0);
            let caj_text1 = tok.text2;
            let caj_text2 = tok.text;
            let caj_text3 = tok.text2;
            if caj_style == CajetinStyle::Cajetin1 {
                frame.fill_text(Text {
                    content: self
                        .language
                        .format("Entidade: {} · Data: {}", &[&tb.entity, &tb.drawn_date]),
                    position: self.world_to_screen(caj_x + 3.0, caj_y + 2.5),
                    color: caj_text1,
                    size: font_sz,
                    ..Text::default()
                });
                frame.fill_text(Text {
                    content: self
                        .language
                        .format("Título: {} - {}", &[&tb.title, &tb.subtitle]),
                    position: self.world_to_screen(caj_x + 3.0, caj_y + 8.5),
                    color: caj_text2,
                    size: (font_sz * 1.08),
                    ..Text::default()
                });
                frame.fill_text(Text {
                    content: self.language.format(
                        "Autor: {} · Arquivo: {} · Folha: {}",
                        &[&tb.drawn_by, &tb.file_ref, &tb.sheet],
                    ),
                    position: self.world_to_screen(caj_x + 3.0, caj_y + 15.0),
                    color: caj_text3,
                    size: font_sz,
                    ..Text::default()
                });
            } else {
                let row_mid = self.world_to_screen(caj_x, caj_y + 12.0);
                let row_mid_end = self.world_to_screen(caj_x + caj_w, caj_y + 12.0);
                frame.stroke(&Path::line(row_mid, row_mid_end), border_stroke);
                for frac in [0.22_f32, 0.44, 0.74, 0.88] {
                    let top = self.world_to_screen(caj_x + caj_w * frac, caj_y);
                    let bot = self.world_to_screen(caj_x + caj_w * frac, caj_y + caj_h);
                    frame.stroke(&Path::line(top, bot), border_stroke);
                }
                let cols = [
                    (
                        0.015_f32,
                        2.5_f32,
                        self.language
                            .format("Desenhado: {} ({})", &[&tb.drawn_by, &tb.drawn_date]),
                        caj_text1,
                    ),
                    (
                        0.015,
                        14.5,
                        self.language
                            .format("Verificado: {} ({})", &[&tb.checked_by, &tb.checked_date]),
                        caj_text1,
                    ),
                    (
                        0.455,
                        2.5,
                        self.language.format("Título: {}", &[&tb.title]),
                        caj_text2,
                    ),
                    (
                        0.455,
                        14.5,
                        self.language.format("Subtítulo: {}", &[&tb.subtitle]),
                        caj_text3,
                    ),
                    (
                        0.755,
                        2.5,
                        self.language.format("Entidade: {}", &[&tb.entity]),
                        caj_text2,
                    ),
                    (
                        0.755,
                        14.5,
                        self.language.format("Arquivo: {}", &[&tb.file_ref]),
                        caj_text3,
                    ),
                    (
                        0.895,
                        2.5,
                        self.language.format("Folha: {}", &[&tb.sheet]),
                        caj_text2,
                    ),
                    (
                        0.895,
                        14.5,
                        self.language.format("Assinatura: {}", &[&tb.signature]),
                        caj_text3,
                    ),
                ];
                for (fx, dy, txt, col) in cols {
                    frame.fill_text(Text {
                        content: txt,
                        position: self.world_to_screen(caj_x + caj_w * fx, caj_y + dy),
                        color: col,
                        size: (font_sz * 0.92),
                        ..Text::default()
                    });
                }
            }
        }
    }

    pub fn wire_color(&self, item: &SchematicItem) -> (Color, f32) {
        let p = self.wire_paint(item);
        (p.color, p.width)
    }

    /// Largura de traço de um fio fora da simulação.
    pub fn wire_base_width(&self, item: &SchematicItem) -> f32 {
        if item.is_hose_trunk() {
            3.2
        } else {
            crate::wires::base_width(self.doc.settings.line_thickness, item.extra_int1)
        }
    }

    /// Cor de um condutor: a do próprio fio, se o utilizador lhe deu uma, senão a da sua linha.
    pub fn conductor_paint(
        &self,
        item: &SchematicItem,
        role: Option<crate::wires::Conductor>,
    ) -> (Color, Option<Color>) {
        use crate::wires::Conductor;
        if item.color != 0 {
            return (Color::from_hex(item.color as u32), None);
        }
        match role {
            Some(Conductor::PE) => (
                Color::from_hex(self.wire_colors.pe),
                Some(Color::from_hex(self.wire_colors.pe_stripe)),
            ),
            Some(c) => (Color::from_hex(self.wire_colors.get(c)), None),
            None => (self.tokens().ink, None),
        }
    }

    pub fn wire_paint(&self, item: &SchematicItem) -> WirePaint {
        use crate::wires::Conductor;
        let tok = self.tokens();
        let finish = |color: Color, width: f32, stripe: Option<Color>, glow: bool| WirePaint {
            color,
            width,
            halo: halo_for(Color { a: 1.0, ..color }, tok.sheet),
            stripe,
            glow,
        };
        if item.tipo == 4005 || item.is_hose_trunk() {
            // Tubo pneumático e tronco de mangueira: cor da tinta (tubos na Fase 10).
            if self.sim_running {
                if let Some(p) = self.fluid_paint(item) {
                    return p;
                }
            }
            let w = if item.tipo == 4005 {
                self.wire_base_width(item).max(2.0)
            } else {
                self.wire_base_width(item)
            };
            // O tubo de óleo distingue-se do de ar por um castanho escuro (o tracejado é das
            // linhas de pilotagem, pela ISO 1219).
            let ink = if item.is_oil_tube() && !self.plain_wires {
                OIL_TUBE_INK
            } else {
                tok.ink
            };
            return finish(ink, w, None, false);
        }
        let roles = crate::wires::roles(&self.doc.items);
        let role = crate::wires::role_of(item, &roles);
        let base = self.wire_base_width(item);

        if self.plain_wires && !self.sim_running {
            return finish(tok.ink, base, None, false);
        }
        if !self.sim_running {
            let (color, stripe) = self.conductor_paint(item, role);
            return finish(color, base, stripe, false);
        }
        if let Some(p) = self.fluid_paint(item) {
            return p;
        }
        // Simulação: o fio mantém a sua cor; com tensão fica mais grosso e brilha,
        // sem tensão fica esbatido. O curto-circuito usa a cor de erro.
        let potential = self.doc.sim_potential(item.id);
        let live_role = match potential {
            Potential::L1 => Some(Conductor::L1),
            Potential::L2 => Some(Conductor::L2),
            Potential::L3 => Some(Conductor::L3),
            Potential::N => Some(Conductor::N),
            Potential::PE => Some(Conductor::PE),
            Potential::DcPos => Some(Conductor::DcPos),
            Potential::DcNeg => Some(Conductor::DcNeg),
            Potential::ShortCircuit => return finish(tok.danger, base + 2.0, None, true),
            Potential::None => None,
        };
        match live_role {
            Some(live) => {
                let (color, stripe) = self.conductor_paint(item, role.or(Some(live)));
                finish(color, base + 1.2, stripe, live != Conductor::PE)
            }
            None => {
                let (color, stripe) = if self.plain_wires {
                    (tok.ink, None)
                } else {
                    self.conductor_paint(item, role)
                };
                let dim = |c: Color| Color { a: 0.4, ..c };
                WirePaint {
                    halo: None,
                    ..finish(dim(color), base, stripe.map(dim), false)
                }
            }
        }
    }

    /// Cor de um tubo de ar ou de óleo durante a simulação: escala contínua pela pressão
    /// (ver [`crate::pneu::pressao`]).
    pub fn fluid_paint(&self, item: &SchematicItem) -> Option<WirePaint> {
        use crate::pneu::pressao::{pintura, Pintura};
        let paint = |color: Color, width: f32| WirePaint {
            color,
            width,
            halo: None,
            stripe: None,
            glow: false,
        };
        match pintura(self.doc.sim.tube_reading(item.id)?) {
            Pintura::Erro => Some(paint(self.tokens().danger, 3.0)),
            Pintura::Cor([r, g, b], w) => Some(paint(Color::from_rgb(r, g, b), w)),
            Pintura::Normal => None,
        }
    }

    /// Ar nas câmaras de um cilindro, com a cor da pressão dos tubos.
    pub fn draw_cylinder_air(&self, frame: &mut Frame, item: &SchematicItem) {
        use crate::pneu::cilindro::{camaras, OPACIDADE_CAMARA};
        for zone in camaras(item, &self.doc.sim) {
            let [x, y, w, h] = zone.area;
            let corner = |lx: f32, ly: f32| {
                let (rx, ry) = transform_offset_f32(lx, ly, item.orientation);
                self.world_to_screen(item.x1 as f32 + rx, item.y1 as f32 + ry)
            };
            let (a, b) = (corner(x, y), corner(x + w, y + h));
            let [r, g, b_] = zone.cor;
            frame.fill_rectangle(
                Point::new(a.x.min(b.x), a.y.min(b.y)),
                Size::new((a.x - b.x).abs(), (a.y - b.y).abs()),
                Color::from_rgba(r, g, b_, OPACIDADE_CAMARA),
            );
        }
    }

    /// Leitura do tubo sob o cursor durante a simulação, junto ao cursor.
    pub fn draw_tube_reading(&self, frame: &mut Frame, hover: (i32, i32)) {
        let (hx, hy) = hover;
        let Some(content) = tube_reading_at(self.doc, hover) else {
            return;
        };
        let tok = self.tokens();
        let p = self.world_to_screen(hx as f32, hy as f32);
        let size = 12.0;
        let w = content.chars().count() as f32 * size * 0.58 + 12.0;
        let origin = Point::new(p.x + 12.0, p.y - 26.0);
        frame.fill(
            &Path::rounded_rectangle(origin, Size::new(w, 20.0), 4.0),
            tok.s1,
        );
        frame.stroke(
            &Path::rounded_rectangle(origin, Size::new(w, 20.0), 4.0),
            Stroke::default().with_color(tok.border).with_width(1.0),
        );
        frame.fill_text(Text {
            content,
            position: Point::new(origin.x + 6.0, origin.y + 3.5),
            color: tok.text,
            size,
            ..Text::default()
        });
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw_symbol_primitives(
        &self,
        frame: &mut Frame,
        origin_x: i32,
        origin_y: i32,
        orientation: i32,
        cmds: &[&str],
        stroke_color: Color,
        fill_active: Option<Color>,
        stroke_width: f32,
    ) {
        let stroke = Stroke::default()
            .with_color(stroke_color)
            .with_width(stroke_width);
        let ox = origin_x as f32;
        let oy = origin_y as f32;

        for &cmd in cmds {
            let Some(prim) = parse_vector_cmd(cmd) else {
                continue;
            };
            match prim {
                VectorPrimitive::Line { x1, y1, x2, y2 } => {
                    let (rx1, ry1) =
                        transform_offset_f32(x1 as f32 / 5.0, y1 as f32 / 5.0, orientation);
                    let (rx2, ry2) =
                        transform_offset_f32(x2 as f32 / 5.0, y2 as f32 / 5.0, orientation);
                    let a = self.world_to_screen(ox + rx1, oy + ry1);
                    let b = self.world_to_screen(ox + rx2, oy + ry2);
                    frame.stroke(&Path::line(a, b), stroke);
                }
                VectorPrimitive::Ellipse { x1, y1, x2, y2 } => {
                    let cx = (x1 + x2) as f32 / 10.0;
                    let cy = (y1 + y2) as f32 / 10.0;
                    let rx = ((x2 - x1).abs() as f32 / 10.0).max(0.05);
                    let ry = ((y2 - y1).abs() as f32 / 10.0).max(0.05);
                    let steps = 48;
                    let path = Path::new(|builder| {
                        for i in 0..steps {
                            let ang = (i as f32 / steps as f32) * 2.0 * std::f32::consts::PI;
                            let px = cx + rx * ang.cos();
                            let py = cy + ry * ang.sin();
                            let (rot_x, rot_y) = transform_offset_f32(px, py, orientation);
                            let pt = self.world_to_screen(ox + rot_x, oy + rot_y);
                            if i == 0 {
                                builder.move_to(pt);
                            } else {
                                builder.line_to(pt);
                            }
                        }
                        builder.close();
                    });
                    if let Some(fill) = fill_active {
                        frame.fill(&path, fill);
                    }
                    frame.stroke(&path, stroke);
                }
                VectorPrimitive::Arc {
                    x1,
                    y1,
                    x2,
                    y2,
                    x3,
                    y3,
                    x4,
                    y4,
                } => {
                    let geom = VectorPrimitive::arc_geometry(x1, y1, x2, y2, x3, y3, x4, y4);
                    let steps = 24;
                    let path = Path::new(|builder| {
                        for i in 0..=steps {
                            let t = i as f32 / steps as f32;
                            let ang = geom.start_angle - t * geom.sweep_angle;
                            let px = geom.cx + geom.rx * ang.cos();
                            let py = geom.cy + geom.ry * ang.sin();
                            let (rot_x, rot_y) = transform_offset_f32(px, py, orientation);
                            let pt = self.world_to_screen(ox + rot_x, oy + rot_y);
                            if i == 0 {
                                builder.move_to(pt);
                            } else {
                                builder.line_to(pt);
                            }
                        }
                    });
                    frame.stroke(&path, stroke);
                }
                VectorPrimitive::Polygon { pts } => {
                    let path = Path::new(|builder| {
                        for (idx, &(px, py)) in pts.iter().enumerate() {
                            let (rx, ry) =
                                transform_offset_f32(px as f32 / 5.0, py as f32 / 5.0, orientation);
                            let sc = self.world_to_screen(ox + rx, oy + ry);
                            if idx == 0 {
                                builder.move_to(sc);
                            } else {
                                builder.line_to(sc);
                            }
                        }
                        builder.close();
                    });
                    if let Some(fill) = fill_active {
                        frame.fill(&path, fill);
                    }
                    frame.stroke(&path, stroke);
                }
                VectorPrimitive::Text { x, y, text } => {
                    let chars = text.chars().count();
                    let (cx, cy) = crate::labels::command_text(x, y, chars, orientation);
                    frame.fill_text(Text {
                        content: text,
                        position: self.world_to_screen(ox + cx, oy + cy),
                        color: stroke_color,
                        size: (crate::labels::COMMAND_TEXT * self.zoom).clamp(8.0, 16.0),
                        horizontal_alignment: Horizontal::Center,
                        vertical_alignment: Vertical::Center,
                        ..Text::default()
                    });
                }
            }
        }
    }

    /// TAG de uma peça de fluidos. Os símbolos da biblioteca não se animam: durante a simulação
    /// mostram a leitura ao lado da TAG.
    pub fn fluid_label(&self, item: &SchematicItem) -> String {
        let label = crate::pneu::symbols::rotulo_com_vinculos(item);
        if self.sim_running && crate::pneu::qet_hidraulico::simbolo_do_item(item).is_some() {
            if let Some(reading) =
                crate::sim::fluids::live_reading_in(self.language, item, &self.doc.sim)
            {
                return format!("{label}  {reading}");
            }
        }
        label
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw_svg_symbol(
        &self,
        frame: &mut Frame,
        origin_x: i32,
        origin_y: i32,
        orientation: i32,
        svg_path: &str,
        stroke_color: Color,
        stroke_width: f32,
        fill_active: Option<Color>,
        target_span: f32,
    ) -> bool {
        let Some(parsed) = crate::svg_symbol::get_parsed_svg(svg_path) else {
            return false;
        };
        if parsed.shapes.is_empty() {
            return false;
        }

        let stroke_regular = Stroke::default()
            .with_color(stroke_color)
            .with_width(stroke_width);

        let mut stroke_dashed = stroke_regular;
        stroke_dashed.line_dash = LineDash {
            segments: &[4.0, 3.0],
            offset: 0,
        };

        let mut stroke_qet_housing = Stroke::default()
            .with_color(stroke_color)
            .with_width((stroke_width * 0.65).max(0.8));
        stroke_qet_housing.line_dash = LineDash {
            segments: &[2.5, 2.5],
            offset: 0,
        };

        let tok = self.tokens();
        let default_fill = Color { a: 0.08, ..tok.ink };
        let white_fill = tok.sheet;
        let ox = origin_x as f32;
        let oy = origin_y as f32;

        let resolve_shape_fill = |fill_mode: crate::svg_symbol::SvgFill| -> Option<Color> {
            match fill_mode {
                crate::svg_symbol::SvgFill::Solid => Some(stroke_color),
                crate::svg_symbol::SvgFill::White => Some(fill_active.unwrap_or(white_fill)),
                crate::svg_symbol::SvgFill::Tint => Some(fill_active.unwrap_or(default_fill)),
                crate::svg_symbol::SvgFill::None => {
                    if parsed.is_qet_native {
                        None
                    } else {
                        fill_active
                    }
                }
            }
        };

        for (shape, pen) in parsed.shapes_with_pens() {
            // Traço e cor desta forma: o vínculo mecânico é mais fino e o aviso é vermelho.
            let stroke_color = if pen.alert { tok.danger } else { stroke_color };
            let with_pen = |mut stroke: Stroke<'static>| {
                stroke.color = stroke_color;
                stroke.width *= pen.width;
                stroke
            };
            let stroke_regular = with_pen(stroke_regular);
            let stroke_dashed = with_pen(stroke_dashed);
            let stroke_qet_housing = with_pen(stroke_qet_housing);
            let resolve_shape_fill = |fill_mode| match fill_mode {
                crate::svg_symbol::SvgFill::Solid => Some(stroke_color),
                other => resolve_shape_fill(other),
            };
            match shape {
                crate::svg_symbol::SvgShape::Line {
                    x1,
                    y1,
                    x2,
                    y2,
                    dashed,
                } => {
                    let (lx1, ly1) = parsed.map_point(*x1, *y1, target_span);
                    let (lx2, ly2) = parsed.map_point(*x2, *y2, target_span);
                    let (rx1, ry1) = transform_offset_f32(lx1, ly1, orientation);
                    let (rx2, ry2) = transform_offset_f32(lx2, ly2, orientation);
                    let a = self.world_to_screen(ox + rx1, oy + ry1);
                    let b = self.world_to_screen(ox + rx2, oy + ry2);
                    let stroke = if *dashed {
                        stroke_dashed
                    } else {
                        stroke_regular
                    };
                    frame.stroke(&Path::line(a, b), stroke);
                }
                crate::svg_symbol::SvgShape::Polyline { points } => {
                    if points.len() < 2 {
                        continue;
                    }
                    let path = Path::new(|builder| {
                        for (idx, &(px, py)) in points.iter().enumerate() {
                            let (lx, ly) = parsed.map_point(px, py, target_span);
                            let (rx, ry) = transform_offset_f32(lx, ly, orientation);
                            let sc = self.world_to_screen(ox + rx, oy + ry);
                            if idx == 0 {
                                builder.move_to(sc);
                            } else {
                                builder.line_to(sc);
                            }
                        }
                    });
                    frame.stroke(&path, stroke_regular);
                }
                crate::svg_symbol::SvgShape::Polygon { points, fill } => {
                    if points.is_empty() {
                        continue;
                    }
                    let path = Path::new(|builder| {
                        for (idx, &(px, py)) in points.iter().enumerate() {
                            let (lx, ly) = parsed.map_point(px, py, target_span);
                            let (rx, ry) = transform_offset_f32(lx, ly, orientation);
                            let sc = self.world_to_screen(ox + rx, oy + ry);
                            if idx == 0 {
                                builder.move_to(sc);
                            } else {
                                builder.line_to(sc);
                            }
                        }
                        builder.close();
                    });
                    if let Some(fill_col) = resolve_shape_fill(*fill) {
                        frame.fill(&path, fill_col);
                    }
                    frame.stroke(&path, stroke_regular);
                }
                crate::svg_symbol::SvgShape::Circle {
                    cx,
                    cy,
                    r,
                    is_terminal,
                    fill,
                } => {
                    if *is_terminal {
                        continue;
                    }
                    let (lx, ly) = parsed.map_point(*cx, *cy, target_span);
                    let (rx, ry) = transform_offset_f32(lx, ly, orientation);
                    let center = self.world_to_screen(ox + rx, oy + ry);
                    let rad = r * parsed.length_scale(target_span) * self.zoom;
                    let circle_path = Path::circle(center, rad.max(1.2));
                    if let Some(fill_col) = resolve_shape_fill(*fill) {
                        frame.fill(&circle_path, fill_col);
                    }
                    frame.stroke(&circle_path, stroke_regular);
                }
                crate::svg_symbol::SvgShape::Ellipse {
                    cx,
                    cy,
                    rx,
                    ry,
                    fill,
                } => {
                    let steps = 64;
                    let ellipse_path = Path::new(|builder| {
                        for i in 0..steps {
                            let ang = (i as f32 / steps as f32) * 2.0 * std::f32::consts::PI;
                            let px = cx + rx * ang.cos();
                            let py = cy + ry * ang.sin();
                            let (lx, ly) = parsed.map_point(px, py, target_span);
                            let (rot_x, rot_y) = transform_offset_f32(lx, ly, orientation);
                            let sc = self.world_to_screen(ox + rot_x, oy + rot_y);
                            if i == 0 {
                                builder.move_to(sc);
                            } else {
                                builder.line_to(sc);
                            }
                        }
                        builder.close();
                    });
                    if let Some(fill_col) = resolve_shape_fill(*fill) {
                        frame.fill(&ellipse_path, fill_col);
                    }
                    frame.stroke(&ellipse_path, stroke_regular);
                }
                crate::svg_symbol::SvgShape::Rect {
                    x,
                    y,
                    w,
                    h,
                    dashed,
                    fill,
                } => {
                    let pts = [
                        parsed.map_point(*x, *y, target_span),
                        parsed.map_point(*x + *w, *y, target_span),
                        parsed.map_point(*x + *w, *y + *h, target_span),
                        parsed.map_point(*x, *y + *h, target_span),
                    ];
                    let rect_path = Path::new(|builder| {
                        for (idx, &(lx, ly)) in pts.iter().enumerate() {
                            let (rx, ry) = transform_offset_f32(lx, ly, orientation);
                            let sc = self.world_to_screen(ox + rx, oy + ry);
                            if idx == 0 {
                                builder.move_to(sc);
                            } else {
                                builder.line_to(sc);
                            }
                        }
                        builder.close();
                    });
                    if let Some(fill_col) = resolve_shape_fill(*fill) {
                        frame.fill(&rect_path, fill_col);
                    }
                    let stroke = if *dashed && parsed.is_qet_native {
                        stroke_qet_housing
                    } else if *dashed {
                        stroke_dashed
                    } else {
                        stroke_regular
                    };
                    frame.stroke(&rect_path, stroke);
                }
                crate::svg_symbol::SvgShape::Text {
                    x,
                    y,
                    text,
                    size,
                    rotation,
                    exata,
                } => {
                    let (lx, ly) = parsed.map_point(*x, *y, target_span);
                    let (rx, ry) = transform_offset_f32(lx, ly, orientation);
                    let raw_pos = self.world_to_screen(ox + rx, oy + ry);
                    let (font_size, offset_y) = if *exata {
                        let fs = size * parsed.scale_factor() * self.zoom;
                        (fs, -fs * 0.78)
                    } else if parsed.is_qet_native {
                        let fs = (size * 1.15 * self.zoom).clamp(6.0, 22.0);
                        (fs, -fs * 0.82)
                    } else if parsed.is_cade_svg {
                        let fs = (size * 0.25 * self.zoom).clamp(8.0, 16.0);
                        (fs, 0.0)
                    } else {
                        let fs = (size * parsed.scale_factor() * self.zoom).clamp(5.0, 16.0);
                        (fs, -fs * 0.82)
                    };

                    if orientation.rem_euclid(8) != 0 && !parsed.is_qet_native {
                        let ((x, y), angle) = crate::labels::symbol_text(
                            (raw_pos.x, raw_pos.y),
                            offset_y,
                            font_size,
                            text.chars().count(),
                            *rotation,
                            orientation,
                        );
                        frame.with_save(|f| {
                            f.translate(Vector::new(x, y));
                            f.rotate(angle.to_radians());
                            f.fill_text(Text {
                                content: text.clone(),
                                position: Point::ORIGIN,
                                color: stroke_color,
                                size: font_size,
                                horizontal_alignment: Horizontal::Center,
                                vertical_alignment: Vertical::Center,
                                ..Text::default()
                            });
                        });
                        continue;
                    }

                    let total_rot_deg = match orientation.rem_euclid(4) {
                        1 => *rotation + 90.0,
                        2 => *rotation + 180.0,
                        3 => *rotation + 270.0,
                        _ => *rotation,
                    };

                    // Letras exatas: a meia altura das maiúsculas, como na exportação e nas peças
                    // rodadas.
                    let (offset_y, vertical_alignment) = if *exata {
                        (offset_y + 0.42 * font_size, Vertical::Center)
                    } else {
                        (offset_y, Vertical::Top)
                    };
                    if total_rot_deg.abs() > 0.1 {
                        let rad = total_rot_deg.to_radians();
                        frame.with_save(|f| {
                            f.translate(Vector::new(raw_pos.x, raw_pos.y));
                            f.rotate(rad);
                            f.fill_text(Text {
                                content: text.clone(),
                                position: Point::new(0.0, offset_y),
                                color: stroke_color,
                                size: font_size,
                                vertical_alignment,
                                ..Text::default()
                            });
                        });
                    } else {
                        frame.fill_text(Text {
                            content: text.clone(),
                            position: Point::new(raw_pos.x, raw_pos.y + offset_y),
                            color: stroke_color,
                            size: font_size,
                            vertical_alignment,
                            ..Text::default()
                        });
                    }
                }
            }
        }
        true
    }

    pub fn draw_item(&self, frame: &mut Frame, item: &SchematicItem) {
        let is_selected = self.selected_ids.contains(&item.id) || self.selected_id == Some(item.id);
        let tok = self.tokens();

        if item.is_wire() {
            let mut paint = self.wire_paint(item);
            if is_selected {
                paint.color = tok.focus;
                paint.width += 1.0;
                paint.stripe = None;
                paint.halo = None;
            }
            let (color, width) = (paint.color, paint.width);
            let disp = if self.doc.settings.displace_lines != 0 {
                let is_horiz = item.y1 == item.y2 && item.x1 != item.x2;
                let is_vert = item.x1 == item.x2 && item.y1 != item.y2;
                let mut overlap_rank = 0usize;
                if is_horiz || is_vert {
                    let a_min = if is_horiz {
                        item.x1.min(item.x2)
                    } else {
                        item.y1.min(item.y2)
                    };
                    let a_max = if is_horiz {
                        item.x1.max(item.x2)
                    } else {
                        item.y1.max(item.y2)
                    };
                    for other in &self.doc.items {
                        if other.id < item.id && other.is_wire() {
                            if is_horiz && other.y1 == item.y1 && other.y2 == item.y2 {
                                let b_min = other.x1.min(other.x2);
                                let b_max = other.x1.max(other.x2);
                                if a_min < b_max && b_min < a_max {
                                    overlap_rank += 1;
                                }
                            } else if is_vert && other.x1 == item.x1 && other.x2 == item.x2 {
                                let b_min = other.y1.min(other.y2);
                                let b_max = other.y1.max(other.y2);
                                if a_min < b_max && b_min < a_max {
                                    overlap_rank += 1;
                                }
                            }
                        }
                    }
                }
                overlap_rank as f32 * self.doc.settings.line_displacement_offset()
            } else {
                0.0
            };
            let (ox, oy) = if item.x1 == item.x2 {
                (disp, 0.0)
            } else {
                (0.0, disp)
            };
            let a = self.world_to_screen(item.x1 as f32 + ox, item.y1 as f32 + oy);
            let b = self.world_to_screen(item.x2 as f32 + ox, item.y2 as f32 + oy);
            let line = Path::line(a, b);
            if paint.glow {
                frame.stroke(
                    &line,
                    Stroke::default()
                        .with_color(Color { a: 0.28, ..color })
                        .with_width(width + 5.0)
                        .with_line_cap(LineCap::Round),
                );
            }
            if let Some(halo) = paint.halo {
                frame.stroke(
                    &line,
                    Stroke::default()
                        .with_color(halo)
                        .with_width(width + 2.4)
                        .with_line_cap(LineCap::Round),
                );
            }
            frame.stroke(&line, Stroke::default().with_color(color).with_width(width));
            if let Some(stripe) = paint.stripe {
                let dash = (2.0 * self.zoom).max(4.0);
                frame.stroke(
                    &line,
                    Stroke {
                        line_dash: LineDash {
                            segments: &[dash, dash],
                            offset: 0,
                        },
                        ..Stroke::default().with_color(stripe).with_width(width)
                    },
                );
            }
            if item.is_hose_trunk() {
                let inner_stroke = Stroke::default()
                    .with_color(tok.bg_canvas)
                    .with_width((width * 0.35).max(0.8));
                frame.stroke(&Path::line(a, b), inner_stroke);
            }
            if !item.tag.is_empty()
                && item.show_tag == 1
                && self.show_texts
                && self.doc.settings.show_tags_flag()
            {
                let mx = (item.x1 + item.x2) as f32 * 0.5 + ox;
                let my = (item.y1 + item.y2) as f32 * 0.5 + oy;
                let tpos = self.world_to_screen(mx + 0.5, my - 2.2);
                frame.fill_text(Text {
                    content: item.tag.clone(),
                    position: tpos,
                    color,
                    size: (2.6 * self.zoom).clamp(7.0, 12.0),
                    ..Text::default()
                });
            }
            return;
        }

        if item.is_junction() {
            let (color, _) = self.wire_color(item);
            let center = self.world_to_screen(item.x1 as f32, item.y1 as f32);
            frame.fill(
                &Path::circle(center, (0.9 * self.zoom).clamp(2.2, 5.0)),
                color,
            );
            return;
        }

        // Texto em linha ou Campo de texto gráfico (tipo == 8)
        if item.tipo == 8 {
            let world_h = item.text_world_height();
            let font_sz = (world_h * self.zoom).clamp(7.0, 96.0);
            let line_step = world_h * 1.32 * self.zoom;
            let text_color = self.resolve_graphic_color(item, is_selected, tok.focus, tok.text);
            let text_font = Font {
                weight: if item.text_is_bold() {
                    Weight::Bold
                } else {
                    Weight::Normal
                },
                ..Font::UI
            };
            let (local_w, local_h) = item.text_local_size();
            let ox = if item.subvariant == 1 {
                item.x1.min(item.x2) as f32
            } else {
                item.x1 as f32
            };
            let oy = if item.subvariant == 1 {
                item.y1.min(item.y2) as f32
            } else {
                item.y1 as f32
            };
            let origin = self.world_to_screen(ox, oy);
            let angle = (item.orientation.rem_euclid(4) as f32) * std::f32::consts::FRAC_PI_2;

            frame.with_save(|frame| {
                frame.translate(Vector::new(origin.x, origin.y));
                if angle != 0.0 {
                    frame.rotate(angle);
                }

                let box_sz = Size::new(local_w as f32 * self.zoom, local_h as f32 * self.zoom);
                if item.subvariant == 1 {
                    frame.fill_rectangle(Point::ORIGIN, box_sz, Color { a: 0.08, ..tok.s2 });
                    frame.stroke(
                        &Path::rectangle(Point::ORIGIN, box_sz),
                        Stroke::default()
                            .with_color(if is_selected { tok.focus } else { tok.text2 })
                            .with_width(if is_selected { 1.6 } else { 1.1 }),
                    );
                } else if is_selected {
                    let pad = 2.0 * self.zoom * 0.5;
                    frame.fill_rectangle(
                        Point::new(-pad, -pad),
                        Size::new(box_sz.width + pad * 2.0, box_sz.height + pad * 2.0),
                        Color {
                            a: 0.08,
                            ..tok.focus
                        },
                    );
                    frame.stroke(
                        &Path::rectangle(
                            Point::new(-pad, -pad),
                            Size::new(box_sz.width + pad * 2.0, box_sz.height + pad * 2.0),
                        ),
                        Stroke::default().with_color(tok.focus).with_width(1.1),
                    );
                }

                let (pad_x, pad_y) = if item.subvariant == 1 {
                    (1.5 * self.zoom, 1.2 * self.zoom)
                } else {
                    (0.0, 0.0)
                };
                if !item.trailing_str.is_empty() {
                    for (idx, line) in item.trailing_str.split('\n').enumerate() {
                        if line.is_empty() {
                            continue;
                        }
                        frame.fill_text(Text {
                            content: line.to_string(),
                            position: Point::new(pad_x, pad_y + (idx as f32) * line_step),
                            color: text_color,
                            size: font_sz,
                            font: text_font,
                            ..Text::default()
                        });
                    }
                }
            });
            return;
        }

        // Linha gráfica auxiliar (tipo == 1)
        if item.tipo == 1 {
            let a = self.world_to_screen(item.x1 as f32, item.y1 as f32);
            let b = self.world_to_screen(item.x2 as f32, item.y2 as f32);
            let line_color =
                self.resolve_graphic_color(item, is_selected, tok.focus, tok.sheet_line);
            let stroke = Self::graphic_stroke(line_color, item, is_selected);
            if (item.x1, item.y1) == (item.x2, item.y2) {
                frame.fill(&Path::circle(a, 1.8), line_color);
            } else {
                frame.stroke(&Path::line(a, b), stroke);
            }
            if is_selected && !self.sim_running {
                self.draw_graphic_handles(frame, item, &tok);
            }
            return;
        }

        // Retângulo gráfico (tipo == 2 vazado, tipo == 4 preenchido/colorido RE: 0x00439210)
        if matches!(item.tipo, 2 | 4) {
            let min_x = item.x1.min(item.x2) as f32;
            let min_y = item.y1.min(item.y2) as f32;
            let w = (item.x2 - item.x1).abs().max(2) as f32;
            let h = (item.y2 - item.y1).abs().max(2) as f32;
            let tl = self.world_to_screen(min_x, min_y);
            let sz = Size::new(w * self.zoom, h * self.zoom);
            let rect_color =
                self.resolve_graphic_color(item, is_selected, tok.focus, tok.sheet_line);
            let stroke = Self::graphic_stroke(rect_color, item, is_selected);
            let path = if item.graphic_rounded_corners() {
                let rad = (4.0 * self.zoom).min(sz.width * 0.25).min(sz.height * 0.25);
                Path::rounded_rectangle(tl, sz, rad)
            } else {
                Path::rectangle(tl, sz)
            };
            if item.graphic_has_fill() {
                let base_fill = self.resolve_graphic_color(item, false, tok.focus, tok.primary);
                frame.fill(
                    &path,
                    Color {
                        a: if item.tipo == 4 { 0.30 } else { 0.12 },
                        ..base_fill
                    },
                );
            }
            frame.stroke(&path, stroke);
            if is_selected && !self.sim_running {
                self.draw_graphic_handles(frame, item, &tok);
            }
            return;
        }

        // Círculo / Elipse gráfica (tipo == 3 vazado, tipo == 5 preenchida/colorida RE: 0x00439290)
        if matches!(item.tipo, 3 | 5) {
            let cx = (item.x1 + item.x2) as f32 * 0.5;
            let cy = (item.y1 + item.y2) as f32 * 0.5;
            let rx = ((item.x2 - item.x1).abs() as f32 * 0.5).max(2.0);
            let ry = ((item.y2 - item.y1).abs() as f32 * 0.5).max(2.0);
            let stroke_col =
                self.resolve_graphic_color(item, is_selected, tok.focus, tok.sheet_line);
            let stroke = Self::graphic_stroke(stroke_col, item, is_selected);
            if item.graphic_has_fill() {
                let base_fill = self.resolve_graphic_color(item, false, tok.focus, tok.primary);
                let fill_path = Path::new(|builder| {
                    let steps = 48;
                    for i in 0..steps {
                        let ang = (i as f32 / steps as f32) * std::f32::consts::TAU;
                        let pt = self.world_to_screen(cx + rx * ang.cos(), cy - ry * ang.sin());
                        if i == 0 {
                            builder.move_to(pt);
                        } else {
                            builder.line_to(pt);
                        }
                    }
                    builder.close();
                });
                frame.fill(
                    &fill_path,
                    Color {
                        a: if item.tipo == 5 { 0.30 } else { 0.12 },
                        ..base_fill
                    },
                );
            }
            self.stroke_graphic_ellipse_world(frame, cx, cy, rx, ry, stroke);
            if is_selected && !self.sim_running {
                self.draw_graphic_handles(frame, item, &tok);
            }
            return;
        }

        // Arco gráfico (tipo == 10 no RustSimu para evitar colisão com tipo == 4 Retângulo preenchido no .cad)
        if item.tipo == 10 {
            let (cx, cy, rx, ry, start_deg, sweep_deg) = crate::export::graphic_arc_params(item);
            let stroke_col =
                self.resolve_graphic_color(item, is_selected, tok.focus, tok.sheet_line);
            let stroke = Self::graphic_stroke(stroke_col, item, is_selected);
            if sweep_deg.abs() >= 360.0 {
                self.stroke_graphic_ellipse_world(frame, cx, cy, rx, ry, stroke);
            } else {
                self.stroke_graphic_arc_world(frame, cx, cy, rx, ry, start_deg, sweep_deg, stroke);
            }
            if is_selected && !self.sim_running {
                self.draw_graphic_handles(frame, item, &tok);
            }
            return;
        }

        // Imagem BMP/gráfica importada (tipo == 9 RE: 0x004338f0 + Cdib.cpp)
        if item.tipo == 9 {
            let min_x = item.x1.min(item.x2) as f32;
            let min_y = item.y1.min(item.y2) as f32;
            let w = (item.x2 - item.x1).abs().max(12) as f32;
            let h = (item.y2 - item.y1).abs().max(12) as f32;
            let tl = self.world_to_screen(min_x, min_y);
            let sz = Size::new(w * self.zoom, h * self.zoom);
            let border_col = self.resolve_graphic_color(item, is_selected, tok.focus, tok.primary);
            frame.fill_rectangle(
                tl,
                sz,
                Color {
                    a: 0.10,
                    ..border_col
                },
            );
            frame.stroke(
                &Path::rectangle(tl, sz),
                Stroke::default()
                    .with_color(border_col)
                    .with_width(if is_selected { 2.0 } else { 1.2 }),
            );
            // X diagonal leve + rótulo do arquivo (renderização real de pixels ocorre em Exportação PNG/JPG/BMP/SVG/PDF)
            let br = Point::new(tl.x + sz.width, tl.y + sz.height);
            let tr = Point::new(tl.x + sz.width, tl.y);
            let bl = Point::new(tl.x, tl.y + sz.height);
            let diag_stroke = Stroke::default()
                .with_color(Color {
                    a: 0.35,
                    ..border_col
                })
                .with_width(0.8);
            frame.stroke(&Path::line(tl, br), diag_stroke);
            frame.stroke(&Path::line(tr, bl), diag_stroke);
            let label = std::path::Path::new(&item.trailing_str)
                .file_name()
                .and_then(|n| n.to_str())
                .filter(|s| !s.is_empty())
                .unwrap_or(self.language.tr("Imagem"));
            frame.fill_text(Text {
                content: format!("[IMG] {label}"),
                position: self.world_to_screen(min_x + 2.0, min_y + (h * 0.45)),
                color: if is_selected { tok.focus } else { tok.text },
                size: (2.8 * self.zoom).clamp(8.5, 13.5),
                ..Text::default()
            });
            if is_selected && !self.sim_running {
                self.draw_graphic_handles(frame, item, &tok);
            }
            return;
        }

        // Elemento nativo importado de projeto QElectroTech (.qet) ou símbolo canônico D2
        if let Some(qet_type) = item
            .symbol_id_or_slug()
            .filter(|slug| crate::svg_symbol::has_svg(slug))
        {
            let sim_st = self.doc.sim.get(item.id);
            // Num cilindro de ar vê-se o movimento e o ar nas câmaras: não muda de cor.
            let air_cylinder = crate::pneu::cilindro::e_cilindro(qet_type);
            let active_in_sim =
                self.sim_running && !air_cylinder && (sim_st.active || sim_st.manual_latched);
            let stroke_color = if is_selected {
                tok.focus
            } else if self.sim_running && sim_st.fault {
                tok.danger
            } else if active_in_sim {
                tok.success
            } else if item.color != 0 {
                self.user_color(item.color)
            } else {
                tok.ink
            };

            // Nos motores só os triângulos do óleo e a ponta da seta têm preenchimento.
            let fill_active =
                if active_in_sim && !matches!(qet_type, "PAR2" | crate::pneu::hidraulica::MOTOR) {
                    Some(Color {
                        a: 0.35,
                        ..tok.success
                    })
                } else {
                    None
                };

            if is_selected {
                if let Some(parsed) = crate::svg_symbol::get_parsed_svg(qet_type) {
                    let (vx, vy, vw, vh) = parsed.view_box;
                    let s = parsed.scale_factor();
                    let (scale_vx, scale_vy, scale_vw, scale_vh) = (vx * s, vy * s, vw * s, vh * s);
                    let (p1x, p1y) = transform_offset_f32(scale_vx, scale_vy, item.orientation);
                    let (p2x, p2y) = transform_offset_f32(
                        scale_vx + scale_vw,
                        scale_vy + scale_vh,
                        item.orientation,
                    );
                    let min_x = (item.x1 as f32 + p1x.min(p2x)) - 2.0;
                    let max_x = (item.x1 as f32 + p1x.max(p2x)) + 2.0;
                    let min_y = (item.y1 as f32 + p1y.min(p2y)) - 2.0;
                    let max_y = (item.y1 as f32 + p1y.max(p2y)) + 2.0;
                    let tl = self.world_to_screen(min_x, min_y);
                    let sz = Size::new((max_x - min_x) * self.zoom, (max_y - min_y) * self.zoom);
                    frame.fill_rectangle(
                        tl,
                        sz,
                        Color {
                            a: 0.10,
                            ..tok.focus
                        },
                    );
                    frame.stroke(
                        &Path::rectangle(tl, sz),
                        Stroke::default().with_color(tok.focus).with_width(1.2),
                    );
                }
            }

            // FluidSIM: cilindros usam haste interpolada por pos_pm; manômetro usa `_active` na simulação.
            let svg_key = {
                crate::pneu::palette::ensure_svg_registrados();
                let animated = self
                    .sim_running
                    .then(|| crate::pneu::symbols::chave_animada(qet_type, sim_st.timer_elapsed_ms))
                    .flatten();
                if let Some(key) = animated {
                    key
                } else {
                    let sentido = if self.sim_running {
                        sim_st.motor_dir
                    } else {
                        0
                    };
                    let active_key = crate::pneu::symbols::chave_ativa(qet_type, sentido);
                    let use_active = if self.sim_running {
                        active_in_sim || crate::pneu::symbols::classe_manometro(qet_type)
                    } else {
                        item.symbol_state == Some('1')
                    };
                    if use_active && crate::svg_symbol::get_parsed_svg(&active_key).is_some() {
                        active_key
                    } else {
                        qet_type.to_string()
                    }
                }
            };

            if self.sim_running && air_cylinder {
                self.draw_cylinder_air(frame, item);
            }

            self.draw_svg_symbol(
                frame,
                item.x1,
                item.y1,
                item.orientation,
                &svg_key,
                stroke_color,
                1.5,
                fill_active,
                1.0,
            );

            // Manómetro: mostra a pressão do ramo dentro do visor durante a simulação.
            if self.sim_running && crate::pneu::symbols::classe_manometro(qet_type) {
                let (mx, my) = crate::pneu::svg_editaveis::CENTRO_MANOMETRO;
                let (cx_off, cy_off) = transform_offset_f32(mx, my, item.orientation);
                let cpos = self.world_to_screen(item.x1 as f32 + cx_off, item.y1 as f32 + cy_off);
                frame.fill_text(Text {
                    content: crate::pneu::symbols::leitura_manometro(
                        qet_type,
                        sim_st.timer_elapsed_ms,
                    ),
                    position: cpos,
                    color: tok.ink,
                    size: (2.6 * self.zoom).clamp(7.0, 14.0),
                    horizontal_alignment: Horizontal::Center,
                    vertical_alignment: Vertical::Center,
                    ..Text::default()
                });
            }

            // Desenha bornes (pinos) nos terminais do símbolo SVG apenas se for cabável
            let is_wireable = if let Some(dict) = crate::canonical::global_dictionary() {
                dict.get(qet_type).is_none_or(|el| el.is_wireable())
            } else {
                true
            };

            if self.show_terminals && is_wireable {
                if let Some(parsed) = crate::svg_symbol::get_parsed_svg(&svg_key) {
                    for shape in &parsed.shapes {
                        if let crate::svg_symbol::SvgShape::Circle {
                            cx,
                            cy,
                            is_terminal: true,
                            ..
                        } = shape
                        {
                            let (lx, ly) = parsed.map_point(*cx, *cy, 1.0);
                            let (rx, ry) = transform_offset_f32(lx, ly, item.orientation);
                            let pt =
                                self.world_to_screen((item.x1 as f32) + rx, (item.y1 as f32) + ry);
                            let pin_rad =
                                (crate::model::TERMINAL_RADIUS_UNITS * self.zoom).clamp(1.2, 4.0);
                            frame.stroke(
                                &Path::circle(pt, pin_rad),
                                Stroke::default().with_color(tok.danger).with_width(1.0),
                            );
                        }
                    }
                }
            }

            // Bornes elétricos de pressostatos e conversores: o nome vem das propriedades.
            if self.show_texts && self.show_pin_numbers && self.doc.settings.show_pin_numbers_flag()
            {
                for (nome, at) in crate::labels::fluid_pin_labels(item) {
                    frame.fill_text(Text {
                        content: nome,
                        position: self.world_to_screen(at.x, at.y),
                        color: tok.text2,
                        size: (2.4 * self.zoom).clamp(6.5, 11.5),
                        horizontal_alignment: at.h,
                        vertical_alignment: at.v,
                        ..Text::default()
                    });
                }
            }

            // Desenha tag do elemento
            if self.show_texts
                && self.doc.settings.show_tags_flag()
                && item.show_tag == 1
                && !item.tag.is_empty()
            {
                let content = self.fluid_label(item);
                let at = crate::labels::tag(item, &content);
                let tag_color = tok.w_cmd;
                frame.fill_text(Text {
                    content,
                    position: self.world_to_screen(at.x, at.y),
                    color: tag_color,
                    size: (3.0 * self.zoom).clamp(8.0, 15.0),
                    horizontal_alignment: at.h,
                    vertical_alignment: at.v,
                    ..Text::default()
                });
            }

            return;
        }

        let Some(sym) = find_symbol_ref(item.tipo) else {
            // Símbolo não catalogado: desenha fallback visual explícito (retângulo tracejado com a tag)
            // para garantir que NUNCA fique invisível ou em branco no canvas.
            let tl = self.world_to_screen((item.x1 - 6) as f32, (item.y1 - 6) as f32);
            let sz = Size::new(12.0 * self.zoom, 12.0 * self.zoom);
            let box_color = if is_selected { tok.focus } else { tok.amber };
            let mut stroke = Stroke::default().with_color(box_color).with_width(1.3);
            stroke.line_dash = LineDash {
                segments: &[3.0, 2.0],
                offset: 0,
            };
            frame.stroke(&Path::rectangle(tl, sz), stroke);
            let label = if !item.tag.is_empty() {
                item.tag.clone()
            } else {
                "?".to_string()
            };
            frame.fill_text(Text {
                content: label,
                position: Point::new(tl.x + 2.0, tl.y + 2.0),
                color: box_color,
                size: (2.8 * self.zoom).clamp(7.5, 13.0),
                ..Text::default()
            });
            return;
        };

        // Caixa de seleção quando selecionado
        if is_selected {
            let (bx1, by1, bx2, by2) = (
                sym.bounds.0 / 5,
                sym.bounds.1 / 5,
                sym.bounds.2 / 5,
                sym.bounds.3 / 5,
            );
            let (p1x, p1y) = transform_offset(bx1, by1, item.orientation);
            let (p2x, p2y) = transform_offset(bx2, by2, item.orientation);
            let min_x = (item.x1 + p1x.min(p2x) - 1) as f32;
            let max_x = (item.x1 + p1x.max(p2x) + 1) as f32;
            let min_y = (item.y1 + p1y.min(p2y) - 1) as f32;
            let max_y = (item.y1 + p1y.max(p2y) + 1) as f32;
            let tl = self.world_to_screen(min_x, min_y);
            let sz = Size::new((max_x - min_x) * self.zoom, (max_y - min_y) * self.zoom);
            frame.fill_rectangle(
                tl,
                sz,
                Color {
                    a: 0.10,
                    ..tok.focus
                },
            );
            frame.stroke(
                &Path::rectangle(tl, sz),
                Stroke::default().with_color(tok.focus).with_width(1.2),
            );
        }

        // Escolhe comandos vetoriais e cores conforme o estado de simulação
        let sim_st = self.doc.sim.get(item.id);
        let is_motor_active = matches!(item.tipo, 1000..=1012)
            && (sim_st.motor_dir != 0 || sim_st.motor_mode != crate::model::MotorMode::Off);
        let active_in_sim = self.sim_running
            && (sim_st.active
                || is_motor_active
                || (matches!(item.tipo, 7500..=7600) && sim_st.sensor_triggered));
        let cmds = if active_in_sim {
            sym.active_cmds
        } else {
            sym.idle_cmds
        };

        let is_lamp = item.is_lamp_or_signaling();

        let stroke_color = if is_selected {
            tok.focus
        } else if self.sim_running && sim_st.fault && crate::sim::fused_poles(item.tipo) == 0 {
            // Num fusível, o vermelho fica só no polo fundido.
            tok.danger
        } else if active_in_sim && !crate::symbols::state_in_drawing(item.tipo) {
            if is_lamp {
                tok.lamp_color(item.color)
            } else {
                match item.tipo {
                    3000..=3020 => tok.success,
                    10500..=10509 | 10550 => tok.primary,
                    7500..=7600 => {
                        if sim_st.sensor_triggered {
                            tok.success
                        } else {
                            tok.primary
                        }
                    }
                    _ => tok.danger,
                }
            }
        } else if item.color != 0 && !is_lamp && item.tipo != 8023 {
            let r = ((item.color >> 16) & 0xFF) as f32 / 255.0;
            let g = ((item.color >> 8) & 0xFF) as f32 / 255.0;
            let b = (item.color & 0xFF) as f32 / 255.0;
            Color::from_rgb(r, g, b)
        } else if crate::symbols_retired::is_retired_tipo(item.tipo) {
            tok.amber
        } else {
            tok.ink
        };

        // Uma peça que mostra o estado no desenho não leva cor de fundo: um semicondutor vazado
        // está bloqueado.
        // A luz de uma lâmpada e a tecla do botão de painel são a exceção: têm a cor das propriedades.
        let pilot_lamp = crate::symbols::is_pilot_lamp(item.tipo);
        let glows = !crate::symbols::state_in_drawing(item.tipo) || pilot_lamp || item.tipo == 8023;
        let fill_active = if active_in_sim && glows {
            if item.tipo == 9009 {
                let alpha = if sim_st.timer_phase == 0 { 0.85 } else { 0.12 };
                Some(Color {
                    a: alpha,
                    ..tok.lamp_color(item.color)
                })
            } else if is_lamp || item.tipo == 8023 {
                Some(Color {
                    a: 0.75,
                    ..tok.lamp_color(item.color)
                })
            } else {
                match item.tipo {
                    7500..=7600 => Some(Color {
                        a: 0.25,
                        ..if sim_st.sensor_triggered {
                            tok.success
                        } else {
                            tok.primary
                        }
                    }),
                    10500..=10509 | 10550 => Some(Color {
                        a: 0.20,
                        ..tok.primary
                    }),
                    _ => None,
                }
            }
        } else if self.sim_running && sim_st.fault && crate::sim::fused_poles(item.tipo) == 0 {
            Some(Color {
                a: 0.30,
                ..tok.danger
            })
        } else if (is_lamp && glows) || item.tipo == 8023 {
            // Em repouso (idle), preenchimento suave da lente/botão para indicar visualmente a cor configurada
            Some(Color {
                a: if item.tipo == 8023 { 0.30 } else { 0.20 },
                ..tok.lamp_color(item.color)
            })
        } else {
            None
        };

        let mut drew_svg = false;
        let atuador = crate::pneu::atuadores::e_atuador(item.tipo);
        if let Some(svg_path) = sym.svg_for_item(item, self.sim_running, &sim_st, active_in_sim) {
            let max_pin_y = sym.pins.iter().map(|p| p.conn_pos.1).fold(0, i32::max) as f32;
            let target_span = if max_pin_y > 0.0 { max_pin_y } else { 12.0 };
            drew_svg = self.draw_svg_symbol(
                frame,
                item.x1,
                item.y1,
                item.orientation,
                &svg_path,
                stroke_color,
                sym.svg_stroke_width(),
                // A haste e o êmbolo dos atuadores tapam a mola com o fundo da folha, mesmo ativos.
                if atuador { None } else { fill_active },
                target_span,
            );
        }
        if !drew_svg {
            self.draw_symbol_primitives(
                frame,
                item.x1,
                item.y1,
                item.orientation,
                cmds,
                stroke_color,
                fill_active,
                1.6,
            );
        }

        // Desenha bornes (pinos) e seus números/nomes
        for (idx, pin_label, (wx, wy)) in sym.world_pins(item) {
            if self.show_terminals {
                let pt = self.world_to_screen(wx as f32, wy as f32);
                let pin_rad = (crate::model::TERMINAL_RADIUS_UNITS * self.zoom).clamp(1.2, 4.0);
                frame.stroke(
                    &Path::circle(pt, pin_rad),
                    Stroke::default().with_color(tok.danger).with_width(1.0),
                );
            }
            if self.show_texts
                && self.show_pin_numbers
                && self.doc.settings.show_pin_numbers_flag()
                && item.pin_visibility.get(idx).copied().unwrap_or(1) == 1
            {
                let at = crate::labels::pin_label(sym, item, idx, &pin_label);
                let pin_color = tok.text2;
                frame.fill_text(Text {
                    content: pin_label,
                    position: self.world_to_screen(at.x, at.y),
                    color: pin_color,
                    size: (2.4 * self.zoom).clamp(6.5, 11.5),
                    horizontal_alignment: at.h,
                    vertical_alignment: at.v,
                    ..Text::default()
                });
            }
        }

        // Desenha Tag (-KM1, -Q1, -S1, -M1)
        if self.show_texts
            && self.doc.settings.show_tags_flag()
            && item.show_tag == 1
            && !item.tag.is_empty()
        {
            let at = crate::labels::tag(item, &item.tag);
            let tag_color = tok.w_cmd;
            frame.fill_text(Text {
                content: item.tag.clone(),
                position: self.world_to_screen(at.x, at.y),
                color: tag_color,
                size: (3.0 * self.zoom).clamp(7.5, 14.0),
                horizontal_alignment: at.h,
                vertical_alignment: at.v,
                ..Text::default()
            });
        }

        // Desenha Valor / Contagem do Temporizador / Status do Motor
        let sim_st = if self.sim_running {
            self.doc.sim.get(item.id)
        } else {
            crate::model::ItemSimState::default()
        };
        if self.sim_running && matches!(item.tipo, 9004 | 9005 | 9006 | 9007 | 9015) {
            let sec = sim_st.timer_elapsed_ms as f64 / 1000.0;
            let preset = timer_preset_ms(&item.pins, &item.value) as f64 / 1000.0;
            let display_txt = if item.subvariant == 2 || matches!(item.tipo, 9006 | 9007 | 9015) {
                let off_preset =
                    crate::sim::timers::timer_off_preset_ms(&item.pins) as f64 / 1000.0;
                let phase_str = if item.tipo == 9006 {
                    if sim_st.timer_phase == 0 {
                        "TON"
                    } else {
                        "TOF"
                    }
                } else if sim_st.timer_phase == 0 {
                    "ON"
                } else {
                    "OFF"
                };
                let cycle_total = preset + off_preset;
                let cur = if cycle_total > 0.0 {
                    sec % cycle_total
                } else {
                    0.0
                };
                format!("{phase_str}: {cur:.1}s")
            } else {
                format!("{sec:.1}s/{preset:.1}s")
            };
            let (vx, vy, _) = crate::symbols::value_label(item);
            self.status_text(
                frame,
                item,
                (vx, vy),
                display_txt,
                tok.danger,
                (2.7, 7.0, 12.5),
            );
        } else if self.sim_running && item.tipo == 9014 {
            let minutes = self.doc.sim.sim_clock_minutes % 1440;
            let hh = minutes / 60;
            let mm = minutes % 60;
            let state_str = if crate::sim::weekly_timer_is_on(item, self.doc.sim.sim_clock_minutes)
            {
                "ON"
            } else {
                "OFF"
            };
            let (vx, vy, _) = crate::symbols::value_label(item);
            let content = format!("{hh:02}:{mm:02} {state_str}");
            self.status_text(frame, item, (vx, vy), content, tok.danger, (2.7, 7.0, 12.5));
        } else if self.sim_running && item.tipo == 9016 {
            let preset = item.value.trim().parse::<u32>().unwrap_or(5).max(1);
            let (vx, vy, _) = crate::symbols::value_label(item);
            let content = format!("{}/{preset}", sim_st.counter_value);
            self.status_text(frame, item, (vx, vy), content, tok.danger, (2.7, 7.0, 12.5));
        } else if self.sim_running && (item.tipo == 8020 || item.tipo == 8021) {
            let pos_lbl = match crate::sim::selector_position(&sim_st) {
                1 => "I",
                2 => "II",
                3 => "III",
                _ => "0",
            };
            // Por baixo da manopla.
            let (dx, dy) = transform_offset_f32(-7.25, 9.6, item.orientation);
            let vpos = self.world_to_screen(item.x1 as f32 + dx, item.y1 as f32 + dy);
            frame.fill_text(Text {
                content: pos_lbl.to_string(),
                position: vpos,
                color: tok.primary,
                size: (2.7 * self.zoom).clamp(7.0, 12.5),
                horizontal_alignment: Horizontal::Center,
                vertical_alignment: Vertical::Center,
                ..Text::default()
            });
        } else if self.sim_running && matches!(item.tipo, 1011 | 1012) {
            let deg = sim_st.stepper_angle_tenths as f32 / 10.0;
            let corner = ((item.x1 + 2) as f32, (item.y1 + 17) as f32);
            let color = if sim_st.active {
                tok.success
            } else {
                tok.text2
            };
            self.status_text(
                frame,
                item,
                corner,
                format!("{deg:.0}°"),
                color,
                (2.7, 7.0, 12.5),
            );
        } else if self.sim_running && item.tipo == 1009 {
            let lbl = if sim_st.brake_released {
                self.language.tr("LIBERADO")
            } else {
                self.language.tr("FREADO")
            };
            let color = if sim_st.brake_released {
                tok.success
            } else {
                tok.amber
            };
            let content = lbl.to_string();
            self.status_text(
                frame,
                item,
                ((item.x1 - 2) as f32, (item.y1 + 10) as f32),
                content,
                color,
                (2.6, 7.0, 12.0),
            );
        } else if self.sim_running && matches!(item.tipo, 1053..=1055 | 1057..=1060) {
            let val = sim_st.drive_level_tenths as f32 / 10.0;
            let txt = match item.tipo {
                1053 => format!("{val:.0}%"),
                1054 | 1055 => {
                    let dir = match sim_st.motor_dir {
                        1 => " CW",
                        -1 => " CCW",
                        _ => "",
                    };
                    format!("{val:.1} Hz{dir}")
                }
                _ => format!("{val:+.1} V"),
            };
            let color = tok.primary;
            self.status_text(
                frame,
                item,
                ((item.x1 + 1) as f32, (item.y1 + 20) as f32),
                txt,
                color,
                (2.7, 7.5, 13.0),
            );
        } else if self.sim_running && matches!(item.tipo, 7500..=7600) {
            let detected = crate::symbols::detector_detected(item, &sim_st);
            let mode = crate::sim::actuators::DetectorWiringMode::from_item(item);
            let txt = if item.tipo == 7551 {
                if sim_st.active {
                    self.language.tr("FEIXE ATIVO")
                } else if sim_st.manual_latched {
                    self.language.tr("BLOQ")
                } else {
                    "OFF"
                }
            } else if detected {
                match mode {
                    crate::sim::actuators::DetectorWiringMode::Npn => "NPN!",
                    crate::sim::actuators::DetectorWiringMode::TwoWire => self.language.tr("2F!"),
                    crate::sim::actuators::DetectorWiringMode::Pnp => "PNP!",
                }
            } else {
                mode.code()
            };
            // O estado toma o lugar do valor (PNP, NPN), que diz o mesmo.
            let (tx, ty, _) = crate::symbols::value_label(item);
            let color = if detected { tok.success } else { tok.text2 };
            let content = txt.to_string();
            self.status_text(frame, item, (tx, ty), content, color, (2.5, 7.0, 11.5));
        } else if self.sim_running && matches!(item.tipo, 10500..=10509 | 10550) {
            let frac = (sim_st.actuator_pos_permille as f32 / 1000.0).clamp(0.0, 1.0);
            let lbl = if item.tipo == 10507 {
                if sim_st.vacuum_active {
                    self.language.tr("VÁCUO!").to_string()
                } else {
                    "0 kPa".to_string()
                }
            } else if item.tipo == 10509 {
                let deg = sim_st.stepper_angle_tenths as f32 / 10.0;
                format!("{deg:.0}°")
            } else {
                format!("{:.0}%", frac * 100.0)
            };
            let (lx, ly) = crate::symbols::actuator_text_pos(item);
            let color = if sim_st.active || frac > 0.05 || sim_st.vacuum_active {
                tok.primary
            } else {
                tok.text2
            };
            self.status_text(frame, item, (lx, ly), lbl, color, (2.6, 7.0, 12.0));
        } else if self.sim_running && matches!(item.tipo, 9040..=9043) {
            if sim_st.active || sim_st.fault {
                let color = if sim_st.active {
                    tok.success
                } else {
                    tok.danger
                };
                let content = if sim_st.active {
                    "OK".to_string()
                } else {
                    self.language.tr("FALHA!").to_string()
                };
                self.status_text(
                    frame,
                    item,
                    ((item.x1 + 2) as f32, (item.y1 + 13) as f32),
                    content,
                    color,
                    (2.6, 7.0, 12.0),
                );
            }
        } else if self.sim_running && matches!(item.tipo, 1000..=1010) {
            let status_txt = if sim_st.fault {
                if item.tipo == 1005 {
                    self.language.tr("CURTO ENROL.!").to_string()
                } else {
                    self.language.tr("FALTA DE FASE!").to_string()
                }
            } else if sim_st.motor_mode == crate::model::MotorMode::Braked {
                self.language.tr("FREADO!").to_string()
            } else if sim_st.motor_dir != 0 {
                let dir_str = if sim_st.motor_dir == 1 { "CW" } else { "CCW" };
                format!(
                    "{} ({dir_str})",
                    self.language.tr(sim_st.motor_mode.label())
                )
            } else {
                String::new()
            };
            if !status_txt.is_empty() {
                let color = if sim_st.fault {
                    tok.danger
                } else if sim_st.motor_mode == crate::model::MotorMode::Braked {
                    tok.amber
                } else {
                    tok.success
                };
                self.status_text(
                    frame,
                    item,
                    crate::symbols::motor_status_pos(item),
                    status_txt,
                    color,
                    (2.8, 7.5, 13.0),
                );
            }
        } else if self.show_texts
            && self.doc.settings.show_values_flag()
            && item.show_value == 1
            && !item.value.is_empty()
        {
            let (vx, vy, texto) = crate::symbols::value_label(item);
            self.status_text(frame, item, (vx, vy), texto, tok.text2, (2.7, 7.0, 12.5));
        }
    }

    /// Texto do estado de uma peça em simulação; `corner` é o canto com a peça em pé e `size` a
    /// altura da letra em unidades, com o mínimo e o máximo em pixels.
    fn status_text(
        &self,
        frame: &mut Frame,
        item: &SchematicItem,
        corner: (f32, f32),
        content: String,
        color: Color,
        size: (f32, f32, f32),
    ) {
        let at = crate::labels::status(item, corner, &content);
        frame.fill_text(Text {
            content,
            position: self.world_to_screen(at.x, at.y),
            color,
            size: (size.0 * self.zoom).clamp(size.1, size.2),
            horizontal_alignment: at.h,
            vertical_alignment: at.v,
            ..Text::default()
        });
    }

    /// Desenha a folha inteira em `frame`, do tamanho da área visível.
    pub fn draw(&self, frame: &mut Frame, state: &Overlay) {
        let bounds = frame.size();
        let cursor = state.cursor;
        let tok = self.tokens();

        // Fundo da área de trabalho do CADe_SIMU
        frame.fill_rectangle(Point::ORIGIN, bounds, tok.workspace);

        // Folha A4 + grade + Cajetín
        self.draw_sheet_and_cajetin(frame);

        // Camada 0 (base): objetos vetoriais e imagens sempre abaixo dos cabos e elementos
        for item in &self.doc.items {
            if item.is_graphic_object() {
                self.draw_item(frame, item);
            }
        }
        // Camada 1: cabos elétricos
        for item in &self.doc.items {
            if item.is_wire() {
                self.draw_item(frame, item);
            }
        }
        // Camada 2 (topo): elementos elétricos, junções e anotações de texto
        for item in &self.doc.items {
            if !item.is_wire() && !item.is_graphic_object() {
                self.draw_item(frame, item);
            }
        }

        if self.sim_running {
            self.draw_tube_reading(frame, state.hover_world);
        }

        // Preview fantasma ao posicionar símbolo ou traçar cabo
        if !self.sim_running {
            let (hx, hy) = state.hover_world;
            let active_sym = match self.tool {
                EditorTool::PlaceSymbol(tipo) => Some(tipo),
                _ => self.dragging_symbol,
            };
            if let Some(tipo) = active_sym {
                if let Some(sym) = find_symbol_ref(tipo) {
                    let mut drew_svg = false;
                    if let Some((svg_idle, _)) = sym.svg_paths() {
                        let max_pin_y =
                            sym.pins.iter().map(|p| p.conn_pos.1).fold(0, i32::max) as f32;
                        let target_span = if max_pin_y > 0.0 { max_pin_y } else { 12.0 };
                        drew_svg = self.draw_svg_symbol(
                            frame,
                            hx,
                            hy,
                            self.placement_orientation,
                            svg_idle,
                            Color {
                                a: 0.65,
                                ..tok.focus
                            },
                            sym.svg_stroke_width(),
                            None,
                            target_span,
                        );
                    }
                    if !drew_svg {
                        self.draw_symbol_primitives(
                            frame,
                            hx,
                            hy,
                            self.placement_orientation,
                            sym.idle_cmds,
                            Color {
                                a: 0.65,
                                ..tok.focus
                            },
                            None,
                            1.8,
                        );
                    }
                }
            }
            let active_canonical = match self.tool {
                EditorTool::PlaceCanonicalSymbol(ref id) => Some(id.as_str()),
                _ => self.dragging_canonical_symbol,
            };
            if let Some(sym_id) = active_canonical {
                crate::pneu::palette::ensure_svg_registrados();
                let resolved_svg = if crate::svg_symbol::get_parsed_svg(sym_id).is_some() {
                    Some(sym_id)
                } else if let Some(dict) = crate::canonical::global_dictionary() {
                    dict.get_by_id(sym_id).map(|el| el.svg_base.as_str())
                } else if let Some(c) =
                    crate::dictionary::global_concept_dictionary().get_by_id(sym_id)
                {
                    c.fluidsim_class.as_deref()
                } else {
                    None
                };
                if let Some(svg_key) = resolved_svg {
                    self.draw_svg_symbol(
                        frame,
                        hx,
                        hy,
                        self.placement_orientation,
                        svg_key,
                        Color {
                            a: 0.65,
                            ..tok.focus
                        },
                        1.8,
                        None,
                        1.0,
                    );
                }
            }
            match self.tool {
                EditorTool::DrawWire(_) => {
                    let hpt = self.world_to_screen(hx as f32, hy as f32);
                    frame.stroke(
                        &Path::circle(hpt, 3.5 * self.zoom),
                        Stroke::default().with_color(tok.focus).with_width(1.5),
                    );
                    if let Some(anchor) = self.wire_anchor {
                        for (a, b) in crate::wires::orthogonal_route(anchor, (hx, hy)) {
                            let pa = self.world_to_screen(a.0 as f32, a.1 as f32);
                            let pb = self.world_to_screen(b.0 as f32, b.1 as f32);
                            frame.stroke(
                                &Path::line(pa, pb),
                                Stroke::default()
                                    .with_color(Color {
                                        a: 0.80,
                                        ..tok.focus
                                    })
                                    .with_width(2.0),
                            );
                        }
                    }
                }
                EditorTool::DrawWire3Phase {
                    horizontal,
                    with_neutral,
                } => {
                    let count = if with_neutral { 4 } else { 3 };
                    let step = crate::model::GRID_MODULE_UNITS as i32;
                    for idx in 0..count {
                        let (dx, dy) = if horizontal {
                            (0, idx * step)
                        } else {
                            (idx * step, 0)
                        };
                        let (ex, ey) = match state.wire_start {
                            Some((_, sy)) if horizontal => (hx, sy),
                            Some((sx, _)) => (sx, hy),
                            None => (hx, hy),
                        };
                        let hpt = self.world_to_screen((ex + dx) as f32, (ey + dy) as f32);
                        frame.stroke(
                            &Path::circle(hpt, 3.0 * self.zoom),
                            Stroke::default().with_color(tok.focus).with_width(1.3),
                        );
                        if let Some((sx, sy)) = state.wire_start {
                            let spt = self.world_to_screen((sx + dx) as f32, (sy + dy) as f32);
                            frame.stroke(
                                &Path::line(spt, hpt),
                                Stroke::default()
                                    .with_color(Color {
                                        a: 0.75,
                                        ..tok.focus
                                    })
                                    .with_width(1.8),
                            );
                        }
                    }
                }
                EditorTool::PlaceJunction => {
                    let hpt = self.world_to_screen(hx as f32, hy as f32);
                    frame.fill(
                        &Path::circle(hpt, 3.8 * self.zoom),
                        Color {
                            a: 0.75,
                            ..tok.focus
                        },
                    );
                }
                EditorTool::PlaceText => {
                    let hpt = self.world_to_screen(hx as f32, hy as f32);
                    let angle = (self.placement_orientation.rem_euclid(4) as f32)
                        * std::f32::consts::FRAC_PI_2;
                    frame.with_save(|frame| {
                        frame.translate(Vector::new(hpt.x, hpt.y));
                        if angle != 0.0 {
                            frame.rotate(angle);
                        }
                        frame.fill_text(Text {
                            content: self.language.tr("Texto [Clique]").to_string(),
                            position: Point::ORIGIN,
                            color: Color {
                                a: 0.78,
                                ..tok.focus
                            },
                            size: (3.2 * self.zoom).clamp(8.5, 16.0),
                            font: Font::UI,
                            ..Text::default()
                        });
                    });
                }
                EditorTool::PlaceTextField
                | EditorTool::DrawGraphicLine
                | EditorTool::DrawGraphicRect
                | EditorTool::DrawGraphicCircle
                | EditorTool::DrawGraphicArc => {
                    let hpt = self.world_to_screen(hx as f32, hy as f32);
                    let preview_stroke = Stroke::default()
                        .with_color(Color {
                            a: 0.80,
                            ..tok.focus
                        })
                        .with_width(1.6);
                    frame.stroke(&Path::circle(hpt, 2.5 * self.zoom), preview_stroke);
                    if self.tool == EditorTool::PlaceTextField && state.wire_start.is_none() {
                        let preview_sz = Size::new(36.0 * self.zoom, 12.0 * self.zoom);
                        frame.stroke(
                            &Path::rectangle(hpt, preview_sz),
                            Stroke::default()
                                .with_color(Color {
                                    a: 0.45,
                                    ..tok.focus
                                })
                                .with_width(1.1),
                        );
                        frame.fill_text(Text {
                            content: self.language.tr("Campo de texto").to_string(),
                            position: Point::new(hpt.x + 1.5 * self.zoom, hpt.y + 1.2 * self.zoom),
                            color: Color {
                                a: 0.65,
                                ..tok.focus
                            },
                            size: (3.0 * self.zoom).clamp(8.0, 14.0),
                            ..Text::default()
                        });
                    }
                    if let Some((sx, sy)) = state.wire_start {
                        let shift = self.is_shift_pressed || state.is_shift_pressed;
                        let (cx, cy) = Self::apply_graphic_shift_constraint(
                            self.tool == EditorTool::DrawGraphicLine,
                            sx,
                            sy,
                            hx,
                            hy,
                            shift,
                        );
                        let cpt = self.world_to_screen(cx as f32, cy as f32);
                        let dim_label = match self.tool {
                            EditorTool::DrawGraphicLine => {
                                let len = ((cx - sx) as f32).hypot((cy - sy) as f32);
                                format!("L={len:.0}")
                            }
                            _ => format!("{} x {}", (cx - sx).abs(), (cy - sy).abs()),
                        };
                        match self.tool {
                            EditorTool::DrawGraphicLine => {
                                let spt = self.world_to_screen(sx as f32, sy as f32);
                                frame.stroke(&Path::line(spt, cpt), preview_stroke);
                            }
                            EditorTool::PlaceTextField | EditorTool::DrawGraphicRect => {
                                let min_x = sx.min(cx) as f32;
                                let min_y = sy.min(cy) as f32;
                                let w = (cx - sx).abs().max(2) as f32;
                                let h = (cy - sy).abs().max(2) as f32;
                                let tl = self.world_to_screen(min_x, min_y);
                                let sz = Size::new(w * self.zoom, h * self.zoom);
                                frame.stroke(&Path::rectangle(tl, sz), preview_stroke);
                            }
                            EditorTool::DrawGraphicCircle => {
                                let mcx = (sx + cx) as f32 * 0.5;
                                let mcy = (sy + cy) as f32 * 0.5;
                                let rx = ((cx - sx).abs() as f32 * 0.5).max(2.0);
                                let ry = ((cy - sy).abs() as f32 * 0.5).max(2.0);
                                self.stroke_graphic_ellipse_world(
                                    frame,
                                    mcx,
                                    mcy,
                                    rx,
                                    ry,
                                    preview_stroke,
                                );
                            }
                            EditorTool::DrawGraphicArc => {
                                let mcx = (sx + cx) as f32 * 0.5;
                                let mcy = (sy + cy) as f32 * 0.5;
                                let rx = ((cx - sx).abs() as f32 * 0.5).max(2.0);
                                let ry = ((cy - sy).abs() as f32 * 0.5).max(2.0);
                                self.stroke_graphic_arc_world(
                                    frame,
                                    mcx,
                                    mcy,
                                    rx,
                                    ry,
                                    0.0,
                                    90.0,
                                    preview_stroke,
                                );
                            }
                            _ => {}
                        }
                        frame.fill_text(Text {
                            content: dim_label,
                            position: Point::new(cpt.x + 10.0, cpt.y - 16.0),
                            color: tok.focus,
                            size: 11.0,
                            font: Font::MONO,
                            ..Text::default()
                        });
                    }
                }
                _ => {}
            }
        }

        // Caixas delimitadoras de grupos selecionados
        let mut rendered_groups = std::collections::HashSet::new();
        for item_id in self.selected_ids {
            if let Some(item) = self.doc.items.iter().find(|i| i.id == *item_id) {
                if let Some(gid) = item.group_id {
                    if rendered_groups.insert(gid) {
                        let group_items: Vec<&SchematicItem> = self
                            .doc
                            .items
                            .iter()
                            .filter(|i| i.group_id == Some(gid))
                            .collect();
                        if !group_items.is_empty() {
                            let mut min_x = i32::MAX;
                            let mut min_y = i32::MAX;
                            let mut max_x = i32::MIN;
                            let mut max_y = i32::MIN;
                            for gi in group_items {
                                let (ix1, iy1, ix2, iy2) = Self::item_bounds(gi);
                                min_x = min_x.min(ix1);
                                min_y = min_y.min(iy1);
                                max_x = max_x.max(ix2);
                                max_y = max_y.max(iy2);
                            }
                            if min_x <= max_x && min_y <= max_y {
                                let p1 = self.world_to_screen(min_x as f32, min_y as f32);
                                let p2 = self.world_to_screen(max_x as f32, max_y as f32);
                                let pad = 6.0;
                                let gx = p1.x.min(p2.x) - pad;
                                let gy = p1.y.min(p2.y) - pad;
                                let gw = (p1.x - p2.x).abs() + pad * 2.0;
                                let gh = (p1.y - p2.y).abs() + pad * 2.0;

                                frame.fill_rectangle(
                                    Point::new(gx, gy),
                                    Size::new(gw, gh),
                                    Color {
                                        a: 0.04,
                                        ..tok.primary
                                    },
                                );
                                let mut group_stroke = Stroke::default()
                                    .with_color(Color {
                                        a: 0.65,
                                        ..tok.primary
                                    })
                                    .with_width(1.2);
                                group_stroke.line_dash = LineDash {
                                    segments: &[4.0, 3.0],
                                    offset: 0,
                                };
                                frame.stroke(
                                    &Path::rectangle(Point::new(gx, gy), Size::new(gw, gh)),
                                    group_stroke,
                                );

                                frame.fill_text(Text {
                                    content: self.language.format("Grupo #{}", &[&gid]),
                                    position: Point::new(gx + 4.0, (gy - 12.0).max(4.0)),
                                    color: Color {
                                        a: 0.85,
                                        ..tok.primary
                                    },
                                    size: (2.8 * self.zoom).clamp(8.0, 12.0),
                                    ..Text::default()
                                });
                            }
                        }
                    }
                }
            }
        }

        // Retângulo elástico de seleção em caixa (Marquee) ou Zoom Janela (`0x8007`)
        if let (Some(m_start), Some(m_curr)) = (state.marquee_start, state.marquee_current) {
            let x = m_start.x.min(m_curr.x);
            let y = m_start.y.min(m_curr.y);
            let w = (m_start.x - m_curr.x).abs();
            let h = (m_start.y - m_curr.y).abs();
            if w > 2.0 && h > 2.0 {
                let fill_col = if matches!(self.tool, EditorTool::ZoomWindow) {
                    Color {
                        a: 0.12,
                        ..tok.amber
                    }
                } else {
                    Color {
                        a: 0.15,
                        ..tok.primary
                    }
                };
                frame.fill_rectangle(Point::new(x, y), Size::new(w, h), fill_col);
                let mut rect_stroke = Stroke::default()
                    .with_color(if matches!(self.tool, EditorTool::ZoomWindow) {
                        tok.amber
                    } else {
                        tok.primary
                    })
                    .with_width(1.6);
                if matches!(self.tool, EditorTool::ZoomWindow) {
                    rect_stroke.line_dash = LineDash {
                        segments: &[5.0, 4.0],
                        offset: 0,
                    };
                }
                frame.stroke(
                    &Path::rectangle(Point::new(x, y), Size::new(w, h)),
                    rect_stroke,
                );
            }
        }

        // Guias de alinhamento X/Y com elementos existentes
        if self.show_alignment_guides && !self.sim_running {
            let (hx, hy) = state.hover_world;
            let dragged_id = state.dragging_item.map(|(id, _, _)| id);
            let mut guide_stroke = Stroke::default()
                .with_color(Color {
                    a: 0.72,
                    ..tok.amber
                })
                .with_width(1.1);
            guide_stroke.line_dash = LineDash {
                segments: &[4.0, 3.0],
                offset: 0,
            };
            let skip: std::collections::HashSet<i32> = dragged_id.into_iter().collect();
            for (from, to) in crate::editing::alignment_guides(&self.doc.items, (hx, hy), &skip) {
                let a = self.world_to_screen(from.0 as f32, from.1 as f32);
                let b = self.world_to_screen(to.0 as f32, to.1 as f32);
                frame.stroke(&Path::line(a, b), guide_stroke);
            }
        }

        // Cabeçalhos fixos de colunas (1..N) e linhas (A..Z) quando a folha é rolada para fora da tela
        if self.keep_headers_visible {
            let p0 = self.world_to_screen(0.0, 0.0);
            let cells = crate::xref::CellGrid::of(self.doc);
            let bar_bg = Color { a: 0.88, ..tok.s1 };

            if p0.y < 0.0 {
                frame.fill_rectangle(Point::new(0.0, 0.0), Size::new(bounds.width, 18.0), bar_bg);
                frame.stroke(
                    &Path::line(Point::new(0.0, 18.0), Point::new(bounds.width, 18.0)),
                    Stroke::default().with_color(tok.border).with_width(1.0),
                );
                for col in 0..cells.cols {
                    let cx = self.world_to_screen(cells.col_center(col), 0.0).x;
                    if cx >= 18.0 && cx <= bounds.width - 8.0 {
                        frame.fill_text(Text {
                            content: crate::xref::CellGrid::col_label(col),
                            position: Point::new(cx, 3.0),
                            color: tok.text,
                            size: 11.0,
                            ..Text::default()
                        });
                    }
                }
            }

            if p0.x < 0.0 {
                frame.fill_rectangle(Point::new(0.0, 0.0), Size::new(20.0, bounds.height), bar_bg);
                frame.stroke(
                    &Path::line(Point::new(20.0, 0.0), Point::new(20.0, bounds.height)),
                    Stroke::default().with_color(tok.border).with_width(1.0),
                );
                for row in 0..cells.rows {
                    let ry = self.world_to_screen(0.0, cells.row_center(row)).y;
                    if ry >= 18.0 && ry <= bounds.height - 8.0 {
                        frame.fill_text(Text {
                            content: crate::xref::CellGrid::row_label(row),
                            position: Point::new(5.0, ry),
                            color: tok.text,
                            size: 11.0,
                            ..Text::default()
                        });
                    }
                }
            }
        }

        // Mira em todo o fólio (Full-viewport cursor crosshair)
        if self.show_full_crosshair && !self.sim_running && !self.is_blocked {
            if let Some(cp) = cursor {
                let mut cross_stroke = Stroke::default()
                    .with_color(Color {
                        a: 0.45,
                        ..tok.focus
                    })
                    .with_width(0.9);
                cross_stroke.line_dash = LineDash {
                    segments: &[6.0, 4.0],
                    offset: 0,
                };
                frame.stroke(
                    &Path::line(Point::new(0.0, cp.y), Point::new(bounds.width, cp.y)),
                    cross_stroke,
                );
                frame.stroke(
                    &Path::line(Point::new(cp.x, 0.0), Point::new(cp.x, bounds.height)),
                    cross_stroke,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::Shape;

    #[test]
    fn a_vista_esconde_textos_bornes_e_carimbo() {
        let doc = crate::io::build_dol_starter_preset();
        assert!(matches!(
            hide_for_view(&doc, true, true, true),
            std::borrow::Cow::Borrowed(_)
        ));
        let s = &hide_for_view(&doc, true, false, true).settings;
        assert!(s.show_tags_flag() && !s.show_pin_numbers_flag());
        let s = &hide_for_view(&doc, false, true, true).settings;
        assert!(!s.show_tags_flag() && !s.show_values_flag() && !s.show_pin_numbers_flag());
        let s = &hide_for_view(&doc, true, true, false).settings;
        assert_eq!(s.cajetin_style(), CajetinStyle::None);
        assert!(s.show_tags_flag());
    }

    #[test]
    fn a_partida_direta_da_formas_e_textos() {
        let doc = crate::io::build_dol_starter_preset();
        let selected = std::collections::HashSet::new();
        let colors = crate::wires::WireColors::default();
        let view = SheetView {
            zoom: 4.0,
            pan: Vector::new(20.0, 20.0),
            ..SheetView::new(&doc, &selected, &colors)
        };
        let mut frame = Frame::new(Size::new(1400.0, 900.0));
        view.draw(&mut frame, &Overlay::default());
        let count = |f: fn(&Shape) -> bool| frame.shapes.iter().filter(|s| f(s)).count();
        assert!(count(|s| matches!(s, Shape::Stroke(..))) > 100);
        assert!(count(|s| matches!(s, Shape::Text(t) if t.content == "-KM1")) >= 1);
        assert_eq!(
            count(|s| matches!(s, Shape::Save)),
            count(|s| matches!(s, Shape::Restore))
        );
    }
}
