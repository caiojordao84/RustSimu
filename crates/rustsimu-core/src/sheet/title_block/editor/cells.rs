//! O que está dentro das células: textos, logótipos, juntar e separar.

use super::{Editor, Span};
use crate::model::title_block::{Cell, Logo, TEXT_RANGE};

impl Editor {
    /// Une as células da seleção; fica o que diz a primeira que tem alguma coisa.
    pub fn merge(&mut self) {
        if !self.can_merge() {
            return;
        }
        let s = self.whole(self.selection);
        self.change(None, |e| {
            e.selection = s;
            let kept = e.inside().find(|c| !c.is_blank()).cloned();
            e.template.cells.retain(|c| !s.holds(c));
            e.template.cells.push(Cell {
                row: s.row,
                col: s.col,
                rows: s.rows,
                cols: s.cols,
                ..kept.unwrap_or_default()
            });
            e.anchor = (s.row, s.col);
        });
    }

    pub fn split(&mut self) {
        let s = self.selection;
        self.change(None, |e| {
            for cell in e.template.cells.iter_mut().filter(|c| s.meets(c)) {
                (cell.rows, cell.cols) = (1, 1);
            }
        });
    }

    /// Muda todas as células da seleção.
    fn edit(&mut self, typing: Option<&'static str>, f: impl Fn(&mut Cell)) {
        let s = self.selection;
        self.change(typing, |e| {
            for row in s.row..s.row + s.rows {
                for col in s.col..s.col + s.cols {
                    if e.template.cell_at(row, col).is_none() {
                        e.template.cells.push(Cell {
                            row,
                            col,
                            ..Default::default()
                        });
                    }
                }
            }
            for cell in e.template.cells.iter_mut().filter(|c| s.meets(c)) {
                f(cell);
            }
        });
    }

    /// Muda só a primeira célula: o texto escreve-se numa de cada vez.
    fn edit_first(&mut self, typing: &'static str, f: impl Fn(&mut Cell)) {
        let s = self.selection;
        self.change(Some(typing), |e| {
            if e.template.cell_at(s.row, s.col).is_none() {
                e.template.cells.push(Cell {
                    row: s.row,
                    col: s.col,
                    ..Default::default()
                });
            }
            let first = (e.template.cells.iter_mut()).find(|c| c.covers(s.row, s.col));
            if let Some(cell) = first {
                f(cell);
            }
        });
    }

    /// O texto da célula, com os campos já guardados como `{chave}` (ver [`super::stored`]).
    pub fn set_text(&mut self, text: &str) {
        self.edit_first("texto", |c| {
            c.text = text.to_string();
            c.logo.clear();
        });
    }

    pub fn set_label(&mut self, label: &str) {
        self.edit_first("rotulo", |c| c.label = label.to_string());
    }

    pub fn set_logo(&mut self, name: &str) {
        self.edit_first("logotipo", |c| {
            c.logo = name.to_string();
            c.text.clear();
            c.label.clear();
        });
    }

    pub fn set_size(&mut self, tenths: i32) {
        let size = tenths.clamp(*TEXT_RANGE.start(), *TEXT_RANGE.end());
        self.edit(Some("letra"), |c| c.size = size);
    }

    pub fn set_align(&mut self, align: crate::model::title_block::Align) {
        self.edit(None, |c| c.align = align);
    }

    pub fn set_valign(&mut self, valign: crate::model::title_block::VAlign) {
        self.edit(None, |c| c.valign = valign);
    }

    pub fn set_bold(&mut self, bold: bool) {
        self.edit(None, |c| c.bold = bold);
    }

    pub fn set_beside(&mut self, beside: bool) {
        self.edit(None, |c| c.beside = beside);
    }

    /// Esvazia as células da seleção, que continuam unidas e com a letra que tinham.
    pub fn clear(&mut self) {
        let s = self.selection;
        self.change(None, |e| {
            for cell in e.template.cells.iter_mut().filter(|c| s.meets(c)) {
                cell.text.clear();
                cell.label.clear();
                cell.logo.clear();
            }
        });
    }

    pub fn copy(&mut self) {
        let s = self.selection;
        let cells = self
            .inside()
            .map(|c| Cell {
                row: c.row - s.row,
                col: c.col - s.col,
                ..c.clone()
            })
            .collect();
        self.clip = Some((cells, s.rows, s.cols));
    }

    pub fn cut(&mut self) {
        self.copy();
        self.clear();
    }

    pub fn can_paste(&self) -> bool {
        self.clip.is_some()
    }

    /// Cola no canto da seleção. Uma célula só vai para todas as escolhidas.
    pub fn paste(&mut self) {
        let Some((cells, rows, cols)) = self.clip.clone() else {
            return;
        };
        let s = self.selection;
        let single = match cells.as_slice() {
            [one] if rows * cols == 1 => Some(one.clone()),
            [] if rows * cols == 1 => Some(Cell::default()),
            _ => None,
        };
        if let Some(one) = single {
            self.edit(None, |c| {
                *c = Cell {
                    row: c.row,
                    col: c.col,
                    rows: c.rows,
                    cols: c.cols,
                    ..one.clone()
                };
            });
            return;
        }
        let (tall, wide) = (self.template.rows.len(), self.template.columns.len());
        let target = Span {
            row: s.row,
            col: s.col,
            rows: rows.min(tall - s.row),
            cols: cols.min(wide - s.col),
        };
        self.change(None, |e| {
            e.template.cells.retain(|c| !Span::of(c).touches(&target));
            for cell in cells {
                let placed = Cell {
                    row: cell.row + s.row,
                    col: cell.col + s.col,
                    ..cell
                };
                if target.holds(&placed) {
                    e.template.cells.push(placed);
                }
            }
            e.anchor = (s.row, s.col);
            e.selection = target;
        });
    }

    /// Junta um logótipo ao modelo e põe-no na célula escolhida.
    pub fn add_logo(&mut self, mut logo: Logo) {
        let same = |l: &&Logo| l.data == logo.data;
        if let Some(known) = self.template.logos.iter().find(same) {
            let name = known.name.clone();
            self.set_logo(&name);
            return;
        }
        let base = logo.name.clone();
        let mut n = 2;
        while self.template.logo(&logo.name).is_some() {
            logo.name = format!("{base} ({n})");
            n += 1;
        }
        let name = logo.name.clone();
        self.typing = None;
        self.change(Some("logotipo"), |e| e.template.logos.push(logo));
        // No mesmo passo de desfazer.
        self.set_logo(&name);
    }

    /// Tira um logótipo do modelo e das células que o mostram.
    pub fn remove_logo(&mut self, name: &str) {
        self.change(None, |e| {
            e.template.logos.retain(|l| l.name != name);
            for cell in e.template.cells.iter_mut().filter(|c| c.logo == name) {
                cell.logo.clear();
            }
        });
    }
}
