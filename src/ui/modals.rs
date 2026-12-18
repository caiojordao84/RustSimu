use iced::widget::{
    button, checkbox, column, container, horizontal_rule, horizontal_space, mouse_area, pick_list,
    row, scrollable, slider, stack, svg, text, text_editor, text_input, vertical_space, Space,
};
use iced::{Alignment, Element, Font, Length, Padding};

use crate::app::{CadeSimuApp, ExportFormat, ExportPageOption, ExportScope, Message};
use crate::model::GridDensity;
use crate::theme::{self, tokens, ThemeMode, MONO, UI};

/// Envolve um cartão de modal em overlay escuro centralizado e clique-fora para fechar.
pub fn wrap_modal<'a>(
    card: impl Into<Element<'a, Message>>,
    on_close: Message,
) -> Element<'a, Message> {
    let modal_backdrop = mouse_area(
        container(Space::new(Length::Fill, Length::Fill))
            .style(theme::modal_backdrop)
            .width(Length::Fill)
            .height(Length::Fill),
    )
    .on_press(on_close);

    stack![
        modal_backdrop,
        container(
            column![
                vertical_space(),
                row![horizontal_space(), card.into(), horizontal_space()]
                    .align_y(Alignment::Center),
                vertical_space(),
            ]
            .width(Length::Fill)
            .height(Length::Fill)
        )
        .width(Length::Fill)
        .height(Length::Fill),
    ]
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

/// Oferece a recuperação de um projeto que não foi salvo numa sessão anterior.
pub fn view_recovery_modal<'a>(
    app: &'a CadeSimuApp,
    copy: &'a crate::recovery::RecoveryCopy,
) -> Element<'a, Message> {
    let t = tokens(&app.theme());
    let items: usize = copy.project.pages.iter().map(|p| p.doc.items.len()).sum();
    let bold = Font {
        weight: iced::font::Weight::Bold,
        ..UI
    };

    let mut content = column![
        text("Recuperar projeto não salvo?").size(16).font(bold),
        text(copy.display_name()).size(13),
        text(format!(
            "{} folha(s), {items} elementos, guardado {}",
            copy.project.pages.len(),
            copy.age_label()
        ))
        .size(11.5)
        .color(t.text2),
        text("O RustSimu fechou com alterações por salvar. O arquivo original não é alterado.")
            .size(11.5)
            .color(t.text2),
    ]
    .spacing(8);
    if app.is_modified {
        content = content.push(
            text("Salve o projeto aberto antes de recuperar.")
                .size(11.5)
                .color(t.amber),
        );
    }

    let choice = |label: &'a str| button(text(label).size(12).font(UI)).padding([6.0, 14.0]);
    content = content.push(
        row![
            choice("Descartar")
                .style(theme::danger)
                .on_press(Message::DiscardRecovery),
            horizontal_space(),
            choice("Decidir depois")
                .style(theme::tool)
                .on_press(Message::PostponeRecovery),
            choice("Recuperar")
                .style(theme::primary)
                .on_press_maybe((!app.is_modified).then_some(Message::RestoreRecovery)),
        ]
        .spacing(8),
    );

    let card = container(content.width(460))
        .style(theme::dropdown_menu)
        .padding(Padding::from([16.0, 20.0]));
    wrap_modal(card, Message::PostponeRecovery)
}

/// Renderiza o modal "Sobre o RustSimu" em camada overlay elevada.
pub fn view_about_modal<'a>(app: &'a CadeSimuApp) -> Element<'a, Message> {
    let t = tokens(&app.theme());

    let about_card = container(
        column![
            row![
                crate::icons::view_icon(crate::icons::Icon::Bolt, 24, t.primary),
                column![
                    text("RustSimu").size(18).font(Font {
                        weight: iced::font::Weight::Bold,
                        ..UI
                    }),
                    text("Simulador e Editor CAD Elétrico e Industrial de Alta Performance em Rust")
                        .size(11.5)
                        .color(t.text2),
                ]
                .spacing(2),
                horizontal_space(),
                button(crate::icons::view_icon(crate::icons::Icon::Close, 13, t.text2))
                    .style(theme::tool)
                    .padding(Padding::from([4.0, 6.0]))
                    .on_press(Message::CloseAbout),
            ]
            .align_y(Alignment::Center),
            horizontal_rule(1),
            text("Recursos e Conformidade Técnica:").size(12).font(Font {
                weight: iced::font::Weight::Semibold,
                ..UI
            }),
            text("- Suporte completo a arquivos CADe_SIMU (.cad) e esquemas industriais multipáginas do QElectroTech (.qet).\n- Exportação e importação em formatos modernos abertos (.json, .toml).\n- Conformidade com normas de numeração IEC 60947-1 e identificação IEC 81346.\n- Motor de simulação física em tempo real para comando, potência trifásica, motores, inversores e softstarters.\n- Arquitetura 100% nativa em Rust com interface reativa acelerada por GPU.")
                .size(11.5)
                .color(t.text),
            horizontal_rule(1),
            row![
                horizontal_space(),
                button(text("OK / Fechar").size(12).font(UI))
                    .style(theme::primary)
                    .padding(Padding::from([6.0, 16.0]))
                    .on_press(Message::CloseAbout),
            ]
        ]
        .spacing(10)
        .width(540),
    )
    .style(theme::dropdown_menu)
    .padding(Padding::from([16.0, 20.0]));

    wrap_modal(about_card, Message::CloseAbout)
}

