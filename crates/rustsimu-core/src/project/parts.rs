//! Lista de peças: gerada a partir de todas as folhas do projeto.
//!
//! Cada aparelho físico conta uma vez: as peças desenhadas com a mesma TAG (bobina, contactos
//! principais e auxiliares) são o mesmo aparelho. Aparelhos iguais, isto é, do mesmo tipo e com o
//! mesmo valor, ficam numa linha com a quantidade. O modelo, a marca e o preço que o utilizador
//! escreve guardam-se por tipo e valor, e por isso sobrevivem a alterações do esquema.

use std::cmp::Ordering;
use std::collections::BTreeMap;

use crate::base::order::natural_cmp;
use crate::model::parts_list::{ManualLine, PartData, PartsList};
use crate::model::{ProjectPage, SchematicItem};
use crate::symbols::identity::{identity, is_part};
use crate::text::i18n::AppLanguage;

/// Campo editável de uma linha.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    Description,
    Quantity,
    Model,
    Brand,
    Price,
    Unit,
}

impl PartData {
    pub fn set(&mut self, field: Field, value: String) {
        match field {
            Field::Model => self.model = value,
            Field::Brand => self.brand = value,
            Field::Price => self.price = value,
            Field::Unit => self.unit = value,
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
    /// O nome que a peça tem sem artigo.
    pub name: String,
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

    /// Vai na lista e falta-lhe o preço.
    pub fn lacks_price(&self) -> bool {
        !self.data.excluded && self.quantity > 0 && self.unit_cents.is_none()
    }

    /// Há preço escrito que não se consegue ler.
    pub fn bad_price(&self) -> bool {
        !self.data.price.trim().is_empty() && self.unit_cents.is_none()
    }
}

pub fn build_rows_in(lang: AppLanguage, pages: &[ProjectPage], list: &PartsList) -> Vec<Row> {
    project_rows_in(lang, pages, list, false)
}

/// As linhas do projeto; com `each`, uma por aparelho, sem juntar os iguais.
pub fn project_rows_in(
    lang: AppLanguage,
    pages: &[ProjectPage],
    list: &PartsList,
    each: bool,
) -> Vec<Row> {
    let mut rows = group(lang, devices(pages, Some(lang)), list, each);
    rows.extend(list.manual.iter().enumerate().map(|(i, line)| {
        let quantity = line.quantity.trim().parse().unwrap_or(0);
        let mut r = row(
            String::new(),
            Some(i),
            Vec::new(),
            [line.description.clone(), line.description.clone()],
            quantity,
            line.data.clone(),
        );
        r.quantity_text = Some(line.quantity.clone());
        r
    }));
    rows
}

/// Os aparelhos de uma só folha: os que têm lá a peça principal, para cada um contar uma vez
/// no projeto. As linhas escritas à mão não são de folha nenhuma.
pub fn sheet_rows_in(
    lang: AppLanguage,
    pages: &[ProjectPage],
    list: &PartsList,
    page: usize,
    each: bool,
) -> Vec<Row> {
    let mut here = devices(pages, Some(lang));
    here.retain(|d| d.main.0 == page);
    group(lang, here, list, each)
}

/// Junta os aparelhos iguais numa linha, salvo com `each`. A quantidade dos cabos é em metros, se algum tiver
/// comprimento.
fn group(lang: AppLanguage, devices: Vec<Device>, list: &PartsList, each: bool) -> Vec<Row> {
    let mut groups: BTreeMap<(String, usize), Vec<Device>> = BTreeMap::new();
    for (k, device) in devices.into_iter().enumerate() {
        let alone = if each { k } else { 0 };
        let group = groups.entry((device.key.clone(), alone));
        group.or_default().push(device);
    }
    let mut rows: Vec<Row> = groups
        .into_iter()
        .map(|((key, _), devices)| {
            let named = |d: &&Device| !d.tag.is_empty();
            let mut tags: Vec<String> = (devices.iter().filter(named))
                .map(|d| d.tag.clone())
                .collect();
            tags.sort_by(|a, b| natural_cmp(a, b));
            let data = list.data(&key);
            let name = devices[0].description.clone();
            let mut description = titled(&data, &name);
            let mut quantity = devices.len() as u32;
            let cm: u32 = (devices.iter().filter_map(|d| d.length_cm)).fold(0, u32::saturating_add);
            if cm > 0 {
                quantity = cm.div_ceil(100);
                let missing: Vec<&str> = (devices.iter().filter(|d| d.length_cm.is_none()))
                    .map(|d| d.tag.as_str())
                    .collect();
                // Com a unidade escrita, os metros já estão ditos.
                let said = data.unit.trim().eq_ignore_ascii_case("m");
                description = match missing.is_empty() {
                    true if said => description,
                    true => lang.format("{} (metros)", &[&description]),
                    false => lang.format(
                        "{} (metros, sem o comprimento de {})",
                        &[&description, &missing.join(", ")],
                    ),
                };
            }
            row(key, None, tags, [name, description], quantity, data)
        })
        .collect();
    rows.sort_by(|a, b| match (a.tags.first(), b.tags.first()) {
        (Some(x), Some(y)) => natural_cmp(x, y),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => a.description.cmp(&b.description),
    });
    rows
}

/// A descrição do artigo, ou o nome da peça se não a tiver.
fn titled(data: &PartData, name: &str) -> String {
    match data.title.trim() {
        "" => name.to_string(),
        title => title.to_string(),
    }
}

fn row(
    key: String,
    manual: Option<usize>,
    tags: Vec<String>,
    [name, description]: [String; 2],
    quantity: u32,
    data: PartData,
) -> Row {
    let unit_cents = parse_price(&data.price);
    let subtotal_cents = unit_cents.map(|c| c.saturating_mul(i64::from(quantity)));
    Row {
        key,
        manual,
        tags,
        name,
        description,
        quantity,
        data,
        unit_cents,
        subtotal_cents,
        quantity_text: None,
    }
}

/// Soma dos subtotais das linhas incluídas, em cêntimos.
pub fn total_cents<'a>(rows: impl IntoIterator<Item = &'a Row>) -> i64 {
    rows.into_iter()
        .filter(|r| !r.data.excluded)
        .filter_map(|r| r.subtotal_cents)
        .fold(0, i64::saturating_add)
}

/// Linhas incluídas a que falta o preço.
pub fn missing_prices(rows: &[Row]) -> usize {
    rows.iter().filter(|r| r.lacks_price()).count()
}

// --- Aparelhos ------------------------------------------------------------------------------

struct Device {
    key: String,
    tag: String,
    description: String,
    /// Folha e número da peça principal.
    main: (usize, i32),
    /// Folha e número de cada uma das suas partes.
    places: Vec<(usize, i32)>,
    /// Só os cabos o têm.
    length_cm: Option<u32>,
}

/// Um aparelho na lista por aparelho.
pub struct ListedDevice {
    pub tag: String,
    pub description: String,
    pub data: PartData,
    /// Folha e número de cada uma das suas partes no esquema.
    pub places: Vec<(usize, i32)>,
}

/// Uma linha por aparelho, por ordem de TAG, sem os que ficam fora da lista.
pub fn listed_devices(
    lang: AppLanguage,
    pages: &[ProjectPage],
    list: &PartsList,
) -> Vec<ListedDevice> {
    let mut out: Vec<ListedDevice> = devices(pages, Some(lang))
        .into_iter()
        .map(|d| {
            let data = list.data(&d.key);
            let description = titled(&data, &d.description);
            ListedDevice {
                data,
                tag: d.tag,
                description: match d.length_cm {
                    Some(cm) => {
                        let length = crate::project::numbering::length_text(lang, cm);
                        format!("{description}, {length} m")
                    }
                    None => description,
                },
                places: d.places,
            }
        })
        .filter(|d| !d.data.excluded)
        .collect();
    out.sort_by(|a, b| {
        (a.tag.is_empty().cmp(&b.tag.is_empty()))
            .then_with(|| natural_cmp(&a.tag, &b.tag))
            .then_with(|| a.description.cmp(&b.description))
    });
    out
}

/// Folha e número da peça principal de cada aparelho da linha `key`.
pub fn devices_of(pages: &[ProjectPage], key: &str) -> Vec<(usize, i32)> {
    let all = devices(pages, None).into_iter();
    all.filter(|d| d.key == key).map(|d| d.main).collect()
}

/// Chave da linha de um artigo do catálogo.
pub fn article_key(article: &str) -> String {
    format!("a{article}")
}

/// O artigo de um aparelho: o da peça principal, ou o de outra das suas peças.
fn article_of<'a>(items: impl IntoIterator<Item = &'a SchematicItem>) -> Option<String> {
    let named = items.into_iter().filter(|i| i.article.is_some());
    let main = named.min_by_key(|i| (priority(i), i.tipo))?;
    main.article.clone()
}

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

