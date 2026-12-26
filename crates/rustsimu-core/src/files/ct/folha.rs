//! A folha de um `.ct`: o tamanho em que o desenho cabe e a data da legenda.

use crate::model::{PageFormat, SchematicDocument, TitleBlock};
use crate::sheet::title_block::{self, FRAME};
use crate::text::i18n::AppLanguage;

/// As folhas deitadas, da mais pequena para a maior, em mm.
const TAMANHOS: [(PageFormat, i32, i32); 5] = [
    (PageFormat::A4Horizontal, 297, 210),
    (PageFormat::A3Format1, 420, 297),
    (PageFormat::Custom, 594, 420),
    (PageFormat::Custom, 841, 594),
    (PageFormat::Custom, 1189, 841),
];

/// A mais pequena onde cabe tudo sem passar da moldura nem ir para cima da legenda; se não
/// couber em nenhuma, a maior.
pub(super) fn ajusta(doc: &mut SchematicDocument) {
    let ocupado: Vec<[f32; 4]> = (doc.items.iter())
        .filter_map(|item| crate::sheet::sheet_view::drawn_extent(doc, &[item], false))
        .collect();
    for (formato, largura, altura) in TAMANHOS {
        doc.settings.custom_width_mm = largura;
        doc.settings.custom_height_mm = altura;
        doc.settings.set_page_format(formato);
        if cabe(doc, &ocupado) {
            break;
        }
    }
}

fn cabe(doc: &SchematicDocument, ocupado: &[[f32; 4]]) -> bool {
    let (w, h) = crate::project::xref::sheet_dimensions(doc);
    let legenda = title_block::of(doc, (w, h), AppLanguage::default()).map(|l| l.area);
    ocupado.iter().all(|&[_, _, x1, y1]| {
        let fora = x1 > w - FRAME || y1 > h - FRAME;
        let na_legenda = legenda.is_some_and(|[x, y, ..]| x1 > x && y1 > y);
        !fora && !na_legenda
    })
}

/// Uma legenda só com a data de `FluidSIM Schaltkreis4 29.11.2005 18:17:45`, se lá estiver.
pub(super) fn legenda(cabecalho: &str) -> TitleBlock {
    let data = |palavra: &str| {
        let partes: Vec<u32> =
            (palavra.split('.').map(|p| p.parse().ok())).collect::<Option<_>>()?;
        match partes[..] {
            [d, m, a] if a > 1900 => Some(format!("{d:02}/{m:02}/{a}")),
            _ => None,
        }
    };
    let data = cabecalho.split_whitespace().find_map(data);
    TitleBlock::blank(data.unwrap_or_default())
}

#[cfg(test)]
mod tests;
