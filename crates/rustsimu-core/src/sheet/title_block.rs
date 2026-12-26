//! A legenda da folha (o carimbo): um modelo em tabela, com colunas, linhas e células, e os
//! campos que a folha lhe dá.
//!
//! O modelo mede-se em milímetros e [`layout`] dá o desenho em unidades da folha, o mesmo para o
//! ecrã, o SVG, o PDF e o DXF. As letras são escolhidas aí, à medida da célula: ampliar ou
//! reduzir a folha multiplica tudo pelo mesmo número, e nenhum texto sai da caixa dele.
//!
//! Uma folha sem modelo próprio usa um dos dois do programa, conforme o `CajetinStyle`. Um modelo
//! do utilizador fica ligado à folha ([`Link`]) e o projeto guarda-o uma vez só ([`crate::model::title_block::gather`]).

pub mod editor;
mod exchange;
mod gallery;
mod layout;
mod shelf;

use std::sync::{Arc, LazyLock};

use crate::model::title_block::{Link, Template};
use crate::model::{CajetinStyle, SchematicDocument};
use crate::text::i18n::AppLanguage;

pub(crate) use exchange::from_node;
pub use exchange::{from_titleblock, to_titleblock, EXTENSION as TITLEBLOCK_EXTENSION};
pub use gallery::gallery;
pub use layout::{layout, layout_in, of, Label, Layout, Plate};
pub use shelf::{write as write_template, Shelf};

/// Da borda da folha à moldura onde a legenda assenta, em unidades.
pub const FRAME: f32 = 6.0;

/// Um campo que a folha dá à legenda: a chave, que fica no modelo entre chavetas, e o nome.
pub const FIELDS: [(&str, &str); 15] = [
    ("titulo", "Título"),
    ("subtitulo", "Subtítulo"),
    ("entidade", "Entidade"),
    ("autor", "Autor"),
    ("data", "Data"),
    ("verificado", "Verificado por"),
    ("data_verificacao", "Data da verificação"),
    ("revisao", "Revisão"),
    ("arquivo", "Arquivo"),
    ("local", "Local"),
    ("funcao", "Função"),
    ("nome", "Nome da folha"),
    ("folha", "Folha"),
    ("numero", "Número da folha"),
    ("total", "Total de folhas"),
];

/// "2 / 5" ou "2/5": um número destes é do programa, que o acerta quando as folhas mudam.
pub(crate) fn is_counted(text: &str) -> bool {
    let number = |s: &str| {
        let s = s.trim();
        !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
    };
    text.split_once('/')
        .is_some_and(|(n, total)| number(n) && number(total))
}

/// O número escrito à mão para esta folha, se não é o que o programa conta. O nome da folha
/// também não é: era o que lá ficava quando não se escrevia nada.
pub fn own_number(doc: &SchematicDocument) -> Option<&str> {
    let text = doc.title_block.sheet.trim();
    let automatic = text.is_empty() || text == doc.place.name.trim() || is_counted(text);
    (!automatic).then_some(text)
}

/// O número da folha na legenda: o escrito à mão ou "2 / 5".
pub fn sheet_number(doc: &SchematicDocument) -> String {
    match own_number(doc) {
        Some(own) => own.to_string(),
        None => counted_number(doc),
    }
}

/// O número que o programa conta: "2 / 5".
pub fn counted_number(doc: &SchematicDocument) -> String {
    let place = &doc.place;
    format!("{} / {}", place.number.max(1), place.total.max(1))
}

/// Este ponto da folha está em cima da legenda?
pub fn is_at(doc: &SchematicDocument, x: f32, y: f32) -> bool {
    let sheet = crate::project::xref::sheet_dimensions(doc);
    of(doc, sheet, AppLanguage::default()).is_some_and(|block| {
        let [left, top, w, h] = block.area;
        (left..=left + w).contains(&x) && (top..=top + h).contains(&y)
    })
}

