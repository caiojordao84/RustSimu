//! Ajuste dos símbolos SVG à grade: todo borne cai num múltiplo de 6 u ou, quando o espaçamento
//! do desenho não o permite, de 3 u.
//!
//! O ajuste é feito uma única vez, ao ler o símbolo. Um símbolo já alinhado não é tocado. Nos
//! restantes procura-se a escala mais próxima da original que ponha os bornes na grade; se não
//! existir, o desenho é esticado entre os bornes o mínimo necessário.

use crate::grid_norm::{GRID_STEP, SUB_GRID_STEP};
use crate::svg_symbol::{terminal_coords, SvgShape};

/// Desvio (em unidades de folha) abaixo do qual um borne conta como alinhado.
pub const PIN_TOLERANCE: f32 = 0.02;

/// Penalização, em `|ln(escala)|`, de ficar no meio módulo em vez do módulo inteiro.
const HALF_MODULE_PENALTY: f32 = 0.15;
const MIN_RESCALE: f32 = 0.6;
const MAX_RESCALE: f32 = 2.1;
/// Limite de ampliação quando o desenho tem de ser esticado: bornes a menos de 3 u uns dos outros
/// pedem mais espaço, e ampliar o conjunto deforma menos do que afastar só os bornes.
const MAX_RESCALE_STRETCHED: f32 = 4.0;
/// Custo de cada unidade de deformação, em `|ln(escala)|`.
const STRETCH_WEIGHT: f32 = 0.6;

/// Correspondência monótona e contínua entre a coordenada original e a ajustada num eixo.
#[derive(Debug, Clone, Default)]
struct AxisMap {
    /// `(original, ajustada)`, por ordem crescente.
    knots: Vec<(f32, f32)>,
}

impl AxisMap {
    /// Arredonda cada coordenada ao passo. Com `distinct`, coordenadas diferentes nunca se juntam.
    fn new(mut values: Vec<f32>, shift: f32, step: f32, distinct: bool) -> Self {
        values.sort_by(f32::total_cmp);
        values.dedup_by(|a, b| (*a - *b).abs() < PIN_TOLERANCE);
        let mut knots: Vec<(f32, f32)> = Vec::with_capacity(values.len());
        for v in values {
            let mut target = ((v + shift) / step).round() * step;
            if let Some(&(_, previous)) = knots.last() {
                if distinct {
                    target = target.max(previous + step);
                }
            }
            knots.push((v, target));
        }
        Self { knots }
    }

    /// Maior variação de comprimento introduzida entre dois bornes quaisquer.
    fn distortion(&self) -> f32 {
        let (lo, hi) = self
            .knots
            .iter()
            .map(|k| k.1 - k.0)
            .fold((f32::MAX, f32::MIN), |(lo, hi), d| (lo.min(d), hi.max(d)));
        (hi - lo).max(0.0)
    }

    fn apply(&self, v: f32) -> f32 {
        let (Some(&first), Some(&last)) = (self.knots.first(), self.knots.last()) else {
            return v;
        };
        if v <= first.0 {
            return first.1 + (v - first.0);
        }
        if v >= last.0 {
            return last.1 + (v - last.0);
        }
        let i = self.knots.partition_point(|k| k.0 <= v);
        let (a, b) = (self.knots[i - 1], self.knots[i]);
        a.1 + (v - a.0) * (b.1 - a.1) / (b.0 - a.0)
    }
}

/// Distância de `v` ao múltiplo de `step` mais próximo, com sinal.
fn residue(v: f32, step: f32) -> f32 {
    v - (v / step).round() * step
}

fn on_grid(points: &[(f32, f32)], step: f32) -> bool {
    points.iter().all(|p| {
        residue(p.0, step).abs() <= PIN_TOLERANCE && residue(p.1, step).abs() <= PIN_TOLERANCE
    })
}

