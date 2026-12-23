use iced::mouse;
use iced::widget::canvas::{self, Canvas, Event, Frame, Geometry, Path, Stroke, Text};
use iced::{Color, Element, Length, Point, Rectangle, Renderer, Theme, Vector};

use crate::model::{SchematicDocument, SchematicItem};
use crate::theme::Tokens;
use rustsimu_core::scene;
use rustsimu_core::sheet_view::{Overlay, SheetTokens, SheetView};

/// Ferramenta ativa no editor esquemático.
pub use rustsimu_core::sheet_view::EditorTool;

/// Mensagens emitidas pelo Canvas interativo para a aplicação principal.
#[derive(Debug, Clone)]
pub enum CanvasMessage {
    SelectItem(Option<i32>),
    ToggleItemSelection(i32),
    /// Clique com a ferramenta Fio (o traçado e os cantos fazem-se na aplicação).
    WireClick {
        tipo: i32,
        x: i32,
        y: i32,
    },
    SelectItems {
        ids: Vec<i32>,
        additive: bool,
    },
    MoveItem {
        id: i32,
        x1: i32,
        y1: i32,
    },
    EndMoveItem {
        id: i32,
    },
    PlaceComponent {
        tipo: i32,
        x: i32,
        y: i32,
    },
    PlaceCanonicalComponent {
        symbol_id: String,
        x: i32,
        y: i32,
    },
    AddWire {
        tipo: i32,
        x1: i32,
        y1: i32,
        x2: i32,
        y2: i32,
    },
    AddWire3Phase {
        horizontal: bool,
        with_neutral: bool,
        x1: i32,
        y1: i32,
        x2: i32,
        y2: i32,
    },
    AddJunction {
        x: i32,
        y: i32,
    },
    AddGraphicItem {
        tipo: i32,
        subvariant: i32,
        x1: i32,
        y1: i32,
        x2: i32,
        y2: i32,
    },
    DeleteItem(i32),
    SimPressComponent(i32),
    SimReleaseComponent(i32),
    RotatePlacement,
    PanBy(f32, f32),
    ZoomAt {
        factor: f32,
        cursor: Point,
    },
    CursorMoved(i32, i32),
    CancelAction,
    EditTextItem(i32),
    /// Duplo clique numa peça: editar TAG e valor.
    EditItemTag(i32),
    /// Botão direito: menu de contexto na posição da janela (peça debaixo do cursor, se houver).
    ContextMenu {
        id: Option<i32>,
        at: Point,
    },
    /// `Ctrl` + arrastar uma peça: duplica a seleção no sítio e arrasta as cópias.
    DuplicateForDrag(i32),
    ResizeGraphicHandle {
        id: i32,
        handle: u8,
        x: i32,
        y: i32,
    },
    EndResizeGraphicHandle,
    ZoomToRect {
        min_x: f32,
        min_y: f32,
        max_x: f32,
        max_y: f32,
        viewport_w: f32,
        viewport_h: f32,
    },
    FillGraphicAt {
        id: i32,
    },
}

/// Estado local de interação do mouse no Canvas (arraste de objetos, desenho de cabo, pan, botão pulsador segurado).
#[derive(Debug, Default)]
pub struct CanvasInteraction {
    pub dragging_item: Option<(i32, i32, i32)>, // (id, offset_x, offset_y)
    pub dragging_graphic_handle: Option<(i32, u8)>, // (id, handle: 0=P1, 1=P2)
    pub wire_start: Option<(i32, i32)>,
    pub panning_from: Option<Point>,
    pub hover_world: (i32, i32),
    pub sim_pressed_id: Option<i32>,
    pub marquee_start: Option<Point>,
    pub marquee_current: Option<Point>,
    pub is_shift_pressed: bool,
    pub is_ctrl_pressed: bool,
    pub is_alt_pressed: bool,
    pub last_click: Option<(std::time::Instant, i32)>,
    /// `Espaço` premido: arrastar com o botão esquerdo desloca a folha.
    pub space_down: bool,
    /// `Ctrl` + clique numa peça, à espera de ver se é clique (junta à seleção) ou arraste (cópia).
    pub ctrl_press: Option<(i32, Point, i32, i32)>,
}

pub struct SchematicCanvas<'a> {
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
    pub show_texts: bool,
    pub show_terminals: bool,
    pub show_cajetin: bool,
    pub show_full_crosshair: bool,
    pub show_text_grid: bool,
    pub show_alignment_guides: bool,
    pub keep_headers_visible: bool,
    pub show_cell_bounds: bool,
    pub is_dark: bool,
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

impl<'a> SchematicCanvas<'a> {
    pub fn tokens(&self) -> Tokens {
        if self.is_dark {
            Tokens::dark()
        } else {
            Tokens::light()
        }
    }

