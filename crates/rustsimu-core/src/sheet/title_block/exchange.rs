//! Os modelos de moldura do QElectroTech (`.titleblock`), para importar e exportar.

use roxmltree::{Document, Node};

use crate::base::encoding::{decode_base64, xml_escape};
use crate::model::title_block::{
    Align, Cell, Logo, Template, VAlign, Width, MAX_LINES, ROW_RANGE, TEXT_RANGE,
};

pub const EXTENSION: &str = "titleblock";

/// Décimos de milímetro por píxel de lá: 1020 píxeis são os 297 mm de uma folha.
const PIXEL: f32 = 2970.0 / 1020.0;
/// E por ponto de letra, a 96 píxeis por polegada.
const POINT: f32 = PIXEL * 96.0 / 72.0;
/// Letra de uma célula que não diz a dela.
const USUAL_POINTS: f32 = 9.0;

/// Os campos de lá e os nossos.
const NAMES: [(&str, &str); 11] = [
    ("title", "titulo"),
    ("projecttitle", "subtitulo"),
    ("author", "autor"),
    ("date", "data"),
    ("filename", "arquivo"),
    ("folio-id", "numero"),
    ("folio-total", "total"),
    ("folio", "folha"),
    ("indexrev", "revisao"),
    ("locmach", "local"),
    ("plant", "funcao"),
];

/// Passa `%title` e `%{title}` aos nossos campos.
fn fields_in(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = rest.find('%') {
        out.push_str(&rest[..at]);
        let after = &rest[at + 1..];
        let braced = after
            .strip_prefix('{')
            .and_then(|s| s.find('}').map(|end| (&s[..end], &s[end + 1..])));
        let (name, left) = braced.unwrap_or_else(|| {
            let end = after
                .find(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '_'))
                .unwrap_or(after.len());
            after.split_at(end)
        });
        if name.is_empty() {
            out.push('%');
        } else {
            let ours = NAMES.iter().find(|(theirs, _)| *theirs == name);
            out.push_str(&format!("{{{}}}", ours.map_or(name, |(_, ours)| ours)));
        }
        rest = left;
    }
    out.push_str(rest);
    out
}

/// O contrário de [`fields_in`]. Os que não existem lá vão como campos do utilizador.
fn fields_out(text: &str) -> String {
    let mut out = String::new();
    for (field, piece) in super::pieces(text) {
        match field {
            true => {
                let theirs = NAMES.iter().find(|(_, ours)| *ours == piece);
                out.push_str(&format!("%{{{}}}", theirs.map_or(piece, |(t, _)| t)));
            }
            false => out.push_str(piece),
        }
    }
    out
}

/// O texto na língua que mais convém a quem usa o programa.
fn translated(node: Node, tag: &str) -> String {
    let Some(holder) = node.children().find(|c| c.has_tag_name(tag)) else {
        return String::new();
    };
    let all: Vec<(&str, &str)> = holder
        .children()
        .filter(|c| c.has_tag_name("translation"))
        .map(|c| (c.attribute("lang").unwrap_or(""), c.text().unwrap_or("")))
        .collect();
    let wanted = ["pt", "pt_BR", "pt_PT", "en", "es", "fr"];
    let found = wanted
        .iter()
        .find_map(|w| all.iter().find(|(lang, _)| lang == w))
        .or(all.first());
    found.map_or("", |(_, text)| text).trim().to_string()
}

fn column(text: &str) -> Option<Width> {
    let text = text.trim();
    let share = |s: &str| {
        let v = s.trim_end_matches('%').trim().parse::<f32>().ok()?;
        Some((v * 10.0).round() as i32)
    };
    if let Some(v) = text.strip_prefix('t') {
        return share(v).map(|v| Width::Share(0).with(v));
    }
    if let Some(v) = text.strip_prefix('r') {
        return share(v).map(|v| Width::Rest(0).with(v));
    }
    let v: f32 = text.trim_end_matches("px").trim().parse().ok()?;
    Some(Width::Mm(0).with((v * PIXEL).round() as i32))
}

