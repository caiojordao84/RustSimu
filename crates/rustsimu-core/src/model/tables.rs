//! O desenho das tabelas de peças e dos cabos, refeito a partir do esquema.

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::base::letters::rough_width;

/// Uma linha de texto da tabela.
#[derive(Debug, Clone, PartialEq)]
pub struct Label {
    pub text: String,
    /// O lado esquerdo do texto, ou o direito com `right`.
    pub x: f32,
    /// O cimo das letras.
    pub y: f32,
    pub size: f32,
    pub right: bool,
}

impl Label {
    /// O lado esquerdo, para os formatos que só escrevem a partir daí.
    pub fn left(&self) -> f32 {
        match self.right {
            // Os algarismos têm todos esta largura.
            true if !self.text.contains(char::is_alphabetic) => {
                self.x - self.text.chars().count() as f32 * self.size * 0.62
            }
            true => self.x - rough_width(&self.text, self.size),
            false => self.x,
        }
    }
}

/// O desenho de uma tabela ou de um cabo, em unidades da folha a partir do primeiro ponto dele.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Table {
    pub width: i32,
    pub height: i32,
    /// Fundo dos cabeçalhos: `[x0, y0, x1, y1]`.
    pub heads: Vec<[i32; 4]>,
    /// Traços, e se são dos fortes (o contorno e o cabeçalho).
    pub rules: Vec<([i32; 4], bool)>,
    pub labels: Vec<Label>,
}

impl Table {
    /// O que os textos ocupam, a partir do primeiro ponto; o nome de um cabo sai da caixa dele.
    pub(crate) fn text_area(&self) -> Option<[f32; 4]> {
        let area = |l: &Label| {
            let left = l.left();
            [left, l.y, left + rough_width(&l.text, l.size), l.y + l.size]
        };
        self.labels.iter().map(area).reduce(|a, b| {
            let (low, high) = (f32::min, f32::max);
            [
                low(a[0], b[0]),
                low(a[1], b[1]),
                high(a[2], b[2]),
                high(a[3], b[3]),
            ]
        })
    }
}

/// As tabelas e os cabos de uma folha, pelo número do elemento. Não contam para comparar
/// documentos: são sempre refeitos a partir deles.
#[derive(Debug, Clone, Default)]
pub struct Tables(pub(crate) Arc<BTreeMap<i32, Table>>);

impl PartialEq for Tables {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Eq for Tables {}

impl Tables {
    pub fn get(&self, id: i32) -> Option<&Table> {
        self.0.get(&id)
    }
}