/// Aparelhos físicos de todas as folhas.
fn devices(pages: &[ProjectPage], lang: Option<AppLanguage>) -> Vec<Device> {
    let mut by_tag: BTreeMap<String, Vec<(usize, &SchematicItem)>> = BTreeMap::new();
    let mut untagged = Vec::new();
    let all = pages.iter().enumerate();
    for (page, item) in all.flat_map(|(n, p)| p.doc.items.iter().map(move |i| (n, i))) {
        if !is_part(item) {
            continue;
        }
        let tag = normalized_tag(&item.tag);
        if tag.is_empty() {
            untagged.push(vec![(page, item)]);
        } else {
            by_tag.entry(tag).or_default().push((page, item));
        }
    }
    by_tag
        .into_values()
        .chain(untagged)
        .map(|items| {
            // A peça principal dá o nome: os contactos auxiliares só contam se não houver mais nada.
            let (home, main) = items
                .iter()
                .copied()
                .min_by_key(|(_, i)| (priority(i), i.tipo))
                .unwrap_or(items[0]);
            let (code, name) = identity(main);
            let name = match lang {
                Some(lang) => lang.localize_part(main, &name),
                None => name,
            };
            let value = main.value.trim();
            let article = article_of(items.iter().map(|(_, i)| *i));
            Device {
                key: article.map_or_else(|| format!("{code}|{value}"), |a| article_key(&a)),
                tag: main.tag.trim().to_string(),
                description: if value.is_empty() {
                    name
                } else {
                    format!("{name}, {value}")
                },
                main: (home, main.id),
                places: items.iter().map(|(page, i)| (*page, i.id)).collect(),
                length_cm: None,
            }
        })
        .chain(cables(pages, lang))
        .collect()
}

