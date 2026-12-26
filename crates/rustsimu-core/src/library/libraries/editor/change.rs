//! Mudar o que está escolhido: apagar, copiar, rodar, ordem, traço, textos e medidas.

use super::figure::Figure;
use super::select::{drop_from, joined};
use super::{far, on_grid, place, Doing, Measure, Pick, SymbolEditor, Tool, STEPS};
use crate::library::libraries::drawing::{self, Map, Point};
use crate::library::libraries::STEP;
use crate::symbols::svg_symbol::{SvgFill, SvgShape};
use crate::text::failure::Failure;

impl SymbolEditor {
    /// Apaga o que está escolhido. Os bornes de uma peça nossa ficam.
    pub fn delete(&mut self) -> Result<(), Failure> {
        self.cancel();
        let fixed = crate::library::libraries::base(self.like()).is_some();
        let chosen = std::mem::take(&mut self.chosen);
        let shapes = chosen.iter().any(|p| matches!(p, Pick::Shape(_)));
        if fixed && !shapes && !chosen.is_empty() {
            self.chosen = chosen;
            return self.may_add_terminal();
        }
        self.chosen = chosen.clone();
        self.edit(None, |e| {
            drop_from(e.shown_mut(), |i| chosen.contains(&Pick::Shape(i)));
            if !fixed {
                drop_from(&mut e.now.terminals, |i| {
                    chosen.contains(&Pick::Terminal(i))
                });
            }
        });
        self.clear();
        Ok(())
    }

    /// Copia as formas escolhidas para `by` mais ao lado, e escolhe as cópias.
    pub(super) fn copy_chosen(&mut self, by: Point) {
        let copies: Vec<Figure> = self.copy();
        self.paste_at(&copies, by);
    }

    fn paste_at(&mut self, figures: &[Figure], by: Point) {
        let map = Map::shift(by);
        let first = self.shown().len();
        let new = figures.iter().map(|f| f.mapped(&map));
        self.shown_mut().extend(new);
        self.choose((first..first + figures.len()).map(Pick::Shape));
    }

    /// As formas escolhidas, para colar neste símbolo ou noutro.
    pub fn copy(&self) -> Vec<Figure> {
        self.chosen_figures().cloned().collect()
    }

    /// Cola por cima do resto. No mesmo desenho ficam um passo ao lado, para se verem.
    pub fn paste(&mut self, figures: &[Figure]) -> bool {
        if figures.is_empty() || !self.is_editable() {
            return false;
        }
        self.set_tool(Tool::Select);
        let mut by = 0.0;
        while figures.iter().any(|f| {
            let there = f.mapped(&Map::shift((by, by)));
            self.shown().contains(&there)
        }) {
            by += STEPS[0] as f32;
        }
        self.edit(None, |e| e.paste_at(figures, (by, by)))
    }

    pub fn duplicate(&mut self) -> bool {
        let figures = self.copy();
        self.paste(&figures)
    }

    /// Move a seleção um passo da grelha, ou meio módulo com `far`.
    pub fn nudge(&mut self, dx: i32, dy: i32, far: bool) {
        let terminals = self.chosen.iter().any(|p| matches!(p, Pick::Terminal(_)));
        let step = if far || terminals { STEP } else { self.step };
        let by = ((dx * step) as f32, (dy * step) as f32);
        self.edit(Some("nudge"), |e| e.map_chosen(&Map::shift(by)));
    }

    /// O centro à volta do qual a seleção roda e se espelha, num ponto que a deixa na grelha.
    fn center(&mut self) -> Option<Point> {
        if self.pivot.is_none() {
            let shapes = self.chosen_figures().map(Figure::area);
            let terminals = self.chosen.iter().filter_map(|p| match p {
                Pick::Terminal(i) => self.now.terminals.get(*i),
                Pick::Shape(_) => None,
            });
            let places = terminals.map(place).map(|(x, y)| (x, y, x, y));
            let any = self.chosen.iter().any(|p| matches!(p, Pick::Terminal(_)));
            let step = if any { STEP } else { self.step } as f32;
            let (x0, y0, x1, y1) = shapes.chain(places).reduce(joined)?;
            let middle = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
            // Meio passo também serve, se for nos dois eixos.
            let half = step / 2.0;
            let whole = on_grid(middle, step);
            let between = on_grid((middle.0 - half, middle.1 - half), step);
            let between = (between.0 + half, between.1 + half);
            self.pivot = Some(match far(between, middle) + 0.001 < far(whole, middle) {
                true => between,
                false => whole,
            });
        }
        self.pivot
    }

    /// Roda a seleção um quarto de volta, no sentido dos ponteiros.
    pub fn rotate(&mut self) {
        // Um texto sozinho roda as letras; com outras formas, só muda de sítio.
        if let (1, Some(Pick::Shape(i))) = (self.chosen.len(), self.chosen.first().copied()) {
            if let Some(SvgShape::Text { rotation, .. }) = self.shown().get(i).map(|f| &f.shape) {
                let turn = if *rotation == 0.0 { -90.0 } else { -*rotation };
                self.edit(None, |e| {
                    drawing::turn_text(&mut e.shown_mut()[i].shape, turn);
                });
                return;
            }
        }
        if let Some(at) = self.center() {
            self.edit(None, |e| e.map_chosen(&Map::turn(at)));
        }
    }

