//! Barra de ferramentas: só as ações de todos os dias, com o atalho à vista.
//! O resto fica nos menus.

use iced::widget::{button, container, horizontal_space, row, text, tooltip, Space};
use iced::{Alignment, Element, Length, Padding};

use crate::app::{CadeSimuApp, Message};
use crate::canvas_view::EditorTool;
use crate::icons::{view_icon, Icon};
use crate::theme::{self, tokens, MONO, TOOL_H, UI};
use crate::ui::widgets::app_tooltip;

fn separator<'a>() -> Element<'a, Message> {
    container(Space::new(Length::Fixed(1.0), Length::Fixed(24.0)))
        .style(theme::divider)
        .padding(Padding::ZERO)
        .into()
}

fn is_wire_tool(tool: &EditorTool) -> bool {
    match tool {
        EditorTool::DrawWire(t) => !is_tube_code(*t),
        EditorTool::DrawWire3Phase { .. } | EditorTool::PlaceJunction => true,
        _ => false,
    }
}

fn is_tube_code(tipo: i32) -> bool {
    matches!(
        tipo,
        crate::model::TUBO | crate::model::FERRAMENTA_TUBO_OLEO
    )
}

fn is_tube_tool(tool: &EditorTool) -> bool {
    matches!(tool, EditorTool::DrawWire(t) if is_tube_code(*t))
}

pub fn view_toolbar<'a>(app: &'a CadeSimuApp) -> Element<'a, Message> {
    let t = tokens(&app.theme());

    let icon_btn = |icon: Icon, tip: &'static str, msg: Option<Message>| {
        let mut b = button(
            container(view_icon(icon, 16, t.text))
                .width(20)
                .height(20)
                .center_x(20)
                .center_y(20),
        )
        .style(theme::tool)
        .padding(Padding::from([5.0, 6.0]));
        if let Some(msg) = msg {
            b = b.on_press(msg);
        }
        app_tooltip(b, tip, tooltip::Position::Bottom)
    };

    // Ferramenta com nome e tecla: Selecionar, Fio, Texto, Peça.
    let labeled =
        |icon: Icon, label: &'static str, key: &'static str, active: bool, msg: Message| {
            button(
                row![
                    view_icon(icon, 15, t.text),
                    text(label).size(12.5).font(UI),
                    text(key).size(11).font(MONO).color(t.text2),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
            )
            .style(if active {
                theme::tool_active
            } else {
                theme::tool
            })
            .padding(Padding::from([6.0, 10.0]))
            .on_press(msg)
        };

    let bar: Element<'_, Message> = if app.sim_running {
        let paused = app.sim_paused;
        let ghost = |icon: Icon, label: &'static str, key: &'static str, msg: Message| {
            button(
                row![
                    view_icon(icon, 12, t.text),
                    text(label).size(12.5).font(UI),
                    text(key).size(11).font(MONO).color(t.text2),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
            )
            .style(theme::pill_ghost)
            .padding(Padding::from([6.0, 12.0]))
            .on_press(msg)
        };
        row![
            text(app.language.tr("Edição bloqueada durante a simulação"))
                .size(12.5)
                .font(UI)
                .color(t.text2),
            horizontal_space(),
            ghost(
                if paused { Icon::Play } else { Icon::Pause },
                if paused {
                    app.language.tr("Continuar")
                } else {
                    app.language.tr("Pausa")
                },
                "F6",
                Message::PauseSimulation
            ),
            ghost(
                Icon::Step,
                app.language.tr("Passo"),
                "F7",
                Message::StepSimulation
            ),
            separator(),
            simulate_button(app, true),
        ]
        .spacing(8)
        .align_y(Alignment::Center)
        .into()
    } else {
        let tool = &app.tool;
        let mut r = row![
            icon_btn(
                Icon::Undo,
                app.language.tr("Desfazer (Ctrl+Z)"),
                Some(Message::Undo)
            ),
            icon_btn(
                Icon::Redo,
                app.language.tr("Refazer (Ctrl+Y)"),
                Some(Message::Redo)
            ),
            separator(),
            labeled(
                Icon::Select,
                app.language.tr("Selecionar"),
                "Esc",
                matches!(tool, EditorTool::Select),
                Message::SelectTool(EditorTool::Select)
            ),
            labeled(
                Icon::WireL,
                app.language.tr("Fio"),
                "W",
                is_wire_tool(tool),
                Message::SelectTool(EditorTool::DrawWire(4000))
            ),
            labeled(
                Icon::WireL,
                app.language.tr("Tubo"),
                "P",
                is_tube_tool(tool),
                Message::SelectTool(EditorTool::DrawWire(crate::model::TUBO))
            ),
            labeled(
                Icon::Text,
                app.language.tr("Texto"),
                "T",
                matches!(tool, EditorTool::PlaceText),
                Message::SelectTool(EditorTool::PlaceText)
            ),
            labeled(
                Icon::Search,
                app.language.tr("Peça"),
                "/",
                matches!(
                    tool,
                    EditorTool::PlaceSymbol(_) | EditorTool::PlaceCanonicalSymbol(_)
                ),
                Message::FocusPartSearch
            ),
        ]
        .spacing(2)
        .align_y(Alignment::Center);

        if is_wire_tool(tool) {
            r = r.push(Space::with_width(6)).push(wire_kinds(app));
        } else if is_tube_tool(tool) {
            r = r.push(Space::with_width(6)).push(tube_kinds(app));
        } else {
            let has_selection = app.selected_id.is_some() || !app.selected_ids.is_empty();
            let on_sel = |m: Message| has_selection.then_some(m);
            r = r
                .push(Space::with_width(4))
                .push(separator())
                .push(Space::with_width(4))
                .push(icon_btn(
                    Icon::RotateCw,
                    app.language.tr("Girar (R) · Sentido inverso (Shift+R)"),
                    Some(Message::RotateClockwise),
                ))
                .push(icon_btn(
                    Icon::MirrorH,
                    app.language
                        .tr("Espelhar na horizontal (H) ou na vertical (V)"),
                    Some(Message::MirrorHorizontal),
                ))
                .push(icon_btn(
                    Icon::Delete,
                    app.language.tr("Excluir (Delete)"),
                    on_sel(Message::DeleteSelected),
                ));
        }

        r.push(horizontal_space())
            .push(
                text(format!(
                    "{} %",
                    crate::ui::statusbar::zoom_percent(app.zoom)
                ))
                .size(12)
                .font(UI)
                .color(t.text2),
            )
            .push(icon_btn(
                Icon::FitToPage,
                app.language.tr("Ajustar à folha (F)"),
                Some(Message::FitToPage),
            ))
            .push(Space::with_width(4))
            .push(separator())
            .push(Space::with_width(4))
            .push(simulate_button(app, false))
            .into()
    };

    container(bar)
        .style(theme::bar)
        .height(TOOL_H)
        .padding(Padding::from([0.0, 10.0]))
        .align_y(iced::alignment::Vertical::Center)
        .width(Length::Fill)
        .into()
}

