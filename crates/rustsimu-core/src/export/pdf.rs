//! PDF: uma folha por página, com os textos como texto.

use pdf_writer::Finish;
use std::io::Write;

use flate2::write::ZlibEncoder;
use flate2::Compression;

use super::svg::export_to_svg;
use super::ExportOptions;
use crate::base::letters::create_usvg_options;
use crate::model::{ProjectPage, SchematicDocument};
use crate::text::failure::Failure;

/// Exporta uma folha ou seleção de elementos para documento PDF vetorial puro (via `svg2pdf`).
pub fn export_doc_to_pdf(
    doc: &SchematicDocument,
    items_filter: Option<&[i32]>,
    options: ExportOptions,
) -> Result<Vec<u8>, Failure> {
    let opts = options;
    let svg = export_to_svg(doc, items_filter, opts);

    let usvg_opt = create_usvg_options();
    let tree = resvg::usvg::Tree::from_str(&svg, &usvg_opt)
        .map_err(|e| crate::failure!("Falha ao analisar SVG para PDF: {}"; e))?;

    let mut pdf_bytes = svg2pdf::to_pdf(
        &tree,
        svg2pdf::ConversionOptions::default(),
        svg2pdf::PageOptions { dpi: 300.0 },
    );
    if pdf_bytes.starts_with(b"%PDF-1.7") {
        pdf_bytes[7] = b'4';
    }
    Ok(pdf_bytes)
}

/// Exporta um projeto para um único PDF vetorial, uma página por folha, com páginas SVG extra no fim
/// (a lista de peças).
pub fn export_project_to_pdf_with(
    pages: &[ProjectPage],
    extra_svgs: &[String],
    options: ExportOptions,
) -> Result<Vec<u8>, Failure> {
    let opts = options;
    if pages.is_empty() {
        return Err(crate::failure!(
            "Nenhuma página disponível no projeto para exportar."
        ));
    }

    if pages.len() == 1 && extra_svgs.is_empty() {
        return export_doc_to_pdf(&pages[0].doc, None, opts);
    }

    let svgs: Vec<String> = pages
        .iter()
        .map(|p| export_to_svg(&p.doc, None, opts))
        .chain(extra_svgs.iter().cloned())
        .collect();
    svgs_to_pdf(&svgs)
}

/// Um PDF com um desenho por página, em A4 deitado.
pub fn svgs_to_pdf(svgs: &[String]) -> Result<Vec<u8>, Failure> {
    write_pdf(svgs, &create_usvg_options(), None)
}

/// O mesmo para um documento com título, na língua dele, só com as letras dadas.
pub fn document_to_pdf(
    svgs: &[String],
    fonts: &[&[u8]],
    title: &str,
    lang: crate::text::i18n::AppLanguage,
) -> Result<Vec<u8>, Failure> {
    let mut usvg_opt = resvg::usvg::Options::default();
    for font in fonts {
        usvg_opt.fontdb_mut().load_font_data(font.to_vec());
    }
    write_pdf(svgs, &usvg_opt, Some((title, lang)))
}

fn write_pdf(
    svgs: &[String],
    usvg_opt: &resvg::usvg::Options,
    title: Option<(&str, crate::text::i18n::AppLanguage)>,
) -> Result<Vec<u8>, Failure> {
    let mut pdf = pdf_writer::Pdf::new();
    pdf.set_version(1, 4);
    let mut alloc = pdf_writer::Ref::new(1);
    let catalog_id = alloc.bump();
    let page_tree_id = alloc.bump();

    let mut page_ids = Vec::with_capacity(svgs.len());
    let mut page_chunks = Vec::with_capacity(svgs.len());

    for (page_idx, svg) in svgs.iter().enumerate() {
        let tree = resvg::usvg::Tree::from_str(svg, usvg_opt).map_err(
            |e| crate::failure!("Falha ao converter a folha {} em PDF: {}", page_idx + 1; e),
        )?;
        let (svg_chunk, raw_svg_id) =
            svg2pdf::to_chunk(&tree, svg2pdf::ConversionOptions::default());

        let page_id = alloc.bump();
        let content_id = alloc.bump();

        let mut id_map = std::collections::HashMap::new();
        let renumbered_chunk =
            svg_chunk.renumber(|old| *id_map.entry(old).or_insert_with(|| alloc.bump()));
        let svg_xobj_id = *id_map.get(&raw_svg_id).ok_or_else(|| {
            crate::failure!(
                "Falha ao converter a folha {} em PDF: o desenho não foi encontrado",
                page_idx + 1
            )
        })?;

        let svg_w = tree.size().width();
        let svg_h = tree.size().height();

        let page_w_pt = 841.89_f32;
        let page_h_pt = 595.28_f32;

        let scale_x = page_w_pt / svg_w;
        let scale_y = page_h_pt / svg_h;
        let fit_scale = scale_x.min(scale_y);

        let final_w = svg_w * fit_scale;
        let final_h = svg_h * fit_scale;
        let offset_x = (page_w_pt - final_w) * 0.5;
        let offset_y = (page_h_pt - final_h) * 0.5;

        let svg_name = pdf_writer::Name(b"SvgSheet");

        let mut pdf_page = pdf.page(page_id);
        pdf_page.media_box(pdf_writer::Rect::new(0.0, 0.0, page_w_pt, page_h_pt));
        pdf_page.parent(page_tree_id);
        pdf_page.contents(content_id);

        let mut resources = pdf_page.resources();
        resources.x_objects().pair(svg_name, svg_xobj_id);
        resources.finish();
        pdf_page.finish();

        let mut content = pdf_writer::Content::new();
        content.save_state();
        // O desenho convertido mede 1 × 1: a escala é o tamanho a que fica na página.
        content.transform([final_w, 0.0, 0.0, final_h, offset_x, offset_y]);
        content.x_object(svg_name);
        content.restore_state();

        let stream_bytes = content.finish();
        let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
        encoder.write_all(&stream_bytes)?;
        let compressed_stream = encoder.finish()?;

        pdf.stream(content_id, &compressed_stream)
            .filter(pdf_writer::Filter::FlateDecode)
            .finish();

        page_ids.push(page_id);
        page_chunks.push(renumbered_chunk);
    }

    if let Some((title, lang)) = title {
        pdf.document_info(alloc.bump())
            .title(pdf_writer::TextStr(title));
        pdf.catalog(catalog_id)
            .pages(page_tree_id)
            .lang(pdf_writer::TextStr(lang.code()));
    } else {
        pdf.catalog(catalog_id).pages(page_tree_id);
    }
    pdf.pages(page_tree_id)
        .kids(page_ids)
        .count(svgs.len() as i32);

    for chunk in page_chunks {
        pdf.extend(&chunk);
    }

    Ok(pdf.finish())
}
