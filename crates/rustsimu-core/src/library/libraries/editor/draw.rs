//! Desenhar: marcar os pontos de cada forma e acabá-la.

use std::collections::BTreeSet;

use super::figure::{self, Arc, Figure};
use super::{Doing, Done, How, Pick, Style, SymbolEditor, Tool};
use crate::library::libraries::drawing::{self, Point};
use crate::library::libraries::Terminal;
use crate::symbols::svg_symbol::{SvgPen, SvgShape};

impl SymbolEditor {
    /// Está uma linha ou uma figura a meio.
    pub fn is_drawing(&self) -> bool {
        matches!(&self.doing, Doing::Drawing { points, .. } if !points.is_empty())
    }

    /// Quantos pontos já tem a linha a meio.
    pub fn points_marked(&self) -> usize {
        match &self.doing {
            Doing::Drawing { points, .. } => points.len(),
            _ => 0,
        }
    }

    /// O ponto da forma a meio que `at` marca, endireitado se é o caso.
    pub(super) fn aimed(&self, at: Point, how: How) -> Point {
        let to = self.snapped(at, how.reach, &BTreeSet::new());
        let Doing::Drawing { points, .. } = &self.doing else {
            return to;
        };
        let Some(from) = points.last().filter(|_| how.straight) else {
            return to;
        };
        match self.tool {
            Tool::Line | Tool::Polyline | Tool::Arc => figure::straight(*from, to),
            Tool::Rect => {
                let (dx, dy) = (to.0 - from.0, to.1 - from.1);
                let side = dx.abs().max(dy.abs());
                (from.0 + side.copysign(dx), from.1 + side.copysign(dy))
            }
            _ => to,
        }
    }

    /// Marca mais um ponto da forma: o segundo acaba-a, salvo na linha de vários cantos.
    pub(super) fn mark(&mut self, to: Point) -> Done {
        let Doing::Drawing { points, .. } = &mut self.doing else {
            self.clear();
            self.doing = Doing::Drawing {
                points: vec![to],
                to,
            };
            return Done::Shown;
        };
        if self.tool == Tool::Polyline {
            if points.last() == Some(&to) {
                return self.finish();
            }
            if points.first() == Some(&to) {
                return match points.len() > 2 {
                    true => self.end_line(true),
                    false => self.finish(),
                };
            }
            points.push(to);
            self.doing = Doing::Drawing {
                points: std::mem::take(points),
                to,
            };
            return Done::Shown;
        }
        let from = points[0];
        // Outra vez no mesmo sítio: larga-se.
        self.doing = Doing::Nothing;
        let Some(figure) = self.made(&[from], to) else {
            return Done::Shown;
        };
        self.add(figure);
        if self.tool == Tool::Arc {
            // As pegas ficam à vista, para mudar a altura do arco.
            self.tool = Tool::Select;
        }
        Done::Changed
    }

    /// Acaba a linha de vários cantos (Enter, dois toques no mesmo sítio).
    pub fn finish(&mut self) -> Done {
        self.end_line(false)
    }

    /// Fecha numa figura a linha de vários cantos que se está a desenhar.
    pub fn close_line(&mut self) -> Done {
        self.end_line(true)
    }

    fn end_line(&mut self, closed: bool) -> Done {
        let Doing::Drawing { points, .. } = std::mem::take(&mut self.doing) else {
            return Done::Nothing;
        };
        let shape = match points[..] {
            _ if self.tool != Tool::Polyline => return Done::Shown,
            [] | [_] => return Done::Shown,
            [(x1, y1), (x2, y2)] => SvgShape::Line {
                x1,
                y1,
                x2,
                y2,
                dashed: self.style.dashed,
            },
            _ if closed => SvgShape::Polygon {
                points,
                fill: self.style.fill,
            },
            _ => SvgShape::Polyline { points },
        };
        let figure = Figure {
            shape,
            pen: self.pen(),
        };
        self.add(figure);
        Done::Changed
    }

    pub(super) fn pen(&self) -> SvgPen {
        SvgPen {
            width: self.style.width,
            alert: self.style.alert,
            light: None,
        }
    }

    /// A forma que a ferramenta faz com os pontos `points` e o rato ou o dedo em `to`.
    pub(super) fn made(&self, points: &[Point], to: Point) -> Option<Figure> {
        let from = *points.first()?;
        if points.len() == 1 && from == to {
            return None;
        }
        let Style { dashed, fill, .. } = self.style;
        let shape = match self.tool {
            Tool::Line => SvgShape::Line {
                x1: from.0,
                y1: from.1,
                x2: to.0,
                y2: to.1,
                dashed,
            },
            Tool::Polyline => SvgShape::Polyline {
                points: points.iter().copied().chain([to]).collect(),
            },
            Tool::Rect if from.0 != to.0 && from.1 != to.1 => SvgShape::Rect {
                x: from.0.min(to.0),
                y: from.1.min(to.1),
                w: (from.0 - to.0).abs(),
                h: (from.1 - to.1).abs(),
                dashed,
                fill,
            },
            Tool::Circle => SvgShape::Circle {
                cx: from.0,
                cy: from.1,
                r: (from.0 - to.0).abs().max((from.1 - to.1).abs()),
                is_terminal: false,
                fill,
            },
            Tool::Arc => Arc {
                a: from,
                b: to,
                rise: (from.0 - to.0).hypot(from.1 - to.1) / 2.0,
            }
            .shape(),
            _ => return None,
        };
        Some(Figure {
            shape,
            pen: self.pen(),
        })
    }

    /// Junta uma forma por cima das outras e escolhe-a.
    pub(super) fn add(&mut self, figure: Figure) {
        self.edit(None, |e| e.shown_mut().push(figure));
        self.choose([Pick::Shape(self.shown().len() - 1)]);
    }

    /// Põe um texto ou um borne em `at`.
    pub(super) fn place(&mut self, at: Point) -> Done {
        self.doing = Doing::Nothing;
        if self.tool == Tool::Terminal {
            let (x, y) = (at.0 as i32, at.1 as i32);
            let known = self.now.terminals.iter().position(|t| (t.x, t.y) == (x, y));
            if let Some(i) = known {
                self.choose([Pick::Terminal(i)]);
                return Done::Shown;
            }
            if self.may_add_terminal().is_err() {
                return Done::Nothing;
            }
            let free = |n: &usize| self.now.terminals.iter().all(|t| t.name != n.to_string());
            let name = (1..).find(free).unwrap_or(1).to_string();
            self.edit(None, |e| e.now.terminals.push(Terminal { name, x, y }));
            self.choose([Pick::Terminal(self.now.terminals.len() - 1)]);
            return Done::Changed;
        }
        let mut shape = SvgShape::Text {
            x: 0.0,
            y: 0.0,
            text: "M".into(),
            size: self.style.size,
            rotation: 0.0,
            exata: true,
        };
        drawing::center_text(&mut shape, at);
        self.add(Figure {
            shape,
            pen: SvgPen {
                alert: self.style.alert,
                light: None,
                ..Default::default()
            },
        });
        // As letras que se escreverem são o mesmo passo.
        self.merging = Some("text");
        self.tool = Tool::Select;
        Done::Text
    }
}
