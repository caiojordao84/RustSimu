//! Adivinhar o que cada coluna de uma tabela de preços tem.

use std::collections::HashSet;

use super::{simple, Field};
use crate::base::spreadsheet::{Sheet, Value};

/// Linhas onde se procura o cabeçalho.
const HEADER_ROWS: usize = 40;
/// Linhas que chegam para perceber uma coluna.
pub(super) const SAMPLE: usize = 500;

impl Field {
    pub const ALL: [Self; 6] = [
        Self::Reference,
        Self::Price,
        Self::Brand,
        Self::Description,
        Self::Unit,
        Self::Link,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Reference => "Referência",
            Self::Price => "Preço unitário",
            Self::Brand => "Marca",
            Self::Description => "Descrição",
            Self::Unit => "Unidade",
            Self::Link => "Ficha técnica",
        }
    }

    /// Como os fornecedores chamam a esta coluna, sem acentos nem sinais, do mais certo para o
    /// menos.
    fn titles(self) -> &'static [&'static str] {
        match self {
            Self::Reference => &[
                "referencia",
                "ref",
                "reference",
                "referencia comercial",
                "commercial reference",
                "part number",
                "part no",
                "order code",
                "order number",
                "order no",
                "catalog number",
                "catalogue number",
                "cat no",
                "article number",
                "article no",
                "artikelnummer",
                "artikel nr",
                "art nr",
                "bestellnummer",
                "bestell nr",
                "mlfb",
                "sku",
                "product code",
                "item number",
                "item no",
                "codigo",
                "cod",
                "code",
                "modelo",
                "model",
                "type code",
                "artigo",
                "articulo",
                "article",
                "typ",
            ],
            Self::Price => &[
                "preco unitario",
                "preco",
                "precio unitario",
                "precio",
                "unit price",
                "list price",
                "price",
                "pvp",
                "p v p",
                "pvr",
                "preco de tabela",
                "preco de lista",
                "tarifa",
                "listenpreis",
                "bruttopreis",
                "preis",
                "valor",
                "valor unitario",
                "prix",
            ],
            Self::Brand => &[
                "marca",
                "fabricante",
                "brand",
                "manufacturer",
                "hersteller",
                "marque",
                "make",
            ],
            Self::Description => &[
                "descricao",
                "designacao",
                "descripcion",
                "denominacion",
                "denominacao",
                "description",
                "bezeichnung",
                "beschreibung",
                "produto",
                "producto",
                "product",
                "nome",
                "nombre",
                "name",
                "designation",
            ],
            Self::Unit => &[
                "unidade",
                "unidad",
                "unit",
                "un",
                "und",
                "uni",
                "u m",
                "um",
                "uom",
                "unidade de medida",
                "unit of measure",
                "einheit",
                "me",
            ],
            Self::Link => &[
                "ficha tecnica",
                "datasheet",
                "data sheet",
                "datenblatt",
                "link",
                "url",
                "website",
                "web",
                "hiperligacao",
                "enlace",
                "documentacao",
            ],
        }
    }

    /// Palavras que dizem que a coluna é outra coisa, por mais parecido que seja o resto.
    fn never(self) -> &'static [&'static str] {
        match self {
            Self::Reference => &[
                "ean",
                "ean13",
                "gtin",
                "barras",
                "barcode",
                "upc",
                "cliente",
                "customer",
                "pautal",
                "taric",
                "aduaneiro",
                "antiga",
                "anterior",
                "old",
            ],
            Self::Price => &[
                "desconto",
                "descuento",
                "discount",
                "rabatt",
                "moeda",
                "moneda",
                "currency",
                "preiseinheit",
                "familia",
                "grupo",
                "anterior",
                "antigo",
                "old",
                "data",
                "fecha",
                "date",
            ],
            Self::Unit => &[
                "preco",
                "precio",
                "price",
                "valor",
                "preis",
                "embalagem",
                "embalaje",
                "pack",
                "caixa",
                "caja",
                "quantidade",
                "cantidad",
                "qty",
                "peso",
                "weight",
            ],
            Self::Brand | Self::Description | Self::Link => &[],
        }
    }

    /// Até que ponto `title` é o nome desta coluna; 0 não é.
    fn likeness(self, title: &str) -> u32 {
        let words: Vec<&str> = title.split(' ').collect();
        if title.is_empty() || words.iter().any(|w| self.never().contains(w)) {
            return 0;
        }
        let titles = self.titles();
        let score = |(i, name): (usize, &&str)| {
            let order = (titles.len() - i) as u32;
            let base = if title == *name {
                300
            } else if title.strip_prefix(name).is_some_and(|r| r.starts_with(' ')) {
                200
            } else if format!(" {title} ").contains(&format!(" {name} ")) {
                100
            } else {
                return 0;
            };
            base + order
        };
        titles.iter().enumerate().map(score).max().unwrap_or(0)
    }
}

