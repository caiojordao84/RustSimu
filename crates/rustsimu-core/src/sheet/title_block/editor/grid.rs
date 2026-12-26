//! As linhas e as colunas do modelo: pôr, tirar, alargar e arrastar.

use super::{Editor, Span, NARROWEST};
use crate::model::title_block::{Width, MAX_LINES, ROW_RANGE, UNITS};

impl Editor {
    /// Junta uma linha antes ou depois da seleção, com a altura da do lado.
    pub fn insert_row(&mut self, after: bool) {
        if self.template.rows.len() >= MAX_LINES {
            return;
        }
        let s = self.selection;
        let at = if after { s.row + s.rows } else { s.row };
        self.change(None, |e| {
            let near = if after { at - 1 } else { at };
            e.template.rows.insert(at, e.template.rows[near]);
            for cell in &mut e.template.cells {
                if cell.row >= at {
                    cell.row += 1;
                } else if cell.row + cell.rows > at {
                    cell.rows += 1;
                }
            }
            e.selection = Span {
                row: at,
                rows: 1,
                ..s
            };
            e.anchor = (at, s.col);
        });
    }

    pub fn insert_column(&mut self, after: bool) {
        if self.template.columns.len() >= MAX_LINES {
            return;
        }
        let s = self.selection;
        let at = if after { s.col + s.cols } else { s.col };
        self.change(None, |e| {
            // A nova fica com metade da do lado, para as outras não mudarem de sítio.
            let near = if after { at - 1 } else { at };
            let old = e.template.columns[near];
            let new = old.with(old.tenths() / 2);
            e.template.columns[near] = old.with(old.tenths() - new.tenths());
            e.template.columns.insert(at, new);
            for cell in &mut e.template.cells {
                if cell.col >= at {
                    cell.col += 1;
                } else if cell.col + cell.cols > at {
                    cell.cols += 1;
                }
            }
            e.selection = Span {
                col: at,
                cols: 1,
                ..s
            };
            e.anchor = (s.row, at);
        });
    }

    pub fn can_delete_rows(&self) -> bool {
        self.selection.rows < self.template.rows.len()
    }

    pub fn can_delete_columns(&self) -> bool {
        self.selection.cols < self.template.columns.len()
    }

    /// Tira as linhas da seleção; uma célula que passa por elas encolhe.
    pub fn delete_rows(&mut self) {
        if !self.can_delete_rows() {
            return;
        }
        let (from, to) = (self.selection.row, self.selection.row + self.selection.rows);
        self.change(None, |e| {
            e.template.rows.drain(from..to);
            e.template.cells.retain_mut(|c| {
                (c.row, c.rows) = without((c.row, c.rows), from, to);
                c.rows > 0
            });
            e.selection.rows = 1;
        });
    }

    pub fn delete_columns(&mut self) {
        if !self.can_delete_columns() {
            return;
        }
        let (from, to) = (self.selection.col, self.selection.col + self.selection.cols);
        self.change(None, |e| {
            e.template.columns.drain(from..to);
            e.template.cells.retain_mut(|c| {
                (c.col, c.cols) = without((c.col, c.cols), from, to);
                c.cols > 0
            });
            e.selection.cols = 1;
        });
    }

    /// Altura das linhas da seleção, em décimos de milímetro.
    pub fn set_row_height(&mut self, tenths: i32) {
        let s = self.selection;
        self.change(Some("altura"), |e| {
            for row in &mut e.template.rows[s.row..s.row + s.rows] {
                *row = tenths.clamp(*ROW_RANGE.start(), *ROW_RANGE.end());
            }
        });
    }

    /// Largura das colunas da seleção.
    pub fn set_column_width(&mut self, width: Width) {
        let s = self.selection;
        self.change(Some("largura"), |e| {
            for column in &mut e.template.columns[s.col..s.col + s.cols] {
                *column = width.with(width.tenths());
            }
        });
    }