/// Renderiza o modal de exportação de esquemas (Decisão D1).
pub fn view_export_modal<'a>(app: &'a CadeSimuApp) -> Element<'a, Message> {
    let t = tokens(&app.theme());

    let page_options: Vec<ExportPageOption> = app
        .pages
        .iter()
        .enumerate()
        .map(|(i, p)| ExportPageOption {
            index: i,
            label: format!("Folha {}: {}", i + 1, p.name),
        })
        .collect();

    let current_page_opt = page_options
        .iter()
        .find(|p| p.index == app.export_page_index)
        .cloned()
        .or_else(|| page_options.first().cloned());

    let is_cad = app.export_format == ExportFormat::Cad;
    let is_multipage = app.pages.len() > 1;
    let valid_scopes = ExportScope::valid_scopes(app.export_format, is_multipage);

    let mut modal_content = column![
        row![
            crate::icons::view_icon(crate::icons::Icon::ExportPdf, 22, t.primary),
            column![
                text("Exportar Esquema Elétrico").size(17).font(Font {
                    weight: iced::font::Weight::Bold,
                    ..UI
                }),
                text("Exporte para PNG, JPG, BMP, SVG, DXF, CADe (.cad), FluidSIM (.ct) ou PDF")
                    .size(11.5)
                    .color(t.text2),
            ]
            .spacing(2),
            horizontal_space(),
            button(crate::icons::view_icon(
                crate::icons::Icon::Close,
                13,
                t.text2
            ))
            .style(theme::tool)
            .padding(Padding::from([4.0, 6.0]))
            .on_press(Message::CloseExportModal),
        ]
        .align_y(Alignment::Center),
        horizontal_rule(1),
        // 1. Formato
        column![
            text("Formato de Exportação:").size(12).font(Font {
                weight: iced::font::Weight::Semibold,
                ..UI
            }),
            pick_list(
                &ExportFormat::ALL[..],
                Some(app.export_format),
                Message::SelectExportFormat,
            )
            .text_size(12.0)
            .padding(Padding::from([5.0, 8.0]))
            .width(Length::Fill),
        ]
        .spacing(4),
        // 2. Escopo
        column![
            text("Abrangência / Escopo:").size(12).font(Font {
                weight: iced::font::Weight::Semibold,
                ..UI
            }),
            pick_list(
                valid_scopes,
                Some(app.export_scope),
                Message::SelectExportScope,
            )
            .text_size(12.0)
            .padding(Padding::from([5.0, 8.0]))
            .width(Length::Fill),
        ]
        .spacing(4),
    ]
    .spacing(12);

    // Se escopo for Página:
    if app.export_scope == ExportScope::Page {
        if is_multipage {
            let page_picker = column![
                text("Selecione a Folha a Exportar:").size(12).font(Font {
                    weight: iced::font::Weight::Semibold,
                    ..UI
                }),
                pick_list(page_options, current_page_opt, |opt| {
                    Message::SelectExportPage(opt.index)
                },)
                .text_size(12.0)
                .padding(Padding::from([5.0, 8.0]))
                .width(Length::Fill),
            ]
            .spacing(4);
            modal_content = modal_content.push(page_picker);
        } else {
            let single_page_info = text(format!(
                "Folha a ser exportada: Folha 1 ({})",
                app.pages
                    .first()
                    .map(|p| p.name.as_str())
                    .unwrap_or("Principal")
            ))
            .size(11.5)
            .color(t.text2);
            modal_content = modal_content.push(single_page_info);
        }
    }

    // Se escopo for Seleção:
    if app.export_scope == ExportScope::Selection {
        let sel_info = if let Some(id) = app.selected_id {
            let item_label = app
                .doc
                .items
                .iter()
                .find(|i| i.id == id)
                .map(|i| {
                    if !i.tag.is_empty() {
                        format!("{} (Tipo {})", i.tag, i.tipo)
                    } else {
                        format!("Item #{} (Tipo {})", i.id, i.tipo)
                    }
                })
                .unwrap_or_else(|| format!("Item #{id}"));

            container(
                row![
                    crate::icons::view_icon(crate::icons::Icon::Info, 16, t.primary),
                    column![
                        text(format!("Exportando elemento selecionado: {item_label}"))
                            .size(11.5)
                            .font(Font {
                                weight: iced::font::Weight::Bold,
                                ..UI
                            })
                            .color(t.primary),
                        text("As dimensões do arquivo gerado serão calculadas dinamicamente com base nas bordas do componente.")
                            .size(11.0)
                            .color(t.text2),
                    ]
                    .spacing(2),
                ]
                .spacing(8)
                .align_y(Alignment::Start),
            )
            .style(theme::card)
            .padding(Padding::from([8.0, 10.0]))
        } else {
            container(
                row![
                    crate::icons::view_icon(crate::icons::Icon::Info, 16, t.amber),
                    column![
                        text("Nenhum elemento selecionado na tela!")
                            .size(11.5)
                            .font(Font {
                                weight: iced::font::Weight::Bold,
                                ..UI
                            })
                            .color(t.amber),
                        text("Clique em um componente no canvas antes de exportar a seleção, ou alterne o escopo para Folha Atual.")
                            .size(11.0)
                            .color(t.text2),
                    ]
                    .spacing(2),
                ]
                .spacing(8)
                .align_y(Alignment::Start),
            )
            .style(theme::card)
            .padding(Padding::from([8.0, 10.0]))
        };
        modal_content = modal_content.push(sel_info);
    }

    // Se escopo for Projeto:
    if app.export_scope == ExportScope::Project {
        let project_notice = container(
            row![
                crate::icons::view_icon(crate::icons::Icon::ExportPdf, 16, t.primary),
                column![
                    text(format!(
                        "Exportando Projeto Completo ({} folhas):",
                        app.pages.len()
                    ))
                    .size(11.5)
                    .font(Font {
                        weight: iced::font::Weight::Bold,
                        ..UI
                    })
                    .color(t.primary),
                    text("Todas as páginas do projeto serão empacotadas em ordem cronológica num único documento PDF multipágina.")
                        .size(11.0)
                        .color(t.text2),
                ]
                .spacing(2),
            ]
            .spacing(8)
            .align_y(Alignment::Start),
        )
        .style(theme::card)
        .padding(Padding::from([8.0, 10.0]));
        modal_content = modal_content.push(project_notice);
    }

    if app.export_scope == ExportScope::DrawnRegion {
        modal_content = modal_content.push(
            container(
                row![
                    crate::icons::view_icon(crate::icons::Icon::FitToPage, 16, t.primary),
                    text("Exporta exclusivamente o recorte automático ao redor dos elementos desenhados (0x8111), sem moldura externa.")
                        .size(11.0)
                        .color(t.text2),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
            )
            .style(theme::card)
            .padding(Padding::from([8.0, 10.0])),
        );
    }

    // Opção Cajetín (apenas se não for seleção)
    if app.export_scope != ExportScope::Selection {
        let cajetin_box = column![
            checkbox(
                "Incluir Moldura e Cajetín (Margens, Réguas e Carimbo)",
                app.export_include_cajetin,
            )
            .size(15)
            .text_size(12.0)
            .on_toggle(Message::ToggleExportCajetin),
            text("Se desmarcado, exporta a folha limpa contendo estritamente os circuitos sem moldura externa.")
                .size(10.5)
                .color(t.text2),
        ]
        .spacing(3);
        modal_content = modal_content.push(cajetin_box);
    }

    // Opções visuais para formatos gráficos (SVG, PNG, PDF)
    if !is_cad {
        let visual_options = column![
            column![
                checkbox(
                    "Mostrar Bornes de Conexão (Pontos Vermelhos)",
                    app.export_show_terminals,
                )
                .size(15)
                .text_size(12.0)
                .on_toggle(Message::ToggleExportShowTerminals),
                text("Por padrão desativado para saída limpa de impressão. Ative se desejar exibir os pontos de terminal.")
                    .size(10.5)
                    .color(t.text2),
            ]
            .spacing(3),
            column![
                checkbox(
                    "Modo Monocromático / Alto Contraste (Impressão P&B)",
                    app.export_monochrome,
                )
                .size(15)
                .text_size(12.0)
                .on_toggle(Message::ToggleExportMonochrome),
                text("Converte traços e anotações para preto e tons de cinza para melhor legibilidade em impressões.")
                    .size(10.5)
                    .color(t.text2),
            ]
            .spacing(3),
        ]
        .spacing(8);
        modal_content = modal_content.push(visual_options);
    }

    let cad_omitted: Vec<String> = if app.export_format == ExportFormat::Cad {
        let doc = if app.export_page_index == app.active_page_index {
            &app.doc
        } else {
            app.pages
                .get(app.export_page_index)
                .map_or(&app.doc, |p| &p.doc)
        };
        crate::conversion::for_cad_export(doc, 1, false).dropped
    } else {
        Vec::new()
    };

    if !cad_omitted.is_empty() {
        const SHOWN: usize = 8;
        let mut names: Vec<String> = cad_omitted.iter().take(SHOWN).cloned().collect();
        if cad_omitted.len() > SHOWN {
            names.push(format!("e mais {}", cad_omitted.len() - SHOWN));
        }
        let notice = container(
            row![
                crate::icons::view_icon(crate::icons::Icon::Warning, 16, t.amber),
                column![
                    text(format!(
                        "{} peça(s) sem equivalente no CADe_SIMU ficam de fora:",
                        cad_omitted.len()
                    ))
                    .size(11.5)
                    .font(Font {
                        weight: iced::font::Weight::Bold,
                        ..UI
                    })
                    .color(t.amber),
                    text(names.join(", ")).size(11.0).color(t.text2),
                    text("O seu projeto não é alterado.")
                        .size(11.0)
                        .color(t.text2),
                ]
                .spacing(2),
            ]
            .spacing(8)
            .align_y(Alignment::Start),
        )
        .style(theme::card)
        .padding(Padding::from([8.0, 10.0]));
        modal_content = modal_content.push(notice);
    }

    if app.export_format == ExportFormat::Cad {
        let cad_notice = container(
            row![
                crate::icons::view_icon(crate::icons::Icon::Info, 16, t.amber),
                column![
                    text("Compatibilidade CADe_SIMU 4.0 (.cad):")
                        .size(11.5)
                        .font(Font {
                            weight: iced::font::Weight::Bold,
                            ..UI
                        })
                        .color(t.amber),
                    text("O .cad só leva uma folha e não guarda a lista de peças. Só a folha escolhida é exportada. Para guardar o projeto completo, use Salvar (.json, .toml ou .qet).")
                        .size(11.0)
                        .color(t.text2),
                ]
                .spacing(2),
            ]
            .spacing(8)
            .align_y(Alignment::Start),
        )
        .style(theme::card)
        .padding(Padding::from([8.0, 10.0]));

        modal_content = modal_content.push(cad_notice);
    }

    modal_content = modal_content.push(horizontal_rule(1)).push(
        row![
            button(text("Cancelar").size(12).font(UI))
                .style(theme::tool)
                .padding(Padding::from([6.0, 14.0]))
                .on_press(Message::CloseExportModal),
            horizontal_space(),
            button(
                text(if cad_omitted.is_empty() {
                    "Exportar..."
                } else {
                    "Exportar mesmo assim..."
                })
                .size(12)
                .font(Font {
                    weight: iced::font::Weight::Bold,
                    ..UI
                })
            )
            .style(theme::primary)
            .padding(Padding::from([6.0, 18.0]))
            .on_press(Message::ConfirmExport),
        ]
        .align_y(Alignment::Center),
    );

    let export_card = container(modal_content.width(520))
        .style(theme::dropdown_menu)
        .padding(Padding::from([16.0, 20.0]));

    wrap_modal(export_card, Message::CloseExportModal)
}

