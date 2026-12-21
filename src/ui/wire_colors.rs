//! Janela "Cores dos condutores": uma cor por linha (L1, L2, L3, N, PE, CC).

use iced::widget::{button, column, container, horizontal_space, row, text, text_input, Space};
use iced::{Alignment, Element, Length, Padding};

use crate::app::{CadeSimuApp, Message};
use crate::theme::{self, tokens, MONO, UI};
use crate::wire_ink::rgb_color;
use crate::wires::{hex, Conductor};

/// Cores para escolher com um clique (as habituais dos condutores e mais algumas).
pub const SWATCHES: [(u32, &str); 12] = [
    (0x8B5A2B, "Marrom"),
    (0x262B31, "Preto"),
    (0x808890, "Cinza"),
    (0x2B95D6, "Azul-claro"),
    (0x1E4FA3, "Azul"),
    (0xC62828, "Vermelho"),
    (0xEF6C00, "Laranja"),
    (0xF2C900, "Amarelo"),
    (0x2E9E44, "Verde"),
    (0x7B3FA0, "Violeta"),
    (0xE91E8C, "Rosa"),
    (0xFFFFFF, "Branco"),
];

pub fn swatch<'a>(rgb: u32, size: f32, selected: bool) -> Element<'a, Message> {
    container(Space::new(size, size))
        .style(theme::wire_swatch(rgb_color(rgb), selected))
        .into()
}

pub fn view_wire_colors_modal<'a>(app: &'a CadeSimuApp) -> Element<'a, Message> {
    let t = tokens(&app.theme());

    let mut rows = column![].spacing(10);
    for c in Conductor::ALL {
        let current = app.wire_colors.get(c);
        let draft = app
            .wire_color_drafts
            .get(&c)
            .cloned()
            .unwrap_or_else(|| hex(current));
        let mut picks = row![].spacing(3);
        for (rgb, name) in SWATCHES {
            picks = picks.push(super::widgets::app_tooltip(
                button(swatch(rgb, 14.0, rgb == current))
                    .style(theme::tool)
                    .padding(2)
                    .on_press(Message::PickWireColor(c, rgb)),
                app.language.tr(name),
                iced::widget::tooltip::Position::Top,
            ));
        }
        let mut sample = row![swatch(current, 18.0, false)].spacing(4);
        if c == Conductor::PE {
            sample = sample.push(
                button(swatch(app.wire_colors.pe_stripe, 18.0, false))
                    .style(theme::tool)
                    .padding(0)
                    .on_press(Message::SwapPeStripe),
            );
        }
        rows = rows.push(
            row![
                sample.width(Length::Fixed(46.0)),
                text(app.language.tr(c.label()))
                    .size(12.5)
                    .font(UI)
                    .width(Length::Fixed(130.0)),
                text_input("#RRGGBB", &draft)
                    .on_input(move |s| Message::SetWireColorHex(c, s))
                    .font(MONO)
                    .size(12)
                    .padding(Padding::from([4.0, 6.0]))
                    .width(Length::Fixed(84.0))
                    .style(theme::field),
                picks,
            ]
            .spacing(10)
            .align_y(Alignment::Center),
        );
    }

    let content = column![
        row![
            text(app.language.tr("Cores dos condutores")).size(16).font(iced::Font {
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
            .on_press(Message::CloseWireColors),
        ]
        .align_y(Alignment::Center),
        text(
            app.language.tr("A cor do fio depende da alimentação. Um contorno destaca o fio do fundo. Clique na segunda amostra do terra para inverter as cores. Para alterar um único fio, use as propriedades dele."),
        )
        .size(12)
        .color(t.text2),
        rows,
        row![
            button(text(app.language.tr("Restaurar cores padrão")).size(12).font(UI))
                .style(theme::tool)
                .padding(Padding::from([6.0, 12.0]))
                .on_press(Message::ResetWireColors),
            horizontal_space(),
            button(text(app.language.tr("Fechar")).size(12).font(UI))
                .style(theme::primary)
                .padding(Padding::from([6.0, 18.0]))
                .on_press(Message::CloseWireColors),
        ]
        .align_y(Alignment::Center),
    ]
    .spacing(14)
    .width(Length::Fixed(720.0));

    let card = container(content)
        .style(theme::dropdown_menu)
        .padding(Padding::from([16.0, 20.0]));
    crate::ui::modals::wrap_modal(card, Message::CloseWireColors)
}
