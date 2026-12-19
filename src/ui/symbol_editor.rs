//! Gerenciador de Bibliotecas `.lib` (`DLG 132`) e Editor Visual de Símbolos Customizados
//! (`DLG 133`, `Simbolo.cpp`).
//!
//! RE: `0x008aa1b0` (`Librerias.cpp`), `0x008b50c0`, `0x008b6350` (`Simbolo.cpp`).

use iced::mouse;
use iced::widget::canvas::{
    self, Canvas, Event, Frame, Geometry, Path, Stroke, Text as CanvasText,
};
use iced::widget::{
    button, checkbox, column, container, horizontal_rule, horizontal_space, row, scrollable, text,
    text_input,
};
use iced::{Alignment, Color, Element, Font, Length, Padding, Point, Rectangle, Renderer};

use crate::app::{CadeSimuApp, Message};
use crate::grid_norm::{snap_to_subgrid, GRID_STEP, SUB_GRID_STEP};
use crate::lib_format::{CustomSymbol, LibPrimitive, LibraryManager};
use crate::theme::{self, tokens, MONO, UI};
use crate::ui::modals::wrap_modal;

/// Ferramenta ativa no editor visual de símbolos customizados (`DLG 133`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LibEditorTool {
    #[default]
    Linea,
    Elipse,
    Arco,
    Relleno,
    Numero,
    Texto,
}

impl LibEditorTool {
    pub const ALL: [LibEditorTool; 6] = [
        LibEditorTool::Linea,
        LibEditorTool::Elipse,
        LibEditorTool::Arco,
        LibEditorTool::Relleno,
        LibEditorTool::Numero,
        LibEditorTool::Texto,
    ];

    pub fn label(self) -> &'static str {
        match self {
            LibEditorTool::Linea => "LINEA",
            LibEditorTool::Elipse => "ELIPSE",
            LibEditorTool::Arco => "ARCO",
            LibEditorTool::Relleno => "RELLENO",
            LibEditorTool::Numero => "NUMERO (Pino)",
            LibEditorTool::Texto => "TEXTO",
        }
    }
}

/// Estado do gerenciador de bibliotecas `.lib` e do editor de símbolos (`DLG 132` + `DLG 133`).
#[derive(Debug, Clone)]
pub struct LibEditorState {
    pub open_manager: bool,
    pub open_editor: bool,
    pub manager: LibraryManager,
    pub selected_lib_idx: usize,
    pub selected_sym_idx: usize,
    pub new_lib_name: String,
    pub new_sym_name: String,
    pub editing_symbol: CustomSymbol,
    pub tool: LibEditorTool,
    pub zoom: f32,
    /// `Forzado de coordenadas` (`1023` em `DLG 133`): snap estrito na grade `3.0 u`.
    pub snap_coords: bool,
    pub pending_point: Option<(i32, i32)>,
    pub pending_poly: Vec<(i32, i32)>,
    pub pin_label_input: String,
    pub text_input: String,
}

impl Default for LibEditorState {
    fn default() -> Self {
        let manager = LibraryManager::new_default();
        let editing_symbol = manager
            .libraries
            .first()
            .and_then(|l| l.symbols.first())
            .cloned()
            .unwrap_or_default();
        Self {
            open_manager: false,
            open_editor: false,
            manager,
            selected_lib_idx: 0,
            selected_sym_idx: 0,
            new_lib_name: String::new(),
            new_sym_name: String::new(),
            editing_symbol,
            tool: LibEditorTool::Linea,
            zoom: 12.0,
            snap_coords: true,
            pending_point: None,
            pending_poly: Vec::new(),
            pin_label_input: "1".to_string(),
            text_input: "X".to_string(),
        }
    }
}

struct LibCanvasProgram<'a> {
    sym: &'a CustomSymbol,
    zoom: f32,
    snap_coords: bool,
    pending_point: Option<(i32, i32)>,
    pending_poly: &'a [(i32, i32)],
    tool: LibEditorTool,
    is_dark: bool,
}

impl<'a> canvas::Program<Message> for LibCanvasProgram<'a> {
    type State = ();

