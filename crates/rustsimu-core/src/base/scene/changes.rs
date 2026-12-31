//! O que mudou entre dois desenhos da mesma folha, em retângulos, para só esses serem refeitos.
//!
//! As duas listas percorrem-se a par. O que está igual e pela mesma ordem nas duas fica como está; o
//! resto conta como mudado, o que desaparece e o que aparece. Se as listas se perderem uma da outra,
//! conta-se a mais e nunca a menos.

use super::{Horizontal, LineCap, LineJoin, PathStep, Point, Shape, Vertical};

/// Quantas formas se procuram à frente quando as listas deixam de bater certo. Um fio que ganha tensão
/// traz mais duas; uma peça que muda de posição, poucas mais.
const AHEAD: usize = 24;

/// O que as pontas suaves de um traço podem passar da forma, em píxeis.
const SOFT: f32 = 2.0;

/// Retângulo com os lados na horizontal e na vertical, em píxeis lógicos.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Area {
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
}

impl Area {
    const NONE: Self = Self {
        x0: f32::MAX,
        y0: f32::MAX,
        x1: f32::MIN,
        y1: f32::MIN,
    };

    fn is_empty(self) -> bool {
        self.x0 >= self.x1 || self.y0 >= self.y1
    }

    fn with(self, p: Point) -> Self {
        self.joined(Self {
            x0: p.x,
            y0: p.y,
            x1: p.x,
            y1: p.y,
        })
    }

    fn grown(self, by: f32) -> Self {
        Self {
            x0: self.x0 - by,
            y0: self.y0 - by,
            x1: self.x1 + by,
            y1: self.y1 + by,
        }
    }

    fn joined(self, o: Self) -> Self {
        Self {
            x0: self.x0.min(o.x0),
            y0: self.y0.min(o.y0),
            x1: self.x1.max(o.x1),
            y1: self.y1.max(o.y1),
        }
    }

    pub fn meets(self, o: Self) -> bool {
        self.x0 < o.x1 && o.x0 < self.x1 && self.y0 < o.y1 && o.y0 < self.y1
    }

    /// Em píxeis quadrados.
    pub fn surface(self) -> f32 {
        (self.x1 - self.x0).max(0.0) * (self.y1 - self.y0).max(0.0)
    }
}

/// Onde está o papel quando uma forma se desenha: a rotação e a deslocação já somadas.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Paper {
    turn: f32,
    x: f32,
    y: f32,
}

impl Paper {
    fn point(self, p: Point) -> Point {
        let (sin, cos) = self.turn.sin_cos();
        Point::new(
            self.x + p.x * cos - p.y * sin,
            self.y + p.x * sin + p.y * cos,
        )
    }

    fn area(self, a: Area) -> Area {
        if a.is_empty() || self.turn == 0.0 {
            return Area {
                x0: a.x0 + self.x,
                y0: a.y0 + self.y,
                x1: a.x1 + self.x,
                y1: a.y1 + self.y,
            };
        }
        [(a.x0, a.y0), (a.x1, a.y0), (a.x1, a.y1), (a.x0, a.y1)]
            .into_iter()
            .fold(Area::NONE, |r, (x, y)| r.with(self.point(Point::new(x, y))))
    }
}

/// Uma forma da lista e o sítio que ocupa na folha.
#[derive(Debug, Clone, Copy)]
pub struct Placed {
    paper: Paper,
    /// `None` no que não deixa marca: guardar, repor, deslocar e rodar.
    pub area: Option<Area>,
}

/// O sítio de cada forma, pela ordem da lista.
pub fn place(shapes: &[Shape]) -> Vec<Placed> {
    let mut paper = Paper::default();
    let mut saved = Vec::new();
    shapes
        .iter()
        .map(|shape| {
            match shape {
                Shape::Save => saved.push(paper),
                Shape::Restore => paper = saved.pop().unwrap_or_default(),
                Shape::Translate(v) => {
                    let to = paper.point(Point::new(v.x, v.y));
                    (paper.x, paper.y) = (to.x, to.y);
                }
                Shape::Rotate(r) => paper.turn += r,
                _ => {}
            }
            let area = own_area(shape).map(|a| paper.area(a).grown(SOFT));
            Placed { paper, area }
        })
        .collect()
}

