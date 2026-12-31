//! Pares de contactores com encravamento mecânico.

use crate::base::tables::HashSet;

use crate::model::{SchematicItem, SimState};

fn split_interlock_pair(raw: &str) -> Option<(String, String)> {
    let trimmed = raw.trim();
    for sep in ['/', ',', ';', ' '] {
        if let Some((a, b)) = trimmed.split_once(sep) {
            let ta = a.trim().to_ascii_uppercase();
            let tb = b.trim().to_ascii_uppercase();
            if !ta.is_empty() && !tb.is_empty() && ta != tb {
                return Some((ta, tb));
            }
        }
    }
    None
}

/// TAGs dos contactores disjuntores (`2008`) disparados.
pub(super) fn tripped_contactors(items: &[SchematicItem], sim: &SimState) -> HashSet<String> {
    items
        .iter()
        .filter(|i| crate::sim::rules::is_contactor_breaker(i) && sim.get(i.id).manual_latched)
        .map(|i| i.tag.trim().to_uppercase())
        .filter(|tag| !tag.is_empty())
        .collect()
}

/// Os encravamentos da folha, e os contactores que já estavam fechados quando a volta começou.
pub(super) struct Interlocks {
    pairs: Vec<(String, String)>,
    closed: HashSet<String>,
}

impl Interlocks {
    pub(super) fn of(items: &[SchematicItem], sim: &SimState) -> Self {
        let closed = items
            .iter()
            .filter(|i| is_contactor(i) && sim.get(i.id).active)
            .map(|i| i.tag.trim().to_ascii_uppercase())
            .filter(|tag| !tag.is_empty())
            .collect();
        Self {
            pairs: compute_interlock_pairs(items),
            closed,
        }
    }

    /// Os contactores que o par não deixa fechar. Se os dois querem fechar, ganha o que já estava
    /// fechado e, sem nenhum fechado, o primeiro do par.
    pub(super) fn blocked(&self, wants: impl Fn(&String) -> bool) -> HashSet<String> {
        let mut blocked = HashSet::default();
        for (a, b) in &self.pairs {
            let second_first = self.closed.contains(b) && !self.closed.contains(a);
            match (wants(a), wants(b)) {
                (true, true) if second_first => blocked.insert(a.clone()),
                (true, _) => blocked.insert(b.clone()),
                (false, true) => blocked.insert(a.clone()),
                (false, false) => false,
            };
        }
        blocked
    }
}

fn is_contactor(item: &SchematicItem) -> bool {
    matches!(item.tipo, 2000 | 2001 | 2002 | 2006 | 2008)
}

fn compute_interlock_pairs(items: &[SchematicItem]) -> Vec<(String, String)> {
    let mut pairs = Vec::new();
    for item in items {
        if item.tipo != 2009 {
            continue;
        }
        if let Some(pair) = split_interlock_pair(&item.tag) {
            pairs.push(pair);
            continue;
        }
        let p0 = item.pins[0].trim().to_ascii_uppercase();
        let p1 = item.pins[1].trim().to_ascii_uppercase();
        if !p0.is_empty() && !p1.is_empty() && p0 != p1 {
            pairs.push((p0, p1));
            continue;
        }
        let mut left: Option<(i64, String)> = None;
        let mut right: Option<(i64, String)> = None;
        let mut nearest: Vec<(i64, String)> = Vec::new();
        for other in items {
            if !is_contactor(other) {
                continue;
            }
            let ot = other.tag.trim().to_ascii_uppercase();
            if ot.is_empty() {
                continue;
            }
            let dx = other.x1 - item.x1;
            let dy = (other.y1 - item.y1).abs();
            if dy <= 36 && dx.abs() <= 90 {
                let d2 = (dx as i64) * (dx as i64) + (dy as i64) * (dy as i64);
                nearest.push((d2, ot.clone()));
                if dx <= 0 && left.as_ref().is_none_or(|(bd, _)| d2 < *bd) {
                    left = Some((d2, ot.clone()));
                } else if dx > 0 && right.as_ref().is_none_or(|(bd, _)| d2 < *bd) {
                    right = Some((d2, ot));
                }
            }
        }
        if let (Some((_, la)), Some((_, rb))) = (left, right) {
            if la != rb {
                pairs.push((la, rb));
                continue;
            }
        }
        nearest.sort_by_key(|(d, _)| *d);
        if let Some((_, first)) = nearest.first() {
            if let Some((_, second)) = nearest.iter().find(|(_, t)| t != first) {
                pairs.push((first.clone(), second.clone()));
            }
        }
    }
    pairs
}
