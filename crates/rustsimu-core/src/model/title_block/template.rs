//! O modelo de uma legenda: as medidas da tabela, as células e os modelos que vêm com o programa.

use serde::{Deserialize, Serialize};

use super::logo::Logo;
use super::UNITS;
use crate::text::i18n::AppLanguage;

/// Uma tabela maior do que isto já não é uma legenda.
pub const MAX_LINES: usize = 40;
/// Altura de uma linha, em décimos de milímetro.
pub const ROW_RANGE: std::ops::RangeInclusive<i32> = 15..=1500;
/// Letra de uma célula nova, em décimos de milímetro.
pub const TEXT_SIZE: i32 = 23;
pub const TEXT_RANGE: std::ops::RangeInclusive<i32> = 8..=200;
/// Largura de uma legenda que não vai de um lado ao outro da folha.
pub const WIDTH_RANGE: std::ops::RangeInclusive<i32> = 300..=4000;

/// A largura de uma coluna, em décimos. No ficheiro: `"30mm"`, `"25%"` da legenda ou `"100%r"`
/// do que as outras deixam.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(into = "String", try_from = "String")]
pub enum Width {
    /// Milímetros.
    Mm(i32),
    /// Percentagem da largura toda.
    Share(i32),
    /// Parte do que sobra das outras.
    Rest(i32),
}

impl Width {
    /// O número, em décimos.
    pub fn tenths(self) -> i32 {
        match self {
            Self::Mm(v) | Self::Share(v) | Self::Rest(v) => v,
        }
    }

    /// A mesma unidade com outro número, dentro do que ela aceita.
    pub fn with(self, tenths: i32) -> Self {
        match self {
            Self::Mm(_) => Self::Mm(tenths.clamp(10, 20000)),
            Self::Share(_) => Self::Share(tenths.clamp(5, 1000)),
            Self::Rest(_) => Self::Rest(tenths.clamp(5, 1000)),
        }
    }
}

/// Décimos como se escrevem: "30" ou "30.5".
pub fn tenths(v: i32) -> String {
    match v % 10 {
        0 => (v / 10).to_string(),
        rest => format!("{}.{}", v / 10, rest.abs()),
    }
}

impl From<Width> for String {
    fn from(w: Width) -> Self {
        let unit = match w {
            Width::Mm(_) => "mm",
            Width::Share(_) => "%",
            Width::Rest(_) => "%r",
        };
        tenths(w.tenths()) + unit
    }
}

impl TryFrom<String> for Width {
    type Error = String;

