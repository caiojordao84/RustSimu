//! Folha da lista de peças: uma linha por tipo de aparelho, com modelo, marca e preço editáveis.

use iced::widget::{button, checkbox, column, container, row, scrollable, text, text_input, Space};
use iced::{Alignment, Element, Length, Padding};

use crate::app::{CadeSimuApp, Message};
use crate::parts::{format_money_in, missing_prices, total_cents, Field, Row};
use crate::theme::{self, tokens, MONO, UI};

const W_CHECK: f32 = 26.0;
const W_TAG: f32 = 120.0;
const W_QTY: f32 = 56.0;
const W_PRICE: f32 = 100.0;
const W_SUBTOTAL: f32 = 120.0;
const W_ACTION: f32 = 28.0;

pub fn view_parts_list(app: &CadeSimuApp) -> Element<'_, Message> {
    let lang = app.language;
    let t = tokens(&app.theme());
    let rows = app.parts_rows();
    let currency = app.parts.currency.clone();

    let header = row![
        column![
            text(lang.tr("Lista de peças")).size(16).font(UI).color(t.text),
            text(lang.tr("Inclui todas as folhas. Peças com a mesma TAG contam como um aparelho. Aparelhos do mesmo tipo e valor ficam na mesma linha."))
                .size(11)
                .color(t.text2),
        ]
        .spacing(2)
        .width(Length::Fill),
        text(lang.tr("Moeda")).size(11).color(t.text2),
        text_input("€", &app.parts.currency)
            .on_input(Message::PartsCurrency)
            .padding(Padding::from([4.0, 6.0]))
            .size(12)
            .width(56)
            .style(theme::field),
        icon_button(crate::icons::Icon::AddAfter, lang.tr("Linha manual"), Message::PartsAddManual, &t),
        icon_button(crate::icons::Icon::ExportPdf, lang.tr("Exportar CSV"), Message::ExportPartsCsv, &t),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    let heading = |label: &'static str| text(label).size(11).font(UI).color(t.text2);
    let columns = row![
        Space::with_width(W_CHECK),
        heading("TAG").width(W_TAG),
        heading(lang.tr("Descrição")).width(Length::FillPortion(4)),
        heading(lang.tr("Qtd.")).width(W_QTY),
        heading(lang.tr("Modelo")).width(Length::FillPortion(2)),
        heading(lang.tr("Marca")).width(Length::FillPortion(2)),
        heading(lang.tr("Preço unitário")).width(W_PRICE),
        heading("Subtotal").width(W_SUBTOTAL),
        Space::with_width(W_ACTION),
    ]
    .spacing(6)
    .align_y(Alignment::Center);

    let mut body = column![].spacing(3);
    if rows.is_empty() {
        body = body.push(
            container(
                text(lang.tr("O projeto ainda não tem peças. Desenhe o esquema ou adicione uma linha manual."))
                    .size(12)
                    .color(t.text2),
            )
            .padding(16),
        );
    }
    let mut manual_started = false;
    for r in &rows {
        if r.manual.is_some() && !manual_started {
            manual_started = true;
            body = body.push(
                container(
                    text(lang.tr("Material avulso"))
                        .size(11)
                        .font(UI)
                        .color(t.text2),
                )
                .padding(Padding::ZERO.top(8).bottom(2)),
            );
        }
        body = body.push(view_row(lang, r, &currency, &t));
    }

    let total = total_cents(&rows);
    let missing = missing_prices(&rows);
    let footer = row![
        text(if missing > 0 {
            lang.format("Linhas sem preço excluídas do total: {}", &[&missing])
        } else {
            String::new()
        })
        .size(11)
        .color(t.amber)
        .width(Length::Fill),
        text("Total").size(13).font(UI).color(t.text),
        text(format_money_in(lang, total, &currency))
            .size(14)
            .font(MONO)
            .color(t.text)
            .width(W_SUBTOTAL),
        Space::with_width(W_ACTION),
    ]
    .spacing(10)
    .align_y(Alignment::Center);

    container(
        column![
            header,
            container(columns).padding(Padding::from([6.0, 0.0])),
            scrollable(body).height(Length::Fill),
            container(footer).padding(Padding::ZERO.top(8)),
        ]
        .spacing(6),
    )
    .padding(16)
    .width(Length::Fill)
    .height(Length::Fill)
    .style(theme::workspace)
    .into()
}

