//! De uma folha do `.qet` para a nossa.

mod header;
mod parts;
mod texts;
mod wires;

use std::collections::{HashMap, HashSet};
use std::str::FromStr;

use super::attributes::TEMPLATE;
use super::{QetDiagram, QetProject};
use crate::model::title_block::Link;
use crate::model::SchematicDocument;

pub fn diagram_to_document(project: &QetProject, diagram_idx: usize) -> SchematicDocument {
    let Some(diag) = project.diagrams.get(diagram_idx) else {
        return SchematicDocument::default();
    };
    let mut page = PageReader::new(project, diag);
    page.read_header();
    page.read_elements();

    crate::library::libraries::link([&mut page.doc], &project.symbols);
    let template = diag.raw_attributes.get(TEMPLATE);
    if let Some(name) = template.filter(|name| !name.is_empty()) {
        page.doc.title_block.design = Some(Link::unresolved(name));
    }
    crate::model::title_block::link([&mut page.doc], &project.title_blocks);
    let place = &mut page.doc.place;
    (place.number, place.total) = (diagram_idx + 1, project.diagrams.len());
    place.name.clone_from(&diag.title);

    page.read_wires();
    page.read_texts();
    page.read_images();

    let (ours, mut doc) = (page.ours, page.doc);
    if ours {
        doc.pin_grid_version = number(&diag.raw_attributes, "cade_pin_grid").unwrap_or(0);
        crate::files::grid_migration::reconnect_moved_pins(&mut doc);
    }
    // As peças do QElectroTech com equivalente nosso passam a ser as nossas.
    crate::files::sovereign::normalize(&mut doc);
    doc
}

/// Uma folha do `.qet` a passar para a nossa.
struct PageReader<'a> {
    project: &'a QetProject,
    diag: &'a QetDiagram,
    /// A folha foi gravada por nós, a 5 pontos por unidade.
    ours: bool,
    /// Pontos do ficheiro por unidade da folha.
    scale: f32,
    doc: SchematicDocument,
    next_id: i32,
    /// Uma peça copiada no outro programa traz o número da original.
    taken: HashSet<i32>,
}

/// Um atributo que é um número.
fn number<T: FromStr>(attributes: &HashMap<String, String>, name: &str) -> Option<T> {
    attributes.get(name)?.parse().ok()
}

impl<'a> PageReader<'a> {
    fn new(project: &'a QetProject, diag: &'a QetDiagram) -> Self {
        let ours = match diag.raw_attributes.get("cade_scale") {
            Some(scale) => scale == "5",
            None => (diag.elements.iter()).any(|e| e.element_type.contains("cade_native/type_")),
        };
        let elements = diag.elements.iter().map(|e| &e.raw_attributes);
        let conductors = diag.conductors.iter().map(|c| &c.raw_attributes);
        let last_id = elements
            .chain(conductors)
            .filter_map(|attributes| number::<i32>(attributes, "cade_id"))
            .max()
            .unwrap_or(0);
        Self {
            project,
            diag,
            ours,
            scale: if ours { 5.0 } else { 1.0 },
            doc: SchematicDocument::default(),
            next_id: last_id + 1,
            taken: HashSet::new(),
        }
    }

    fn new_id(&mut self) -> i32 {
        self.next_id += 1;
        self.next_id - 1
    }

    /// O número que a peça já tinha, se outra não o tiver, ou um novo.
    fn own_id(&mut self, attributes: &HashMap<String, String>) -> i32 {
        match number(attributes, "cade_id") {
            Some(id) if self.taken.insert(id) => id,
            _ => self.new_id(),
        }
    }

    /// Um ponto do ficheiro na nossa folha.
    fn to_sheet(&self, x: f32, y: f32) -> (i32, i32) {
        let [x, y] = [x, y].map(|v| (v / self.scale).round() as i32);
        (x, y)
    }
}
