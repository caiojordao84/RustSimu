//! Arrastar: mover, esticar, puxar um ponto e escolher por uma caixa.

use std::collections::BTreeSet;

use super::figure::{self, Figure, Handle};
use super::history::Past;
use super::select::{joined, nearest};
use super::{on_grid, place, put_at, Doing, Done, How, Pick, SymbolEditor, Tool};
use crate::library::libraries::drawing::{Map, Point};
use crate::library::libraries::{Terminal, STEP};

impl SymbolEditor {
    /// Está aberta a caixa que escolhe o que apanha.
    pub fn is_boxing(&self) -> bool {
        matches!(self.doing, Doing::Boxing { .. })
    }

    /// Começa um arrasto em `at`. Se não há nada para arrastar devolve `false`: move-se a vista.
    pub fn start_drag(&mut self, at: Point, how: How) -> bool {
        self.merging = None;
        if !self.is_editable() {
            return false;
        }
        if self.tool != Tool::Select {
            // Uma linha de vários cantos já começada ganha outro onde o arrasto acabar.
            if !(self.tool == Tool::Polyline && self.is_drawing()) {
                self.clear();
                let to = self.snapped(at, how.reach, &BTreeSet::new());
                let points = match self.tool {
                    Tool::Text | Tool::Terminal => Vec::new(),
                    _ => vec![to],
                };
                self.doing = Doing::Drawing { points, to };
            }
            return true;
        }
        if let Some(handle) = self.held(at, how.reach) {
            self.doing = Doing::Pulling {
                handle,
                before: self.past(),
            };
            return true;
        }
        let (near, inside) = self.hits(at, how.reach);
        let mut held = (near.iter().chain(&inside)).any(|p| self.chosen.contains(p));
        if let Some(first) = near.first().filter(|_| !held && how.mouse && !how.add) {
            self.choose([*first]);
            held = true;
        }
        if held {
            let before = self.past();
            if how.copy {
                self.copy_chosen((0.0, 0.0));
            }
            let start = self.past();
            self.doing = Doing::Moving {
                from: at,
                before,
                start,
            };
        } else if how.mouse {
            self.doing = Doing::Boxing {
                from: at,
                to: at,
                add: how.add,
            };
        }
        held || how.mouse
    }

    /// O rato ou o dedo vai em `at`.
    pub fn drag(&mut self, at: Point, how: How) {
        let mut doing = std::mem::take(&mut self.doing);
        match &mut doing {
            Doing::Nothing => {}
            Doing::Drawing { points, to } => {
                // `aimed` precisa de saber onde a linha vai.
                self.doing = Doing::Drawing {
                    points: std::mem::take(points),
                    to: *to,
                };
                let aimed = self.aimed(at, how);
                if let Doing::Drawing { to, .. } = &mut self.doing {
                    *to = aimed;
                }
                return;
            }
            Doing::Boxing { to, .. } => *to = at,
            Doing::Moving { from, start, .. } => {
                let mut by = (at.0 - from.0, at.1 - from.1);
                if how.straight {
                    match by.0.abs() >= by.1.abs() {
                        true => by.1 = 0.0,
                        false => by.0 = 0.0,
                    }
                }
                self.now = start.content.clone();
                let by = self.settle_move(by, how);
                self.map_chosen(&Map::shift(by));
            }
            Doing::Pulling { handle, before } => {
                let to = self.snapped(at, how.reach, &self.chosen);
                self.pull_from(before, *handle, to, how.straight);
            }
        }
        self.doing = doing;
    }

    /// O passo de um movimento: a ponta de outra linha, se está à mão, ou a grelha. Os bornes andam
    /// de meio em meio módulo, e o resto vai com eles.
    fn settle_move(&self, by: Point, how: How) -> Point {
        if self.chosen.iter().any(|p| matches!(p, Pick::Terminal(_))) {
            return on_grid(by, STEP as f32);
        }
        let grid = on_grid(by, self.step as f32);
        let mine: Vec<Point> = self.chosen_figures().flat_map(Figure::joints).collect();
        let others = self.joints(&self.chosen);
        // Um desenho com centenas de pontas fica só pela grelha.
        if how.straight || mine.len() * others.len() > 20_000 {
            return grid;
        }
        let meets = mine.iter().flat_map(|a| {
            let others = others.iter();
            others.map(move |b| (b.0 - a.0, b.1 - a.1))
        });
        nearest(by, grid, how.reach, meets)
    }

