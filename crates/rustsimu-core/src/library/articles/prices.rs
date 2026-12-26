//! A tabela de preços de um fornecedor, em Excel ou CSV: que coluna é cada coisa, e o que muda no
//! catálogo.

mod columns;
mod numbers;
mod quote;

use columns::{column, guess, width, SAMPLE};
use numbers::{cents, decimal_mark};

use super::*;
use crate::base::spreadsheet::{self, letters, Sheet, Value};

pub use quote::{Change, Quote};

/// Artigos novos de uma vez: a tabela inteira de um fabricante tem dezenas de milhares, e quase
/// nenhum interessa.
pub const MAX_NEW: usize = 5000;

/// O que se aproveita da tabela.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    Reference,
    Price,
    Brand,
    Description,
    Unit,
    Link,
}

/// `Preço unit. (€)` → `preco unit`.
fn simple(title: &str) -> String {
    let plain = title.chars().flat_map(char::to_lowercase).map(|c| match c {
        'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'í' | 'ì' | 'î' | 'ï' => 'i',
        'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
        'ú' | 'ù' | 'û' | 'ü' => 'u',
        'ç' => 'c',
        'ñ' => 'n',
        c if c.is_alphanumeric() => c,
        _ => ' ',
    });
    let plain: String = plain.collect();
    plain.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Uma coluna da tabela, para o utilizador a reconhecer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Column {
    /// O título ou, sem ele, a letra.
    pub name: String,
    /// O primeiro valor que lá está.
    pub sample: String,
}

/// Uma linha da tabela que serve: tem referência e preço.
#[derive(Debug, Clone)]
struct Offer {
    article: Article,
    cents: i64,
}

/// A tabela e o que cada coluna é.
#[derive(Debug, Clone)]
pub struct PriceTable {
    lang: AppLanguage,
    sheets: Vec<Sheet>,
    sheet: usize,
    /// A linha do cabeçalho.
    header: Option<usize>,
    /// A coluna de cada [`Field`], pela ordem deles.
    columns: [Option<usize>; 6],
    /// A marca de tudo, quando não há uma coluna para ela.
    brand: String,
    offers: Vec<Offer>,
    /// Linhas com referência e sem preço.
    unpriced: usize,
}

impl PriceTable {
    /// Lê o ficheiro e percebe que coluna é cada coisa. Os preços ficam escritos à maneira de
    /// `lang`.
    pub fn read(bytes: &[u8], lang: AppLanguage) -> Result<Self, Failure> {
        let mut sheets = spreadsheet::read(bytes)?;
        sheets.retain(|s| !s.rows.is_empty());
        if sheets.is_empty() {
            return Err(crate::failure!("A tabela está vazia."));
        }
        // A folha com mais linhas que servem.
        let tables = (0..sheets.len()).map(|sheet| {
            let mut table = Self {
                lang,
                sheets: std::mem::take(&mut sheets),
                sheet,
                header: None,
                columns: [None; 6],
                brand: String::new(),
                offers: Vec::new(),
                unpriced: 0,
            };
            table.guess();
            sheets = std::mem::take(&mut table.sheets);
            table
        });
        let tables: Vec<Self> = tables.collect();
        let best = (tables.into_iter().rev()).max_by_key(|t| t.offers.len());
        let mut best = best.ok_or_else(|| crate::failure!("A tabela está vazia."))?;
        best.sheets = sheets;
        Ok(best)
    }

    fn guess(&mut self) {
        let found = guess(&self.sheets[self.sheet]);
        (self.header, self.columns) = (found.header, found.columns);
        self.rebuild();
    }

    /// Os nomes das folhas.
    pub fn sheets(&self) -> impl Iterator<Item = &str> {
        self.sheets.iter().map(|s| s.name.as_str())
    }

    pub fn sheet(&self) -> usize {
        self.sheet
    }

    pub fn choose_sheet(&mut self, sheet: usize) {
        if sheet < self.sheets.len() && sheet != self.sheet {
            self.sheet = sheet;
            self.guess();
        }
    }

    /// As linhas depois do cabeçalho.
    fn rows(&self) -> &[Vec<Value>] {
        let rows = &self.sheets[self.sheet].rows;
        &rows[self.header.map_or(0, |h| h + 1)..]
    }

    /// Um valor como se escreve na língua do programa.
    fn shown(&self, value: &Value) -> String {
        let text = value.text().into_owned();
        match value {
            Value::Number(_) if self.lang != AppLanguage::En => text.replace('.', ","),
            _ => text,
        }
    }

    /// As colunas da folha.
    pub fn columns(&self) -> Vec<Column> {
        let rows = &self.sheets[self.sheet].rows;
        let header = self.header.map(|h| &rows[h]);
        let sample = &self.rows()[..self.rows().len().min(SAMPLE)];
        let columns = 0..width(sample).max(header.map_or(0, Vec::len));
        let named = columns.map(|at| {
            let title = header.and_then(|h| h.get(at)).map(Value::text);
            let title = title.unwrap_or_default();
            let title = title.split_whitespace().collect::<Vec<_>>().join(" ");
            Column {
                name: match title.as_str() {
                    "" => letters(at),
                    _ => title,
                },
                sample: column(sample, at)
                    .next()
                    .map_or(String::new(), |v| self.shown(v)),
            }
        });
        named.collect()
    }

    pub fn column(&self, field: Field) -> Option<usize> {
        self.columns[field as usize]
    }

    /// Diz que coluna é `field`. Se era outra coisa, deixa de ser.
    pub fn set_column(&mut self, field: Field, at: Option<usize>) {
        for column in &mut self.columns {
            if at.is_some() && *column == at {
                *column = None;
            }
        }
        self.columns[field as usize] = at;
        self.rebuild();
    }

    /// A marca de todos os artigos; só conta se nenhuma coluna a tiver.
    pub fn set_brand(&mut self, brand: &str) {
        self.brand = brand.to_string();
        self.rebuild();
    }

    /// Linhas com referência e sem preço.
    pub fn unpriced(&self) -> usize {
        self.unpriced
    }

    fn rebuild(&mut self) {
        let (mut offers, mut unpriced) = (Vec::new(), 0);
        if let Some(price_at) = self.column(Field::Price) {
            let rows = self.rows();
            let decimal = decimal_mark(column(rows, price_at));
            for row in rows {
                let text = |field: Field| {
                    let value = self.column(field).and_then(|at| row.get(at));
                    let text = value.map(Value::text).unwrap_or_default();
                    text.split_whitespace().collect::<Vec<_>>().join(" ")
                };
                let reference = text(Field::Reference);
                if reference.is_empty() {
                    continue;
                }
                let Some(cents) = row.get(price_at).and_then(|v| cents(v, decimal)) else {
                    unpriced += 1;
                    continue;
                };
                let brand = match self.column(Field::Brand) {
                    Some(_) => text(Field::Brand),
                    None => self.brand.trim().to_string(),
                };
                let link = text(Field::Link);
                offers.push(Offer {
                    article: Article {
                        reference,
                        brand,
                        description: text(Field::Description),
                        price: parts::format_amount_in(self.lang, cents),
                        unit: text(Field::Unit),
                        link: web_address(&link).map(|_| link).unwrap_or_default(),
                        ..Default::default()
                    },
                    cents,
                });
            }
        }
        (self.offers, self.unpriced) = (offers, unpriced);
    }
}
