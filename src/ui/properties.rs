use iced::widget::{
    button, checkbox, column, container, horizontal_rule, horizontal_space, pick_list, row,
    scrollable, text, text_input, Space,
};
use iced::{Alignment, Element, Font, Length, Padding};

use crate::app::{CadeSimuApp, CoilPattern, Message, PinSequenceOption, TimerScaleMultiplier};
use crate::symbols::{
    classify_apparatus_role, detect_contact_kind, detect_current_sequence, extract_tag_prefix,
    find_duplicate_apparatus, find_occupied_sequences_for_tag, find_parent_apparatus, find_symbol,
    is_coil_or_timer_apparatus, is_power_apparatus, is_terminal_item, list_available_parent_tags,
    next_sequential_tag_for_role,
};
use crate::theme::{self, tokens, MONO, UI};

/// Campo da TAG (o duplo clique numa peça põe aqui o cursor).
pub const TAG_INPUT_ID: &str = "tag-da-peca";

/// Cor do fio: a do condutor (muda todos os fios dessa linha) e a deste fio só.
fn wire_color_rows<'a>(
    app: &'a CadeSimuApp,
    item: &crate::model::SchematicItem,
) -> Element<'a, Message> {
    use crate::ui::wire_colors::{swatch, SWATCHES};
    let t = tokens(&app.theme());
    let role = crate::wires::role_of(item, &crate::wires::roles(&app.doc.items));
    let custom = (item.color != 0).then_some(item.color as u32);
    let mut col = column![].spacing(6);

    if let Some(c) = role {
        let current = app.wire_colors.get(c);
        let mut picks = row![].spacing(3);
        for (rgb, name) in SWATCHES {
            picks = picks.push(super::widgets::app_tooltip(
                button(swatch(rgb, 14.0, custom.is_none() && rgb == current))
                    .style(theme::tool)
                    .padding(2)
                    .on_press(Message::PickWireColor(c, rgb)),
                app.language.tr(name),
                iced::widget::tooltip::Position::Top,
            ));
        }
        col = col.push(
            text(app.language.format("Todos os fios {}:", &[&c.short()]))
                .size(11)
                .color(t.text2),
        );
        col = col.push(picks.wrap());
    }

    let mut picks = row![].spacing(3);
    for (rgb, name) in SWATCHES {
        picks = picks.push(super::widgets::app_tooltip(
            button(swatch(rgb, 14.0, custom == Some(rgb)))
                .style(theme::tool)
                .padding(2)
                .on_press(Message::SetWireCustomColor(rgb)),
            app.language.tr(name),
            iced::widget::tooltip::Position::Top,
        ));
    }
    col = col.push(
        text(app.language.tr("Só este fio:"))
            .size(11)
            .color(t.text2),
    );
    col = col.push(picks.wrap());
    if custom.is_some() {
        col = col.push(
            button(text(app.language.tr("Voltar à cor do condutor")).size(11))
                .style(theme::tool)
                .padding(Padding::from([3.0, 8.0]))
                .on_press(Message::SetWireCustomColor(0)),
        );
    }
    col.into()
}

