//! Os fios, ligados aos bornes das peças ou a nós e cantos.

use std::collections::hash_map::{Entry, HashMap};

use super::super::attributes::{common_attributes, strokes, wire_attributes, wire_num, STROKES};
use super::super::text::format_hex_color;
use super::super::{QetConductor, QetConductorSegment, QetElementInstance};
use super::geometry::{is_axis_compatible, point_lies_on_any_wire_interior, wire_endpoint_dirs};
use super::{make_qet_uuid, PageWriter, Point, CORNER, JUNCTION};
use crate::files::qet_drawing::POINTS;
use crate::model::SchematicItem;
use crate::sheet::sheet_view::{SheetTokens, SheetView};

/// Os nós já escritos: o elemento e o tipo dele, pelo sítio.
type Nodes = HashMap<Point, (String, &'static str)>;

impl PageWriter<'_> {
    pub(super) fn add_wires(&mut self) {
        let (none, colors) = (Default::default(), Default::default());
        let mut sheet = SheetView::new(self.doc, &none, &colors);
        sheet.is_dark = false;
        sheet.tokens = SheetTokens::light();

        let mut nodes = Nodes::new();
        for item in &self.doc.items {
            if item.is_wire() && (item.x1, item.y1) != (item.x2, item.y2) {
                self.add_wire(item, &sheet, &mut nodes);
            }
        }

        // Os nós postos sobre bornes ou no meio de um fio, que ainda não foram escritos.
        // Ordem fixa: o mesmo projeto deve gravar sempre o mesmo arquivo.
        let mut left: Vec<Point> = (self.ends.junctions.iter().copied())
            .filter(|at| !nodes.contains_key(at))
            .collect();
        left.sort_unstable();
        for (x, y) in left {
            let uuid = make_qet_uuid(&format!("diag_{}_expjunc_{x}_{y}", self.order));
            self.push_node(uuid, JUNCTION, (x, y), true, 6);
        }
    }

    fn add_wire(&mut self, item: &SchematicItem, sheet: &SheetView, nodes: &mut Nodes) {
        let (from, to) = ((item.x1, item.y1), (item.x2, item.y2));
        let (from_side, to_side) = wire_endpoint_dirs(from, to);
        let (element1, terminal1) = self.terminal_at(from, from_side, nodes);
        let (element2, terminal2) = self.terminal_at(to, to_side, nodes);

        // Um fio direito não precisa de caminho, a não ser que o borne aponte para outro lado.
        let turned = |at: Point, side: &str| {
            (self.pins.get(&at)).is_some_and(|pins| pins.iter().all(|pin| pin.side != side))
        };
        let explicit = !self.foreign_scale && (turned(from, from_side) || turned(to, to_side));
        let (across, down) = (to.0 - from.0, to.1 - from.1);
        let segments = if (across != 0 && down != 0) || explicit {
            segments(across, down, self.scale)
        } else {
            Vec::new()
        };

        let mut attributes = wire_attributes(item);
        attributes.insert("cade_id".to_string(), item.id.to_string());
        attributes.insert("cade_tipo".to_string(), item.tipo.to_string());
        attributes.extend(common_attributes(item));
        for (name, value) in STROKES.iter().zip(strokes(&mut item.clone())) {
            if *value != 0 {
                attributes.insert(name.to_string(), value.to_string());
            }
        }
        let color = if self.foreign_scale {
            if matches!(item.tipo, 4002 | 4010 | 4012 | 4013) {
                attributes.insert("style".to_string(), "line-style: dashed;".to_string());
            }
            default_wire_color(item)
        } else {
            Some(self.wire_looks(item, sheet, &mut attributes))
        };
        self.diagram.conductors.push(QetConductor {
            element1,
            terminal1,
            element2,
            terminal2,
            color,
            num: wire_num(item),
            formula: wire_num(item),
            segments,
            raw_attributes: attributes,
        });
    }

    /// As cores e a grossura com que a folha mostra o fio, e os cabos em que ele vai.
    fn wire_looks(
        &self,
        item: &SchematicItem,
        sheet: &SheetView,
        attributes: &mut HashMap<String, String>,
    ) -> String {
        let paint = sheet.wire_paint(item);
        if let Some(stripe) = paint.stripe {
            attributes.insert("bicolor".into(), "true".into());
            attributes.insert("color2".into(), format!("#{:06x}", stripe.hex()));
            attributes.insert("dash-size".into(), "4".into());
        }
        let points = crate::project::numbering::LABEL_TEXT * POINTS;
        attributes.insert("numsize".into(), (points.round() as i32).to_string());
        let names: Vec<&str> = (self.doc.items.iter())
            .filter(|c| c.is_cable() && crate::project::cables::crossing(c, item).is_some())
            .map(|c| c.tag.as_str())
            .collect();
        if !names.is_empty() {
            attributes.insert("cable".into(), names.join(", "));
        }
        format!("#{:06x}", paint.color.hex())
    }

    /// O elemento e o borne a que se liga um fio que acaba em `at`: o de uma peça, se o houver
    /// ali, ou um nó, que se cria à primeira vez.
    fn terminal_at(&mut self, at: Point, side: &str, nodes: &mut Nodes) -> (String, String) {
        if let Some(pins) = self.pins.get(&at) {
            // Um borne tem os fios que se quiser: com os segmentos dados, vão direitos a ele.
            let any = !self.foreign_scale || self.ends.degree(at) <= 1;
            let pin = (pins.iter())
                .find(|pin| is_axis_compatible(pin.side, side))
                .or_else(|| pins.first().filter(|_| any));
            if let Some(pin) = pin {
                return (pin.element.clone(), pin.terminal.clone());
            }
        }
        if let Entry::Vacant(node) = nodes.entry(at) {
            let explicit = self.ends.junctions.contains(&at);
            let visible = explicit
                || self.ends.degree(at) >= 3
                || point_lies_on_any_wire_interior(at, &self.ends.segments);
            let uri = if visible { JUNCTION } else { CORNER };
            let uuid = make_qet_uuid(&format!("diag_{}_node_{}_{}", self.order, at.0, at.1));
            self.push_node(uuid.clone(), uri, at, explicit, 5);
            node.insert((uuid, uri));
        }
        let (uuid, uri) = &nodes[&at];
        let terminal = make_qet_uuid(&format!("term_{uri}_dir_{side}"));
        (uuid.clone(), terminal)
    }

    /// Um nó. `explicit` diz se o pôs o utilizador.
    fn push_node(&mut self, uuid: String, uri: &str, (x, y): Point, explicit: bool, z: i32) {
        let ours = explicit.then(|| ("cade_junction".to_string(), "1".to_string()));
        self.diagram.elements.push(QetElementInstance {
            infos: Vec::new(),
            uuid,
            element_type: uri.to_string(),
            x: x as f32 * self.scale,
            y: y as f32 * self.scale,
            orientation: 0,
            z,
            prefix: if explicit { "junction_4001" } else { "" }.to_string(),
            labels: Vec::new(),
            raw_attributes: ours.into_iter().collect(),
        });
    }
}

/// O caminho de um fio: primeiro na horizontal e depois na vertical.
pub(super) fn segments(across: i32, down: i32, scale: f32) -> Vec<QetConductorSegment> {
    [("horizontal", across), ("vertical", down)]
        .into_iter()
        .filter(|(_, length)| *length != 0)
        .map(|(orientation, length)| QetConductorSegment {
            orientation: orientation.to_string(),
            length: length as f32 * scale,
        })
        .collect()
}

pub(super) fn default_wire_color(item: &SchematicItem) -> Option<String> {
    if item.color != 0 {
        return Some(format_hex_color(item.color));
    }
    match item.tipo {
        4009 => Some("#0000ff".to_string()),
        4002 | 4010 => Some("#00aa00".to_string()),
        4003 => Some("#ff0000".to_string()),
        4004 => Some("#000080".to_string()),
        crate::model::SINAL => Some("#6d28d9".to_string()),
        _ => Some("#800000".to_string()),
    }
}