/// O valor de um campo nesta folha. Uma chave que não é das nossas procura-se nos campos do
/// utilizador, sem olhar a maiúsculas.
pub fn value(doc: &SchematicDocument, key: &str) -> String {
    let (block, place) = (&doc.title_block, &doc.place);
    let text = match key {
        "titulo" => &block.title,
        "subtitulo" => &block.subtitle,
        "entidade" if crate::model::page::is_native(doc) => return String::new(),
        "entidade" => &block.entity,
        "autor" => &block.drawn_by,
        "data" => &block.drawn_date,
        "verificado" => &block.checked_by,
        "data_verificacao" => &block.checked_date,
        "revisao" => &block.signature,
        "local" => &block.location,
        "funcao" => &block.function,
        "nome" => &place.name,
        "arquivo" if block.file_ref.trim().is_empty() => &place.file,
        "arquivo" => &block.file_ref,
        "folha" => return sheet_number(doc),
        "numero" => return place.number.max(1).to_string(),
        "total" => return place.total.max(1).to_string(),
        other => {
            let lower = other.to_lowercase();
            let mut own = block.extra.iter();
            return own
                .find(|(name, _)| name.to_lowercase() == lower)
                .map(|(_, v)| v.trim().to_string())
                .unwrap_or_default();
        }
    };
    text.trim().to_string()
}

/// Parte um texto nos campos `{…}` e no que está entre eles.
fn pieces(text: &str) -> impl Iterator<Item = (bool, &str)> {
    let mut rest = text;
    std::iter::from_fn(move || {
        if rest.is_empty() {
            return None;
        }
        if let Some(inside) = rest.strip_prefix('{') {
            let end = inside.find(['}', '{', '\n']);
            if let Some(end) = end.filter(|e| inside[*e..].starts_with('}')) {
                rest = &inside[end + 1..];
                return Some((true, inside[..end].trim()));
            }
        }
        let first = rest.chars().next().map_or(0, char::len_utf8);
        let end = rest[first..].find('{').map_or(rest.len(), |i| i + first);
        let (piece, after) = rest.split_at(end);
        rest = after;
        Some((false, piece))
    })
}

/// O texto de uma célula com os valores da folha. Onde um campo está vazio, os traços e pontos
/// que o separavam do resto saem da ponta da linha.
pub fn expand(doc: &SchematicDocument, text: &str) -> String {
    let mut lines = Vec::new();
    for line in text.split('\n') {
        let (mut out, mut missing) = (String::new(), false);
        for (field, piece) in pieces(line) {
            if field {
                let v = value(doc, piece);
                missing |= v.is_empty();
                out.push_str(&v);
            } else {
                out.push_str(piece);
            }
        }
        let edge = |c: char| c.is_whitespace() || "—–-·|/,:".contains(c);
        lines.push(match missing {
            true => out.trim_matches(edge).to_string(),
            false => out.trim().to_string(),
        });
    }
    lines.join("\n").trim_matches('\n').to_string()
}

/// Os campos de um texto com os nomes na língua `lang`, para o utilizador os ler: `{título}`.
pub fn shown(lang: AppLanguage, text: &str) -> String {
    renamed(text, |key| {
        let (_, name) = FIELDS.iter().find(|(k, _)| *k == key)?;
        Some(lang.tr(name).to_string())
    })
}

/// O contrário de [`shown`]: aceita o nome de um campo em qualquer das línguas, ou a chave.
pub fn stored(text: &str) -> String {
    renamed(text, |name| {
        let name = name.to_lowercase();
        let same = |(key, label): &&(&str, &str)| {
            *key == name || (AppLanguage::ALL.iter()).any(|l| l.tr(label).to_lowercase() == name)
        };
        FIELDS.iter().find(same).map(|(key, _)| key.to_string())
    })
}

fn renamed(text: &str, rename: impl Fn(&str) -> Option<String>) -> String {
    let mut out = String::new();
    for (field, piece) in pieces(text) {
        if field {
            let name = rename(piece).unwrap_or_else(|| piece.to_string());
            out.push_str(&format!("{{{name}}}"));
        } else {
            out.push_str(piece);
        }
    }
    out
}

/// A largura, em unidades de um modelo, que há entre as margens da folha.
pub fn room(doc: &SchematicDocument) -> f32 {
    (crate::model::page::sheet_dimensions_cad(doc).0 - 2.0 * FRAME) / scale(doc)
}

