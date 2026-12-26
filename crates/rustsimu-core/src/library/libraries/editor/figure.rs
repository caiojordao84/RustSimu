//! Uma forma de um desenho: onde as outras se encostam, as pegas que a mudam e os arcos, que o
//! ficheiro guarda como linhas de pontos.

use super::super::drawing::{self, Map, Point};
use super::Kind;
use crate::symbols::svg_symbol::{SvgFill, SvgPen, SvgShape};

/// Até tantos pontos, uma linha muda-se ponto a ponto; com mais, estica-se pela caixa.
const MOST_CORNERS: usize = 16;

/// Uma forma e o traço dela.
#[derive(Debug, Clone, PartialEq)]
pub struct Figure {
    pub shape: SvgShape,
    pub pen: SvgPen,
}

/// Por onde se pega numa forma para a mudar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Handle {
    /// A ponta ou o canto com este número.
    Corner(usize),
    /// O meio de um arco: quanto ele se afasta da corda.
    Middle,
    /// Um lado ou um canto da caixa à volta: -1, 0 ou 1 em cada eixo.
    Side(i8, i8),
}

/// Um arco de círculo de `a` a `b`, com a altura `rise` a meio da corda: positiva para a esquerda
/// de quem vai de `a` para `b`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Arc {
    pub a: Point,
    pub b: Point,
    pub rise: f32,
}

impl Arc {
    /// O meio da corda, a direção para onde o arco cresce e metade do comprimento da corda.
    fn frame(&self) -> (Point, Point, f32) {
        let (dx, dy) = (self.b.0 - self.a.0, self.b.1 - self.a.1);
        let chord = dx.hypot(dy).max(0.001);
        let middle = ((self.a.0 + self.b.0) / 2.0, (self.a.1 + self.b.1) / 2.0);
        (middle, (dy / chord, -dx / chord), chord / 2.0)
    }

    /// O ponto do meio do arco.
    pub fn top(&self) -> Point {
        let (m, n, _) = self.frame();
        (m.0 + n.0 * self.rise, m.1 + n.1 * self.rise)
    }

    /// A altura do arco que passa mais perto de `p`, contada em `step`.
    fn rise_to(&self, p: Point, step: f32) -> f32 {
        let (m, n, _) = self.frame();
        let rise = (p.0 - m.0) * n.0 + (p.1 - m.1) * n.1;
        (rise / step).round() * step
    }

    /// O mesmo arco com outras pontas: dá a mesma volta.
    fn between(&self, a: Point, b: Point) -> Self {
        let grown = (a.0 - b.0).hypot(a.1 - b.1) / (2.0 * self.frame().2);
        Self {
            a,
            b,
            rise: self.rise * grown,
        }
    }

    fn points(&self) -> Vec<Point> {
        let (m, n, half) = self.frame();
        let r = (half * half + self.rise * self.rise) / (2.0 * self.rise.abs());
        let down = self.rise - r.copysign(self.rise);
        let center = (m.0 + n.0 * down, m.1 + n.1 * down);
        let turn = 2.0 * half.atan2(r - self.rise.abs());
        let start = (self.a.1 - center.1).atan2(self.a.0 - center.0);
        // Em número par: o ponto do meio, por onde se pega, fica no traço.
        let steps = 2 * (turn.to_degrees() / 15.0).ceil().clamp(2.0, 24.0) as usize;
        let mut out: Vec<Point> = (0..=steps)
            .map(|i| {
                let at = start + (turn * i as f32 / steps as f32).copysign(self.rise);
                (center.0 + r * at.cos(), center.1 + r * at.sin())
            })
            .collect();
        // As pontas ficam no sítio exato, para as outras linhas se ligarem a elas.
        out[0] = self.a;
        out[steps] = self.b;
        out
    }

    /// A linha de pontos do arco ou, sem altura, a linha direita.
    pub fn shape(&self) -> SvgShape {
        if self.rise.abs() < 0.25 {
            return SvgShape::Line {
                x1: self.a.0,
                y1: self.a.1,
                x2: self.b.0,
                y2: self.b.1,
                dashed: false,
            };
        }
        SvgShape::Polyline {
            points: self.points(),
        }
    }

