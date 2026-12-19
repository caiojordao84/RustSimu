//! Lista de peças: gerada a partir de todas as folhas do projeto.
//!
//! Cada aparelho físico conta uma vez: as peças desenhadas com a mesma TAG (bobina, contactos
//! principais e auxiliares) são o mesmo aparelho. Aparelhos iguais, isto é, do mesmo tipo e com o
//! mesmo valor, ficam numa linha com a quantidade. O modelo, a marca e o preço que o utilizador
//! escreve guardam-se por tipo e valor, e por isso sobrevivem a alterações do esquema.

use crate::i18n::AppLanguage;
use crate::model::{ProjectPage, SchematicItem};
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::collections::BTreeMap;

pub const MOEDA_INICIAL: &str = "€";

fn moeda_inicial() -> String {
    MOEDA_INICIAL.to_string()
}

/// O que o utilizador preencheu na lista.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartsList {
    #[serde(default = "moeda_inicial")]
    pub currency: String,
    /// Dados de cada tipo de peça, pela chave de [`Row::key`].
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub entries: BTreeMap<String, PartData>,
    /// Linhas escritas à mão: cabo, calha, bornes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub manual: Vec<ManualLine>,
}

impl Default for PartsList {
    fn default() -> Self {
        Self {
            currency: moeda_inicial(),
            entries: BTreeMap::new(),
            manual: Vec::new(),
        }
    }
}

impl PartsList {
    /// Nada preenchido: não precisa de ser gravada.
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    /// Dados de uma linha, criados vazios se ainda não existirem.
    pub fn entry_mut(&mut self, key: &str) -> &mut PartData {
        self.entries.entry(key.to_string()).or_default()
    }

    /// Retira os dados vazios, para o ficheiro não acumular chaves sem nada.
    pub fn prune(&mut self) {
        self.entries.retain(|_, d| !d.is_empty());
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartData {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub model: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub brand: String,
    /// Preço unitário tal como foi escrito; as contas fazem-se em cêntimos, ver [`parse_price`].
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub price: String,
    /// Fica fora da lista impressa e do total (peças que não se compram).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub excluded: bool,
}

impl PartData {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManualLine {
    #[serde(default)]
    pub description: String,
    /// Quantidade inteira, tal como foi escrita.
    #[serde(default)]
    pub quantity: String,
    #[serde(flatten)]
    pub data: PartData,
}

/// Campo editável de uma linha.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    Description,
    Quantity,
    Model,
    Brand,
    Price,
}

impl PartData {
    pub fn set(&mut self, field: Field, value: String) {
        match field {
            Field::Model => self.model = value,
            Field::Brand => self.brand = value,
            Field::Price => self.price = value,
            Field::Description | Field::Quantity => {}
        }
    }
}

impl ManualLine {
    pub fn set(&mut self, field: Field, value: String) {
        match field {
            Field::Description => self.description = value,
            Field::Quantity => self.quantity = value,
            _ => self.data.set(field, value),
        }
    }
}

/// Linha da lista, já com quantidade e contas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// Tipo de peça e valor; vazio nas linhas manuais.
    pub key: String,
    /// Índice em [`PartsList::manual`] nas linhas escritas à mão.
    pub manual: Option<usize>,
    pub tags: Vec<String>,
    pub description: String,
    pub quantity: u32,
    /// Quantidade escrita, nas linhas manuais (pode estar a meio de ser escrita).
    pub quantity_text: Option<String>,
    pub data: PartData,
    pub unit_cents: Option<i64>,
    pub subtotal_cents: Option<i64>,
}

impl Row {
    /// Quantidade como está escrita numa linha manual, ou a contada.
    pub fn data_quantity(&self) -> String {
        self.quantity_text
            .clone()
            .unwrap_or_else(|| self.quantity.to_string())
    }

    pub fn tags_label(&self) -> String {
        self.tags.join(", ")
    }