    /// Leva as formas e os bornes escolhidos por `map`.
    pub(super) fn map_chosen(&mut self, map: &Map) {
        for pick in self.chosen.clone() {
            match pick {
                Pick::Shape(i) => {
                    if let Some(f) = self.shown_mut().get_mut(i) {
                        *f = f.mapped(map);
                    }
                }
                Pick::Terminal(i) => {
                    if let Some(t) = self.now.terminals.get_mut(i) {
                        put_at(t, map.point(place(t)));
                    }
                }
            }
        }
    }

    fn pull_from(&mut self, before: &Past, handle: Handle, to: Point, keep: bool) {
        self.now = before.content.clone();
        let step = self.step as f32;
        let shapes: Vec<usize> = (self.chosen.iter())
            .filter_map(|p| match p {
                Pick::Shape(i) => Some(*i),
                Pick::Terminal(_) => None,
            })
            .collect();
        if let [one] = shapes[..] {
            if let Some(f) = self.shown_mut().get_mut(one) {
                *f = f.pulled(handle, to, step, keep);
            }
            return;
        }
        let area = self.chosen_figures().map(Figure::area).reduce(joined);
        if let (Some(area), Handle::Side(sx, sy)) = (area, handle) {
            self.map_chosen(&figure::stretch(area, (sx, sy), to, false, true));
        }
    }

    /// Acaba o arrasto em `at`.
    pub fn end_drag(&mut self, at: Point, how: How) -> Done {
        self.drag(at, how);
        match std::mem::take(&mut self.doing) {
            Doing::Nothing => Done::Nothing,
            Doing::Drawing { points, to } => {
                if matches!(self.tool, Tool::Text | Tool::Terminal) {
                    return self.place(to);
                }
                let still = points == [to];
                self.doing = Doing::Drawing { points, to };
                // Tremeu no mesmo ponto: conta como o primeiro toque.
                if still {
                    return Done::Shown;
                }
                self.mark(to)
            }
            // Uma cópia que não saiu do sítio não se via.
            Doing::Moving { before, start, .. } if self.now == start.content => {
                (self.now, self.chosen) = (before.content, before.chosen);
                Done::Shown
            }
            Doing::Moving { before, .. } | Doing::Pulling { before, .. } => {
                match self.keep(before, None) {
                    true => Done::Changed,
                    false => Done::Shown,
                }
            }
            Doing::Boxing { from, to, add } => {
                let area = joined((from.0, from.1, from.0, from.1), (to.0, to.1, to.0, to.1));
                let shapes = self.shown().iter().enumerate();
                let shapes = shapes.filter(|(_, f)| f.touches(area));
                let mut found: BTreeSet<Pick> = shapes.map(|(i, _)| Pick::Shape(i)).collect();
                let inside = |t: &Terminal| {
                    let (x, y) = place(t);
                    x >= area.0 && x <= area.2 && y >= area.1 && y <= area.3
                };
                let terminals = self.now.terminals.iter().enumerate();
                let terminals = terminals.filter(|(_, t)| inside(t));
                found.extend(terminals.map(|(i, _)| Pick::Terminal(i)));
                if add {
                    found.extend(self.chosen.iter());
                }
                self.choose(found);
                Done::Shown
            }
        }
    }

    /// Larga o gesto a meio e repõe como estava.
    pub fn cancel(&mut self) {
        match std::mem::take(&mut self.doing) {
            Doing::Moving { before, .. } | Doing::Pulling { before, .. } => {
                (self.now, self.chosen) = (before.content, before.chosen);
            }
            _ => {}
        }
    }

    /// O rato passa em `at` sem premir. Diz se há outra coisa para mostrar.
    pub fn hover(&mut self, at: Option<Point>, how: How) -> bool {
        let before = (self.hover, self.points_to());
        let drawing = self.tool != Tool::Select && self.is_editable();
        let to = at.filter(|_| drawing).map(|p| self.aimed(p, how));
        self.hover = to;
        if let (Some(to), Doing::Drawing { to: now, .. }) = (to, &mut self.doing) {
            *now = to;
        }
        before != (self.hover, self.points_to())
    }

    pub(super) fn points_to(&self) -> Option<Point> {
        match &self.doing {
            Doing::Drawing { to, .. } => Some(*to),
            _ => None,
        }
    }

    /// Esc: larga o que está a meio, depois a ferramenta e por fim a seleção. `false` se já não
    /// havia nada para largar.
    pub fn escape(&mut self) -> bool {
        if self.is_drawing() {
            // Uma linha de vários cantos fica com os que já tem, como um fio.
            self.finish();
        } else if self.doing != Doing::Nothing {
            self.cancel();
        } else if self.tool != Tool::Select {
            self.set_tool(Tool::Select);
        } else if !self.chosen.is_empty() {
            self.clear();
        } else {
            return false;
        }
        true
    }
}