/// Renderiza o modal de impressão vetorial em camada overlay elevada.
pub fn view_print_modal<'a>(app: &'a CadeSimuApp) -> Element<'a, Message> {
    let t = tokens(&app.theme());

    let page_options: Vec<ExportPageOption> = app
        .pages
        .iter()
        .enumerate()
        .map(|(i, p)| ExportPageOption {
            index: i,
            label: format!("Folha {}: {}", i + 1, p.name),
        })
        .collect();

    let current_page_opt = page_options
        .iter()
        .find(|p| p.index == app.print_page_index)
        .cloned()
        .or_else(|| page_options.first().cloned());

    let is_multipage = app.pages.len() > 1;
    let print_scopes = if is_multipage {
        vec![ExportScope::Page, ExportScope::Project]
    } else {
        vec![ExportScope::Page]
    };

    let s = crate::i18n::strings(app.language);
    let preview_doc = app
        .pages
        .get(app.print_page_index)
        .map(|p| &p.doc)
        .unwrap_or(&app.doc);
    let preview_opts = crate::export::ExportOptions {
        include_cajetin: app.print_include_cajetin,
        show_terminals: false,
        monochrome: app.print_monochrome,
    };
    let preview_svg = crate::export::export_to_svg(preview_doc, None, preview_opts);
    let preview_handle = svg::Handle::from_memory(preview_svg.into_bytes());

    let mut modal_content = column![
        row![
            crate::icons::view_icon(crate::icons::Icon::Print, 22, t.primary),
            column![
                text(s.print_preview_title).size(17).font(Font {
                    weight: iced::font::Weight::Bold,
                    ..UI
                }),
                text(format!(
                    "Formato: {} | {}",
                    preview_doc.settings.page_format().label(),
                    preview_doc.settings.cajetin_style().label(),
                ))
                .size(11.5)
                .color(t.text2),
            ]
            .spacing(2),
            horizontal_space(),
            button(crate::icons::view_icon(
                crate::icons::Icon::Close,
                13,
                t.text2
            ))
            .style(theme::tool)
            .padding(Padding::from([4.0, 6.0]))
            .on_press(Message::ClosePrintModal),
        ]
        .align_y(Alignment::Center),
        horizontal_rule(1),
        column![
            text("Abrangência da Impressão:").size(12).font(Font {
                weight: iced::font::Weight::Semibold,
                ..UI
            }),
            pick_list(
                print_scopes,
                Some(app.print_scope),
                Message::SelectPrintScope,
            )
            .text_size(12.0)
            .padding(Padding::from([5.0, 8.0]))
            .width(Length::Fill),
        ]
        .spacing(4),
    ]
    .spacing(12);

    if app.print_scope == ExportScope::Page && is_multipage {
        modal_content = modal_content.push(
            column![
                text("Folha a Imprimir:").size(12).font(Font {
                    weight: iced::font::Weight::Semibold,
                    ..UI
                }),
                pick_list(page_options, current_page_opt, |opt| {
                    Message::SelectPrintPage(opt.index)
                })
                .text_size(12.0)
                .padding(Padding::from([5.0, 8.0]))
                .width(Length::Fill),
            ]
            .spacing(4),
        );
    }

    modal_content = modal_content
        .push(
            checkbox(
                "Incluir Moldura e Cajetín Técnico",
                app.print_include_cajetin,
            )
            .size(15)
            .text_size(12.0)
            .on_toggle(Message::TogglePrintCajetin),
        )
        .push(
            checkbox(
                "Incluir a lista de peças no fim (projeto completo)",
                app.print_include_parts,
            )
            .size(15)
            .text_size(12.0)
            .on_toggle(Message::TogglePrintParts),
        )
        .push(
            checkbox(
                "Impressão em Preto e Branco (Alto Contraste)",
                app.print_monochrome,
            )
            .size(15)
            .text_size(12.0)
            .on_toggle(Message::TogglePrintMonochrome),
        )
        .push(
            container(
                column![
                    text("Pré-visualização Vetorial da Página (300 DPI):")
                        .size(11.5)
                        .font(Font {
                            weight: iced::font::Weight::Semibold,
                            ..UI
                        }),
                    container(
                        svg(preview_handle)
                            .width(Length::Fixed(360.0))
                            .height(Length::Fixed(220.0)),
                    )
                    .center_x(Length::Fill)
                    .padding(Padding::from([4.0, 4.0])),
                ]
                .spacing(6),
            )
            .style(theme::card)
            .padding(Padding::from([8.0, 10.0]))
            .width(Length::Fill),
        )
        .push(horizontal_rule(1))
        .push(
            row![
                button(text(s.cancel).size(12).font(UI))
                    .style(theme::tool)
                    .padding(Padding::from([6.0, 14.0]))
                    .on_press(Message::ClosePrintModal),
                horizontal_space(),
                button(text("Salvar PDF...").size(12).font(UI))
                    .style(theme::tool)
                    .padding(Padding::from([6.0, 12.0]))
                    .on_press(Message::SavePrintPdf),
                button(text(s.print_btn).size(12).font(Font {
                    weight: iced::font::Weight::Bold,
                    ..UI
                }))
                .style(theme::primary)
                .padding(Padding::from([6.0, 16.0]))
                .on_press(Message::ConfirmPrint),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        );

    let print_card = container(modal_content.width(560))
        .style(theme::dropdown_menu)
        .padding(Padding::from([16.0, 20.0]));

    wrap_modal(print_card, Message::ClosePrintModal)
}

