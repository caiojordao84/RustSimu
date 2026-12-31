//! Abrir e gravar um projeto, em qualquer dos formatos.

use crate::base::disk as fs;
use std::path::Path;

use crate::base::paths::atomic_write;
use crate::files::{cad, qet};
use crate::model::{ProjectDocument, ProjectPage, SchematicDocument, SchematicItem};
use crate::text::failure::Failure;

/// Salva um documento em `.cad`, `.json`, `.toml` ou `.qet` com base na extensão (`.ct` só se lê).
pub fn save_document(path: &Path, doc: &SchematicDocument) -> Result<(), Failure> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("json")
        .to_ascii_lowercase();

    if ext == "qet" {
        return qet::export_doc_to_qet(doc, path);
    }
    if ext == "ct" {
        return Err(crate::failure!(
            "O RustSimu lê arquivos .ct do FluidSIM, mas não os grava: escolha .json, .toml, .qet ou .cad."
        ));
    }

    // Os símbolos das bibliotecas vão na tabela do projeto: uma folha solta não os levava.
    if ext != "cad" && doc.items.iter().any(|i| i.library.is_some()) {
        let page = ProjectPage::new(1, doc.title_block.title.clone(), doc.clone());
        return save_project(path, &[page], 0);
    }

    let content: Vec<u8> = match ext.as_str() {
        "cad" => cad::serialize_cad_bytes(doc),
        "toml" => toml::to_string_pretty(doc)
            .map_err(|e| crate::failure!("Falha ao gerar o conteúdo TOML: {}"; e))?
            .into_bytes(),
        _ => serde_json::to_string_pretty(doc)
            .map_err(|e| crate::failure!("Falha ao gerar o conteúdo JSON: {}"; e))?
            .into_bytes(),
    };

    atomic_write(path, content)
}

/// Salva um projeto completo (mono ou multipáginas) em arquivo `.json`, `.toml` ou `.qet`.
pub fn save_project(
    path: &Path,
    pages: &[ProjectPage],
    active_page_index: usize,
) -> Result<(), Failure> {
    save_project_with_parts(path, pages, active_page_index, &Default::default())
}

/// Grava o projeto com a lista de peças (`.json`, `.toml` e `.qet`; o `.cad` só leva uma folha).
pub fn save_project_with_parts(
    path: &Path,
    pages: &[ProjectPage],
    active_page_index: usize,
    parts: &crate::model::parts_list::PartsList,
) -> Result<(), Failure> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("json")
        .to_ascii_lowercase();

    if ext == "qet" {
        return qet::export_pages_to_qet(pages, active_page_index, path, None, parts);
    }

    if ext == "cad" || ext == "ct" {
        let active_doc = pages
            .get(active_page_index)
            .map(|p| &p.doc)
            .or_else(|| pages.first().map(|p| &p.doc))
            .ok_or_else(|| crate::failure!("Nenhuma folha disponível para salvar em CAD/CT"))?;
        return save_document(path, active_doc);
    }

    let mut project = ProjectDocument::new(pages.to_vec(), active_page_index);
    project.parts = parts.clone();
    let content = match ext.as_str() {
        "toml" => toml::to_string_pretty(&project)
            .map_err(|e| crate::failure!("Falha ao gerar o conteúdo TOML: {}"; e))?,
        _ => serde_json::to_string_pretty(&project)
            .map_err(|e| crate::failure!("Falha ao gerar o conteúdo JSON: {}"; e))?,
    };

    atomic_write(path, content)
}

/// Carrega um projeto completo (mono ou multipáginas) a partir de `.json`, `.toml`, `.cad`, `.qet` ou `.ct`.
pub fn load_project(path: &Path) -> Result<ProjectDocument, Failure> {
    let bytes =
        fs::read(path).map_err(|e| crate::failure!("Falha ao ler '{}': {}", path.display(); e))?;
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if ext == "ct" {
        return load_ct(path, &bytes);
    }

    // Decodifica bytes com suporte completo a Windows-1252 (CP-1252) e UTF-8
    let text = crate::base::cp1252::decode_cad_bytes(&bytes);
    let mut proj = if ext == "qet" || text.trim_start().starts_with("<project") {
        load_qet(&text)?
    } else if ext == "cad" || text.trim_start().starts_with("CADe_SIMU") {
        single_sheet(path, cad::parse_cad_str(&text)?)
    } else {
        let mut proj = if ext == "toml" {
            load_toml(path, &text)?
        } else {
            load_json(path, &text)?
        };
        migrate_legacy_rustsimu_project(&mut proj);
        proj
    };

    if proj.version > crate::model::CURRENT_PROJECT_VERSION {
        return Err(crate::failure!(
            "Versão do projeto ({}) não suportada por esta versão do RustSimu (máxima suportada: {})",
            proj.version,
            crate::model::CURRENT_PROJECT_VERSION
        ));
    }
    // Peças nossas e fios sempre a 90°.
    for page in &mut proj.pages {
        crate::files::sovereign::normalize(&mut page.doc);
    }
    crate::model::figure::embed_images(&mut proj.pages);
    crate::sim::fluids::mark_held(&mut proj.pages);
    Ok(proj)
}

