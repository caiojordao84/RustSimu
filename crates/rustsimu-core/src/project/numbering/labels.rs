//! O número e a secção escritos junto do fio.

use super::wire::section;
use crate::base::scene::{Horizontal, Place, Vertical};
use crate::model::SchematicItem;

/// A secção com a unidade, se for um número: `2,5 mm²`.
pub fn section_text(section: &str) -> String {
    match section.trim().replace(',', ".").parse::<f64>() {
        Ok(_) => format!("{} mm²", section.trim()),
        Err(_) => section.trim().to_string(),
    }
}

/// O que se escreve junto de um fio.
#[derive(Debug, Clone, PartialEq)]
pub struct Label {
    pub text: String,
    pub place: Place,
    /// Escrito ao longo de um fio vertical, de baixo para cima.
    pub turned: bool,
}

/// Altura das letras, em unidades da folha.
pub const LABEL_TEXT: f32 = 2.6;

/// O número e a secção de um troço, se estão à vista.
fn label_text(wire: &SchematicItem) -> Option<String> {
    let number = Some(wire.tag.trim()).filter(|t| wire.show_tag == 1 && !t.is_empty());
    let section = section(wire).filter(|_| wire.show_value == 1 && wire.is_conductor());
    match (number, section.map(section_text)) {
        (Some(number), Some(section)) => Some(format!("{number} · {section}")),
        (number, section) => section.or(number.map(str::to_string)),
    }
}

/// O que se escreve junto dos fios de uma folha, com o índice de cada um em `items`: por cima
/// de um fio horizontal, à esquerda de um vertical (à direita estão os números dos bornes). Um
/// texto comprido acompanha o fio vertical, para não chegar ao do lado.
pub fn labels(items: &[SchematicItem]) -> Vec<(usize, Label)> {
    let shown = (items.iter().enumerate()).filter(|(_, w)| w.is_wire());
    shown
        .filter_map(|(k, wire)| Some((k, place_label(items, wire, label_text(wire)?))))
        .collect()
}

fn place_label(items: &[SchematicItem], wire: &SchematicItem, text: String) -> Label {
    let vertical = wire.x1 == wire.x2 && wire.y1 != wire.y2;
    let chars = text.chars().count();
    let turned = vertical && chars > 3;
    let (x, y) = if vertical {
        let room = if turned {
            chars as f32 * 1.5
        } else {
            LABEL_TEXT
        };
        let y = clear_middle(items, wire, true, room);
        (wire.x1 as f32, y)
    } else if wire.y1 == wire.y2 {
        let x = clear_middle(items, wire, false, chars as f32 * 1.5);
        (x, wire.y1 as f32)
    } else {
        let middle = |a: i32, b: i32| (a + b) as f32 / 2.0;
        (middle(wire.x1, wire.x2), middle(wire.y1, wire.y2))
    };
    let place = |x, y, h, v| Place { x, y, h, v };
    let place = match (vertical, turned) {
        (true, false) => place(x - 0.8, y, Horizontal::Right, Vertical::Center),
        (true, true) => place(x - 0.5, y, Horizontal::Center, Vertical::Bottom),
        _ => place(x, y - 0.5, Horizontal::Center, Vertical::Bottom),
    };
    Label {
        text,
        place,
        turned,
    }
}

/// O sítio mais perto do meio de um troço onde cabe um texto entre os fios que lá se ligam ou
/// que por lá passam. Sem nenhum, o meio do espaço maior.
fn clear_middle(items: &[SchematicItem], wire: &SchematicItem, vertical: bool, room: f32) -> f32 {
    // Ao longo do fio, e a posição dele.
    let axes = |x: i32, y: i32| if vertical { (y, x) } else { (x, y) };
    let ((a, line), (b, _)) = (axes(wire.x1, wire.y1), axes(wire.x2, wire.y2));
    let (lo, hi) = (a.min(b), a.max(b));
    let mut cuts = vec![lo, hi];
    for other in items.iter().filter(|o| o.is_wire() && o.id != wire.id) {
        let ((a1, l1), (a2, l2)) = (axes(other.x1, other.y1), axes(other.x2, other.y2));
        if l1.min(l2) <= line && line <= l1.max(l2) {
            cuts.extend([a1, a2].into_iter().filter(|a| lo < *a && *a < hi));
        }
    }
    let cables = items.iter().filter(|o| o.is_cable());
    let crossed = cables.filter_map(|c| crate::project::cables::crossing(c, wire));
    cuts.extend(crossed.map(|(x, y)| axes(x, y).0));
    cuts.sort_unstable();
    let middle = (lo + hi) as f32 / 2.0;
    let gaps = || (cuts.windows(2)).map(|g| ((g[0] + g[1]) as f32 / 2.0, (g[1] - g[0]) as f32));
    let off = |g: &(f32, f32)| (g.0 - middle).abs();
    let near = (gaps().filter(|g| g.1 >= room + 1.0)).min_by(|a, b| off(a).total_cmp(&off(b)));
    near.or_else(|| gaps().max_by(|a, b| a.1.total_cmp(&b.1)))
        .map_or(middle, |g| g.0)
}