    /// Espelha a seleção, na horizontal ou na vertical. As letras ficam sempre a direito.
    pub fn mirror(&mut self, vertical: bool) {
        let is_text = |f: &Figure| matches!(f.shape, SvgShape::Text { .. });
        if self.chosen.len() == 1 && self.chosen_figures().any(is_text) {
            return;
        }
        if let Some(at) = self.center() {
            let (sx, sy) = if vertical { (1.0, -1.0) } else { (-1.0, 1.0) };
            self.edit(None, |e| e.map_chosen(&Map::scale(at, sx, sy)));
        }
    }

    /// Põe as formas escolhidas por cima ou por baixo das outras.
    pub fn restack(&mut self, front: bool) {
        let picks = self.chosen.clone();
        self.edit(None, |e| {
            let all = std::mem::take(e.shown_mut());
            let (mut mine, mut others) = (Vec::new(), Vec::new());
            for (i, f) in all.into_iter().enumerate() {
                match picks.contains(&Pick::Shape(i)) {
                    true => mine.push(f),
                    false => others.push(f),
                }
            }
            let (first, count) = (if front { others.len() } else { 0 }, mine.len());
            *e.shown_mut() = match front {
                true => others.into_iter().chain(mine).collect(),
                false => mine.into_iter().chain(others).collect(),
            };
            let terminals = picks.iter().filter(|p| matches!(p, Pick::Terminal(_)));
            e.chosen = ((first..first + count).map(Pick::Shape))
                .chain(terminals.copied())
                .collect();
        });
    }

    /// Muda as formas escolhidas, uma a uma.
    fn change(&mut self, name: Option<&'static str>, change: impl Fn(&mut Figure)) {
        let picks = self.chosen.clone();
        self.edit(name, |e| {
            for (i, f) in e.shown_mut().iter_mut().enumerate() {
                if picks.contains(&Pick::Shape(i)) {
                    change(f);
                }
            }
        });
    }

    /// Estas escolhas mudam a seleção e ficam para o que se desenhar a seguir.
    pub fn set_width(&mut self, width: f32) {
        self.style.width = width;
        self.change(None, |f| {
            if !matches!(f.shape, SvgShape::Text { .. }) {
                f.pen.width = width;
            }
        });
    }

    pub fn set_dashed(&mut self, on: bool) {
        self.style.dashed = on;
        self.change(None, |f| f.set_dashed(on));
    }

    /// Vermelho, para um aviso: fusível fundido, relé disparado.
    pub fn set_alert(&mut self, on: bool) {
        self.style.alert = on;
        self.change(None, |f| f.pen.alert = on);
    }

    pub fn set_fill(&mut self, fill: SvgFill) {
        self.style.fill = fill;
        self.change(None, |f| f.set_fill(fill));
    }

    pub fn set_closed(&mut self, on: bool) {
        self.change(None, |f| f.set_closed(on));
    }

    pub fn set_text(&mut self, new: &str) {
        let new = new.to_string();
        self.change(Some("text"), |f| {
            let middle = drawing::text_middle(&f.shape);
            if let SvgShape::Text { text, .. } = &mut f.shape {
                text.clone_from(&new);
                drawing::center_text(&mut f.shape, middle);
            }
        });
    }

    pub fn set_text_size(&mut self, new: f32) {
        let new = new.clamp(8.0, 160.0);
        self.style.size = new;
        self.change(Some("size"), |f| {
            let middle = drawing::text_middle(&f.shape);
            if let SvgShape::Text { size, .. } = &mut f.shape {
                *size = new;
                drawing::center_text(&mut f.shape, middle);
            }
        });
    }

    pub fn rename_terminal(&mut self, index: usize, name: &str) {
        self.edit(Some("terminal"), |e| {
            if let Some(t) = e.now.terminals.get_mut(index) {
                t.name = name.trim().to_string();
            }
        });
    }

    /// O que há para mostrar em números: o tamanho do que se desenha, onde está o rato ou o tamanho
    /// do que está escolhido.
    pub fn measure(&self) -> Option<Measure> {
        let size = |a: Point, b: Point| Measure::Size(((a.0 - b.0).abs(), (a.1 - b.1).abs()));
        if let Doing::Drawing { points, to } = &self.doing {
            return Some(
                points
                    .last()
                    .map_or(Measure::At(*to), |from| size(*from, *to)),
            );
        }
        if let Some(at) = self.hover {
            return Some(Measure::At(at));
        }
        if let (1, Some(Pick::Terminal(i))) = (self.chosen.len(), self.chosen.first()) {
            return self.now.terminals.get(*i).map(|t| Measure::At(place(t)));
        }
        let (x0, y0, x1, y1) = self.chosen_figures().map(Figure::area).reduce(joined)?;
        Some(size((x0, y0), (x1, y1)))
    }
}
