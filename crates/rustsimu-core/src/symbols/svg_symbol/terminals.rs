//! Os bornes de um desenho de fora na nossa grelha, e os traços que o ligam a eles.

use super::SvgShape;

/// Bornes em coordenadas do SVG, pela ordem das formas.
pub(crate) fn terminal_coords(shapes: &[SvgShape]) -> Vec<(f32, f32)> {
    shapes
        .iter()
        .filter_map(|s| match s {
            SvgShape::Circle {
                cx,
                cy,
                is_terminal: true,
                ..
            } => Some((*cx, *cy)),
            _ => None,
        })
        .collect()
}

/// Até onde do centro de um borne pode parar a linha que lhe pertence, em unidades de folha: a
/// borda do círculo com que o ecrã o mostra, contando com a espessura do traço.
pub(super) const TERMINAL_REACH: f32 = crate::model::TERMINAL_RADIUS_UNITS * 1.32;

/// Leva ao centro de cada borne a ponta de linha que pára à beira dele, até `reach`. No ecrã o
/// círculo do borne tapa esse intervalo; numa folha impressa, sem os bornes, via-se uma falha
/// entre o fio e a peça. Um borne a que o desenho já chega fica como está.
pub(crate) fn join_terminals(shapes: &mut [SvgShape], reach: f32) {
    for at in terminal_coords(shapes) {
        if shapes.iter().any(|s| touches(s, at, reach * 0.02)) {
            continue;
        }
        let nearest = shapes
            .iter()
            .enumerate()
            .flat_map(|(i, shape)| line_ends(shape).map(move |(last, points)| (i, last, points)))
            .filter_map(|(i, last, (end, before))| {
                let along = (end.0 - before.0, end.1 - before.1);
                let left = (at.0 - end.0, at.1 - end.1);
                let (length, gap) = (along.0.hypot(along.1), left.0.hypot(left.1));
                // Aponta ao borne: a menos de 3 graus.
                let aligned = along.0 * left.0 + along.1 * left.1 > 0.9986 * length * gap;
                (gap <= reach && length > 0.0 && aligned).then_some((gap, i, last))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0));
        match nearest.map(|(_, i, last)| (&mut shapes[i], last)) {
            Some((SvgShape::Line { x1, y1, .. }, false)) => (*x1, *y1) = at,
            Some((SvgShape::Line { x2, y2, .. }, true)) => (*x2, *y2) = at,
            Some((SvgShape::Polyline { points }, last)) => {
                let end = if last { points.len() - 1 } else { 0 };
                points[end] = at;
            }
            _ => {}
        }
    }
}

/// Num símbolo de outra origem, até onde do borne se procura o corpo, em módulos do ficheiro.
pub(crate) const STUB_REACH: f32 = 0.3;

/// Para onde fica o corpo do símbolo, visto de um borne virado a `n`, `s`, `e` ou `w`.
pub(crate) fn inward(orientation: &str) -> Point {
    match orientation {
        "n" => (0.0, 1.0),
        "s" => (0.0, -1.0),
        "e" => (-1.0, 0.0),
        "w" => (1.0, 0.0),
        _ => (0.0, 0.0),
    }
}

/// Os traços que levam ao corpo de um símbolo de outra origem os bornes que ficam fora dele: nesse
/// formato o traço é do borne, não do desenho. `inwards` segue a ordem dos bornes.
pub(crate) fn terminal_stubs(shapes: &[SvgShape], inwards: &[Point], reach: f32) -> Vec<SvgShape> {
    const STEPS: u8 = 24;
    let step = reach / f32::from(STEPS);
    let stub = |(at, inward): (Point, &Point)| {
        let point = |i: u8| {
            let along = f32::from(i) * step;
            (at.0 + inward.0 * along, at.1 + inward.1 * along)
        };
        let reached = |i: &u8| shapes.iter().any(|s| touches(s, point(*i), step * 0.6));
        let hit = (0..=STEPS).find(reached).filter(|i| *i > 0)?;
        let (x2, y2) = point(hit);
        Some(SvgShape::Line {
            x1: at.0,
            y1: at.1,
            x2,
            y2,
            dashed: false,
        })
    };
    let terminals = terminal_coords(shapes).into_iter();
    terminals.zip(inwards).filter_map(stub).collect()
}

pub(super) type Point = (f32, f32);

/// As duas pontas de uma linha aberta, a primeira e a última, cada uma com o ponto anterior.
fn line_ends(shape: &SvgShape) -> impl Iterator<Item = (bool, (Point, Point))> {
    let ends = match shape {
        SvgShape::Line { x1, y1, x2, y2, .. } => {
            let (a, b) = ((*x1, *y1), (*x2, *y2));
            Some([(false, (a, b)), (true, (b, a))])
        }
        SvgShape::Polyline { points } => match points[..] {
            [a, b, .., y, z] if a != z => Some([(false, (a, b)), (true, (z, y))]),
            [a, b, c] if a != c => Some([(false, (a, b)), (true, (c, b))]),
            [a, b] => Some([(false, (a, b)), (true, (b, a))]),
            _ => None,
        },
        _ => None,
    };
    ends.into_iter().flatten()
}

