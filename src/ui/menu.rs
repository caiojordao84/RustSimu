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
pub const MENUS: [(ActiveMenu, &str); 7] = [
    (ActiveMenu::Ficheiro, "Ficheiro"),
    (ActiveMenu::Editar, "Editar"),
    (ActiveMenu::Inserir, "Inserir"),
    (ActiveMenu::Folha, "Folha"),
    (ActiveMenu::Simular, "Simular"),
    (ActiveMenu::Ver, "Ver"),
    (ActiveMenu::Ajuda, "Ajuda"),
];

const BRAND_W: f32 = 76.0;

fn label_width(label: &str) -> f32 {
    label.chars().count() as f32 * 7.0 + 16.0
}

/// Distância do canto esquerdo da janela até ao botão do menu.
fn menu_offset(menu: ActiveMenu) -> f32 {
    let mut x = 12.0 + BRAND_W + 10.0;
    for (m, label) in MENUS {
        if m == menu {
            break;
        }
        x += label_width(label) + 2.0;
    }
    x
}

pub fn view_menubar<'a>(app: &'a CadeSimuApp) -> Element<'a, Message> {
    let t = tokens(&app.theme());

    let brand = container(text("RustSimu").size(13).font(Font {
        weight: iced::font::Weight::Bold,
        ..UI
    }))
    .width(Length::Fixed(BRAND_W));

    let mut menus = row![].spacing(2).align_y(Alignment::Center);
    for (menu, label) in MENUS {
        let is_open = app.open_menu == Some(menu);
        menus = menus.push(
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
        .unwrap_or("Sem nome");

    let mut right = row![text(file_name).size(12).font(UI).color(t.text2)]
        .spacing(6)
        .align_y(Alignment::Center);
    if app.is_modified {
        right = right.push(container(Space::new(7, 7)).style(theme::status_dot(t.accent)));
    }

    container(
        row![brand, menus, horizontal_space(), right]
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
        "Parar a simulação"
    } else {
        "Simular"
    };

    let items: Element<'_, Message> = match menu {
        ActiveMenu::Ficheiro => {
            let mut col = column![
                menu_item_btn(Some(Icon::New), "Novo", "Ctrl+N", Message::NewDocument),
                menu_item_btn(
                    Some(Icon::Open),
                    "Abrir...",
                    "Ctrl+O",
                    Message::OpenFileDialog
                ),
                submenu_trigger_btn(Some(Icon::Folder), "Recentes", "ficheiro_recentes"),
            ];
            if app.open_submenu == Some("ficheiro_recentes") {
                let mut sub = column![].spacing(2);
                if app.recent_files.is_empty() {
                    sub = sub.push(
                        container(text("Nenhum ficheiro recente").size(11.5).color(t.text2))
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
                        "Limpar a lista",
                        "",
                        Message::ClearRecentFiles,
                    ));
                }
                col = col.push(sub_box(sub));
            }
            col.push(rule())
                .push(menu_item_btn(
                    Some(Icon::Save),
                    "Guardar",
                    "Ctrl+S",
                    Message::SaveDocument,
                ))
                .push(menu_item_btn(
                    Some(Icon::SaveAs),
                    "Guardar como...",
                    "Ctrl+Shift+S",
                    Message::SaveFileDialog,
                ))
                .push(menu_item_btn(
                    None,
                    "Guardar uma cópia...",
                    "Ctrl+Alt+S",
                    Message::SaveCopyDialog,
                ))
                .push(menu_item_btn(None, "Guardar tudo", "", Message::SaveAll))
                .push(rule())
                .push(menu_item_btn(
                    Some(Icon::ExportPdf),
                    "Exportar...",
                    "Ctrl+E",
                    Message::OpenExportModal,
                ))
                .push(menu_item_btn(
                    None,
                    "Exportar a zona desenhada (PNG)...",
                    "",
                    Message::ExportDrawnRegionImage(crate::app::ExportFormat::Png),
                ))
                .push(menu_item_btn(
                    None,
                    "Exportar a zona desenhada (BMP)...",
                    "",
                    Message::ExportDrawnRegionImage(crate::app::ExportFormat::Bmp),
                ))
                .push(menu_item_btn(
                    None,
                    "Pré-visualizar a impressão",
                    "",
                    Message::OpenPrintPreview,
                ))
                .push(menu_item_btn(
                    Some(Icon::Print),
                    "Imprimir...",
                    "Ctrl+P",
                    Message::OpenPrintModal,
                ))
                .push(rule())
                .push(menu_item_btn(
                    None,
                    "Propriedades do projeto...",
                    "",
                    Message::OpenProjectPropertiesModal,
                ))
                .push(menu_item_btn(
                    Some(Icon::Close),
                    "Fechar",
                    "Ctrl+W",
                    Message::CloseDocument,
                ))
                .push(menu_item_btn(
                    None,
                    "Sair",
                    "Alt+F4",
                    Message::ExitApplication,
                ))
                .spacing(1)
                .width(320)
                .into()
        }
        ActiveMenu::Editar => column![
            menu_item_btn(Some(Icon::Undo), "Desfazer", "Ctrl+Z", Message::Undo),
            menu_item_btn(Some(Icon::Redo), "Refazer", "Ctrl+Y", Message::Redo),
            rule(),
            menu_item_btn(Some(Icon::Cut), "Cortar", "Ctrl+X", Message::Cut),
            menu_item_btn(Some(Icon::Copy), "Copiar", "Ctrl+C", Message::Copy),
            menu_item_btn(Some(Icon::Paste), "Colar", "Ctrl+V", Message::Paste),
            menu_item_btn(
                None,
                "Colar no mesmo sítio",
                "Ctrl+Shift+V",
                Message::PasteAtOriginalPos
            ),
            menu_item_btn(
                Some(Icon::Duplicate),
                "Duplicar",
                "Ctrl+D",
                Message::Duplicate
            ),
            menu_item_btn(
                Some(Icon::Delete),
                "Apagar",
                "Delete",
                Message::DeleteSelected
            ),
            rule(),
            menu_item_btn(None, "Selecionar tudo", "Ctrl+A", Message::SelectAll),
            menu_item_btn(
                None,
                "Anular a seleção",
                "Ctrl+Shift+A",
                Message::DeselectAll
            ),
            menu_item_btn(None, "Inverter a seleção", "", Message::InvertSelection),
            rule(),
            menu_item_btn(Some(Icon::RotateCw), "Rodar", "R", Message::RotateClockwise),
            menu_item_btn(
                Some(Icon::RotateCcw),
                "Rodar ao contrário",
                "Shift+R",
                Message::RotateCounterClockwise
            ),
            menu_item_btn(
                Some(Icon::MirrorH),
                "Espelhar na horizontal",
                "H",
                Message::MirrorHorizontal
            ),
            menu_item_btn(
                Some(Icon::MirrorV),
                "Espelhar na vertical",
                "V",
                Message::MirrorVertical
            ),
            menu_item_btn(None, "Alinhar à grelha", "", Message::AlignToGrid),
            menu_item_btn(None, "Mover pela grelha", "setas", Message::CloseMenu),
            rule(),
            menu_item_btn(
                Some(Icon::Group),
                "Agrupar",
                "Ctrl+G",
                Message::GroupSelected
            ),
            menu_item_btn(
                Some(Icon::Ungroup),
                "Desagrupar",
                "Ctrl+Shift+G",
                Message::UngroupSelected
            ),
            menu_item_btn(Some(Icon::Palette), "Cor...", "", Message::ColorElement),
            rule(),
            menu_item_btn(
                None,
                "Copiar a TAG e os bornes",
                "Ctrl+Alt+C",
                Message::CopyElementInfo
            ),
            menu_item_btn(
                None,
                "Colar a TAG e os bornes",
                "Ctrl+Alt+V",
                Message::PasteElementInfo
            ),
            toggle_item_btn(
                app.auto_connect,
                None,
                "Ligar fios aos bornes ao colocar",
                "",
                Message::ToggleAutoConnect
            ),
            toggle_item_btn(
                app.auto_disconnect,
                None,
                "Desligar fios ao mover",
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
                    "Procurar peça...",
                    "/",
                    Message::FocusPartSearch
                ),
                menu_item_btn(
                    None,
                    "Repetir a última peça",
                    "Enter",
                    Message::InsertLastElement
                ),
                rule(),
                menu_item_btn(
                    Some(Icon::WireL),
                    "Fio",
                    "W",
                    Message::SelectTool(EditorTool::DrawWire(4000))
                ),
                menu_item_btn(
                    Some(Icon::WireL),
                    "Tubo de ar ou de óleo",
                    "P",
                    Message::SelectTool(EditorTool::DrawWire(crate::model::TUBO))
                ),
                menu_item_btn(
                    Some(Icon::Junction),
                    "Nó de ligação",
                    "",
                    Message::SelectTool(EditorTool::PlaceJunction)
                ),
                rule(),
                menu_item_btn(
                    Some(Icon::Text),
                    "Texto",
                    "T",
                    Message::SelectTool(EditorTool::PlaceText)
                ),
                menu_item_btn(
                    Some(Icon::TextBox),
                    "Campo de texto",
                    "",
                    Message::SelectTool(EditorTool::PlaceTextField)
                ),
                menu_item_btn(
                    Some(Icon::Image),
                    "Imagem...",
                    "",
                    Message::InsertImageDialog
                ),
                submenu_trigger_btn(Some(Icon::DrawRect), "Formas", "inserir_formas"),
            ];
            if app.open_submenu == Some("inserir_formas") {
                col = col.push(sub_box(
                    column![
                        menu_item_btn(
                            Some(Icon::DrawLine),
                            "Linha",
                            "",
                            Message::SelectTool(EditorTool::DrawGraphicLine)
                        ),
                        menu_item_btn(
                            Some(Icon::DrawRect),
                            "Retângulo",
                            "",
                            Message::SelectTool(EditorTool::DrawGraphicRect)
                        ),
                        menu_item_btn(
                            Some(Icon::DrawCircle),
                            "Círculo",
                            "",
                            Message::SelectTool(EditorTool::DrawGraphicCircle)
                        ),
                        menu_item_btn(
                            Some(Icon::DrawArc),
                            "Arco",
                            "",
                            Message::SelectTool(EditorTool::DrawGraphicArc)
                        ),
                        menu_item_btn(
                            Some(Icon::FillBucket),
                            "Preencher",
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
                    "Bibliotecas .lib...",
                    "",
                    Message::OpenLibraryManager,
                ))
                .push(menu_item_btn(
                    None,
                    "Editor de símbolos...",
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
                    "Nova folha",
                    "Ctrl+T",
                    Message::AddPageAfter(app.active_page_index)
                ),
                menu_item_btn(
                    Some(Icon::Pencil),
                    "Mudar o nome",
                    "",
                    Message::StartEditingPageName(app.active_page_index)
                ),
                menu_item_btn(
                    Some(Icon::Delete),
                    "Apagar esta folha",
                    "",
                    Message::DeletePage(app.active_page_index)
                ),
                rule(),
                menu_item_btn(
                    Some(Icon::ChevronLeft),
                    "Folha anterior",
                    "Ctrl+PgUp",
                    Message::PrevFolio
                ),
                menu_item_btn(
                    Some(Icon::ChevronRight),
                    "Folha seguinte",
                    "Ctrl+PgDn",
                    Message::NextFolio
                ),
                menu_item_btn(
                    Some(Icon::List),
                    "Lista de peças",
                    "",
                    Message::ShowPartsList
                ),
                rule(),
                submenu_trigger_btn(None, "Linhas e colunas", "folha_grade"),
            ];
            if app.open_submenu == Some("folha_grade") {
                col = col.push(sub_box(
                    column![
                        menu_item_btn(None, "Acrescentar coluna", "", Message::AddGridCol),
                        menu_item_btn(None, "Tirar coluna", "", Message::RemoveGridCol),
                        menu_item_btn(None, "Acrescentar linha", "", Message::AddGridRow),
                        menu_item_btn(None, "Tirar linha", "", Message::RemoveGridRow),
                    ]
                    .spacing(1),
                ));
            }
            col = col.push(menu_item_btn(
                Some(Icon::Settings),
                "Propriedades da folha...",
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
                    "Continuar"
                } else {
                    "Pausa"
                },
                "F6",
                Message::PauseSimulation
            ),
            menu_item_btn(Some(Icon::Step), "Um passo", "F7", Message::StepSimulation),
            rule(),
            toggle_item_btn(
                app.sim_all_pages,
                None,
                "Calcular todas as folhas",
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
                    "Ajustar à folha",
                    "F",
                    Message::FitToPage
                ),
                menu_item_btn(
                    Some(Icon::ZoomReset),
                    "Zoom 100 %",
                    "Ctrl+0",
                    Message::ZoomReset
                ),
                menu_item_btn(Some(Icon::ZoomIn), "Ampliar", "Ctrl++", Message::ZoomIn),
                menu_item_btn(Some(Icon::ZoomOut), "Reduzir", "Ctrl+-", Message::ZoomOut),
                menu_item_btn(None, "Zoom ao desenho", "Ctrl+8", Message::ZoomContent),
                menu_item_btn(
                    Some(Icon::ZoomWindow),
                    "Zoom a uma zona",
                    "",
                    Message::SelectTool(EditorTool::ZoomWindow)
                ),
                menu_item_btn(
                    Some(Icon::ZoomPrevious),
                    "Zoom anterior",
                    "",
                    Message::ZoomPrevious
                ),
                rule(),
                toggle_item_btn(
                    app.show_grid,
                    None,
                    "Mostrar a grelha",
                    "",
                    Message::ToggleGrid(!app.show_grid)
                ),
                toggle_item_btn(
                    app.snap_to_grid,
                    None,
                    "Encaixar na grelha",
                    "",
                    Message::ToggleSnap
                ),
                submenu_trigger_btn(None, "Passo da grelha", "ver_passo"),
            ];
            if app.open_submenu == Some("ver_passo") {
                col = col.push(sub_box(
                    column![
                        toggle_item_btn(
                            app.grid_density == GridDensity::Fine,
                            None,
                            "Fino (2 mm)",
                            "",
                            Message::SetGridDensity(GridDensity::Fine)
                        ),
                        toggle_item_btn(
                            app.grid_density == GridDensity::Medium,
                            None,
                            "Médio (4 mm)",
                            "",
                            Message::SetGridDensity(GridDensity::Medium)
                        ),
                        toggle_item_btn(
                            app.grid_density == GridDensity::Coarse,
                            None,
                            "Largo (8 mm)",
                            "",
                            Message::SetGridDensity(GridDensity::Coarse)
                        ),
                    ]
                    .spacing(1),
                ));
            }
            col = col
                .push(rule())
                .push(toggle_item_btn(
                    app.show_texts,
                    None,
                    "TAGs e textos",
                    "",
                    Message::ToggleShowTexts,
                ))
                .push(toggle_item_btn(
                    app.show_terminals,
                    None,
                    "Números dos bornes",
                    "",
                    Message::ToggleShowTerminals,
                ))
                .push(toggle_item_btn(
                    app.show_cajetin,
                    None,
                    "Legenda da folha",
                    "",
                    Message::ToggleShowCajetin,
                ))
                .push(submenu_trigger_btn(None, "Guias e ajudas", "ver_guias"));
            if app.open_submenu == Some("ver_guias") {
                col = col.push(sub_box(
                    column![
                        toggle_item_btn(
                            app.show_full_crosshair,
                            None,
                            "Mira em toda a folha",
                            "",
                            Message::ToggleFullCrosshair
                        ),
                        toggle_item_btn(
                            app.show_alignment_guides,
                            None,
                            "Guias de alinhamento",
                            "",
                            Message::ToggleAlignmentGuides
                        ),
                        toggle_item_btn(
                            app.show_text_grid,
                            None,
                            "Grelha de texto",
                            "",
                            Message::ToggleTextGrid
                        ),
                        toggle_item_btn(
                            app.keep_headers_visible,
                            None,
                            "Cabeçalhos sempre visíveis",
                            "",
                            Message::ToggleKeepHeadersVisible
                        ),
                        toggle_item_btn(
                            app.show_cell_bounds,
                            None,
                            "Limites das células",
                            "",
                            Message::ToggleCellBounds
                        ),
                    ]
                    .spacing(1),
                ));
            }
            col = col.push(submenu_trigger_btn(None, "Fundo da folha", "ver_fundo"));
            if app.open_submenu == Some("ver_fundo") {
                let bg = app.doc.settings.sheet_bg_color;
                col = col.push(sub_box(
                    column![
                        toggle_item_btn(
                            bg.is_none(),
                            None,
                            "Do tema",
                            "",
                            Message::SetSheetBgPreset(None)
                        ),
                        toggle_item_btn(
                            bg == Some(0xFFFFFF),
                            None,
                            "Branco",
                            "",
                            Message::SetSheetBgPreset(Some(0xFFFFFF))
                        ),
                        toggle_item_btn(
                            bg == Some(0xFAF5E4),
                            None,
                            "Creme",
                            "",
                            Message::SetSheetBgPreset(Some(0xFAF5E4))
                        ),
                        toggle_item_btn(
                            bg == Some(0xEAF2FA),
                            None,
                            "Azul claro",
                            "",
                            Message::SetSheetBgPreset(Some(0xEAF2FA))
                        ),
                    ]
                    .spacing(1),
                ));
            }
            col = col
                .push(rule())
                .push(toggle_item_btn(
                    app.theme_mode == ThemeMode::Light,
                    None,
                    "Tema claro",
                    "",
                    Message::SetThemeMode(ThemeMode::Light),
                ))
                .push(toggle_item_btn(
                    app.theme_mode == ThemeMode::Dark,
                    None,
                    "Tema escuro",
                    "",
                    Message::SetThemeMode(ThemeMode::Dark),
                ))
                .push(toggle_item_btn(
                    app.theme_mode == ThemeMode::System,
                    None,
                    "Tema do sistema",
                    "",
                    Message::SetThemeMode(ThemeMode::System),
                ))
                .push(menu_item_btn(
                    None,
                    "Cores dos condutores…",
                    "",
                    Message::OpenWireColors,
                ))
                .push(submenu_trigger_btn(None, "Idioma", "ver_idioma"));
            if app.open_submenu == Some("ver_idioma") {
                use crate::i18n::AppLanguage as L;
                col = col.push(sub_box(
                    column![
                        toggle_item_btn(
                            app.language == L::Pt,
                            None,
                            "Português",
                            "",
                            Message::SetLanguage(L::Pt)
                        ),
                        toggle_item_btn(
                            app.language == L::Es,
                            None,
                            "Español",
                            "",
                            Message::SetLanguage(L::Es)
                        ),
                        toggle_item_btn(
                            app.language == L::En,
                            None,
                            "English",
                            "",
                            Message::SetLanguage(L::En)
                        ),
                        toggle_item_btn(
                            app.language == L::Fr,
                            None,
                            "Français",
                            "",
                            Message::SetLanguage(L::Fr)
                        ),
                        toggle_item_btn(
                            app.language == L::It,
                            None,
                            "Italiano",
                            "",
                            Message::SetLanguage(L::It)
                        ),
                    ]
                    .spacing(1),
                ));
            }
            col.push(rule())
                .push(toggle_item_btn(
                    !app.left_dock_collapsed,
                    None,
                    "Biblioteca",
                    "",
                    Message::ToggleLeftDockCollapse,
                ))
                .push(toggle_item_btn(
                    app.focus_canvas,
                    None,
                    "Só a folha",
                    "",
                    Message::ToggleFocusCanvas,
                ))
                .push(menu_item_btn(
                    Some(Icon::Settings),
                    "Configurações...",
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
                "Atalhos de teclado e rato",
                "F1",
                Message::OpenShortcutsModal
            ),
            menu_item_btn(
                None,
                "Abrir o exemplo: partida direta",
                "",
                Message::LoadPresetDol
            ),
            rule(),
            menu_item_btn(Some(Icon::Info), "Sobre o RustSimu", "", Message::ShowAbout),
        ]
        .spacing(1)
        .width(300)
        .into(),
    };

    row![
        Space::with_width(menu_offset(menu)),
        container(items)
            .style(theme::dropdown_menu)
            .padding(Padding::from([6.0, 6.0])),
        horizontal_space(),
    ]
    .width(Length::Fill)
    .into()
}
