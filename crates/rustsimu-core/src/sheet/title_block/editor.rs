//! O editor de modelos de legenda: uma tabela com a célula ou o bloco escolhido, como numa folha
//! de cálculo. A interface diz onde se tocou e mostra o [`super::Layout`]; as regras estão aqui.

mod cells;
mod grid;

use crate::model::title_block::{Cell, Template, WIDTH_RANGE};

/// Quantos passos se podem desfazer.
const STEPS: usize = 100;
/// O mais estreita que uma coluna fica ao arrastar o limite dela, em unidades.
const NARROWEST: f32 = 3.0;

/// Um bloco de linhas e colunas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Span {
    pub row: usize,
    pub col: usize,
    pub rows: usize,
    pub cols: usize,
}

impl Span {
    fn of(cell: &Cell) -> Self {
        Self {
            row: cell.row,
            col: cell.col,
            rows: cell.rows,
            cols: cell.cols,
        }
    }

    fn touches(&self, o: &Self) -> bool {
        self.row < o.row + o.rows
            && o.row < self.row + self.rows
            && self.col < o.col + o.cols
            && o.col < self.col + self.cols
    }

    fn joined(&self, o: &Self) -> Self {
        let (row, col) = (self.row.min(o.row), self.col.min(o.col));
        Self {
            row,
            col,
            rows: (self.row + self.rows).max(o.row + o.rows) - row,
            cols: (self.col + self.cols).max(o.col + o.cols) - col,
        }
    }

    /// Uma célula unida pode estar só em parte no bloco, quando ele é uma linha ou uma coluna.
    fn meets(&self, cell: &Cell) -> bool {
        self.touches(&Self::of(cell))
    }

    fn holds(&self, cell: &Cell) -> bool {
        cell.row >= self.row
            && cell.col >= self.col
            && cell.row + cell.rows <= self.row + self.rows
            && cell.col + cell.cols <= self.col + self.cols
    }
}

/// O nome de uma célula, como numa folha de cálculo: "B2".
pub fn cell_name(row: usize, col: usize) -> String {
    format!("{}{}", column_name(col), row + 1)
}

pub fn column_name(col: usize) -> String {
    let letter = |n: usize| char::from(b'A' + (n % 26) as u8);
    match col / 26 {
        0 => letter(col).to_string(),
        n => format!("{}{}", letter(n - 1), letter(col)),
    }
}

#[derive(Debug, Clone)]
struct Step {
    template: Template,
    selection: Span,
}

#[derive(Debug, Clone, Default)]
pub struct Editor {
    template: Template,
    selection: Span,
    /// A célula onde a seleção começou.
    anchor: (usize, usize),
    undo: Vec<Step>,
    redo: Vec<Step>,
    /// O campo que se está a escrever: as letras seguintes não são outro passo.
    typing: Option<(&'static str, Span)>,
    /// O que se copiou, com as medidas do bloco.
    clip: Option<(Vec<Cell>, usize, usize)>,
    /// O desenho com que se começou.
    saved: Template,
}

impl Editor {
    pub fn new(template: Template) -> Self {
        let mut editor = Self {
            saved: template.clone(),
            template,
            ..Default::default()
        };
        editor.select(0, 0, false);
        editor
    }

    pub fn template(&self) -> &Template {
        &self.template
    }

    pub fn is_changed(&self) -> bool {
        self.template != self.saved
    }

    pub fn mark_saved(&mut self) {
        self.saved = self.template.clone();
        self.typing = None;
    }

    /// Acabou de se escrever ou de arrastar: o que vier a seguir já é outro passo de desfazer.
    pub fn settle(&mut self) {
        self.typing = None;
    }

    // --- A seleção -------------------------------------------------------------------------------

    pub fn selection(&self) -> Span {
        self.selection
    }

    /// Escolhe uma célula; com `extend`, o bloco desde a primeira até ela. Um bloco leva sempre
    /// inteiras as células unidas em que toca.
    pub fn select(&mut self, row: usize, col: usize, extend: bool) {
        let row = row.min(self.template.rows.len().saturating_sub(1));
        let col = col.min(self.template.columns.len().saturating_sub(1));
        if !extend {
            self.anchor = (row, col);
        }
        let single = |(row, col): (usize, usize)| Span {
            row,
            col,
            rows: 1,
            cols: 1,
        };
        self.selection = self.whole(single(self.anchor).joined(&single((row, col))));
        self.typing = None;
    }

    /// Escolhe uma coluna inteira. Fica só ela, mesmo que uma célula unida a atravesse: é a
    /// largura dela que se quer mudar.
    pub fn select_column(&mut self, col: usize, extend: bool) {
        let col = col.min(self.template.columns.len().saturating_sub(1));
        let from = if extend { self.anchor.1 } else { col };
        self.anchor = (0, from);
        self.selection = Span {
            row: 0,
            col: col.min(from),
            rows: self.template.rows.len(),
            cols: col.abs_diff(from) + 1,
        };
        self.typing = None;
    }

    pub fn select_row(&mut self, row: usize, extend: bool) {
        let row = row.min(self.template.rows.len().saturating_sub(1));
        let from = if extend { self.anchor.0 } else { row };
        self.anchor = (from, 0);
        self.selection = Span {
            row: row.min(from),
            col: 0,
            rows: row.abs_diff(from) + 1,
            cols: self.template.columns.len(),
        };
        self.typing = None;
    }

    pub fn select_all(&mut self) {
        self.select(0, 0, false);
        self.select(usize::MAX, usize::MAX, true);
    }