    fn try_from(text: String) -> Result<Self, String> {
        let units = [
            ("mm", Self::Mm(0)),
            ("%r", Self::Rest(0)),
            ("%", Self::Share(0)),
        ];
        units
            .iter()
            .find_map(|(unit, w)| Some((text.strip_suffix(unit)?, w)))
            .and_then(|(v, w)| Some(w.with((v.trim().parse::<f32>().ok()? * 10.0).round() as i32)))
            .ok_or_else(|| format!("largura de coluna: {text}"))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Align {
    #[default]
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum VAlign {
    Top,
    #[default]
    Center,
    Bottom,
}

fn one() -> usize {
    1
}

fn is_one(n: &usize) -> bool {
    *n == 1
}

fn text_size() -> i32 {
    TEXT_SIZE
}

fn is_text_size(n: &i32) -> bool {
    *n == TEXT_SIZE
}

fn is_default<T: Default + PartialEq>(v: &T) -> bool {
    *v == T::default()
}

/// Uma célula, que pode ocupar várias linhas e colunas. As que não estão no modelo são vazias.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cell {
    pub row: usize,
    pub col: usize,
    #[serde(default = "one", skip_serializing_if = "is_one")]
    pub rows: usize,
    #[serde(default = "one", skip_serializing_if = "is_one")]
    pub cols: usize,
    /// O nome do campo, em letra pequena.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub label: String,
    /// O texto, com os campos entre chavetas.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub text: String,
    /// O logótipo que ocupa a célula, em vez do texto.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub logo: String,
    /// Altura da letra, em décimos de milímetro. Só diminui se o texto não couber.
    #[serde(default = "text_size", skip_serializing_if = "is_text_size")]
    pub size: i32,
    #[serde(default, skip_serializing_if = "is_default")]
    pub align: Align,
    #[serde(default, skip_serializing_if = "is_default")]
    pub valign: VAlign,
    #[serde(default, skip_serializing_if = "is_default")]
    pub bold: bool,
    /// O rótulo ao lado do texto, e não por cima.
    #[serde(default, skip_serializing_if = "is_default")]
    pub beside: bool,
}

impl Default for Cell {
    fn default() -> Self {
        Self {
            row: 0,
            col: 0,
            rows: 1,
            cols: 1,
            label: String::new(),
            text: String::new(),
            logo: String::new(),
            size: TEXT_SIZE,
            align: Align::default(),
            valign: VAlign::default(),
            bold: false,
            beside: false,
        }
    }
}

impl Cell {
    pub fn covers(&self, row: usize, col: usize) -> bool {
        (self.row..self.row + self.rows).contains(&row)
            && (self.col..self.col + self.cols).contains(&col)
    }

    /// Não tem nada escrito, nem um logótipo.
    pub fn is_blank(&self) -> bool {
        self.label.is_empty() && self.text.is_empty() && self.logo.is_empty()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Template {
    pub name: String,
    /// Largura em décimos de milímetro, encostada à direita; 0 vai de um lado ao outro da folha.
    #[serde(default, skip_serializing_if = "is_default")]
    pub width: i32,
    pub columns: Vec<Width>,
    /// Altura das linhas, em décimos de milímetro.
    pub rows: Vec<i32>,
    #[serde(default)]
    pub cells: Vec<Cell>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub logos: Vec<Logo>,
    /// Modelo do programa: os rótulos traduzem-se. Os do utilizador ficam como os escreveu.
    #[serde(skip)]
    pub ours: bool,
}

impl Template {
    /// Uma tabela em branco.
    pub fn blank(name: String) -> Self {
        Self {
            name,
            columns: vec![Width::Rest(250); 4],
            rows: vec![100, 100],
            ..Default::default()
        }
    }

    /// Altura em unidades da folha.
    pub fn height(&self) -> f32 {
        self.rows.iter().sum::<i32>() as f32 * UNITS
    }

    /// Largura em unidades, onde há `room` entre as margens.
    pub fn width_in(&self, room: f32) -> f32 {
        let room = room.max(10.0);
        match self.width {
            0 => room,
            w => (w as f32 * UNITS).min(room),
        }
    }

    /// Onde começa cada coluna e onde acaba a última, para `total` unidades de largura. As colunas
    /// ocupam sempre a largura toda.
    pub fn column_edges(&self, total: f32) -> Vec<f32> {
        let fixed = |w: &Width| match *w {
            Width::Mm(v) => v as f32 * UNITS,
            Width::Share(p) => total * p as f32 / 1000.0,
            Width::Rest(_) => 0.0,
        };
        let rest = |w: &Width| match *w {
            Width::Rest(p) => p as f32,
            _ => 0.0,
        };
        let taken: f32 = self.columns.iter().map(fixed).sum();
        let parts: f32 = self.columns.iter().map(rest).sum();
        // As que ficam com o resto nunca desaparecem.
        let left = match parts > 0.0 {
            true => (total - taken).max(total * 0.05),
            false => 0.0,
        };
        let scale = total / (taken + left).max(0.001);
        let mut edges = vec![0.0];
        let mut at = 0.0;
        for w in &self.columns {
            let own = match parts > 0.0 {
                true => fixed(w) + left * rest(w) / parts,
                false => fixed(w),
            };
            at += own * scale;
            edges.push(at);
        }
        edges
    }

    /// Onde começa cada linha e onde acaba a última, em unidades.
    pub fn row_edges(&self) -> Vec<f32> {
        let mut at = 0.0;
        let ends = self.rows.iter().map(|r| {
            at += *r as f32 * UNITS;
            at
        });
        std::iter::once(0.0)
            .chain(ends.collect::<Vec<_>>())
            .collect()
    }

    /// A célula que ocupa este sítio, se tem alguma coisa ou ocupa mais do que ele.
    pub fn cell_at(&self, row: usize, col: usize) -> Option<&Cell> {
        self.cells.iter().find(|c| c.covers(row, col))
    }

    /// O bloco de linhas e colunas deste sítio: `(linha, coluna, linhas, colunas)`.
    pub fn block_at(&self, row: usize, col: usize) -> (usize, usize, usize, usize) {
        self.cell_at(row, col)
            .map_or((row, col, 1, 1), |c| (c.row, c.col, c.rows, c.cols))
    }

    pub fn logo(&self, name: &str) -> Option<&Logo> {
        self.logos.iter().find(|l| l.name == name)
    }

    /// O mesmo desenho, com outro nome.
    pub fn same_design(&self, other: &Self) -> bool {
        (self.width, &self.columns, &self.rows) == (other.width, &other.columns, &other.rows)
            && self.cells == other.cells
            && self.logos == other.logos
    }

    /// Um ficheiro mudado à mão pode trazer células fora da tabela ou umas em cima das outras:
    /// não serve, porque o desenho e o editor contam com isto.
    pub fn is_sound(&self) -> bool {
        let (rows, cols) = (self.rows.len(), self.columns.len());
        let sized = (1..=MAX_LINES).contains(&rows)
            && (1..=MAX_LINES).contains(&cols)
            && self.rows.iter().all(|r| ROW_RANGE.contains(r))
            && (self.width == 0 || WIDTH_RANGE.contains(&self.width));
        if !sized {
            return false;
        }
        let mut taken = vec![false; rows * cols];
        for c in &self.cells {
            let inside = c.rows >= 1
                && c.cols >= 1
                && c.row.checked_add(c.rows).is_some_and(|end| end <= rows)
                && c.col.checked_add(c.cols).is_some_and(|end| end <= cols)
                && TEXT_RANGE.contains(&c.size);
            if !inside {
                return false;
            }
            for r in c.row..c.row + c.rows {
                for k in c.col..c.col + c.cols {
                    if std::mem::replace(&mut taken[r * cols + k], true) {
                        return false;
                    }
                }
            }
        }
        true
    }

    /// Uma cópia para o utilizador mudar, com os rótulos já na língua dele.
    pub fn localized(&self, lang: AppLanguage, name: String) -> Self {
        let mut copy = Self {
            name,
            ours: false,
            ..self.clone()
        };
        if self.ours {
            for cell in &mut copy.cells {
                cell.label = lang.tr(&cell.label).to_string();
                cell.text = lang.tr(&cell.text).to_string();
            }
        }
        copy
    }
}

// --- Os modelos do programa ----------------------------------------------------------------------
