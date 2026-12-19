//! Menu de contexto do botão direito na folha.

use iced::widget::{button, column, container, horizontal_rule, horizontal_space, row, text};
use iced::{Alignment, Element, Length, Padding};

use crate::app::{CadeSimuApp, Message};
use crate::canvas_view::CanvasMessage;
use crate::theme::{self, tokens, MONO, UI};

const WIDTH: f32 = 250.0;

/// Camada com o menu na posição `at` (coordenadas da janela).
pub fn view_context_menu<'a>(
    app: &'a CadeSimuApp,
    id: Option<i32>,
    at: iced::Point,
) -> Element<'a, Message> {
    let t = tokens(&app.theme());
    let entry = |label: String, key: &'static str, msg: Message| -> Element<'a, Message> {
        button(
            row![
                text(label).size(12).font(UI),
                horizontal_space(),
                text(key).size(11).font(MONO).color(t.text2),
            ]
            .spacing(16)
            .align_y(Alignment::Center),
        )
        .style(theme::menu_item)
        .padding(Padding::from([5.0, 12.0]))
        .width(Length::Fill)
        .on_press(msg)
        .into()
    };

    let mut items = column![].width(Length::Fill);
    match id.and_then(|id| app.doc.items.iter().find(|i| i.id == id)) {
        Some(item) => {
            let tag = item.tag.trim();
            if !item.is_wire() && !item.is_junction() {
                items = items.push(entry(
                    app.language.tr("Editar TAG e valor").into(),
                    app.language.tr("clique duplo"),
                    Message::Canvas(CanvasMessage::EditItemTag(item.id)),
                ));
                items = items.push(entry(
                    app.language.tr("Girar").into(),
                    "R",
                    Message::RotateClockwise,
                ));
                items = items.push(entry(
                    app.language.tr("Espelhar").into(),
                    "H / V",
                    Message::MirrorHorizontal,
                ));
                items = items.push(horizontal_rule(1));
            }
            items = items.push(entry(
                app.language.tr("Copiar").into(),
                "Ctrl+C",
                Message::Copy,
            ));
            items = items.push(entry(
                app.language.tr("Recortar").into(),
                "Ctrl+X",
                Message::Cut,
            ));
            items = items.push(entry(
                app.language.tr("Duplicar").into(),
                "Ctrl+D",
                Message::Duplicate,
            ));
            if !tag.is_empty() && !item.is_wire() {
                items = items.push(entry(
                    app.language.format("Contatos e peças de {}", &[&tag]),
                    "",
                    Message::SelectPropTab(1),
                ));
            }
            items = items.push(horizontal_rule(1));
            items = items.push(entry(
                app.language.tr("Excluir").into(),
                "Delete",
                Message::DeleteSelected,
            ));
        }
        None => {
            items = items.push(entry(
                app.language.tr("Colar").into(),
                "Ctrl+V",
                Message::Paste,
            ));
            items = items.push(entry(
                app.language.tr("Selecionar tudo").into(),
                "Ctrl+A",
                Message::SelectAll,
            ));
            items = items.push(horizontal_rule(1));
            items = items.push(entry(
                app.language.tr("Ajustar à folha").into(),
                "F",
                Message::FitToPage,
            ));
            items = items.push(entry(
                app.language.tr("Propriedades da folha").into(),
                "",
                Message::OpenPagePropertiesModal,
            ));
        }
    }

    let card = container(items)
        .style(theme::dropdown_menu)
        .padding(Padding::from([4.0, 0.0]))
        .width(Length::Fixed(WIDTH));

    // Não deixa o menu sair pela direita da janela.
    let x = at.x.min((app.layout.window_w - WIDTH - 8.0).max(0.0));
    let backdrop = iced::widget::mouse_area(iced::widget::Space::new(Length::Fill, Length::Fill))
        .on_press(Message::CloseContextMenu)
        .on_right_press(Message::CloseContextMenu);
    iced::widget::stack![
        backdrop,
        container(card).padding(Padding::ZERO.left(x).top(at.y)),
    ]
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}
