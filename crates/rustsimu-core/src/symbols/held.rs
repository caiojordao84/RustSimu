//! O indicador de estado: com a simulação parada, uma peça que o circuito já deixa atuada desenha-se
//! atuada, com uma seta curta sobre o rolete a dizer porquê.

use crate::model::symbol::SymbolDef;
use crate::model::{ItemSimState, SchematicItem};
use crate::symbols::pneu::valvula::LadoId;
use crate::symbols::pneu::{symbols as pneu, valvulas_fixas};
use crate::symbols::svg_symbol::{ParsedSvgSymbol, SvgFill, SvgPen, SvgShape};
use crate::symbols::symbol_of;

/// O fim da chave de um desenho com a seta: do lado esquerdo ou do direito da peça.
pub(super) const LEFT: &str = "#atuada-e";
pub(super) const RIGHT: &str = "#atuada-d";

/// O lado da válvula que a haste ou o íman de um cilindro atua.
fn valve_side(slug: &str) -> Option<LadoId> {
    let bodies = valvulas_fixas::corpos(slug);
    let [body] = bodies.as_slice() else {
        return None;
    };
    let touched = |side: &LadoId| body.cfg.lado(*side).mecanico.is_some();
    [LadoId::Esquerdo, LadoId::Direito]
        .into_iter()
        .find(touched)
}

/// Um contacto que um cilindro atua: fim de curso, detetor ou contacto com a TAG dele.
fn is_contact(tipo: i32) -> bool {
    matches!(tipo, 7000..=7015 | 7500..=7600 | 8012..=8015)
}

/// Se a peça tem um desenho atuado para mostrar.
pub fn can_show(item: &SchematicItem) -> bool {
    match item.symbol_id_or_slug() {
        Some(slug) if symbol_of(item).is_none() => valve_side(slug).is_some(),
        _ => is_contact(item.tipo),
    }
}

/// O desenho de uma válvula atuada, com a seta.
pub fn valve_drawing(item: &SchematicItem, slug: &str) -> Option<String> {
    let side = valve_side(slug)?;
    let (pos, arrow) = match side {
        LadoId::Esquerdo => (1000, LEFT),
        LadoId::Direito => (0, RIGHT),
    };
    let drawn = valvulas_fixas::desenho_da_peca(item, slug);
    let key = pneu::chave_animada(&drawn, pos).or_else(|| match side {
        LadoId::Esquerdo => Some(pneu::chave_ativa(slug, 0)),
        LadoId::Direito => Some(slug.to_string()),
    })?;
    Some(format!("{key}{arrow}"))
}

/// O desenho de um contacto atuado, com a seta.
pub fn contact_drawing(item: &SchematicItem, sym: &SymbolDef) -> Option<String> {
    let state = ItemSimState {
        active: true,
        sensor_triggered: true,
        ..Default::default()
    };
    let key = sym.svg_for_item(item, true, &state, true)?;
    Some(format!("{key}{LEFT}"))
}

/// Junta a seta a um desenho atuado.
pub(super) fn with_arrow(mut drawing: ParsedSvgSymbol, right: bool) -> Option<ParsedSvgSymbol> {
    let (x, y) = tip(&drawing, right)?;
    drawing.pens.resize(drawing.shapes.len(), SvgPen::default());
    let line = |from: (f32, f32), to: (f32, f32)| SvgShape::Line {
        x1: from.0,
        y1: from.1,
        x2: to.0,
        y2: to.1,
        dashed: false,
    };
    drawing.shapes.extend([
        SvgShape::Polygon {
            points: vec![(x, y), (x - 5.0, y - 9.0), (x + 5.0, y - 9.0)],
            fill: SvgFill::Solid,
        },
        line((x, y - 18.0), (x, y - 9.0)),
        line((x - 5.0, y - 18.0), (x + 5.0, y - 18.0)),
    ]);
    drawing.pens.resize(drawing.shapes.len(), SvgPen::default());
    let (left, top, width, height) = drawing.view_box;
    let above = (top - (y - 20.0)).max(0.0);
    let beside = (left - (x - 7.0)).max(0.0);
    let after = (x + 7.0 - left - width).max(0.0);
    drawing.view_box = (
        left - beside,
        top - above,
        width + beside + after,
        height + above,
    );
    Some(drawing)
}

/// Quanto a seta fica acima do que aponta, em px do desenho.
const GAP: f32 = 7.0;

/// Um braço ou um rolete são mais estreitos do que isto; a caixa de um detetor é mais larga.
const WIDE: f32 = 30.0;

/// Onde fica a seta num contacto sem nada do lado do comando: ao lado da lâmina.
const BESIDE_BLADE: (f32, f32) = (-15.0, 52.0);

/// Onde a seta toca: por cima do que está mais na ponta desse lado, que é o rolete.
fn tip(drawing: &ParsedSvgSymbol, right: bool) -> Option<(f32, f32)> {
    let side = |b: &[f32; 4]| if right { -b[2] } else { b[0] };
    let boxes = || drawing.shapes.iter().filter_map(bounds);
    let edge = boxes().map(|b| side(&b)).min_by(f32::total_cmp)?;
    if !right && edge > BESIDE_BLADE.0 {
        return Some(BESIDE_BLADE);
    }
    let last = boxes().filter(|b| side(b) <= edge + 1.0);
    let top = |a: &[f32; 4], b: &[f32; 4]| a[1].total_cmp(&b[1]);
    let mut at = last.min_by(top)?;
    // Num fim de curso a ponta é o braço, e a haste carrega no rolete, que é a roda de cima. Um
    // detetor é uma caixa: a seta fica por cima dela.
    if at[2] - at[0] < WIDE {
        let wheel = |s: &&SvgShape| matches!(s, SvgShape::Circle { .. });
        let wheels = drawing.shapes.iter().filter(wheel).filter_map(bounds);
        let reached = wheels.filter(|b| side(b) <= edge + WIDE);
        at = reached.min_by(top).unwrap_or(at);
    }
    let [x0, y0, x1, _] = at;
    Some(((x0 + x1) / 2.0, y0 - GAP))
}

/// `[x0, y0, x1, y1]` de uma forma; `None` nos bornes, nas letras e nos tracejados.
fn bounds(shape: &SvgShape) -> Option<[f32; 4]> {
    let around = |points: &[(f32, f32)]| {
        let start = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
        points.iter().fold(start, |b, p| {
            [b[0].min(p.0), b[1].min(p.1), b[2].max(p.0), b[3].max(p.1)]
        })
    };
    Some(match shape {
        // O vínculo até ao ponto onde a haste toca.
        SvgShape::Line { dashed: true, .. } => return None,
        SvgShape::Line { x1, y1, x2, y2, .. } => around(&[(*x1, *y1), (*x2, *y2)]),
        SvgShape::Polyline { points } | SvgShape::Polygon { points, .. } => around(points),
        SvgShape::Circle {
            is_terminal: true, ..
        }
        | SvgShape::Text { .. } => return None,
        SvgShape::Circle { cx, cy, r, .. } => [cx - r, cy - r, cx + r, cy + r],
        SvgShape::Ellipse { cx, cy, rx, ry, .. } => [cx - rx, cy - ry, cx + rx, cy + ry],
        SvgShape::Rect { x, y, w, h, .. } => [*x, *y, x + w, y + h],
    })
}
