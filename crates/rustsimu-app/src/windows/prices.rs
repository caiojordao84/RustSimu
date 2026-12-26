//! A tabela de preços de um fornecedor, na janela do catálogo: escolher as colunas, ver o que
//! muda e aceitar. As regras estão em [`rustsimu_core::library::articles`].

use crate::app::link::{on, Link};
use slint::ComponentHandle;

use crate::app::state::State;
use crate::windows::articles::{merged_text, model, reload_list, say, store};
use crate::{AppWindow, Articles, PriceField, PriceOption, PriceRow, Prices};
use rustsimu_core::library::articles::{self, Field, PriceTable, Quote, MAX_NEW};

/// Linhas mostradas de cada vez; para ver as outras, procura-se.
const MAX_ROWS: usize = 100;
/// Na janela, a escolha a seguir às dos campos é a da folha.
const SHEET: usize = Field::ALL.len();

/// A tabela aberta e o que ela faz ao catálogo.
pub struct Import {
    table: PriceTable,
    quote: Quote,
    /// Juntar também os artigos novos.
    add: bool,
}

/// Mostra a tabela lida do ficheiro `file`.
pub fn open(ui: &AppWindow, s: &mut State, table: PriceTable, file: &str) {
    s.shelf.prices = Some(Import {
        table,
        quote: Quote::default(),
        // Num catálogo vazio, a tabela só serve para juntar.
        add: s.shelf.catalog.is_empty(),
    });
    let g = ui.global::<Prices>();
    g.set_file(file.into());
    g.set_brand("".into());
    g.set_query("".into());
    g.set_choosing(-1);
    refresh(ui, s);
    g.set_open(true);
    let title = s.lang.tr("Importar tabela de preços");
    ui.global::<Articles>().set_title(title.into());
}

/// Fecha a tabela sem mexer no catálogo.
pub fn close(ui: &AppWindow, s: &mut State) {
    if s.shelf.prices.take().is_some() {
        ui.global::<Prices>().set_open(false);
        let title = s.lang.tr("Catálogo de artigos");
        ui.global::<Articles>().set_title(title.into());
    }
}

/// Volta a comparar a tabela com o catálogo e mostra tudo.
fn refresh(ui: &AppWindow, s: &mut State) {
    let g = ui.global::<Prices>();
    let lang = s.lang;
    let Some(import) = &mut s.shelf.prices else {
        return;
    };
    s.shelf.catalog.reload();
    import.quote = s.shelf.catalog.quote(&import.table, &g.get_query());
    let (table, quote) = (&import.table, &import.quote);

    let mut sheets = table.sheets();
    let several = table.sheets().count() > 1;
    let sheet = sheets.nth(table.sheet()).filter(|_| several);
    g.set_sheet(sheet.unwrap_or_default().into());
    let columns = table.columns();
    let fields = Field::ALL.map(|field| {
        let column = table.column(field).and_then(|at| columns.get(at));
        PriceField {
            name: lang.tr(field.name()).into(),
            column: column.map(|c| c.name.as_str()).unwrap_or_default().into(),
            sample: column.map(|c| c.sample.as_str()).unwrap_or_default().into(),
        }
    });
    g.set_fields(model(fields.to_vec()));
    g.set_ask_brand(table.column(Field::Brand).is_none());

    let all = quote.changed.iter().chain(&quote.new);
    let rows = all.take(MAX_ROWS).map(|change| {
        let mine = change.id.and_then(|id| s.shelf.catalog.get(id));
        let shown = mine.unwrap_or(&change.offer);
        let detail = match shown.description.trim() {
            "" => &change.offer.description,
            _ => &shown.description,
        };
        PriceRow {
            name: shown.name().into(),
            detail: detail.into(),
            old: change.old_price.as_deref().unwrap_or_default().into(),
            price: change.offer.price.as_str().into(),
            note: match (change.id, &change.old_price) {
                (None, _) => lang.tr("Novo artigo").into(),
                (Some(_), None) => lang.tr("Só completa os dados").into(),
                _ => "".into(),
            },
        }
    });
    let rows: Vec<PriceRow> = rows.collect();
    let count = quote.changed.len() + quote.new.len();
    let ready = table.column(Field::Reference).is_some() && table.column(Field::Price).is_some();
    let nothing = count + quote.same + quote.repeated + quote.unsure == 0;
    let note = if ready && nothing && !g.get_query().trim().is_empty() {
        lang.tr("Nenhuma linha com este texto.").to_string()
    } else if count > MAX_ROWS {
        let more = count - MAX_ROWS;
        lang.format("Mais {} · Digite mais para filtrar", &[&more])
    } else {
        String::new()
    };
    g.set_rows(model(rows));
    g.set_note(note.into());

    let counts = [
        ("A atualizar: {}", quote.changed.len()),
        ("Novos: {}", quote.new.len()),
        ("Já iguais: {}", quote.same),
        ("Sem preço: {}", table.unpriced()),
        ("Repetidos na tabela: {}", quote.repeated),
        ("Com a mesma referência em várias marcas: {}", quote.unsure),
    ];
    let counts = counts.iter().filter(|(_, n)| *n > 0);
    let counts: Vec<String> = counts.map(|(text, n)| lang.format(text, &[n])).collect();
    let summary = if !ready {
        lang.tr("Escolha a coluna da referência e a do preço.")
            .to_string()
    } else if counts.is_empty() {
        lang.tr("Nenhuma linha tem referência e preço.").to_string()
    } else {
        counts.join(" · ")
    };
    g.set_summary(summary.into());
    let too_many = quote.new.len() > MAX_NEW;
    let (text, problem) = match quote.new.len() {
        0 => (String::new(), String::new()),
        n if too_many => (
            String::new(),
            lang.format(
                "{} artigos novos são demais para juntar de uma vez. Procure só os que interessam.",
                &[&n],
            ),
        ),
        n => (
            lang.format("Juntar também os artigos novos ({})", &[&n]),
            String::new(),
        ),
    };
    g.set_new_text(text.into());
    g.set_new_problem(problem.into());
    ready_to_import(ui, import);
}