    /// Há preço escrito que não se consegue ler.
    pub fn bad_price(&self) -> bool {
        !self.data.price.trim().is_empty() && self.unit_cents.is_none()
    }
}

/// Lista completa: aparelhos do esquema e depois as linhas manuais.
pub fn build_rows(pages: &[ProjectPage], list: &PartsList) -> Vec<Row> {
    build_rows_in(Default::default(), pages, list)
}

pub(crate) fn build_rows_in(
    lang: AppLanguage,
    pages: &[ProjectPage],
    list: &PartsList,
) -> Vec<Row> {
    let mut groups: BTreeMap<String, (String, Vec<String>, u32)> = BTreeMap::new();
    for device in devices(pages, Some(lang)) {
        let group = groups
            .entry(device.key)
            .or_insert_with(|| (device.description, Vec::new(), 0));
        if !device.tag.is_empty() {
            group.1.push(device.tag);
        }
        group.2 += 1;
    }
    let mut rows: Vec<Row> = groups
        .into_iter()
        .map(|(key, (description, mut tags, quantity))| {
            tags.sort_by(|a, b| natural_cmp(a, b));
            let data = list.entries.get(&key).cloned().unwrap_or_default();
            row(key, None, tags, description, quantity, data)
        })
        .collect();
    rows.sort_by(|a, b| match (a.tags.first(), b.tags.first()) {
        (Some(x), Some(y)) => natural_cmp(x, y),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => a.description.cmp(&b.description),
    });
    rows.extend(list.manual.iter().enumerate().map(|(i, line)| {
        let quantity = line.quantity.trim().parse().unwrap_or(0);
        let mut r = row(
            String::new(),
            Some(i),
            Vec::new(),
            line.description.clone(),
            quantity,
            line.data.clone(),
        );
        r.quantity_text = Some(line.quantity.clone());
        r
    }));
    rows
}

fn row(
    key: String,
    manual: Option<usize>,
    tags: Vec<String>,
    description: String,
    quantity: u32,
    data: PartData,
) -> Row {
    let unit_cents = parse_price(&data.price);
    let subtotal_cents = unit_cents.map(|c| c.saturating_mul(i64::from(quantity)));
    Row {
        key,
        manual,
        tags,
        description,
        quantity,
        data,
        unit_cents,
        subtotal_cents,
        quantity_text: None,
    }
}

/// Soma dos subtotais das linhas incluídas, em cêntimos.
pub fn total_cents(rows: &[Row]) -> i64 {
    rows.iter()
        .filter(|r| !r.data.excluded)
        .filter_map(|r| r.subtotal_cents)
        .fold(0, i64::saturating_add)
}

/// Linhas incluídas a que falta o preço.
pub fn missing_prices(rows: &[Row]) -> usize {
    rows.iter()
        .filter(|r| !r.data.excluded && r.quantity > 0 && r.unit_cents.is_none())
        .count()
}

// --- Aparelhos ------------------------------------------------------------------------------

struct Device {
    key: String,
    tag: String,
    description: String,
}

/// Aparelhos físicos de todas as folhas.
/// Chave da linha de cada aparelho, pela TAG normalizada.
pub fn keys_by_tag(pages: &[ProjectPage]) -> BTreeMap<String, String> {
    devices(pages, None)
        .into_iter()
        .filter(|d| !d.tag.is_empty())
        .map(|d| (normalized_tag(&d.tag), d.key))
        .collect()
}

/// TAG como a lista a compara: sem espaços, sem o `-` inicial, em maiúsculas.
pub fn tag_key(tag: &str) -> String {
    normalized_tag(tag)
}

fn devices(pages: &[ProjectPage], lang: Option<AppLanguage>) -> Vec<Device> {
    let mut by_tag: BTreeMap<String, Vec<&SchematicItem>> = BTreeMap::new();
    let mut untagged = Vec::new();
    for item in pages.iter().flat_map(|p| &p.doc.items) {
        if !is_part(item) {
            continue;
        }
        let tag = normalized_tag(&item.tag);
        if tag.is_empty() {
            untagged.push(vec![item]);
        } else {
            by_tag.entry(tag).or_default().push(item);
        }
    }
    by_tag
        .into_values()
        .chain(untagged)
        .map(|items| {
            // A peça principal dá o nome: os contactos auxiliares só contam se não houver mais nada.
            let main = items
                .iter()
                .min_by_key(|i| (priority(i), i.tipo))
                .copied()
                .unwrap_or(items[0]);
            let (code, name) = identity(main);
            let name = match lang {
                Some(lang) => lang.localize_part(main, &name),
                None => name,
            };
            let value = main.value.trim();
            Device {
                key: format!("{code}|{value}"),
                tag: main.tag.trim().to_string(),
                description: if value.is_empty() {
                    name
                } else {
                    format!("{name}, {value}")
                },
            }
        })
        .collect()
}

/// Chave da linha da lista a que `item` pertence, olhando para as peças com a mesma TAG
/// em `all` (todas as folhas). `None` se não for uma peça que se compra.
pub fn device_key<'a>(
    item: &SchematicItem,
    all: impl Iterator<Item = &'a SchematicItem>,
) -> Option<String> {
    if !is_part(item) {
        return None;
    }
    let tag = normalized_tag(&item.tag);
    let main = if tag.is_empty() {
        item
    } else {
        all.filter(|i| is_part(i) && normalized_tag(&i.tag) == tag)
            .min_by_key(|i| (priority(i), i.tipo))
            .unwrap_or(item)
    };
    Some(format!("{}|{}", identity(main).0, main.value.trim()))
}