    /// Passa à célula do lado, como as setas do teclado.
    pub fn step(&mut self, down: i32, right: i32, extend: bool) {
        let s = self.selection;
        let moved = |at: usize, len: usize, by: i32| match by {
            0 => at,
            by if by < 0 => at.saturating_sub(1),
            _ => at + len,
        };
        if extend {
            // Da ponta oposta à célula de partida.
            let far = |at: usize, len: usize, anchor: usize, by: i32| {
                let end = if anchor > at { at } else { at + len - 1 };
                end.saturating_add_signed(by as isize)
            };
            let row = far(s.row, s.rows, self.anchor.0, down);
            let col = far(s.col, s.cols, self.anchor.1, right);
            self.select(row, col, true);
        } else {
            self.select(
                moved(s.row, s.rows, down),
                moved(s.col, s.cols, right),
                false,
            );
        }
    }

    fn whole(&self, mut span: Span) -> Span {
        loop {
            let grown = (self.template.cells.iter())
                .map(Span::of)
                .filter(|c| c.touches(&span))
                .fold(span, |all, c| all.joined(&c));
            if grown == span {
                return span;
            }
            span = grown;
        }
    }

    /// A célula seguinte na ordem de leitura, ou a anterior, como o Tab do teclado.
    pub fn advance(&mut self, forward: bool) {
        let (rows, cols) = (self.template.rows.len(), self.template.columns.len());
        let s = self.selection;
        let mut at = s.row * cols + s.col;
        // Uma célula unida conta uma vez, no canto dela.
        for _ in 0..rows * cols {
            at = match forward {
                true => (at + 1) % (rows * cols),
                false => (at + rows * cols - 1) % (rows * cols),
            };
            let (row, col, ..) = self.template.block_at(at / cols, at % cols);
            if (row, col) == (at / cols, at % cols) {
                return self.select(row, col, false);
            }
        }
    }

    /// A célula de que se mostram as propriedades: a primeira da seleção.
    pub fn current(&self) -> Cell {
        let s = self.selection;
        let found = self.template.cell_at(s.row, s.col).cloned();
        found.unwrap_or(Cell {
            row: s.row,
            col: s.col,
            ..Default::default()
        })
    }

    /// A seleção tem mais do que uma célula para unir.
    pub fn can_merge(&self) -> bool {
        let (r, c, rows, cols) = self
            .template
            .block_at(self.selection.row, self.selection.col);
        let first = Span {
            row: r,
            col: c,
            rows,
            cols,
        };
        first != self.selection
    }

    pub fn can_split(&self) -> bool {
        let mut touched = (self.template.cells.iter()).filter(|c| self.selection.meets(c));
        touched.any(|c| c.rows * c.cols > 1)
    }

    fn inside(&self) -> impl Iterator<Item = &Cell> {
        (self.template.cells.iter()).filter(|c| self.selection.holds(c))
    }

    // --- Desfazer --------------------------------------------------------------------------------

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    fn step_now(&self) -> Step {
        Step {
            template: self.template.clone(),
            selection: self.selection,
        }
    }

    /// Faz uma alteração que se pode desfazer. `typing` junta as seguidas no mesmo campo.
    fn change(&mut self, typing: Option<&'static str>, f: impl FnOnce(&mut Self)) {
        let before = self.step_now();
        let typing = typing.map(|field| (field, self.selection));
        let goes_on = typing.is_some() && typing == self.typing;
        f(self);
        self.tidy();
        if self.template == before.template {
            return;
        }
        if !goes_on {
            self.undo.push(before);
            if self.undo.len() > STEPS {
                self.undo.remove(0);
            }
        }
        self.redo.clear();
        self.typing = typing;
    }

    pub fn undo(&mut self) {
        if let Some(step) = self.undo.pop() {
            let now = self.step_now();
            self.redo.push(now);
            self.put_back(step);
        }
    }

    pub fn redo(&mut self) {
        if let Some(step) = self.redo.pop() {
            let now = self.step_now();
            self.undo.push(now);
            self.put_back(step);
        }
    }

    fn put_back(&mut self, step: Step) {
        self.template = step.template;
        self.selection = step.selection;
        self.anchor = (step.selection.row, step.selection.col);
        self.typing = None;
    }

    /// Tira as células que não dizem nada e põe as outras por ordem de leitura.
    fn tidy(&mut self) {
        self.template.cells.retain(|c| {
            *c != Cell {
                row: c.row,
                col: c.col,
                ..Default::default()
            }
        });
        self.template.cells.sort_by_key(|c| (c.row, c.col));
        let (rows, cols) = (self.template.rows.len(), self.template.columns.len());
        let s = &mut self.selection;
        (s.row, s.col) = (s.row.min(rows - 1), s.col.min(cols - 1));
        (s.rows, s.cols) = (s.rows.clamp(1, rows - s.row), s.cols.clamp(1, cols - s.col));
        self.anchor = (self.anchor.0.min(rows - 1), self.anchor.1.min(cols - 1));
        // Uma linha ou uma coluna inteira fica como se escolheu, mesmo atravessada por uma unida.
        if self.selection.rows < rows && self.selection.cols < cols {
            self.selection = self.whole(self.selection);
        }
    }

    // --- Linhas e colunas ------------------------------------------------------------------------

    /// Largura da legenda toda, em décimos de milímetro; 0 vai de um lado ao outro da folha.
    pub fn set_width(&mut self, tenths: i32) {
        self.change(Some("legenda"), |e| {
            e.template.width = match tenths {
                0 => 0,
                w => w.clamp(*WIDTH_RANGE.start(), *WIDTH_RANGE.end()),
            };
        });
    }

    pub fn set_name(&mut self, name: &str) {
        self.change(Some("nome"), |e| e.template.name = name.to_string());
    }

    // --- Células ---------------------------------------------------------------------------------

    // --- Copiar e colar --------------------------------------------------------------------------

    // --- Logótipos -------------------------------------------------------------------------------
}
