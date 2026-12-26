//! Encaixar um desenho de fora na nossa grelha, pelos bornes.

use super::{area, outline, Point, Sketch};
use crate::library::libraries::{Terminal, MODULE, STEP};
use crate::model::symbol::SymbolDef;
use crate::symbols::svg_symbol::{distance, SvgPen, SvgShape};
use crate::text::failure::Failure;

/// Um desenho pronto para a biblioteca: nas nossas medidas, com a origem no primeiro borne.
pub struct Fitted {
    pub sketch: Sketch,
    pub terminals: Vec<Terminal>,
}

/// Põe um desenho de fora à medida da folha: os bornes (os marcados no ficheiro ou, sem marcas, as
/// pontas soltas dos traços) ficam na grelha, à distância dos de `base`.
pub fn fit(sketch: &Sketch, base: Option<&SymbolDef>) -> Result<Fitted, Failure> {
    let wanted: Option<Vec<Terminal>> = base.map(crate::library::libraries::terminals_of);
    let (turned, ends) = match &wanted {
        // Sem bornes na peça, o desenho não precisa deles.
        Some(w) if w.is_empty() => (false, Vec::new()),
        Some(w) => ends_for(sketch, w).ok_or_else(|| {
            crate::failure!(
                "O desenho precisa de {} bornes, como a nossa peça, e não se encontram: acabe um traço em cada borne, na margem do desenho.",
                w.len()
            )
        })?,
        None => (false, most_likely(sketch)),
    };
    let marks = sketch.marks.iter();
    let named = |end: &Point| marks.clone().find(|m| m.0 == *end).map(|m| m.1.clone());
    let names: Vec<Option<String>> = ends.iter().map(named).collect();
    let turn = |(x, y): Point| if turned { (-y, x) } else { (x, y) };
    let ends: Vec<Point> = ends.into_iter().map(turn).collect();
    let module = MODULE as f32;
    let scale = match (&wanted, pitch(&ends)) {
        (Some(w), Some(p)) => {
            let ours: Vec<Point> = w.iter().map(|t| (t.x as f32, t.y as f32)).collect();
            pitch(&ours).unwrap_or(module) / p
        }
        (None, _) if sketch.exact => 1.0,
        // Com dois bornes, ficam a dois módulos, como os dos nossos contactos.
        (None, Some(p)) if ends.len() > 2 && spread(&ends) => module / p,
        (None, Some(p)) => 2.0 * module / p,
        _ => {
            let (x0, y0, x1, y1) = sketch.area();
            2.0 * module / (x1 - x0).max(y1 - y0).max(0.001)
        }
    };
    let origin = match (ends.first(), &wanted) {
        (Some(first), Some(w)) => (
            w[0].x as f32 - first.0 * scale,
            w[0].y as f32 - first.1 * scale,
        ),
        (Some(first), None) => (-first.0 * scale, -first.1 * scale),
        (None, _) => {
            let (x0, y0, ..) = sketch.moved(turned, scale, (0.0, 0.0)).area();
            (-x0, -y0)
        }
    };
    let mut out = sketch.moved(turned, scale, origin);
    out.marks.clear();
    let step = STEP as f32;
    let mut terminals = Vec::new();
    for (i, end) in ends.iter().enumerate() {
        let end = (end.0 * scale + origin.0, end.1 * scale + origin.1);
        let near = |v: f32| (v / step).round() * step;
        let mut at = (near(end.0), near(end.1));
        // Perto do borne da nossa peça, fica no sítio dele: trocar o símbolo não mexe nos fios.
        if let Some(w) = &wanted {
            let ours = (w[i].x as f32, w[i].y as f32);
            if (ours.0 - end.0).hypot(ours.1 - end.1) <= step {
                at = ours;
            }
        }
        if (at.0 - end.0).hypot(at.1 - end.1) > 0.05 {
            lead(&mut out, end, at);
        }
        let name = match &wanted {
            Some(w) => w[i].name.clone(),
            None => (names[i].clone().filter(|n| !n.is_empty())).unwrap_or((i + 1).to_string()),
        };
        terminals.push(Terminal {
            name,
            x: at.0 as i32,
            y: at.1 as i32,
        });
    }
    Ok(Fitted {
        sketch: out,
        terminals,
    })
}

