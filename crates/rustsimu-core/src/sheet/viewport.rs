//! A vista da folha: zoom e deslocamento (`ecrã = mundo * zoom + pan`, em píxeis lógicos),
//! os ajustes à folha e ao desenho, o tamanho real e o histórico do zoom.
//! Nenhuma conta disto se repete na interface.

use crate::model::SchematicDocument;

/// Zoom mínimo e máximo, em píxeis lógicos por unidade da folha.
pub const MIN_ZOOM: f32 = 0.2;
pub const MAX_ZOOM: f32 = 40.0;

/// O zoom que a interface Slint chama 100 %.
pub const ZOOM_100: f32 = 3.0;

/// Píxeis lógicos por milímetro, a 96 por polegada.
const PX_PER_MM: f32 = 96.0 / 25.4;

/// Zoom com que a folha aparece no ecrã do tamanho que tem no papel: uma folha A4 tem
/// 330 unidades em 297 mm. O ecrã de cada aparelho tem o seu tamanho de píxel, por isso
/// o resultado é aproximado.
pub fn real_size_zoom() -> f32 {
    297.0 / 330.0 * PX_PER_MM
}

/// O zoom em percentagem, como a barra de estado do Slint o mostra.
pub fn zoom_percent(zoom: f32) -> i32 {
    (zoom * 100.0 / ZOOM_100).round() as i32
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct View {
    pub zoom: f32,
    pub pan_x: f32,
    pub pan_y: f32,
}

impl Default for View {
    fn default() -> Self {
        Self {
            zoom: 1.0,
            pan_x: 0.0,
            pan_y: 0.0,
        }
    }
}

impl View {
    /// Folha inteira, centrada numa área `w` × `h`.
    pub fn fit(sheet_w: f32, sheet_h: f32, w: f32, h: f32) -> Self {
        Self::fit_area((0.0, 0.0, sheet_w, sheet_h), w, h)
    }

    /// Um retângulo `(x, y, largura, altura)` da folha, centrado numa área `w` × `h`.
    pub fn fit_area((x, y, aw, ah): (f32, f32, f32, f32), w: f32, h: f32) -> Self {
        let zoom = ((w / aw.max(1.0)).min(h / ah.max(1.0)) * 0.96).clamp(MIN_ZOOM, MAX_ZOOM);
        Self {
            zoom,
            pan_x: (w - aw * zoom) / 2.0 - x * zoom,
            pan_y: (h - ah * zoom) / 2.0 - y * zoom,
        }
    }

    /// O retângulo entre dois pontos do ecrã (um arrasto), centrado numa área `w` × `h`.
    /// Um retângulo pequeno demais (um toque) não muda nada.
    pub fn zoom_to_rect(&self, a: (f32, f32), b: (f32, f32), w: f32, h: f32) -> Option<Self> {
        if (a.0 - b.0).abs() < 8.0 || (a.1 - b.1).abs() < 8.0 {
            return None;
        }
        let (x1, y1) = self.to_world(a.0.min(b.0), a.1.min(b.1));
        let (x2, y2) = self.to_world(a.0.max(b.0), a.1.max(b.1));
        Some(Self::fit_area((x1, y1, x2 - x1, y2 - y1), w, h))
    }

    pub fn to_world(&self, x: f32, y: f32) -> (f32, f32) {
        ((x - self.pan_x) / self.zoom, (y - self.pan_y) / self.zoom)
    }

    /// Muda o zoom mantendo parado o ponto do mundo que está em `(x, y)`.
    pub fn zoom_around(&mut self, new_zoom: f32, x: f32, y: f32) {
        let (wx, wy) = self.to_world(x, y);
        self.zoom = new_zoom.clamp(MIN_ZOOM, MAX_ZOOM);
        self.pan_x = x - wx * self.zoom;
        self.pan_y = y - wy * self.zoom;
    }

    /// Põe o ponto do mundo `(wx, wy)` no meio de uma área `w` × `h`, sem mudar o zoom.
    pub fn center_on(&mut self, wx: f32, wy: f32, w: f32, h: f32) {
        self.pan_x = w / 2.0 - wx * self.zoom;
        self.pan_y = h / 2.0 - wy * self.zoom;
    }

    pub fn pan_by(&mut self, dx: f32, dy: f32) {
        self.pan_x += dx;
        self.pan_y += dy;
    }
}

/// Vistas anteriores, para "Zoom anterior"; guarda as últimas vinte.
#[derive(Debug, Clone, Default)]
pub struct ZoomHistory(Vec<View>);

impl ZoomHistory {
    const MAX: usize = 20;

    /// Guarda a vista antes de um zoom; a mesma vista seguida guarda-se uma vez.
    pub fn push(&mut self, view: View) {
        if self.0.last() == Some(&view) {
            return;
        }
        if self.0.len() == Self::MAX {
            self.0.remove(0);
        }
        self.0.push(view);
    }

    pub fn pop(&mut self) -> Option<View> {
        self.0.pop()
    }
}

/// Retângulo `(x, y, largura, altura)` à volta das peças e dos fios, com margem para as
/// TAGs, sem sair da folha. `None` numa folha vazia.
pub fn drawing_area(doc: &SchematicDocument) -> Option<(f32, f32, f32, f32)> {
    const MARGIN: f32 = 12.0;
    let (sw, sh) = crate::model::page::sheet_dimensions_cad(doc);
    let (x1, y1, x2, y2) = doc
        .items
        .iter()
        .map(crate::symbols::identity::item_bounds)
        .reduce(|a, b| (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3)))?;
    let left = (x1 as f32 - MARGIN).clamp(0.0, sw);
    let top = (y1 as f32 - MARGIN).clamp(0.0, sh);
    let right = (x2 as f32 + MARGIN).clamp(0.0, sw);
    let bottom = (y2 as f32 + MARGIN).clamp(0.0, sh);
    (right > left && bottom > top).then_some((left, top, right - left, bottom - top))
}

#[cfg(test)]
mod tests;
