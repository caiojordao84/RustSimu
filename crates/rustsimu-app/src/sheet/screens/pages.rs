//! O nome, o número, o grupo e as propriedades de uma folha.

use super::{choice, field, model, open_form, Form};
use crate::app::state::State;
use crate::windows::title_blocks;
use crate::{AppWindow, FormField};
use rustsimu_core::sheet::pages::PageProperties;
use rustsimu_core::sheet::sheet_tree::{self, Group, Heading};
use rustsimu_core::sheet::title_block;
use rustsimu_core::text::i18n::AppLanguage;

/// Um campo das propriedades da folha.
#[derive(Debug, Clone, PartialEq)]
pub enum PageField {
    Name,
    Location,
    Function,
    Sheet,
    Format,
    Width,
    Height,
    Columns,
    Rows,
    /// O modelo da legenda.
    Block,
    Title,
    Subtitle,
    Entity,
    Author,
    Date,
    CheckedBy,
    CheckedDate,
    Revision,
    File,
    /// Um campo que o modelo inventou.
    Own(String),
}

pub fn ask_page_name(ui: &AppWindow, s: &mut State, index: usize) {
    let name = s.editor.pages[index].name.clone();
    let fields = vec![field(s, "Nome da folha", &name)];
    open_form(ui, s, Form::PageName(index), "Editar nome", fields);
}

/// O local e a função, com os que o projeto já tem e os mais comuns à escolha.
fn group_fields(s: &State, group: &Group) -> [FormField; 2] {
    let lang = s.lang;
    let known = sheet_tree::suggestions(&s.editor.pages);
    let hinted = |label: &str, value: &str, mut names: Vec<String>, usual: &[&str]| {
        // Os comuns, menos os que já lá estão, mesmo que noutra língua.
        let known = |n: &str| {
            AppLanguage::ALL
                .iter()
                .any(|l| names.iter().any(|k| k == l.tr(n)))
        };
        let new: Vec<_> = usual.iter().filter(|n| !known(n)).collect();
        names.extend(new.into_iter().map(|n| lang.tr(n).to_string()));
        FormField {
            hints: model(names.into_iter().map(Into::into).collect()),
            ..field(s, label, value)
        }
    };
    let functions = ["Potência", "Comando", "Pneumática", "Hidráulica"];
    [
        hinted("Local", &group.location, known.0, &["Quadro", "Máquina"]),
        hinted("Função", &group.function, known.1, &functions),
    ]
}

pub fn ask_group(ui: &AppWindow, s: &mut State, index: usize) {
    let group = Group::of(&s.editor.pages[index]);
    let mut fields = group_fields(s, &group).to_vec();
    let more = sheet_tree::following(&s.editor.pages, index).len() - 1;
    if more > 0 {
        let next = match more {
            1 => s.lang.tr("A esta e à seguinte").to_string(),
            n => s.lang.format("A esta e às {} seguintes", &[&n]),
        };
        let options = vec![s.lang.tr("Só a esta folha").to_string(), next];
        fields.push(choice(s, "Aplicar a", options, 0));
    }
    open_form(ui, s, Form::Group(index), "Local e função", fields);
    let title = format!(
        "{} · {}",
        ui.app().get_form_title(),
        crate::sheet::tree::page_name(s, index)
    );
    ui.app().set_form_title(title.into());
}

/// Muda o nome de um título da árvore, em todas as folhas que tem.
pub fn ask_heading(ui: &AppWindow, s: &mut State, heading: Heading) {
    let label = match heading {
        Heading::Location(_) => "Local",
        Heading::Function(_) => "Função",
    };
    let fields = vec![field(s, label, heading.name())];
    open_form(ui, s, Form::Heading(heading), "Mudar o nome", fields);
}

pub fn ask_page_number(ui: &AppWindow, s: &mut State, index: usize) {
    let count = s.editor.pages.len();
    if count < 2 {
        return;
    }
    let label = s.lang.format(
        "Informe o novo número (1..={}) para a folha '{}'.",
        &[&count, &s.editor.pages[index].name],
    );
    let mut number = field(s, "Número da folha", &(index + 1).to_string());
    number.label = label.into();
    open_form(
        ui,
        s,
        Form::PageNumber(index),
        "Editar número",
        vec![number],
    );
}

pub fn ask_page_properties(ui: &AppWindow, s: &mut State) {
    let page = &s.editor.pages[s.editor.active];
    let (props, group) = (PageProperties::of(page), Group::of(page));
    let (keys, fields) = page_fields(s, &props, &group).into_iter().unzip();
    let title = "Propriedades da folha e do carimbo";
    open_form(ui, s, Form::PageProperties(keys), title, fields);
}