/// Leva a ponta de um traço ao borne: em ângulo reto, primeiro ao lado e depois a direito.
fn lead(sketch: &mut Sketch, end: Point, at: Point) {
    let corner = (at.0, end.1);
    for (a, b) in [(end, corner), (corner, at)] {
        if (a.0 - b.0).hypot(a.1 - b.1) > 0.05 {
            let line = SvgShape::Line {
                x1: a.0,
                y1: a.1,
                x2: b.0,
                y2: b.1,
                dashed: false,
            };
            sketch.add(line, SvgPen::default());
        }
    }
}

/// Se há bornes lado a lado.
fn spread(points: &[Point]) -> bool {
    let tall = area(points);
    let row = 0.05 * (tall.3 - tall.1).max(tall.2 - tall.0);
    (points.iter().enumerate()).any(|(i, a)| {
        (points[..i].iter()).any(|b| (a.1 - b.1).abs() <= row && (a.0 - b.0).abs() > row)
    })
}

/// Distância entre bornes: a menor entre os da mesma fila ou, com um por fila, entre filas.
fn pitch(points: &[Point]) -> Option<f32> {
    let tall = area(points);
    let row = 0.05 * (tall.3 - tall.1).max(tall.2 - tall.0);
    let mut best: [Option<f32>; 2] = [None, None];
    for (i, a) in points.iter().enumerate() {
        for b in &points[..i] {
            let (dx, dy) = ((a.0 - b.0).abs(), (a.1 - b.1).abs());
            let (slot, d) = if dy <= row { (0, dx) } else { (1, dy) };
            if d > row.max(0.01) && best[slot].is_none_or(|old| d < old) {
                best[slot] = Some(d);
            }
        }
    }
    best[0].or(best[1])
}

/// As pontas do desenho pela ordem dos bornes `wanted`, e se é preciso rodá-lo um quarto de volta:
/// um contacto desenhado deitado liga-se por cima e por baixo, como os nossos.
fn ends_for(sketch: &Sketch, wanted: &[Terminal]) -> Option<(bool, Vec<Point>)> {
    let ends = loose(sketch);
    let pick = |sides: &[Edge]| -> Vec<Point> {
        let chosen = ends
            .iter()
            .filter(|e| e.1.is_none_or(|s| sides.contains(&s)));
        chosen.map(|e| e.0).collect()
    };
    use Edge::{Bottom, Left, Right, Top};
    // Um contacto fixo também sai a direito para um lado: contam as pontas de lados opostos.
    let sets: [&[Edge]; 7] = [
        &[Top, Bottom],
        &[Left, Right],
        &[Top, Bottom, Left, Right],
        &[Top],
        &[Bottom],
        &[Left],
        &[Right],
    ];
    sets.iter().find_map(|sides| {
        let ends = pick(sides);
        let turned: Vec<Point> = ends.iter().map(|(x, y)| (-y, *x)).collect();
        let upright = || matched(&ends, wanted).map(|order| (false, order));
        let lying = || matched(&turned, wanted).map(|order| (true, order));
        // As nossas peças ligam-se por cima e por baixo: um desenho que sai pelos lados está deitado.
        let sideways = !sides.contains(&Top) && !sides.contains(&Bottom);
        let (turn, order) = match sideways && sketch.marks.is_empty() {
            true => lying().or_else(upright),
            false => upright().or_else(lying),
        }?;
        Some((turn, order.into_iter().map(|i| ends[i]).collect()))
    })
}

/// Os bornes de um desenho sem peça nossa por onde os conferir: os que saem por cima e por baixo
/// ou, se não há, pelos lados.
fn most_likely(sketch: &Sketch) -> Vec<Point> {
    let ends = loose(sketch);
    let some = |sides: [Edge; 2]| -> Option<Vec<Point>> {
        let chosen = ends
            .iter()
            .filter(|e| e.1.is_none_or(|s| sides.contains(&s)));
        let chosen: Vec<Point> = chosen.map(|e| e.0).collect();
        (chosen.len() > 1).then_some(chosen)
    };
    some([Edge::Top, Edge::Bottom])
        .or_else(|| some([Edge::Left, Edge::Right]))
        .unwrap_or_else(|| ends.iter().map(|e| e.0).collect())
}