    /// O arco que uma linha de pontos faz, se faz algum.
    pub fn of(points: &[Point]) -> Option<Self> {
        if points.len() < 5 {
            return None;
        }
        let (a, b) = (points[0], points[points.len() - 1]);
        if (a.0 - b.0).hypot(a.1 - b.1) < 0.05 {
            return None;
        }
        let flat = Self { a, b, rise: 0.0 };
        let (m, n, half) = flat.frame();
        // Num referencial com a corda na horizontal, o centro está em `(0, k)`.
        let p = points[points.len() / 2];
        let (px, py) = (p.0 - m.0, p.1 - m.1);
        let (u, v) = (px * n.1 - py * n.0, px * n.0 + py * n.1);
        if v.abs() < 0.002 * half {
            return None;
        }
        let k = (u * u + v * v - half * half) / (2.0 * v);
        let r = half.hypot(k);
        let center = (m.0 + n.0 * k, m.1 + n.1 * k);
        let start = (a.1 - center.1).atan2(a.0 - center.0);
        let mut last = 0.0;
        for p in &points[1..] {
            let (dx, dy) = (p.0 - center.0, p.1 - center.1);
            if (dx.hypot(dy) - r).abs() > 0.01 * r + 0.03 {
                return None;
            }
            // Os pontos seguem sempre para o mesmo lado, e perto uns dos outros: um polígono
            // também tem os cantos num círculo.
            let turned = (dy.atan2(dx) - start) * v.signum();
            let turned = turned.rem_euclid(std::f32::consts::TAU);
            let step = turned - last;
            if step <= 0.0 || step.to_degrees() > 25.0 {
                return None;
            }
            last = turned;
        }
        Some(Self {
            rise: k + r.copysign(v),
            ..flat
        })
    }
}

/// Lados e cantos de uma caixa. Um desenho sem altura só se estica para os lados.
pub fn sides((x0, y0, x1, y1): (f32, f32, f32, f32)) -> Vec<(Handle, Point)> {
    let (wide, tall) = (x1 - x0 > 0.01, y1 - y0 > 0.01);
    let at = |s: i8, a: f32, b: f32| match s {
        -1 => a,
        0 => (a + b) / 2.0,
        _ => b,
    };
    let all = (-1..=1).flat_map(|sy| (-1..=1).map(move |sx| (sx, sy)));
    all.filter(|s| *s != (0, 0) && (wide || s.0 == 0) && (tall || s.1 == 0))
        .map(|(sx, sy)| (Handle::Side(sx, sy), (at(sx, x0, x1), at(sy, y0, y1))))
        .collect()
}

/// Como uma caixa estica com a pega `side` em `to`. `centered`: o meio dela não sai do sítio;
/// `even`: cresce por igual nos dois eixos.
pub fn stretch(
    (x0, y0, x1, y1): (f32, f32, f32, f32),
    side: (i8, i8),
    to: Point,
    centered: bool,
    even: bool,
) -> Map {
    // O ponto que fica parado e quanto cresce, num eixo.
    let axis = |s: i8, a: f32, b: f32, to: f32| {
        let fixed = match s {
            _ if centered => (a + b) / 2.0,
            1 => a,
            _ => b,
        };
        // À volta do meio, para lá dele é o mesmo que para cá.
        let to = if centered {
            fixed + (to - fixed).abs()
        } else {
            to
        };
        let edge = if s > 0 || centered { b } else { a };
        let size = edge - fixed;
        if s == 0 || size.abs() < 0.01 {
            return ((a + b) / 2.0, 1.0);
        }
        // Nunca chega a nada: uma forma sem tamanho não se volta a apanhar.
        let grown = (to - fixed) / size;
        (fixed, grown.abs().max(1.0 / size.abs()).copysign(grown))
    };
    let (mut fx, mut fy) = (axis(side.0, x0, x1, to.0), axis(side.1, y0, y1, to.1));
    if even && side.0 != 0 && side.1 != 0 {
        let most = fx.1.abs().max(fy.1.abs());
        fx.1 = most.copysign(fx.1);
        fy.1 = most.copysign(fy.1);
    }
    Map::scale((fx.0, fy.0), fx.1, fy.1)
}

/// De `from` para `to`, endireitado: na horizontal, na vertical ou a 45°.
pub fn straight(from: Point, to: Point) -> Point {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    if dx.abs() >= dy.abs() * 2.0 {
        (to.0, from.1)
    } else if dy.abs() >= dx.abs() * 2.0 {
        (from.0, to.1)
    } else {
        let d = dx.abs().max(dy.abs());
        (from.0 + d.copysign(dx), from.1 + d.copysign(dy))
    }
}

impl Figure {
    pub fn area(&self) -> (f32, f32, f32, f32) {
        drawing::area(&drawing::outline(&self.shape))
    }

    pub(super) fn mapped(&self, map: &Map) -> Self {
        Self {
            shape: map.shape(&self.shape),
            pen: self.pen,
        }
    }