/// O que se percebeu de uma folha.
#[derive(Default)]
pub(super) struct Guess {
    pub(super) header: Option<usize>,
    pub(super) columns: [Option<usize>; 6],
}

pub(super) fn guess(sheet: &Sheet) -> Guess {
    let mut best = Guess::default();
    let mut top = 0;
    for (at, row) in sheet.rows.iter().take(HEADER_ROWS).enumerate() {
        let titles: Vec<String> = (row.iter())
            .map(|v| match v {
                Value::Text(text) if text.chars().count() <= 60 => simple(text),
                _ => String::new(),
            })
            .collect();
        let mut matches: Vec<(u32, usize, usize)> = Vec::new();
        for (f, field) in Field::ALL.into_iter().enumerate() {
            for (c, title) in titles.iter().enumerate() {
                matches.push((field.likeness(title), f, c));
            }
        }
        // O mais certo escolhe primeiro; em caso de empate, a coluna mais à esquerda.
        matches.sort_by_key(|(score, f, c)| (std::cmp::Reverse(*score), *f, *c));
        let mut columns = [None; 6];
        let mut total = 0;
        for (score, f, c) in matches.into_iter().filter(|(score, ..)| *score > 0) {
            if columns[f].is_none() && !columns.contains(&Some(c)) {
                columns[f] = Some(c);
                total += 100 + score;
            }
        }
        let count = columns.iter().flatten().count();
        let useful = columns[0].is_some() || columns[1].is_some();
        if useful && count >= 2 && total > top {
            top = total;
            best = Guess {
                header: Some(at),
                columns,
            };
        }
    }
    let rows = &sheet.rows[best.header.map_or(0, |h| h + 1).min(sheet.rows.len())..];
    let rows = &rows[..rows.len().min(SAMPLE)];
    if best.columns[1].is_none() {
        best.columns[1] = priced_column(rows, &best.columns);
    }
    if best.columns[0].is_none() {
        best.columns[0] = reference_column(rows, &best.columns);
    }
    best
}

pub(super) fn width(rows: &[Vec<Value>]) -> usize {
    rows.iter().map(Vec::len).max().unwrap_or(0)
}

/// Os valores escritos de uma coluna.
pub(super) fn column(rows: &[Vec<Value>], at: usize) -> impl Iterator<Item = &Value> {
    let cells = rows.iter().filter_map(move |r| r.get(at));
    cells.filter(|v| !v.is_empty())
}

/// Sem cabeçalho: a primeira coluna quase só com preços, de preferência com cêntimos.
fn priced_column(rows: &[Vec<Value>], taken: &[Option<usize>]) -> Option<usize> {
    let score = |at: usize| {
        let (mut all, mut good, mut cents) = (0, 0, 0);
        for value in column(rows, at) {
            all += 1;
            let text = value.text();
            // `LC1D09` também tem números.
            let letters = text.chars().filter(|c| c.is_alphabetic()).count();
            if letters <= 3 && text.chars().any(|c| c.is_ascii_digit()) {
                good += 1;
                cents += usize::from(text.contains([',', '.']));
            }
        }
        (all * 2 > rows.len() && good * 10 >= all * 8).then_some((cents * 2 > all, at))
    };
    let free = (0..width(rows)).filter(|c| !taken.contains(&Some(*c)));
    free.filter_map(score)
        .min_by_key(|(cents, at)| (!*cents, *at))
        .map(|(_, at)| at)
}

/// Sem cabeçalho: a primeira coluna de códigos curtos, quase todos diferentes, de preferência com
/// letras e sem espaços: nem o número da linha, nem a descrição.
fn reference_column(rows: &[Vec<Value>], taken: &[Option<usize>]) -> Option<usize> {
    let codes = |at: usize| {
        let texts: Vec<_> = column(rows, at).map(Value::text).collect();
        let good = texts.iter().filter(|t| {
            t.chars().any(|c| c.is_ascii_digit())
                && (2..=30).contains(&t.chars().count())
                && t.split_whitespace().count() <= 3
        });
        let different: HashSet<&str> = texts.iter().map(|t| &**t).collect();
        let fits = texts.len() * 2 > rows.len()
            && good.count() * 10 >= texts.len() * 6
            && different.len() * 10 >= texts.len() * 8;
        let plain = texts
            .iter()
            .filter(|t| !t.contains(char::is_whitespace) && t.chars().any(char::is_alphabetic));
        fits.then_some((plain.count() * 2 < texts.len(), at))
    };
    let free = (0..width(rows)).filter(|c| !taken.contains(&Some(*c)));
    free.filter_map(codes).min().map(|(_, at)| at)
}
