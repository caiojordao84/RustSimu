//! O que está escolhido e o que há debaixo do dedo.

use std::collections::BTreeSet;

use super::figure::{self, Figure, Handle};
use super::{far, on_grid, place, Doing, Done, How, Pick, SymbolEditor, Tool};
use crate::library::libraries::drawing::Point;
use crate::library::libraries::{MOST_TERMINALS, STEP};
use crate::symbols::svg_symbol::SvgFill;
use crate::text::failure::Failure;

impl SymbolEditor {
    /// Se este símbolo pode ter mais um borne.
    pub fn may_add_terminal(&self) -> Result<(), Failure> {
        if crate::library::libraries::base(self.like()).is_some() {
            return Err(crate::failure!(
                "A peça que este símbolo imita tem {} bornes: aqui só mudam de lugar.",
                self.now.terminals.len()
            ));
        }
        if self.now.terminals.len() >= MOST_TERMINALS {
            return Err(crate::failure!(
                "Um símbolo tem no máximo {} bornes.",
                MOST_TERMINALS
            ));
        }
        Ok(())
    }

    /// O ponto mais perto onde se marca, sem contar com as formas de `skip`: a ponta de outra
    /// linha, se está à mão, ou a grelha.
    pub(super) fn snapped(&self, at: Point, reach: f32, skip: &BTreeSet<Pick>) -> Point {
        if self.tool == Tool::Terminal {
            return on_grid(at, STEP as f32);
        }
        let grid = on_grid(at, self.step as f32);
        nearest(at, grid, reach, self.joints(skip))
    }

    /// As pontas a que uma linha se liga: as do desenho à vista, as do outro, os bornes e as da
    /// linha a meio, que se acaba na última e se fecha na primeira.
    pub(super) fn joints(&self, skip: &BTreeSet<Pick>) -> Vec<Point> {
        let shown = self.shown().iter().enumerate();
        let shown = shown.filter(|(i, _)| !skip.contains(&Pick::Shape(*i)));
        let behind = self.behind().iter().filter(|_| self.ghost);
        let mut out: Vec<Point> = (shown.map(|(_, f)| f).chain(behind))
            .flat_map(Figure::joints)
            .collect();
        let terminals = self.now.terminals.iter().enumerate();
        let terminals = terminals.filter(|(i, _)| !skip.contains(&Pick::Terminal(*i)));
        out.extend(terminals.map(|(_, t)| place(t)));
        if let (Tool::Polyline, Doing::Drawing { points, .. }) = (self.tool, &self.doing) {
            out.extend(points.first().into_iter().chain(points.last()));
        }
        out
    }

    pub fn chosen(&self) -> &BTreeSet<Pick> {
        &self.chosen
    }

    pub(super) fn clear(&mut self) {
        self.choose([]);
    }

    pub(super) fn choose(&mut self, picks: impl IntoIterator<Item = Pick>) {
        self.chosen = picks.into_iter().collect();
        (self.merging, self.pivot) = (None, None);
        // Um texto que ficou sem letras não se vê: sai quando deixa de estar escolhido.
        while let Some(i) = self
            .shown()
            .iter()
            .enumerate()
            .position(|(i, f)| f.is_blank() && !self.chosen.contains(&Pick::Shape(i)))
        {
            self.shown_mut().remove(i);
            let moved = |p: &Pick| match *p {
                Pick::Shape(j) if j > i => Pick::Shape(j - 1),
                p => p,
            };
            self.chosen = self.chosen.iter().map(moved).collect();
        }
    }

    pub fn select_all(&mut self) {
        if !self.is_editable() {
            return;
        }
        self.set_tool(Tool::Select);
        let shapes = (0..self.shown().len()).map(Pick::Shape);
        let terminals = (0..self.now.terminals.len()).map(Pick::Terminal);
        self.choose(shapes.chain(terminals).collect::<Vec<_>>());
    }

    pub fn select_none(&mut self) {
        self.cancel();
        self.clear();
    }

    /// O que está em `at`, do mais provável para o menos: um borne, o traço mais perto, o de cima
    /// numa forma cheia e, por fim, dentro de uma forma vazia.
    pub(super) fn hits(&self, at: Point, reach: f32) -> (Vec<Pick>, Vec<Pick>) {
        let mut near: Vec<(f32, Pick)> = Vec::new();
        for (i, t) in self.now.terminals.iter().enumerate() {
            let d = far(place(t), at);
            if d <= reach {
                near.push((d - 2.0 * reach, Pick::Terminal(i)));
            }
        }
        let mut inside = Vec::new();
        for (i, f) in self.shown().iter().enumerate().rev() {
            let d = f.distance(at);
            if d <= reach {
                near.push((d, Pick::Shape(i)));
            } else if f.holds(at) {
                match f.fill() {
                    Some(SvgFill::None) => inside.push(Pick::Shape(i)),
                    _ => near.push((reach + 1.0, Pick::Shape(i))),
                }
            }
        }
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        (near.into_iter().map(|n| n.1).collect(), inside)
    }

