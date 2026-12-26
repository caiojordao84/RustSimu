//! Numerar os fios.

use super::{choice, field, open_form, toggle, Form};
use crate::app::state::State;
use crate::{AppWindow, FormField};
use rustsimu_core::project::numbering;

/// O que se escolheu na janela "Numerar os fios"; fica para a próxima vez.
#[derive(Debug, Clone, Copy)]
pub struct NumberChoice {
    pub page: bool,
    pub all: bool,
    pub first: u32,
    pub plain: bool,
}

impl Default for NumberChoice {
    fn default() -> Self {
        Self {
            page: false,
            all: false,
            first: 1,
            plain: false,
        }
    }
}

pub fn numbers_dialog(ui: &AppWindow, s: &mut State) {
    let c = s.numbers;
    let tr = |keys: [&'static str; 2]| keys.map(|k| s.lang.tr(k).to_string()).to_vec();
    let fields = vec![
        choice(
            s,
            "Onde",
            tr(["Projeto inteiro", "Só esta folha"]),
            c.page.into(),
        ),
        choice(
            s,
            "Quais",
            tr(["Os que faltam ou se repetem", "Todos de novo"]),
            c.all.into(),
        ),
        field(s, "Primeiro número", &c.first.to_string()),
        toggle(s, "Alimentação com o nome da linha (L1, N, PE)", !c.plain),
        toggle(
            s,
            "Numerar os fios novos ao desenhar",
            numbering::is_automatic(&s.editor.pages),
        ),
    ];
    open_form(ui, s, Form::Numbers, "Numerar os fios", fields);
}

/// Guarda as escolhas; devolve a folha, se for só essa.
fn number_choice(s: &mut State, fields: &[FormField]) -> Option<usize> {
    s.numbers = NumberChoice {
        page: fields[0].choice == 1,
        all: fields[1].choice == 1,
        first: fields[2].value.trim().parse().unwrap_or(1),
        plain: fields[3].choice == 0,
    };
    s.numbers.page.then_some(s.editor.active)
}

pub(super) fn accept_numbers(ui: &AppWindow, s: &mut State, fields: &[FormField]) {
    let page = number_choice(s, fields);
    let c = s.numbers;
    let options = numbering::Options {
        page,
        all: c.all,
        first: c.first,
        named: !c.plain,
    };
    let mut count = 0;
    let changed = s.editor.edit_pages(|pages| {
        let before = pages.to_vec();
        numbering::set_automatic(pages, fields[4].choice == 1, !c.plain);
        count = numbering::number(pages, options);
        *pages != before[..]
    });
    let text = match count {
        0 => s.lang.tr("Os fios já estavam numerados.").to_string(),
        n => s.lang.format("Números dados: {}.", &[&n]),
    };
    numbers_changed(ui, s, changed, text);
}

/// Tirar os números desliga também a numeração ao desenhar: senão, voltavam.
pub(super) fn remove_numbers(ui: &AppWindow, s: &mut State, fields: &[FormField]) {
    let page = number_choice(s, fields);
    let mut count = 0;
    let changed = s.editor.edit_pages(|pages| {
        let off = numbering::set_automatic(pages, false, true);
        count = numbering::clear(pages, page);
        off || count > 0
    });
    let text = s.lang.format("Números removidos: {}.", &[&count]);
    numbers_changed(ui, s, changed, text);
}

fn numbers_changed(ui: &AppWindow, s: &mut State, changed: bool, text: String) {
    if changed {
        crate::sheet::edit::edited(ui, s);
        crate::sheet::panel::rebuild(ui, s);
    }
    ui.app().set_status(text.into());
}
