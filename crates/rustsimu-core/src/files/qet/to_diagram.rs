//! Da nossa folha para a do `.qet`.

mod geometry;
mod graphics;
mod images;
mod parts;
mod update;
mod wires;

use std::collections::{HashMap, HashSet};

use super::attributes::{write_group, TEXT_POINTS};
use super::text::to_qet_date;
use super::{PageData, QetDiagram};
use crate::files::qet_drawing::POINTS;
use crate::model::page::is_native;
use crate::model::SchematicDocument;
use geometry::wire_endpoint_dirs;

pub(super) use geometry::pin_local_dir;
pub(super) use images::{read_file, written_size, TEXT_BOX};
pub use update::update_diagram_from_document;

/// Um ponto da folha.
type Point = (i32, i32);

/// O elemento de um nó à vista, onde se juntam fios, e o de um canto.
const JUNCTION: &str = "embed://import/cade_native/junction.elmt";
const CORNER: &str = "embed://import/cade_native/corner.elmt";

/// Converte um `SchematicDocument` em uma página `QetDiagram` com terminais, junções e condutores conectados.
pub fn document_to_diagram(
    doc: &SchematicDocument,
    page_name: &str,
    order: i32,
    filename: &str,
) -> QetDiagram {
    let foreign_scale = is_native(doc)
        || doc.items.iter().any(|i| {
            i.tipo == 20000
                && i.qet_type
                    .as_deref()
                    .is_some_and(|t| t.contains("://") && !t.contains("cade_native/"))
        });
    let mut page = PageWriter {
        doc,
        order,
        foreign_scale,
        scale: if foreign_scale { 1.0 } else { 5.0 },
        ends: WireEnds::of(doc),
        pins: HashMap::new(),
        diagram: QetDiagram::default(),
    };
    page.diagram = page.header(page_name, filename);
    // As peças vêm primeiro: os fios ligam-se aos bornes delas.
    for item in &doc.items {
        let blank = item.tipo == 20000
            && item.tag == "XXX"
            && item.trailing_str.is_empty()
            && item.qet_type.is_none();
        if item.is_wire() || item.is_junction() || blank {
            continue;
        }
        if item.tipo == 8 {
            page.add_text(item);
        } else if let Some(image) = images::of(item, page.scale) {
            page.diagram.images.push(image);
        } else if item.is_graphic_object() {
            page.add_graphic(item);
        } else {
            page.add_part(item);
        }
    }
    page.add_wires();
    page.diagram
}

/// Um borne de uma peça já escrita.
struct PinEnd {
    element: String,
    terminal: String,
    /// Para que lado sai o fio.
    side: &'static str,
}

/// Onde acabam os fios da folha e onde se juntam.
struct WireEnds {
    /// Os nós que o utilizador pôs.
    junctions: HashSet<Point>,
    /// Quantos fios acabam em cada ponto.
    degree: HashMap<Point, usize>,
    segments: Vec<(i32, i32, i32, i32)>,
    /// O lado para onde sai o fio de cada ponto.
    sides: HashMap<Point, &'static str>,
}

impl WireEnds {
    fn of(doc: &SchematicDocument) -> Self {
        let mut ends = Self {
            junctions: HashSet::new(),
            degree: HashMap::new(),
            segments: Vec::new(),
            sides: HashMap::new(),
        };
        for item in &doc.items {
            let (from, to) = ((item.x1, item.y1), (item.x2, item.y2));
            if item.is_junction() {
                ends.junctions.insert(from);
            } else if item.is_wire() && from != to {
                let sides = wire_endpoint_dirs(from, to);
                ends.segments.push((from.0, from.1, to.0, to.1));
                for (at, side) in [(from, sides.0), (to, sides.1)] {
                    *ends.degree.entry(at).or_insert(0) += 1;
                    ends.sides.insert(at, side);
                }
            }
        }
        ends
    }

    fn degree(&self, at: Point) -> usize {
        self.degree.get(&at).copied().unwrap_or(0)
    }
}

/// Uma folha a passar para `.qet`.
struct PageWriter<'a> {
    doc: &'a SchematicDocument,
    order: i32,
    /// A folha já está nas medidas do QElectroTech, e não nas nossas.
    foreign_scale: bool,
    scale: f32,
    ends: WireEnds,
    /// Os bornes das peças, pelo sítio na folha.
    pins: HashMap<Point, Vec<PinEnd>>,
    diagram: QetDiagram,
}