fn ready_to_import(ui: &AppWindow, import: &Import) {
    let g = ui.global::<Prices>();
    let new = import.quote.new.len();
    let adds = import.add && (1..=MAX_NEW).contains(&new);
    g.set_add_new(import.add);
    g.set_can_import(adds || !import.quote.changed.is_empty());
}

pub fn search(ui: &AppWindow, s: &mut State) {
    refresh(ui, s);
}

pub fn brand_edited(ui: &AppWindow, s: &mut State, brand: &str) {
    if let Some(import) = &mut s.shelf.prices {
        import.table.set_brand(brand);
        refresh(ui, s);
    }
}

pub fn add_toggled(ui: &AppWindow, s: &mut State) {
    if let Some(import) = &mut s.shelf.prices {
        import.add = !import.add;
        ready_to_import(ui, import);
    }
}

/// Abre a escolha da coluna de um campo, ou da folha.
pub fn choose(ui: &AppWindow, s: &mut State, what: usize) {
    let Some(import) = &s.shelf.prices else {
        return;
    };
    let table = &import.table;
    let (title, options) = if let Some(field) = Field::ALL.get(what) {
        let current = table.column(*field);
        let none = PriceOption {
            name: s.lang.tr("Nenhuma").into(),
            sample: "".into(),
            on: current.is_none(),
        };
        let columns = table.columns().into_iter().enumerate();
        let columns = columns.map(|(at, column)| PriceOption {
            name: column.name.into(),
            sample: column.sample.into(),
            on: current == Some(at),
        });
        (field.name(), std::iter::once(none).chain(columns).collect())
    } else {
        let sheets = table.sheets().enumerate();
        let sheets = sheets.map(|(at, name)| PriceOption {
            name: name.into(),
            sample: "".into(),
            on: at == table.sheet(),
        });
        ("Folha do arquivo", sheets.collect::<Vec<_>>())
    };
    let g = ui.global::<Prices>();
    g.set_choosing_title(s.lang.tr(title).into());
    g.set_options(model(options));
    g.set_choosing(what as i32);
}

pub fn option_picked(ui: &AppWindow, s: &mut State, index: usize) {
    let g = ui.global::<Prices>();
    let what = usize::try_from(g.get_choosing()).ok();
    if let (Some(import), Some(what)) = (&mut s.shelf.prices, what) {
        match Field::ALL.get(what) {
            // A primeira é "Nenhuma".
            Some(field) => import.table.set_column(*field, index.checked_sub(1)),
            None if what == SHEET => import.table.choose_sheet(index),
            None => {}
        }
        refresh(ui, s);
    }
    g.set_choosing(-1);
}

/// Passa os preços ao catálogo.
pub fn import(ui: &AppWindow, s: &mut State) {
    let Some(import) = s.shelf.prices.as_ref() else {
        return;
    };
    s.shelf.catalog.reload();
    // Outra janela do programa pode ter mudado o catálogo entretanto.
    let quote = (s.shelf.catalog).quote(&import.table, &ui.global::<Prices>().get_query());
    let done = s.shelf.catalog.accept(&quote, import.add);
    close(ui, s);
    ui.global::<Articles>().set_query("".into());
    reload_list(ui, s);
    let mut text = merged_text(s.lang, &done);
    let mut list = s.editor.parts.clone();
    if articles::refresh(&mut list, &s.shelf.catalog) > 0 {
        text.push('\n');
        text += s
            .lang
            .tr("Para levar os preços à lista de peças: Atualizar o projeto.");
    }
    say(ui, text);
    store(ui, s);
}

/// Liga a janela.
pub(crate) fn connect(ui: &AppWindow, link: &Link) {
    let g = ui.global::<Prices>();
    on!(g, link, on_search, |ui, s, _query| search(ui, s));
    on!(g, link, on_brand_edited, |ui, s, brand| brand_edited(
        ui, s, &brand
    ));
    on!(g, link, on_choose, |ui, s, what| choose(
        ui,
        s,
        what as usize
    ));
    on!(g, link, on_option_picked, |ui, s, i| option_picked(
        ui, s, i as usize
    ));
    on!(g, link, on_add_toggled, |ui, s| add_toggled(ui, s));
    on!(g, link, on_import, |ui, s| import(ui, s));
    on!(g, link, on_cancel, |ui, s| close(ui, s));
}