/// Renderiza o modal de propriedades da página ativa (Cajetín, dimensões e linhas/colunas da grade).
pub fn view_page_properties_modal<'a>(app: &'a CadeSimuApp) -> Element<'a, Message> {
    let t = tokens(&app.theme());
    let cols = app.doc.settings.effective_grid_cols();
    let rows = app.doc.settings.effective_grid_rows();

    let field_block = |label: &'static str,
                       placeholder: &'static str,
                       value: &str,
                       on_input: fn(String) -> Message| {
        column![
            text(label).size(11.5).color(t.text2),
            text_input(placeholder, value)
                .on_input(on_input)
                .padding(Padding::from([6.0, 8.0]))
                .size(12)
                .style(theme::field),
        ]
        .spacing(4)
        .width(Length::Fill)
    };

    let modal_content = column![
        row![
            crate::icons::view_icon(crate::icons::Icon::Grid, 20, t.primary),
            text("Propriedades da Página e Cajetín")
                .size(16)
                .font(Font {
                    weight: iced::font::Weight::Bold,
                    ..UI
                }),
            horizontal_space(),
            button(crate::icons::view_icon(
                crate::icons::Icon::Close,
                14,
                t.text2
            ))
            .style(theme::tool)
            .padding(Padding::from([4.0, 6.0]))
            .on_press(Message::ClosePagePropertiesModal),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
        horizontal_rule(1),
        field_block(
            "Nome da Folha:",
            "Ex: F1 - Circuito de Comando",
            &app.page_prop_name,
            Message::EditPagePropName,
        ),
        row![
            field_block(
                "Título do Cajetín:",
                "Título do desenho",
                &app.page_prop_title,
                Message::EditPagePropTitle,
            ),
            field_block(
                "Subtítulo:",
                "Subtítulo técnico",
                &app.page_prop_subtitle,
                Message::EditPagePropSubtitle,
            ),
        ]
        .spacing(10),
        row![
            field_block(
                "Entidade / Empresa:",
                "Empresa ou cliente",
                &app.page_prop_entity,
                Message::EditPagePropEntity,
            ),
            field_block(
                "Autor / Projetista:",
                "Nome do responsável",
                &app.page_prop_author,
                Message::EditPagePropAuthor,
            ),
        ]
        .spacing(10),
        row![
            column![
                text("Formato da Folha (DLG 130):")
                    .size(11.5)
                    .color(t.text2),
                pick_list(
                    &crate::model::PageFormat::ALL[..],
                    Some(app.page_prop_format),
                    Message::SelectPagePropFormat,
                )
                .text_size(11.5)
                .padding(Padding::from([5.0, 8.0]))
                .width(Length::Fill),
            ]
            .spacing(4)
            .width(Length::Fill),
            column![
                text("Cajetín / Carimbo (DLG 204):")
                    .size(11.5)
                    .color(t.text2),
                pick_list(
                    &crate::model::CajetinStyle::ALL[..],
                    Some(app.page_prop_cajetin_style),
                    Message::SelectPagePropCajetinStyle,
                )
                .text_size(11.5)
                .padding(Padding::from([5.0, 8.0]))
                .width(Length::Fill),
            ]
            .spacing(4)
            .width(Length::Fill),
        ]
        .spacing(10),
        row![
            field_block(
                "Largura da Folha (mm):",
                "297",
                &app.page_prop_width_mm,
                Message::EditPagePropWidthMm,
            ),
            field_block(
                "Altura da Folha (mm):",
                "210",
                &app.page_prop_height_mm,
                Message::EditPagePropHeightMm,
            ),
        ]
        .spacing(10),
        row![
            field_block(
                "Data Desenho:",
                "31/10/2026",
                &app.page_prop_drawn_date,
                Message::EditPagePropDrawnDate,
            ),
            field_block(
                "Verificado por:",
                "Engenharia",
                &app.page_prop_checked_by,
                Message::EditPagePropCheckedBy,
            ),
            field_block(
                "Arquivo / Ref.:",
                "ESQUEMA.cad",
                &app.page_prop_file_ref,
                Message::EditPagePropFileRef,
            ),
        ]
        .spacing(8),
        container(
            column![
                text("Linhas e Colunas da Moldura (Referência Cruzada)")
                    .size(12)
                    .font(Font {
                        weight: iced::font::Weight::Bold,
                        ..UI
                    }),
                row![
                    row![
                        text(format!("Colunas: {}", cols)).size(12).color(t.text),
                        button(text("-").size(12).font(UI))
                            .style(theme::tool)
                            .padding(Padding::from([4.0, 10.0]))
                            .on_press(Message::RemoveGridCol),
                        button(text("+").size(12).font(UI))
                            .style(theme::tool)
                            .padding(Padding::from([4.0, 10.0]))
                            .on_press(Message::AddGridCol),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center),
                    horizontal_space(),
                    row![
                        text(format!("Linhas: {}", rows)).size(12).color(t.text),
                        button(text("-").size(12).font(UI))
                            .style(theme::tool)
                            .padding(Padding::from([4.0, 10.0]))
                            .on_press(Message::RemoveGridRow),
                        button(text("+").size(12).font(UI))
                            .style(theme::tool)
                            .padding(Padding::from([4.0, 10.0]))
                            .on_press(Message::AddGridRow),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center),
                ]
                .align_y(Alignment::Center),
                text("A moldura e a referência cruzada (Xref) atualizam automaticamente.")
                    .size(10.5)
                    .color(t.text2),
            ]
            .spacing(6),
        )
        .style(theme::card)
        .padding(Padding::from([10.0, 12.0]))
        .width(Length::Fill),
        horizontal_rule(1),
        row![
            horizontal_space(),
            button(text("Cancelar").size(12).font(UI))
                .style(theme::pill_ghost)
                .padding(Padding::from([6.0, 14.0]))
                .on_press(Message::ClosePagePropertiesModal),
            button(text("Aplicar Alterações").size(12).font(Font {
                weight: iced::font::Weight::Bold,
                ..UI
            }))
            .style(theme::primary)
            .padding(Padding::from([6.0, 16.0]))
            .on_press(Message::ApplyPageProperties),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    ]
    .spacing(10)
    .width(520);

    let card = container(modal_content)
        .style(theme::dropdown_menu)
        .padding(Padding::from([16.0, 20.0]));

    wrap_modal(card, Message::ClosePagePropertiesModal)
}

/// Renderiza o modal de seleção e personalização de cor do elemento.
pub fn view_color_modal<'a>(app: &'a CadeSimuApp) -> Element<'a, Message> {
    let t = tokens(&app.theme());

    let targets_count = app
        .selected_ids
        .len()
        .max(if app.selected_id.is_some() { 1 } else { 0 });

    let presets: [(i32, &'static str, &'static str); 12] = [
        (0x00000000, "Padrão", "Dinâmico"),
        (0x00E53935, "Vermelho", "Comando"),
        (0x001E88E5, "Azul", "Neutro/CC"),
        (0x0000ACC1, "Ciano", "Instrumento"),
        (0x0043A047, "Verde", "Terra PE"),
        (0x00FDD835, "Amarelo", "Alerta"),
        (0x00FB8C00, "Laranja", "Força"),
        (0x008E24AA, "Violeta", "Controle"),
        (0x006D4C41, "Marrom", "Fase L1"),
        (0x00212121, "Preto", "Potência"),
        (0x00757575, "Cinza", "Fase L2"),
        (0x00FFFFFF, "Branco", "Sinal"),
    ];

    let swatch_btn = |code: i32, name: &'static str, sub: &'static str| {
        let is_sel = app.pending_color_int == code;
        let swatch_col = if code != 0 {
            let r = ((code >> 16) & 0xFF) as f32 / 255.0;
            let g = ((code >> 8) & 0xFF) as f32 / 255.0;
            let b = (code & 0xFF) as f32 / 255.0;
            iced::Color::from_rgb(r, g, b)
        } else {
            t.ink
        };

        button(
            row![
                container(Space::with_width(14).height(14)).style(theme::lamp_swatch(swatch_col)),
                column![
                    text(name).size(10.5).font(Font {
                        weight: if is_sel {
                            iced::font::Weight::Bold
                        } else {
                            iced::font::Weight::Normal
                        },
                        ..UI
                    }),
                    text(sub).size(9.0).color(t.text2).font(UI),
                ]
                .spacing(1),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        )
        .style(if is_sel {
            theme::tool_active
        } else {
            theme::tool
        })
        .padding(Padding::from([4.0, 6.0]))
        .width(Length::Fill)
        .on_press(Message::SelectColor(code))
    };

    let mut row1 = row![].spacing(6).align_y(Alignment::Center);
    for &(code, name, sub) in &presets[0..4] {
        row1 = row1.push(swatch_btn(code, name, sub));
    }

    let mut row2 = row![].spacing(6).align_y(Alignment::Center);
    for &(code, name, sub) in &presets[4..8] {
        row2 = row2.push(swatch_btn(code, name, sub));
    }

    let mut row3 = row![].spacing(6).align_y(Alignment::Center);
    for &(code, name, sub) in &presets[8..12] {
        row3 = row3.push(swatch_btn(code, name, sub));
    }

    let preview_color = if app.pending_color_int != 0 {
        let r = ((app.pending_color_int >> 16) & 0xFF) as f32 / 255.0;
        let g = ((app.pending_color_int >> 8) & 0xFF) as f32 / 255.0;
        let b = (app.pending_color_int & 0xFF) as f32 / 255.0;
        iced::Color::from_rgb(r, g, b)
    } else {
        t.ink
    };

    let preview_card = container(
        row![
            container(Space::with_width(26).height(26)).style(theme::lamp_swatch(preview_color)),
            column![
                text("Pré-visualização da Cor:")
                    .size(10.5)
                    .color(t.text2)
                    .font(UI),
                text(if app.pending_color_int == 0 {
                    "Cor Dinâmica do Tema".to_string()
                } else {
                    format!("#{:06X}", app.pending_color_int & 0xFFFFFF)
                })
                .size(12.0)
                .font(Font {
                    weight: iced::font::Weight::Bold,
                    ..UI
                }),
            ]
            .spacing(1),
            horizontal_space(),
            row![
                text("Código Hex:").size(11.0).font(UI).color(t.text),
                container(
                    text_input("#000000", &app.pending_color_hex)
                        .on_input(Message::InputColorHex)
                        .size(11.5)
                        .padding(Padding::from([3.0, 6.0]))
                        .width(90)
                ),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    )
    .style(theme::card)
    .padding(Padding::from([8.0, 12.0]))
    .width(Length::Fill);

    let modal_content = column![
        row![
            crate::icons::view_icon(crate::icons::Icon::Palette, 20, t.primary),
            column![
                text("Colorir Elemento(s)").size(15).font(Font {
                    weight: iced::font::Weight::Bold,
                    ..UI
                }),
                text(format!(
                    "Substitui a cor de traço de {targets_count} elemento(s) no esquema elétrico."
                ))
                .size(11.0)
                .color(t.text2),
            ]
            .spacing(1),
            horizontal_space(),
            button(crate::icons::view_icon(
                crate::icons::Icon::Close,
                12,
                t.text2
            ))
            .style(theme::tool)
            .padding(Padding::from([4.0, 6.0]))
            .on_press(Message::CloseColorModal),
        ]
        .align_y(Alignment::Center),
        horizontal_rule(1),
        text("Paleta Padrão Industrial e de Controle:")
            .size(11.5)
            .font(Font {
                weight: iced::font::Weight::Semibold,
                ..UI
            }),
        column![row1, row2, row3].spacing(6),
        preview_card,
        horizontal_rule(1),
        row![
            button(text("Restaurar Padrão").size(11.5).font(UI))
                .style(theme::tool)
                .padding(Padding::from([6.0, 12.0]))
                .on_press(Message::ApplyColor(0)),
            horizontal_space(),
            button(text("Cancelar").size(11.5).font(UI))
                .style(theme::tool)
                .padding(Padding::from([6.0, 12.0]))
                .on_press(Message::CloseColorModal),
            button(text("Aplicar Cor").size(11.5).font(UI))
                .style(theme::primary)
                .padding(Padding::from([6.0, 16.0]))
                .on_press(Message::ConfirmColorModal),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    ]
    .spacing(10)
    .width(520);

    let color_card = container(modal_content)
        .style(theme::dropdown_menu)
        .padding(Padding::from([16.0, 20.0]));

    let modal_backdrop = mouse_area(
        container(Space::new(Length::Fill, Length::Fill))
            .style(theme::modal_backdrop)
            .width(Length::Fill)
            .height(Length::Fill),
    )
    .on_press(Message::CloseColorModal);

    stack![
        modal_backdrop,
        container(
            column![
                vertical_space(),
                row![horizontal_space(), color_card, horizontal_space()].align_y(Alignment::Center),
                vertical_space(),
            ]
            .width(Length::Fill)
            .height(Length::Fill)
        )
        .width(Length::Fill)
        .height(Length::Fill),
    ]
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

/// Renderiza o modal de confirmação para remoção de projeto recente.
pub fn view_confirm_delete_project_modal<'a>(app: &'a CadeSimuApp) -> Element<'a, Message> {
    let t = tokens(&app.theme());

    let (project_name, project_path) = if let Some(ref path_str) = app.project_to_delete {
        let p = std::path::Path::new(path_str);
        let name = p
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| path_str.clone());
        (name, path_str.clone())
    } else {
        ("Projeto Desconhecido".to_string(), String::new())
    };

    let dialog_card = container(
        column![
            row![
                crate::icons::view_icon(crate::icons::Icon::Delete, 22, t.danger),
                column![
                    text("Remover dos Projetos Recentes").size(16).font(Font {
                        weight: iced::font::Weight::Bold,
                        ..UI
                    }),
                    text("Confirmação de exclusão da lista de acessos rápidos")
                        .size(11.0)
                        .color(t.text2),
                ]
                .spacing(2),
                horizontal_space(),
                button(crate::icons::view_icon(crate::icons::Icon::Close, 13, t.text2))
                    .style(theme::tool)
                    .padding(Padding::from([4.0, 6.0]))
                    .on_press(Message::CancelDeleteRecentProject),
            ]
            .align_y(Alignment::Center),
            horizontal_rule(1),
            text(format!(
                "Deseja realmente remover o projeto \"{}\" da lista recente?",
                project_name
            ))
            .size(12.5)
            .font(Font {
                weight: iced::font::Weight::Medium,
                ..UI
            }),
            container(
                column![
                    row![
                        text("Caminho:").size(10.5).color(t.text2),
                        text(project_path)
                            .size(10.5)
                            .font(crate::theme::MONO)
                            .color(t.text)
                            .width(Length::Fill),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center),
                    text("Nota: Esta ação remove apenas o atalho recente no RustSimu. O arquivo no disco rígido permanece intacto.")
                        .size(10.0)
                        .color(t.text2),
                ]
                .spacing(4)
            )
            .style(theme::card)
            .padding(Padding::from([8.0, 10.0]))
            .width(Length::Fill),
            horizontal_rule(1),
            row![
                horizontal_space(),
                button(text("Cancelar").size(12.0).font(UI))
                    .style(theme::tool)
                    .padding(Padding::from([6.0, 14.0]))
                    .on_press(Message::CancelDeleteRecentProject),
                button(
                    row![
                        crate::icons::view_icon(crate::icons::Icon::Delete, 13, iced::Color::WHITE),
                        text("Apagar da Lista").size(12.0).font(Font {
                            weight: iced::font::Weight::Bold,
                            ..UI
                        }),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center)
                )
                .style(theme::danger)
                .padding(Padding::from([6.0, 14.0]))
                .on_press(Message::ConfirmDeleteRecentProject),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        ]
        .spacing(12)
        .width(480),
    )
    .style(theme::dropdown_menu)
    .padding(Padding::from([16.0, 18.0]));

    let modal_backdrop = mouse_area(
        container(Space::new(Length::Fill, Length::Fill))
            .style(theme::modal_backdrop)
            .width(Length::Fill)
            .height(Length::Fill),
    )
    .on_press(Message::CancelDeleteRecentProject);

    stack![
        modal_backdrop,
        container(
            column![
                vertical_space(),
                row![horizontal_space(), dialog_card, horizontal_space()]
                    .align_y(Alignment::Center),
                vertical_space(),
            ]
            .width(Length::Fill)
            .height(Length::Fill)
        )
        .width(Length::Fill)
        .height(Length::Fill),
    ]
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

/// Renderiza o modal de propriedades globais do projeto.
pub fn view_project_properties_modal<'a>(app: &'a CadeSimuApp) -> Element<'a, Message> {
    let t = tokens(&app.theme());

    let field_block = |label: &'static str,
                       placeholder: &'static str,
                       value: &str,
                       on_input: fn(String) -> Message| {
        column![
            text(label).size(11.5).color(t.text2),
            text_input(placeholder, value)
                .on_input(on_input)
                .padding(Padding::from([6.0, 8.0]))
                .size(12)
                .style(theme::field),
        ]
        .spacing(4)
        .width(Length::Fill)
    };

    let modal_content = column![
        row![
            crate::icons::view_icon(crate::icons::Icon::Folder, 20, t.primary),
            text("Propriedades do Projeto").size(16).font(Font {
                weight: iced::font::Weight::Bold,
                ..UI
            }),
            horizontal_space(),
            button(crate::icons::view_icon(
                crate::icons::Icon::Close,
                14,
                t.text2
            ))
            .style(theme::tool)
            .padding(Padding::from([4.0, 6.0]))
            .on_press(Message::CloseProjectPropertiesModal),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
        horizontal_rule(1),
        container(
            row![
                text(format!("Folhas no projeto: {}", app.pages.len()))
                    .size(11.5)
                    .color(t.text),
                horizontal_space(),
                text(format!("Elementos na folha ativa: {}", app.doc.items.len()))
                    .size(11.5)
                    .color(t.text2),
            ]
            .align_y(Alignment::Center),
        )
        .style(theme::card)
        .padding(Padding::from([8.0, 10.0]))
        .width(Length::Fill),
        field_block(
            "Título Global do Projeto:",
            "Ex: Quadro de Comando Geral QCG-01",
            &app.proj_prop_title,
            Message::EditProjectPropTitle,
        ),
        row![
            field_block(
                "Entidade / Cliente:",
                "Nome da empresa",
                &app.proj_prop_entity,
                Message::EditProjectPropEntity,
            ),
            field_block(
                "Autor / Projetista:",
                "Responsável técnico",
                &app.proj_prop_author,
                Message::EditProjectPropAuthor,
            ),
        ]
        .spacing(10),
        field_block(
            "Revisão / Assinatura Técnica:",
            "Ex: Rev 1.0",
            &app.proj_prop_version,
            Message::EditProjectPropVersion,
        ),
        container(
            column![
                text("Comportamento de Edição e Conexões")
                    .size(12)
                    .font(Font {
                        weight: iced::font::Weight::Bold,
                        ..UI
                    }),
                checkbox(
                    "Autoconectar fios ao posicionar sobre terminais",
                    app.auto_connect
                )
                .on_toggle(|_| Message::ToggleAutoConnect)
                .text_size(12),
                checkbox(
                    "Desconectar fios automaticamente ao mover elementos",
                    app.auto_disconnect
                )
                .on_toggle(|_| Message::ToggleAutoDisconnect)
                .text_size(12),
                checkbox(
                    "Habilitar salvamento automático de segurança",
                    app.proj_prop_auto_save
                )
                .on_toggle(Message::ToggleProjectAutoSave)
                .text_size(12),
            ]
            .spacing(6),
        )
        .style(theme::card)
        .padding(Padding::from([10.0, 12.0]))
        .width(Length::Fill),
        horizontal_rule(1),
        row![
            horizontal_space(),
            button(text("Cancelar").size(12).font(UI))
                .style(theme::pill_ghost)
                .padding(Padding::from([6.0, 14.0]))
                .on_press(Message::CloseProjectPropertiesModal),
            button(text("Aplicar ao Projeto").size(12).font(Font {
                weight: iced::font::Weight::Bold,
                ..UI
            }))
            .style(theme::primary)
            .padding(Padding::from([6.0, 16.0]))
            .on_press(Message::ApplyProjectProperties),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    ]
    .spacing(10)
    .width(510);

    let card = container(modal_content)
        .style(theme::dropdown_menu)
        .padding(Padding::from([16.0, 20.0]));

    wrap_modal(card, Message::CloseProjectPropertiesModal)
}

/// Renderiza o modal de configurações gerais do aplicativo e preferências visuais.
pub fn view_settings_modal<'a>(app: &'a CadeSimuApp) -> Element<'a, Message> {
    let t = tokens(&app.theme());

    let theme_btn = |label: &'static str, mode: ThemeMode| {
        let active = app.theme_mode == mode;
        button(text(label).size(12).font(UI))
            .style(if active { theme::primary } else { theme::tool })
            .padding(Padding::from([6.0, 12.0]))
            .on_press(Message::SetThemeMode(mode))
    };

    let density_btn = |label: &'static str, density: GridDensity| {
        let active = app.grid_density == density;
        button(text(label).size(11.5).font(UI))
            .style(if active { theme::primary } else { theme::tool })
            .padding(Padding::from([5.0, 10.0]))
            .on_press(Message::SetGridDensity(density))
    };

    let bg_btn = |label: &'static str, preset: Option<i32>| {
        let active = app.doc.settings.sheet_bg_color == preset;
        button(text(label).size(11.5).font(UI))
            .style(if active { theme::primary } else { theme::tool })
            .padding(Padding::from([5.0, 10.0]))
            .on_press(Message::SetSheetBgPreset(preset))
    };

    let modal_content = column![
        row![
            crate::icons::view_icon(crate::icons::Icon::Palette, 20, t.primary),
            text("Configurações Gerais").size(16).font(Font {
                weight: iced::font::Weight::Bold,
                ..UI
            }),
            horizontal_space(),
            button(crate::icons::view_icon(
                crate::icons::Icon::Close,
                14,
                t.text2
            ))
            .style(theme::tool)
            .padding(Padding::from([4.0, 6.0]))
            .on_press(Message::CloseSettingsModal),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
        horizontal_rule(1),
        container(
            column![
                text(crate::i18n::strings(app.language).language_label)
                    .size(12)
                    .font(Font {
                        weight: iced::font::Weight::Bold,
                        ..UI
                    }),
                row(crate::i18n::AppLanguage::ALL.iter().map(|&lang| {
                    let active = app.language == lang;
                    button(text(lang.code()).size(11.5).font(UI))
                        .style(if active { theme::primary } else { theme::tool })
                        .padding(Padding::from([5.0, 12.0]))
                        .on_press(Message::SetLanguage(lang))
                        .into()
                }))
                .spacing(6),
            ]
            .spacing(8),
        )
        .style(theme::card)
        .padding(Padding::from([10.0, 12.0]))
        .width(Length::Fill),
        container(
            column![
                text("Tema da Interface").size(12).font(Font {
                    weight: iced::font::Weight::Bold,
                    ..UI
                }),
                row![
                    theme_btn("Automático (Sistema)", ThemeMode::System),
                    theme_btn("Tema Claro", ThemeMode::Light),
                    theme_btn("Tema Escuro", ThemeMode::Dark),
                ]
                .spacing(8),
            ]
            .spacing(8),
        )
        .style(theme::card)
        .padding(Padding::from([10.0, 12.0]))
        .width(Length::Fill),
        container(
            column![
                text("Grelha, Snap e Passo").size(12).font(Font {
                    weight: iced::font::Weight::Bold,
                    ..UI
                }),
                row![
                    checkbox("Mostrar a Grelha", app.show_grid)
                        .on_toggle(Message::ToggleGrid)
                        .text_size(12),
                    horizontal_space(),
                    checkbox("Ajustar à Grelha (Snap)", app.snap_to_grid)
                        .on_toggle(|_| Message::ToggleSnap)
                        .text_size(12),
                ]
                .align_y(Alignment::Center),
                row![
                    density_btn("Fina (2 mm)", GridDensity::Fine),
                    density_btn("Média (4 mm)", GridDensity::Medium),
                    density_btn("Larga (8 mm)", GridDensity::Coarse),
                ]
                .spacing(8),
            ]
            .spacing(8),
        )
        .style(theme::card)
        .padding(Padding::from([10.0, 12.0]))
        .width(Length::Fill),
        container(
            column![
                text("Auxílios Visuais e Folha").size(12).font(Font {
                    weight: iced::font::Weight::Bold,
                    ..UI
                }),
                checkbox("Mira em Todo o Fólio (Crosshair)", app.show_full_crosshair)
                    .on_toggle(|_| Message::ToggleFullCrosshair)
                    .text_size(12),
                checkbox("Ver os Guias de Alinhamento", app.show_alignment_guides)
                    .on_toggle(|_| Message::ToggleAlignmentGuides)
                    .text_size(12),
                checkbox(
                    "Manter Cabeçalhos Visíveis ao Rolar",
                    app.keep_headers_visible
                )
                .on_toggle(|_| Message::ToggleKeepHeadersVisible)
                .text_size(12),
                checkbox("Mostrar Limites das Células (Xref)", app.show_cell_bounds)
                    .on_toggle(|_| Message::ToggleCellBounds)
                    .text_size(12),
                text("Cor de Fundo da Folha:").size(11.5).color(t.text2),
                row![
                    bg_btn("Padrão", None),
                    bg_btn("Branco", Some(0xFFFFFF)),
                    bg_btn("Creme", Some(0xFAF5E4)),
                    bg_btn("Azul Técnico", Some(0xEAF2FA)),
                ]
                .spacing(6),
            ]
            .spacing(6),
        )
        .style(theme::card)
        .padding(Padding::from([10.0, 12.0]))
        .width(Length::Fill),
        horizontal_rule(1),
        row![
            horizontal_space(),
            button(text("Fechar").size(12).font(Font {
                weight: iced::font::Weight::Bold,
                ..UI
            }))
            .style(theme::primary)
            .padding(Padding::from([6.0, 18.0]))
            .on_press(Message::CloseSettingsModal),
        ],
    ]
    .spacing(10)
    .width(510);

    let card = container(modal_content)
        .style(theme::dropdown_menu)
        .padding(Padding::from([16.0, 20.0]));

    wrap_modal(card, Message::CloseSettingsModal)
}

