//! Gravar um `.qet`.

use std::path::Path;

use super::parts::put_parts_in_elements;
use super::to_diagram::{document_to_diagram, update_diagram_from_document};
use super::xml::serialize_qet_xml;
use super::QetProject;
use crate::model::SchematicDocument;
use crate::text::failure::Failure;

pub fn save_qet_file(path: &Path, project: &QetProject) -> Result<(), Failure> {
    let xml = serialize_qet_xml(project);
    crate::base::paths::atomic_write(path, xml)
}

/// Exporta todas as folhas de um projeto (`ProjectPage`) como um projeto `.qet` multipáginas.
/// Quando `existing_proj` é fornecido, preserva as dimensões, propriedades e condutores de cada folha existente,
/// atualizando apenas o conteúdo editado e criando novos diagramas apenas para folhas adicionadas.
pub fn export_pages_to_qet(
    pages: &[crate::model::ProjectPage],
    active_page_index: usize,
    path: &Path,
    existing_proj: Option<&QetProject>,
    parts: &crate::model::parts_list::PartsList,
) -> Result<(), Failure> {
    let filename = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();

    let mut proj = if let Some(p) = existing_proj {
        p.clone()
    } else {
        let title = pages
            .first()
            .map(|p| p.doc.title_block.title.as_str())
            .filter(|t| !t.is_empty())
            .unwrap_or("Projeto RustSimu")
            .to_string();
        QetProject {
            title,
            version: "0.90".to_string(),
            ..Default::default()
        }
    };

    // As peças levam a chave do símbolo delas, que pode ter mais do que uma versão no projeto.
    let mut keyed = Vec::new();
    let any = pages
        .iter()
        .flat_map(|p| &p.doc.items)
        .any(|i| i.library.is_some())
        || pages.iter().any(|p| p.doc.title_block.design.is_some());
    proj.symbols.clear();
    let pages = if any {
        keyed.extend_from_slice(pages);
        proj.symbols = crate::model::symbol::gather(&mut keyed);
        for template in crate::model::title_block::gather(&mut keyed) {
            match proj
                .title_blocks
                .iter_mut()
                .find(|t| t.name == template.name)
            {
                Some(known) if *known == template => {}
                Some(known) => {
                    // Mudou aqui: o que veio no ficheiro já não serve.
                    proj.raw_title_blocks
                        .retain(|(name, _)| *name != template.name);
                    *known = template;
                }
                None => proj.title_blocks.push(template),
            }
        }
        &keyed[..]
    } else {
        pages
    };

    let mut new_diagrams = Vec::with_capacity(pages.len());
    for (idx, page) in pages.iter().enumerate() {
        let order = (idx + 1) as i32;
        // Uma folha desenhada no RustSimu (`cade_scale`) é regerada por inteiro: a atualização no
        // lugar é só para esquemas do QElectroTech, cujas coordenadas não têm escala.
        let matched_diag = page
            .origin_index
            .and_then(|orig_i| proj.diagrams.get(orig_i))
            .filter(|diag| !diag.raw_attributes.contains_key("cade_scale"));
        if let Some(existing_diag) = matched_diag {
            let mut diag = existing_diag.clone();
            diag.order = order;
            update_diagram_from_document(&mut diag, &page.doc);
            if !page.name.is_empty() {
                diag.title = page.name.clone();
            }
            new_diagrams.push(diag);
        } else {
            let diagram = document_to_diagram(&page.doc, &page.name, order, &filename);
            new_diagrams.push(diagram);
        }
    }
    proj.diagrams = new_diagrams;
    proj.parts = parts.clone();
    put_parts_in_elements(&mut proj, pages, parts);
    proj.active_diagram_index = active_page_index.min(pages.len().saturating_sub(1));

    save_qet_file(path, &proj)
}

/// Exporta um documento `SchematicDocument` simples como um arquivo `.qet` válido.
pub fn export_doc_to_qet(doc: &SchematicDocument, path: &Path) -> Result<(), Failure> {
    let page = crate::model::ProjectPage::new(1, doc.title_block.title.clone(), doc.clone());
    export_pages_to_qet(&[page], 0, path, None, &Default::default())
}