    /// Os pontos a que outra linha se liga.
    pub fn joints(&self) -> Vec<Point> {
        let some = |points: &[Point]| match Arc::of(points) {
            Some(arc) => vec![arc.a, arc.top(), arc.b],
            None if points.len() <= MOST_CORNERS => points.to_vec(),
            None => vec![points[0], points[points.len() - 1]],
        };
        match &self.shape {
            SvgShape::Line { x1, y1, x2, y2, .. } => {
                vec![(*x1, *y1), (*x2, *y2), ((x1 + x2) / 2.0, (y1 + y2) / 2.0)]
            }
            SvgShape::Polyline { points } | SvgShape::Polygon { points, .. } => some(points),
            SvgShape::Circle { cx, cy, .. } | SvgShape::Ellipse { cx, cy, .. } => {
                let edges = sides(self.area()).into_iter();
                let edges =
                    edges.filter(|(h, _)| matches!(h, Handle::Side(0, _) | Handle::Side(_, 0)));
                edges.map(|e| e.1).chain([(*cx, *cy)]).collect()
            }
            SvgShape::Rect { .. } => sides(self.area()).into_iter().map(|e| e.1).collect(),
            SvgShape::Text { .. } => Vec::new(),
        }
    }

    /// As pegas da forma, quando é a única escolhida.
    pub fn handles(&self) -> Vec<(Handle, Point)> {
        let corners = |points: &[Point]| {
            let points = points.iter().enumerate();
            points.map(|(i, p)| (Handle::Corner(i), *p)).collect()
        };
        match &self.shape {
            SvgShape::Line { x1, y1, x2, y2, .. } => corners(&[(*x1, *y1), (*x2, *y2)]),
            SvgShape::Polyline { points } => match Arc::of(points) {
                Some(arc) => vec![
                    (Handle::Corner(0), arc.a),
                    (Handle::Middle, arc.top()),
                    (Handle::Corner(1), arc.b),
                ],
                None if points.len() <= MOST_CORNERS => corners(points),
                None => sides(self.area()),
            },
            SvgShape::Polygon { points, .. } if points.len() <= MOST_CORNERS => corners(points),
            SvgShape::Text { .. } => Vec::new(),
            _ => sides(self.area()),
        }
    }

    /// A forma com a pega `handle` em `to`. `keep` (Shift) endireita uma linha e conserva a
    /// proporção de uma caixa.
    pub fn pulled(&self, handle: Handle, to: Point, step: f32, keep: bool) -> Self {
        let mut shape = self.shape.clone();
        match (&mut shape, handle) {
            (SvgShape::Line { x1, y1, x2, y2, .. }, Handle::Corner(i)) => {
                let other = if i == 0 { (*x2, *y2) } else { (*x1, *y1) };
                let to = if keep { straight(other, to) } else { to };
                match i {
                    0 => (*x1, *y1) = to,
                    _ => (*x2, *y2) = to,
                }
            }
            (SvgShape::Polyline { points }, _) if Arc::of(points).is_some() => {
                if let Some(arc) = Arc::of(points) {
                    shape = match handle {
                        Handle::Corner(0) => arc.between(to, arc.b),
                        Handle::Corner(_) => arc.between(arc.a, to),
                        _ => Arc {
                            rise: arc.rise_to(to, step),
                            ..arc
                        },
                    }
                    .shape();
                }
            }
            (
                SvgShape::Polyline { points } | SvgShape::Polygon { points, .. },
                Handle::Corner(i),
            ) => {
                if let Some(p) = points.get_mut(i) {
                    *p = to;
                }
            }
            (_, Handle::Side(sx, sy)) => {
                let round = matches!(shape, SvgShape::Circle { .. } | SvgShape::Ellipse { .. });
                let free = matches!(shape, SvgShape::Rect { .. }) && !keep;
                let map = stretch(self.area(), (sx, sy), to, round, !free);
                shape = rounded(map.shape(&shape));
            }
            _ => {}
        }
        Self {
            shape,
            pen: self.pen,
        }
    }

    pub fn kind(&self) -> Kind {
        match &self.shape {
            SvgShape::Line { .. } => Kind::Line,
            SvgShape::Polyline { points } if Arc::of(points).is_some() => Kind::Arc,
            SvgShape::Polyline { .. } => Kind::Polyline,
            SvgShape::Polygon { .. } => Kind::Polygon,
            SvgShape::Circle { .. } => Kind::Circle,
            SvgShape::Ellipse { .. } => Kind::Ellipse,
            SvgShape::Rect { .. } => Kind::Rect,
            SvgShape::Text { .. } => Kind::Text,
        }
    }