pub fn view_properties_panel<'a>(app: &'a CadeSimuApp) -> Element<'a, Message> {
    let t = tokens(&app.theme());

    if app.right_dock_collapsed {
        return container(
            button(crate::icons::view_icon(
                crate::icons::Icon::ChevronLeft,
                14,
                t.text,
            ))
            .style(theme::tool)
            .padding(Padding::from([8.0, 5.0]))
            .on_press(Message::ToggleRightDockCollapse),
        )
        .align_x(iced::alignment::Horizontal::Center)
        .style(theme::bar)
        .width(Length::Fixed(28.0))
        .height(Length::Fill)
        .into();
    }

    let selected_name = app
        .selected_id
        .and_then(|id| app.doc.items.iter().find(|i| i.id == id))
        .map(|item| {
            if item.is_oil_tube() {
                app.language.tr("Tubo de óleo").to_string()
            } else if item.is_tube() {
                app.language.tr("Tubo de ar").to_string()
            } else if item.is_wire() {
                match crate::wires::role_of(item, &crate::wires::roles(&app.doc.items)) {
                    Some(c) => app.language.format("Fio {}", &[&c.short()]),
                    None => app.language.tr("Fio").to_string(),
                }
            } else if item.is_junction() {
                app.language.tr("Nó de conexão").to_string()
            } else {
                app.language.part_name(item)
            }
        })
        .unwrap_or_else(|| app.language.tr("Propriedades").to_string());
    let header = container(
        row![
            column![
                text(app.language.tr("SELECIONADO"))
                    .size(10.5)
                    .font(UI)
                    .color(t.text2),
                text(selected_name).size(14).font(Font {
                    weight: iced::font::Weight::Semibold,
                    ..UI
                }),
            ]
            .spacing(2),
            horizontal_space(),
            button(crate::icons::view_icon(
                crate::icons::Icon::ChevronRight,
                12,
                t.text
            ))
            .style(theme::tool)
            .padding(Padding::from([3.0, 6.0]))
            .on_press(Message::ToggleRightDockCollapse),
        ]
        .align_y(Alignment::Center),
    )
    .style(theme::bar)
    .padding(Padding::from([10.0, 12.0]))
    .width(Length::Fill);

    // Barra de 3 Abas (Informações | Ref. Cruzada | Geral)
    let tab_btn = |idx: usize, label: &'static str| {
        let active = app.prop_tab == idx;
        column![
            button(text(label).size(12).font(UI))
                .style(theme::tab(active))
                .padding(Padding::from([6.0, 10.0]))
                .on_press(Message::SelectPropTab(idx)),
            container(Space::with_height(2))
                .style(theme::tab_underline(active))
                .width(Length::Fill),
        ]
        .spacing(0)
        .width(Length::Fill)
    };

    let tabs_bar = container(
        row![
            tab_btn(0, app.language.tr("Propriedades")),
            tab_btn(1, app.language.tr("Contatos e conexões")),
        ]
        .spacing(4)
        .width(Length::Fill),
    )
    .style(theme::bar)
    .width(Length::Fill);

    // Corpo do painel de propriedades
    let panel_body: Element<'_, Message> = match app.prop_tab {
        0 => {
            // Aba Propriedades
            let mut body_col = column![].spacing(8).padding(Padding::from([10.0, 12.0]));

            if let Some(sel_id) = app.selected_id {
                if let Some(item) = app.doc.items.iter().find(|i| i.id == sel_id) {
                    let title = if let Some(sym) = find_symbol(item.tipo) {
                        app.language.tr(sym.name).to_string()
                    } else if let Some(res) =
                        crate::dictionary::global_concept_dictionary().resolve_item(item)
                    {
                        app.language.tr(&res.concept.name_pt).to_owned()
                    } else if item
                        .symbol_id_or_slug()
                        .is_some_and(crate::pneu::valvula::e_configuravel)
                    {
                        app.language.tr("Válvula configurável").to_string()
                    } else if let Some(qet_id) = item.symbol_id_or_slug() {
                        if let Some(dict) = crate::canonical::global_dictionary() {
                            if let Some(el) = dict.get(qet_id) {
                                app.language.qet_name(el).to_owned()
                            } else {
                                app.language.tr("Elemento QET").to_string()
                            }
                        } else {
                            app.language.tr("Elemento QET").to_string()
                        }
                    } else if item.is_graphic() {
                        match (item.tipo, item.subvariant) {
                            (8, 0) => app.language.tr("Texto em uma linha").to_string(),
                            (8, _) => app.language.tr("Campo de texto").to_string(),
                            (1, _) => app.language.tr("Linha Gráfica").to_string(),
                            (2, _) => app.language.tr("Retângulo").to_string(),
                            (3, _) => app.language.tr("Círculo / Elipse").to_string(),
                            (4, _) => app.language.tr("Retângulo Preenchido").to_string(),
                            (5, _) => app.language.tr("Elipse Preenchida").to_string(),
                            (9, _) => app.language.tr("Imagem BMP / Figura").to_string(),
                            (10, _) => app.language.tr("Arco Vetorial").to_string(),
                            _ => app.language.tr("Elemento Gráfico").to_string(),
                        }
                    } else if item.is_wire() {
                        app.language.tr("Cabo Condutor").to_string()
                    } else {
                        app.language.tr("Elemento").to_string()
                    };
                    let title = if crate::symbols_retired::is_retired_item(item) {
                        app.language
                            .format("{} (sem suporte, apenas desenho)", &[&title])
                    } else {
                        title
                    };

                    let grid_ref = crate::xref::format_grid_ref_doc(
                        app.active_page_index,
                        item.x1 as f32,
                        item.y1 as f32,
                        &app.doc,
                    );

                    if app.selected_ids.len() > 1 {
                        body_col = body_col.push(
                            container(
                                row![
                                    container(crate::icons::view_icon(
                                        crate::icons::Icon::Select,
                                        13,
                                        t.primary
                                    ))
                                    .width(14)
                                    .height(14),
                                    text(app.language.format(
                                        "Seleção múltipla: {} elementos selecionados",
                                        &[&app.selected_ids.len()]
                                    ))
                                    .size(11.5)
                                    .color(t.primary),
                                ]
                                .spacing(6)
                                .align_y(Alignment::Center),
                            )
                            .style(theme::card)
                            .padding(Padding::from([4.0, 8.0]))
                            .width(Length::Fill),
                        );
                    }

                    let selected_groups: std::collections::HashSet<u32> = app
                        .doc
                        .items
                        .iter()
                        .filter(|i| app.selected_ids.contains(&i.id))
                        .filter_map(|i| i.group_id)
                        .collect();

                    if !selected_groups.is_empty() {
                        let member_count = app
                            .doc
                            .items
                            .iter()
                            .filter(|i| {
                                i.group_id.is_some_and(|gid| selected_groups.contains(&gid))
                            })
                            .count();
                        let group_label = if selected_groups.len() == 1 {
                            app.language.format(
                                "Grupo #{} ({} elementos)",
                                &[&selected_groups.iter().next().unwrap(), &member_count],
                            )
                        } else {
                            app.language.format(
                                "{} Grupos ({} elementos)",
                                &[&selected_groups.len(), &member_count],
                            )
                        };
                        let mut group_row = row![
                            container(crate::icons::view_icon(
                                crate::icons::Icon::Group,
                                14,
                                t.primary
                            ))
                            .width(16)
                            .height(16),
                            text(group_label).size(11.5).color(t.text),
                            horizontal_space(),
                            button(
                                row![
                                    crate::icons::view_icon(
                                        crate::icons::Icon::Ungroup,
                                        12,
                                        t.danger
                                    ),
                                    text(app.language.tr("Desagrupar"))
                                        .size(10.5)
                                        .font(UI)
                                        .color(t.danger),
                                ]
                                .spacing(4)
                                .align_y(Alignment::Center)
                            )
                            .style(theme::tool)
                            .padding(Padding::from([2.0, 6.0]))
                            .on_press(Message::UngroupSelected),
                        ]
                        .spacing(6)
                        .align_y(Alignment::Center);

                        if app.selected_ids.len() >= 2
                            && (selected_groups.len() > 1 || app.selected_ids.len() > member_count)
                        {
                            group_row = group_row.push(
                                button(
                                    row![
                                        crate::icons::view_icon(
                                            crate::icons::Icon::Group,
                                            12,
                                            t.primary
                                        ),
                                        text(app.language.tr("Reagrupar"))
                                            .size(10.5)
                                            .font(UI)
                                            .color(t.primary),
                                    ]
                                    .spacing(4)
                                    .align_y(Alignment::Center),
                                )
                                .style(theme::tool_active)
                                .padding(Padding::from([2.0, 6.0]))
                                .on_press(Message::GroupSelected),
                            );
                        }

                        body_col = body_col.push(
                            container(group_row)
                                .style(theme::card)
                                .padding(Padding::from([4.0, 8.0]))
                                .width(Length::Fill),
                        );
                    } else if app.selected_ids.len() >= 2 {
                        body_col = body_col.push(
                            container(
                                row![
                                    text(app.language.tr("Elementos independentes"))
                                        .size(11.0)
                                        .color(t.text2),
                                    horizontal_space(),
                                    button(
                                        row![
                                            crate::icons::view_icon(
                                                crate::icons::Icon::Group,
                                                12,
                                                t.primary
                                            ),
                                            text(app.language.tr("Agrupar (Ctrl+G)"))
                                                .size(10.5)
                                                .font(UI)
                                                .color(t.primary),
                                        ]
                                        .spacing(4)
                                        .align_y(Alignment::Center)
                                    )
                                    .style(theme::tool_active)
                                    .padding(Padding::from([2.0, 6.0]))
                                    .on_press(Message::GroupSelected),
                                ]
                                .spacing(6)
                                .align_y(Alignment::Center),
                            )
                            .style(theme::card)
                            .padding(Padding::from([4.0, 8.0]))
                            .width(Length::Fill),
                        );
                    }

                    body_col = body_col.push(
                        text(format!("#{sel_id} · {title} · {grid_ref}"))
                            .size(13)
                            .font(Font {
                                weight: iced::font::Weight::Bold,
                                ..UI
                            }),
                    );

                    if let Some(qet_id) = item.symbol_id_or_slug() {
                        if let Some(dict) = crate::canonical::global_dictionary() {
                            if let Some(el) = dict.get(qet_id) {
                                if !el.is_wireable() {
                                    body_col = body_col.push(
                                        container(
                                            row![
                                                crate::icons::view_icon(
                                                    crate::icons::Icon::Info,
                                                    12,
                                                    t.primary
                                                ),
                                                text(app.language.tr(
                                                    "Bloco de montagem do painel. Apenas desenho."
                                                ))
                                                .size(10.5)
                                                .color(t.primary),
                                            ]
                                            .spacing(4)
                                            .align_y(Alignment::Center),
                                        )
                                        .style(theme::card)
                                        .padding(Padding::from([4.0, 6.0])),
                                    );
                                }
                            }
                        }
                    }

                    if item.is_graphic() {
                        if item.tipo == 8 {
                            let world_h = item.text_world_height();
                            let is_bold = item.text_is_bold();
                            let rot_idx = item.orientation.rem_euclid(4);
                            let mode_btn = |label: &'static str, target_sub: i32| {
                                button(text(label).size(10.5).font(UI))
                                    .style(if item.subvariant == target_sub {
                                        theme::tool_active
                                    } else {
                                        theme::tool
                                    })
                                    .padding(Padding::from([4.0, 8.0]))
                                    .width(Length::Fill)
                                    .on_press(Message::SetItemTextSubvariant(target_sub))
                            };
                            let size_btn = |label: &'static str, preset_h: f32| {
                                let active = (world_h - preset_h).abs() < 0.25;
                                button(text(label).size(10.5).font(MONO))
                                    .style(if active {
                                        theme::tool_active
                                    } else {
                                        theme::tool
                                    })
                                    .padding(Padding::from([3.0, 6.0]))
                                    .on_press(Message::SetItemTextSize(preset_h))
                            };
                            let rot_btn = |label: &'static str, idx: i32| {
                                button(text(label).size(10.5).font(MONO))
                                    .style(if rot_idx == idx {
                                        theme::tool_active
                                    } else {
                                        theme::tool
                                    })
                                    .padding(Padding::from([3.0, 6.0]))
                                    .on_press(Message::SetItemTextOrientation(idx))
                            };
                            let single_line_preview = item.trailing_str.replace('\n', " / ");
                            body_col = body_col.push(
                                column![
                                    row![
                                        mode_btn(app.language.tr("Uma linha"), 0),
                                        mode_btn(app.language.tr("Caixa"), 1),
                                    ]
                                    .spacing(4),
                                    text(if item.subvariant == 0 {
                                        app.language.tr("Conteúdo do Texto:")
                                    } else {
                                        app.language.tr("Conteúdo do Campo de Texto:")
                                    })
                                    .size(11)
                                    .color(t.text2),
                                    text_input(
                                        app.language.tr("Digite o texto ou anotação..."),
                                        &single_line_preview
                                    )
                                    .on_input(Message::EditItemTrailingText)
                                    .padding(Padding::from([5.0, 8.0]))
                                    .size(12)
                                    .style(theme::field),
                                    button(
                                        row![
                                            crate::icons::view_icon(
                                                crate::icons::Icon::Pencil,
                                                12,
                                                t.on_primary
                                            ),
                                            text(app.language.tr("Abrir Editor Multilinha..."))
                                                .size(11.0)
                                                .font(UI),
                                        ]
                                        .spacing(6)
                                        .align_y(Alignment::Center),
                                    )
                                    .style(theme::primary)
                                    .padding(Padding::from([5.0, 10.0]))
                                    .width(Length::Fill)
                                    .on_press(Message::OpenTextEditorModal(item.id)),
                                    row![
                                        text(app.language.tr("Tamanho:")).size(11).color(t.text2),
                                        horizontal_space(),
                                        text(format!("{world_h:.1} u"))
                                            .size(11)
                                            .font(MONO)
                                            .color(t.text),
                                    ]
                                    .align_y(Alignment::Center),
                                    row![
                                        size_btn("P", 2.4),
                                        size_btn("M", 3.2),
                                        size_btn(app.language.tr("G"), 4.8),
                                        size_btn(app.language.tr("GG"), 6.4),
                                        button(text("-").size(11).font(MONO))
                                            .style(theme::tool)
                                            .padding(Padding::from([3.0, 7.0]))
                                            .on_press(Message::AdjustItemTextSize(-0.4)),
                                        button(text("+").size(11).font(MONO))
                                            .style(theme::tool)
                                            .padding(Padding::from([3.0, 7.0]))
                                            .on_press(Message::AdjustItemTextSize(0.4)),
                                    ]
                                    .spacing(4)
                                    .align_y(Alignment::Center),
                                    row![
                                        button(
                                            text(if is_bold {
                                                app.language.tr("Negrito ativo")
                                            } else {
                                                app.language.tr("Negrito")
                                            })
                                            .size(10.5)
                                            .font(
                                                Font {
                                                    weight: if is_bold {
                                                        iced::font::Weight::Bold
                                                    } else {
                                                        iced::font::Weight::Normal
                                                    },
                                                    ..UI
                                                }
                                            ),
                                        )
                                        .style(if is_bold {
                                            theme::tool_active
                                        } else {
                                            theme::tool
                                        })
                                        .padding(Padding::from([4.0, 8.0]))
                                        .on_press(Message::ToggleItemTextBold),
                                        horizontal_space(),
                                        rot_btn("0°", 0),
                                        rot_btn("90°", 1),
                                        rot_btn("180°", 2),
                                        rot_btn("270°", 3),
                                    ]
                                    .spacing(4)
                                    .align_y(Alignment::Center),
                                ]
                                .spacing(6),
                            );
                        } else if item.tipo == 9 {
                            let img_label = if item.trailing_str.trim().is_empty() {
                                app.language.tr("Nenhuma imagem vinculada").to_string()
                            } else {
                                std::path::Path::new(&item.trailing_str)
                                    .file_name()
                                    .map(|n| n.to_string_lossy().into_owned())
                                    .unwrap_or_else(|| item.trailing_str.clone())
                            };
                            body_col = body_col.push(
                                column![
                                    text(app.language.tr("Arquivo da Imagem:"))
                                        .size(11)
                                        .color(t.text2),
                                    text(img_label).size(11.5).color(t.text).font(MONO),
                                    button(
                                        text(app.language.tr("Substituir Imagem..."))
                                            .size(11.5)
                                            .font(UI)
                                    )
                                    .style(theme::tool)
                                    .padding(Padding::from([5.0, 10.0]))
                                    .on_press(Message::InsertImageDialog),
                                ]
                                .spacing(4),
                            );
                        } else if item.tipo == 10 {
                            let (start_deg, sweep_deg) =
                                if item.aux_coords[0] == 0 && item.aux_coords[1] == 0 {
                                    (0, 180)
                                } else {
                                    (item.aux_coords[0], item.aux_coords[1])
                                };
                            let arc_preset = |label: &'static str, preset: i32| {
                                button(text(label).size(10.5).font(MONO))
                                    .style(if sweep_deg == preset {
                                        theme::tool_active
                                    } else {
                                        theme::tool
                                    })
                                    .padding(Padding::from([3.0, 6.0]))
                                    .on_press(Message::SetItemArcSweepPreset(preset))
                            };
                            body_col = body_col.push(
                                column![
                                    row![
                                        column![
                                            text(app.language.tr("Ângulo Inicial (graus):"))
                                                .size(11)
                                                .color(t.text2),
                                            text_input("0", &start_deg.to_string())
                                                .on_input(Message::EditItemArcStart)
                                                .padding(Padding::from([5.0, 8.0]))
                                                .size(12)
                                                .style(theme::field),
                                        ]
                                        .spacing(4)
                                        .width(Length::Fill),
                                        column![
                                            text(app.language.tr("Varredura (graus):"))
                                                .size(11)
                                                .color(t.text2),
                                            text_input("180", &sweep_deg.to_string())
                                                .on_input(Message::EditItemArcSweep)
                                                .padding(Padding::from([5.0, 8.0]))
                                                .size(12)
                                                .style(theme::field),
                                        ]
                                        .spacing(4)
                                        .width(Length::Fill),
                                    ]
                                    .spacing(6),
                                    row![
                                        arc_preset("90°", 90),
                                        arc_preset("180°", 180),
                                        arc_preset("270°", 270),
                                        button(
                                            text(app.language.tr("Inverter")).size(10.5).font(UI)
                                        )
                                        .style(theme::tool)
                                        .padding(Padding::from([3.0, 7.0]))
                                        .on_press(Message::SetItemArcSweepPreset(-sweep_deg)),
                                        button(text("+90°").size(10.5).font(MONO))
                                            .style(theme::tool)
                                            .padding(Padding::from([3.0, 6.0]))
                                            .on_press(Message::RotateClockwise),
                                    ]
                                    .spacing(4)
                                    .align_y(Alignment::Center),
                                ]
                                .spacing(6),
                            );
                        }

                        if item.is_vector_graphic() {
                            let cur_style = item.graphic_line_style();
                            let cur_width = item.graphic_stroke_width();
                            let style_btn = |st: crate::model::GraphicLineStyle| {
                                button(text(app.language.tr(st.label())).size(10.5).font(UI))
                                    .style(if cur_style == st {
                                        theme::tool_active
                                    } else {
                                        theme::tool
                                    })
                                    .padding(Padding::from([4.0, 6.0]))
                                    .on_press(Message::SetItemGraphicLineStyle(st))
                            };
                            let width_btn = |label: &'static str, w: f32| {
                                button(text(label).size(10.5).font(MONO))
                                    .style(if (cur_width - w).abs() < 0.15 {
                                        theme::tool_active
                                    } else {
                                        theme::tool
                                    })
                                    .padding(Padding::from([3.0, 6.0]))
                                    .on_press(Message::SetItemGraphicStrokeWidth(w))
                            };
                            body_col = body_col.push(
                                column![
                                    text(app.language.tr("Estilo do Traço:"))
                                        .size(11)
                                        .color(t.text2),
                                    row![
                                        style_btn(crate::model::GraphicLineStyle::Solid),
                                        style_btn(crate::model::GraphicLineStyle::Dash),
                                    ]
                                    .spacing(4),
                                    row![
                                        style_btn(crate::model::GraphicLineStyle::Dot),
                                        style_btn(crate::model::GraphicLineStyle::DashDot),
                                    ]
                                    .spacing(4),
                                    row![
                                        text(app.language.tr("Espessura:")).size(11).color(t.text2),
                                        horizontal_space(),
                                        text(format!("{cur_width:.1} px"))
                                            .size(11)
                                            .font(MONO)
                                            .color(t.text),
                                    ]
                                    .align_y(Alignment::Center),
                                    row![
                                        width_btn("1.0", 1.0),
                                        width_btn("1.5", 1.5),
                                        width_btn("2.0", 2.0),
                                        width_btn("3.0", 3.0),
                                        button(text("-").size(11).font(MONO))
                                            .style(theme::tool)
                                            .padding(Padding::from([3.0, 7.0]))
                                            .on_press(Message::AdjustItemGraphicStrokeWidth(-0.5)),
                                        button(text("+").size(11).font(MONO))
                                            .style(theme::tool)
                                            .padding(Padding::from([3.0, 7.0]))
                                            .on_press(Message::AdjustItemGraphicStrokeWidth(0.5)),
                                    ]
                                    .spacing(4)
                                    .align_y(Alignment::Center),
                                ]
                                .spacing(5),
                            );
                        }

                        if matches!(item.tipo, 2..=5) {
                            let is_filled = item.graphic_has_fill();
                            let mut opts_row = row![button(
                                text(if is_filled {
                                    app.language.tr("Preenchimento: Sim")
                                } else {
                                    app.language.tr("Sem Preenchimento")
                                })
                                .size(10.5)
                                .font(UI),
                            )
                            .style(if is_filled {
                                theme::tool_active
                            } else {
                                theme::tool
                            })
                            .padding(Padding::from([4.0, 8.0]))
                            .on_press(Message::ToggleItemGraphicFill)]
                            .spacing(4)
                            .align_y(Alignment::Center);
                            if matches!(item.tipo, 2 | 4) {
                                let is_round = item.graphic_rounded_corners();
                                opts_row = opts_row.push(
                                    button(
                                        text(if is_round {
                                            app.language.tr("Arredondado")
                                        } else {
                                            app.language.tr("Canto Reto")
                                        })
                                        .size(10.5)
                                        .font(UI),
                                    )
                                    .style(if is_round {
                                        theme::tool_active
                                    } else {
                                        theme::tool
                                    })
                                    .padding(Padding::from([4.0, 8.0]))
                                    .on_press(Message::ToggleItemRectRounded),
                                );
                            }
                            body_col = body_col.push(opts_row);
                        }

                        let dim_summary = if item.tipo == 1 {
                            let len =
                                ((item.x2 - item.x1) as f32).hypot((item.y2 - item.y1) as f32);
                            format!(
                                "P1({},{}) -> P2({},{}) | L={len:.1}",
                                item.x1, item.y1, item.x2, item.y2
                            )
                        } else {
                            format!(
                                "({},{}) -> ({},{}) | {}x{}",
                                item.x1,
                                item.y1,
                                item.x2,
                                item.y2,
                                (item.x2 - item.x1).abs(),
                                (item.y2 - item.y1).abs()
                            )
                        };

                        body_col = body_col.push(
                            column![
                                text(dim_summary).size(11).font(MONO).color(t.text2),
                                button(
                                    row![
                                        crate::icons::view_icon(
                                            crate::icons::Icon::Palette,
                                            13,
                                            t.text
                                        ),
                                        text(app.language.tr("Alterar Cor...")).size(11.5).font(UI),
                                    ]
                                    .spacing(6)
                                    .align_y(Alignment::Center),
                                )
                                .style(theme::tool)
                                .padding(Padding::from([5.0, 10.0]))
                                .on_press(Message::ColorElement),
                            ]
                            .spacing(6),
                        );
                    } else if item.is_wire() {
                        let cur_th = if (1..=4).contains(&item.extra_int1) {
                            item.extra_int1
                        } else {
                            app.doc.settings.line_thickness.clamp(1, 4)
                        };
                        let mut th_row =
                            row![text(app.language.tr("Espessura:")).size(11).color(t.text2)]
                                .spacing(4);
                        for lvl in 1..=4 {
                            th_row = th_row.push(
                                button(text(format!("{lvl}px")).size(10.5))
                                    .style(if cur_th == lvl {
                                        theme::tool_active
                                    } else {
                                        theme::tool
                                    })
                                    .padding(Padding::from([2.0, 6.0]))
                                    .on_press(Message::SetWireThickness(lvl)),
                            );
                        }
                        body_col = body_col.push(
                            column![
                                text(app.language.tr("Numeração / Anilha:"))
                                    .size(11)
                                    .color(t.text2),
                                text_input(app.language.tr("Ex: 1, L1, N"), &item.tag)
                                    .id(iced::widget::text_input::Id::new(TAG_INPUT_ID))
                                    .on_input(Message::EditTag)
                                    .padding(Padding::from([5.0, 8.0]))
                                    .size(12)
                                    .style(theme::field),
                                checkbox(app.language.tr("Exibir no esquema"), item.show_tag == 1)
                                    .on_toggle(Message::ToggleShowTag)
                                    .text_size(11.5),
                                th_row.align_y(Alignment::Center),
                            ]
                            .spacing(5),
                        );
                        body_col = body_col.push(wire_color_rows(app, item));
                    } else if !item.is_wire() && !item.is_junction() {
                        // 1. Nome do Elemento (Tag)
                        body_col = body_col.push(
                            column![
                                text(app.language.tr("Nome:")).size(11).color(t.text2),
                                text_input(
                                    app.language.tr("Nome / Tag (ex: -KM1, -Q1)"),
                                    &item.tag
                                )
                                .id(iced::widget::text_input::Id::new(TAG_INPUT_ID))
                                .on_input(Message::EditTag)
                                .padding(Padding::from([5.0, 8.0]))
                                .size(12)
                                .style(theme::field),
                                checkbox(app.language.tr("Exibir no esquema"), item.show_tag == 1)
                                    .on_toggle(Message::ToggleShowTag)
                                    .text_size(11.5),
                            ]
                            .spacing(4),
                        );
                        if app.sim_running && matches!(item.tipo, 6005 | 6006) {
                            let item_id = item.id;
                            body_col = body_col.push(
                                button(
                                    text(app.language.tr("Testar disparo (T)"))
                                        .size(11)
                                        .font(UI),
                                )
                                .style(theme::danger)
                                .padding(Padding::from([4.0, 8.0]))
                                .on_press(Message::TriggerRcdTest(item_id)),
                            );
                        } else if app.sim_running && matches!(item.tipo, 9044 | 9045) {
                            let item_id = item.id;
                            body_col = body_col.push(
                                button(
                                    text(app.language.tr("Testar Sobretensão (POP)"))
                                        .size(11)
                                        .font(UI),
                                )
                                .style(theme::danger)
                                .padding(Padding::from([4.0, 8.0]))
                                .on_press(Message::TriggerPopOvervoltage(item_id)),
                            );
                        }

                        // Validação Inteligente da Tag: Verificação de Bobina e Anti-Duplicidade
                        let role = classify_apparatus_role(item.tipo);
                        if role.is_subordinate_contact() {
                            // Contato ou polo que necessita de aparelho pai (ex: bobina -KM1)
                            if let Some(parent) = find_parent_apparatus(&app.doc.items, item) {
                                let parent_name = find_symbol(parent.tipo)
                                    .map(|s| app.language.tr(s.name))
                                    .unwrap_or(app.language.tr("Aparelho"));
                                let p_page = app.active_page_index;
                                let p_id = parent.id;
                                body_col = body_col.push(
                                    row![
                                        crate::icons::view_icon(
                                            crate::icons::Icon::Check,
                                            12,
                                            t.success
                                        ),
                                        text(app.language.format(
                                            "Vinculado a '{}' ({})",
                                            &[&parent.tag, &parent_name]
                                        ))
                                        .size(10.5)
                                        .color(t.success),
                                        horizontal_space(),
                                        button(text(app.language.tr("Ir")).size(10.0).font(UI))
                                            .style(theme::tool)
                                            .padding(Padding::from([2.0, 6.0]))
                                            .on_press(Message::NavigateToElement {
                                                page_index: p_page,
                                                item_id: p_id,
                                            }),
                                    ]
                                    .spacing(4)
                                    .align_y(Alignment::Center),
                                );
                            } else {
                                let parent_display = app.language.tr(role.parent_display_name());
                                let mut alert_col = column![row![
                                    crate::icons::view_icon(
                                        crate::icons::Icon::Warning,
                                        12,
                                        t.amber
                                    ),
                                    text(app.language.format(
                                        "Contato sem bobina. Não foi encontrado {} com a TAG “{}”.",
                                        &[&parent_display, &item.tag]
                                    ))
                                    .size(10.5)
                                    .color(t.amber),
                                ]
                                .spacing(4)
                                .align_y(Alignment::Center),]
                                .spacing(4);

                                let available = list_available_parent_tags(&app.doc.items, role);
                                if !available.is_empty() {
                                    let mut link_row = row![text(app.language.tr("Vincular a:"))
                                        .size(10.5)
                                        .color(t.text2)]
                                    .spacing(4)
                                    .align_y(Alignment::Center);
                                    for p_tag in available {
                                        let p_tag_clone = p_tag.clone();
                                        link_row = link_row.push(
                                            button(text(p_tag).size(10.0).font(UI))
                                                .style(theme::tool)
                                                .padding(Padding::from([2.0, 5.0]))
                                                .on_press(Message::EditTag(p_tag_clone)),
                                        );
                                    }
                                    alert_col = alert_col.push(link_row);
                                }

                                body_col = body_col.push(
                                    container(alert_col)
                                        .padding(Padding::from([4.0, 6.0]))
                                        .style(theme::card),
                                );
                            }
                        } else if role.is_independent_apparatus() {
                            // Aparelho primário (Bobina, Disjuntor, Motor, Botão...)
                            if find_duplicate_apparatus(&app.doc.items, item) {
                                let prefix = extract_tag_prefix(&item.tag);
                                let suggested_tag =
                                    next_sequential_tag_for_role(&app.doc.items, role, prefix);
                                let suggested_tag_clone = suggested_tag.clone();
                                body_col = body_col.push(
                                    container(
                                        column![
                                            row![
                                                crate::icons::view_icon(
                                                    crate::icons::Icon::Warning,
                                                    12,
                                                    t.amber
                                                ),
                                                text(app.language.format("TAG duplicada. Outro aparelho principal já usa “{}”.", &[&item.tag]))
                                                .size(10.5)
                                                .color(t.amber),
                                            ]
                                            .spacing(4)
                                            .align_y(Alignment::Center),
                                            button(
                                                row![
                                                    crate::icons::view_icon(
                                                        crate::icons::Icon::Bolt,
                                                        12,
                                                        t.primary
                                                    ),
                                                    text(app.language.format("Renomear para {}", &[&suggested_tag]))
                                                        .size(10.5)
                                                        .font(UI),
                                                ]
                                                .spacing(4)
                                                .align_y(Alignment::Center)
                                            )
                                            .style(theme::tool_active)
                                            .padding(Padding::from([2.0, 6.0]))
                                            .on_press(Message::EditTag(suggested_tag_clone)),
                                        ]
                                        .spacing(4),
                                    )
                                    .padding(Padding::from([4.0, 6.0]))
                                    .style(theme::card),
                                );
                            } else {
                                let sub_contacts_count = app
                                    .doc
                                    .items
                                    .iter()
                                    .filter(|other| {
                                        other.id != item.id
                                            && other
                                                .tag
                                                .trim()
                                                .eq_ignore_ascii_case(item.tag.trim())
                                    })
                                    .count();
                                if sub_contacts_count > 0 {
                                    body_col = body_col.push(
                                        row![
                                            crate::icons::view_icon(
                                                crate::icons::Icon::Check,
                                                12,
                                                t.success
                                            ),
                                            text(app.language.format(
                                                "Contatos associados no esquema: {}",
                                                &[&sub_contacts_count]
                                            ))
                                            .size(10.5)
                                            .color(t.success),
                                        ]
                                        .spacing(4)
                                        .align_y(Alignment::Center),
                                    );
                                }
                            }
                        }

                        // 2. Função do Elemento
                        // Nas peças de fluidos o valor é um dado técnico, com campo próprio abaixo.
                        let value_is_technical = crate::sim::fluids::fluidsim_class_of(item)
                            .is_some_and(|c| crate::pneu::descricao_valor(&c, "").is_some());
                        let func_str = item.function.as_deref().unwrap_or(if value_is_technical {
                            ""
                        } else {
                            &item.value
                        });
                        body_col = body_col.push(
                            column![
                                text(app.language.tr("Função:")).size(11).color(t.text2),
                                text_input(
                                    app.language
                                        .tr("Função descritiva (ex: Alimentação Motor Principal)"),
                                    func_str,
                                )
                                .on_input(Message::EditFunction)
                                .padding(Padding::from([5.0, 8.0]))
                                .size(12)
                                .style(theme::field),
                                checkbox(
                                    app.language.tr("Exibir no esquema"),
                                    item.show_value == 1
                                )
                                .on_toggle(Message::ToggleShowValue)
                                .text_size(11.5),
                            ]
                            .spacing(4),
                        );

                        // 3. Padrões de Bobinas Especiais (IEC / EN 50012)
                        let is_coil_timer = is_coil_or_timer_apparatus(item);
                        if is_coil_timer {
                            body_col = body_col.push(horizontal_rule(1));
                            let pattern = CoilPattern::from_item(item);
                            let coil_options = CoilPattern::ALL;
                            let pick = crate::ui::widgets::localized_pick_list(
                                app.language,
                                coil_options,
                                pattern,
                                Message::SetCoilPattern,
                            )
                            .text_size(11.0)
                            .padding(Padding::from([3.0, 6.0]))
                            .width(Length::Fill);

                            let mut coil_box = column![
                                text(app.language.tr("Tipo de bobina (IEC / EN 50012)"))
                                    .size(11.5)
                                    .font(Font {
                                        weight: iced::font::Weight::Bold,
                                        ..UI
                                    }),
                                pick,
                            ]
                            .spacing(4);

                            if pattern != CoilPattern::Standard && pattern != CoilPattern::Latching
                            {
                                let base_preset = item.timer_base_value();
                                let base_str =
                                    crate::sim::timers::format_timer_seconds(base_preset);
                                let scale = item.timer_scale_multiplier();
                                let eff_sec = base_preset * scale.factor();
                                let eff_ms = (eff_sec * 1000.0).round() as u64;
                                let eff_sec_str = crate::sim::timers::format_timer_seconds(eff_sec);

                                let base_row = row![
                                    text(if pattern == CoilPattern::Cyclic {
                                        app.language.tr("Tempo Ligado (T_ON):")
                                    } else {
                                        app.language.tr("Tempo Base:")
                                    })
                                    .size(10.5)
                                    .color(t.text2),
                                    horizontal_space(),
                                    button(text("-").size(10.5).font(Font {
                                        weight: iced::font::Weight::Bold,
                                        ..UI
                                    }))
                                    .style(theme::tool)
                                    .padding(Padding::from([2.0, 6.0]))
                                    .on_press(Message::AdjustTimerPreset(-1.0)),
                                    text_input(app.language.tr("ex: 3"), &base_str)
                                        .on_input(Message::SetTimerBaseValue)
                                        .padding(Padding::from([2.0, 5.0]))
                                        .size(11.0)
                                        .width(55)
                                        .style(theme::field),
                                    button(text("+").size(10.5).font(Font {
                                        weight: iced::font::Weight::Bold,
                                        ..UI
                                    }))
                                    .style(theme::tool)
                                    .padding(Padding::from([2.0, 6.0]))
                                    .on_press(Message::AdjustTimerPreset(1.0)),
                                ]
                                .spacing(4)
                                .align_y(Alignment::Center);

                                let step_chips = row![
                                    text(app.language.tr("Passo:")).size(9.5).color(t.text2),
                                    button(text("-5s").size(9.0).font(UI))
                                        .style(theme::tool)
                                        .padding(Padding::from([1.0, 4.0]))
                                        .on_press(Message::AdjustTimerPreset(-5.0)),
                                    button(text("-0.5s").size(9.0).font(UI))
                                        .style(theme::tool)
                                        .padding(Padding::from([1.0, 4.0]))
                                        .on_press(Message::AdjustTimerPreset(-0.5)),
                                    button(text("+0.5s").size(9.0).font(UI))
                                        .style(theme::tool)
                                        .padding(Padding::from([1.0, 4.0]))
                                        .on_press(Message::AdjustTimerPreset(0.5)),
                                    button(text("+5s").size(9.0).font(UI))
                                        .style(theme::tool)
                                        .padding(Padding::from([1.0, 4.0]))
                                        .on_press(Message::AdjustTimerPreset(5.0)),
                                ]
                                .spacing(3)
                                .align_y(Alignment::Center);

                                let scale_options = TimerScaleMultiplier::ALL;
                                let scale_pick = crate::ui::widgets::localized_pick_list(
                                    app.language,
                                    scale_options,
                                    scale,
                                    Message::SetTimerScaleMultiplier,
                                )
                                .text_size(10.5)
                                .padding(Padding::from([2.0, 5.0]))
                                .width(Length::Fill);

                                let scale_box = column![
                                    text(app.language.tr("Escala Multiplicadora:"))
                                        .size(10.0)
                                        .color(t.text2),
                                    scale_pick,
                                ]
                                .spacing(2);

                                let eff_badge = container(
                                    row![
                                        text(if pattern == CoilPattern::Cyclic {
                                            app.language.tr("T_ON Efetivo:")
                                        } else {
                                            app.language.tr("Tempo Efetivo:")
                                        })
                                        .size(10.0)
                                        .color(t.text2),
                                        horizontal_space(),
                                        text(format!("{eff_sec_str} s ({eff_ms} ms)"))
                                            .size(11.0)
                                            .font(Font {
                                                weight: iced::font::Weight::Bold,
                                                ..MONO
                                            })
                                            .color(t.primary),
                                    ]
                                    .align_y(Alignment::Center),
                                )
                                .style(theme::card)
                                .padding(Padding::from([3.0, 6.0]))
                                .width(Length::Fill);

                                let presets_row1 = row![
                                    button(text("0.5s").size(9.0).font(UI))
                                        .style(theme::tool)
                                        .padding(Padding::from([1.0, 4.0]))
                                        .on_press(Message::ApplyTimerQuickPreset(0.5)),
                                    button(text("1s").size(9.0).font(UI))
                                        .style(theme::tool)
                                        .padding(Padding::from([1.0, 4.0]))
                                        .on_press(Message::ApplyTimerQuickPreset(1.0)),
                                    button(text("2s").size(9.0).font(UI))
                                        .style(theme::tool)
                                        .padding(Padding::from([1.0, 4.0]))
                                        .on_press(Message::ApplyTimerQuickPreset(2.0)),
                                    button(text("3s").size(9.0).font(UI))
                                        .style(theme::tool)
                                        .padding(Padding::from([1.0, 4.0]))
                                        .on_press(Message::ApplyTimerQuickPreset(3.0)),
                                ]
                                .spacing(3);

                                let presets_row2 = row![
                                    button(text("5s").size(9.0).font(UI))
                                        .style(theme::tool)
                                        .padding(Padding::from([1.0, 4.0]))
                                        .on_press(Message::ApplyTimerQuickPreset(5.0)),
                                    button(text("10s").size(9.0).font(UI))
                                        .style(theme::tool)
                                        .padding(Padding::from([1.0, 4.0]))
                                        .on_press(Message::ApplyTimerQuickPreset(10.0)),
                                    button(text("30s").size(9.0).font(UI))
                                        .style(theme::tool)
                                        .padding(Padding::from([1.0, 4.0]))
                                        .on_press(Message::ApplyTimerQuickPreset(30.0)),
                                    button(text("60s").size(9.0).font(UI))
                                        .style(theme::tool)
                                        .padding(Padding::from([1.0, 4.0]))
                                        .on_press(Message::ApplyTimerQuickPreset(60.0)),
                                ]
                                .spacing(3);

                                let presets_box = column![
                                    text(app.language.tr("Tempos predefinidos"))
                                        .size(10.0)
                                        .color(t.text2),
                                    presets_row1,
                                    presets_row2,
                                ]
                                .spacing(3);

                                let mut timer_ctrl_box = column![
                                    text(app.language.tr("Controle de Tempo:")).size(11.0).font(
                                        Font {
                                            weight: iced::font::Weight::Bold,
                                            ..UI
                                        }
                                    ),
                                    base_row,
                                    step_chips,
                                    scale_box,
                                    eff_badge,
                                    presets_box,
                                ]
                                .spacing(5);

                                // Se for temporizador cíclico, adiciona controles de T_OFF
                                if pattern == CoilPattern::Cyclic {
                                    let base_off = item.timer_off_base_value();
                                    let base_off_str =
                                        crate::sim::timers::format_timer_seconds(base_off);
                                    let scale_off = item.timer_off_scale_multiplier();
                                    let eff_off_sec = base_off * scale_off.factor();
                                    let eff_off_ms = (eff_off_sec * 1000.0).round() as u64;
                                    let eff_off_sec_str =
                                        crate::sim::timers::format_timer_seconds(eff_off_sec);

                                    let off_base_row = row![
                                        text(app.language.tr("Tempo Desligado (T_OFF):"))
                                            .size(10.5)
                                            .color(t.text2),
                                        horizontal_space(),
                                        button(text("-").size(10.5).font(Font {
                                            weight: iced::font::Weight::Bold,
                                            ..UI
                                        }))
                                        .style(theme::tool)
                                        .padding(Padding::from([2.0, 6.0]))
                                        .on_press(Message::AdjustTimerCyclicOff(-1.0)),
                                        text_input(app.language.tr("ex: 1"), &base_off_str)
                                            .on_input(Message::SetTimerCyclicOffBaseValue)
                                            .padding(Padding::from([2.0, 5.0]))
                                            .size(11.0)
                                            .width(55)
                                            .style(theme::field),
                                        button(text("+").size(10.5).font(Font {
                                            weight: iced::font::Weight::Bold,
                                            ..UI
                                        }))
                                        .style(theme::tool)
                                        .padding(Padding::from([2.0, 6.0]))
                                        .on_press(Message::AdjustTimerCyclicOff(1.0)),
                                    ]
                                    .spacing(4)
                                    .align_y(Alignment::Center);

                                    let scale_off_pick = crate::ui::widgets::localized_pick_list(
                                        app.language,
                                        scale_options,
                                        scale_off,
                                        Message::SetTimerCyclicOffMultiplier,
                                    )
                                    .text_size(10.5)
                                    .padding(Padding::from([2.0, 5.0]))
                                    .width(Length::Fill);

                                    let eff_off_badge = container(
                                        row![
                                            text(app.language.tr("T_OFF Efetivo:"))
                                                .size(10.0)
                                                .color(t.text2),
                                            horizontal_space(),
                                            text(format!("{eff_off_sec_str} s ({eff_off_ms} ms)"))
                                                .size(11.0)
                                                .font(Font {
                                                    weight: iced::font::Weight::Bold,
                                                    ..MONO
                                                })
                                                .color(t.primary),
                                        ]
                                        .align_y(Alignment::Center),
                                    )
                                    .style(theme::card)
                                    .padding(Padding::from([3.0, 6.0]))
                                    .width(Length::Fill);

                                    let period = (eff_sec + eff_off_sec).max(0.01);
                                    let freq = 1.0 / period;
                                    let duty = (eff_sec / period) * 100.0;

                                    let cyclic_summary = container(
                                        text(app.language.format(
                                            "Ciclo T={} s · f={} Hz · D={}%",
                                            &[
                                                &format_args!("{:.1}", period),
                                                &format_args!("{:.2}", freq),
                                                &format_args!("{:.0}", duty),
                                            ],
                                        ))
                                        .size(9.5)
                                        .font(MONO)
                                        .color(t.text2),
                                    )
                                    .style(theme::card)
                                    .padding(Padding::from([2.0, 5.0]))
                                    .width(Length::Fill);

                                    timer_ctrl_box = timer_ctrl_box.push(horizontal_rule(1)).push(
                                        column![
                                            off_base_row,
                                            scale_off_pick,
                                            eff_off_badge,
                                            cyclic_summary,
                                        ]
                                        .spacing(3),
                                    );
                                }

                                // Monitoramento ao vivo durante a simulação
                                if app.sim_running {
                                    let sim_st = app.doc.sim.get(item.id);
                                    let preset_ms = crate::sim::timers::timer_preset_ms(
                                        &item.pins,
                                        &item.value,
                                    );
                                    let elapsed_ms = sim_st.timer_elapsed_ms;
                                    let elapsed_sec = elapsed_ms as f64 / 1000.0;
                                    let eff_preset_sec = preset_ms as f64 / 1000.0;

                                    let (status_text, status_color, pct) = if pattern
                                        == CoilPattern::Cyclic
                                    {
                                        let off_preset_ms =
                                            crate::sim::timers::timer_off_preset_ms(&item.pins);
                                        let total_cycle_ms =
                                            preset_ms.saturating_add(off_preset_ms).max(100);
                                        let phase_str = if sim_st.timer_phase == 0 {
                                            app.language.tr("T_ON (Pulso)")
                                        } else {
                                            app.language.tr("T_OFF (Pausa)")
                                        };
                                        if !sim_st.active {
                                            (
                                                app.language
                                                    .tr("Em Repouso / Desenergizado")
                                                    .to_string(),
                                                t.text2,
                                                0.0,
                                            )
                                        } else {
                                            let cur = (elapsed_ms % total_cycle_ms) as f64 / 1000.0;
                                            let phase_dur = if sim_st.timer_phase == 0 {
                                                eff_preset_sec
                                            } else {
                                                off_preset_ms as f64 / 1000.0
                                            };
                                            let phase_pct =
                                                (cur / phase_dur.max(0.1)).clamp(0.0, 1.0);
                                            (
                                                format!("{phase_str}: {cur:.1}s / {phase_dur:.1}s"),
                                                t.amber,
                                                phase_pct,
                                            )
                                        }
                                    } else if !sim_st.active {
                                        (
                                            app.language
                                                .tr("Em Repouso / Desenergizado")
                                                .to_string(),
                                            t.text2,
                                            0.0,
                                        )
                                    } else if elapsed_ms >= preset_ms {
                                        (
                                            app.language.tr("Disparado / Concluído").to_string(),
                                            t.success,
                                            1.0,
                                        )
                                    } else {
                                        let frac = (elapsed_ms as f64 / preset_ms.max(1) as f64)
                                            .clamp(0.0, 1.0);
                                        (
                                            app.language.format(
                                                "Tempo decorrido: {} s / {} s",
                                                &[
                                                    &format_args!("{:.1}", elapsed_sec),
                                                    &format_args!("{:.1}", eff_preset_sec),
                                                ],
                                            ),
                                            t.amber,
                                            frac,
                                        )
                                    };

                                    let bar_total_w = 190.0;
                                    let bar_filled_w = ((bar_total_w * pct as f32)
                                        .max(if pct > 0.0 { 3.0 } else { 0.0 }))
                                    .min(bar_total_w);

                                    let sim_monitor_box = column![
                                        horizontal_rule(1),
                                        row![
                                            text(app.language.tr("Monitoramento em tempo real"))
                                                .size(10.5)
                                                .font(Font {
                                                    weight: iced::font::Weight::Bold,
                                                    ..UI
                                                }),
                                            horizontal_space(),
                                            text(format!("{:.0}%", pct * 100.0))
                                                .size(10.5)
                                                .font(MONO)
                                                .color(status_color),
                                        ]
                                        .align_y(Alignment::Center),
                                        text(status_text).size(10.0).color(status_color),
                                        container(row![
                                            container(Space::with_width(Length::Fixed(
                                                bar_filled_w
                                            )))
                                            .height(Length::Fixed(6.0))
                                            .style(
                                                move |_| iced::widget::container::Style {
                                                    background: Some(iced::Background::Color(
                                                        status_color
                                                    )),
                                                    border: iced::border::rounded(3.0),
                                                    ..Default::default()
                                                }
                                            ),
                                            Space::with_width(Length::Fill),
                                        ])
                                        .width(Length::Fixed(bar_total_w))
                                        .height(Length::Fixed(6.0))
                                        .style(
                                            move |_| iced::widget::container::Style {
                                                background: Some(iced::Background::Color(t.border)),
                                                border: iced::border::rounded(3.0),
                                                ..Default::default()
                                            }
                                        ),
                                        row![button(
                                            text(app.language.tr("Reiniciar Temporizador"))
                                                .size(9.0)
                                                .font(UI)
                                        )
                                        .style(theme::tool)
                                        .padding(Padding::from([2.0, 5.0]))
                                        .on_press(Message::ResetTimerSimulation(item.id)),]
                                    ]
                                    .spacing(3);

                                    timer_ctrl_box = timer_ctrl_box.push(sim_monitor_box);
                                }

                                coil_box = coil_box.push(timer_ctrl_box);
                            }

                            coil_box = coil_box.push(
                                row![
                                    text(app.language.tr("Bornes predefinidos"))
                                        .size(10.0)
                                        .color(t.text2),
                                    button(text("A1-A2 (IEC)").size(9.5).font(UI))
                                        .style(theme::tool)
                                        .padding(Padding::from([2.0, 5.0]))
                                        .on_press(Message::ApplyIecNumberingPreset("coil")),
                                ]
                                .spacing(4)
                                .align_y(Alignment::Center),
                            );

                            body_col = body_col.push(
                                container(coil_box)
                                    .style(theme::card)
                                    .padding(Padding::from([6.0, 8.0]))
                                    .width(Length::Fill),
                            );
                        } else if matches!(item.tipo, 7500..=7600) {
                            let mode = crate::sim::actuators::DetectorWiringMode::from_item(item);
                            let mut det_box = column![text(app.language.tr("Sensor industrial"))
                                .size(11.5)
                                .font(Font {
                                    weight: iced::font::Weight::Bold,
                                    ..UI
                                })]
                            .spacing(4);

                            if matches!(item.tipo, 7594 | 7600) {
                                det_box = det_box.push(
                                    text(app.language.tr("Saída fixa: 2 Fios (contato série 1-2)"))
                                        .size(10.5)
                                        .color(t.text2),
                                );
                            } else if item.tipo == 7551 {
                                det_box = det_box.push(
                                    text(app.language.tr("Barreira Óptica: Emissor TX (+/-)"))
                                        .size(10.5)
                                        .color(t.text2),
                                );
                            } else {
                                let mode_row = row![
                                    button(text(app.language.tr("PNP (3 fios +)")).size(10.0).font(UI))
                                        .style(if mode == crate::sim::actuators::DetectorWiringMode::Pnp {
                                            theme::primary
                                        } else {
                                            theme::tool
                                        })
                                        .padding(Padding::from([3.0, 6.0]))
                                        .on_press(Message::SetDetectorMode(0)),
                                    button(text(app.language.tr("NPN (3 fios -)")).size(10.0).font(UI))
                                        .style(if mode == crate::sim::actuators::DetectorWiringMode::Npn {
                                            theme::primary
                                        } else {
                                            theme::tool
                                        })
                                        .padding(Padding::from([3.0, 6.0]))
                                        .on_press(Message::SetDetectorMode(1)),
                                    button(text(app.language.tr("2 Fios")).size(10.0).font(UI))
                                        .style(if mode == crate::sim::actuators::DetectorWiringMode::TwoWire {
                                            theme::primary
                                        } else {
                                            theme::tool
                                        })
                                        .padding(Padding::from([3.0, 6.0]))
                                        .on_press(Message::SetDetectorMode(2)),
                                ]
                                .spacing(4);
                                det_box = det_box.push(mode_row);
                            }

                            if app.sim_running {
                                let sim_st = app.doc.sim.get(item.id);
                                let trig_txt = if sim_st.sensor_triggered {
                                    app.language.tr("Alvo/Sinal: DETECTADO")
                                } else {
                                    app.language.tr("Alvo/Sinal: Livre")
                                };
                                let out_txt = if sim_st.active {
                                    app.language.tr("Saída Q: CONDUZINDO")
                                } else {
                                    app.language.tr("Saída Q: Desligada")
                                };
                                det_box = det_box.push(
                                    text(format!("{trig_txt} | {out_txt}"))
                                        .size(10.5)
                                        .font(MONO)
                                        .color(if sim_st.sensor_triggered {
                                            t.success
                                        } else {
                                            t.text2
                                        }),
                                );
                            }

                            body_col = body_col.push(
                                container(det_box)
                                    .style(theme::card)
                                    .padding(Padding::from([6.0, 8.0]))
                                    .width(Length::Fill),
                            );
                        } else if matches!(item.tipo, 10500..=10509 | 10550) {
                            let cfg = crate::io::parse_native_actuator_config(item);
                            let motor = item.tipo == 10509;
                            let mut act_box = column![text(if motor {
                                app.language.tr("Motor Pneumático Reversível")
                            } else if item.tipo == 10550 {
                                app.language.tr("Atuador linear elétrico")
                            } else {
                                app.language.tr("Atuador pneumático")
                            })
                            .size(11.5)
                            .font(Font {
                                weight: iced::font::Weight::Bold,
                                ..UI
                            })]
                            .spacing(5);

                            if item.tipo != 10550 {
                                let mut row1 = row![].spacing(4);
                                for vt in [
                                    crate::io::NativeValveType::Valve32,
                                    crate::io::NativeValveType::Valve42,
                                    crate::io::NativeValveType::Valve52Mono,
                                    crate::io::NativeValveType::Valve52Bi,
                                ] {
                                    let active_v = cfg.valve_type == vt;
                                    row1 = row1.push(
                                        button(text(vt.as_code()).size(10.0).font(UI))
                                            .style(if active_v {
                                                theme::primary
                                            } else {
                                                theme::tool
                                            })
                                            .padding(Padding::from([3.0, 6.0]))
                                            .on_press(Message::SetActuatorValveType(
                                                vt.as_code().to_string(),
                                            )),
                                    );
                                }
                                let mut row2 = row![].spacing(4);
                                for vt in [
                                    crate::io::NativeValveType::Valve53Closed,
                                    crate::io::NativeValveType::Valve53Exhaust,
                                    crate::io::NativeValveType::Direct,
                                ] {
                                    let active_v = cfg.valve_type == vt;
                                    row2 = row2.push(
                                        button(text(vt.as_code()).size(10.0).font(UI))
                                            .style(if active_v {
                                                theme::primary
                                            } else {
                                                theme::tool
                                            })
                                            .padding(Padding::from([3.0, 6.0]))
                                            .on_press(Message::SetActuatorValveType(
                                                vt.as_code().to_string(),
                                            )),
                                    );
                                }
                                act_box = act_box
                                    .push(
                                        text(app.language.format(
                                            "Válvula: {}",
                                            &[&app.language.tr(cfg.valve_type.label())],
                                        ))
                                        .size(10.5)
                                        .color(t.text2),
                                    )
                                    .push(row1)
                                    .push(row2);
                            }

                            let (vel1, vel2) = if motor {
                                ("CW {}%", "CCW {}%")
                            } else {
                                ("Vel. Avanço: {}%", "Recuo: {}%")
                            };
                            act_box = act_box.push(
                                row![
                                    text(app.language.format(vel1, &[&cfg.advance_speed_pct]))
                                        .size(10.5)
                                        .color(t.text2),
                                    button(text("-10").size(9.5).font(UI))
                                        .style(theme::tool)
                                        .padding(Padding::from([2.0, 5.0]))
                                        .on_press(Message::AdjustActuatorSpeeds(-10, 0)),
                                    button(text("+10").size(9.5).font(UI))
                                        .style(theme::tool)
                                        .padding(Padding::from([2.0, 5.0]))
                                        .on_press(Message::AdjustActuatorSpeeds(10, 0)),
                                    horizontal_space(),
                                    text(app.language.format(vel2, &[&cfg.retract_speed_pct]))
                                        .size(10.5)
                                        .color(t.text2),
                                    button(text("-10").size(9.5).font(UI))
                                        .style(theme::tool)
                                        .padding(Padding::from([2.0, 5.0]))
                                        .on_press(Message::AdjustActuatorSpeeds(0, -10)),
                                    button(text("+10").size(9.5).font(UI))
                                        .style(theme::tool)
                                        .padding(Padding::from([2.0, 5.0]))
                                        .on_press(Message::AdjustActuatorSpeeds(0, 10)),
                                ]
                                .spacing(3)
                                .align_y(Alignment::Center),
                            );

                            let y1_cur = cfg.coil_advance_tag.clone();
                            let y2_cur = cfg.coil_retract_tag.clone();
                            let fc0_cur = cfg.fc_retracted_tag.clone();
                            let fc1_cur = cfg.fc_extended_tag.clone();
                            let y2_for_y1 = y2_cur.clone();
                            let y1_for_y2 = y1_cur.clone();
                            let fc1_for_fc0 = fc1_cur.clone();
                            let fc0_for_fc1 = fc0_cur.clone();

                            act_box = act_box
                                .push(
                                    row![
                                        text(app.language.tr("Sol. Y1:")).size(10.0).color(t.text2),
                                        text_input("-Y1", &y1_cur)
                                            .on_input(move |v| Message::SetActuatorCoilTags(
                                                v,
                                                y2_for_y1.clone()
                                            ))
                                            .padding(Padding::from([2.0, 5.0]))
                                            .size(10.5)
                                            .style(theme::field),
                                        text("Y2:").size(10.0).color(t.text2),
                                        text_input("-Y2", &y2_cur)
                                            .on_input(move |v| Message::SetActuatorCoilTags(
                                                y1_for_y2.clone(),
                                                v
                                            ))
                                            .padding(Padding::from([2.0, 5.0]))
                                            .size(10.5)
                                            .style(theme::field),
                                    ]
                                    .spacing(4)
                                    .align_y(Alignment::Center),
                                )
                                .push(
                                    row![
                                        text(app.language.tr(if motor {
                                            "Início da volta"
                                        } else {
                                            "FC Recuado:"
                                        }))
                                        .size(10.0)
                                        .color(t.text2),
                                        text_input("-S1", &fc0_cur)
                                            .on_input(move |v| Message::SetActuatorLimitTags(
                                                v,
                                                fc1_for_fc0.clone()
                                            ))
                                            .padding(Padding::from([2.0, 5.0]))
                                            .size(10.5)
                                            .style(theme::field),
                                        text(app.language.tr(if motor {
                                            "Fim da volta"
                                        } else {
                                            "Avançado:"
                                        }))
                                        .size(10.0)
                                        .color(t.text2),
                                        text_input("-S2", &fc1_cur)
                                            .on_input(move |v| Message::SetActuatorLimitTags(
                                                fc0_for_fc1.clone(),
                                                v
                                            ))
                                            .padding(Padding::from([2.0, 5.0]))
                                            .size(10.5)
                                            .style(theme::field),
                                    ]
                                    .spacing(4)
                                    .align_y(Alignment::Center),
                                );

                            if app.sim_running && motor {
                                let st = app.doc.sim.get(item.id);
                                let sentido = match st.motor_dir {
                                    1 => app.language.tr("Sentido horário"),
                                    -1 => app.language.tr("Sentido anti-horário"),
                                    _ => app.language.tr("parado"),
                                };
                                let graus = st.stepper_angle_tenths as f32 / 10.0;
                                act_box = act_box.push(
                                    text(format!("{graus:.0}° · {sentido}"))
                                        .size(10.5)
                                        .font(MONO)
                                        .color(t.primary),
                                );
                            } else if app.sim_running {
                                let sim_st = app.doc.sim.get(item.id);
                                let pct = sim_st.actuator_pos_permille as f32 / 10.0;
                                let extra = if sim_st.vacuum_active {
                                    app.language.tr(" · VÁCUO ATIVO")
                                } else if sim_st.motor_dir > 0 {
                                    app.language.tr(" · Avançando")
                                } else if sim_st.motor_dir < 0 {
                                    app.language.tr(" · Recuando")
                                } else {
                                    ""
                                };
                                act_box = act_box.push(
                                    text(app.language.format(
                                        "Curso: {}%{}",
                                        &[&format_args!("{:.0}", pct), &extra],
                                    ))
                                    .size(10.5)
                                    .font(MONO)
                                    .color(t.primary),
                                );
                            }

                            body_col = body_col.push(
                                container(act_box)
                                    .style(theme::card)
                                    .padding(Padding::from([6.0, 8.0]))
                                    .width(Length::Fill),
                            );
                        } else if item.is_pneumatic_air_source() {
                            let p_unit = item.pneu_pressure_unit();
                            let p_val_str = if item.pins[2].trim().is_empty() {
                                p_unit.format_value(p_unit.default_value())
                            } else {
                                item.pins[2].clone()
                            };
                            let p_step = p_unit.step();
                            let p_mpa = item.pneu_pressure_mpa();

                            let f_unit = item.pneu_flow_unit();
                            let f_val_str = if item.pins[4].trim().is_empty() {
                                f_unit.format_value(f_unit.default_value())
                            } else {
                                item.pins[4].clone()
                            };
                            let f_step = f_unit.step();
                            let f_lmin = item.pneu_flow_lmin();

                            let pneu_source_box = column![
                                text(
                                    app.language
                                        .tr("Fonte de Ar Comprimido (ISO 1219 / FluidSIM):")
                                )
                                .size(11.5)
                                .font(Font {
                                    weight: iced::font::Weight::Bold,
                                    ..UI
                                }),
                                column![
                                    text(app.language.format(
                                        "Pressão de trabalho (0–{} {})",
                                        &[
                                            &format_args!("{:.0}", p_unit.max_value()),
                                            &p_unit.as_code()
                                        ]
                                    ))
                                    .size(10.5)
                                    .color(t.text2),
                                    row![
                                        button(text("-").size(11.0).font(MONO))
                                            .style(theme::tool)
                                            .padding(Padding::from([3.0, 7.0]))
                                            .on_press(Message::AdjustPneuPressure(-p_step)),
                                        text_input("0.60", &p_val_str)
                                            .on_input(Message::SetPneuPressureValue)
                                            .padding(Padding::from([4.0, 6.0]))
                                            .size(11.0)
                                            .font(MONO)
                                            .width(Length::Fixed(70.0))
                                            .style(theme::field),
                                        button(text("+").size(11.0).font(MONO))
                                            .style(theme::tool)
                                            .padding(Padding::from([3.0, 7.0]))
                                            .on_press(Message::AdjustPneuPressure(p_step)),
                                        pick_list(
                                            &crate::model::PneuPressureUnit::ALL[..],
                                            Some(p_unit),
                                            Message::SetPneuPressureUnit,
                                        )
                                        .text_size(10.5)
                                        .padding(Padding::from([3.0, 6.0]))
                                        .width(Length::Fill),
                                    ]
                                    .spacing(4)
                                    .align_y(Alignment::Center),
                                    text(app.language.format(
                                        "Efetiva: {} MPa ({} bar / {} PSI)",
                                        &[
                                            &format_args!("{:.2}", p_mpa),
                                            &format_args!("{:.1}", p_mpa * 10.0),
                                            &format_args!("{:.1}", p_mpa * 147.0)
                                        ]
                                    ))
                                    .size(9.5)
                                    .font(MONO)
                                    .color(t.amber),
                                ]
                                .spacing(3),
                                horizontal_rule(1),
                                column![
                                    text(app.language.format(
                                        "Vazão máxima (0–{} {})",
                                        &[
                                            &format_args!("{:.0}", f_unit.max_value()),
                                            &f_unit.as_code()
                                        ]
                                    ))
                                    .size(10.5)
                                    .color(t.text2),
                                    row![
                                        button(text("-").size(11.0).font(MONO))
                                            .style(theme::tool)
                                            .padding(Padding::from([3.0, 7.0]))
                                            .on_press(Message::AdjustPneuFlow(-f_step)),
                                        text_input("1000", &f_val_str)
                                            .on_input(Message::SetPneuFlowValue)
                                            .padding(Padding::from([4.0, 6.0]))
                                            .size(11.0)
                                            .font(MONO)
                                            .width(Length::Fixed(70.0))
                                            .style(theme::field),
                                        button(text("+").size(11.0).font(MONO))
                                            .style(theme::tool)
                                            .padding(Padding::from([3.0, 7.0]))
                                            .on_press(Message::AdjustPneuFlow(f_step)),
                                        pick_list(
                                            &crate::model::PneuFlowUnit::ALL[..],
                                            Some(f_unit),
                                            Message::SetPneuFlowUnit,
                                        )
                                        .text_size(10.5)
                                        .padding(Padding::from([3.0, 6.0]))
                                        .width(Length::Fill),
                                    ]
                                    .spacing(4)
                                    .align_y(Alignment::Center),
                                    text(app.language.format(
                                        "Vazão efetiva: {} L/min",
                                        &[&format_args!("{:.0}", f_lmin)]
                                    ))
                                    .size(9.5)
                                    .font(MONO)
                                    .color(t.amber),
                                ]
                                .spacing(3),
                            ]
                            .spacing(6);

                            body_col = body_col.push(
                                container(pneu_source_box)
                                    .style(theme::card)
                                    .padding(Padding::from([6.0, 8.0]))
                                    .width(Length::Fill),
                            );
                        } else if let Some(card) = fluid_part_fields(app, item) {
                            body_col = body_col.push(card);
                        } else if !item.is_lamp_or_signaling() && !is_terminal_item(item) {
                            // Valor / Referência técnica para outros aparelhos (motores, disjuntores, etc.)
                            body_col = body_col.push(
                                column![
                                    text(app.language.tr("Valor Técnico / Referência:"))
                                        .size(11)
                                        .color(t.text2),
                                    text_input(app.language.tr("Valor"), &item.value)
                                        .on_input(Message::EditValue)
                                        .padding(Padding::from([5.0, 8.0]))
                                        .size(12)
                                        .style(theme::field),
                                ]
                                .spacing(4),
                            );
                        }

                        // 4. Sinalizadores Luminosos e Pulsantes (IEC / EN 60073)
                        let is_lamp = item.is_lamp_or_signaling();
                        if is_lamp {
                            body_col = body_col.push(horizontal_rule(1));
                            let mut lamp_box = column![text(
                                app.language.tr("Sinalizador Luminoso (IEC / EN 60073):")
                            )
                            .size(11.5)
                            .font(Font {
                                weight: iced::font::Weight::Bold,
                                ..UI
                            }),]
                            .spacing(4);

                            let color_btn = |code: i32| {
                                let is_sel = item.color == code;
                                button(
                                    container(Space::new(16, 16))
                                        .style(theme::wire_swatch(t.lamp_color(code), is_sel)),
                                )
                                .style(theme::tool)
                                .padding(2)
                                .on_press(Message::SetLampColor(code))
                            };

                            let colors_row = row![
                                color_btn(1),
                                color_btn(2),
                                color_btn(3),
                                color_btn(4),
                                color_btn(0),
                                color_btn(5),
                            ]
                            .spacing(3);

                            lamp_box = lamp_box.push(colors_row);

                            let is_pulsing = item.extra_int1 == 1;
                            lamp_box = lamp_box.push(
                                checkbox(
                                    app.language.tr("Sinalizador Pulsante (Intermitente)"),
                                    is_pulsing,
                                )
                                .on_toggle(Message::TogglePulsingSignaling)
                                .text_size(11.0),
                            );

                            if is_pulsing {
                                lamp_box = lamp_box.push(
                                    row![
                                        text(app.language.tr("Tempo de Pulso (s):"))
                                            .size(11.0)
                                            .color(t.text2),
                                        text_input(app.language.tr("ex: 0.5"), &item.value)
                                            .on_input(Message::SetPulseDuration)
                                            .padding(Padding::from([3.0, 6.0]))
                                            .size(11.5)
                                            .width(80)
                                            .style(theme::field),
                                    ]
                                    .spacing(6)
                                    .align_y(Alignment::Center),
                                );
                            }

                            lamp_box = lamp_box.push(
                                row![
                                    text(app.language.tr("Bornes predefinidos"))
                                        .size(10.0)
                                        .color(t.text2),
                                    button(text("X1-X2 (IEC)").size(9.5).font(UI))
                                        .style(theme::tool)
                                        .padding(Padding::from([2.0, 5.0]))
                                        .on_press(Message::ApplyIecNumberingPreset("lamp")),
                                ]
                                .spacing(4)
                                .align_y(Alignment::Center),
                            );

                            body_col = body_col.push(
                                container(lamp_box)
                                    .style(theme::card)
                                    .padding(Padding::from([6.0, 8.0]))
                                    .width(Length::Fill),
                            );
                        }

                        // 5. Borne N (Identificação estruturada IEC 60947-1 e IEC 81346)
                        let fluid_pins = crate::pneu::svg_editaveis::bornes_editaveis(item);
                        let has_pins = if let Some(sym) = find_symbol(item.tipo) {
                            !sym.pins.is_empty()
                        } else if !fluid_pins.is_empty() {
                            true
                        } else if let Some(id_or_slug) = item.symbol_id_or_slug() {
                            crate::canonical::global_dictionary()
                                .and_then(|dict| dict.get(id_or_slug))
                                .map(|el| !el.terminals.is_empty())
                                .unwrap_or(false)
                        } else {
                            false
                        };

                        if has_pins {
                            body_col = body_col.push(horizontal_rule(1));
                            body_col = body_col.push(
                                text(
                                    app.language
                                        .tr("Numeração dos Bornes (IEC 60947-1 / IEC 81346):"),
                                )
                                .size(12)
                                .font(Font {
                                    weight: iced::font::Weight::Semibold,
                                    ..UI
                                }),
                            );

                            // Pressostatos e conversores de fluidos: só os bornes elétricos.
                            for &(p_idx, default_label) in &fluid_pins {
                                let current_pin_val =
                                    item.pins.get(p_idx).cloned().unwrap_or_default();
                                body_col = body_col.push(
                                    row![
                                        text(app.language.format("Borne {}:", &[&(p_idx + 1)]))
                                            .size(11)
                                            .font(MONO)
                                            .width(Length::Fixed(65.0)),
                                        text_input(default_label, &current_pin_val)
                                            .on_input(move |v| Message::EditPin(p_idx, v))
                                            .padding(Padding::from([3.0, 6.0]))
                                            .size(11.5)
                                            .style(theme::field),
                                    ]
                                    .spacing(6)
                                    .align_y(Alignment::Center),
                                );
                            }

                            if let Some(sym) = find_symbol(item.tipo) {
                                for (p_idx, p_def) in
                                    sym.pins.iter().enumerate().take(sym.named_pins())
                                {
                                    let current_pin_val =
                                        item.pins.get(p_idx).cloned().unwrap_or_default();
                                    body_col = body_col.push(
                                        row![
                                            text(app.language.format("Borne {}:", &[&(p_idx + 1)]))
                                                .size(11)
                                                .font(MONO)
                                                .width(Length::Fixed(65.0)),
                                            text_input(p_def.default_label, &current_pin_val)
                                                .on_input(move |v| Message::EditPin(p_idx, v))
                                                .padding(Padding::from([3.0, 6.0]))
                                                .size(11.5)
                                                .style(theme::field),
                                        ]
                                        .spacing(6)
                                        .align_y(Alignment::Center),
                                    );
                                }

                                // Circuitos de Potência (Força - IEC 60947-1): Presets e regras
                                if is_power_apparatus(item) {
                                    let power_box = column![
                                        text(app.language.tr("Circuitos de Potência (Força - IEC 60947-1):"))
                                            .size(11.0)
                                            .font(Font {
                                                weight: iced::font::Weight::Bold,
                                                ..UI
                                            })
                                            .color(t.primary),
                                        text(app.language.tr("• Ímpares (1, 3, 5 / L1, L2, L3): Entrada de alimentação\n• Pares (2, 4, 6 / T1, T2, T3): Saída para carga/motor"))
                                            .size(10.0)
                                            .color(t.text2),
                                        row![
                                            text(app.language.tr("Predefinições")).size(10.0).color(t.text2),
                                            button(text("1-2, 3-4, 5-6").size(9.5).font(UI))
                                                .style(theme::tool)
                                                .padding(Padding::from([2.0, 5.0]))
                                                .on_press(Message::ApplyIecNumberingPreset("power_3p")),
                                            button(text("L1-T1, L2-T2, L3-T3").size(9.5).font(UI))
                                                .style(theme::tool)
                                                .padding(Padding::from([2.0, 5.0]))
                                                .on_press(Message::ApplyIecNumberingPreset("power_3p_phases")),
                                            button(text("1-2").size(9.5).font(UI))
                                                .style(theme::tool)
                                                .padding(Padding::from([2.0, 5.0]))
                                                .on_press(Message::ApplyIecNumberingPreset("power_1p")),
                                            button(text("L1-T1").size(9.5).font(UI))
                                                .style(theme::tool)
                                                .padding(Padding::from([2.0, 5.0]))
                                                .on_press(Message::ApplyIecNumberingPreset("power_1p_phases")),
                                        ]
                                        .spacing(4)
                                        .align_y(Alignment::Center),
                                    ]
                                    .spacing(4);

                                    body_col = body_col.push(
                                        container(power_box)
                                            .style(theme::card)
                                            .padding(Padding::from([5.0, 7.0]))
                                            .width(Length::Fill),
                                    );
                                }

                                // Dropdown sequencial inteligente IEC 60947 (1 a 9) para Contatos de Comando
                                if let Some(kind) = detect_contact_kind(item.tipo, &sym.pins) {
                                    let occupied = find_occupied_sequences_for_tag(
                                        &app.doc.items,
                                        &item.tag,
                                        Some(item.id),
                                    );
                                    let current_seq = detect_current_sequence(&item.pins, kind);
                                    let suggested_digit =
                                        (1..=9).find(|d| !occupied.contains(d)).unwrap_or(1);

                                    let mut options = Vec::with_capacity(9);
                                    for d in 1..=9 {
                                        let in_use = occupied.contains(&d);
                                        let is_sug = !in_use && d == suggested_digit;
                                        let preview = kind.generate_pins(d).join("-");
                                        let label = if in_use {
                                            app.language.format(
                                                "Sequência {} * ({} em uso)",
                                                &[&d, &preview],
                                            )
                                        } else if is_sug {
                                            app.language.format(
                                                "Sequência {} ({} sugerido)",
                                                &[&d, &preview],
                                            )
                                        } else {
                                            app.language
                                                .format("Sequência {} ({})", &[&d, &preview])
                                        };
                                        options.push(PinSequenceOption {
                                            digit: d,
                                            in_use,
                                            is_suggested: is_sug,
                                            label,
                                        });
                                    }

                                    let selected_opt = current_seq.and_then(|s| {
                                        options.iter().find(|o| o.digit == s).cloned()
                                    });

                                    let seq_pick = pick_list(options, selected_opt, |opt| {
                                        Message::SelectPinSequence(opt.digit)
                                    })
                                    .text_size(11.0)
                                    .padding(Padding::from([3.0, 6.0]))
                                    .width(Length::Fill);

                                    let mut cmd_box = column![
                                        text(app.language.tr("Circuitos de Comando (Contatos - IEC 60947-1):"))
                                            .size(11.0)
                                            .font(Font {
                                                weight: iced::font::Weight::Bold,
                                                ..UI
                                            })
                                            .color(t.primary),
                                        text(app.language.tr("• 1º Dígito: Sequência (1..9)\n• 2º Dígito: Função (1-2: NF, 3-4: NA, 5-6: NF esp., 7-8: NA esp.)"))
                                            .size(10.0)
                                            .color(t.text2),
                                        row![
                                            text(app.language.tr("Predefinições")).size(10.0).color(t.text2),
                                            button(text(app.language.tr("13-14 (NA)")).size(9.5).font(UI))
                                                .style(theme::tool)
                                                .padding(Padding::from([2.0, 5.0]))
                                                .on_press(Message::ApplyIecNumberingPreset("aux_no")),
                                            button(text(app.language.tr("21-22 (NF)")).size(9.5).font(UI))
                                                .style(theme::tool)
                                                .padding(Padding::from([2.0, 5.0]))
                                                .on_press(Message::ApplyIecNumberingPreset("aux_nc")),
                                            button(text(app.language.tr("95-98 (Térmico)")).size(9.5).font(UI))
                                                .style(theme::tool)
                                                .padding(Padding::from([2.0, 5.0]))
                                                .on_press(Message::ApplyIecNumberingPreset("thermal")),
                                        ]
                                        .spacing(4)
                                        .align_y(Alignment::Center),
                                        seq_pick,
                                    ]
                                    .spacing(4);

                                    if let Some(cur_seq) = current_seq {
                                        if occupied.contains(&cur_seq) {
                                            cmd_box = cmd_box.push(
                                                column![
                                                    row![
                                                        crate::icons::view_icon(
                                                            crate::icons::Icon::Warning,
                                                            12,
                                                            t.amber
                                                        ),
                                                        text(app.language.format("Sequência {} já em uso por outro contato de '{}'", &[&cur_seq, &item.tag]))
                                                        .size(10.5)
                                                        .color(t.amber),
                                                    ]
                                                    .spacing(4)
                                                    .align_y(Alignment::Center),
                                                    button(
                                                        row![
                                                            crate::icons::view_icon(
                                                                crate::icons::Icon::Bolt,
                                                                12,
                                                                t.primary
                                                            ),
                                                            text(app.language.format("Usar Sequência {} recomendada ({})", &[&suggested_digit, &kind.generate_pins(suggested_digit).join("-")]))
                                                            .size(10.5)
                                                            .font(UI),
                                                        ]
                                                        .spacing(4)
                                                        .align_y(Alignment::Center)
                                                    )
                                                    .style(theme::tool_active)
                                                    .padding(Padding::from([2.0, 6.0]))
                                                    .on_press(Message::SelectPinSequence(suggested_digit)),
                                                ]
                                                .spacing(4),
                                            );
                                        } else {
                                            cmd_box = cmd_box.push(
                                                row![
                                                    crate::icons::view_icon(
                                                        crate::icons::Icon::Check,
                                                        12,
                                                        t.success
                                                    ),
                                                    text(app.language.format(
                                                        "Sequência {} conforme IEC 60947",
                                                        &[&cur_seq]
                                                    ))
                                                    .size(10.5)
                                                    .color(t.success),
                                                ]
                                                .spacing(4)
                                                .align_y(Alignment::Center),
                                            );
                                        }
                                    } else {
                                        cmd_box = cmd_box.push(
                                            text(
                                                app.language
                                                    .tr("Bornes com numeração personalizada."),
                                            )
                                            .size(10.0)
                                            .color(t.text2),
                                        );
                                    }

                                    body_col = body_col.push(
                                        container(cmd_box)
                                            .style(theme::card)
                                            .padding(Padding::from([5.0, 7.0]))
                                            .width(Length::Fill),
                                    );
                                }
                            } else if let Some(id_or_slug) = item.symbol_id_or_slug() {
                                let canonical_terms = crate::canonical::global_dictionary()
                                    .and_then(|dict| dict.get(id_or_slug))
                                    .map(|el| el.terminals.clone())
                                    .unwrap_or_default();

                                let pin_count = canonical_terms.len().min(9);
                                for p_idx in 0..pin_count {
                                    let default_label = canonical_terms
                                        .get(p_idx)
                                        .map(|t| t.name.as_str())
                                        .unwrap_or("");
                                    let current_pin_val =
                                        item.pins.get(p_idx).cloned().unwrap_or_default();
                                    body_col = body_col.push(
                                        row![
                                            text(app.language.format("Borne {}:", &[&(p_idx + 1)]))
                                                .size(11)
                                                .font(MONO)
                                                .width(Length::Fixed(65.0)),
                                            text_input(default_label, &current_pin_val)
                                                .on_input(move |v| Message::EditPin(p_idx, v))
                                                .padding(Padding::from([3.0, 6.0]))
                                                .size(11.5)
                                                .style(theme::field),
                                        ]
                                        .spacing(6)
                                        .align_y(Alignment::Center),
                                    );
                                }
                            }
                        }

                        // 6. Réguas de Bornes em Painéis (IEC 81346 - Letra X)
                        if is_terminal_item(item) {
                            let strip_kind = crate::xref::TerminalStripKind::from_tag(&item.tag);
                            let strip_tag_for_btn = item.tag.trim().to_string();
                            body_col = body_col.push(horizontal_rule(1));
                            body_col = body_col.push(
                                container(
                                    column![
                                        row![
                                            text(app.language.tr("Régua de Bornes em Painéis (IEC 81346):")).size(11.5).font(
                                                Font {
                                                    weight: iced::font::Weight::Bold,
                                                    ..UI
                                                }
                                            ),
                                            horizontal_space(),
                                            container(
                                                text(app.language.tr(strip_kind.badge_label()))
                                                    .size(10.0)
                                                    .color(t.primary)
                                            )
                                            .style(theme::card)
                                            .padding(Padding::from([2.0, 6.0])),
                                        ]
                                        .align_y(Alignment::Center),
                                        text(app.language.tr("Tabela de Subdivisão Funcional:\n• XP (ou X0): Força (Alimentação geral e motores)\n• XC: Comando (Botoeiras, sensores e lógicas)\n• XT: Medição (Transformadores e instrumentos)"))
                                            .size(10.0)
                                            .color(t.text2),
                                        row![
                                            text(app.language.tr("Classificar:")).size(10.0).color(t.text2),
                                            button(text(app.language.tr("XP (Força)")).size(9.5).font(UI))
                                                .style(theme::tool)
                                                .padding(Padding::from([2.0, 5.0]))
                                                .on_press(Message::ApplyTerminalStripTagPreset("-XP")),
                                            button(text(app.language.tr("XC (Comando)")).size(9.5).font(UI))
                                                .style(theme::tool)
                                                .padding(Padding::from([2.0, 5.0]))
                                                .on_press(Message::ApplyTerminalStripTagPreset("-XC")),
                                            button(text(app.language.tr("XT (Medição)")).size(9.5).font(UI))
                                                .style(theme::tool)
                                                .padding(Padding::from([2.0, 5.0]))
                                                .on_press(Message::ApplyTerminalStripTagPreset("-XT")),
                                            button(text(app.language.tr("X1 (Geral)")).size(9.5).font(UI))
                                                .style(theme::tool)
                                                .padding(Padding::from([2.0, 5.0]))
                                                .on_press(Message::ApplyTerminalStripTagPreset("-X1")),
                                        ]
                                        .spacing(4)
                                        .align_y(Alignment::Center),
                                        button(
                                            row![
                                                crate::icons::view_icon(
                                                    crate::icons::Icon::Bolt,
                                                    11,
                                                    t.primary
                                                ),
                                                text(app.language.format("Renumerar régua '{}'", &[&item.tag.trim()]))
                                                    .size(10.5)
                                                    .font(UI),
                                            ]
                                            .spacing(4)
                                            .align_y(Alignment::Center)
                                        )
                                        .style(theme::tool)
                                        .padding(Padding::from([2.0, 6.0]))
                                        .on_press(Message::RenumberTerminalStrip(strip_tag_for_btn)),
                                    ]
                                    .spacing(4),
                                )
                                .style(theme::card)
                                .padding(Padding::from([6.0, 8.0]))
                                .width(Length::Fill),
                            );
                        }
                    }

                    // Marca, modelo e preço: os mesmos campos da lista de peças.
                    let others = app
                        .pages
                        .iter()
                        .enumerate()
                        .filter(|(i, _)| *i != app.active_page_index)
                        .flat_map(|(_, p)| p.doc.items.iter());
                    if let Some(key) =
                        crate::parts::device_key(item, app.doc.items.iter().chain(others))
                    {
                        let data = app.parts.entries.get(&key).cloned().unwrap_or_default();
                        let field =
                            |label: &'static str,
                             value: String,
                             f: crate::parts::Field,
                             placeholder: &'static str| {
                                let key = key.clone();
                                column![
                                    text(label).size(11).font(UI).color(t.text2),
                                    text_input(placeholder, &value)
                                        .on_input(move |v| Message::PartsEdit(key.clone(), f, v))
                                        .padding(Padding::from([5.0, 8.0]))
                                        .size(12.5)
                                        .style(theme::field),
                                ]
                                .spacing(3)
                            };
                        body_col = body_col.push(horizontal_rule(1));
                        body_col = body_col.push(
                            text(app.language.tr("Lista de peças"))
                                .size(11)
                                .font(UI)
                                .color(t.text2),
                        );
                        body_col = body_col.push(
                            row![
                                field(
                                    app.language.tr("Marca"),
                                    data.brand,
                                    crate::parts::Field::Brand,
                                    ""
                                )
                                .width(Length::Fill),
                                field(
                                    app.language.tr("Preço"),
                                    data.price,
                                    crate::parts::Field::Price,
                                    app.language.tr("0,00")
                                )
                                .width(Length::Fixed(90.0)),
                            ]
                            .spacing(8),
                        );
                        body_col = body_col.push(field(
                            app.language.tr("Modelo"),
                            data.model,
                            crate::parts::Field::Model,
                            "",
                        ));
                        body_col = body_col.push(
                            text(app.language.tr("Vale para todas as peças iguais na lista."))
                                .size(11)
                                .color(t.text2),
                        );
                    }
                }
            } else {
                // Sem elemento selecionado -> Propriedades da Folha (Cajetín)
                body_col = body_col.push(text(app.language.tr("Carimbo da folha")).size(13).font(
                    Font {
                        weight: iced::font::Weight::Bold,
                        ..UI
                    },
                ));
                body_col = body_col.push(
                    column![
                        text(app.language.tr("Título do Projeto:"))
                            .size(11)
                            .color(t.text2),
                        text_input(app.language.tr("Título"), &app.doc.title_block.title)
                            .on_input(Message::EditTitleBlockTitle)
                            .padding(Padding::from([5.0, 8.0]))
                            .size(12)
                            .style(theme::field),
                    ]
                    .spacing(3),
                );
                body_col = body_col.push(
                    column![
                        text(app.language.tr("Subtítulo:")).size(11).color(t.text2),
                        text_input(app.language.tr("Subtítulo"), &app.doc.title_block.subtitle)
                            .on_input(Message::EditTitleBlockSubtitle)
                            .padding(Padding::from([5.0, 8.0]))
                            .size(12)
                            .style(theme::field),
                    ]
                    .spacing(3),
                );
                body_col = body_col.push(
                    column![
                        text(app.language.tr("Desenhista / Autor:"))
                            .size(11)
                            .color(t.text2),
                        text_input(app.language.tr("Autor"), &app.doc.title_block.drawn_by)
                            .on_input(Message::EditTitleBlockAuthor)
                            .padding(Padding::from([5.0, 8.0]))
                            .size(12)
                            .style(theme::field),
                    ]
                    .spacing(3),
                );
                body_col = body_col.push(horizontal_rule(1));
                body_col = body_col.push(
                        text(
                            app.language.tr("Clique em um símbolo para editar as propriedades. Arraste com o botão do meio para deslocar a folha."),
                        )
                        .size(11.5)
                        .color(t.text2),
                    );
            }

            container(scrollable(body_col)).height(Length::Fill).into()
        }
        1 => {
            // Aba Referência Cruzada (XRef) Inter-Folhas e Ligações
            let mut xref_col = column![].spacing(8).padding(Padding::from([10.0, 12.0]));

            if let Some(sel_id) = app.selected_id {
                // Elemento Selecionado -> Análise contextual inter-folhas e equipotenciais
                if let Some(ctx) = crate::xref::analyze_element_xref(
                    sel_id,
                    &app.pages,
                    app.active_page_index,
                    &app.doc,
                ) {
                    let sel = &ctx.selected_item;
                    xref_col = xref_col.push(
                        container(
                            column![
                                row![
                                    crate::icons::view_icon(
                                        crate::icons::Icon::Search,
                                        13,
                                        t.primary
                                    ),
                                    text(format!(
                                        "#{sel_id} {} ({})",
                                        sel.tag,
                                        app.language.tr(&sel.symbol_name)
                                    ))
                                    .size(12.5)
                                    .font(Font {
                                        weight: iced::font::Weight::Bold,
                                        ..UI
                                    })
                                    .color(t.primary),
                                    horizontal_space(),
                                    button(
                                        text(app.language.tr("Referências cruzadas"))
                                            .size(10.0)
                                            .font(UI)
                                    )
                                    .style(theme::tool)
                                    .padding(Padding::from([2.0, 6.0]))
                                    .on_press(Message::DeselectAll),
                                ]
                                .align_y(Alignment::Center),
                                row![
                                    text(app.language.format(
                                        "Localização: Folha {} · {}",
                                        &[&(sel.page_index + 1), &sel.grid_ref]
                                    ))
                                    .size(10.5)
                                    .color(t.text2),
                                    horizontal_space(),
                                    text(app.language.tr(sel.role.display_name()))
                                        .size(10.5)
                                        .font(Font {
                                            weight: iced::font::Weight::Medium,
                                            ..UI
                                        })
                                        .color(t.text),
                                ]
                                .align_y(Alignment::Center),
                            ]
                            .spacing(4),
                        )
                        .style(theme::card)
                        .padding(Padding::from([8.0, 10.0]))
                        .width(Length::Fill),
                    );

                    // 1. Aparelho e Contatos Vinculados (Inter-Folhas)
                    let mut assoc_col =
                        column![text(app.language.tr("Aparelho e contatos entre folhas"))
                            .size(11.5)
                            .font(Font {
                                weight: iced::font::Weight::Bold,
                                ..UI
                            }),]
                        .spacing(4);

                    if let Some(ref parent) = ctx.parent_apparatus {
                        let p_page = parent.page_index;
                        let p_id = parent.id;
                        assoc_col = assoc_col.push(
                            row![
                                crate::icons::view_icon(crate::icons::Icon::Check, 12, t.success),
                                text(app.language.format(
                                    "Aparelho principal: #{} {} na folha {} ({})",
                                    &[&parent.id, &parent.tag, &(p_page + 1), &parent.grid_ref]
                                ))
                                .size(10.5)
                                .color(t.success),
                                horizontal_space(),
                                button(text(app.language.tr("Ir")).size(10.0).font(UI))
                                    .style(theme::tool)
                                    .padding(Padding::from([2.0, 6.0]))
                                    .on_press(Message::NavigateToElement {
                                        page_index: p_page,
                                        item_id: p_id,
                                    }),
                            ]
                            .spacing(4)
                            .align_y(Alignment::Center),
                        );
                    } else if ctx.selected_item.role.is_subordinate_contact() {
                        assoc_col = assoc_col.push(
                            row![
                                crate::icons::view_icon(crate::icons::Icon::Warning, 12, t.amber),
                                text(
                                    app.language
                                        .tr("Contato órfão: Nenhuma bobina vinculada no projeto.")
                                )
                                .size(10.5)
                                .color(t.amber),
                            ]
                            .spacing(4)
                            .align_y(Alignment::Center),
                        );
                    }

                    if !ctx.sibling_contacts.is_empty() {
                        assoc_col = assoc_col.push(
                            text(app.language.format(
                                "Contatos associados no projeto ({}):",
                                &[&ctx.sibling_contacts.len()],
                            ))
                            .size(10.5)
                            .color(t.text2),
                        );
                        for sibling in &ctx.sibling_contacts {
                            let sib_page = sibling.page_index;
                            let sib_id = sibling.id;
                            let p_str = if sibling.pins.is_empty() {
                                String::new()
                            } else {
                                format!(" [{}]", sibling.pins.join("-"))
                            };
                            assoc_col = assoc_col.push(
                                row![
                                    text(app.language.format(
                                        "• #{} {}{}: Folha {} ({})",
                                        &[
                                            &sibling.id,
                                            &app.language.tr(&sibling.symbol_name),
                                            &p_str,
                                            &(sib_page + 1),
                                            &sibling.grid_ref
                                        ]
                                    ))
                                    .size(10.5)
                                    .font(MONO),
                                    horizontal_space(),
                                    button(text(app.language.tr("Ir")).size(10.0).font(UI))
                                        .style(theme::tool)
                                        .padding(Padding::from([2.0, 6.0]))
                                        .on_press(Message::NavigateToElement {
                                            page_index: sib_page,
                                            item_id: sib_id,
                                        }),
                                ]
                                .spacing(4)
                                .align_y(Alignment::Center),
                            );
                        }
                    } else if !ctx.selected_item.role.is_subordinate_contact() {
                        assoc_col = assoc_col.push(
                            text(
                                app.language.tr("Nenhum contato auxiliar subordinado associado a esta tag no projeto."),
                            )
                            .size(10.5)
                            .color(t.text2),
                        );
                    }

                    xref_col = xref_col.push(
                        container(assoc_col)
                            .style(theme::card)
                            .padding(Padding::from([8.0, 10.0]))
                            .width(Length::Fill),
                    );

                    // 2. Ligações Elétricas dos Bornes (Série e Paralelo)
                    let mut conn_col = column![text(
                        app.language
                            .tr("Ligações Elétricas dos Bornes (Série / Paralelo)")
                    )
                    .size(11.5)
                    .font(Font {
                        weight: iced::font::Weight::Bold,
                        ..UI
                    }),]
                    .spacing(4);

                    if ctx.pin_connections.is_empty() {
                        conn_col = conn_col.push(
                            text(
                                app.language
                                    .tr("Componente sem bornes elétricos configurados."),
                            )
                            .size(10.5)
                            .color(t.text2),
                        );
                    } else {
                        for pin_sum in &ctx.pin_connections {
                            let mut pin_box = column![row![
                                text(app.language.format("Borne {}:", &[&pin_sum.pin_label]))
                                    .size(11.0)
                                    .font(Font {
                                        weight: iced::font::Weight::Bold,
                                        ..MONO
                                    }),
                                horizontal_space(),
                                if !pin_sum.is_connected {
                                    text(app.language.tr("[Aberto / Não Conectado]"))
                                        .size(10.0)
                                        .color(t.text2)
                                } else {
                                    text(
                                        app.language
                                            .format("Conexões: {}", &[&pin_sum.targets.len()]),
                                    )
                                    .size(10.0)
                                    .color(t.text2)
                                },
                            ]
                            .align_y(Alignment::Center),]
                            .spacing(2);

                            for tgt in &pin_sum.targets {
                                let t_page = app.active_page_index;
                                let t_id = tgt.item_id;
                                let badge_style = match tgt.conn_type {
                                    crate::xref::ElectricalConnectionType::Parallel => t.primary,
                                    crate::xref::ElectricalConnectionType::Series => t.success,
                                    crate::xref::ElectricalConnectionType::Direct => t.text2,
                                };
                                pin_box = pin_box.push(
                                    row![
                                        container(
                                            text(app.language.tr(tgt.conn_type.badge_label()))
                                                .size(9.5)
                                                .color(badge_style)
                                        )
                                        .style(theme::card)
                                        .padding(Padding::from([1.0, 4.0])),
                                        text(format!(
                                            "{} : {} ({}) · {}",
                                            tgt.tag,
                                            tgt.pin_label,
                                            app.language.tr(&tgt.symbol_name),
                                            tgt.grid_ref
                                        ))
                                        .size(10.5)
                                        .font(MONO),
                                        horizontal_space(),
                                        button(text(app.language.tr("Ir")).size(9.5).font(UI))
                                            .style(theme::tool)
                                            .padding(Padding::from([1.0, 5.0]))
                                            .on_press(Message::NavigateToElement {
                                                page_index: t_page,
                                                item_id: t_id,
                                            }),
                                    ]
                                    .spacing(4)
                                    .align_y(Alignment::Center),
                                );
                            }

                            conn_col = conn_col.push(
                                container(pin_box)
                                    .style(theme::card)
                                    .padding(Padding::from([4.0, 6.0]))
                                    .width(Length::Fill),
                            );
                        }
                    }

                    xref_col = xref_col.push(
                        container(conn_col)
                            .style(theme::card)
                            .padding(Padding::from([8.0, 10.0]))
                            .width(Length::Fill),
                    );

                    // 3. Informações de Régua de Bornes (se for borne)
                    if let Some(ref strip) = ctx.terminal_strip {
                        xref_col = xref_col.push(
                            container(
                                column![
                                    row![
                                        text(
                                            app.language
                                                .format("Régua de Bornes: {}", &[&strip.strip_tag])
                                        )
                                        .size(11.5)
                                        .font(Font {
                                            weight: iced::font::Weight::Bold,
                                            ..UI
                                        }),
                                        horizontal_space(),
                                        container(
                                            text(app.language.tr(strip.kind.badge_label()))
                                                .size(10.0)
                                                .color(t.primary)
                                        )
                                        .style(theme::card)
                                        .padding(Padding::from([2.0, 6.0])),
                                    ]
                                    .align_y(Alignment::Center),
                                    text(app.language.format(
                                        "Total: {} bornes nesta régua em todo o projeto.",
                                        &[&strip.terminals.len()]
                                    ))
                                    .size(10.5)
                                    .color(t.text2),
                                    button(
                                        row![
                                            crate::icons::view_icon(
                                                crate::icons::Icon::Bolt,
                                                11,
                                                t.primary
                                            ),
                                            text(
                                                app.language
                                                    .tr("Renumerar Esta Régua Sequencialmente")
                                            )
                                            .size(10.5)
                                            .font(UI),
                                        ]
                                        .spacing(4)
                                        .align_y(Alignment::Center)
                                    )
                                    .style(theme::tool)
                                    .padding(Padding::from([3.0, 8.0]))
                                    .on_press(
                                        Message::RenumberTerminalStrip(strip.strip_tag.clone())
                                    ),
                                ]
                                .spacing(4),
                            )
                            .style(theme::card)
                            .padding(Padding::from([8.0, 10.0]))
                            .width(Length::Fill),
                        );
                    }
                }
            } else {
                // Nenhum elemento selecionado -> Diretório Global de Referências Cruzadas
                let directory =
                    crate::xref::collect_project_xrefs(&app.pages, app.active_page_index, &app.doc);

                xref_col = xref_col.push(
                    row![
                        text(app.language.tr("Diretório Global de Referências"))
                            .size(13)
                            .font(Font {
                                weight: iced::font::Weight::Bold,
                                ..UI
                            }),
                        horizontal_space(),
                        text(app.language.format(
                            "{} tags · {} folhas",
                            &[&directory.total_tags, &directory.total_pages]
                        ))
                        .size(10.5)
                        .color(t.text2),
                    ]
                    .align_y(Alignment::Center),
                );

                // Barra de busca
                xref_col = xref_col.push(
                    text_input(
                        app.language.tr("Filtrar por TAG (ex. KM1, Q1, S1)..."),
                        &app.xref_search,
                    )
                    .on_input(Message::XrefSearchChanged)
                    .padding(Padding::from([4.0, 8.0]))
                    .size(11.5)
                    .style(theme::field),
                );

                let filter = app.xref_search.trim().to_uppercase();
                let filtered_groups: Vec<_> = directory
                    .groups
                    .iter()
                    .filter(|g| {
                        if filter.is_empty() {
                            true
                        } else {
                            g.tag.to_uppercase().contains(&filter)
                        }
                    })
                    .collect();

                if filtered_groups.is_empty() {
                    xref_col = xref_col.push(
                        text(app.language.tr("Nenhum aparelho encontrado com esta TAG."))
                            .size(11.5)
                            .color(t.text2),
                    );
                } else {
                    for group in filtered_groups {
                        let mut card_col = column![row![
                            text(app.language.format("TAG: {}", &[&group.tag]))
                                .size(12.0)
                                .font(Font {
                                    weight: iced::font::Weight::Bold,
                                    ..MONO
                                })
                                .color(t.primary),
                            horizontal_space(),
                            if group.is_orphan_contact {
                                container(
                                    text(app.language.tr("Sem Bobina")).size(9.5).color(t.amber),
                                )
                                .style(theme::card)
                                .padding(Padding::from([1.0, 4.0]))
                            } else if group.has_duplicate_primary {
                                container(
                                    text(app.language.tr("Bobina Duplicada"))
                                        .size(9.5)
                                        .color(t.danger),
                                )
                                .style(theme::card)
                                .padding(Padding::from([1.0, 4.0]))
                            } else {
                                container(Space::with_width(0))
                            },
                        ]
                        .align_y(Alignment::Center),]
                        .spacing(4);

                        if let Some(ref primary) = group.primary {
                            let p_page = primary.page_index;
                            let p_id = primary.id;
                            let p_str = if primary.pins.is_empty() {
                                String::new()
                            } else {
                                format!(" [{}]", primary.pins.join("-"))
                            };
                            card_col = card_col.push(
                                row![
                                    text(app.language.format(
                                        "• Aparelho: #{} {}{} · Folha {} ({})",
                                        &[
                                            &primary.id,
                                            &app.language.tr(&primary.symbol_name),
                                            &p_str,
                                            &(p_page + 1),
                                            &primary.grid_ref
                                        ]
                                    ))
                                    .size(10.5)
                                    .font(MONO),
                                    horizontal_space(),
                                    button(text(app.language.tr("Ir")).size(9.5).font(UI))
                                        .style(theme::tool)
                                        .padding(Padding::from([1.0, 5.0]))
                                        .on_press(Message::NavigateToElement {
                                            page_index: p_page,
                                            item_id: p_id,
                                        }),
                                ]
                                .spacing(4)
                                .align_y(Alignment::Center),
                            );
                        }

                        for contact in &group.contacts {
                            let c_page = contact.page_index;
                            let c_id = contact.id;
                            let c_str = if contact.pins.is_empty() {
                                String::new()
                            } else {
                                format!(" [{}]", contact.pins.join("-"))
                            };
                            card_col = card_col.push(
                                row![
                                    text(app.language.format(
                                        "  - Contato: #{} {}{} · Folha {} ({})",
                                        &[
                                            &contact.id,
                                            &app.language.tr(&contact.symbol_name),
                                            &c_str,
                                            &(c_page + 1),
                                            &contact.grid_ref
                                        ]
                                    ))
                                    .size(10.5)
                                    .font(MONO),
                                    horizontal_space(),
                                    button(text(app.language.tr("Ir")).size(9.5).font(UI))
                                        .style(theme::tool)
                                        .padding(Padding::from([1.0, 5.0]))
                                        .on_press(Message::NavigateToElement {
                                            page_index: c_page,
                                            item_id: c_id,
                                        }),
                                ]
                                .spacing(4)
                                .align_y(Alignment::Center),
                            );
                        }

                        for other in &group.other_instances {
                            let o_page = other.page_index;
                            let o_id = other.id;
                            let o_str = if other.pins.is_empty() {
                                String::new()
                            } else {
                                format!(" [{}]", other.pins.join("-"))
                            };
                            card_col = card_col.push(
                                row![
                                    text(app.language.format(
                                        "• Instância: #{} {}{} · Folha {} ({})",
                                        &[
                                            &other.id,
                                            &app.language.tr(&other.symbol_name),
                                            &o_str,
                                            &(o_page + 1),
                                            &other.grid_ref
                                        ]
                                    ))
                                    .size(10.5)
                                    .font(MONO),
                                    horizontal_space(),
                                    button(text(app.language.tr("Ir")).size(9.5).font(UI))
                                        .style(theme::tool)
                                        .padding(Padding::from([1.0, 5.0]))
                                        .on_press(Message::NavigateToElement {
                                            page_index: o_page,
                                            item_id: o_id,
                                        }),
                                ]
                                .spacing(4)
                                .align_y(Alignment::Center),
                            );
                        }

                        xref_col = xref_col.push(
                            container(card_col)
                                .style(theme::card)
                                .padding(Padding::from([6.0, 8.0]))
                                .width(Length::Fill),
                        );
                    }

                    if !directory.terminal_strips.is_empty() {
                        let mut strips_box = column![row![
                            text(app.language.tr("Réguas de Bornes do Projeto (IEC 81346)"))
                                .size(11.5)
                                .font(Font {
                                    weight: iced::font::Weight::Bold,
                                    ..UI
                                }),
                            horizontal_space(),
                            button(
                                row![
                                    crate::icons::view_icon(
                                        crate::icons::Icon::Bolt,
                                        11,
                                        t.primary
                                    ),
                                    text(app.language.tr("Renumerar Todas")).size(10.0).font(UI),
                                ]
                                .spacing(4)
                                .align_y(Alignment::Center),
                            )
                            .style(theme::tool)
                            .padding(Padding::from([2.0, 6.0]))
                            .on_press(Message::RenumberAllTerminalStrips),
                        ]
                        .align_y(Alignment::Center),]
                        .spacing(4);

                        for strip in &directory.terminal_strips {
                            let s_tag = strip.strip_tag.clone();
                            strips_box = strips_box.push(
                                row![
                                    text(app.language.format("• Régua {}", &[&strip.strip_tag]))
                                        .size(10.5)
                                        .font(MONO)
                                        .color(t.primary),
                                    container(
                                        text(app.language.tr(strip.kind.badge_label()))
                                            .size(9.0)
                                            .color(t.primary)
                                    )
                                    .style(theme::card)
                                    .padding(Padding::from([1.0, 4.0])),
                                    text(
                                        app.language
                                            .format("({} bornes)", &[&strip.terminals.len()])
                                    )
                                    .size(10.0)
                                    .color(t.text2),
                                    horizontal_space(),
                                    button(text(app.language.tr("Renumerar")).size(9.5).font(UI))
                                        .style(theme::tool)
                                        .padding(Padding::from([1.0, 5.0]))
                                        .on_press(Message::RenumberTerminalStrip(s_tag)),
                                ]
                                .spacing(4)
                                .align_y(Alignment::Center),
                            );
                        }

                        xref_col = xref_col.push(
                            container(strips_box)
                                .style(theme::card)
                                .padding(Padding::from([6.0, 8.0]))
                                .width(Length::Fill),
                        );
                    }
                }
            }

            container(scrollable(xref_col)).height(Length::Fill).into()
        }
        2 => {
            // Aba Réguas de Bornes (IEC 81346)
            let mut bornes_col = column![].spacing(8).padding(Padding::from([10.0, 12.0]));
            let directory =
                crate::xref::collect_project_xrefs(&app.pages, app.active_page_index, &app.doc);

            bornes_col = bornes_col.push(
                column![
                    text(app.language.tr("Réguas de Bornes (IEC 81346)"))
                        .size(13)
                        .font(Font {
                            weight: iced::font::Weight::Bold,
                            ..UI
                        }),
                    text(
                        app.language
                            .tr("Subdivisão: XP (Potência), XC (Comando), XT (Medição)")
                    )
                    .size(10.5)
                    .color(t.text2),
                ]
                .spacing(2),
            );

            bornes_col = bornes_col.push(
                row![
                    text(app.language.format(
                        "Réguas: {} · Bornes: {}",
                        &[&directory.terminal_strips.len(), &directory.total_terminals]
                    ))
                    .size(11.0)
                    .color(t.text2),
                    horizontal_space(),
                    if !directory.terminal_strips.is_empty() {
                        button(
                            row![
                                crate::icons::view_icon(crate::icons::Icon::Bolt, 11, t.primary),
                                text(app.language.tr("Renumerar Todas (1..N)"))
                                    .size(10.5)
                                    .font(UI),
                            ]
                            .spacing(4)
                            .align_y(Alignment::Center),
                        )
                        .style(theme::tool)
                        .padding(Padding::from([3.0, 8.0]))
                        .on_press(Message::RenumberAllTerminalStrips)
                    } else {
                        button(text(app.language.tr("Sem réguas")).size(10.5).font(UI))
                            .style(theme::tool)
                            .padding(Padding::from([3.0, 8.0]))
                    },
                ]
                .align_y(Alignment::Center),
            );

            if directory.terminal_strips.is_empty() {
                bornes_col = bornes_col.push(
                    container(
                        column![
                            row![
                                crate::icons::view_icon(crate::icons::Icon::Info, 13, t.primary),
                                text(app.language.tr("Nenhuma régua de bornes identificada no projeto."))
                                    .size(11.5)
                                    .font(Font {
                                        weight: iced::font::Weight::Bold,
                                        ..UI
                                    })
                                    .color(t.primary),
                            ]
                            .spacing(4)
                            .align_y(Alignment::Center),
                            text(
                                app.language.tr("Para criar uma régua de bornes:\n- Insira símbolos de borne no esquema ou painel.\n- Atribua a etiqueta da régua (ex: -XP para força, -XC para comando, -XT para medição, ou -X1).\n- Utilize a numeração sequencial automática."),
                            )
                            .size(10.5)
                            .color(t.text2),
                        ]
                        .spacing(6),
                    )
                    .style(theme::card)
                    .padding(Padding::from([10.0, 12.0]))
                    .width(Length::Fill),
                );
            } else {
                for strip in &directory.terminal_strips {
                    let s_tag = strip.strip_tag.clone();
                    let mut strip_card = column![
                        row![
                            text(app.language.format("Régua {}", &[&strip.strip_tag]))
                                .size(12.5)
                                .font(Font {
                                    weight: iced::font::Weight::Bold,
                                    ..MONO
                                })
                                .color(t.primary),
                            container(
                                text(app.language.tr(strip.kind.badge_label()))
                                    .size(9.5)
                                    .color(t.primary)
                            )
                            .style(theme::card)
                            .padding(Padding::from([1.0, 5.0])),
                            horizontal_space(),
                            button(
                                row![
                                    crate::icons::view_icon(
                                        crate::icons::Icon::Bolt,
                                        10,
                                        t.primary
                                    ),
                                    text(app.language.tr("Renumerar")).size(10.0).font(UI),
                                ]
                                .spacing(3)
                                .align_y(Alignment::Center)
                            )
                            .style(theme::tool)
                            .padding(Padding::from([2.0, 6.0]))
                            .on_press(Message::RenumberTerminalStrip(s_tag)),
                        ]
                        .align_y(Alignment::Center),
                        row![
                            text(app.language.tr(strip.kind.display_name()))
                                .size(10.0)
                                .color(t.text2),
                            horizontal_space(),
                            text(app.language.format("{} bornes", &[&strip.terminals.len()]))
                                .size(10.0)
                                .color(t.text2),
                        ]
                        .align_y(Alignment::Center),
                    ]
                    .spacing(4);

                    if strip.has_duplicates {
                        strip_card = strip_card.push(
                            row![
                                crate::icons::view_icon(crate::icons::Icon::Warning, 11, t.amber),
                                text(app.language.tr(
                                    "Aviso: Existem bornes com numeração repetida nesta régua."
                                ))
                                .size(10.0)
                                .color(t.amber),
                            ]
                            .spacing(4)
                            .align_y(Alignment::Center),
                        );
                    }

                    // Tabela de bornes da régua
                    for term in &strip.terminals {
                        let t_page = term.page_index;
                        let t_id = term.item_id;
                        let dup_badge = if term.is_duplicate {
                            container(text(app.language.tr("Repetido")).size(9.0).color(t.amber))
                                .style(theme::card)
                                .padding(Padding::from([1.0, 3.0]))
                        } else {
                            container(Space::with_width(0))
                        };

                        let conn_info = if term.connected_targets.is_empty() {
                            String::new()
                        } else {
                            format!(" -> {}", term.connected_targets.join(", "))
                        };

                        strip_card = strip_card.push(
                            row![
                                text(app.language.format("• Borne {}", &[&term.terminal_number]))
                                    .size(10.5)
                                    .font(Font {
                                        weight: iced::font::Weight::Bold,
                                        ..MONO
                                    }),
                                dup_badge,
                                text(app.language.format(
                                    "Folha {} ({}){}",
                                    &[&(term.page_index + 1), &term.grid_ref, &conn_info]
                                ))
                                .size(10.0)
                                .font(MONO)
                                .color(t.text2),
                                horizontal_space(),
                                button(text(app.language.tr("Ir")).size(9.5).font(UI))
                                    .style(theme::tool)
                                    .padding(Padding::from([1.0, 5.0]))
                                    .on_press(Message::NavigateToElement {
                                        page_index: t_page,
                                        item_id: t_id,
                                    }),
                            ]
                            .spacing(4)
                            .align_y(Alignment::Center),
                        );
                    }

                    bornes_col = bornes_col.push(
                        container(strip_card)
                            .style(theme::card)
                            .padding(Padding::from([6.0, 8.0]))
                            .width(Length::Fill),
                    );
                }
            }

            container(scrollable(bornes_col))
                .height(Length::Fill)
                .into()
        }
        _ => {
            // Aba Geral
            let mut geral_col = column![].spacing(8).padding(Padding::from([10.0, 12.0]));

            geral_col = geral_col.push(
                text(app.language.tr("Geometria & Propriedades Gerais"))
                    .size(13)
                    .font(Font {
                        weight: iced::font::Weight::Bold,
                        ..UI
                    }),
            );

            if let Some(sel_id) = app.selected_id {
                if let Some(item) = app.doc.items.iter().find(|i| i.id == sel_id) {
                    geral_col = geral_col.push(
                        container(
                            column![
                                row![
                                    text(app.language.tr("ID interno:"))
                                        .size(11)
                                        .color(t.text2)
                                        .width(Length::Fixed(90.0)),
                                    text(format!("#{sel_id}")).size(11.5).font(MONO),
                                ],
                                row![
                                    text(app.language.tr("Tipo CADe:"))
                                        .size(11)
                                        .color(t.text2)
                                        .width(Length::Fixed(90.0)),
                                    text(format!("{}", item.tipo)).size(11.5).font(MONO),
                                ],
                                row![
                                    text(app.language.tr("Posição (X, Y):"))
                                        .size(11)
                                        .color(t.text2)
                                        .width(Length::Fixed(90.0)),
                                    text(format!("X: {}, Y: {}", item.x1, item.y1))
                                        .size(11.5)
                                        .font(MONO),
                                ],
                                row![
                                    text(app.language.tr("Orientação:"))
                                        .size(11)
                                        .color(t.text2)
                                        .width(Length::Fixed(90.0)),
                                    text(format!("{}°", item.orientation * 90))
                                        .size(11.5)
                                        .font(MONO),
                                ],
                            ]
                            .spacing(4),
                        )
                        .style(theme::card)
                        .padding(Padding::from([8.0, 10.0])),
                    );

                    geral_col = geral_col.push(
                        button(
                            row![
                                crate::icons::view_icon(
                                    crate::icons::Icon::Delete,
                                    14,
                                    t.on_danger
                                ),
                                text(app.language.tr("Excluir Elemento")).size(12).font(UI),
                            ]
                            .spacing(6)
                            .align_y(Alignment::Center),
                        )
                        .style(theme::pill_stop(true))
                        .padding(Padding::from([5.0, 10.0]))
                        .width(Length::Fill)
                        .on_press(Message::DeleteSelected),
                    );
                }
            } else {
                geral_col = geral_col.push(
                    container(
                        column![
                            row![
                                text(app.language.tr("Dimensões:"))
                                    .size(11)
                                    .color(t.text2)
                                    .width(Length::Fixed(110.0)),
                                text("DIN A4 (1040 × 720 px)").size(11.5).font(MONO),
                            ],
                            row![
                                text(app.language.tr("Elementos:"))
                                    .size(11)
                                    .color(t.text2)
                                    .width(Length::Fixed(110.0)),
                                text(app.language.format("{} itens", &[&app.doc.items.len()]))
                                    .size(11.5)
                                    .font(MONO),
                            ],
                            row![
                                text(app.language.tr("Ajustar à grade"))
                                    .size(11)
                                    .color(t.text2)
                                    .width(Length::Fixed(110.0)),
                                text(if app.show_grid {
                                    app.language.tr("Ativo (5px)")
                                } else {
                                    app.language.tr("Desligado")
                                })
                                .size(11.5)
                                .font(MONO),
                            ],
                        ]
                        .spacing(4),
                    )
                    .style(theme::card)
                    .padding(Padding::from([8.0, 10.0])),
                );
            }

            container(scrollable(geral_col)).height(Length::Fill).into()
        }
    };

    column![header, tabs_bar, panel_body]
        .height(Length::Fill)
        .into()
}