/// Renderiza o guia completo de atalhos de teclado do RustSimu.
pub fn view_shortcuts_modal<'a>(app: &'a CadeSimuApp) -> Element<'a, Message> {
    let t = tokens(&app.theme());

    let shortcut_row = |keys: &'static str, desc: &'static str| {
        row![
            container(text(keys).size(11).font(MONO).color(t.text))
                .style(theme::tag_badge)
                .padding(Padding::from([2.0, 6.0]))
                .width(Length::Fixed(220.0)),
            text(desc).size(12).color(t.text).width(Length::Fill),
        ]
        .spacing(10)
        .align_y(Alignment::Center)
    };

    let section = |title: &'static str, items: Vec<(&'static str, &'static str)>| {
        let mut col = column![text(title)
            .size(12.5)
            .font(Font {
                weight: iced::font::Weight::Bold,
                ..UI
            })
            .color(t.text2)]
        .spacing(5);
        for (k, d) in items {
            col = col.push(shortcut_row(k, d));
        }
        container(col)
            .style(theme::card)
            .padding(Padding::from([8.0, 10.0]))
            .width(Length::Fill)
    };

    let modal_content = column![
        row![
            crate::icons::view_icon(crate::icons::Icon::Keyboard, 20, t.text),
            text("Atalhos de teclado e rato").size(16).font(Font {
                weight: iced::font::Weight::Bold,
                ..UI
            }),
            horizontal_space(),
            button(crate::icons::view_icon(
                crate::icons::Icon::Close,
                14,
                t.text2
            ))
            .style(theme::tool)
            .padding(Padding::from([4.0, 6.0]))
            .on_press(Message::CloseShortcutsModal),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
        horizontal_rule(1),
        scrollable(
            column![
                section(
                    "Desenhar",
                    vec![
                        ("Esc", "Selecionar; cancela o que estiver em curso"),
                        ("W", "Fio (as variantes aparecem na barra)"),
                        ("P", "Tubo de ar ou de óleo"),
                        ("/", "Procurar e inserir peça"),
                        ("Enter", "Repetir a última peça"),
                        ("T", "Texto"),
                        ("R / Shift + R", "Rodar / rodar ao contrário"),
                        ("H / V", "Espelhar na horizontal / na vertical"),
                        ("Setas / Shift + setas", "Mover a seleção 1 / 5 passos"),
                        ("Delete ou Backspace", "Apagar"),
                        ("Ctrl + D", "Duplicar"),
                        ("Ctrl + G / Ctrl + Shift + G", "Agrupar / desagrupar"),
                        (
                            "Shift (ao desenhar formas)",
                            "Linha reta, quadrado ou círculo"
                        ),
                    ],
                ),
                section(
                    "Simular, ver e folhas",
                    vec![
                        ("F5", "Simular / parar"),
                        ("F6", "Pausa / continuar"),
                        ("F7", "Um passo"),
                        ("F ou Ctrl + 9", "Ajustar à folha"),
                        ("Ctrl + 0", "Zoom 100 %"),
                        ("Ctrl + + / Ctrl + -", "Ampliar / reduzir"),
                        ("Ctrl + PgDn / Ctrl + PgUp", "Folha seguinte / anterior"),
                        ("Ctrl + T", "Nova folha"),
                        ("F1", "Esta lista"),
                    ],
                ),
                section(
                    "Rato",
                    vec![
                        (
                            "Botão direito",
                            "Menu de contexto; cancela uma ação em curso"
                        ),
                        ("Duplo clique numa peça", "Editar TAG e valor"),
                        ("Botão do meio ou Espaço + arrastar", "Deslocar a folha"),
                        (
                            "Roda / Shift + roda",
                            "Zoom no cursor / deslocar na horizontal"
                        ),
                        ("Arrastar no vazio", "Seleção por caixa"),
                        ("Ctrl + clique", "Juntar ou tirar da seleção"),
                        ("Ctrl + arrastar uma peça", "Arrastar uma cópia"),
                        (
                            "Alt + clique",
                            "Escolher a peça de baixo, quando se sobrepõem"
                        ),
                    ],
                ),
                section(
                    "Ficheiro e área de transferência",
                    vec![
                        ("Ctrl + N / Ctrl + O", "Novo / abrir"),
                        ("Ctrl + S / Ctrl + Shift + S", "Guardar / guardar como"),
                        ("Ctrl + Alt + S", "Guardar uma cópia"),
                        ("Ctrl + P / Ctrl + E", "Imprimir / exportar"),
                        ("Ctrl + W", "Fechar"),
                        ("Ctrl + Z / Ctrl + Y", "Desfazer / refazer"),
                        ("Ctrl + X / C / V", "Cortar / copiar / colar"),
                        ("Ctrl + Shift + V", "Colar no mesmo sítio"),
                        ("Ctrl + A / Ctrl + Shift + A", "Selecionar tudo / nada"),
                        ("Ctrl + Alt + C / V", "Copiar / colar a TAG e os bornes"),
                    ],
                ),
            ]
            .spacing(8)
        )
        .height(Length::Fixed(460.0)),
        horizontal_rule(1),
        row![
            horizontal_space(),
            button(text("Fechar").size(12).font(Font {
                weight: iced::font::Weight::Bold,
                ..UI
            }))
            .style(theme::primary)
            .padding(Padding::from([6.0, 18.0]))
            .on_press(Message::CloseShortcutsModal),
        ],
    ]
    .spacing(10)
    .width(680);

    let card = container(modal_content)
        .style(theme::dropdown_menu)
        .padding(Padding::from([16.0, 20.0]));

    wrap_modal(card, Message::CloseShortcutsModal)
}