    /// Um texto sem letras.
    pub fn is_blank(&self) -> bool {
        matches!(&self.shape, SvgShape::Text { text, .. } if text.trim().is_empty())
    }

    /// Distância ao traço, ou às letras.
    pub fn distance(&self, p: Point) -> f32 {
        if matches!(self.shape, SvgShape::Text { .. }) && self.holds(p) {
            return 0.0;
        }
        let line = drawing::outline(&self.shape);
        (line.windows(2))
            .map(|s| crate::symbols::svg_symbol::distance(p, s[0], s[1]))
            .fold(f32::MAX, f32::min)
    }

    /// Se `p` está dentro de uma forma fechada.
    pub fn holds(&self, p: Point) -> bool {
        if matches!(
            self.shape,
            SvgShape::Line { .. } | SvgShape::Polyline { .. }
        ) {
            return false;
        }
        let line = drawing::outline(&self.shape);
        let crossed = line.windows(2).filter(|s| {
            let (a, b) = (s[0], s[1]);
            (a.1 > p.1) != (b.1 > p.1) && p.0 < (b.0 - a.0) * (p.1 - a.1) / (b.1 - a.1) + a.0
        });
        crossed.count() % 2 == 1
    }

    /// Se toca no retângulo `(x0, y0, x1, y1)`.
    pub fn touches(&self, (x0, y0, x1, y1): (f32, f32, f32, f32)) -> bool {
        let inside = |p: &Point| p.0 >= x0 && p.0 <= x1 && p.1 >= y0 && p.1 <= y1;
        let line = drawing::outline(&self.shape);
        let sides = [(x0, y0), (x1, y0), (x1, y1), (x0, y1), (x0, y0)];
        line.iter().any(inside)
            || (line.windows(2)).any(|a| sides.windows(2).any(|b| cross(a[0], a[1], b[0], b[1])))
    }

    /// Interrompido ou não, nas formas que o podem ser.
    pub fn dashed(&self) -> Option<bool> {
        match self.shape {
            SvgShape::Line { dashed, .. } | SvgShape::Rect { dashed, .. } => Some(dashed),
            _ => None,
        }
    }

    pub fn set_dashed(&mut self, on: bool) {
        if let SvgShape::Line { dashed, .. } | SvgShape::Rect { dashed, .. } = &mut self.shape {
            *dashed = on;
        }
    }

    /// O preenchimento, nas formas fechadas.
    pub fn fill(&self) -> Option<SvgFill> {
        match self.shape {
            SvgShape::Polygon { fill, .. }
            | SvgShape::Circle { fill, .. }
            | SvgShape::Ellipse { fill, .. }
            | SvgShape::Rect { fill, .. } => Some(fill),
            _ => None,
        }
    }

    pub fn set_fill(&mut self, new: SvgFill) {
        if let SvgShape::Polygon { fill, .. }
        | SvgShape::Circle { fill, .. }
        | SvgShape::Ellipse { fill, .. }
        | SvgShape::Rect { fill, .. } = &mut self.shape
        {
            *fill = new;
        }
    }

    /// Se é uma linha de vários pontos, e se está fechada.
    pub fn closed(&self) -> Option<bool> {
        match &self.shape {
            SvgShape::Polyline { points } if points.len() > 2 => Some(false),
            SvgShape::Polygon { .. } => Some(true),
            _ => None,
        }
    }

    pub fn set_closed(&mut self, on: bool) {
        let points = match &mut self.shape {
            SvgShape::Polyline { points } | SvgShape::Polygon { points, .. } => {
                std::mem::take(points)
            }
            _ => return,
        };
        self.shape = match on {
            true => SvgShape::Polygon {
                points,
                fill: SvgFill::None,
            },
            false => SvgShape::Polyline { points },
        };
    }
}

/// Uma elipse com os dois raios iguais é um círculo.
fn rounded(shape: SvgShape) -> SvgShape {
    match shape {
        SvgShape::Ellipse {
            cx,
            cy,
            rx,
            ry,
            fill,
        } if (rx - ry).abs() < 0.01 => SvgShape::Circle {
            cx,
            cy,
            r: rx,
            is_terminal: false,
            fill,
        },
        shape => shape,
    }
}

/// Se os segmentos `ab` e `cd` se cruzam.
fn cross(a: Point, b: Point, c: Point, d: Point) -> bool {
    let side = |a: Point, b: Point, p: Point| (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0);
    (side(a, b, c) > 0.0) != (side(a, b, d) > 0.0) && (side(c, d, a) > 0.0) != (side(c, d, b) > 0.0)
}
