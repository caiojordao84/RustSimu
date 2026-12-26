//! Uma peça com o desenho com que a folha a mostra.

use std::collections::HashMap;

use super::super::text::escape_xml_attr;
use super::super::to_diagram::{make_qet_uuid, pin_local_dir};
use super::Definition;
use crate::files::qet_drawing::{self, Drawing, SCALE};
use crate::model::SchematicItem;
use crate::text::i18n::AppLanguage;

/// Um texto do elemento, que muda com a informação `info` dele. `place` é o que
/// [`caption_place`] escreveu e o texto que a folha mostra; sem ele, fica ao lado esquerdo da peça.
pub(in crate::files::qet) fn dynamic_text(
    uuid: &str,
    place: Option<&String>,
    line: i32,
    info: &str,
    text: &str,
) -> String {
    let (x, y, points, shown) = match place {
        Some(place) => {
            let mut parts = place.splitn(4, ' ');
            let mut next = || parts.next().filter(|p| !p.is_empty());
            let (Some(x), Some(y), Some(points)) = (next(), next(), next()) else {
                return String::new();
            };
            let shown = next().unwrap_or(text);
            (x.to_string(), y.to_string(), points.to_string(), shown)
        }
        None => (
            "-28".into(),
            (12 * (line + 1)).to_string(),
            (7 - line).to_string(),
            text,
        ),
    };
    // A folha pode juntar-lhe a unidade ou os vínculos: `3` e `3s`, `-VA` e `-VA (-Y1)`.
    let (from, source) = match shown.strip_prefix(text) {
        Some("") => ("ElementInfo", format!("<info_name>{info}</info_name>")),
        Some(rest) => {
            let rest = escape_xml_attr(rest);
            let text = format!("<composite_text>%{{{info}}}{rest}</composite_text>");
            ("CompositeText", text)
        }
        None => ("UserText", String::new()),
    };
    format!(
        "          <dynamic_elmt_text x=\"{x}\" y=\"{y}\" z=\"{}\" rotation=\"0\" font=\"Sans Serif,{points},-1,5,50,0,0,0,0,0\" uuid=\"{uuid}\" frame=\"false\" text_width=\"-1\" keep_visual_rotation=\"true\" Halignment=\"AlignLeft\" Valignment=\"AlignTop\" text_from=\"{from}\">\n            <text>{}</text>\n            {source}\n          </dynamic_elmt_text>\n",
        18 + line,
        escape_xml_attr(shown)
    )
}

/// Um borne de uma peça, na folha e a partir dela.
pub(in crate::files::qet) struct DrawnPin {
    pub(in crate::files::qet) name: String,
    pub(in crate::files::qet) at: (i32, i32),
    pub(in crate::files::qet) side: &'static str,
}

/// Uma peça com o desenho da folha, que é a definição de um elemento.
pub(in crate::files::qet) struct DrawnPart {
    pub(in crate::files::qet) uri: String,
    pub(in crate::files::qet) names: [String; 2],
    origin: (i32, i32),
    pub(in crate::files::qet) drawing: Drawing,
    pub(in crate::files::qet) pins: Vec<DrawnPin>,
}

impl DrawnPart {
    /// `wires` diz para que lado sai o fio ligado a cada ponto da folha.
    pub(in crate::files::qet) fn new(
        item: &SchematicItem,
        cade_tipo: i32,
        wires: &HashMap<(i32, i32), &'static str>,
    ) -> Self {
        let mut item = item.clone();
        item.tipo = cade_tipo;
        let (origin, ori) = ((item.x1, item.y1), item.orientation.rem_euclid(8));
        let drawing = qet_drawing::of(&item);
        let pins = match crate::symbols::symbol_of(&item).cloned() {
            Some(sym) => (sym.world_pins(&item).into_iter())
                .map(|(i, name, at)| DrawnPin {
                    name,
                    at,
                    side: pin_local_dir(&sym, sym.pins[i].conn_pos, ori),
                })
                .collect(),
            None => (crate::sim::graph::item_pin_points(&item).into_iter())
                .enumerate()
                .map(|(i, at)| {
                    let x = (at.0 - origin.0) as f32 * SCALE;
                    let y = (at.1 - origin.1) as f32 * SCALE;
                    DrawnPin {
                        name: item.pins.get(i).cloned().unwrap_or_default(),
                        at,
                        side: match wires.get(&at) {
                            Some(side) => side,
                            None => drawing.area.side(x, y),
                        },
                    }
                })
                .collect(),
        };
        let name = |lang| AppLanguage::part_name(lang, &item);
        let mut out = Self {
            uri: String::new(),
            names: [name(AppLanguage::Pt), name(AppLanguage::En)],
            origin,
            drawing,
            pins,
        };
        // Peças com o mesmo desenho e os mesmos bornes têm a mesma definição.
        let content = make_qet_uuid(&format!("{}{}", out.names[0], out.definition()));
        let content: String = content.chars().filter(|c| c.is_ascii_hexdigit()).collect();
        let turn = match ori {
            0 => String::new(),
            _ => format!("_m{ori}"),
        };
        out.uri = format!("embed://import/cade_native/type_{cade_tipo}{turn}_d{content}.elmt");
        out
    }

    /// A definição do elemento (`<element>` da coleção do projeto).
    pub(in crate::files::qet) fn definition(&self) -> String {
        let mut area = self.drawing.area;
        let mut xml = self.drawing.xml.clone();
        for (i, pin) in self.pins.iter().enumerate() {
            let x = (pin.at.0 - self.origin.0) as f32 * SCALE;
            let y = (pin.at.1 - self.origin.1) as f32 * SCALE;
            area.add(x, y);
            let uuid = make_qet_uuid(&format!("term_{}_pin_{i}", self.uri));
            xml.push_str(&format!(
                "              <terminal uuid=\"{uuid}\" name=\"{}\" x=\"{x}\" y=\"{y}\" orientation=\"{}\" type=\"Generic\"/>\n",
                escape_xml_attr(&pin.name),
                pin.side
            ));
        }
        let ten = |v: f32| ((v / 10.0).ceil() as i32 * 10).max(10);
        let (hx, hy) = (ten(5.0 - area.x0), ten(5.0 - area.y0));
        let (w, h) = (hx + ten(area.x1 + 5.0), hy + ten(area.y1 + 5.0));
        let [pt, en] = &self.names;
        Definition {
            uri: &self.uri,
            link: "simple",
            size: [w, h, hx, hy],
            names: [pt, en],
            drawing: &xml,
        }
        .xml()
    }
}