    /// As pegas do que está escolhido, com a ferramenta de selecionar.
    pub fn handles(&self) -> Vec<(Handle, Point)> {
        if self.tool != Tool::Select || !self.is_editable() {
            return Vec::new();
        }
        let shapes: Vec<&Figure> = self.chosen_figures().collect();
        match shapes[..] {
            // Os bornes não esticam: uma seleção com eles só se move.
            _ if shapes.len() != self.chosen.len() => Vec::new(),
            [] => Vec::new(),
            [one] => one.handles(),
            _ => {
                let area = shapes.iter().map(|f| f.area()).reduce(joined);
                area.map(figure::sides).unwrap_or_default()
            }
        }
    }

    pub(super) fn chosen_figures(&self) -> impl Iterator<Item = &Figure> {
        let shown = self.shown();
        self.chosen.iter().filter_map(move |p| match p {
            Pick::Shape(i) => shown.get(*i),
            Pick::Terminal(_) => None,
        })
    }

    /// A pega em `at`. Numa forma pequena as pegas não a tapam toda: o meio dela fica para a mover.
    pub(super) fn held(&self, at: Point, reach: f32) -> Option<Handle> {
        let handles = self.handles();
        let near = |h: &&(Handle, Point)| far(h.1, at);
        let (handle, place) = (handles.iter()).min_by(|a, b| near(a).total_cmp(&near(b)))?;
        let others = handles.iter().filter(|h| h.0 != *handle);
        let room = others.map(|h| far(h.1, *place)).fold(f32::MAX, f32::min) / 3.0;
        (far(*place, at) <= reach.min(room)).then_some(*handle)
    }

    /// Um toque ou um clique, sem arrastar.
    pub fn tap(&mut self, at: Point, how: How) -> Done {
        self.merging = None;
        if !self.is_editable() {
            return Done::Nothing;
        }
        match self.tool {
            Tool::Select => self.tap_select(at, how),
            Tool::Text | Tool::Terminal => {
                let to = self.snapped(at, how.reach, &BTreeSet::new());
                self.place(to)
            }
            _ => {
                let to = self.aimed(at, how);
                self.mark(to)
            }
        }
    }

    fn tap_select(&mut self, at: Point, how: How) -> Done {
        let before = self.chosen.clone();
        let (near, inside) = self.hits(at, how.reach);
        let all: Vec<Pick> = near.into_iter().chain(inside).collect();
        let hit = match how.under {
            // O seguinte ao que já está escolhido, às voltas.
            true => {
                let now = all.iter().position(|p| self.chosen.contains(p));
                now.map_or(0, |i| (i + 1) % all.len())
            }
            false => 0,
        };
        match (all.get(hit).copied(), how.add) {
            (Some(pick), true) => {
                let mut chosen = before.clone();
                if !chosen.remove(&pick) {
                    chosen.insert(pick);
                }
                self.choose(chosen);
            }
            (Some(pick), false) => self.choose([pick]),
            (None, true) => {}
            (None, false) => self.clear(),
        }
        if self.chosen == before {
            Done::Nothing
        } else {
            Done::Shown
        }
    }

    /// Um dedo parado em `at`: junta o que lá está à seleção ou tira-o dela; no vazio, começa uma
    /// caixa de seleção, que segue o dedo.
    pub fn hold(&mut self, at: Point, how: How) -> bool {
        if self.tool != Tool::Select || !self.is_editable() {
            return false;
        }
        let (near, inside) = self.hits(at, how.reach);
        if near.is_empty() && inside.is_empty() {
            self.doing = Doing::Boxing {
                from: at,
                to: at,
                add: true,
            };
            return true;
        }
        self.tap_select(at, How { add: true, ..how }) != Done::Nothing
    }
}

/// Tira de uma lista os que estão nas posições `gone`.
pub(super) fn drop_from<T>(list: &mut Vec<T>, gone: impl Fn(usize) -> bool) {
    let mut next = 0;
    list.retain(|_| {
        next += 1;
        !gone(next - 1)
    });
}

/// Entre o ponto da grelha e as pontas a menos de `reach` de `at`, a que ele quer marcar: uma ponta
/// chama de mais longe, mas não tapa os pontos da grelha à volta dela.
pub(super) fn nearest(
    at: Point,
    grid: Point,
    reach: f32,
    joints: impl IntoIterator<Item = Point>,
) -> Point {
    let near = joints.into_iter().filter(|p| far(*p, at) <= reach);
    let joint = near.min_by(|a, b| far(*a, at).total_cmp(&far(*b, at)));
    joint
        .filter(|p| far(*p, at) <= 2.0 * far(grid, at) + 0.01)
        .unwrap_or(grid)
}

pub(super) fn joined(a: (f32, f32, f32, f32), b: (f32, f32, f32, f32)) -> (f32, f32, f32, f32) {
    (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3))
}