/// Modal de aviso quando o utilizador tenta excluir a última página restante de um projeto.
pub fn view_close_last_page_modal<'a>(app: &'a CadeSimuApp) -> Element<'a, Message> {
    let t = tokens(&app.theme());
    let page_label = app
        .pages
        .first()
        .map(|p| p.name.as_str())
        .unwrap_or("Folha 1");

    let subtitle_msg = if app.is_modified {
        format!(
            "A folha \"{page_label}\" é a única página do projeto e há alterações não salvas. Excluir esta página fechará o projeto atual."
        )
    } else {
        format!(
            "A folha \"{page_label}\" é a única página restante do projeto. Excluir esta página fechará o projeto atual."
        )
    };

    let card = container(
        column![
            row![
                crate::icons::view_icon(crate::icons::Icon::Warning, 18, t.amber),
                text("Excluir Última Página (Fechar Projeto)")
                    .size(14.5)
                    .font(Font {
                        weight: iced::font::Weight::Bold,
                        ..UI
                    }),
                horizontal_space(),
                button(crate::icons::view_icon(
                    crate::icons::Icon::Close,
                    14,
                    t.text2
                ))
                .style(theme::tool)
                .padding(Padding::from([3.0, 6.0]))
                .on_press(Message::CancelCloseLastPage),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
            horizontal_rule(1),
            text(subtitle_msg).size(12.0).color(t.text).font(UI),
            container(
                text("Escolha se deseja salvar o projeto antes de encerrar ou descartar e iniciar uma área vazia.")
                    .size(11.0)
                    .color(t.text2)
                    .font(UI),
            )
            .style(theme::card)
            .padding(Padding::from([8.0, 10.0]))
            .width(Length::Fill),
            horizontal_rule(1),
            row![
                horizontal_space(),
                button(text("Cancelar").size(12.0).font(UI))
                    .style(theme::tool)
                    .padding(Padding::from([6.0, 12.0]))
                    .on_press(Message::CancelCloseLastPage),
                button(
                    row![
                        crate::icons::view_icon(crate::icons::Icon::Close, 13, t.on_danger),
                        text("Fechar sem Salvar").size(12.0).font(Font {
                            weight: iced::font::Weight::Bold,
                            ..UI
                        }),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center),
                )
                .style(theme::danger)
                .padding(Padding::from([6.0, 12.0]))
                .on_press(Message::ConfirmCloseLastPage),
                button(
                    row![
                        crate::icons::view_icon(crate::icons::Icon::Save, 13, t.on_primary),
                        text("Salvar e Fechar").size(12.0).font(Font {
                            weight: iced::font::Weight::Bold,
                            ..UI
                        }),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center),
                )
                .style(theme::primary)
                .padding(Padding::from([6.0, 14.0]))
                .on_press(Message::SaveAndCloseLastPage),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        ]
        .spacing(12)
        .width(520),
    )
    .style(theme::dropdown_menu)
    .padding(Padding::from([16.0, 18.0]));

    wrap_modal(card, Message::CancelCloseLastPage)
}

/// Modal completo de inserção e edição de Texto em Linha / Campo de Texto (`tipo == 8`).
pub fn view_text_editor_modal<'a>(app: &'a CadeSimuApp) -> Element<'a, Message> {
    let t = tokens(&app.theme());

    let mode_btn = |label: &'static str, target_sub: i32| {
        button(text(label).size(11.5).font(UI))
            .style(if app.text_editor_subvariant == target_sub {
                theme::tool_active
            } else {
                theme::tool
            })
            .padding(Padding::from([5.0, 10.0]))
            .on_press(Message::SetTextEditorSubvariant(target_sub))
    };

    let size_btn = |label: &'static str, preset_h: f32| {
        let active = (app.text_editor_size_world - preset_h).abs() < 0.25;
        button(text(label).size(11.0).font(MONO))
            .style(if active {
                theme::tool_active
            } else {
                theme::tool
            })
            .padding(Padding::from([4.0, 8.0]))
            .on_press(Message::SetTextEditorSize(preset_h))
    };

    let rot_btn = |label: &'static str, idx: i32| {
        button(text(label).size(11.0).font(MONO))
            .style(if app.text_editor_orientation == idx {
                theme::tool_active
            } else {
                theme::tool
            })
            .padding(Padding::from([4.0, 8.0]))
            .on_press(Message::SetTextEditorOrientation(idx))
    };

    let color_btn = |label: &'static str, rgb: i32| {
        let active = app.text_editor_color == rgb;
        button(text(label).size(11.0).font(UI))
            .style(if active {
                theme::tool_active
            } else {
                theme::tool
            })
            .padding(Padding::from([4.0, 8.0]))
            .on_press(Message::SetTextEditorColor(rgb))
    };

    let title_str = if app.text_editor_is_new {
        "Novo Texto no Esquema"
    } else {
        "Editar Texto no Esquema"
    };

    let card = container(
        column![
            row![
                crate::icons::view_icon(crate::icons::Icon::TextBox, 18, t.primary),
                text(title_str).size(15.0).font(Font {
                    weight: iced::font::Weight::Bold,
                    ..UI
                }),
                horizontal_space(),
                button(crate::icons::view_icon(
                    crate::icons::Icon::Close,
                    14,
                    t.text2
                ))
                .style(theme::tool)
                .padding(Padding::from([4.0, 6.0]))
                .on_press(Message::CloseTextEditorModal),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
            horizontal_rule(1),
            row![
                text("Modo:").size(11.5).color(t.text2),
                mode_btn("Texto em Linha", 0),
                mode_btn("Campo de Texto (Caixa)", 1),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
            column![
                text("Conteúdo (Enter para nova linha):")
                    .size(11.5)
                    .color(t.text2),
                text_editor(&app.text_editor_content)
                    .placeholder("Digite o texto, título ou legenda técnica...")
                    .on_action(Message::TextEditorAction)
                    .height(Length::Fixed(130.0))
                    .padding(8),
            ]
            .spacing(4),
            row![
                text("Tamanho:").size(11.5).color(t.text2),
                size_btn("P (2.4)", 2.4),
                size_btn("Normal (3.2)", 3.2),
                size_btn("Subtítulo (4.8)", 4.8),
                size_btn("Título (6.4)", 6.4),
                button(text("-").size(11.5).font(MONO))
                    .style(theme::tool)
                    .padding(Padding::from([4.0, 8.0]))
                    .on_press(Message::AdjustTextEditorSize(-0.4)),
                text(format!("{:.1} u", app.text_editor_size_world))
                    .size(11.5)
                    .font(MONO)
                    .color(t.text),
                button(text("+").size(11.5).font(MONO))
                    .style(theme::tool)
                    .padding(Padding::from([4.0, 8.0]))
                    .on_press(Message::AdjustTextEditorSize(0.4)),
            ]
            .spacing(5)
            .align_y(Alignment::Center),
            row![
                text("Estilo:").size(11.5).color(t.text2),
                button(
                    text(if app.text_editor_bold {
                        "Negrito: Ativo"
                    } else {
                        "Negrito"
                    })
                    .size(11.5)
                    .font(Font {
                        weight: if app.text_editor_bold {
                            iced::font::Weight::Bold
                        } else {
                            iced::font::Weight::Normal
                        },
                        ..UI
                    }),
                )
                .style(if app.text_editor_bold {
                    theme::tool_active
                } else {
                    theme::tool
                })
                .padding(Padding::from([4.0, 10.0]))
                .on_press(Message::ToggleTextEditorBold),
                horizontal_space(),
                text("Orientação:").size(11.5).color(t.text2),
                rot_btn("0°", 0),
                rot_btn("90°", 1),
                rot_btn("180°", 2),
                rot_btn("270°", 3),
            ]
            .spacing(5)
            .align_y(Alignment::Center),
            row![
                text("Cor:").size(11.5).color(t.text2),
                color_btn("Padrão", 0),
                color_btn("Vermelho", 0xDC2626),
                color_btn("Azul", 0x2563EB),
                color_btn("Verde", 0x16A34A),
                color_btn("Laranja", 0xD97706),
            ]
            .spacing(5)
            .align_y(Alignment::Center),
            horizontal_rule(1),
            row![
                text("Dica: clique duas vezes em qualquer texto no fólio para editar.")
                    .size(10.5)
                    .color(t.text2),
                horizontal_space(),
                button(text("Cancelar").size(12.0).font(UI))
                    .style(theme::tool)
                    .padding(Padding::from([6.0, 14.0]))
                    .on_press(Message::CloseTextEditorModal),
                button(
                    row![
                        crate::icons::view_icon(crate::icons::Icon::Check, 13, t.on_primary),
                        text("Aplicar Texto").size(12.0).font(Font {
                            weight: iced::font::Weight::Bold,
                            ..UI
                        }),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center),
                )
                .style(theme::primary)
                .padding(Padding::from([6.0, 16.0]))
                .on_press(Message::ConfirmTextEditorModal),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        ]
        .spacing(10)
        .width(580),
    )
    .style(theme::dropdown_menu)
    .padding(Padding::from([16.0, 18.0]));

    wrap_modal(card, Message::CloseTextEditorModal)
}

/// Popup interativo ao vivo para Variador CA (`DLG 220`, Hz) e Variador CC (`DLG 222`, V).
pub fn view_drive_popup_modal<'a>(app: &'a CadeSimuApp) -> Element<'a, Message> {
    let t = tokens(&app.theme());
    let Some(drive_id) = app.active_drive_popup_id else {
        return container(Space::new(0, 0)).into();
    };
    let Some(item) = app.doc.items.iter().find(|i| i.id == drive_id) else {
        return container(Space::new(0, 0)).into();
    };
    let st = app.doc.sim.get(drive_id);
    let is_dc = matches!(item.tipo, 1057..=1061);
    let is_4q = matches!(item.tipo, 1058 | 1060);
    let (min_val, max_val, unit, title) = if is_dc {
        (
            if is_4q { -240.0 } else { 0.0 },
            240.0,
            "V",
            "Variador de Velocidade CC (DLG 222)",
        )
    } else {
        (
            0.0,
            120.0,
            "Hz",
            "Variador de Velocidade CA / VFD (DLG 220)",
        )
    };
    let cur_sp = if st.drive_setpoint_custom {
        st.drive_setpoint_tenths as f32 / 10.0
    } else {
        item.value
            .split([';', ','])
            .next()
            .and_then(|s| s.trim().parse::<f32>().ok())
            .unwrap_or(if is_dc { 120.0 } else { 50.0 })
            .clamp(min_val, max_val)
    };
    let live_val = st.drive_level_tenths as f32 / 10.0;

    let cmd_btn = |lbl: &'static str, mode: u8| {
        button(text(lbl).size(11.0).font(UI))
            .style(if st.switch_pos == mode {
                theme::tool_active
            } else {
                theme::tool
            })
            .padding(Padding::from([5.0, 10.0]))
            .on_press(Message::ToggleDriveRun {
                item_id: drive_id,
                mode,
            })
    };

    let card = container(
        column![
            row![
                text(format!("{title} — {}", item.tag))
                    .size(13.5)
                    .font(Font {
                        weight: iced::font::Weight::Bold,
                        ..UI
                    })
                    .color(t.text),
                horizontal_space(),
                button(text("X").size(11.5))
                    .style(theme::tool)
                    .padding(Padding::from([2.0, 6.0]))
                    .on_press(Message::CloseDrivePopup),
            ]
            .align_y(Alignment::Center),
            horizontal_rule(1),
            row![
                text("Saída Atual:").size(11.5).color(t.text2),
                horizontal_space(),
                text(format!("{live_val:.1} {unit}"))
                    .size(16.0)
                    .font(Font {
                        weight: iced::font::Weight::Bold,
                        ..MONO
                    })
                    .color(if st.active { t.success } else { t.text2 }),
            ]
            .align_y(Alignment::Center),
            row![text(format!("Referência: {cur_sp:.1} {unit}"))
                .size(11.5)
                .font(MONO)
                .color(t.primary),],
            slider(min_val..=max_val, cur_sp, move |v| {
                Message::SetDriveSetpoint {
                    item_id: drive_id,
                    tenths: (v * 10.0).round() as i32,
                }
            })
            .step(0.5_f32),
            row![
                cmd_btn("Avanço", 1),
                cmd_btn("Parar", 3),
                cmd_btn("Reverso", 2),
                cmd_btn("Auto (Bornes)", 0),
            ]
            .spacing(6),
        ]
        .spacing(8)
        .width(360),
    )
    .style(theme::dropdown_menu)
    .padding(Padding::from([14.0, 16.0]));

    wrap_modal(card, Message::CloseDrivePopup)
}