/// Um aparelho por cabo, juntos pelo tipo.
fn cables(pages: &[ProjectPage], lang: Option<AppLanguage>) -> Vec<Device> {
    let name = lang.unwrap_or_default().tr(CABLE);
    let device = |c: crate::project::cables::Cable| Device {
        key: (c.article.as_deref()).map_or_else(|| cable_key(&c.kind), article_key),
        description: match c.kind.as_str() {
            "" => name.to_string(),
            kind => format!("{name}, {kind}"),
        },
        tag: c.name,
        main: c.lines[0],
        places: c.lines,
        length_cm: c.length_cm,
    };
    crate::project::cables::collect(pages)
        .into_iter()
        .map(device)
        .collect()
}

const CABLE: &str = "Cabo";

fn cable_key(kind: &str) -> String {
    format!("t{}|{}", crate::model::CABO, kind.trim())
}

/// Chave da linha da lista a que `item` pertence, olhando para as peças com a mesma TAG
/// em `all` (todas as folhas). `None` se não for uma peça que se compra.
pub fn device_key<'a>(
    item: &'a SchematicItem,
    all: impl Iterator<Item = &'a SchematicItem>,
) -> Option<String> {
    if !item.is_cable() && !is_part(item) {
        return None;
    }
    let mut own: Vec<&SchematicItem> = match normalized_tag(&item.tag) {
        tag if tag.is_empty() => vec![item],
        _ => all.filter(|i| same_device(item, i)).collect(),
    };
    if own.is_empty() {
        own.push(item);
    }
    if let Some(article) = article_of(own.iter().copied()) {
        return Some(article_key(&article));
    }
    if item.is_cable() {
        let kind = own.iter().find(|i| !i.value.trim().is_empty());
        return Some(cable_key(kind.map_or("", |i| &i.value)));
    }
    let main = own.iter().min_by_key(|i| (priority(i), i.tipo))?;
    Some(format!("{}|{}", identity(main).0, main.value.trim()))
}

/// Se os dois são partes do mesmo aparelho, ou traços do mesmo cabo: têm a mesma TAG.
pub fn same_device(a: &SchematicItem, b: &SchematicItem) -> bool {
    let tag = normalized_tag(&a.tag);
    let alike = match a.is_cable() {
        true => b.is_cable(),
        false => !b.is_cable() && is_part(a) && is_part(b),
    };
    alike && !tag.is_empty() && normalized_tag(&b.tag) == tag
}

pub(crate) fn priority(item: &SchematicItem) -> u8 {
    match item.tipo {
        7000..=7015 | 8016..=8019 => 2,
        9000..=9002 => 1,
        _ => 0,
    }
}

fn normalized_tag(tag: &str) -> String {
    tag.trim().trim_start_matches('-').to_uppercase()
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

pub(crate) fn format_amount_in(lang: AppLanguage, cents: i64) -> String {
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

pub fn format_money_in(lang: AppLanguage, cents: i64, currency: &str) -> String {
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

#[cfg(test)]
mod tests;