fn load_ct(path: &Path, bytes: &[u8]) -> Result<ProjectDocument, Failure> {
    let mut doc = crate::files::ct::schematic_from_ct_bytes(bytes)?;
    crate::files::sovereign::normalize(&mut doc);
    // O ficheiro não traz título: fica o nome dele, na legenda e na folha.
    let title = (path.file_stem().and_then(|s| s.to_str())).unwrap_or("FluidSIM");
    doc.title_block.title = title.to_string();
    Ok(ProjectDocument::from_single_document(
        title.to_string(),
        doc,
    ))
}

fn load_qet(text: &str) -> Result<ProjectDocument, Failure> {
    let read = qet::load_qet_from_str(text)?;
    let mut pages = Vec::new();
    for (idx, diagram) in read.diagrams.iter().enumerate() {
        let doc = qet::diagram_to_document(&read, idx);
        let title = if diagram.title.trim().is_empty() {
            format!("Folha {}", idx + 1)
        } else {
            diagram.title.clone()
        };
        pages.push(ProjectPage::with_origin(idx + 1, title, doc, Some(idx)));
    }
    let active = pages.iter().position(|p| !p.doc.items.is_empty());
    let mut proj = ProjectDocument::new(pages, active.unwrap_or(0));
    // Um ficheiro de outro programa não traz a nossa lista de peças: a marca e o modelo
    // vêm nos elementos.
    proj.parts = if read.parts.is_empty() {
        qet::parts_from_elements(&read, &proj.pages)
    } else {
        read.parts
    };
    Ok(proj)
}

/// Um projeto com uma folha, com o título dela ou o nome do ficheiro.
fn single_sheet(path: &Path, doc: SchematicDocument) -> ProjectDocument {
    let mut title = doc.title_block.title.clone();
    if title.trim().is_empty() {
        let name = path.file_stem().and_then(|s| s.to_str());
        title = name.unwrap_or("Esquema").to_string();
    }
    ProjectDocument::from_single_document(title, doc)
}

/// Um projeto em TOML ou, nos ficheiros antigos, uma folha solta.
fn load_toml(path: &Path, text: &str) -> Result<ProjectDocument, Failure> {
    let project_error = match toml::from_str::<ProjectDocument>(text) {
        Ok(proj) => return Ok(proj),
        Err(e) => Failure::toml(&e, text),
    };
    match toml::from_str::<SchematicDocument>(text) {
        Ok(doc) => Ok(single_sheet(path, doc)),
        Err(_) if text.contains("pages") => {
            Err(crate::failure!("Erro ao ler projeto TOML: {}"; project_error))
        }
        Err(e) => Err(crate::failure!(
            "Erro ao ler TOML: {} (tentativa de projeto: {})";
            Failure::toml(&e, text),
            project_error
        )),
    }
}

/// Um projeto em JSON ou, nos ficheiros antigos, uma folha solta.
fn load_json(path: &Path, text: &str) -> Result<ProjectDocument, Failure> {
    let project_error = match serde_json::from_str::<ProjectDocument>(text) {
        Ok(proj) => return Ok(proj),
        Err(e) => e,
    };
    match serde_json::from_str::<SchematicDocument>(text) {
        Ok(doc) => Ok(single_sheet(path, doc)),
        Err(_) if text.contains("\"pages\"") => {
            Err(crate::failure!("Erro ao ler projeto JSON: {}"; project_error))
        }
        Err(e) => Err(crate::failure!(
            "Erro ao ler JSON: {} (tentativa de projeto: {})";
            e,
            project_error
        )),
    }
}

/// Migra `tipo` legados salvos em JSON/TOML do RustSimu antes do alinhamento
/// com os códigos binários nativos do CADe_SIMU (`9014` -> `9003`, gráficos `4/5` -> `10/9`).
/// Limpa também a marca de intermitente que os sinalizadores tinham nas propriedades, com o tempo
/// que ela escrevia no valor: a simulação nunca os usou.
pub fn migrate_legacy_rustsimu_items(items: &mut [SchematicItem]) {
    for item in items {
        if item.tipo == 9014 {
            let tag_up = item.tag.trim().to_ascii_uppercase();
            let desc_low = item.trailing_str.to_ascii_lowercase();
            if tag_up.starts_with('Y')
                || tag_up.starts_with("-Y")
                || desc_low.contains("solenoid")
                || desc_low.contains("solenóide")
                || desc_low.contains("solenoide")
                || desc_low.contains("válvula")
                || desc_low.contains("valvula")
            {
                item.tipo = 9003;
            }
        } else if item.tipo == 5 && !item.trailing_str.trim().is_empty() {
            item.tipo = 9;
        } else if item.tipo == 4 && item.aux_coords[1] != 0 {
            item.tipo = 10;
        } else if item.extra_int1 == 1 && item.is_lamp_or_signaling() {
            item.extra_int1 = 0;
            if item.value.trim().replace(',', ".").parse::<f32>().is_ok() {
                item.value.clear();
            }
        }
    }
}

fn migrate_legacy_rustsimu_project(proj: &mut ProjectDocument) {
    for page in &mut proj.pages {
        migrate_legacy_rustsimu_items(&mut page.doc.items);
        crate::files::grid_migration::reconnect_moved_pins(&mut page.doc);
    }
}
