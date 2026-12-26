//! Numerar as réguas de bornes.

use crate::model::ProjectPage;

/// Renumera 1..N os bornes da régua `strip_tag`, pela ordem das folhas, de cima para baixo
/// e da esquerda para a direita. O valor só muda se era o número. Diz se algo mudou.
pub fn renumber_strip(strip_tag: &str, pages: &mut [ProjectPage]) -> bool {
    let norm_tag = strip_tag.trim().to_uppercase();
    let mut entries = Vec::new();
    for (p_idx, page) in pages.iter().enumerate() {
        for (i_idx, item) in page.doc.items.iter().enumerate() {
            if crate::symbols::is_terminal_item(item) && item.tag.trim().to_uppercase() == norm_tag
            {
                entries.push((p_idx, item.y1, item.x1, i_idx));
            }
        }
    }
    entries.sort();
    let mut changed = false;
    for (n, &(p_idx, _, _, i_idx)) in entries.iter().enumerate() {
        let number = (n + 1).to_string();
        let item = &mut pages[p_idx].doc.items[i_idx];
        // Os dois lados de um borne têm o mesmo número: mudam juntos.
        let old = item.pins[0].clone();
        for (i, pin) in item.pins.iter_mut().enumerate() {
            if (i == 0 || (!old.is_empty() && *pin == old)) && *pin != number {
                *pin = number.clone();
                changed = true;
            }
        }
        if item.value.trim().chars().all(|c| c.is_ascii_digit()) && item.value != number {
            item.value = number;
            changed = true;
        }
    }
    changed
}

/// As TAGs das réguas de bornes do projeto, por ordem.
pub fn strip_tags(pages: &[ProjectPage]) -> Vec<String> {
    let mut tags: Vec<String> = pages
        .iter()
        .flat_map(|p| p.doc.items.iter())
        .filter(|i| crate::symbols::is_terminal_item(i) && !i.tag.trim().is_empty())
        .map(|i| i.tag.trim().to_uppercase())
        .collect();
    tags.sort();
    tags.dedup();
    tags
}

/// Renumera todas as réguas de bornes; diz se algo mudou.
pub fn renumber_all_strips(pages: &mut [ProjectPage]) -> bool {
    let mut changed = false;
    for tag in strip_tags(pages) {
        changed |= renumber_strip(&tag, pages);
    }
    changed
}