    pub fn view(self) -> Element<'a, CanvasMessage> {
        Canvas::new(self)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }

    /// A vista da folha no núcleo, que faz o desenho e as contas da grelha.
    pub fn sheet(&self) -> SheetView<'a> {
        SheetView {
            language: self.language,
            doc: self.doc,
            tool: self.tool.clone(),
            selected_id: self.selected_id,
            selected_ids: self.selected_ids,
            is_shift_pressed: self.is_shift_pressed,
            is_ctrl_pressed: self.is_ctrl_pressed,
            is_alt_pressed: self.is_alt_pressed,
            sim_running: self.sim_running,
            show_grid: self.show_grid,
            snap_to_grid: self.snap_to_grid,
            grid_density: self.grid_density,
            show_texts: self.show_texts,
            show_terminals: self.show_terminals,
            // "Números dos bornes" esconde os círculos e os números.
            show_pin_numbers: self.show_terminals,
            show_cajetin: self.show_cajetin,
            show_full_crosshair: self.show_full_crosshair,
            show_text_grid: self.show_text_grid,
            show_alignment_guides: self.show_alignment_guides,
            keep_headers_visible: self.keep_headers_visible,
            show_cell_bounds: self.show_cell_bounds,
            is_dark: self.is_dark,
            tokens: sheet_tokens(&self.tokens()),
            auto_connect: self.auto_connect,
            auto_disconnect: self.auto_disconnect,
            zoom: self.zoom,
            pan: scene::Vector::new(self.pan.x, self.pan.y),
            placement_orientation: self.placement_orientation,
            dragging_symbol: self.dragging_symbol,
            dragging_canonical_symbol: self.dragging_canonical_symbol,
            is_blocked: self.is_blocked,
            wire_colors: self.wire_colors,
            plain_wires: self.plain_wires,
            wire_anchor: self.wire_anchor,
        }
    }

    fn screen_to_world(&self, pt: Point) -> (f32, f32) {
        self.sheet().screen_to_world(scene::Point::new(pt.x, pt.y))
    }

    fn snap_world(&self, wx: f32, wy: f32) -> (i32, i32) {
        self.sheet().snap_world(wx, wy)
    }

    fn snap_cursor(&self, wx: f32, wy: f32) -> (i32, i32) {
        self.sheet().snap_cursor(wx, wy)
    }

    fn apply_graphic_shift_constraint(
        is_line: bool,
        sx: i32,
        sy: i32,
        tx: i32,
        ty: i32,
        shift: bool,
    ) -> (i32, i32) {
        SheetView::apply_graphic_shift_constraint(is_line, sx, sy, tx, ty, shift)
    }

    pub fn item_bounds(item: &SchematicItem) -> (i32, i32, i32, i32) {
        crate::transform::item_bounds(item)
    }

    /// Lista todos os itens sob `(wx, wy)`, de cima para baixo.
    pub fn hit_test_all(&self, wx: i32, wy: i32) -> Vec<i32> {
        crate::editing::hit_test_all(&self.doc.items, wx, wy)
    }

    /// Seleciona o próximo objeto sob `(wx, wy)` abaixo do item selecionado (Alt + clique).
    pub fn hit_test_cycle(&self, wx: i32, wy: i32) -> Option<i32> {
        self.sheet().hit_test_cycle(wx, wy)
    }

    /// Encontra o elemento, cabo ou objeto vetorial mais acima sob `(wx, wy)`.
    pub fn hit_test(&self, wx: i32, wy: i32) -> Option<i32> {
        crate::editing::hit_test(&self.doc.items, wx, wy)
    }

    pub fn wire_color(&self, item: &SchematicItem) -> (Color, f32) {
        let p = self.wire_paint(item);
        (p.color, p.width)
    }

    pub fn wire_paint(&self, item: &SchematicItem) -> WirePaint {
        let p = self.sheet().wire_paint(item);
        WirePaint {
            color: iced_color(p.color),
            width: p.width,
            halo: p.halo.map(iced_color),
            stripe: p.stripe.map(iced_color),
            glow: p.glow,
        }
    }
}

/// As cores do tema que a folha usa, na forma do núcleo.
pub fn sheet_tokens(t: &Tokens) -> SheetTokens {
    let c = scene_color;
    SheetTokens {
        bg_canvas: c(t.bg_canvas),
        workspace: c(t.workspace),
        grid: c(t.grid),
        s1: c(t.s1),
        s2: c(t.s2),
        border: c(t.border),
        text: c(t.text),
        text2: c(t.text2),
        primary: c(t.primary),
        danger: c(t.danger),
        amber: c(t.amber),
        focus: c(t.focus),
        w_cmd: c(t.w_cmd),
        ink: c(t.ink),
        sheet: c(t.sheet),
        sheet_line: c(t.sheet_line),
        success: c(t.success),
        lamps: [1, 2, 3, 4, 0, 5].map(|code| c(t.lamp_color(code))),
    }
}

