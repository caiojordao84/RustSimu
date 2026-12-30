//! Ler um `.qet`: o projeto, as folhas e a coleção que ele traz.

mod diagram;

use crate::base::disk as fs;
use std::collections::HashMap;
use std::path::Path;

use super::attributes::{
    PAGES_PROPERTY, PARTS_PROPERTY, SYMBOLS_PROPERTY, TEMPLATE, TITLE_BLOCKS_PROPERTY,
};
use super::definitions::parse_definition_node;
use super::{PageData, QetDefinition, QetProject};
use crate::symbols::svg_symbol::register_parsed_svg;
use crate::text::failure::Failure;

/// Carrega um projeto QET a partir de uma string XML.
pub fn load_qet_from_str(xml: &str) -> Result<QetProject, Failure> {
    let doc = roxmltree::Document::parse(xml)
        .map_err(|e| crate::failure!("Falha ao interpretar o arquivo do QElectroTech: {}"; e))?;

    let root = doc.root_element();
    if root.tag_name().name() != "project" {
        return Err(crate::failure!(
            "O arquivo não tem o elemento raiz <project> do QElectroTech"
        ));
    }

    let mut project = QetProject {
        title: root.attribute("title").unwrap_or("Projeto QET").to_string(),
        version: root.attribute("version").unwrap_or("0.100.0").to_string(),
        ..Default::default()
    };

    let mut pages: Vec<PageData> = Vec::new();
    // 1. Processa a coleção de elementos embutidos (<collection>)
    for child in root.children() {
        if child.is_element() {
            match child.tag_name().name() {
                "collection" => {
                    let mut defs = HashMap::new();
                    let mut term_map = HashMap::new();
                    scan_collection_node(&child, "", &mut defs, &mut term_map);
                    project.element_definitions = defs;
                    project.terminal_coords = term_map;
                }
                "diagram" => {
                    project.diagrams.push(diagram::read(&child));
                }
                "properties" => {
                    if let Some(parts) = property(&child, PARTS_PROPERTY) {
                        project.parts = parts;
                    }
                    project.symbols = property(&child, SYMBOLS_PROPERTY).unwrap_or_default();
                    let ours = property(&child, TITLE_BLOCKS_PROPERTY);
                    project.title_blocks = ours.unwrap_or_default();
                    pages = property(&child, PAGES_PROPERTY).unwrap_or(pages);
                }
                _ => {}
            }
        }
    }

    let templates = root
        .children()
        .filter(|c| c.has_tag_name("titleblocktemplates"))
        .flat_map(|c| c.children().filter(|t| t.has_tag_name(TEMPLATE)));
    for node in templates {
        let name = node.attribute("name").unwrap_or("").to_string();
        // Os nossos já vieram com as medidas certas.
        if !project.title_blocks.iter().any(|t| t.name == name) {
            let read = crate::sheet::title_block::from_node(node);
            project.title_blocks.extend(read);
            let raw = xml[node.range()].to_string();
            project.raw_title_blocks.push((name, raw));
        }
    }

    // Se o XML tiver coleção embutida como texto, preserva para gravação
    if let Some(coll_node) = root
        .children()
        .find(|c| c.tag_name().name() == "collection")
    {
        let coll_range = coll_node.range();
        project.raw_collection = Some(xml[coll_range].to_string());
    }

    // Ordena diagramas pela ordem numérica
    project.diagrams.sort_by_key(|d| d.order);
    for diagram in &mut project.diagrams {
        // As versões que não gravam o identificador da folha conservam-lhe a ordem e o nome.
        let same = |p: &PageData| match diagram.uuid.is_empty() {
            true => p.order == diagram.order && p.name == diagram.title,
            false => p.uuid == diagram.uuid,
        };
        if let Some(at) = pages.iter().position(same) {
            diagram.restore(pages.remove(at));
        }
    }

    Ok(project)
}

/// Uma das nossas propriedades do projeto.
fn property<T: serde::de::DeserializeOwned>(properties: &roxmltree::Node, name: &str) -> Option<T> {
    properties
        .children()
        .filter(|p| p.attribute("name") == Some(name))
        .find_map(|p| serde_json::from_str(p.text()?).ok())
}

/// Varre recursivamente nós `<category>` e `<element>` em `<collection>`.
fn scan_collection_node<'a>(
    node: &roxmltree::Node<'a, 'a>,
    cat_path: &str,
    defs: &mut HashMap<String, QetDefinition>,
    term_map: &mut HashMap<(String, String), (f32, f32)>,
) {
    for child in node.children() {
        if !child.is_element() {
            continue;
        }

        match child.tag_name().name() {
            "category" => {
                let name = child.attribute("name").unwrap_or("");
                let next_path = if cat_path.is_empty() {
                    name.to_string()
                } else {
                    format!("{cat_path}/{name}")
                };
                scan_collection_node(&child, &next_path, defs, term_map);
            }
            "element" => {
                let el_name = child.attribute("name").unwrap_or("");
                let full_uri = format!("embed://{cat_path}/{el_name}");

                if let Some(def_node) = child
                    .children()
                    .find(|c| c.tag_name().name() == "definition")
                {
                    let (definition, parsed_symbol) = parse_definition_node(&def_node, el_name);

                    // Registra terminais
                    for t in &definition.terminals {
                        term_map.insert((full_uri.clone(), t.uuid.clone()), (t.x, t.y));
                        term_map.insert((el_name.to_string(), t.uuid.clone()), (t.x, t.y));
                    }

                    // Registra símbolo no cache de renderização SVG do CADe
                    register_parsed_svg(&full_uri, parsed_symbol.clone());
                    register_parsed_svg(el_name, parsed_symbol);

                    defs.insert(full_uri.clone(), definition.clone());
                    defs.insert(el_name.to_string(), definition);
                }
            }
            _ => {}
        }
    }
}

/// Carrega um arquivo .qet do disco.
pub fn load_qet_file(path: &Path) -> Result<QetProject, Failure> {
    let bytes =
        fs::read(path).map_err(|e| crate::failure!("Falha ao ler '{}': {}", path.display(); e))?;
    let text = String::from_utf8(bytes)
        .map_err(|e| crate::failure!("Falha ao ler '{}': {}", path.display(); e))?;
    load_qet_from_str(&text)
}

/// Ligações de uma folha com uma ponta num elemento que não existe (não são importadas).
pub fn dangling_conductors(project: &QetProject) -> usize {
    project
        .diagrams
        .iter()
        .map(|d| {
            let uuids: std::collections::HashSet<&str> =
                d.elements.iter().map(|e| e.uuid.as_str()).collect();
            d.conductors
                .iter()
                .filter(|c| {
                    !uuids.contains(c.element1.as_str()) || !uuids.contains(c.element2.as_str())
                })
                .count()
        })
        .sum()
}
