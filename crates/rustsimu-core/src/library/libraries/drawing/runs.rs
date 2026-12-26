//! Curvas e linhas seguidas passadas a formas simples.

use tiny_skia::PathSegment;

use super::{area, Point};
use crate::symbols::svg_symbol::{distance, SvgFill, SvgShape};

/// Um traço seguido, com as curvas já em pontos.
pub(super) struct Run {
    pub(super) points: Vec<Point>,
    pub(super) closed: bool,
    pub(super) curved: bool,
    straight: bool,
}

impl Run {
    /// Se os pontos estão todos na mesma linha.
    pub(super) fn is_flat(&self) -> bool {
        let (a, b) = (self.points[0], self.points[self.points.len() - 1]);
        let far = |p: &Point| (p.0 - a.0).hypot(p.1 - a.1);
        let end = self
            .points
            .iter()
            .copied()
            .fold(b, |m, p| if far(&p) > far(&m) { p } else { m });
        let near = 0.002 * far(&end).max(0.01);
        self.points.iter().all(|p| distance(*p, a, end) <= near)
    }

    pub(super) fn shape(self, fill: SvgFill) -> SvgShape {
        if self.closed && self.curved && !self.straight {
            if let Some(round) = self.round(fill) {
                return round;
            }
        }
        match self.points[..] {
            _ if self.closed || fill != SvgFill::None => SvgShape::Polygon {
                points: self.points,
                fill,
            },
            [(x1, y1), (x2, y2)] => SvgShape::Line {
                x1,
                y1,
                x2,
                y2,
                dashed: false,
            },
            _ => SvgShape::Polyline {
                points: self.points,
            },
        }
    }

    /// O círculo ou a elipse que os pontos fazem, se fazem algum.
    pub(super) fn round(&self, fill: SvgFill) -> Option<SvgShape> {
        let (x0, y0, x1, y1) = area(&self.points);
        let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
        let (rx, ry) = ((x1 - x0) / 2.0, (y1 - y0) / 2.0);
        if rx < 0.01 || ry < 0.01 {
            return None;
        }
        let on = |p: &Point| (((p.0 - cx) / rx).hypot((p.1 - cy) / ry) - 1.0).abs() < 0.02;
        if !self.points.iter().all(on) {
            return None;
        }
        Some(if (rx - ry).abs() < 0.02 * rx {
            SvgShape::Circle {
                cx,
                cy,
                r: (rx + ry) / 2.0,
                is_terminal: false,
                fill,
            }
        } else {
            SvgShape::Ellipse {
                cx,
                cy,
                rx,
                ry,
                fill,
            }
        })
    }
}

pub(super) fn runs(path: &tiny_skia::Path) -> Vec<Run> {
    let mut out: Vec<Run> = Vec::new();
    let mut open: Option<Run> = None;
    let mut last = (0.0, 0.0);
    let keep = |run: Option<Run>, out: &mut Vec<Run>| {
        if let Some(mut run) = run {
            run.points
                .dedup_by(|a, b| (a.0 - b.0).hypot(a.1 - b.1) < 0.005);
            // Um círculo fecha-se sozinho, sem o dizer.
            let ends = run.points.first().zip(run.points.last());
            let meets = ends.is_some_and(|(a, b)| (a.0 - b.0).hypot(a.1 - b.1) < 0.01);
            if run.points.len() > 3 && meets {
                run.points.pop();
                run.closed = true;
            }
            if run.points.len() > 1 {
                out.push(run);
            }
        }
    };
    for segment in path.segments() {
        match segment {
            PathSegment::MoveTo(p) => {
                keep(open.take(), &mut out);
                last = (p.x, p.y);
                open = Some(new_run(last));
            }
            PathSegment::LineTo(p) => {
                last = (p.x, p.y);
                let run = open.get_or_insert_with(|| new_run(last));
                run.straight = true;
                run.points.push(last);
            }
            PathSegment::QuadTo(a, p) => {
                let (from, a, to) = (last, (a.x, a.y), (p.x, p.y));
                let run = open.get_or_insert_with(|| new_run(from));
                let control = |t: f32, i: usize| {
                    let axis = |p: Point| if i == 0 { p.0 } else { p.1 };
                    let u = 1.0 - t;
                    u * u * axis(from) + 2.0 * u * t * axis(a) + t * t * axis(to)
                };
                curve(run, &[from, a, to], control);
                last = to;
            }
            PathSegment::CubicTo(a, b, p) => {
                let (from, a, b, to) = (last, (a.x, a.y), (b.x, b.y), (p.x, p.y));
                let run = open.get_or_insert_with(|| new_run(from));
                let control = |t: f32, i: usize| {
                    let axis = |p: Point| if i == 0 { p.0 } else { p.1 };
                    let u = 1.0 - t;
                    u * u * u * axis(from)
                        + 3.0 * u * u * t * axis(a)
                        + 3.0 * u * t * t * axis(b)
                        + t * t * t * axis(to)
                };
                curve(run, &[from, a, b, to], control);
                last = to;
            }
            PathSegment::Close => {
                if let Some(mut run) = open.take() {
                    run.closed = run.points.len() > 2;
                    last = run.points[0];
                    keep(Some(run), &mut out);
                }
            }
        }
    }
    keep(open, &mut out);
    out
}

fn new_run(at: Point) -> Run {
    Run {
        points: vec![at],
        closed: false,
        curved: false,
        straight: false,
    }
}

/// Junta uma curva em pontos, tantos quantos o ângulo que ela vira precisa.
fn curve(run: &mut Run, controls: &[Point], at: impl Fn(f32, usize) -> f32) {
    let angles: Vec<f32> = (controls.windows(2))
        .filter(|p| (p[1].0 - p[0].0).hypot(p[1].1 - p[0].1) > 0.001)
        .map(|p| (p[1].1 - p[0].1).atan2(p[1].0 - p[0].0))
        .collect();
    let turn: f32 = (angles.windows(2))
        .map(|a| {
            let d = (a[1] - a[0]).abs();
            d.min(std::f32::consts::TAU - d)
        })
        .sum();
    let steps = ((turn.to_degrees() / 11.25).ceil() as usize).clamp(1, 24);
    run.curved = true;
    for i in 1..=steps {
        let t = i as f32 / steps as f32;
        run.points.push((at(t, 0), at(t, 1)));
    }
}