/// Os campos das propriedades da folha, pela ordem em que aparecem.
pub(super) fn page_fields(
    s: &State,
    p: &PageProperties,
    group: &Group,
) -> Vec<(PageField, FormField)> {
    use rustsimu_core::model::PageFormat;
    let lang = s.lang;
    let doc = s.doc();
    let half = |f: FormField| FormField { half: true, ..f };
    let short = |label: &str, value: &str| half(field(s, label, value));
    let counted = |label: &str, value: &str, automatic: &str| FormField {
        placeholder: match automatic {
            "" => Default::default(),
            text => lang.format("Automático: {}", &[&text]).into(),
        },
        ..short(label, value)
    };
    let date = |label: &str, value: &str| FormField {
        hints: model(vec![crate::today().into()]),
        ..short(label, value)
    };
    let headed = |title: &str, f: FormField| FormField {
        heading: lang.tr(title).into(),
        ..f
    };

    let [location, function] = group_fields(s, group).map(half);
    let number = title_block::counted_number(doc);
    let (names, chosen) = title_blocks::choices(s, p.cajetin, p.design.as_ref());
    let mut all = vec![
        (
            PageField::Name,
            headed("Folha", field(s, "Nome da folha", &p.name)),
        ),
        (PageField::Location, location),
        (PageField::Function, function),
        (
            PageField::Block,
            headed("Carimbo", choice(s, "Modelo", names, chosen)),
        ),
        (PageField::Title, field(s, "Título", &p.title)),
        (PageField::Subtitle, field(s, "Subtítulo", &p.subtitle)),
        (PageField::Entity, short("Entidade", &p.entity)),
        (PageField::Author, short("Autor", &p.drawn_by)),
        (
            PageField::Sheet,
            counted("Número da folha", &p.sheet, &number),
        ),
        (PageField::Revision, short("Revisão", &p.signature)),
        (PageField::Date, date("Data", &p.drawn_date)),
        (
            PageField::CheckedDate,
            date("Data da verificação", &p.checked_date),
        ),
        (PageField::CheckedBy, short("Verificado por", &p.checked_by)),
        (
            PageField::File,
            counted("Arquivo", &p.file_ref, doc.place.file.trim()),
        ),
    ];
    // O nome é o que o utilizador escreveu no modelo: não se traduz.
    all.extend(p.extra.iter().map(|(name, value)| {
        let own = FormField {
            label: name.into(),
            ..short("", value)
        };
        (PageField::Own(name.clone()), own)
    }));

    let formats = PageFormat::ALL.map(|f| lang.tr(f.label()).to_string());
    let at = PageFormat::ALL.iter().position(|f| *f == p.format);
    let format = choice(s, "Formato", formats.to_vec(), at.unwrap_or(0));
    all.push((PageField::Format, headed("Papel", format)));
    if p.format == PageFormat::Custom {
        all.push((PageField::Width, short("Largura (mm)", &p.width_mm)));
        all.push((PageField::Height, short("Altura (mm)", &p.height_mm)));
    }
    let columns = short("Colunas da folha (4 a 24)", &p.columns);
    all.push((PageField::Columns, columns));
    let rows = short("Linhas da folha (4 a 16)", &p.rows);
    all.push((PageField::Rows, rows));
    all
}

/// Lê a janela de propriedades da folha.
pub(super) fn read_page_fields(
    s: &State,
    keys: &[PageField],
    fields: &[FormField],
) -> (PageProperties, Group) {
    use rustsimu_core::model::PageFormat;
    let page = &s.editor.pages[s.editor.active];
    let mut p = PageProperties::of(page);
    let mut group = Group::of(page);
    for (key, field) in keys.iter().zip(fields) {
        let text = field.value.to_string();
        let chosen = field.choice.max(0) as usize;
        match key {
            PageField::Name => p.name = text,
            PageField::Location => group = Group::new(&text, &group.function),
            PageField::Function => group = Group::new(&group.location, &text),
            PageField::Sheet => p.sheet = text,
            PageField::Format => {
                let format = PageFormat::ALL[chosen.min(PageFormat::ALL.len() - 1)];
                if format != p.format {
                    p.pick_format(format);
                }
            }
            PageField::Width => p.width_mm = text,
            PageField::Height => p.height_mm = text,
            PageField::Columns => p.columns = text,
            PageField::Rows => p.rows = text,
            PageField::Block => {
                if let Some((style, design)) = title_blocks::choice(s, chosen, p.cajetin) {
                    p.pick_design(style, design);
                }
            }
            PageField::Title => p.title = text,
            PageField::Subtitle => p.subtitle = text,
            PageField::Entity => p.entity = text,
            PageField::Author => p.drawn_by = text,
            PageField::Date => p.drawn_date = text,
            PageField::CheckedBy => p.checked_by = text,
            PageField::CheckedDate => p.checked_date = text,
            PageField::Revision => p.signature = text,
            PageField::File => p.file_ref = text,
            PageField::Own(name) => {
                match p.extra.iter_mut().find(|(n, _)| n == name) {
                    Some((_, value)) => *value = text,
                    // O modelo mudou e já não o tem, mas o que se escreveu não se perde.
                    None if !text.trim().is_empty() => p.extra.push((name.clone(), text)),
                    None => {}
                }
            }
        }
    }
    (p, group)
}