/// Uma folha só com os dados da legenda de `doc`, em que um campo por preencher mostra o nome
/// dele entre chavetas: ao desenhar um modelo, vê-se onde cada um fica.
pub fn sample(
    doc: &SchematicDocument,
    template: &Template,
    lang: AppLanguage,
) -> SchematicDocument {
    let mut sample = SchematicDocument {
        title_block: doc.title_block.clone(),
        place: doc.place.clone(),
        settings: doc.settings.clone(),
        ..Default::default()
    };
    for (key, label) in FIELDS {
        if !value(&sample, key).is_empty() {
            continue;
        }
        let name = format!("{{{}}}", lang.tr(label));
        let (block, place) = (&mut sample.title_block, &mut sample.place);
        match key {
            "titulo" => block.title = name,
            "subtitulo" => block.subtitle = name,
            "entidade" => block.entity = name,
            "autor" => block.drawn_by = name,
            "data" => block.drawn_date = name,
            "verificado" => block.checked_by = name,
            "data_verificacao" => block.checked_date = name,
            "revisao" => block.signature = name,
            "arquivo" => block.file_ref = name,
            "local" => block.location = name,
            "funcao" => block.function = name,
            "nome" => place.name = name,
            _ => {}
        }
    }
    for own in own_fields(template) {
        if value(&sample, &own).is_empty() {
            let shown = format!("{{{own}}}");
            sample.title_block.extra.insert(own, shown);
        }
    }
    sample
}

/// Os campos do utilizador que os modelos das folhas pedem e o programa não conhece.
pub fn own_fields(template: &Template) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for cell in &template.cells {
        for (_, name) in pieces(&cell.text).filter(|(field, _)| *field) {
            let known = FIELDS.iter().any(|(key, _)| *key == name)
                || found
                    .iter()
                    .any(|f| f.to_lowercase() == name.to_lowercase());
            if !known && !name.is_empty() {
                found.push(name.to_string());
            }
        }
    }
    found
}

// --- O modelo de cada folha ----------------------------------------------------------------------

static COMPACT: LazyLock<Arc<Template>> = LazyLock::new(|| Arc::new(gallery::compact()));
static FULL: LazyLock<Arc<Template>> = LazyLock::new(|| Arc::new(gallery::full()));

/// O modelo do programa para este estilo; `None` sem legenda.
pub fn builtin(style: CajetinStyle) -> Option<&'static Arc<Template>> {
    match style {
        CajetinStyle::None => None,
        CajetinStyle::Cajetin1 => Some(&COMPACT),
        CajetinStyle::Cajetin2 => Some(&FULL),
    }
}

/// O modelo com que a legenda desta folha se desenha; `None` sem legenda.
pub fn template_of(doc: &SchematicDocument) -> Option<&Arc<Template>> {
    let ours = builtin(doc.settings.cajetin_style())?;
    let own = doc.title_block.design.as_ref().and_then(Link::template);
    Some(own.unwrap_or(ours))
}

/// Altura da legenda da folha, em unidades; 0 sem legenda.
pub fn height(doc: &SchematicDocument) -> f32 {
    template_of(doc).map_or(0.0, |t| t.height() * scale(doc))
}

/// Quanto a legenda cresce nesta folha: um esquema do QElectroTech fica com as medidas dele, em
/// píxeis, e as peças têm o triplo do tamanho das nossas.
pub(crate) fn scale(doc: &SchematicDocument) -> f32 {
    match crate::model::page::is_native(doc) {
        true => 1020.0 / 330.0,
        false => 1.0,
    }
}

/// Dá um modelo à folha: um do utilizador ou, com `None`, o do programa que o estilo disser.
pub fn set(doc: &mut SchematicDocument, style: CajetinStyle, own: Option<Arc<Template>>) {
    let style = match (style, &own) {
        (CajetinStyle::None, Some(_)) => CajetinStyle::Cajetin1,
        (style, _) => style,
    };
    doc.settings.set_cajetin_style(style);
    doc.title_block.design = own.map(Link::new);
}

#[cfg(test)]
mod tests;