/// O que uma importação ou exportação converteu, deixou só como desenho ou pôs de fora.
pub fn view_conversion_report_modal<'a>(
    app: &'a CadeSimuApp,
    report: &'a crate::conversion::ConversionReport,
) -> Element<'a, Message> {
    let t = tokens(&app.theme());
    let bold = Font {
        weight: iced::font::Weight::Bold,
        ..UI
    };
    let section = |title: String, lines: &'a [String], hint: &'static str| {
        let mut col = column![
            text(title).size(12.5).font(bold),
            text(hint).size(11).color(t.text2),
        ]
        .spacing(3);
        for line in lines {
            col = col.push(text(format!("·  {line}")).size(11.5));
        }
        col
    };

    let mut body = column![text(format!(
        "{} peça(s) convertida(s) e prontas a simular.",
        report.converted
    ))
    .size(12)]
    .spacing(14);
    if !report.drawing_only.is_empty() {
        body = body.push(section(
            format!("Só como desenho ({})", report.drawing_only.len()),
            &report.drawing_only,
            "Aparecem na folha mas o simulador não as reconhece.",
        ));
    }
    if !report.dropped.is_empty() {
        body = body.push(section(
            format!("De fora ({})", report.dropped.len()),
            &report.dropped,
            "Não passaram para o ficheiro de destino.",
        ));
    }
    if !report.notes.is_empty() {
        body = body.push(section(
            "Também".to_string(),
            &report.notes,
            "Outras diferenças.",
        ));
    }

    let content = column![
        row![
            crate::icons::view_icon(crate::icons::Icon::Info, 20, t.amber),
            text(report.title.clone()).size(16).font(bold),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
        scrollable(body).height(Length::Shrink),
        row![
            horizontal_space(),
            button(text("Fechar").size(12).font(UI))
                .padding([6.0, 14.0])
                .style(theme::primary)
                .on_press(Message::CloseConversionReport),
        ],
    ]
    .spacing(12);

    let card = container(content.width(480))
        .max_height(520.0)
        .style(theme::dropdown_menu)
        .padding(Padding::from([16.0, 20.0]));
    wrap_modal(card, Message::CloseConversionReport)
}
