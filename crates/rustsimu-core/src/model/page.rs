//! As medidas da folha.

use crate::model::{PageFormat, SchematicDocument, SchematicItem};

/// Escala base do SVG em pixels por unidade de mundo CADe_SIMU a 300 DPI.
/// 1 unidade CADe = 8.0 pixels.
/// 1 módulo do grid (6 unidades CADe) = 48.0 pixels (4.0 mm).
/// 1 meio módulo (3 unidades CADe) = 24.0 pixels (2.0 mm).
pub const SVG_SCALE: f32 = 8.0;

/// Retorna as dimensões da folha em unidades CADe_SIMU (`sheet_w`, `sheet_h`).
pub fn sheet_dimensions_cad(doc: &SchematicDocument) -> (f32, f32) {
    // Um esquema do QElectroTech traz as medidas dele, em píxeis, sem as margens.
    if is_native(doc) && doc.settings.page_format() == PageFormat::Custom {
        let side = |v: i32| v.max(100) as f32 + 30.0;
        let s = &doc.settings;
        return (side(s.custom_width_mm), side(s.custom_height_mm));
    }
    // O tamanho vem do formato; os campos personalizados só contam no formato personalizado.
    let (w_mm, h_mm) = match doc.settings.page_format() {
        PageFormat::A4Horizontal => (297.0, 210.0),
        other => other.dimensions_mm(doc.settings.custom_width_mm, doc.settings.custom_height_mm),
    };
    let w_cad = (w_mm * (330.0 / 297.0)).max(100.0);
    let h_cad = (h_mm * (330.0 / 297.0)).max(100.0);
    (w_cad, h_cad)
}

/// Calcula centro, raios e ângulos (em graus) de um arco gráfico (`tipo == 10`).
pub fn graphic_arc_params(item: &SchematicItem) -> (f32, f32, f32, f32, f32, f32) {
    let cx = (item.x1 + item.x2) as f32 * 0.5;
    let cy = (item.y1 + item.y2) as f32 * 0.5;
    let rx = ((item.x2 - item.x1).abs() as f32 * 0.5).max(1.5);
    let ry = ((item.y2 - item.y1).abs() as f32 * 0.5).max(1.5);
    let start_deg = item.aux_coords[0] as f32;
    let sweep_deg = if item.aux_coords[1] == 0 {
        90.0
    } else {
        item.aux_coords[1] as f32
    };
    (cx, cy, rx, ry, start_deg, sweep_deg)
}

/// A entidade de uma folha desenhada lá, que fica com as medidas dele.
pub(crate) const NATIVE_ENTITY: &str = "QElectroTech Native Import";

pub(crate) fn is_native(doc: &SchematicDocument) -> bool {
    doc.title_block.entity == NATIVE_ENTITY
}