fn scene_color(c: Color) -> scene::Color {
    scene::Color::from_rgba(c.r, c.g, c.b, c.a)
}

fn iced_color(c: scene::Color) -> Color {
    Color::from_rgba(c.r, c.g, c.b, c.a)
}

fn iced_point(p: scene::Point) -> Point {
    Point::new(p.x, p.y)
}

fn iced_path(path: &scene::Path) -> Path {
    use scene::PathStep;
    Path::new(|b| {
        for step in &path.steps {
            match *step {
                PathStep::MoveTo(p) => b.move_to(iced_point(p)),
                PathStep::LineTo(p) => b.line_to(iced_point(p)),
                PathStep::Arc {
                    center,
                    radius,
                    start,
                    end,
                } => b.arc(canvas::path::Arc {
                    center: iced_point(center),
                    radius,
                    start_angle: iced::Radians(start),
                    end_angle: iced::Radians(end),
                }),
                PathStep::Close => b.close(),
            }
        }
    })
}

fn iced_font(font: scene::Font) -> iced::Font {
    let base = match font.family {
        scene::Family::Default => iced::Font::default(),
        scene::Family::Ui => crate::theme::UI,
        scene::Family::Mono => crate::theme::MONO,
    };
    iced::Font {
        weight: match font.weight {
            scene::Weight::Normal => iced::font::Weight::Normal,
            scene::Weight::Bold => iced::font::Weight::Bold,
        },
        ..base
    }
}

/// Reproduz no `Frame` do Iced as formas desenhadas pelo núcleo.
pub fn replay(frame: &mut Frame, shapes: &[scene::Shape]) {
    use canvas::{LineCap, LineDash, LineJoin};
    use scene::Shape;
    let mut i = 0;
    while i < shapes.len() {
        match &shapes[i] {
            Shape::Fill(path, color) => frame.fill(&iced_path(path), iced_color(*color)),
            Shape::Stroke(path, s) => frame.stroke(
                &iced_path(path),
                Stroke {
                    line_cap: match s.line_cap {
                        scene::LineCap::Butt => LineCap::Butt,
                        scene::LineCap::Square => LineCap::Square,
                        scene::LineCap::Round => LineCap::Round,
                    },
                    line_join: match s.line_join {
                        scene::LineJoin::Miter => LineJoin::Miter,
                        scene::LineJoin::Round => LineJoin::Round,
                        scene::LineJoin::Bevel => LineJoin::Bevel,
                    },
                    line_dash: LineDash {
                        segments: &s.dash,
                        offset: s.dash_offset,
                    },
                    ..Stroke::default()
                        .with_color(iced_color(s.color))
                        .with_width(s.width)
                },
            ),
            Shape::Text(t) => frame.fill_text(Text {
                content: t.content.clone(),
                position: iced_point(t.position),
                color: iced_color(t.color),
                size: t.size.into(),
                font: iced_font(t.font),
                horizontal_alignment: match t.horizontal_alignment {
                    scene::Horizontal::Left => iced::alignment::Horizontal::Left,
                    scene::Horizontal::Center => iced::alignment::Horizontal::Center,
                    scene::Horizontal::Right => iced::alignment::Horizontal::Right,
                },
                vertical_alignment: match t.vertical_alignment {
                    scene::Vertical::Top => iced::alignment::Vertical::Top,
                    scene::Vertical::Center => iced::alignment::Vertical::Center,
                    scene::Vertical::Bottom => iced::alignment::Vertical::Bottom,
                },
                ..Text::default()
            }),
            Shape::Save => {
                // O Iced guarda com um fecho: reproduz até ao `Restore` correspondente.
                let end = matching_restore(shapes, i);
                frame.with_save(|f| replay(f, &shapes[i + 1..end]));
                i = end;
            }
            Shape::Restore => {}
            Shape::Translate(v) => frame.translate(Vector::new(v.x, v.y)),
            Shape::Rotate(r) => frame.rotate(*r),
        }
        i += 1;
    }
}

fn matching_restore(shapes: &[scene::Shape], save: usize) -> usize {
    let mut depth = 0;
    for (j, s) in shapes.iter().enumerate().skip(save) {
        match s {
            scene::Shape::Save => depth += 1,
            scene::Shape::Restore => {
                depth -= 1;
                if depth == 0 {
                    return j;
                }
            }
            _ => {}
        }
    }
    shapes.len()
}

impl<'a> canvas::Program<CanvasMessage> for SchematicCanvas<'a> {
    type State = CanvasInteraction;