/// Peça que se compra: tudo menos fios, tubos, ligações, textos, figuras e alimentações.
pub fn is_part(item: &SchematicItem) -> bool {
    if item.is_wire() || item.is_junction() || item.is_graphic() {
        return false;
    }
    // Alimentações: são pontos de ligação à rede, não aparelhos.
    if matches!(item.tipo, 3000..=3011 | 3015) {
        return false;
    }
    if matches!(item.tipo, 0 | 20000) {
        let Some(symbol) = item.symbol_id_or_slug() else {
            return false;
        };
        // As caixas de posição soltas desenham uma válvula; não são uma peça cada uma.
        if let Some(Err(())) = crate::pneu::qet_hidraulico::simbolo_do_item(item) {
            let slug = crate::canonical::global_dictionary()
                .and_then(|d| d.get(symbol))
                .map(|e| e.slug.clone())
                .unwrap_or_default();
            if slug.starts_with(|c: char| c.is_ascii_digit()) {
                return false;
            }
        }
    }
    true
}

fn priority(item: &SchematicItem) -> u8 {
    match item.tipo {
        7000..=7015 | 8016..=8019 => 2,
        9000..=9002 => 1,
        _ => 0,
    }
}

/// Nome da peça como aparece na lista.
pub fn part_name(item: &SchematicItem) -> String {
    identity(item).1
}

/// Código estável do tipo de peça e nome para a lista.
fn identity(item: &SchematicItem) -> (String, String) {
    if !matches!(item.tipo, 0 | 20000) {
        if let Some(sym) = crate::symbols::find_symbol(item.tipo) {
            let name = match item.tipo {
                9000 => "Contator / relé".to_string(),
                _ => sym.name.to_string(),
            };
            return (format!("t{}", item.tipo), name);
        }
        return (format!("t{}", item.tipo), format!("Peça {}", item.tipo));
    }
    let Some(symbol) = item.symbol_id_or_slug() else {
        return (format!("t{}", item.tipo), "Peça".into());
    };
    if let Some(c) = crate::pneu::valvula::ConfigValvula::de_codigo(symbol) {
        return (format!("v{}", c.codigo()), c.descricao());
    }
    let class = symbol.trim().to_ascii_uppercase();
    // As peças da paleta de fluidos guardam a classe nos dois campos.
    if item.qet_type.as_deref() == item.symbol_id.as_deref() {
        if let Some(c) =
            crate::dictionary::global_concept_dictionary().get_by_fluidsim_class(&class)
        {
            return (format!("c{class}"), c.name_pt.clone());
        }
    }
    if let Some(el) = crate::canonical::global_dictionary().and_then(|d| d.get(symbol)) {
        return (format!("q{}", el.slug), el.name_pt.clone());
    }
    if let Some(c) = crate::dictionary::global_concept_dictionary().get_by_fluidsim_class(&class) {
        return (format!("c{class}"), c.name_pt.clone());
    }
    (format!("s{symbol}"), symbol.to_string())
}

