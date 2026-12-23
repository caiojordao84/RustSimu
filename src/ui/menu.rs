use iced::widget::{
    button, column, container, horizontal_rule, horizontal_space, row, text, Space,
};
use iced::{Alignment, Element, Font, Length, Padding};

use crate::app::{CadeSimuApp, Message};
use crate::canvas_view::EditorTool;
use crate::icons::Icon;
use crate::model::GridDensity;
use crate::theme::{self, tokens, ThemeMode, MENU_H, MONO, UI};

pub use crate::app::ActiveMenu;

/// Menus da barra, pela ordem em que aparecem.
pub fn menus(lang: crate::i18n::AppLanguage) -> [(ActiveMenu, &'static str); 7] {
    [
        (ActiveMenu::Ficheiro, lang.tr("Arquivo")),
        (ActiveMenu::Editar, lang.tr("Editar")),
        (ActiveMenu::Inserir, lang.tr("Inserir")),
        (ActiveMenu::Folha, lang.tr("Folha")),
        (ActiveMenu::Simular, lang.tr("Simular")),
        (ActiveMenu::Ver, lang.tr("Exibir")),
        (ActiveMenu::Ajuda, lang.tr("Ajuda")),
    ]
}

const BRAND_W: f32 = 76.0;

fn label_width(label: &str) -> f32 {
    label.chars().count() as f32 * 8.0 + 16.0
}

/// Distância do canto esquerdo da janela até ao botão do menu.
fn menu_offset(menu: ActiveMenu, lang: crate::i18n::AppLanguage) -> f32 {
    let mut x = 12.0 + BRAND_W + 10.0;
    for (m, label) in menus(lang) {
        if m == menu {
            break;
        }
        x += label_width(label) + 2.0;
    }
    x
}

pub fn view_menubar<'a>(app: &'a CadeSimuApp) -> Element<'a, Message> {
    let lang = app.language;
    let t = tokens(&app.theme());

    let brand = container(text("RustSimu").size(13).font(Font {
        weight: iced::font::Weight::Bold,
        ..UI
    }))
    .width(Length::Fixed(BRAND_W));

    let mut buttons = row![].spacing(2).align_y(Alignment::Center);
    for (menu, label) in menus(lang) {
        let is_open = app.open_menu == Some(menu);
        buttons = buttons.push(
            button(text(label).size(12.5).font(UI))
                .style(if is_open {
                    theme::tool_active
                } else {
                    theme::menu_item
                })
                .width(Length::Fixed(label_width(label)))
                .padding(Padding::from([4.0, 8.0]))
                .on_press(Message::ToggleMenu(Some(menu))),
        );
    }

    let file_name = app
        .current_file
        .as_ref()
        .and_then(|p| p.file_name())
        .and_then(|n| n.to_str())
        .unwrap_or(lang.tr("Sem nome"));

    let mut right = row![text(file_name).size(12).font(UI).color(t.text2)]
        .spacing(6)
        .align_y(Alignment::Center);
    if app.is_modified {
        right = right.push(container(Space::new(7, 7)).style(theme::status_dot(t.accent)));
    }

    container(
        row![brand, buttons, horizontal_space(), right]
            .spacing(10)
            .align_y(Alignment::Center),
    )
    .style(theme::bar)
    .height(MENU_H)
    .padding(Padding::from([0.0, 12.0]))
    .align_y(iced::alignment::Vertical::Center)
    .width(Length::Fill)
    .into()
}