    fn update(
        &self,
        _state: &mut Self::State,
        event: Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> (canvas::event::Status, Option<Message>) {
        if let Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) = event {
            if let Some(pos) = cursor.position_in(bounds) {
                let raw_x = (pos.x / self.zoom).round() as i32;
                let raw_y = (pos.y / self.zoom).round() as i32;
                let (wx, wy) = if self.snap_coords {
                    (snap_to_subgrid(raw_x), snap_to_subgrid(raw_y))
                } else {
                    (raw_x, raw_y)
                };
                return (
                    canvas::event::Status::Captured,
                    Some(Message::LibCanvasClick(wx.max(0), wy.max(0))),
                );
            }
        }
        (canvas::event::Status::Ignored, None)
    }

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &iced::Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let bg = if self.is_dark {
            Color::from_rgb8(24, 30, 42)
        } else {
            Color::WHITE
        };
        let fg = if self.is_dark {
            Color::from_rgb8(226, 232, 240)
        } else {
            Color::from_rgb8(17, 24, 39)
        };
        let grid_col = if self.is_dark {
            Color::from_rgba(1.0, 1.0, 1.0, 0.08)
        } else {
            Color::from_rgba(0.0, 0.0, 0.0, 0.09)
        };
        let sub_grid_col = if self.is_dark {
            Color::from_rgba(1.0, 1.0, 1.0, 0.04)
        } else {
            Color::from_rgba(0.0, 0.0, 0.0, 0.04)
        };

        frame.fill_rectangle(Point::ORIGIN, bounds.size(), bg);

        let max_u_x = (bounds.width / self.zoom).ceil() as i32;
        let max_u_y = (bounds.height / self.zoom).ceil() as i32;
        let mut gx = 0;
        while gx <= max_u_x {
            let sx = gx as f32 * self.zoom;
            let col = if gx % GRID_STEP == 0 {
                grid_col
            } else {
                sub_grid_col
            };
            frame.stroke(
                &Path::line(Point::new(sx, 0.0), Point::new(sx, bounds.height)),
                Stroke::default().with_color(col).with_width(1.0),
            );
            gx += SUB_GRID_STEP;
        }
        let mut gy = 0;
        while gy <= max_u_y {
            let sy = gy as f32 * self.zoom;
            let col = if gy % GRID_STEP == 0 {
                grid_col
            } else {
                sub_grid_col
            };
            frame.stroke(
                &Path::line(Point::new(0.0, sy), Point::new(bounds.width, sy)),
                Stroke::default().with_color(col).with_width(1.0),
            );
            gy += SUB_GRID_STEP;
        }

        let sym_stroke = Stroke::default().with_color(fg).with_width(2.0);
        for prim in &self.sym.primitives {
            match prim {
                LibPrimitive::Linea { x1, y1, x2, y2 } => {
                    frame.stroke(
                        &Path::line(
                            Point::new(*x1 as f32 * self.zoom, *y1 as f32 * self.zoom),
                            Point::new(*x2 as f32 * self.zoom, *y2 as f32 * self.zoom),
                        ),
                        sym_stroke,
                    );
                }
                LibPrimitive::Elipse { x1, y1, x2, y2 } => {
                    let rx = (*x1.min(x2)) as f32 * self.zoom;
                    let ry = (*y1.min(y2)) as f32 * self.zoom;
                    let rw = ((*x2 - *x1).abs().max(1) as f32) * self.zoom;
                    let rh = ((*y2 - *y1).abs().max(1) as f32) * self.zoom;
                    frame.stroke(
                        &Path::circle(
                            Point::new(rx + rw * 0.5, ry + rh * 0.5),
                            (rw.min(rh) * 0.5).max(3.0),
                        ),
                        sym_stroke,
                    );
                }
                LibPrimitive::Arco { x1, y1, x2, y2, .. } => {
                    frame.stroke(
                        &Path::line(
                            Point::new(*x1 as f32 * self.zoom, *y1 as f32 * self.zoom),
                            Point::new(*x2 as f32 * self.zoom, *y2 as f32 * self.zoom),
                        ),
                        Stroke::default()
                            .with_color(Color::from_rgb8(217, 119, 6))
                            .with_width(1.8),
                    );
                }
                LibPrimitive::Relleno { pts } => {
                    if pts.len() >= 3 {
                        let path = Path::new(|b| {
                            b.move_to(Point::new(
                                pts[0].0 as f32 * self.zoom,
                                pts[0].1 as f32 * self.zoom,
                            ));
                            for &(px, py) in &pts[1..] {
                                b.line_to(Point::new(px as f32 * self.zoom, py as f32 * self.zoom));
                            }
                            b.close();
                        });
                        frame.fill(&path, Color::from_rgba(0.15, 0.39, 0.92, 0.25));
                        frame.stroke(&path, sym_stroke);
                    }
                }
                LibPrimitive::Numero { x, y, label } => {
                    let pt = Point::new(*x as f32 * self.zoom, *y as f32 * self.zoom);
                    frame.fill(&Path::circle(pt, 4.0), Color::from_rgb8(220, 38, 38));
                    frame.fill_text(CanvasText {
                        content: label.clone(),
                        position: Point::new(pt.x + 5.0, pt.y - 6.0),
                        color: Color::from_rgb8(220, 38, 38),
                        size: 11.0.into(),
                        ..CanvasText::default()
                    });
                }
                LibPrimitive::Texto { x, y, content } => {
                    frame.fill_text(CanvasText {
                        content: content.clone(),
                        position: Point::new(*x as f32 * self.zoom, *y as f32 * self.zoom),
                        color: fg,
                        size: 13.0.into(),
                        ..CanvasText::default()
                    });
                }
            }
        }

