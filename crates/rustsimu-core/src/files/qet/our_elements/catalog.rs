//! Uma peça do catálogo, pelos comandos com que ela se desenha.

use super::super::text::escape_xml_attr;
use super::super::to_diagram::{make_qet_uuid, pin_local_dir};
use super::{frame, node_definition, Definition};
use crate::model::{transform_offset, transform_offset_f32};
use crate::symbols::{find_symbol, parse_vector_cmd, VectorPrimitive};

const STYLE: &str = "style=\"line-style:normal;line-weight:normal;filling:none;color:black\"";

/// O desenho a crescer, com a área que ocupa à volta da âncora.
struct Sketch {
    xml: String,
    /// A orientação com que a peça se desenha.
    turned: i32,
    area: [i32; 4],
}

impl Sketch {
    /// O mesmo ponto depois de rodar ou espelhar a peça.
    fn at(&self, x: i32, y: i32) -> (i32, i32) {
        transform_offset(x, y, self.turned)
    }

    fn cover(&mut self, (x, y): (i32, i32)) {
        let [x0, y0, x1, y1] = self.area;
        self.area = [x0.min(x), y0.min(y), x1.max(x), y1.max(y)];
    }

    fn cover_exact(&mut self, (x, y): (f32, f32)) {
        self.cover((x.floor() as i32, y.floor() as i32));
        self.cover((x.ceil() as i32, y.ceil() as i32));
    }

    fn element(&mut self, xml: &str) {
        self.xml.push_str("              ");
        self.xml.push_str(xml);
        self.xml.push('\n');
    }

    fn add(&mut self, prim: VectorPrimitive) {
        match prim {
            VectorPrimitive::Line { x1, y1, x2, y2 } => {
                let (from, to) = (self.at(x1, y1), self.at(x2, y2));
                self.cover(from);
                self.cover(to);
                let ((x1, y1), (x2, y2)) = (from, to);
                self.element(&format!(
                    "<line x1=\"{x1}\" y1=\"{y1}\" x2=\"{x2}\" y2=\"{y2}\" end1=\"none\" end2=\"none\" length1=\"1.5\" length2=\"1.5\" {STYLE} antialias=\"false\"/>"
                ));
            }
            VectorPrimitive::Ellipse { x1, y1, x2, y2 } => {
                let ((x1, y1), (x2, y2)) = (self.at(x1, y1), self.at(x2, y2));
                let (x, y) = (x1.min(x2), y1.min(y2));
                let (w, h) = ((x2 - x1).abs().max(1), (y2 - y1).abs().max(1));
                self.cover((x, y));
                self.cover((x + w, y + h));
                self.element(&if w == h {
                    format!("<circle x=\"{x}\" y=\"{y}\" diameter=\"{w}\" {STYLE} antialias=\"true\"/>")
                } else {
                    format!("<ellipse x=\"{x}\" y=\"{y}\" width=\"{w}\" height=\"{h}\" {STYLE} antialias=\"true\"/>")
                });
            }
            VectorPrimitive::Arc {
                x1,
                y1,
                x2,
                y2,
                x3,
                y3,
                x4,
                y4,
            } => self.add_arc([x1, y1, x2, y2, x3, y3, x4, y4]),
            VectorPrimitive::Polygon { pts } => {
                let mut points = String::new();
                for (i, (x, y)) in (1..).zip(pts) {
                    let (x, y) = self.at(x, y);
                    self.cover((x, y));
                    points.push_str(&format!(" x{i}=\"{x}\" y{i}=\"{y}\""));
                }
                self.element(&format!(
                    "<polygon{points} closed=\"true\" {STYLE} antialias=\"true\"/>"
                ));
            }
            VectorPrimitive::Text { x, y, text } => {
                let (x, y) = self.at(x, y);
                self.cover((x, y - 8));
                self.cover((x + 20, y + 8));
                self.element(&format!(
                    "<text x=\"{x}\" y=\"{y}\" text=\"{}\" font=\"Sans Serif,5,-1,5,50,0,0,0,0,0\" rotation=\"0\" color=\"#000000\"/>",
                    escape_xml_attr(&text)
                ));
            }
        }
    }