    fn update(
        &self,
        state: &mut Self::State,
        event: Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> (canvas::event::Status, Option<CanvasMessage>) {
        if self.is_blocked {
            return (canvas::event::Status::Ignored, None);
        }

        // Garante que soltar o botão do mouse sempre libera botões pulsadores ou arrastes,
        // mesmo que o cursor tenha saído levemente dos limites do Canvas.
        match event {
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                let ended_drag = state.dragging_item.take();
                let ended_handle = state.dragging_graphic_handle.take();
                if matches!(self.tool, EditorTool::Pan) || state.space_down {
                    state.panning_from = None;
                }
                if let Some((id, ..)) = state.ctrl_press.take() {
                    return (
                        canvas::event::Status::Captured,
                        Some(CanvasMessage::ToggleItemSelection(id)),
                    );
                }
                if ended_handle.is_some() {
                    return (
                        canvas::event::Status::Captured,
                        Some(CanvasMessage::EndResizeGraphicHandle),
                    );
                }
                if let Some(pressed_id) = state.sim_pressed_id.take() {
                    return (
                        canvas::event::Status::Captured,
                        Some(CanvasMessage::SimReleaseComponent(pressed_id)),
                    );
                }
                if let Some(start_pos) = state.marquee_start.take() {
                    let curr_pos = state.marquee_current.take().unwrap_or(start_pos);
                    let dist = (start_pos.x - curr_pos.x).hypot(start_pos.y - curr_pos.y);
                    if matches!(self.tool, EditorTool::ZoomWindow) {
                        if dist >= 6.0 {
                            let (wx1, wy1) = self.screen_to_world(start_pos);
                            let (wx2, wy2) = self.screen_to_world(curr_pos);
                            return (
                                canvas::event::Status::Captured,
                                Some(CanvasMessage::ZoomToRect {
                                    min_x: wx1.min(wx2),
                                    min_y: wy1.min(wy2),
                                    max_x: wx1.max(wx2),
                                    max_y: wy1.max(wy2),
                                    viewport_w: bounds.width,
                                    viewport_h: bounds.height,
                                }),
                            );
                        }
                        return (canvas::event::Status::Captured, None);
                    }
                    let is_additive = self.is_shift_pressed
                        || self.is_ctrl_pressed
                        || state.is_shift_pressed
                        || state.is_ctrl_pressed;
                    if dist < 4.0 {
                        if !is_additive {
                            return (
                                canvas::event::Status::Captured,
                                Some(CanvasMessage::SelectItem(None)),
                            );
                        }
                    } else {
                        let (wx1, wy1) = self.screen_to_world(start_pos);
                        let (wx2, wy2) = self.screen_to_world(curr_pos);
                        let min_wx = wx1.min(wx2).round() as i32;
                        let max_wx = wx1.max(wx2).round() as i32;
                        let min_wy = wy1.min(wy2).round() as i32;
                        let max_wy = wy1.max(wy2).round() as i32;

                        let mut hit_ids = Vec::new();
                        for item in &self.doc.items {
                            let (ix1, iy1, ix2, iy2) = Self::item_bounds(item);
                            if ix1 <= max_wx && ix2 >= min_wx && iy1 <= max_wy && iy2 >= min_wy {
                                hit_ids.push(item.id);
                            }
                        }
                        return (
                            canvas::event::Status::Captured,
                            Some(CanvasMessage::SelectItems {
                                ids: hit_ids,
                                additive: is_additive,
                            }),
                        );
                    }
                }
                if let Some(drag_tipo) = self.dragging_symbol {
                    if let Some(cursor_pos) = cursor.position_in(bounds) {
                        let (wx_f, wy_f) = self.screen_to_world(cursor_pos);
                        let (snapped_x, snapped_y) = self.snap_world(wx_f, wy_f);
                        return (
                            canvas::event::Status::Captured,
                            Some(CanvasMessage::PlaceComponent {
                                tipo: drag_tipo,
                                x: snapped_x,
                                y: snapped_y,
                            }),
                        );
                    }
                }
                if let Some(drag_sym_id) = self.dragging_canonical_symbol {
                    if let Some(cursor_pos) = cursor.position_in(bounds) {
                        let (wx_f, wy_f) = self.screen_to_world(cursor_pos);
                        let (snapped_x, snapped_y) = self.snap_world(wx_f, wy_f);
                        return (
                            canvas::event::Status::Captured,
                            Some(CanvasMessage::PlaceCanonicalComponent {
                                symbol_id: drag_sym_id.to_string(),
                                x: snapped_x,
                                y: snapped_y,
                            }),
                        );
                    }
                }
                if let Some((drag_id, _, _)) = ended_drag {
                    return (
                        canvas::event::Status::Captured,
                        Some(CanvasMessage::EndMoveItem { id: drag_id }),
                    );
                }
                return (canvas::event::Status::Captured, None);
            }
            Event::Mouse(mouse::Event::ButtonReleased(
                mouse::Button::Middle | mouse::Button::Right,
            )) => {
                state.panning_from = None;
                return (canvas::event::Status::Captured, None);
            }
            _ => {}
        }

        let Some(cursor_pos) = cursor.position_in(bounds) else {
            return (canvas::event::Status::Ignored, None);
        };

        let (wx_f, wy_f) = self.screen_to_world(cursor_pos);
        let (snapped_x, snapped_y) = self.snap_cursor(wx_f, wy_f);

        match event {
            Event::Keyboard(iced::keyboard::Event::ModifiersChanged(m)) => {
                state.is_shift_pressed = m.shift();
                state.is_ctrl_pressed = m.control() || m.command();
                state.is_alt_pressed = m.alt();
                (canvas::event::Status::Ignored, None)
            }
            Event::Keyboard(iced::keyboard::Event::KeyPressed { modifiers, key, .. }) => {
                if key == iced::keyboard::Key::Named(iced::keyboard::key::Named::Space) {
                    state.space_down = true;
                }
                state.is_shift_pressed = modifiers.shift();
                state.is_ctrl_pressed = modifiers.control() || modifiers.command();
                state.is_alt_pressed = modifiers.alt();
                (canvas::event::Status::Ignored, None)
            }
            Event::Keyboard(iced::keyboard::Event::KeyReleased { modifiers, key, .. }) => {
                if key == iced::keyboard::Key::Named(iced::keyboard::key::Named::Space) {
                    state.space_down = false;
                    state.panning_from = None;
                }
                state.is_shift_pressed = modifiers.shift();
                state.is_ctrl_pressed = modifiers.control() || modifiers.command();
                state.is_alt_pressed = modifiers.alt();
                (canvas::event::Status::Ignored, None)
            }

            Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                state.hover_world = (snapped_x, snapped_y);

                if state.marquee_start.is_some() {
                    state.marquee_current = Some(cursor_pos);
                    return (canvas::event::Status::Captured, None);
                }

                if let Some((id, start, off_x, off_y)) = state.ctrl_press {
                    if (cursor_pos.x - start.x).hypot(cursor_pos.y - start.y) >= 4.0 {
                        state.ctrl_press = None;
                        state.dragging_item = Some((id, off_x, off_y));
                        return (
                            canvas::event::Status::Captured,
                            Some(CanvasMessage::DuplicateForDrag(id)),
                        );
                    }
                    return (canvas::event::Status::Captured, None);
                }

                if let Some(prev_pt) = state.panning_from {
                    let dx = cursor_pos.x - prev_pt.x;
                    let dy = cursor_pos.y - prev_pt.y;
                    state.panning_from = Some(cursor_pos);
                    return (
                        canvas::event::Status::Captured,
                        Some(CanvasMessage::PanBy(dx, dy)),
                    );
                }

                if !self.sim_running {
                    if let Some((handle_id, handle_idx)) = state.dragging_graphic_handle {
                        let shift = self.is_shift_pressed || state.is_shift_pressed;
                        let (cx, cy) =
                            if let Some(it) = self.doc.items.iter().find(|i| i.id == handle_id) {
                                let (ax, ay) = if handle_idx == 0 {
                                    (it.x2, it.y2)
                                } else {
                                    (it.x1, it.y1)
                                };
                                if it.is_wire() {
                                    // Esticar ou encolher: a ponta anda só ao longo do fio.
                                    let p = if it.y1 == it.y2 {
                                        (snapped_x, ay)
                                    } else {
                                        (ax, snapped_y)
                                    };
                                    if p == (ax, ay) {
                                        return (canvas::event::Status::Captured, None);
                                    }
                                    p
                                } else {
                                    Self::apply_graphic_shift_constraint(
                                        it.tipo == 1,
                                        ax,
                                        ay,
                                        snapped_x,
                                        snapped_y,
                                        shift,
                                    )
                                }
                            } else {
                                (snapped_x, snapped_y)
                            };
                        return (
                            canvas::event::Status::Captured,
                            Some(CanvasMessage::ResizeGraphicHandle {
                                id: handle_id,
                                handle: handle_idx,
                                x: cx,
                                y: cy,
                            }),
                        );
                    }
                    if let Some((drag_id, off_x, off_y)) = state.dragging_item {
                        // Alt ao arrastar larga o encaixe na grelha.
                        let free = self.is_alt_pressed || state.is_alt_pressed;
                        let (cx, cy) = if free {
                            (wx_f.round() as i32, wy_f.round() as i32)
                        } else {
                            (snapped_x, snapped_y)
                        };
                        let (mut x1, mut y1) = (cx - off_x, cy - off_y);
                        // Um fio sozinho só se desloca na perpendicular: os vizinhos acompanham.
                        let lone = self.selected_ids.len() <= 1;
                        if let Some(w) = self
                            .doc
                            .items
                            .iter()
                            .find(|i| i.id == drag_id && i.is_wire() && lone)
                        {
                            if w.y1 == w.y2 {
                                x1 = w.x1;
                            } else if w.x1 == w.x2 {
                                y1 = w.y1;
                            }
                        }
                        // Realinha peças fora da grade, mas não por um simples clique sem deslocamento.
                        let unmoved = self
                            .doc
                            .items
                            .iter()
                            .any(|i| i.id == drag_id && (i.x1, i.y1) == (x1, y1));
                        if !unmoved && !free {
                            (x1, y1) = self.snap_world(x1 as f32, y1 as f32);
                        }
                        return (
                            canvas::event::Status::Captured,
                            Some(CanvasMessage::MoveItem {
                                id: drag_id,
                                x1,
                                y1,
                            }),
                        );
                    }
                }

                (
                    canvas::event::Status::Captured,
                    Some(CanvasMessage::CursorMoved(snapped_x, snapped_y)),
                )
            }

            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Middle)) => {
                state.panning_from = Some(cursor_pos);
                (canvas::event::Status::Captured, None)
            }

            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Middle)) => {
                state.panning_from = None;
                (canvas::event::Status::Captured, None)
            }

            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right)) => {
                state.marquee_start = None;
                state.marquee_current = None;
                if state.wire_start.is_some() || self.wire_anchor.is_some() {
                    state.wire_start = None;
                    return (
                        canvas::event::Status::Captured,
                        Some(CanvasMessage::CancelAction),
                    );
                }
                if (!matches!(self.tool, EditorTool::Select | EditorTool::Pan))
                    || self.dragging_symbol.is_some()
                {
                    return (
                        canvas::event::Status::Captured,
                        Some(CanvasMessage::CancelAction),
                    );
                }
                if self.sim_running {
                    return (canvas::event::Status::Captured, None);
                }
                let id = self.hit_test(wx_f.round() as i32, wy_f.round() as i32);
                (
                    canvas::event::Status::Captured,
                    Some(CanvasMessage::ContextMenu {
                        id,
                        at: cursor.position().unwrap_or(cursor_pos),
                    }),
                )
            }

            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Right)) => {
                (canvas::event::Status::Captured, None)
            }

            Event::Mouse(mouse::Event::WheelScrolled { delta }) => {
                let shift = self.is_shift_pressed || state.is_shift_pressed;
                if shift {
                    let (x, y) = match delta {
                        mouse::ScrollDelta::Lines { x, y } => (x * 40.0, y * 40.0),
                        mouse::ScrollDelta::Pixels { x, y } => (x, y),
                    };
                    let dx = if x.abs() > y.abs() { x } else { y };
                    return (
                        canvas::event::Status::Captured,
                        Some(CanvasMessage::PanBy(dx, 0.0)),
                    );
                }
                let y = match delta {
                    mouse::ScrollDelta::Lines { y, .. } => y,
                    mouse::ScrollDelta::Pixels { y, .. } => y / 40.0,
                };
                if y.abs() > 0.01 {
                    let factor = if y > 0.0 { 1.12 } else { 1.0 / 1.12 };
                    return (
                        canvas::event::Status::Captured,
                        Some(CanvasMessage::ZoomAt {
                            factor,
                            cursor: cursor_pos,
                        }),
                    );
                }
                (canvas::event::Status::Ignored, None)
            }

            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                if state.space_down {
                    state.panning_from = Some(cursor_pos);
                    return (canvas::event::Status::Captured, None);
                }
                let hit = self.hit_test(wx_f.round() as i32, wy_f.round() as i32);

                if self.sim_running {
                    if let Some(id) = hit {
                        state.sim_pressed_id = Some(id);
                        return (
                            canvas::event::Status::Captured,
                            Some(CanvasMessage::SimPressComponent(id)),
                        );
                    }
                    return (canvas::event::Status::Captured, None);
                }

                match self.tool {
                    EditorTool::Pan => {
                        state.panning_from = Some(cursor_pos);
                        (canvas::event::Status::Captured, None)
                    }
                    EditorTool::Select => {
                        let is_additive = self.is_shift_pressed
                            || self.is_ctrl_pressed
                            || state.is_shift_pressed
                            || state.is_ctrl_pressed;
                        let is_alt = self.is_alt_pressed || state.is_alt_pressed;

                        // Verifica primeiro se clicou em alguma alça P1/P2 de um objeto gráfico selecionado
                        if !is_additive && !is_alt {
                            let handle_tol = (5.0 / self.zoom.max(0.4)).max(2.5);
                            for sel_id in self.selected_ids {
                                if let Some(item) = self.doc.items.iter().find(|i| {
                                    i.id == *sel_id && (i.is_graphic_object() || i.is_wire())
                                }) {
                                    let d1 = (wx_f - item.x1 as f32).hypot(wy_f - item.y1 as f32);
                                    if d1 <= handle_tol {
                                        state.dragging_graphic_handle = Some((item.id, 0));
                                        return (canvas::event::Status::Captured, None);
                                    }
                                    let d2 = (wx_f - item.x2 as f32).hypot(wy_f - item.y2 as f32);
                                    if d2 <= handle_tol {
                                        state.dragging_graphic_handle = Some((item.id, 1));
                                        return (canvas::event::Status::Captured, None);
                                    }
                                }
                            }
                        }

                        let select_hit = if is_alt {
                            self.hit_test_cycle(wx_f.round() as i32, wy_f.round() as i32)
                        } else {
                            hit
                        };

                        if let Some(id) = select_hit {
                            let ctrl = self.is_ctrl_pressed || state.is_ctrl_pressed;
                            if ctrl && !is_alt {
                                // Clique junta ou tira da seleção; arrastar faz uma cópia.
                                state.last_click = None;
                                let (ox, oy) = self
                                    .doc
                                    .items
                                    .iter()
                                    .find(|i| i.id == id)
                                    .map(|i| (snapped_x - i.x1, snapped_y - i.y1))
                                    .unwrap_or((0, 0));
                                state.ctrl_press = Some((id, cursor_pos, ox, oy));
                                return (canvas::event::Status::Captured, None);
                            }
                            if is_additive {
                                state.last_click = None;
                                return (
                                    canvas::event::Status::Captured,
                                    Some(CanvasMessage::ToggleItemSelection(id)),
                                );
                            }
                            let now = std::time::Instant::now();
                            let is_double_click = !is_alt
                                && state.last_click.is_some_and(|(prev_t, prev_id)| {
                                    prev_id == id
                                        && now.duration_since(prev_t)
                                            <= std::time::Duration::from_millis(400)
                                });
                            if is_double_click {
                                state.last_click = None;
                                state.dragging_item = None;
                                let is_text =
                                    self.doc.items.iter().any(|i| i.id == id && i.tipo == 8);
                                return (
                                    canvas::event::Status::Captured,
                                    Some(if is_text {
                                        CanvasMessage::EditTextItem(id)
                                    } else {
                                        CanvasMessage::EditItemTag(id)
                                    }),
                                );
                            }
                            state.last_click = Some((now, id));
                            if self.selected_ids.contains(&id) {
                                if let Some(item) = self.doc.items.iter().find(|i| i.id == id) {
                                    state.dragging_item =
                                        Some((id, snapped_x - item.x1, snapped_y - item.y1));
                                }
                                (canvas::event::Status::Captured, None)
                            } else {
                                if let Some(item) = self.doc.items.iter().find(|i| i.id == id) {
                                    state.dragging_item =
                                        Some((id, snapped_x - item.x1, snapped_y - item.y1));
                                }
                                (
                                    canvas::event::Status::Captured,
                                    Some(CanvasMessage::SelectItem(Some(id))),
                                )
                            }
                        } else {
                            state.last_click = None;
                            state.marquee_start = Some(cursor_pos);
                            state.marquee_current = Some(cursor_pos);
                            (canvas::event::Status::Captured, None)
                        }
                    }
                    EditorTool::PlaceSymbol(tipo) => (
                        canvas::event::Status::Captured,
                        Some(CanvasMessage::PlaceComponent {
                            tipo,
                            x: snapped_x,
                            y: snapped_y,
                        }),
                    ),
                    EditorTool::PlaceCanonicalSymbol(ref symbol_id) => (
                        canvas::event::Status::Captured,
                        Some(CanvasMessage::PlaceCanonicalComponent {
                            symbol_id: symbol_id.clone(),
                            x: snapped_x,
                            y: snapped_y,
                        }),
                    ),
                    EditorTool::PlaceJunction => (
                        canvas::event::Status::Captured,
                        Some(CanvasMessage::AddJunction {
                            x: snapped_x,
                            y: snapped_y,
                        }),
                    ),
                    EditorTool::DrawWire(wire_tipo) => (
                        canvas::event::Status::Captured,
                        Some(CanvasMessage::WireClick {
                            tipo: wire_tipo,
                            x: snapped_x,
                            y: snapped_y,
                        }),
                    ),
                    EditorTool::DrawWire3Phase {
                        horizontal,
                        with_neutral,
                    } => {
                        if let Some((sx, sy)) = state.wire_start {
                            // O feixe corre a direito, na direção em que os condutores estão lado a lado.
                            let (ex, ey) = if horizontal {
                                (snapped_x, sy)
                            } else {
                                (sx, snapped_y)
                            };
                            if (sx, sy) != (ex, ey) {
                                state.wire_start = Some((ex, ey));
                                return (
                                    canvas::event::Status::Captured,
                                    Some(CanvasMessage::AddWire3Phase {
                                        horizontal,
                                        with_neutral,
                                        x1: sx,
                                        y1: sy,
                                        x2: ex,
                                        y2: ey,
                                    }),
                                );
                            }
                        } else {
                            state.wire_start = Some((snapped_x, snapped_y));
                        }
                        (canvas::event::Status::Captured, None)
                    }
                    EditorTool::PlaceText => (
                        canvas::event::Status::Captured,
                        Some(CanvasMessage::AddGraphicItem {
                            tipo: 8,
                            subvariant: 0,
                            x1: snapped_x,
                            y1: snapped_y,
                            x2: snapped_x + 30,
                            y2: snapped_y + 8,
                        }),
                    ),
                    EditorTool::PlaceTextField
                    | EditorTool::DrawGraphicLine
                    | EditorTool::DrawGraphicRect
                    | EditorTool::DrawGraphicCircle
                    | EditorTool::DrawGraphicArc => {
                        let (tipo, subvariant) = match self.tool {
                            EditorTool::PlaceTextField => (8, 1),
                            EditorTool::DrawGraphicLine => (1, 0),
                            EditorTool::DrawGraphicRect => (2, 0),
                            EditorTool::DrawGraphicCircle => (3, 0),
                            EditorTool::DrawGraphicArc => (10, 0),
                            _ => (1, 0),
                        };
                        if let Some((sx, sy)) = state.wire_start.take() {
                            if self.tool == EditorTool::PlaceTextField
                                && (sx, sy) == (snapped_x, snapped_y)
                            {
                                return (
                                    canvas::event::Status::Captured,
                                    Some(CanvasMessage::AddGraphicItem {
                                        tipo,
                                        subvariant,
                                        x1: sx,
                                        y1: sy,
                                        x2: sx + 40,
                                        y2: sy + 14,
                                    }),
                                );
                            }
                            if (sx, sy) != (snapped_x, snapped_y) {
                                let shift = self.is_shift_pressed || state.is_shift_pressed;
                                let (fx, fy) = Self::apply_graphic_shift_constraint(
                                    self.tool == EditorTool::DrawGraphicLine,
                                    sx,
                                    sy,
                                    snapped_x,
                                    snapped_y,
                                    shift,
                                );
                                if (sx, sy) != (fx, fy) {
                                    return (
                                        canvas::event::Status::Captured,
                                        Some(CanvasMessage::AddGraphicItem {
                                            tipo,
                                            subvariant,
                                            x1: sx,
                                            y1: sy,
                                            x2: fx,
                                            y2: fy,
                                        }),
                                    );
                                }
                            }
                        } else {
                            state.wire_start = Some((snapped_x, snapped_y));
                        }
                        (canvas::event::Status::Captured, None)
                    }
                    EditorTool::ZoomWindow => {
                        state.marquee_start = Some(cursor_pos);
                        state.marquee_current = Some(cursor_pos);
                        (canvas::event::Status::Captured, None)
                    }
                    EditorTool::FillBucket => {
                        // Localiza a figura fechada (`tipo = 2, 3, 4, 5`) sob o cursor para preencher cor
                        let target_id = crate::editing::closed_shape_at(self.doc, wx_f, wy_f);
                        if let Some(id) = target_id {
                            return (
                                canvas::event::Status::Captured,
                                Some(CanvasMessage::FillGraphicAt { id }),
                            );
                        }
                        (canvas::event::Status::Captured, None)
                    }
                    EditorTool::Delete => {
                        if let Some(id) = hit {
                            return (
                                canvas::event::Status::Captured,
                                Some(CanvasMessage::DeleteItem(id)),
                            );
                        }
                        (canvas::event::Status::Captured, None)
                    }
                }
            }

            _ => (canvas::event::Status::Ignored, None),
        }
    }

    fn draw(
        &self,
        state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut shapes = scene::Frame::new(scene::Size::new(bounds.width, bounds.height));
        let overlay = Overlay {
            hover_world: state.hover_world,
            wire_start: state.wire_start,
            is_shift_pressed: state.is_shift_pressed,
            marquee_start: state.marquee_start.map(|p| scene::Point::new(p.x, p.y)),
            marquee_current: state.marquee_current.map(|p| scene::Point::new(p.x, p.y)),
            dragging_item: state.dragging_item,
            cursor: cursor
                .position_in(bounds)
                .map(|p| scene::Point::new(p.x, p.y)),
        };
        self.sheet().draw(&mut shapes, &overlay);
        let mut frame = Frame::new(renderer, bounds.size());
        replay(&mut frame, &shapes.shapes);
        vec![frame.into_geometry()]
    }

    fn mouse_interaction(
        &self,
        state: &Self::State,
        _bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        if state.panning_from.is_some() {
            mouse::Interaction::Grabbing
        } else if matches!(self.tool, EditorTool::Pan) {
            mouse::Interaction::Grab
        } else if state.dragging_item.is_some() {
            mouse::Interaction::Grabbing
        } else if state.marquee_start.is_some()
            || matches!(self.tool, EditorTool::ZoomWindow | EditorTool::FillBucket)
        {
            mouse::Interaction::Crosshair
        } else {
            mouse::Interaction::default()
        }
    }
}