        if let Some((px, py)) = self.pending_point {
            let pt = Point::new(px as f32 * self.zoom, py as f32 * self.zoom);
            frame.fill(&Path::circle(pt, 4.5), Color::from_rgb8(37, 99, 235));
        }

        if self.tool == LibEditorTool::Relleno && !self.pending_poly.is_empty() {
            for &(px, py) in self.pending_poly {
                let pt = Point::new(px as f32 * self.zoom, py as f32 * self.zoom);
                frame.fill(&Path::circle(pt, 4.0), Color::from_rgb8(37, 99, 235));
            }
        }

        vec![frame.into_geometry()]
    }
}

/// Modal Gerenciador de Bibliotecas `.lib` (`DLG 132`, `Librerias.cpp`).
pub fn view_library_manager_modal<'a>(app: &'a CadeSimuApp) -> Element<'a, Message> {
    let t = tokens(&app.theme());
    let st = &app.lib_editor;

    let mut lib_list = column![].spacing(4);
    for (idx, lib) in st.manager.libraries.iter().enumerate() {
        let active = idx == st.selected_lib_idx;
        lib_list = lib_list.push(
            button(
                text(
                    app.language
                        .format("{} ({} símbolos)", &[&lib.name, &lib.symbols.len()]),
                )
                .size(12)
                .font(UI),
            )
            .style(if active { theme::primary } else { theme::tool })
            .padding(Padding::from([5.0, 8.0]))
            .width(Length::Fill)
            .on_press(Message::LibSelectLibrary(idx)),
        );
    }

    let current_lib = st.manager.libraries.get(st.selected_lib_idx);
    let mut sym_list = column![].spacing(4);
    if let Some(lib) = current_lib {
        for (idx, sym) in lib.symbols.iter().enumerate() {
            let active = idx == st.selected_sym_idx;
            sym_list = sym_list.push(
                button(
                    text(app.language.format(
                        "{} ({} pinos, {}x{} u)",
                        &[&sym.name, &sym.pins().len(), &sym.width, &sym.height],
                    ))
                    .size(12)
                    .font(UI),
                )
                .style(if active { theme::primary } else { theme::tool })
                .padding(Padding::from([5.0, 8.0]))
                .width(Length::Fill)
                .on_press(Message::LibSelectSymbol(idx)),
            );
        }
    }

    let content = column![
        row![
            crate::icons::view_icon(crate::icons::Icon::Library, 20, t.primary),
            text(app.language.tr("Gerenciador de bibliotecas de símbolos (.lib)"))
                .size(16)
                .font(Font {
                    weight: iced::font::Weight::Bold,
                    ..UI
                }),
            horizontal_space(),
            button(crate::icons::view_icon(
                crate::icons::Icon::Close,
                13,
                t.text2
            ))
            .style(theme::tool)
            .padding(Padding::from([4.0, 6.0]))
            .on_press(Message::CloseLibraryManager),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
        horizontal_rule(1),
        row![
            column![
                text(app.language.tr("Bibliotecas (LIBRERIAS.CFG)")).size(12).font(Font {
                    weight: iced::font::Weight::Bold,
                    ..UI
                }),
                container(scrollable(lib_list).height(210))
                    .style(theme::card)
                    .padding(6)
                    .width(Length::Fill),
                row![
                    text_input(app.language.tr("Nome da biblioteca"), &st.new_lib_name)
                        .on_input(Message::LibEditNewLibName)
                        .size(11.5)
                        .padding(Padding::from([5.0, 8.0]))
                        .style(theme::field),
                    button(text(app.language.tr("Criar")).size(11.5).font(UI))
                        .style(theme::primary)
                        .padding(Padding::from([5.0, 10.0]))
                        .on_press(Message::LibCreateLibrary),
                    button(text(app.language.tr("Excluir")).size(11.5).font(UI))
                        .style(theme::tool)
                        .padding(Padding::from([5.0, 10.0]))
                        .on_press(Message::LibDeleteLibrary),
                ]
                .spacing(6),
            ]
            .spacing(8)
            .width(Length::FillPortion(1)),
            column![
                text(app.language.tr("Símbolos da biblioteca")).size(12).font(Font {
                    weight: iced::font::Weight::Bold,
                    ..UI
                }),
                container(scrollable(sym_list).height(210))
                    .style(theme::card)
                    .padding(6)
                    .width(Length::Fill),
                row![
                    text_input(app.language.tr("Nome do símbolo"), &st.new_sym_name)
                        .on_input(Message::LibEditNewSymName)
                        .size(11.5)
                        .padding(Padding::from([5.0, 8.0]))
                        .style(theme::field),
                    button(text(app.language.tr("Novo")).size(11.5).font(UI))
                        .style(theme::primary)
                        .padding(Padding::from([5.0, 10.0]))
                        .on_press(Message::LibNewSymbol),
                    button(text(app.language.tr("Editar...")).size(11.5).font(UI))
                        .style(theme::tool)
                        .padding(Padding::from([5.0, 10.0]))
                        .on_press(Message::LibEditSelectedSymbol),
                    button(text(app.language.tr("Excluir")).size(11.5).font(UI))
                        .style(theme::tool)
                        .padding(Padding::from([5.0, 10.0]))
                        .on_press(Message::LibDeleteSymbol),
                ]
                .spacing(6),
            ]
            .spacing(8)
            .width(Length::FillPortion(1)),
        ]
        .spacing(12),
        horizontal_rule(1),
        row![
            text(app.language.tr("Todos os símbolos importados/salvos são alinhados automaticamente à grade 6u/3u (G-04)."))
                .size(11)
                .color(t.text2),
            horizontal_space(),
            button(text(app.language.tr("Fechar")).size(12).font(UI))
                .style(theme::tool)
                .padding(Padding::from([6.0, 14.0]))
                .on_press(Message::CloseLibraryManager),
        ]
        .align_y(Alignment::Center),
    ]
    .spacing(10)
    .width(720);

    let card = container(content)
        .style(theme::dropdown_menu)
        .padding(Padding::from([16.0, 20.0]));

    wrap_modal(card, Message::CloseLibraryManager)
}

