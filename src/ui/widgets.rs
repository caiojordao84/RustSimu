use iced::widget::{text, tooltip};
use iced::Element;

use crate::theme::{self, UI};

pub fn app_tooltip<'a, M: 'a>(
    content: impl Into<Element<'a, M>>,
    tip: impl Into<String>,
    position: tooltip::Position,
) -> Element<'a, M> {
    tooltip(content, text(tip.into()).size(12).font(UI), position)
        .style(theme::tooltip)
        .padding(6.0)
        .gap(4.0)
        .into()
}

/// Mantém o valor original da opção mesmo quando dois rótulos coincidem.
#[derive(Clone, PartialEq)]
pub struct Choice<T> {
    value: T,
    label: String,
}

impl<T> std::fmt::Display for Choice<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.label)
    }
}

type LocalizedList<'a, T> =
    iced::widget::PickList<'a, Choice<T>, Vec<Choice<T>>, Choice<T>, crate::app::Message>;

pub fn localized_pick_list<'a, T: ToString + Copy + PartialEq + 'a>(
    lang: crate::i18n::AppLanguage,
    values: impl AsRef<[T]>,
    current: T,
    select: impl Fn(T) -> crate::app::Message + 'a,
) -> LocalizedList<'a, T> {
    named_pick_list(
        values.as_ref().iter().copied(),
        current,
        |value| lang.tr(&value.to_string()).to_owned(),
        select,
    )
}

pub fn named_pick_list<'a, T: Clone + PartialEq + 'a>(
    values: impl IntoIterator<Item = T>,
    current: T,
    label: impl Fn(&T) -> String,
    select: impl Fn(T) -> crate::app::Message + 'a,
) -> LocalizedList<'a, T> {
    let choice = |value: T| Choice {
        label: label(&value),
        value,
    };
    let options: Vec<_> = values.into_iter().map(choice).collect();
    iced::widget::pick_list(options, Some(choice(current)), move |option| {
        select(option.value)
    })
}