/// Dados técnicos e vínculos elétricos de uma peça de ar ou de óleo.
fn fluid_part_fields<'a>(
    app: &'a CadeSimuApp,
    item: &crate::model::SchematicItem,
) -> Option<Element<'a, Message>> {
    let t = tokens(&app.theme());
    let drawing_only =
        crate::pneu::qet_hidraulico::simbolo_do_item(item).is_some_and(|symbol| symbol.is_err());
    if drawing_only {
        return Some(
            text(
                app.language
                    .tr("Apenas desenho. Este símbolo não participa da simulação."),
            )
            .size(10.5)
            .color(t.text2)
            .into(),
        );
    }
    let classe = crate::sim::fluids::fluidsim_class_of(item)?;
    let value = crate::pneu::descricao_valor_in(app.language, &classe, &item.value);
    let links = crate::pneu::vinculos_da_classe(&classe);
    let valve = crate::ui::valve_panel::editor(app, item);
    let reading = app
        .sim_running
        .then(|| crate::sim::fluids::live_reading_in(app.language, item, &app.doc.sim))
        .flatten();
    if value.is_none() && links.is_none() && valve.is_none() && reading.is_none() {
        return None;
    }
    let mut fields = column![].spacing(6);
    if let Some(valve) = valve {
        fields = fields.push(valve);
    }

    if let Some((label, reading)) = value {
        let example = crate::pneu::valor_inicial(&classe);
        fields = fields.push(
            column![
                text(app.language.tr(label)).size(11).color(t.text2),
                text_input(example, &item.value)
                    .on_input(Message::EditValue)
                    .padding(Padding::from([5.0, 8.0]))
                    .size(12)
                    .style(theme::field),
                text(app.language.format("Simula com: {}", &[&reading]))
                    .size(10.0)
                    .color(t.text2),
            ]
            .spacing(4),
        );
    }

    if let Some((first, second)) = links {
        let mut row = row![].spacing(6).align_y(Alignment::Center);
        for (slot, label) in [(7, Some(first)), (8, second)] {
            let Some(label) = label else { continue };
            row = row.push(
                column![
                    text(app.language.tr(label)).size(10.5).color(t.text2),
                    text_input("TAG", &item.pins[slot])
                        .on_input(move |v| Message::EditPin(slot, v))
                        .padding(Padding::from([4.0, 6.0]))
                        .size(11.0)
                        .style(theme::field),
                ]
                .spacing(2)
                .width(Length::Fill),
            );
        }
        fields = fields.push(row).push(
            text(
                app.language
                    .tr("Informe a TAG do aparelho elétrico. Ele pode estar em outra folha."),
            )
            .size(9.5)
            .color(t.text2),
        );
    }

    if let Some(reading) = reading {
        fields = fields.push(text(reading).size(10.5).font(MONO).color(t.primary));
    }

    Some(
        container(fields)
            .style(theme::card)
            .padding(Padding::from([6.0, 8.0]))
            .width(Length::Fill)
            .into(),
    )
}