/// O mesmo, do elemento `<titleblocktemplate>` de um ficheiro maior.
pub(crate) fn from_node(root: Node) -> Option<Template> {
    let grid = root.children().find(|c| c.has_tag_name("grid"))?;
    let split = |name: &str| {
        let text = grid.attribute(name).unwrap_or("").to_string();
        text.split(';')
            .filter(|s| !s.trim().is_empty())
            .map(str::to_string)
            .collect::<Vec<_>>()
    };
    let columns: Vec<Width> = split("cols").iter().filter_map(|c| column(c)).collect();
    let rows: Vec<i32> = split("rows")
        .iter()
        .filter_map(|r| r.trim().trim_end_matches("px").parse::<f32>().ok())
        .map(|r| ((r * PIXEL).round() as i32).clamp(*ROW_RANGE.start(), *ROW_RANGE.end()))
        .collect();
    if rows.is_empty() || columns.is_empty() || rows.len().max(columns.len()) > MAX_LINES {
        return None;
    }
    let logos: Vec<Logo> = root
        .children()
        .filter(|c| c.has_tag_name("logos"))
        .flat_map(|l| l.children().filter(|c| c.has_tag_name("logo")))
        .filter_map(|l| {
            let name = l.attribute("name")?.to_string();
            let bytes = match l.attribute("storage") {
                Some("xml") => {
                    let svg = l.children().find(Node::is_element)?;
                    svg_text(svg).into_bytes()
                }
                _ => decode_base64(l.text()?)?,
            };
            Logo::of(name, bytes).ok()
        })
        .collect();
    let mut taken = vec![false; rows.len() * columns.len()];
    let mut cells = Vec::new();
    for node in grid.children().filter(Node::is_element) {
        let number = |name: &str| node.attribute(name).and_then(|v| v.parse::<usize>().ok());
        let (Some(row), Some(col)) = (number("row"), number("col")) else {
            continue;
        };
        if row >= rows.len() || col >= columns.len() {
            continue;
        }
        // Lá, `rowspan` conta as linhas a mais.
        let mut tall = (number("rowspan").unwrap_or(0) + 1).min(rows.len() - row);
        let mut wide = (number("colspan").unwrap_or(0) + 1).min(columns.len() - col);
        let free = |tall: usize, wide: usize, taken: &[bool]| {
            (row..row + tall).all(|r| (col..col + wide).all(|c| !taken[r * columns.len() + c]))
        };
        if !free(1, 1, &taken) {
            continue;
        }
        while !free(tall, wide, &taken) {
            if wide > 1 {
                wide -= 1;
            } else {
                tall -= 1;
            }
        }
        let logo = match node.tag_name().name() {
            "logo" => node.attribute("resource").unwrap_or("").to_string(),
            _ => String::new(),
        };
        let shown = node.attribute("displaylabel") != Some("false");
        let points = node
            .attribute("fontsize")
            .and_then(|v| v.parse::<f32>().ok())
            .filter(|v| *v > 0.0)
            .unwrap_or(USUAL_POINTS);
        let cell = Cell {
            row,
            col,
            rows: tall,
            cols: wide,
            label: match shown {
                true => translated(node, "label"),
                false => String::new(),
            },
            text: fields_in(&translated(node, "value")),
            logo: match logos.iter().any(|l| l.name == logo) {
                true => logo,
                false => String::new(),
            },
            size: ((points * POINT).round() as i32).clamp(*TEXT_RANGE.start(), *TEXT_RANGE.end()),
            align: match node.attribute("align") {
                Some("center") => Align::Center,
                Some("right") => Align::Right,
                _ => Align::Left,
            },
            valign: match node.attribute("valign") {
                Some("top") => VAlign::Top,
                Some("bottom") => VAlign::Bottom,
                _ => VAlign::Center,
            },
            bold: false,
            beside: true,
        };
        if cell.is_blank() && tall * wide == 1 {
            continue;
        }
        for r in row..row + tall {
            for c in col..col + wide {
                taken[r * columns.len() + c] = true;
            }
        }
        cells.push(cell);
    }
    let template = Template {
        name: root.attribute("name").unwrap_or("").to_string(),
        columns,
        rows,
        cells,
        logos,
        ..Default::default()
    };
    template.is_sound().then_some(template)
}