fn normalized_tag(tag: &str) -> String {
    tag.trim().trim_start_matches('-').to_uppercase()
}

/// Ordem de TAGs que trata os números como números: `K2` antes de `K10`.
pub fn natural_cmp(a: &str, b: &str) -> Ordering {
    fn chunks(s: &str) -> Vec<Result<u64, String>> {
        let mut out = Vec::new();
        let mut rest = s.trim().trim_start_matches('-');
        while let Some(c) = rest.chars().next() {
            let digit = c.is_ascii_digit();
            let end = rest
                .find(|ch: char| ch.is_ascii_digit() != digit)
                .unwrap_or(rest.len());
            let (part, tail) = rest.split_at(end);
            out.push(if digit {
                Ok(part.parse().unwrap_or(u64::MAX))
            } else {
                Err(part.to_uppercase())
            });
            rest = tail;
        }
        out
    }
    chunks(a).cmp(&chunks(b)).then_with(|| a.cmp(b))
}

// --- Dinheiro -------------------------------------------------------------------------------

/// Preço em cêntimos. Aceita `12`, `12,5`, `12.50`, `1.234,56` e `1 234,56 €`; um separador
/// seguido de três algarismos é de milhares.
pub fn parse_price(text: &str) -> Option<i64> {
    if text.contains('-') {
        return None;
    }
    let kept: String = text
        .chars()
        .filter(|c| c.is_ascii_digit() || matches!(c, ',' | '.'))
        .collect();
    if !kept.chars().any(|c| c.is_ascii_digit()) {
        return None;
    }
    let (whole, cents) = match kept.rfind([',', '.']) {
        Some(i) if (1..=2).contains(&(kept.len() - i - 1)) => {
            let decimals = &kept[i + 1..];
            let cents: i64 = decimals.parse().ok()?;
            (
                &kept[..i],
                if decimals.len() == 1 {
                    cents * 10
                } else {
                    cents
                },
            )
        }
        _ => (kept.as_str(), 0),
    };
    let digits: String = whole.chars().filter(char::is_ascii_digit).collect();
    if digits.len() > 13 {
        return None;
    }
    let whole: i64 = if digits.is_empty() {
        0
    } else {
        digits.parse().ok()?
    };
    Some(whole * 100 + cents)
}

/// `123456` → `1 234,56`.
pub fn format_amount(cents: i64) -> String {
    format_amount_in(AppLanguage::Pt, cents)
}

fn format_amount_in(lang: AppLanguage, cents: i64) -> String {
    let whole = (cents / 100).to_string();
    let mut grouped = String::new();
    for (i, c) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i).is_multiple_of(3) {
            grouped.push(if lang == AppLanguage::En { ',' } else { ' ' });
        }
        grouped.push(c);
    }
    let decimal = if lang == AppLanguage::En { '.' } else { ',' };
    format!("{grouped}{decimal}{:02}", cents % 100)
}

/// Valor com a moeda à direita, como se escreve em português.
pub fn format_money(cents: i64, currency: &str) -> String {
    format_money_in(AppLanguage::Pt, cents, currency)
}

pub(crate) fn format_money_in(lang: AppLanguage, cents: i64, currency: &str) -> String {
    let currency = currency.trim();
    let amount = format_amount_in(lang, cents);
    if currency.is_empty() {
        amount
    } else if lang == AppLanguage::En {
        format!("{currency} {amount}")
    } else {
        format!("{amount} {currency}")
    }
}

// --- CSV ------------------------------------------------------------------------------------

/// CSV com `;` e vírgula decimal, que as folhas de cálculo em português abrem sem perguntas.
pub fn to_csv(rows: &[Row], currency: &str) -> String {
    to_csv_in(Default::default(), rows, currency)
}