pub fn view_dropdown_menu<'a>(app: &'a CadeSimuApp, menu: ActiveMenu) -> Element<'a, Message> {
    let lang = app.language;
    let t = tokens(&app.theme());

    let menu_item_btn = |icon_opt: Option<crate::icons::Icon>,
                         label: &'static str,
                         shortcut: &'static str,
                         msg: Message| {
        let left_part = row![
            if let Some(ic) = icon_opt {
                container(crate::icons::view_icon(ic, 14, t.text2))
                    .width(16)
                    .height(16)
                    .center_x(16)
                    .center_y(16)
            } else {
                container(Space::with_width(16).height(16))
            },
            text(label).size(12).font(UI),
        ]
        .spacing(8)
        .align_y(Alignment::Center);

        button(
            row![
                left_part,
                horizontal_space(),
                text(shortcut).size(11).font(MONO).color(t.text2),
            ]
            .width(Length::Fill)
            .align_y(Alignment::Center),
        )
        .style(theme::menu_item)
        .padding(Padding::from([5.0, 12.0]))
        .width(Length::Fill)
        .on_press(msg)
    };

    let toggle_item_btn = |checked: bool,
                           icon_opt: Option<crate::icons::Icon>,
                           label: &'static str,
                           shortcut: &'static str,
                           msg: Message| {
        let mark_el: Element<'_, Message> = if checked {
            container(crate::icons::view_icon(
                crate::icons::Icon::Check,
                13,
                t.text,
            ))
            .width(16)
            .height(16)
            .center_x(16)
            .center_y(16)
            .into()
        } else if let Some(ic) = icon_opt {
            container(crate::icons::view_icon(ic, 13, t.text2))
                .width(16)
                .height(16)
                .center_x(16)
                .center_y(16)
                .into()
        } else {
            container(Space::with_width(16).height(16)).into()
        };

        button(
            row![
                mark_el,
                text(label).size(12).font(UI),
                horizontal_space(),
                text(shortcut).size(11).font(MONO).color(t.text2),
            ]
            .spacing(8)
            .width(Length::Fill)
            .align_y(Alignment::Center),
        )
        .style(theme::menu_item)
        .padding(Padding::from([5.0, 12.0]))
        .width(Length::Fill)
        .on_press(msg)
    };

    let submenu_trigger_btn =
        |icon_opt: Option<crate::icons::Icon>, label: &'static str, key: &'static str| {
            let is_open = app.open_submenu == Some(key);
            let arrow = if is_open { "v" } else { ">" };
            menu_item_btn(icon_opt, label, arrow, Message::ToggleSubmenu(key))
        };

    let toggle_item_btn_owned = |checked: bool, label: String, msg: Message| {
        button(
            row![
                container(if checked {
                    Element::from(crate::icons::view_icon(Icon::Check, 13, t.text))
                } else {
                    Element::from(Space::with_width(13))
                })
                .width(16),
                text(label).size(12).font(UI),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        )
        .style(theme::menu_item)
        .padding(Padding::from([5.0, 12.0]))
        .width(Length::Fill)
        .on_press(msg)
    };

    let rule = || horizontal_rule(1);
    let sub_box = |content: iced::widget::Column<'a, Message>| {
        container(content)
            .style(theme::card)
            .padding(Padding::from([4.0, 4.0]))
            .width(Length::Fill)
    };
    let sim_label = if app.sim_running {
        lang.tr("Parar a simulação")
    } else {
        lang.tr("Simular")
    };

    let items: Element<'_, Message> = match menu {
        ActiveMenu::Ficheiro => {
            let mut col = column![
                menu_item_btn(
                    Some(Icon::New),
                    lang.tr("Novo"),
                    "Ctrl+N",
                    Message::NewDocument
                ),
                menu_item_btn(
                    Some(Icon::Open),
                    lang.tr("Abrir..."),
                    "Ctrl+O",
                    Message::OpenFileDialog
                ),
                submenu_trigger_btn(Some(Icon::Folder), lang.tr("Recentes"), "ficheiro_recentes"),
            ];
            if app.open_submenu == Some("ficheiro_recentes") {
                let mut sub = column![].spacing(2);
                if app.recent_files.is_empty() {
                    sub = sub.push(
                        container(
                            text(lang.tr("Nenhum arquivo recente"))
                                .size(11.5)
                                .color(t.text2),
                        )
                        .padding(Padding::from([4.0, 10.0])),
                    );
                } else {
                    for path_str in app.recent_files.iter().take(10) {
                        let file_name = std::path::Path::new(path_str)
                            .file_name()
                            .map(|n| n.to_string_lossy().into_owned())
                            .unwrap_or_else(|| path_str.clone());
                        sub = sub.push(
                            button(text(file_name).size(12).font(UI).width(Length::Fill))
                                .style(theme::menu_item)
                                .padding(Padding::from([4.0, 10.0]))
                                .width(Length::Fill)
                                .on_press(Message::RecentProjectSelected(path_str.clone())),
                        );
                    }
                    sub = sub.push(rule());
                    sub = sub.push(menu_item_btn(
                        None,
                        lang.tr("Limpar a lista"),
                        "",
                        Message::ClearRecentFiles,
                    ));
                }
                col = col.push(sub_box(sub));
            }
            col.push(rule())
                .push(menu_item_btn(
                    Some(Icon::Save),
                    lang.tr("Salvar"),
                    "Ctrl+S",
                    Message::SaveDocument,
                ))
                .push(menu_item_btn(
                    Some(Icon::SaveAs),
                    lang.tr("Salvar como..."),
                    "Ctrl+Shift+S",
                    Message::SaveFileDialog,
                ))
                .push(menu_item_btn(
                    None,
                    lang.tr("Salvar uma cópia..."),
                    "Ctrl+Alt+S",
                    Message::SaveCopyDialog,
                ))
                .push(menu_item_btn(
                    None,
                    lang.tr("Salvar tudo"),
                    "",
                    Message::SaveAll,
                ))
                .push(rule())
                .push(menu_item_btn(
                    Some(Icon::ExportPdf),
                    lang.tr("Exportar..."),
                    "Ctrl+E",
                    Message::OpenExportModal,
                ))
                .push(menu_item_btn(
                    None,
                    lang.tr("Exportar área desenhada (PNG)..."),
                    "",
                    Message::ExportDrawnRegionImage(crate::app::ExportFormat::Png),
                ))
                .push(menu_item_btn(
                    None,
                    lang.tr("Exportar área desenhada (BMP)..."),
                    "",
                    Message::ExportDrawnRegionImage(crate::app::ExportFormat::Bmp),
                ))
                .push(menu_item_btn(
                    None,
                    lang.tr("Visualizar impressão"),
                    "",
                    Message::OpenPrintPreview,
                ))
                .push(menu_item_btn(
                    Some(Icon::Print),
                    lang.tr("Imprimir..."),
                    "Ctrl+P",
                    Message::OpenPrintModal,
                ))
                .push(rule())
                .push(menu_item_btn(
                    None,
                    lang.tr("Propriedades do projeto..."),
                    "",
                    Message::OpenProjectPropertiesModal,
                ))
                .push(menu_item_btn(
                    Some(Icon::Close),
                    lang.tr("Fechar"),
                    "Ctrl+W",
                    Message::CloseDocument,
                ))
                .push(menu_item_btn(
                    None,
                    lang.tr("Sair"),
                    "Alt+F4",
                    Message::ExitApplication,
                ))
                .spacing(1)
                .width(320)
                .into()
        }
        ActiveMenu::Editar => column![
            menu_item_btn(
                Some(Icon::Undo),
                lang.tr("Desfazer"),
                "Ctrl+Z",
                Message::Undo
            ),
            menu_item_btn(
                Some(Icon::Redo),
                lang.tr("Refazer"),
                "Ctrl+Y",
                Message::Redo
            ),
            rule(),
            menu_item_btn(Some(Icon::Cut), lang.tr("Recortar"), "Ctrl+X", Message::Cut),
            menu_item_btn(Some(Icon::Copy), lang.tr("Copiar"), "Ctrl+C", Message::Copy),
            menu_item_btn(
                Some(Icon::Paste),
                lang.tr("Colar"),
                "Ctrl+V",
                Message::Paste
            ),
            menu_item_btn(
                None,
                lang.tr("Colar na mesma posição"),
                "Ctrl+Shift+V",
                Message::PasteAtOriginalPos
            ),
            menu_item_btn(
                Some(Icon::Duplicate),
                lang.tr("Duplicar"),
                "Ctrl+D",
                Message::Duplicate
            ),
            menu_item_btn(
                Some(Icon::Delete),
                lang.tr("Excluir"),
                "Delete",
                Message::DeleteSelected
            ),
            rule(),
            menu_item_btn(
                None,
                lang.tr("Selecionar tudo"),
                "Ctrl+A",
                Message::SelectAll
            ),
            menu_item_btn(
                None,
                lang.tr("Desmarcar tudo"),
                "Ctrl+Shift+A",
                Message::DeselectAll
            ),
            menu_item_btn(
                None,
                lang.tr("Inverter a seleção"),
                "",
                Message::InvertSelection
            ),
            rule(),
            menu_item_btn(
                Some(Icon::RotateCw),
                lang.tr("Girar"),
                "R",
                Message::RotateClockwise
            ),
            menu_item_btn(
                Some(Icon::RotateCcw),
                lang.tr("Girar no sentido anti-horário"),
                "Shift+R",
                Message::RotateCounterClockwise
            ),
            menu_item_btn(
                Some(Icon::MirrorH),
                lang.tr("Espelhar na horizontal"),
                "H",
                Message::MirrorHorizontal
            ),
            menu_item_btn(
                Some(Icon::MirrorV),
                lang.tr("Espelhar na vertical"),
                "V",
                Message::MirrorVertical
            ),
            menu_item_btn(None, lang.tr("Alinhar à grade"), "", Message::AlignToGrid),
            menu_item_btn(
                None,
                lang.tr("Mover pela grade"),
                lang.tr("setas"),
                Message::CloseMenu
            ),
            rule(),
            menu_item_btn(
                Some(Icon::Group),
                lang.tr("Agrupar"),
                "Ctrl+G",
                Message::GroupSelected
            ),
            menu_item_btn(
                Some(Icon::Ungroup),
                lang.tr("Desagrupar"),
                "Ctrl+Shift+G",
                Message::UngroupSelected
            ),
            menu_item_btn(
                Some(Icon::Palette),
                lang.tr("Cor..."),
                "",
                Message::ColorElement
            ),
            rule(),
            menu_item_btn(
                None,
                lang.tr("Copiar a TAG e os bornes"),
                "Ctrl+Alt+C",
                Message::CopyElementInfo
            ),
            menu_item_btn(
                None,
                lang.tr("Colar a TAG e os bornes"),
                "Ctrl+Alt+V",
                Message::PasteElementInfo
            ),
            toggle_item_btn(
                app.auto_connect,
                None,
                lang.tr("Conectar fios ao inserir"),
                "",
                Message::ToggleAutoConnect
            ),
            toggle_item_btn(
                app.auto_disconnect,
                None,
                lang.tr("Desconectar fios ao mover"),
                "",
                Message::ToggleAutoDisconnect
            ),
        ]
        .spacing(1)
        .width(330)
        .into(),
        ActiveMenu::Inserir => {
            let mut col = column![
                menu_item_btn(
                    Some(Icon::Search),
                    lang.tr("Buscar peça..."),
                    "/",
                    Message::FocusPartSearch
                ),
                menu_item_btn(
                    None,
                    lang.tr("Repetir a última peça"),
                    "Enter",
                    Message::InsertLastElement
                ),
                rule(),
                menu_item_btn(
                    Some(Icon::WireL),
                    lang.tr("Fio"),
                    "W",
                    Message::SelectTool(EditorTool::DrawWire(4000))
                ),
                menu_item_btn(
                    Some(Icon::WireL),
                    lang.tr("Tubo de ar ou de óleo"),
                    "P",
                    Message::SelectTool(EditorTool::DrawWire(crate::model::TUBO))
                ),
                menu_item_btn(
                    Some(Icon::Junction),
                    lang.tr("Nó de conexão"),
                    "",
                    Message::SelectTool(EditorTool::PlaceJunction)
                ),
                rule(),
                menu_item_btn(
                    Some(Icon::Text),
                    lang.tr("Texto"),
                    "T",
                    Message::SelectTool(EditorTool::PlaceText)
                ),
                menu_item_btn(
                    Some(Icon::TextBox),
                    lang.tr("Campo de texto"),
                    "",
                    Message::SelectTool(EditorTool::PlaceTextField)
                ),
                menu_item_btn(
                    Some(Icon::Image),
                    lang.tr("Imagem..."),
                    "",
                    Message::InsertImageDialog
                ),
                submenu_trigger_btn(Some(Icon::DrawRect), lang.tr("Formas"), "inserir_formas"),
            ];
            if app.open_submenu == Some("inserir_formas") {
                col = col.push(sub_box(
                    column![
                        menu_item_btn(
                            Some(Icon::DrawLine),
                            lang.tr("Linha"),
                            "",
                            Message::SelectTool(EditorTool::DrawGraphicLine)
                        ),
                        menu_item_btn(
                            Some(Icon::DrawRect),
                            lang.tr("Retângulo"),
                            "",
                            Message::SelectTool(EditorTool::DrawGraphicRect)
                        ),
                        menu_item_btn(
                            Some(Icon::DrawCircle),
                            lang.tr("Círculo"),
                            "",
                            Message::SelectTool(EditorTool::DrawGraphicCircle)
                        ),
                        menu_item_btn(
                            Some(Icon::DrawArc),
                            lang.tr("Arco"),
                            "",
                            Message::SelectTool(EditorTool::DrawGraphicArc)
                        ),
                        menu_item_btn(
                            Some(Icon::FillBucket),
                            lang.tr("Preencher"),
                            "",
                            Message::SelectTool(EditorTool::FillBucket)
                        ),
                    ]
                    .spacing(1),
                ));
            }
            col.push(rule())
                .push(menu_item_btn(
                    Some(Icon::Library),
                    lang.tr("Bibliotecas .lib..."),
                    "",
                    Message::OpenLibraryManager,
                ))
                .push(menu_item_btn(
                    None,
                    lang.tr("Editor de símbolos..."),
                    "",
                    Message::OpenSymbolEditor,
                ))
                .spacing(1)
                .width(300)
                .into()
        }
        ActiveMenu::Folha => {
            let mut col = column![
                menu_item_btn(
                    Some(Icon::AddAfter),
                    lang.tr("Nova folha"),
                    "Ctrl+T",
                    Message::AddPageAfter(app.active_page_index)
                ),
                menu_item_btn(
                    Some(Icon::Pencil),
                    lang.tr("Renomear"),
                    "",
                    Message::StartEditingPageName(app.active_page_index)
                ),
                menu_item_btn(
                    Some(Icon::Delete),
                    lang.tr("Excluir esta folha"),
                    "",
                    Message::DeletePage(app.active_page_index)
                ),
                rule(),
                menu_item_btn(
                    Some(Icon::ChevronLeft),
                    lang.tr("Folha anterior"),
                    "Ctrl+PgUp",
                    Message::PrevFolio
                ),
                menu_item_btn(
                    Some(Icon::ChevronRight),
                    lang.tr("Próxima folha"),
                    "Ctrl+PgDn",
                    Message::NextFolio
                ),
                menu_item_btn(
                    Some(Icon::List),
                    lang.tr("Lista de peças"),
                    "",
                    Message::ShowPartsList
                ),
                rule(),
                submenu_trigger_btn(None, lang.tr("Linhas e colunas"), "folha_grade"),
            ];
            if app.open_submenu == Some("folha_grade") {
                col = col.push(sub_box(
                    column![
                        menu_item_btn(None, lang.tr("Adicionar coluna"), "", Message::AddGridCol),
                        menu_item_btn(None, lang.tr("Remover coluna"), "", Message::RemoveGridCol),
                        menu_item_btn(None, lang.tr("Adicionar linha"), "", Message::AddGridRow),
                        menu_item_btn(None, lang.tr("Remover linha"), "", Message::RemoveGridRow),
                    ]
                    .spacing(1),
                ));
            }
            col = col.push(menu_item_btn(
                Some(Icon::Settings),
                lang.tr("Propriedades da folha..."),
                "",
                Message::OpenPagePropertiesModal,
            ));
            if app.pages.len() > 1 {
                col = col.push(rule());
                for (idx, page) in app.pages.iter().enumerate() {
                    col = col.push(toggle_item_btn_owned(
                        idx == app.active_page_index,
                        format!("{} · {}", idx + 1, page.name),
                        Message::SelectFolio(idx),
                    ));
                }
            }
            col.spacing(1).width(300).into()
        }
        ActiveMenu::Simular => column![
            menu_item_btn(
                Some(if app.sim_running {
                    Icon::Stop
                } else {
                    Icon::Play
                }),
                sim_label,
                "F5",
                Message::SimStartStop
            ),
            menu_item_btn(
                Some(Icon::Pause),
                if app.sim_running && app.sim_paused {
                    lang.tr("Continuar")
                } else {
                    lang.tr("Pausa")
                },
                "F6",
                Message::PauseSimulation
            ),
            menu_item_btn(
                Some(Icon::Step),
                lang.tr("Um passo"),
                "F7",
                Message::StepSimulation
            ),
            rule(),
            toggle_item_btn(
                app.sim_all_pages,
                None,
                lang.tr("Simular todas as folhas"),
                "",
                Message::SetSimAllPages(!app.sim_all_pages)
            ),
        ]
        .spacing(1)
        .width(280)
        .into(),
        ActiveMenu::Ver => {
            let mut col = column![
                menu_item_btn(
                    Some(Icon::FitToPage),
                    lang.tr("Ajustar à folha"),
                    "F",
                    Message::FitToPage
                ),
                menu_item_btn(
                    Some(Icon::ZoomReset),
                    lang.tr("Zoom 100 %"),
                    "Ctrl+0",
                    Message::ZoomReset
                ),
                menu_item_btn(
                    None,
                    lang.tr("Tamanho real da folha"),
                    "",
                    Message::ZoomRealSize
                ),
                menu_item_btn(
                    Some(Icon::ZoomIn),
                    lang.tr("Ampliar"),
                    "Ctrl++",
                    Message::ZoomIn
                ),
                menu_item_btn(
                    Some(Icon::ZoomOut),
                    lang.tr("Reduzir"),
                    "Ctrl+-",
                    Message::ZoomOut
                ),
                menu_item_btn(
                    None,
                    lang.tr("Ajustar ao desenho"),
                    "Ctrl+8",
                    Message::ZoomContent
                ),
                menu_item_btn(
                    Some(Icon::ZoomWindow),
                    lang.tr("Zoom em uma área"),
                    "",
                    Message::SelectTool(EditorTool::ZoomWindow)
                ),
                menu_item_btn(
                    Some(Icon::ZoomPrevious),
                    lang.tr("Zoom anterior"),
                    "",
                    Message::ZoomPrevious
                ),
                menu_item_btn(
                    None,
                    lang.tr("Centrar no cursor"),
                    "",
                    Message::CenterOnCursor
                ),
                rule(),
                toggle_item_btn(
                    app.show_grid,
                    None,
                    lang.tr("Mostrar grade"),
                    "",
                    Message::ToggleGrid(!app.show_grid)
                ),
                toggle_item_btn(
                    app.snap_to_grid,
                    None,
                    lang.tr("Ajustar à grade"),
                    "",
                    Message::ToggleSnap
                ),
                submenu_trigger_btn(None, lang.tr("Espaçamento da grade"), "ver_passo"),
            ];
            if app.open_submenu == Some("ver_passo") {
                col = col.push(sub_box(
                    iced::widget::Column::with_children(GridDensity::ALL.map(|d| {
                        toggle_item_btn(
                            app.grid_density == d,
                            None,
                            lang.tr(d.short_label()),
                            "",
                            Message::SetGridDensity(d),
                        )
                        .into()
                    }))
                    .spacing(1),
                ));
            }
            col = col.push(submenu_trigger_btn(
                None,
                lang.tr("Espessura dos fios"),
                "ver_espessura",
            ));
            if app.open_submenu == Some("ver_espessura") {
                let level = app.doc.settings.line_thickness;
                col = col.push(sub_box(
                    iced::widget::Column::with_children(
                        rustsimu_core::wires::WIRE_THICKNESSES.map(|(l, name)| {
                            toggle_item_btn(
                                level == l,
                                None,
                                lang.tr(name),
                                "",
                                Message::SetProjectWireThickness(l),
                            )
                            .into()
                        }),
                    )
                    .spacing(1),
                ));
            }
            col = col
                .push(rule())
                .push(toggle_item_btn(
                    app.show_texts,
                    None,
                    lang.tr("TAGs e textos"),
                    "",
                    Message::ToggleShowTexts,
                ))
                .push(toggle_item_btn(
                    app.show_terminals,
                    None,
                    lang.tr("Números dos bornes"),
                    "",
                    Message::ToggleShowTerminals,
                ))
                .push(toggle_item_btn(
                    app.show_cajetin,
                    None,
                    lang.tr("Carimbo da folha"),
                    "",
                    Message::ToggleShowCajetin,
                ))
                .push(submenu_trigger_btn(
                    None,
                    lang.tr("Guias e ajudas"),
                    "ver_guias",
                ));
            if app.open_submenu == Some("ver_guias") {
                col = col.push(sub_box(
                    column![
                        toggle_item_btn(
                            app.show_full_crosshair,
                            None,
                            lang.tr("Mira em toda a folha"),
                            "",
                            Message::ToggleFullCrosshair
                        ),
                        toggle_item_btn(
                            app.show_alignment_guides,
                            None,
                            lang.tr("Guias de alinhamento"),
                            "",
                            Message::ToggleAlignmentGuides
                        ),
                        toggle_item_btn(
                            app.show_text_grid,
                            None,
                            lang.tr("Grade de texto"),
                            "",
                            Message::ToggleTextGrid
                        ),
                        toggle_item_btn(
                            app.keep_headers_visible,
                            None,
                            lang.tr("Cabeçalhos sempre visíveis"),
                            "",
                            Message::ToggleKeepHeadersVisible
                        ),
                        toggle_item_btn(
                            app.show_cell_bounds,
                            None,
                            lang.tr("Limites das células"),
                            "",
                            Message::ToggleCellBounds
                        ),
                    ]
                    .spacing(1),
                ));
            }
            col = col.push(submenu_trigger_btn(
                None,
                lang.tr("Fundo da folha"),
                "ver_fundo",
            ));
            if app.open_submenu == Some("ver_fundo") {
                let bg = app.doc.settings.sheet_bg_color;
                col = col.push(sub_box(
                    iced::widget::Column::with_children(crate::pages::SHEET_BACKGROUNDS.map(
                        |(color, name)| {
                            toggle_item_btn(
                                bg == color,
                                None,
                                lang.tr(name),
                                "",
                                Message::SetSheetBgPreset(color),
                            )
                            .into()
                        },
                    ))
                    .spacing(1),
                ));
            }
            col = col
                .push(rule())
                .push(toggle_item_btn(
                    app.theme_mode == ThemeMode::Light,
                    None,
                    lang.tr("Tema claro"),
                    "",
                    Message::SetThemeMode(ThemeMode::Light),
                ))
                .push(toggle_item_btn(
                    app.theme_mode == ThemeMode::Dark,
                    None,
                    lang.tr("Tema escuro"),
                    "",
                    Message::SetThemeMode(ThemeMode::Dark),
                ))
                .push(toggle_item_btn(
                    app.theme_mode == ThemeMode::System,
                    None,
                    lang.tr("Tema do sistema"),
                    "",
                    Message::SetThemeMode(ThemeMode::System),
                ))
                .push(rule())
                .push(toggle_item_btn(
                    !app.plain_wires,
                    None,
                    lang.tr("Mostrar as cores dos condutores"),
                    "",
                    Message::TogglePlainWires,
                ))
                .push(menu_item_btn(
                    None,
                    lang.tr("Cores dos condutores…"),
                    "",
                    Message::OpenWireColors,
                ))
                .push(submenu_trigger_btn(None, lang.tr("Idioma"), "ver_idioma"));
            if app.open_submenu == Some("ver_idioma") {
                let languages = crate::i18n::AppLanguage::ALL.into_iter().map(|lang| {
                    toggle_item_btn(
                        app.language == lang,
                        None,
                        lang.label(),
                        "",
                        Message::SetLanguage(lang),
                    )
                    .into()
                });
                col = col.push(sub_box(column(languages).spacing(1)));
            }
            col.push(rule())
                .push(toggle_item_btn(
                    !app.left_dock_collapsed,
                    None,
                    lang.tr("Biblioteca"),
                    "",
                    Message::ToggleLeftDockCollapse,
                ))
                .push(toggle_item_btn(
                    app.focus_canvas,
                    None,
                    lang.tr("Apenas a folha"),
                    "",
                    Message::ToggleFocusCanvas,
                ))
                .push(menu_item_btn(
                    Some(Icon::Settings),
                    lang.tr("Configurações..."),
                    "",
                    Message::OpenSettingsModal,
                ))
                .spacing(1)
                .width(300)
                .into()
        }
        ActiveMenu::Ajuda => column![
            menu_item_btn(
                Some(Icon::Keyboard),
                lang.tr("Atalhos de teclado e mouse"),
                "F1",
                Message::OpenShortcutsModal
            ),
            menu_item_btn(
                None,
                lang.tr("Abrir exemplo de partida direta"),
                "",
                Message::LoadPresetDol
            ),
            rule(),
            menu_item_btn(
                Some(Icon::Info),
                lang.tr("Sobre o RustSimu"),
                "",
                Message::ShowAbout
            ),
        ]
        .spacing(1)
        .width(300)
        .into(),
    };

    row![
        Space::with_width(menu_offset(menu, lang)),
        container(iced::widget::scrollable(items))
            .style(theme::dropdown_menu)
            .padding(Padding::from([6.0, 6.0])),
        horizontal_space(),
    ]
    .width(Length::Fill)
    .into()
}