/// O traço de uma forma passa por `at`, a menos de `slack`.
pub(super) fn touches(shape: &SvgShape, at: Point, slack: f32) -> bool {
    let near = |a: Point, b: Point| crate::symbols::svg_symbol::distance(at, a, b) <= slack;
    let closed = |points: &[Point]| {
        let next = points.iter().cycle().skip(1);
        points.iter().zip(next).any(|(a, b)| near(*a, *b))
    };
    match shape {
        SvgShape::Line { x1, y1, x2, y2, .. } => near((*x1, *y1), (*x2, *y2)),
        SvgShape::Polyline { points } => points.windows(2).any(|p| near(p[0], p[1])),
        SvgShape::Polygon { points, .. } => closed(points),
        SvgShape::Rect { x, y, w, h, .. } => {
            closed(&[(*x, *y), (x + w, *y), (x + w, y + h), (*x, y + h)])
        }
        SvgShape::Circle {
            cx,
            cy,
            r,
            is_terminal: false,
            ..
        } => ((at.0 - cx).hypot(at.1 - cy) - r).abs() <= slack,
        SvgShape::Ellipse { cx, cy, rx, ry, .. } => {
            let from_edge = ((at.0 - cx) / rx).hypot((at.1 - cy) / ry) - 1.0;
            (from_edge * rx.min(*ry)).abs() <= slack
        }
        SvgShape::Circle { .. } | SvgShape::Text { .. } => false,
    }
}

/// Calcula a escala normalizada isotrópica para que a distância entre bornes adjacentes
/// obedeça à regra rígida de 6.0 unidades CADe (4 mm / 48 px a 300 DPI / 1 módulo do grid).
pub fn calculate_normalized_scale(term_points: &[(f32, f32)], is_cade_svg: bool) -> f32 {
    if is_cade_svg {
        // Se já está padronizado para 48 px entre bornes (300 DPI), a escala é 1:8 (0.125 = 6.0 / 48.0).
        // Se for arquivo legado com 30 px, a escala é 1:5 (0.20 = 6.0 / 30.0).
        for i in 0..term_points.len() {
            for j in (i + 1)..term_points.len() {
                let dx = (term_points[i].0 - term_points[j].0).abs();
                let dy = (term_points[i].1 - term_points[j].1).abs();
                if dy <= 2.5 && dx >= 20.0 {
                    if (dx - 48.0).abs() < 5.0 {
                        return 0.125;
                    } else if (dx - 30.0).abs() < 5.0 {
                        return 0.20;
                    }
                }
            }
        }
        // Sem par horizontal que decida: usa a escala legada se só ela puser os bornes na sub-grade.
        let aligned = |scale: f32| {
            term_points.iter().all(|p| {
                [p.0, p.1].iter().all(|v| {
                    let steps = v * scale / crate::model::SUB_GRID_UNITS;
                    (steps - steps.round()).abs() < 0.01
                })
            })
        };
        if !aligned(0.125) && aligned(0.20) {
            return 0.20;
        }
        return 0.125; // Padrão padronizado 48 px (1 CADe unit = 8.0 px)
    }

    // Deduplica terminais sobrepostos (< 0.5 px)
    let mut unique_terms: Vec<(f32, f32)> = Vec::new();
    for &pt in term_points {
        if !unique_terms
            .iter()
            .any(|u| (u.0 - pt.0).abs() < 0.5 && (u.1 - pt.1).abs() < 0.5)
        {
            unique_terms.push(pt);
        }
    }

    if unique_terms.len() < 2 {
        return 0.30; // Padrão base QET (20 px -> 6.0 unidades) ou blocos sem bornes
    }

    // 1. Procura pares horizontais de bornes (mesmo nível Y, fases adjacentes L1/L2/L3 ou 1/3/5)
    let mut min_dx = f32::MAX;
    for i in 0..unique_terms.len() {
        for j in (i + 1)..unique_terms.len() {
            let dx = (unique_terms[i].0 - unique_terms[j].0).abs();
            let dy = (unique_terms[i].1 - unique_terms[j].1).abs();
            if dy <= 2.5 && dx >= 5.0 && dx < min_dx {
                min_dx = dx;
            }
        }
    }

    if min_dx < 1e7 {
        if min_dx >= 15.0 {
            return crate::model::GRID_MODULE_UNITS / min_dx;
        } else {
            // Passo de sub-grid (ex: 24 px -> 3.0 unidades CADe)
            return crate::model::SUB_GRID_UNITS / min_dx.max(1.0);
        }
    }

    // 2. Procura pares verticais de bornes (mesma coluna X, ex: bobinas A1-A2, contatos simples)
    let mut min_dy = f32::MAX;
    for i in 0..unique_terms.len() {
        for j in (i + 1)..unique_terms.len() {
            let dx = (unique_terms[i].0 - unique_terms[j].0).abs();
            let dy = (unique_terms[i].1 - unique_terms[j].1).abs();
            if dx <= 2.5 && dy >= 8.0 && dy < min_dy {
                min_dy = dy;
            }
        }
    }

    if min_dy < 1e7 {
        if (min_dy - 48.0).abs() <= 5.0 {
            return crate::model::GRID_MODULE_UNITS / 48.0;
        } else if (min_dy - 96.0).abs() <= 5.0 {
            return (crate::model::GRID_MODULE_UNITS * 2.0) / 96.0;
        } else if min_dy >= 35.0 {
            return (crate::model::GRID_MODULE_UNITS * 2.0) / min_dy;
        } else if min_dy >= 15.0 {
            return crate::model::GRID_MODULE_UNITS / min_dy;
        }
    }

    0.125
}

/// Distância de `p` ao segmento de `a` a `b`.
pub(crate) fn distance(p: Point, a: Point, b: Point) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let length = dx * dx + dy * dy;
    let t = if length > 0.0 {
        (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / length).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (p.0 - a.0 - t * dx).hypot(p.1 - a.1 - t * dy)
}
