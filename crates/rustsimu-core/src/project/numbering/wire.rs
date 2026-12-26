//! As propriedades de um fio: secção, comprimento e o troço a que pertence.

use std::collections::{HashMap, HashSet};

use super::names::{drawn, longest, show_in_run};
use crate::model::SchematicItem;
use crate::project::wires;
use crate::sim::graph::{item_pin_points, point_on_segment};
use crate::text::i18n::AppLanguage;

/// Os fios de uma folha: cada um vai de um borne, nó ou derivação a outro, num ou em vários
/// troços (índices em `items`).
pub fn runs(items: &[SchematicItem]) -> Vec<Vec<usize>> {
    let wires: Vec<usize> = (0..items.len())
        .filter(|&k| items[k].is_conductor())
        .collect();
    let mut stops: HashSet<(i32, i32)> = HashSet::new();
    for item in items {
        if matches!(item.tipo, 4013 | 4014) {
            stops.insert((item.x1, item.y1));
        } else if !item.is_wire() && !item.is_junction() && !item.is_graphic() {
            stops.extend(item_pin_points(item));
        }
    }
    let mut ends: HashMap<(i32, i32), Vec<usize>> = HashMap::new();
    for (n, &k) in wires.iter().enumerate() {
        let w = &items[k];
        ends.entry((w.x1, w.y1)).or_default().push(n);
        ends.entry((w.x2, w.y2)).or_default().push(n);
    }
    let mut parent: Vec<usize> = (0..wires.len()).collect();
    for (&(x, y), at) in &ends {
        let [a, b] = at[..] else {
            continue;
        };
        let crossed = || {
            (wires.iter().enumerate()).any(|(n, &k)| {
                let w = &items[k];
                n != a && n != b && point_on_segment(x, y, w.x1, w.y1, w.x2, w.y2)
            })
        };
        if !stops.contains(&(x, y)) && !crossed() {
            wires::union(&mut parent, a, b);
        }
    }
    let mut out: Vec<Vec<usize>> = Vec::new();
    let mut at: HashMap<usize, usize> = HashMap::new();
    for (n, &k) in wires.iter().enumerate() {
        let root = wires::find(&mut parent, n);
        let slot = *at.entry(root).or_insert_with(|| {
            out.push(Vec::new());
            out.len() - 1
        });
        out[slot].push(k);
    }
    out
}

/// Os troços do fio a que pertence o elemento `id`; só ele, se não for um fio.
pub fn run_of(items: &[SchematicItem], id: i32) -> Vec<usize> {
    let Some(k) = items.iter().position(|i| i.id == id) else {
        return Vec::new();
    };
    (runs(items).into_iter())
        .find(|run| run.contains(&k))
        .unwrap_or_else(|| vec![k])
}

/// O que as propriedades mostram de um fio.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WireInfo {
    pub shows_number: bool,
    pub shows_section: bool,
    pub section: String,
    pub length_cm: Option<u32>,
}

pub fn info(items: &[SchematicItem], id: i32) -> WireInfo {
    let run = run_of(items, id);
    let wires = || run.iter().map(|&k| &items[k]);
    WireInfo {
        shows_number: wires().any(|w| w.show_tag == 1),
        shows_section: wires().any(|w| w.show_value == 1),
        section: wires().find_map(section).unwrap_or_default().to_string(),
        length_cm: wires().filter_map(|w| w.length_cm).reduce(|a, b| a + b),
    }
}

/// A secção de um troço, se a tem.
pub fn section(wire: &SchematicItem) -> Option<&str> {
    let text = wire.section.as_deref()?.trim();
    (!text.is_empty()).then_some(text)
}

/// O que se muda num fio inteiro.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WireChange {
    ShowNumber(bool),
    ShowSection(bool),
    /// Vazia, tira a secção.
    Section(String),
    Length(Option<u32>),
    /// Cor própria (`0xRRGGBB`); 0 volta à do condutor.
    Color(u32),
}

/// Muda os fios a que pertencem os elementos `ids`. O que não é um fio fica como está.
pub fn change(items: &mut [SchematicItem], ids: &[i32], change: &WireChange) {
    let chosen =
        |items: &[SchematicItem], run: &[usize]| run.iter().any(|&k| ids.contains(&items[k].id));
    for run in runs(items) {
        if !chosen(items, &run) {
            continue;
        }
        match change {
            WireChange::ShowNumber(on) => {
                show_in_run(items, &run, *on);
            }
            WireChange::ShowSection(on) => {
                let at = longest(items, &run).filter(|_| *on);
                for &k in &run {
                    items[k].show_value = i32::from(Some(k) == at);
                }
            }
            WireChange::Section(text) => {
                let text = Some(text.clone()).filter(|t| !t.trim().is_empty());
                for &k in &run {
                    items[k].section.clone_from(&text);
                }
            }
            WireChange::Length(cm) => {
                let sizes: Vec<i32> = run.iter().map(|&k| drawn(&items[k])).collect();
                for (&k, part) in run.iter().zip(shares(*cm, &sizes)) {
                    items[k].length_cm = part;
                }
            }
            WireChange::Color(rgb) => {
                for &k in &run {
                    items[k].color = *rgb as i32;
                }
            }
        }
    }
}

/// Reparte um comprimento pelos troços, na proporção do desenho. A soma dá sempre o total.
fn shares(total: Option<u32>, sizes: &[i32]) -> Vec<Option<u32>> {
    let Some(total) = total else {
        return vec![None; sizes.len()];
    };
    let whole: i64 = sizes.iter().map(|&s| i64::from(s)).sum::<i64>().max(1);
    let mut out: Vec<u32> = (sizes.iter())
        .map(|&s| (i64::from(total) * i64::from(s) / whole) as u32)
        .collect();
    let rest = total - out.iter().sum::<u32>();
    if let Some(k) = (0..sizes.len()).max_by_key(|&k| (sizes[k], std::cmp::Reverse(k))) {
        out[k] += rest;
    }
    out.into_iter().map(Some).collect()
}

/// Um troço partiu-se em dois: o comprimento reparte-se por eles.
pub(crate) fn share_length(head: &mut SchematicItem, tail: &mut SchematicItem) {
    let parts = shares(head.length_cm, &[drawn(head), drawn(tail)]);
    (head.length_cm, tail.length_cm) = (parts[0], parts[1]);
}

/// Lê um comprimento em metros, com vírgula ou ponto, e devolve-o em centímetros: 0 se está
/// vazio, `None` se não é um número.
pub fn parse_length(text: &str) -> Option<u32> {
    let text = text.trim().trim_end_matches(['m', 'M']).trim_end();
    if text.is_empty() {
        return Some(0);
    }
    let meters = text.replace(',', ".").parse::<f64>().ok()?;
    (0.0..=100_000.0)
        .contains(&meters)
        .then_some((meters * 100.0).round() as u32)
}

/// `350` → `3,5`.
pub fn length_text(lang: AppLanguage, cm: u32) -> String {
    let text = format!("{}.{:02}", cm / 100, cm % 100);
    let text = text.trim_end_matches('0').trim_end_matches('.');
    decimal(lang, text)
}

/// Uma das [`SECTIONS`] com a vírgula ou o ponto da língua.
pub fn decimal(lang: AppLanguage, text: &str) -> String {
    match lang {
        AppLanguage::En => text.replace(',', "."),
        _ => text.replace('.', ","),
    }
}