    /// Um arco; numa peça rodada ou espelhada, uma linha de 12 troços.
    fn add_arc(&mut self, [x1, y1, x2, y2, x3, y3, x4, y4]: [i32; 8]) {
        let arc = VectorPrimitive::arc_geometry(x1, y1, x2, y2, x3, y3, x4, y4);
        if self.turned == 0 {
            let (rx, ry) = ((arc.rx * 5.0).max(1.0), (arc.ry * 5.0).max(1.0));
            let (x, y) = (arc.cx * 5.0 - rx, arc.cy * 5.0 - ry);
            let (w, h) = (rx * 2.0, ry * 2.0);
            self.cover_exact((x, y));
            self.cover_exact((x + w, y + h));
            let start = -arc.start_angle.to_degrees();
            let angle = arc.sweep_angle.to_degrees();
            self.element(&format!(
                "<arc x=\"{x:.1}\" y=\"{y:.1}\" width=\"{w:.1}\" height=\"{h:.1}\" start=\"{start:.1}\" angle=\"{angle:.1}\" {STYLE} antialias=\"true\"/>"
            ));
            return;
        }
        let steps = 12;
        let mut points = String::new();
        for step in 0..=steps {
            let turn = arc.start_angle - arc.sweep_angle * (step as f32 / steps as f32);
            let x = (arc.cx + arc.rx * turn.cos()) * 5.0;
            let y = (arc.cy + arc.ry * turn.sin()) * 5.0;
            let (x, y) = transform_offset_f32(x, y, self.turned);
            self.cover_exact((x, y));
            let i = step + 1;
            points.push_str(&format!(" x{i}=\"{x:.1}\" y{i}=\"{y:.1}\""));
        }
        self.element(&format!(
            "<polygon{points} closed=\"false\" {STYLE} antialias=\"true\"/>"
        ));
    }
}

/// A definição da peça `tipo`, desenhada com a orientação `turned`.
pub(super) fn definition(tipo: i32, turned: i32, uri: &str) -> String {
    let Some(sym) = find_symbol(tipo) else {
        return node_definition(uri, true);
    };
    let mut sketch = Sketch {
        xml: String::new(),
        turned,
        area: [0; 4],
    };
    let (x0, y0, x1, y1) = sym.bounds;
    sketch.cover(sketch.at(x0, y0));
    sketch.cover(sketch.at(x1, y1));
    for prim in sym.idle_cmds.iter().filter_map(|cmd| parse_vector_cmd(cmd)) {
        sketch.add(prim);
    }
    for (idx, pin) in sym.pins.iter().enumerate() {
        let label = sym.label_offset(idx);
        let (x, y) = sketch.at(pin.conn_pos.0 * 5, pin.conn_pos.1 * 5);
        let (lx, ly) = sketch.at(label.0 * 5, label.1 * 5);
        sketch.cover((x, y));
        sketch.cover((lx, ly - 6));
        sketch.cover((lx + 10, ly + 6));
        let name = escape_xml_attr(pin.default_label);
        if !name.is_empty() {
            sketch.element(&format!(
                "<text x=\"{lx}\" y=\"{ly}\" text=\"{name}\" font=\"Sans Serif,4,-1,5,25,0,0,0,0,0\" rotation=\"0\" color=\"#000000\"/>"
            ));
        }
        let side = pin_local_dir(&sym, pin.conn_pos, turned);
        let uuid = make_qet_uuid(&format!("term_{uri}_pin_{}", pin.index));
        sketch.element(&format!(
            "<terminal uuid=\"{uuid}\" name=\"{name}\" x=\"{x}\" y=\"{y}\" orientation=\"{side}\" type=\"Generic\"/>"
        ));
    }

    let [x0, y0, _, y1] = sketch.area;
    let (x, y) = (x0 - 24, (y0 + y1) / 2 - 4);
    let uuid = make_qet_uuid(&format!("dyn_def_{uri}_label"));
    sketch.element(&format!(
        "<dynamic_text x=\"{x}\" y=\"{y}\" z=\"18\" rotation=\"0\" font=\"Sans Serif,7,-1,5,50,0,0,0,0,0\" uuid=\"{uuid}\" frame=\"false\" text_width=\"-1\" keep_visual_rotation=\"true\" Halignment=\"AlignLeft\" Valignment=\"AlignTop\" text_from=\"ElementInfo\">"
    ));
    sketch.element("  <text></text>");
    sketch.element("  <info_name>label</info_name>");
    sketch.element("</dynamic_text>");

    let concept = crate::symbols::dictionary::global_concept_dictionary().get_by_cade_tipo(tipo);
    Definition {
        uri,
        link: "simple",
        size: frame(sketch.area, 15),
        names: match concept {
            Some(concept) => [&concept.name_pt, &concept.name_en],
            None => [sym.name, sym.short_label],
        },
        drawing: &sketch.xml,
    }
    .xml()
}