/// Botão Simular / Parar (`F5`).
fn simulate_button<'a>(app: &'a CadeSimuApp, running: bool) -> Element<'a, Message> {
    let t = tokens(&app.theme());
    let (icon, label) = if running {
        (Icon::Stop, app.language.tr("Parar"))
    } else {
        (Icon::Play, app.language.tr("Simular"))
    };
    button(
        row![
            view_icon(icon, 12, t.on_accent),
            text(label).size(12.5).font(iced::Font {
                weight: iced::font::Weight::Semibold,
                ..UI
            }),
            text("F5").size(11).font(MONO),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    )
    .style(theme::pill_play(running))
    .padding(Padding::from([6.0, 14.0]))
    .on_press(Message::SimStartStop)
    .into()
}

/// Meios do tubo, à vista só com a ferramenta Tubo escolhida.
fn tube_kinds<'a>(app: &'a CadeSimuApp) -> Element<'a, Message> {
    kind_buttons(
        app,
        vec![
            (
                app.language.tr("Ar"),
                EditorTool::DrawWire(crate::model::TUBO),
            ),
            (
                app.language.tr("Óleo"),
                EditorTool::DrawWire(crate::model::FERRAMENTA_TUBO_OLEO),
            ),
            (app.language.tr("Nó"), EditorTool::PlaceJunction),
        ],
    )
}

/// Variantes do fio, à vista só com a ferramenta Fio escolhida.
fn wire_kinds<'a>(app: &'a CadeSimuApp) -> Element<'a, Message> {
    let kinds: Vec<(&'static str, EditorTool)> = vec![
        (app.language.tr("Fase"), EditorTool::DrawWire(4000)),
        (app.language.tr("Neutro"), EditorTool::DrawWire(4009)),
        (app.language.tr("Terra"), EditorTool::DrawWire(4010)),
        (app.language.tr("CC+"), EditorTool::DrawWire(4003)),
        (app.language.tr("CC−"), EditorTool::DrawWire(4004)),
        (
            app.language.tr("3F"),
            EditorTool::DrawWire3Phase {
                horizontal: false,
                with_neutral: false,
            },
        ),
        (
            app.language.tr("3F+N"),
            EditorTool::DrawWire3Phase {
                horizontal: false,
                with_neutral: true,
            },
        ),
        (app.language.tr("Nó"), EditorTool::PlaceJunction),
    ];
    kind_buttons(app, kinds)
}

fn kind_buttons<'a>(
    app: &'a CadeSimuApp,
    kinds: Vec<(&'static str, EditorTool)>,
) -> Element<'a, Message> {
    let t = tokens(&app.theme());
    let mut r = row![].spacing(2).align_y(Alignment::Center);
    for (label, tool) in kinds {
        let active = app.tool == tool;
        r = r.push(
            button(
                text(label)
                    .size(12)
                    .font(UI)
                    .color(if active { t.text } else { t.text2 }),
            )
            .style(if active {
                theme::tool_active
            } else {
                theme::tool
            })
            .padding(Padding::from([5.0, 8.0]))
            .on_press(Message::SelectTool(tool)),
        );
    }
    r.into()
}