/// O lado do desenho por onde sai um borne.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Edge {
    Top,
    Bottom,
    Left,
    Right,
}

/// Qual dos pontos é cada borne: o mesmo número de filas, com os mesmos bornes em cada uma.
fn matched(points: &[Point], wanted: &[Terminal]) -> Option<Vec<usize>> {
    if points.len() != wanted.len() {
        return None;
    }
    let rows = |points: &[Point]| {
        let tall = area(points);
        let row = 0.12 * (tall.3 - tall.1).max(tall.2 - tall.0);
        let mut order: Vec<usize> = (0..points.len()).collect();
        order.sort_by(|a, b| points[*a].1.total_cmp(&points[*b].1));
        let mut rows: Vec<Vec<usize>> = Vec::new();
        for i in order {
            match rows.last_mut() {
                Some(r) if (points[i].1 - points[r[0]].1).abs() <= row => r.push(i),
                _ => rows.push(vec![i]),
            }
        }
        for row in &mut rows {
            row.sort_by(|a, b| points[*a].0.total_cmp(&points[*b].0));
        }
        rows
    };
    let ours: Vec<Point> = wanted.iter().map(|t| (t.x as f32, t.y as f32)).collect();
    let (theirs, ours) = (rows(points), rows(&ours));
    if theirs.len() != ours.len() || theirs.iter().zip(&ours).any(|(a, b)| a.len() != b.len()) {
        return None;
    }
    let mut out = vec![0; wanted.len()];
    for (theirs, ours) in theirs.iter().flatten().zip(ours.iter().flatten()) {
        out[*ours] = *theirs;
    }
    Some(out)
}

/// Os bornes de um desenho: as marcas ou, sem elas, as pontas de traços que não tocam em mais
/// nada e saem do desenho a direito (a lâmina de um contacto também tem a ponta solta, mas de
/// viés). Por filas, de cima para baixo.
fn loose(sketch: &Sketch) -> Vec<(Point, Option<Edge>)> {
    let mut found: Vec<(Point, Option<Edge>)> = sketch.marks.iter().map(|m| (m.0, None)).collect();
    if found.is_empty() {
        let (x0, y0, x1, y1) = sketch.area();
        let size = (x1 - x0).max(y1 - y0);
        let (near, edge) = (0.01 * size, 0.03 * size);
        let lines: Vec<Vec<Point>> = sketch.shapes.iter().map(outline).collect();
        let touches = |p: Point, but: usize| {
            lines.iter().enumerate().any(|(i, line)| {
                i != but && line.windows(2).any(|s| distance(p, s[0], s[1]) < near)
            })
        };
        let mut tips: Vec<(usize, Point, Point)> = Vec::new();
        for (i, shape) in sketch.shapes.iter().enumerate() {
            if !matches!(shape, SvgShape::Line { .. } | SvgShape::Polyline { .. }) {
                continue;
            }
            let line = &lines[i];
            if let ([a, b, ..], [.., c, d]) = (&line[..], &line[..]) {
                tips.extend([(i, *a, *b), (i, *d, *c)]);
            }
        }
        for (i, p, from) in tips {
            let length = (p.0 - from.0).hypot(p.1 - from.1).max(0.001);
            let (dx, dy) = ((p.0 - from.0) / length, (p.1 - from.1) / length);
            let leaves = [
                (Edge::Top, p.1 - y0 < edge && dy < -0.98),
                (Edge::Bottom, y1 - p.1 < edge && dy > 0.98),
                (Edge::Left, p.0 - x0 < edge && dx < -0.98),
                (Edge::Right, x1 - p.0 < edge && dx > 0.98),
            ];
            let side = leaves.into_iter().find(|l| l.1).map(|l| l.0);
            let known = (found.iter()).any(|(q, _)| (p.0 - q.0).hypot(p.1 - q.1) < near);
            if side.is_some() && !known && !touches(p, i) {
                found.push((p, side));
            }
        }
    }
    let tall = area(&found.iter().map(|e| e.0).collect::<Vec<_>>());
    let row = 0.12 * (tall.3 - tall.1).max(tall.2 - tall.0).max(0.01);
    found.sort_by(|((ax, ay), _), ((bx, by), _)| {
        ((ay / row).round().total_cmp(&(by / row).round())).then(ax.total_cmp(bx))
    });
    found
}