impl PageWriter<'_> {
    /// A folha ainda sem peças, com o tamanho que as leva.
    fn header(&self, page_name: &str, filename: &str) -> QetDiagram {
        let (doc, order) = (self.doc, self.order);
        let (cols, colsize, rows, rowsize, height, width) = if self.foreign_scale {
            (6, 170.0, 8, 80.0, 660.0, 1020.0)
        } else {
            let (colsize, rowsize) = (180.0f32, 120.0f32);
            let (mut right, mut bottom) = (300i32, 220i32);
            for item in &doc.items {
                right = right.max(item.x1).max(item.x2);
                bottom = bottom.max(item.y1).max(item.y2);
            }
            let count = |end: i32, size: f32| {
                let count = ((end as f32 * self.scale + 160.0) / size).ceil();
                count.clamp(8.0, 24.0) as i32
            };
            let (cols, rows) = (count(right, colsize), count(bottom, rowsize));
            let (height, width) = (rows as f32 * rowsize, cols as f32 * colsize);
            (cols, colsize, rows, rowsize, height, width)
        };

        let block = &doc.title_block;
        let mut raw_attributes = HashMap::new();
        write_group(&mut raw_attributes, block);
        if !self.foreign_scale {
            let mut put = |name: &str, value: String| raw_attributes.insert(name.into(), value);
            put("cade_scale", "5".to_string());
            put("cade_pin_grid", doc.pin_grid_version.to_string());
            if !block.entity.is_empty() {
                put("cade_entity", block.entity.clone());
            }
            put(TEXT_POINTS, POINTS.to_string());
        }
        QetDiagram {
            order,
            title: if !page_name.is_empty() {
                page_name.to_string()
            } else if !block.title.is_empty() {
                block.title.clone()
            } else {
                format!("Folha {order}")
            },
            author: block.drawn_by.clone(),
            date: to_qet_date(&block.drawn_date),
            filename: filename.to_string(),
            uuid: make_qet_uuid(&format!("diag_{order}_{page_name}")),
            custom: block.extra.clone(),
            data: (!self.foreign_scale).then(|| PageData {
                settings: doc.settings.clone(),
                title_block: block.clone(),
                ..Default::default()
            }),
            rows,
            cols,
            rowsize,
            colsize,
            height,
            width,
            raw_attributes,
            ..Default::default()
        }
    }
}

/// Gera um UUID v4 determinístico válido para o QElectroTech (`{xxxxxxxx-xxxx-4xxx-8xxx-xxxxxxxxxxxx}`).
pub fn make_qet_uuid(seed: &str) -> String {
    let mut h1: u64 = 0xcbf29ce484222325;
    let mut h2: u64 = 0x84222325cbf29ce4;
    for (i, b) in seed.as_bytes().iter().enumerate() {
        h1 ^= (*b as u64).wrapping_add(i as u64);
        h1 = h1.wrapping_mul(0x100000001b3);
        h2 ^= (*b as u64).wrapping_mul((i as u64).wrapping_add(0x9e3779b9));
        h2 = h2.rotate_left(13).wrapping_mul(0x100000001b3);
    }
    let a = (h1 >> 32) as u32;
    let b = ((h1 >> 16) & 0xFFFF) as u16;
    let c = ((h1 & 0x0FFF) as u16) | 0x4000;
    let d = (((h2 >> 48) & 0x3FFF) as u16) | 0x8000;
    let e = h2 & 0x0000_FFFF_FFFF_FFFF;
    format!("{{{a:08x}-{b:04x}-{c:04x}-{d:04x}-{e:012x}}}")
}

pub(super) fn parse_cade_native_elmt_uri(uri: &str) -> Option<(i32, i32)> {
    let name = uri.rsplit('/').next()?;
    let stem = name.strip_suffix(".elmt").unwrap_or(name);
    let rest = stem.strip_prefix("type_")?;
    // O que vem a seguir distingue desenhos da mesma peça.
    let rest = rest.split_once("_d").map_or(rest, |(rest, _)| rest);
    if let Some((tipo_s, m_s)) = rest.split_once("_m") {
        let tipo = tipo_s.parse::<i32>().ok()?;
        let m_ori = m_s.parse::<i32>().ok()?;
        Some((tipo, m_ori))
    } else {
        let tipo = rest.parse::<i32>().ok()?;
        Some((tipo, 0))
    }
}