/// Menor deslocamento que reduz ao mínimo o maior desvio num eixo: `(deslocamento, desvio)`.
fn best_shift(values: &[f32], step: f32) -> (f32, f32) {
    values
        .iter()
        .map(|&v| {
            let shift = -residue(v, step);
            let worst = values
                .iter()
                .map(|&o| residue(o + shift, step).abs())
                .fold(0.0, f32::max);
            (shift, worst)
        })
        .min_by(|a, b| {
            let key = |x: &(f32, f32)| ((x.1 / PIN_TOLERANCE).round(), x.0.abs());
            key(a)
                .partial_cmp(&key(b))
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .unwrap_or((0.0, 0.0))
}

struct Candidate {
    cost: f32,
    scale: f32,
    step: f32,
    shift: (f32, f32),
}

/// Coordenadas distintas de um eixo, por ordem crescente.
fn distinct(points: &[(f32, f32)], axis: fn(&(f32, f32)) -> f32) -> Vec<f32> {
    let mut values: Vec<f32> = points.iter().map(axis).collect();
    values.sort_by(f32::total_cmp);
    values.dedup_by(|a, b| (*a - *b).abs() < 1e-4);
    values
}

fn evaluate(axes: &[Vec<f32>; 2], base: f32, scale: f32, step: i32) -> (Candidate, f32) {
    let step = step as f32;
    let shift = |values: &Vec<f32>| {
        let scaled: Vec<f32> = values.iter().map(|v| v * scale).collect();
        best_shift(&scaled, step)
    };
    let ((dx, ex), (dy, ey)) = (shift(&axes[0]), shift(&axes[1]));
    let half = if step < GRID_STEP as f32 {
        HALF_MODULE_PENALTY
    } else {
        0.0
    };
    let candidate = Candidate {
        cost: (scale / base).ln().abs() + half,
        scale,
        step,
        shift: (dx, dy),
    };
    (candidate, ex.max(ey))
}

/// Escalas que põem pelo menos um par de bornes a um número inteiro de passos, da mais próxima da
/// original para a mais afastada.
fn candidate_scales(axes: &[Vec<f32>; 2], base: f32, step: i32, max_rescale: f32) -> Vec<f32> {
    let mut gaps: Vec<f32> = Vec::new();
    for values in axes {
        let first = values.first().copied().unwrap_or_default();
        gaps.extend(values.windows(2).map(|w| w[1] - w[0]));
        gaps.extend(values.iter().map(|v| v - first));
    }
    gaps.retain(|g| *g > 0.5);
    gaps.sort_by(f32::total_cmp);
    gaps.dedup_by(|a, b| (*a - *b).abs() < 0.01);

    let mut scales = vec![base];
    for gap in gaps {
        let unit = step as f32 / gap;
        let from = (base * MIN_RESCALE / unit).ceil().max(1.0) as i32;
        let to = (base * max_rescale / unit).floor() as i32;
        scales.extend((from..=to).map(|n| n as f32 * unit));
    }
    let change = |s: &f32| (s / base).ln().abs();
    scales.sort_by(|a, b| change(a).total_cmp(&change(b)));
    scales.dedup_by(|a, b| (*a - *b).abs() < base * 1e-4);
    scales
}

fn axes(points: &[(f32, f32)], c: &Candidate) -> (AxisMap, AxisMap) {
    let build = |distinct: bool| {
        let xs = points.iter().map(|p| p.0 * c.scale).collect();
        let ys = points.iter().map(|p| p.1 * c.scale).collect();
        (
            AxisMap::new(xs, c.shift.0, c.step, distinct),
            AxisMap::new(ys, c.shift.1, c.step, distinct),
        )
    };
    let (x, y) = build(false);
    if merges_pins(points, c.scale, &x, &y) {
        build(true)
    } else {
        (x, y)
    }
}

fn choose(points: &[(f32, f32)], base: f32) -> Candidate {
    let coords = [distinct(points, |p| p.0), distinct(points, |p| p.1)];
    // As escalas vêm por ordem de custo: a primeira que serve é a melhor do seu passo.
    let exact = [GRID_STEP, SUB_GRID_STEP]
        .into_iter()
        .filter_map(|step| {
            candidate_scales(&coords, base, step, MAX_RESCALE)
                .into_iter()
                .map(|scale| evaluate(&coords, base, scale, step))
                .find(|(_, error)| *error <= PIN_TOLERANCE)
        })
        .map(|(candidate, _)| candidate)
        .min_by(|a, b| a.cost.total_cmp(&b.cost));
    let stretched = || {
        let mut best: Option<Candidate> = None;
        for scale in candidate_scales(&coords, base, SUB_GRID_STEP, MAX_RESCALE_STRETCHED) {
            let (mut candidate, error) = evaluate(&coords, base, scale, SUB_GRID_STEP);
            // Daqui em diante só a mudança de escala já custa mais do que o melhor encontrado.
            if best.as_ref().is_some_and(|b| candidate.cost >= b.cost) {
                break;
            }
            // A deformação nunca é menor do que o desvio do borne mais afastado da grade.
            if best
                .as_ref()
                .is_some_and(|b| candidate.cost + STRETCH_WEIGHT * error >= b.cost)
            {
                continue;
            }
            let (x, y) = axes(points, &candidate);
            candidate.cost += STRETCH_WEIGHT * x.distortion().max(y.distortion());
            if best.as_ref().is_none_or(|b| candidate.cost < b.cost) {
                best = Some(candidate);
            }
        }
        best
    };
    exact.or_else(stretched).unwrap_or(Candidate {
        cost: 0.0,
        scale: base,
        step: SUB_GRID_STEP as f32,
        shift: (0.0, 0.0),
    })
}

/// Dois bornes diferentes passaram a ocupar o mesmo ponto.
fn merges_pins(points: &[(f32, f32)], scale: f32, x: &AxisMap, y: &AxisMap) -> bool {
    points.iter().enumerate().any(|(i, a)| {
        points[..i].iter().any(|b| {
            let apart = ((a.0 - b.0) * scale).abs() >= PIN_TOLERANCE
                || ((a.1 - b.1) * scale).abs() >= PIN_TOLERANCE;
            apart
                && (x.apply(a.0 * scale) - x.apply(b.0 * scale)).abs() < PIN_TOLERANCE
                && (y.apply(a.1 * scale) - y.apply(b.1 * scale)).abs() < PIN_TOLERANCE
        })
    })
}

/// Alinha os bornes à grade, deformando o desenho o mínimo possível. Devolve a nova escala, ou
/// `None` se o símbolo já estava alinhado (ou não tem bornes).
pub fn fit_to_grid(
    shapes: &mut [SvgShape],
    view_box: &mut (f32, f32, f32, f32),
    base: f32,
) -> Option<f32> {
    let points = terminal_coords(shapes);
    let scaled: Vec<(f32, f32)> = points.iter().map(|p| (p.0 * base, p.1 * base)).collect();
    if points.is_empty() || on_grid(&scaled, SUB_GRID_STEP as f32) {
        return None;
    }

    let chosen = choose(&points, base);
    let (x_map, y_map) = axes(&points, &chosen);
    let scale = chosen.scale;

    let map = |x: &mut f32, y: &mut f32| {
        *x = x_map.apply(*x * scale) / scale;
        *y = y_map.apply(*y * scale) / scale;
    };
    let map_box = |x: &mut f32, y: &mut f32, w: &mut f32, h: &mut f32| {
        let (mut x2, mut y2) = (*x + *w, *y + *h);
        map(x, y);
        map(&mut x2, &mut y2);
        *w = x2 - *x;
        *h = y2 - *y;
    };
    for shape in shapes.iter_mut() {
        match shape {
            SvgShape::Line { x1, y1, x2, y2, .. } => {
                map(x1, y1);
                map(x2, y2);
            }
            SvgShape::Polyline { points } | SvgShape::Polygon { points, .. } => {
                points.iter_mut().for_each(|p| map(&mut p.0, &mut p.1));
            }
            SvgShape::Circle { cx, cy, .. } => map(cx, cy),
            SvgShape::Ellipse { cx, cy, rx, ry, .. } => {
                let round = (*rx - *ry).abs() < 0.01;
                let (mut x, mut y, mut w, mut h) = (*cx - *rx, *cy - *ry, *rx * 2.0, *ry * 2.0);
                map_box(&mut x, &mut y, &mut w, &mut h);
                (*cx, *cy) = (x + w / 2.0, y + h / 2.0);
                // Um círculo (motor, lâmpada) continua círculo, mesmo que o resto estique.
                (*rx, *ry) = if round {
                    let r = (w * h).abs().sqrt() / 2.0;
                    (r, r)
                } else {
                    (w / 2.0, h / 2.0)
                };
            }
            SvgShape::Rect { x, y, w, h, .. } => map_box(x, y, w, h),
            SvgShape::Text { x, y, .. } => map(x, y),
        }
    }
    let (x, y, w, h) = view_box;
    map_box(x, y, w, h);
    Some(scale)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::svg_symbol::SvgFill;

    fn fit(pins: &[(f32, f32)], base: f32) -> Vec<(f32, f32)> {
        let mut shapes: Vec<SvgShape> = pins
            .iter()
            .map(|&(cx, cy)| SvgShape::Circle {
                cx,
                cy,
                r: 4.0,
                is_terminal: true,
                fill: SvgFill::Solid,
            })
            .collect();
        let scale = fit_to_grid(&mut shapes, &mut (0.0, 0.0, 10.0, 10.0), base).unwrap_or(base);
        terminal_coords(&shapes)
            .into_iter()
            .map(|p| (p.0 * scale, p.1 * scale))
            .collect()
    }

    #[test]
    fn aligned_symbols_are_left_alone() {
        assert_eq!(
            fit(&[(0.0, 0.0), (24.0, 48.0)], 0.125),
            [(0.0, 0.0), (3.0, 6.0)]
        );
    }

    #[test]
    fn a_constant_offset_only_shifts() {
        let pins = fit(&[(0.0, -16.0), (0.0, 32.0)], 0.125);
        assert!((pins[1].1 - pins[0].1 - 6.0).abs() < 1e-3);
        assert!(on_grid(&pins, 6.0), "{pins:?}");
    }

    #[test]
    fn irregular_pins_land_on_the_grid_without_merging() {
        let pins = fit(&[(0.0, 0.0), (7.0, 0.0), (11.0, 5.0), (60.0, 33.6)], 0.125);
        assert!(on_grid(&pins, 3.0), "{pins:?}");
        for (i, a) in pins.iter().enumerate() {
            assert!(pins[..i]
                .iter()
                .all(|b| (a.0 - b.0).abs() > 1.0 || (a.1 - b.1).abs() > 1.0));
        }
    }
}