fn icon_button<'a>(
    icon: crate::icons::Icon,
    label: &'static str,
    message: Message,
    t: &theme::Tokens,
) -> Element<'a, Message> {
    button(
        row![
            crate::icons::view_icon(icon, 13, t.text),
            text(label).size(12).font(UI),
        ]
        .spacing(5)
        .align_y(Alignment::Center),
    )
    .style(theme::tool)
    .padding(Padding::from([4.0, 8.0]))
    .on_press(message)
    .into()
}

fn view_row<'a>(
    lang: crate::i18n::AppLanguage,
    r: &Row,
    currency: &str,
    t: &theme::Tokens,
) -> Element<'a, Message> {
    let dim = r.data.excluded;
    let ink = if dim { t.text2 } else { t.text };
    let input = |value: &str, placeholder: &'static str, field: Field| {
        let key = r.key.clone();
        let manual = r.manual;
        text_input(placeholder, value)
            .on_input(move |v| match manual {
                Some(i) => Message::PartsEditManual(i, field, v),
                None => Message::PartsEdit(key.clone(), field, v),
            })
            .padding(Padding::from([3.0, 6.0]))
            .size(12)
            .style(theme::field)
    };

    let include: Element<'a, Message> = match r.manual {
        None => {
            let key = r.key.clone();
            checkbox("", !dim)
                .on_toggle(move |on| Message::PartsToggleExcluded(key.clone(), !on))
                .size(14)
                .into()
        }
        Some(_) => Space::with_width(W_CHECK).into(),
    };
    let (description, quantity): (Element<'a, Message>, Element<'a, Message>) = match r.manual {
        Some(_) => (
            input(
                &r.description,
                lang.tr("Descrição (cabo, calha, bornes…)"),
                Field::Description,
            )
            .width(Length::FillPortion(4))
            .into(),
            input(&r.data_quantity(), "0", Field::Quantity)
                .width(W_QTY)
                .into(),
        ),
        None => (
            text(r.description.clone())
                .size(12)
                .color(ink)
                .width(Length::FillPortion(4))
                .into(),
            text(r.quantity.to_string())
                .size(12)
                .font(MONO)
                .color(ink)
                .width(W_QTY)
                .into(),
        ),
    };
    let subtotal = if dim {
        text(lang.tr("fora da lista")).size(11).color(t.text2)
    } else if r.bad_price() {
        text(lang.tr("preço inválido")).size(11).color(t.danger)
    } else {
        text(
            r.subtotal_cents
                .map(|c| format_money_in(lang, c, currency))
                .unwrap_or_default(),
        )
        .size(12)
        .font(MONO)
        .color(ink)
    };
    let action: Element<'a, Message> = match r.manual {
        Some(i) => button(crate::icons::view_icon(
            crate::icons::Icon::Delete,
            13,
            t.danger,
        ))
        .style(theme::tool)
        .padding(Padding::from([3.0, 6.0]))
        .on_press(Message::PartsRemoveManual(i))
        .into(),
        None => Space::with_width(W_ACTION).into(),
    };

    row![
        container(include).width(W_CHECK),
        text(r.tags_label())
            .size(12)
            .font(MONO)
            .color(ink)
            .width(W_TAG),
        description,
        quantity,
        input(&r.data.model, lang.tr("Modelo"), Field::Model).width(Length::FillPortion(2)),
        input(&r.data.brand, lang.tr("Marca"), Field::Brand).width(Length::FillPortion(2)),
        input(&r.data.price, lang.tr("0,00"), Field::Price).width(W_PRICE),
        container(subtotal).width(W_SUBTOTAL),
        container(action).width(W_ACTION),
    ]
    .spacing(6)
    .align_y(Alignment::Center)
    .into()
}