/// O SVG de dentro do modelo como ficheiro próprio.
fn svg_text(svg: Node) -> String {
    let range = svg.range();
    let source = &svg.document().input_text()[range];
    match source.contains("xmlns=") {
        true => source.to_string(),
        false => source.replacen("<svg", "<svg xmlns=\"http://www.w3.org/2000/svg\"", 1),
    }
}

/// Lê um `.titleblock`.
pub fn from_titleblock(text: &str) -> Option<Template> {
    let document = Document::parse(text).ok()?;
    let root = document.root_element();
    root.has_tag_name("titleblocktemplate")
        .then(|| from_node(root))
        .flatten()
}

/// Escreve o modelo como `.titleblock`.
pub fn to_titleblock(template: &Template) -> String {
    let columns: String = template
        .columns
        .iter()
        .map(|w| match *w {
            Width::Mm(v) => format!("{}px;", (v as f32 / PIXEL).round().max(1.0)),
            // Lá as percentagens são inteiras.
            Width::Share(p) => format!("t{}%;", ((p + 5) / 10).max(1)),
            Width::Rest(p) => format!("r{}%;", ((p + 5) / 10).max(1)),
        })
        .collect();
    let rows: String = template
        .rows
        .iter()
        .map(|r| format!("{};", (*r as f32 / PIXEL).round().max(5.0)))
        .collect();
    let name = attribute(&template.name);
    let mut out =
        format!("<titleblocktemplate name=\"{name}\">\n    <information></information>\n");
    out.push_str("    <logos>\n");
    for logo in &template.logos {
        let kind = match logo.kind.as_str() {
            "svg+xml" => "svg",
            "jpeg" => "jpg",
            other => other,
        };
        let name = attribute(&logo.name);
        out.push_str(&format!(
            "        <logo storage=\"base64\" type=\"{kind}\" name=\"{name}\">{}</logo>\n",
            logo.data
        ));
    }
    out.push_str("    </logos>\n");
    out.push_str(&format!("    <grid rows=\"{rows}\" cols=\"{columns}\">\n"));
    for cell in &template.cells {
        let mut span = String::new();
        for (name, n) in [("rowspan", cell.rows), ("colspan", cell.cols)] {
            if n > 1 {
                span.push_str(&format!(" {name}=\"{}\"", n - 1));
            }
        }
        let at = format!("row=\"{}\" col=\"{}\"{span}", cell.row, cell.col);
        if !cell.logo.is_empty() {
            let logo = attribute(&cell.logo);
            out.push_str(&format!(
                "        <logo {at} name=\"\" resource=\"{logo}\"/>\n"
            ));
            continue;
        }
        let align = match cell.align {
            Align::Left => "left",
            Align::Center => "center",
            Align::Right => "right",
        };
        let valign = match cell.valign {
            VAlign::Top => "top",
            VAlign::Center => "center",
            VAlign::Bottom => "bottom",
        };
        let points = (cell.size as f32 / POINT).round().max(1.0);
        let shown = !cell.label.is_empty();
        let told = |tag: &str, text: &str| {
            match text {
            "" => String::new(),
            text => format!(
                "\n            <{tag}>\n                <translation lang=\"en\">{}</translation>\n            </{tag}>",
                xml_escape(text)
            ),
        }
        };
        out.push_str(&format!(
            "        <field {at} name=\"\" align=\"{align}\" valign=\"{valign}\" fontsize=\"{points}\" hadjust=\"true\" displaylabel=\"{shown}\">{}{}\n        </field>\n",
            told("value", &fields_out(&cell.text)),
            told("label", &cell.label),
        ));
    }
    out.push_str("    </grid>\n</titleblocktemplate>\n");
    out
}

fn attribute(text: &str) -> String {
    xml_escape(text).replace('\n', " ")
}
