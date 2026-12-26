//! As colunas e as linhas da folha, para dizer onde está uma peça.

use crate::model::SchematicDocument;

/// Altura dos números e das letras das margens, em unidades da folha.
pub const MARK_SIZE: f32 = 3.2;

/// Largura e altura da folha, em unidades. É a do papel, a mesma da impressão: a A4 deitada tem
/// 330 × 233,3 u (o CADe_SIMU desenha-a com 324 × 240, que não é a proporção de uma A4).
pub fn sheet_dimensions(doc: &SchematicDocument) -> (f32, f32) {
    crate::model::page::sheet_dimensions_cad(doc)
}

/// Calcula a coordenada de grade industrial da folha considerando o número de colunas e linhas configuradas.
pub fn calculate_grid_cell_with_grid(
    x: f32,
    y: f32,
    sheet_w: f32,
    sheet_h: f32,
    cols: i32,
    rows: i32,
) -> String {
    let eff_cols = cols.clamp(4, 24);
    let eff_rows = rows.clamp(4, 16);
    let w = (sheet_w - 12.0).max(10.0);
    let h = (sheet_h - 12.0).max(10.0);
    let col = (((x - 6.0) / (w / eff_cols as f32)).floor() as i32).clamp(0, eff_cols - 1) + 1;
    let row_idx = (((y - 6.0) / (h / eff_rows as f32)).floor() as i32).clamp(0, eff_rows - 1);
    let row_char = char::from(b'A' + row_idx as u8);
    format!("{row_char}{col}")
}

/// Formata a localização de referência cruzada respeitando a grade dinâmica do documento.
pub fn format_grid_ref_doc(page_index: usize, x: f32, y: f32, doc: &SchematicDocument) -> String {
    let (sheet_w, sheet_h) = sheet_dimensions(doc);
    let cell = calculate_grid_cell_with_grid(
        x,
        y,
        sheet_w,
        sheet_h,
        doc.settings.effective_grid_cols(),
        doc.settings.effective_grid_rows(),
    );
    format!("{}.{}", page_index + 1, cell)
}

/// As células da folha (colunas 1..N, linhas A..): onde começam e onde está o meio de cada
/// uma, em unidades da folha. A margem é de 6 u de cada lado.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CellGrid {
    pub cols: usize,
    pub rows: usize,
    pub col_w: f32,
    pub row_h: f32,
}

impl CellGrid {
    pub fn of(doc: &SchematicDocument) -> Self {
        let (w, h) = sheet_dimensions(doc);
        let cols = doc.settings.effective_grid_cols() as usize;
        let rows = doc.settings.effective_grid_rows() as usize;
        Self {
            cols,
            rows,
            col_w: (w - 12.0) / cols as f32,
            row_h: (h - 12.0) / rows as f32,
        }
    }

    /// Onde começa a coluna `c` (a `cols` é a margem direita).
    pub fn col_edge(&self, c: usize) -> f32 {
        6.0 + c as f32 * self.col_w
    }

    pub fn row_edge(&self, r: usize) -> f32 {
        6.0 + r as f32 * self.row_h
    }

    pub fn col_center(&self, c: usize) -> f32 {
        6.0 + (c as f32 + 0.5) * self.col_w
    }

    pub fn row_center(&self, r: usize) -> f32 {
        6.0 + (r as f32 + 0.5) * self.row_h
    }

    pub fn col_label(c: usize) -> String {
        (c + 1).to_string()
    }

    pub fn row_label(r: usize) -> String {
        char::from(b'A' + r as u8).to_string()
    }
}