/// Modal Editor Visual de Símbolo Customizado (`DLG 133`, `Simbolo.cpp`).
pub fn view_symbol_editor_modal<'a>(app: &'a CadeSimuApp) -> Element<'a, Message> {
    let t = tokens(&app.theme());
    let st = &app.lib_editor;

    let mut tool_row = row![].spacing(4);
    for tool in LibEditorTool::ALL {
        let active = st.tool == tool;
        tool_row = tool_row.push(
            button(text(app.language.tr(tool.label())).size(11).font(UI))
                .style(if active { theme::primary } else { theme::tool })
                .padding(Padding::from([4.0, 8.0]))
                .on_press(Message::LibSetTool(tool)),
        );
    }

    let canvas_prog = LibCanvasProgram {
        sym: &st.editing_symbol,
        zoom: st.zoom,
        snap_coords: st.snap_coords,
        pending_point: st.pending_point,
        pending_poly: &st.pending_poly,
        tool: st.tool,
        is_dark: app.theme().palette().background.r < 0.3,
    };

    let content = column![
        row![
            crate::icons::view_icon(crate::icons::Icon::Pencil, 18, t.primary),
            text(
                app.language
                    .format("Editor de símbolos (.lib) · {}", &[&st.editing_symbol.name])
            )
            .size(15)
            .font(Font {
                weight: iced::font::Weight::Bold,
                ..UI
            }),
            horizontal_space(),
            button(crate::icons::view_icon(
                crate::icons::Icon::Close,
                13,
                t.text2
            ))
            .style(theme::tool)
            .padding(Padding::from([4.0, 6.0]))
            .on_press(Message::CloseSymbolEditor),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
        horizontal_rule(1),
        tool_row,
        row![
            checkbox(app.language.tr("Ajustar à grade (3u)"), st.snap_coords)
                .on_toggle(Message::LibToggleSnap)
                .text_size(11.5),
            horizontal_space(),
            text(format!("Zoom: {:.0}x", st.zoom)).size(11.5).font(MONO),
            button(text("-").size(12).font(UI))
                .style(theme::tool)
                .padding(Padding::from([2.0, 8.0]))
                .on_press(Message::LibSetZoom((st.zoom - 2.0).max(6.0))),
            button(text("+").size(12).font(UI))
                .style(theme::tool)
                .padding(Padding::from([2.0, 8.0]))
                .on_press(Message::LibSetZoom((st.zoom + 2.0).min(24.0))),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
        row![
            text(app.language.tr("Pino:")).size(11.5).color(t.text2),
            text_input("1", &st.pin_label_input)
                .on_input(Message::LibEditPinLabel)
                .width(70)
                .size(11.5)
                .padding(Padding::from([4.0, 6.0]))
                .style(theme::field),
            text(app.language.tr("Texto:")).size(11.5).color(t.text2),
            text_input(app.language.tr("Rótulo"), &st.text_input)
                .on_input(Message::LibEditTextContent)
                .width(120)
                .size(11.5)
                .padding(Padding::from([4.0, 6.0]))
                .style(theme::field),
            button(text(app.language.tr("Fechar polígono")).size(11).font(UI))
                .style(theme::tool)
                .padding(Padding::from([4.0, 8.0]))
                .on_press(Message::LibFinishPolygon),
            button(text(app.language.tr("Desfazer")).size(11).font(UI))
                .style(theme::tool)
                .padding(Padding::from([4.0, 8.0]))
                .on_press(Message::LibUndoPrimitive),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
        container(
            Canvas::new(canvas_prog)
                .width(Length::Fixed(520.0))
                .height(Length::Fixed(300.0)),
        )
        .style(theme::card)
        .padding(4),
        horizontal_rule(1),
        row![
            text(app.language.format(
                "Primitivas: {} / Pinos: {}",
                &[
                    &st.editing_symbol.primitives.len(),
                    &st.editing_symbol.pins().len()
                ]
            ))
            .size(11)
            .font(MONO)
            .color(t.text2),
            horizontal_space(),
            button(
                text(app.language.tr("Normalizar grade (G-04)"))
                    .size(11.5)
                    .font(UI)
            )
            .style(theme::tool)
            .padding(Padding::from([6.0, 10.0]))
            .on_press(Message::LibNormalizeSymbol),
            button(text(app.language.tr("Cancelar")).size(11.5).font(UI))
                .style(theme::tool)
                .padding(Padding::from([6.0, 12.0]))
                .on_press(Message::CloseSymbolEditor),
            button(
                text(app.language.tr("Salvar símbolo"))
                    .size(11.5)
                    .font(Font {
                        weight: iced::font::Weight::Bold,
                        ..UI
                    })
            )
            .style(theme::primary)
            .padding(Padding::from([6.0, 14.0]))
            .on_press(Message::LibSaveSymbol),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    ]
    .spacing(8)
    .width(560);

    let card = container(content)
        .style(theme::dropdown_menu)
        .padding(Padding::from([16.0, 20.0]));

    wrap_modal(card, Message::CloseSymbolEditor)
}