pub(crate) fn to_csv_in(lang: AppLanguage, rows: &[Row], currency: &str) -> String {
    fn cell(s: &str) -> String {
        if s.contains([';', '"', '\n', '\r']) {
            format!("\"{}\"", s.replace('"', "\"\""))
        } else {
            s.to_string()
        }
    }
    let cur = currency.trim();
    let unit = if cur.is_empty() {
        String::new()
    } else {
        format!(" ({cur})")
    };
    let mut out = String::from("\u{feff}");
    out.push_str(&format!(
        "TAG;{};{};{};{};{}{unit};Subtotal{unit}\r\n",
        lang.tr("Descrição"),
        lang.tr("Quantidade"),
        lang.tr("Modelo"),
        lang.tr("Marca"),
        lang.tr("Preço unitário")
    ));
    let decimal = if lang == AppLanguage::En { '.' } else { ',' };
    let amount = |c: Option<i64>| c.map(|c| format!("{}{decimal}{:02}", c / 100, c % 100));
    for r in rows.iter().filter(|r| !r.data.excluded) {
        let line = [
            cell(&r.tags_label()),
            cell(&r.description),
            r.quantity.to_string(),
            cell(&r.data.model),
            cell(&r.data.brand),
            amount(r.unit_cents).unwrap_or_default(),
            amount(r.subtotal_cents).unwrap_or_default(),
        ];
        out.push_str(&line.join(";"));
        out.push_str("\r\n");
    }
    out.push_str(&format!(
        ";;;;;Total;{}\r\n",
        amount(Some(total_cents(rows))).unwrap_or_default()
    ));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn precos_escritos_de_varias_maneiras() {
        assert_eq!(parse_price("12"), Some(1200));
        assert_eq!(parse_price("12,5"), Some(1250));
        assert_eq!(parse_price("12.50 €"), Some(1250));
        assert_eq!(parse_price("1.234,56"), Some(123_456));
        assert_eq!(parse_price("1 234,56"), Some(123_456));
        assert_eq!(parse_price("1,234"), Some(123_400));
        assert_eq!(parse_price(",5"), Some(50));
        assert_eq!(parse_price(""), None);
        assert_eq!(parse_price("abc"), None);
        assert_eq!(parse_price("-3"), None);
        assert_eq!(format_money(123_456, "€"), "1 234,56 €");
        assert_eq!(format_money(5, ""), "0,05");
        assert_eq!(format_money(100_000_000, "R$"), "1 000 000,00 R$");
    }

    #[test]
    fn tags_por_ordem_natural() {
        let mut t = vec!["-K10", "-K2", "-KM1", "-K1", "H1"];
        t.sort_by(|a, b| natural_cmp(a, b));
        assert_eq!(t, ["H1", "-K1", "-K2", "-K10", "-KM1"]);
    }

    #[test]
    fn valores_em_ingles_preservam_a_moeda_e_os_centavos() {
        assert_eq!(
            format_money_in(AppLanguage::En, 123_456, "BRL"),
            "BRL 1,234.56"
        );
        assert_eq!(
            format_money_in(AppLanguage::Es, 123_456, "USD"),
            "1 234,56 USD"
        );
    }

    #[test]
    fn csv_escapa_e_soma() {
        let mut list = PartsList::default();
        list.manual.push(ManualLine {
            description: "Cabo; 1,5 mm²".into(),
            quantity: "25".into(),
            data: PartData {
                price: "0,80".into(),
                ..PartData::default()
            },
        });
        let rows = build_rows(&[], &list);
        let csv = to_csv(&rows, "€");
        assert!(
            csv.contains("\"Cabo; 1,5 mm²\";25;;;0,80;20,00\r\n"),
            "{csv}"
        );
        assert!(csv.ends_with(";;;;;Total;20,00\r\n"));
        let english = to_csv_in(AppLanguage::En, &rows, "€");
        assert!(english.contains("TAG;Description;Quantity;Model;Brand;Unit price"));
        assert!(english.contains("\"Cabo; 1,5 mm²\";25;;;0.80;20.00"));
        assert!(english.ends_with(";;;;;Total;20.00\r\n"));
        assert!(!list.is_empty() && PartsList::default().is_empty());
    }
}
