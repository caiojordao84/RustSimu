//! PNG, JPG e BMP, da folha inteira ou só do que está desenhado.

use super::svg::export_to_svg;
use super::ExportOptions;
use crate::base::letters::create_usvg_options;
use crate::model::SchematicDocument;
use crate::text::failure::Failure;

/// Renderiza uma representação SVG para um buffer `tiny_skia::Pixmap` com suporte a escala de DPI.
pub fn render_svg_to_pixmap(svg_str: &str, scale: f32) -> Result<tiny_skia::Pixmap, Failure> {
    draw_tree(&parse_svg(svg_str)?, scale)
}

/// O desenho inteiro, no maior tamanho que cabe em `width` × `height` pixels.
pub fn render_svg_to_fit(
    svg_str: &str,
    width: f32,
    height: f32,
) -> Result<tiny_skia::Pixmap, Failure> {
    let tree = parse_svg(svg_str)?;
    let size = tree.size();
    draw_tree(&tree, (width / size.width()).min(height / size.height()))
}

fn parse_svg(svg_str: &str) -> Result<resvg::usvg::Tree, Failure> {
    resvg::usvg::Tree::from_str(svg_str, &create_usvg_options())
        .map_err(|e| crate::failure!("Falha ao interpretar o SVG: {}"; e))
}

fn draw_tree(tree: &resvg::usvg::Tree, scale: f32) -> Result<tiny_skia::Pixmap, Failure> {
    let size = tree.size().to_int_size();
    let target_w = ((size.width() as f32) * scale).round().max(1.0) as u32;
    let target_h = ((size.height() as f32) * scale).round().max(1.0) as u32;

    let mut pixmap = tiny_skia::Pixmap::new(target_w, target_h).ok_or_else(|| {
        crate::failure!(
            "Não foi possível reservar memória para uma imagem de {} × {} pixels",
            target_w,
            target_h
        )
    })?;

    let transform = tiny_skia::Transform::from_scale(scale, scale);
    resvg::render(tree, transform, &mut pixmap.as_mut());

    Ok(pixmap)
}

fn export_to_pixmap(
    doc: &SchematicDocument,
    items_filter: Option<&[i32]>,
    options: ExportOptions,
    scale: impl Into<Option<f32>>,
) -> Result<tiny_skia::Pixmap, Failure> {
    let opts = options;
    let svg = export_to_svg(doc, items_filter, opts);

    let opt = create_usvg_options();
    let tree = resvg::usvg::Tree::from_str(&svg, &opt)
        .map_err(|e| crate::failure!("Falha ao interpretar o SVG: {}"; e))?;

    let size = tree.size().to_int_size();
    let eff_scale = scale.into().unwrap_or_else(|| {
        // Padrão 300 DPI para A4 horizontal: ~3508 px de largura
        (3508.0 / size.width() as f32).max(2.0)
    });

    render_svg_to_pixmap(&svg, eff_scale)
}

fn pixmap_to_rgb24(pixmap: &tiny_skia::Pixmap) -> Vec<u8> {
    let data = pixmap.data();
    let mut rgb = Vec::with_capacity((data.len() / 4) * 3);
    for px in data.as_chunks::<4>().0 {
        let alpha_inv = 255u8.saturating_sub(px[3]);
        rgb.push(px[0].saturating_add(alpha_inv));
        rgb.push(px[1].saturating_add(alpha_inv));
        rgb.push(px[2].saturating_add(alpha_inv));
    }
    rgb
}

/// Exporta uma folha ou seleção para PNG em alta resolução (300 DPI por padrão para folha inteira ~3508 px).
pub fn export_to_png(
    doc: &SchematicDocument,
    items_filter: Option<&[i32]>,
    options: ExportOptions,
    scale: impl Into<Option<f32>>,
) -> Result<Vec<u8>, Failure> {
    let pixmap = export_to_pixmap(doc, items_filter, options, scale)?;
    pixmap
        .encode_png()
        .map_err(|e| crate::failure!("Falha ao gerar a imagem {}: {}", "PNG"; Failure::raw(e)))
}