    /// Passa as colunas da seleção para a unidade de `to`, com a largura que já têm numa legenda
    /// com `total` unidades.
    pub fn convert_columns(&mut self, to: Width, total: f32) {
        let s = self.selection;
        let chosen = s.col..s.col + s.cols;
        let edges = self.template.column_edges(total);
        let wide = |c: usize| edges[c + 1] - edges[c];
        // As outras que já ficam com o resto dizem quanto vale uma parte dele.
        let (mut parts, mut taken) = (0, 0.0);
        for (c, w) in self.template.columns.iter().enumerate() {
            if let (Width::Rest(p), false) = (w, chosen.contains(&c)) {
                parts += p;
                taken += wide(c);
            }
        }
        let all: f32 = chosen.clone().map(wide).sum();
        let new: Vec<Width> = chosen
            .map(|c| {
                let tenths = match to {
                    Width::Mm(_) => wide(c) / UNITS,
                    Width::Share(_) => wide(c) / total * 1000.0,
                    Width::Rest(_) if parts > 0 => parts as f32 * wide(c) / taken.max(0.001),
                    Width::Rest(_) => wide(c) / all.max(0.001) * 1000.0,
                };
                to.with(tenths.round() as i32)
            })
            .collect();
        self.change(None, |e| {
            e.template.columns[s.col..s.col + s.cols].copy_from_slice(&new);
        });
    }

    /// Todas as colunas da seleção com a mesma largura, sem mexer nas outras.
    pub fn even_columns(&mut self) {
        let s = self.selection;
        let total: f32 = 1000.0;
        let edges = self.template.column_edges(total);
        let each = (edges[s.col + s.cols] - edges[s.col]) / s.cols as f32;
        self.change(None, |e| {
            let kinds = &mut e.template.columns[s.col..s.col + s.cols];
            // Com a unidade da primeira, a mesma soma.
            let first = kinds[0];
            let same = |w: &Width| std::mem::discriminant(w) == std::mem::discriminant(&first);
            let new = match kinds.iter().all(same) {
                true => {
                    let sum: i32 = kinds.iter().map(|w| w.tenths()).sum();
                    first.with(sum / s.cols as i32)
                }
                false => Width::Share(0).with(each.round() as i32),
            };
            kinds.fill(new);
        });
    }

    /// Arrasta o limite entre a coluna `col` e a seguinte para `x`, numa legenda com `total`
    /// unidades de largura. Só mudam as duas.
    pub fn drag_column(&mut self, col: usize, x: f32, total: f32) {
        let edges = self.template.column_edges(total);
        let next = col + 1;
        if next >= self.template.columns.len() {
            return;
        }
        let both = edges[next + 1] - edges[col];
        if both < 2.0 * NARROWEST {
            return;
        }
        let own = (x - edges[col]).clamp(NARROWEST, both - NARROWEST);
        self.selection = Span {
            row: 0,
            col,
            rows: self.template.rows.len(),
            cols: 1,
        };
        self.change(Some("limite"), |e| {
            let (a, b) = (e.template.columns[col], e.template.columns[next]);
            if std::mem::discriminant(&a) == std::mem::discriminant(&b) {
                let sum = a.tenths() + b.tenths();
                let first = a.with((sum as f32 * own / both).round() as i32);
                e.template.columns[col] = first;
                e.template.columns[next] = b.with(sum - first.tenths());
                return;
            }
            let rests = |w: &&Width| matches!(w, Width::Rest(_));
            let flexible = e.template.columns.iter().filter(rests).count();
            for (at, w, wide) in [(col, a, own), (next, b, both - own)] {
                e.template.columns[at] = match w {
                    Width::Mm(_) => w.with((wide / UNITS).round() as i32),
                    Width::Share(_) => w.with((wide / total * 1000.0).round() as i32),
                    // A única que fica com o resto acerta-se sozinha.
                    Width::Rest(_) if flexible == 1 => w,
                    Width::Rest(_) => Width::Mm(0).with((wide / UNITS).round() as i32),
                };
            }
        });
    }

    /// Arrasta o limite de baixo da linha `row` para `y`, em unidades desde o cimo.
    pub fn drag_row(&mut self, row: usize, y: f32) {
        let edges = self.template.row_edges();
        if row >= self.template.rows.len() {
            return;
        }
        self.selection = Span {
            row,
            col: 0,
            rows: 1,
            cols: self.template.columns.len(),
        };
        self.change(Some("limite"), |e| {
            let tall = ((y - edges[row]) / UNITS).round() as i32;
            e.template.rows[row] = tall.clamp(*ROW_RANGE.start(), *ROW_RANGE.end());
        });
    }
}

/// O que sobra de `(início, quantas)` sem as linhas `from..to`.
fn without((at, n): (usize, usize), from: usize, to: usize) -> (usize, usize) {
    let end = at + n;
    let gone = end.min(to).saturating_sub(at.max(from));
    let start = match at {
        at if at >= to => at - (to - from),
        at if at > from => from,
        at => at,
    };
    (start, n - gone)
}