/// O retângulo de uma forma, sem a rotação do papel. Num texto é por alto: a largura certa pedia a
/// letra, e aqui só não pode ser a menos.
fn own_area(shape: &Shape) -> Option<Area> {
    let steps = |path: &super::Path| {
        path.steps.iter().fold(Area::NONE, |a, step| match *step {
            PathStep::MoveTo(p) | PathStep::LineTo(p) => a.with(p),
            PathStep::Arc { center, radius, .. } => {
                a.joined(Area::NONE.with(center).grown(radius.abs()))
            }
            PathStep::Close => a,
        })
    };
    match shape {
        Shape::Fill(path, _) => Some(steps(path)),
        Shape::Stroke(path, s) => {
            // Um canto em bico sai mais do que meia grossura; os motores de desenho cortam-no aos 10×.
            let corners = path.steps.len() > 2 && s.line_join == LineJoin::Miter;
            let out = match (corners, s.line_cap) {
                (true, _) => 5.0,
                (false, LineCap::Square) => 0.75,
                (false, _) => 0.5,
            };
            Some(steps(path).grown(out * s.width))
        }
        Shape::Text(t) => {
            let width = t.content.chars().count() as f32 * t.size * 1.2 + t.size;
            let left = match t.horizontal_alignment {
                Horizontal::Left => 0.0,
                Horizontal::Center => width / 2.0,
                Horizontal::Right => width,
            };
            let middle = match t.vertical_alignment {
                Vertical::Top => 0.6,
                Vertical::Center => 0.0,
                Vertical::Bottom => -0.6,
            };
            let (x, y) = (t.position.x - left, t.position.y + middle * t.size);
            Some(Area {
                x0: x - 0.3 * t.size,
                y0: y - 1.1 * t.size,
                x1: x + width,
                y1: y + 1.1 * t.size,
            })
        }
        Shape::Image(_, p, s) => Some(
            Area::NONE
                .with(*p)
                .with(Point::new(p.x + s.width, p.y + s.height)),
        ),
        Shape::Save | Shape::Restore | Shape::Translate(_) | Shape::Rotate(_) => None,
    }
}

/// Uma lista de formas com o sítio de cada uma.
#[derive(Debug, Default)]
pub struct Drawing {
    pub shapes: Vec<Shape>,
    pub placed: Vec<Placed>,
}

impl Drawing {
    pub fn new(shapes: Vec<Shape>) -> Self {
        let placed = place(&shapes);
        Self { shapes, placed }
    }

    /// As formas que deixam marca.
    fn marks(&self) -> Vec<(&Shape, Paper, Area)> {
        self.shapes
            .iter()
            .zip(&self.placed)
            .filter_map(|(s, p)| Some((s, p.paper, p.area?)))
            .collect()
    }

    /// Os retângulos, no máximo `most` e sem se sobreporem, fora dos quais este desenho e o anterior
    /// são iguais.
    pub fn changes(&self, before: &Self, most: usize) -> Vec<Area> {
        let (old, new) = (before.marks(), self.marks());
        let same = |i: usize, j: usize| match (old.get(i), new.get(j)) {
            (Some(a), Some(b)) => a.1 == b.1 && a.0 == b.0,
            (None, None) => true,
            _ => false,
        };
        let mut changed = Vec::new();
        let (mut i, mut j) = (0, 0);
        while i < old.len() || j < new.len() {
            if same(i, j) {
                (i, j) = (i + 1, j + 1);
                continue;
            }
            // O reencontro mais próximo; sem ele, uma forma trocada por outra.
            let (gone, come) = (1..=AHEAD)
                .flat_map(|d| (0..=d).map(move |a| (a, d - a)))
                .find(|(a, b)| same(i + a, j + b))
                .unwrap_or((1, 1));
            let end = |at: usize, n: usize, len: usize| at.min(len)..(at + n).min(len);
            changed.extend(old[end(i, gone, old.len())].iter().map(|m| m.2));
            changed.extend(new[end(j, come, new.len())].iter().map(|m| m.2));
            (i, j) = (i + gone, j + come);
        }
        join(changed, most.max(1))
    }
}

/// Junta os retângulos que se tocam e, enquanto forem mais de `most`, os dois que menos crescem juntos.
fn join(areas: Vec<Area>, most: usize) -> Vec<Area> {
    let mut apart: Vec<Area> = Vec::new();
    let add = |apart: &mut Vec<Area>, mut area: Area| {
        while let Some(k) = apart.iter().position(|o| o.meets(area)) {
            area = area.joined(apart.swap_remove(k));
        }
        apart.push(area);
    };
    for area in areas.into_iter().filter(|a| !a.is_empty()) {
        add(&mut apart, area);
        if apart.len() > most {
            let growth = |a: Area, b: Area| a.joined(b).surface() - a.surface() - b.surface();
            let pairs = (0..apart.len()).flat_map(|b| (0..b).map(move |a| (a, b)));
            let closest = pairs.min_by(|&(a, b), &(c, d)| {
                growth(apart[a], apart[b]).total_cmp(&growth(apart[c], apart[d]))
            });
            if let Some((a, b)) = closest {
                // `b` é o maior dos dois: tirá-lo primeiro não muda o lugar de `a`.
                let (second, first) = (apart.swap_remove(b), apart.swap_remove(a));
                add(&mut apart, first.joined(second));
            }
        }
    }
    apart
}

#[cfg(test)]
mod tests;