/// Exporta uma folha ou seleção para JPEG em alta resolução (qualidade 92).
pub fn export_to_jpg(
    doc: &SchematicDocument,
    items_filter: Option<&[i32]>,
    options: ExportOptions,
    scale: impl Into<Option<f32>>,
) -> Result<Vec<u8>, Failure> {
    let pixmap = export_to_pixmap(doc, items_filter, options, scale)?;
    let rgb = pixmap_to_rgb24(&pixmap);
    let mut buf = Vec::new();
    let mut encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut buf, 92);
    encoder
        .encode(
            &rgb,
            pixmap.width(),
            pixmap.height(),
            image::ExtendedColorType::Rgb8,
        )
        .map_err(|e| crate::failure!("Falha ao gerar a imagem {}: {}", "JPEG"; e))?;
    Ok(buf)
}

/// Exporta uma folha ou seleção para BMP (RGB 24-bit sem compressão).
pub fn export_to_bmp(
    doc: &SchematicDocument,
    items_filter: Option<&[i32]>,
    options: ExportOptions,
    scale: impl Into<Option<f32>>,
) -> Result<Vec<u8>, Failure> {
    let pixmap = export_to_pixmap(doc, items_filter, options, scale)?;
    let rgb = pixmap_to_rgb24(&pixmap);
    let mut buf = Vec::new();
    let mut encoder = image::codecs::bmp::BmpEncoder::new(&mut buf);
    encoder
        .encode(
            &rgb,
            pixmap.width(),
            pixmap.height(),
            image::ExtendedColorType::Rgb8,
        )
        .map_err(|e| crate::failure!("Falha ao gerar a imagem {}: {}", "BMP"; e))?;
    Ok(buf)
}

/// `[F6-06]` Exporta exclusivamente a região desenhada para SVG com recorte automático (`0x8111`, `0x00433d70`).
pub fn export_drawn_region_to_svg(
    doc: &SchematicDocument,
    options: ExportOptions,
) -> Result<String, Failure> {
    if doc.items.is_empty() {
        return Err(crate::failure!(
            "Nenhum elemento desenhado na folha para recortar."
        ));
    }
    let ids: Vec<i32> = doc.items.iter().map(|i| i.id).collect();
    let mut opts = options;
    opts.include_cajetin = false;
    Ok(export_to_svg(doc, Some(&ids), opts))
}

/// `[F6-06]` Exporta exclusivamente a região desenhada para PNG com recorte automático (`0x8111`).
pub fn export_drawn_region_to_png(
    doc: &SchematicDocument,
    options: ExportOptions,
    scale: impl Into<Option<f32>>,
) -> Result<Vec<u8>, Failure> {
    if doc.items.is_empty() {
        return Err(crate::failure!(
            "Nenhum elemento desenhado na folha para exportar PNG."
        ));
    }
    let ids: Vec<i32> = doc.items.iter().map(|i| i.id).collect();
    let mut opts = options;
    opts.include_cajetin = false;
    export_to_png(doc, Some(&ids), opts, scale)
}

/// `[F6-06]` Exporta exclusivamente a região desenhada para BMP 24-bit com recorte automático (`0x8111`).
pub fn export_drawn_region_to_bmp(
    doc: &SchematicDocument,
    options: ExportOptions,
    scale: impl Into<Option<f32>>,
) -> Result<Vec<u8>, Failure> {
    if doc.items.is_empty() {
        return Err(crate::failure!(
            "Nenhum elemento desenhado na folha para exportar BMP."
        ));
    }
    let ids: Vec<i32> = doc.items.iter().map(|i| i.id).collect();
    let mut opts = options;
    opts.include_cajetin = false;
    export_to_bmp(doc, Some(&ids), opts, scale)
}
