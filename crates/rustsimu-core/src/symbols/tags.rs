//! A próxima TAG livre de cada tipo de aparelho.

use super::role::{classify_apparatus_role, ApparatusRole};
use crate::model::SchematicItem;

/// Extrai o prefixo literal de uma tag (ex: "-KM" de "-KM1", "-S" de "-S2", "-B" de "-B1").
pub fn extract_tag_prefix(tag: &str) -> &str {
    let t = tag.trim();
    if let Some(pos) = t.rfind(|c: char| !c.is_ascii_digit()) {
        &t[..=pos]
    } else {
        t
    }
}

/// Calcula a próxima tag sequencial para um aparelho considerando elementos do mesmo tipo/papel.
pub fn next_sequential_tag_for_role(
    items: &[SchematicItem],
    role: ApparatusRole,
    prefix: &str,
) -> String {
    let base = prefix.trim();
    if base.is_empty() {
        return String::new();
    }
    let mut used_numbers = std::collections::HashSet::new();
    let base_upper = base.to_ascii_uppercase();

    for item in items {
        if classify_apparatus_role(item.tipo) == role {
            let tag = item.tag.trim();
            let tag_upper = tag.to_ascii_uppercase();
            if tag_upper.starts_with(&base_upper) {
                let remainder = &tag_upper[base_upper.len()..];
                if let Ok(num) = remainder.parse::<u32>() {
                    used_numbers.insert(num);
                } else if remainder.is_empty() {
                    used_numbers.insert(1);
                }
            }
        }
    }

    let mut next_num = 1;
    while used_numbers.contains(&next_num) {
        next_num += 1;
    }
    format!("{base}{next_num}")
}

/// Calcula a próxima tag sequencial para um prefixo genérico.
pub fn next_sequential_tag_for_prefix(items: &[SchematicItem], prefix: &str) -> String {
    let base = prefix.trim();
    if base.is_empty() {
        return String::new();
    }
    let mut used_numbers = std::collections::HashSet::new();
    let base_upper = base.to_ascii_uppercase();

    for item in items {
        let tag = item.tag.trim();
        let tag_upper = tag.to_ascii_uppercase();
        if tag_upper.starts_with(&base_upper) {
            let remainder = &tag_upper[base_upper.len()..];
            if let Ok(num) = remainder.parse::<u32>() {
                used_numbers.insert(num);
            } else if remainder.is_empty() {
                // Se existe apenas o prefixo sem número (ex: "-KM"), consideramos número 1 como ocupado
                used_numbers.insert(1);
            }
        }
    }

    let mut next_num = 1;
    while used_numbers.contains(&next_num) {
        next_num += 1;
    }
    format!("{base}{next_num}")
}
