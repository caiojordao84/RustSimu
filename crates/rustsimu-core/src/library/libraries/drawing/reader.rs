//! Ler um SVG de fora: grupos, caminhos, tracejados e textos.

use std::sync::{Arc, LazyLock};

use resvg::usvg;

use super::runs::{runs, Run};
use super::{Point, Sketch, MOST_BYTES, MOST_SHAPES};
use crate::symbols::svg_symbol::{SvgFill, SvgPen, SvgShape};
use crate::text::failure::Failure;

/// Lê um `.svg`: um dos nossos tal como está, e o de outro programa passado a formas simples.
pub fn read(text: &str) -> Result<Sketch, Failure> {
    let wrong = || crate::failure!("Este arquivo não é um desenho .svg.");
    if text.len() > MOST_BYTES {
        return Err(crate::failure!("arquivo grande demais"));
    }
    let xml = roxmltree::Document::parse(text).map_err(|_| wrong())?;
    if xml.root_element().tag_name().name() != "svg" {
        return Err(wrong());
    }
    let mut sketch = if is_simple(&xml) {
        let parsed = crate::symbols::svg_symbol::parse_svg_content(text).map_err(|_| wrong())?;
        let mut out = Sketch::of(&parsed);
        for (mark, (_, name)) in out.marks.iter_mut().zip(marked(&xml)) {
            mark.1 = name;
        }
        out
    } else {
        flatten(text, &xml)?
    };
    sketch.exact = xml.root_element().attribute("data-standard") == Some("48px");
    if sketch.shapes.is_empty() {
        return Err(crate::failure!("O desenho não tem linhas nem figuras."));
    }
    if sketch.shapes.len() > MOST_SHAPES {
        return Err(crate::failure!(
            "O desenho tem traços demais para um símbolo."
        ));
    }
    Ok(sketch)
}

/// Os círculos que o ficheiro diz serem bornes, com o nome de cada um.
fn marked<'a, 'x: 'a>(
    xml: &'a roxmltree::Document<'x>,
) -> impl Iterator<Item = (roxmltree::Node<'a, 'x>, String)> {
    let terminal = |n: &roxmltree::Node| {
        let class = n.attribute("class").unwrap_or_default();
        class.split_whitespace().any(|c| c == "qet-terminal")
    };
    xml.descendants().filter(terminal).map(|n| {
        let name = n.attribute("data-label").or(n.attribute("data-name"));
        (n, name.unwrap_or_default().trim().to_string())
    })
}

/// Um desenho com o nosso cabeçalho e só com o que o leitor dos nossos símbolos entende. Um nosso
/// que passou por outro programa pode ter ganho estilos e rotações: esse lê-se como os outros.
fn is_simple(xml: &roxmltree::Document) -> bool {
    let ours = xml.root_element().attribute("data-generator");
    matches!(ours, Some("rustsimu-simbolos" | "cade2svg"))
        && xml.descendants().filter(|n| n.is_element()).all(|n| {
            let known = matches!(
                n.tag_name().name(),
                "svg"
                    | "title"
                    | "desc"
                    | "g"
                    | "line"
                    | "path"
                    | "polyline"
                    | "polygon"
                    | "circle"
                    | "ellipse"
                    | "rect"
                    | "text"
            );
            let path = n.attribute("d").is_none_or(simple_path);
            let turned = n.attribute("transform").is_some() && n.tag_name().name() != "text";
            known && path && !turned && n.attribute("style").is_none()
        })
}

/// Um só traço, com um arco ou com linhas e curvas.
fn simple_path(d: &str) -> bool {
    let commands = || d.chars().filter(|c| c.is_ascii_alphabetic() && *c != 'e');
    let moves = commands().filter(|c| matches!(c, 'M' | 'm')).count();
    let arcs = commands().filter(|c| matches!(c, 'A' | 'a')).count();
    moves == 1
        && commands().all(|c| "MLCZA".contains(c))
        && (arcs == 0 || (arcs == 1 && commands().count() == 2))
}

/// Passa um `.svg` qualquer às nossas formas, nas coordenadas do ficheiro: resolve estilos,
/// rotações, curvas, símbolos repetidos e textos.
fn flatten(text: &str, xml: &roxmltree::Document) -> Result<Sketch, Failure> {
    static FONTS: LazyLock<Arc<usvg::fontdb::Database>> = LazyLock::new(|| {
        let mut fonts = usvg::fontdb::Database::new();
        fonts.load_font_data(crate::base::letters::INTER_FONT_DATA.to_vec());
        // Só a posição e o tamanho interessam: as letras são as da folha.
        fonts.set_serif_family("Inter");
        fonts.set_sans_serif_family("Inter");
        fonts.set_monospace_family("Inter");
        fonts.set_cursive_family("Inter");
        fonts.set_fantasy_family("Inter");
        Arc::new(fonts)
    });
    let options = usvg::Options {
        fontdb: FONTS.clone(),
        ..Default::default()
    };
    let (text, names) = with_marked_ids(text, xml);
    let tree = usvg::Tree::from_str(&text, &options)
        .map_err(|e| crate::failure!("Falha ao interpretar o SVG: {}"; e))?;
    let root = xml.root_element();
    let size = (tree.size().width(), tree.size().height());
    let mut reader = Reader {
        undo: file_transform(root, size),
        page: size,
        out: Sketch::default(),
        widths: Vec::new(),
        names,
    };
    reader.group(tree.root());
    // O traço mais usado passa a ser o nosso; os outros guardam a proporção.
    let base = reader.usual_width();
    let mut out = reader.out;
    for pen in &mut out.pens {
        pen.width = (pen.width / base * 100.0).round() / 100.0;
        if pen.width > 0.0 {
            pen.width = pen.width.clamp(0.4, 4.0);
        }
    }
    Ok(out)
}

const MARK: &str = "borne-";

/// O mesmo ficheiro com um `id` em cada borne marcado pela classe, que é o que o leitor deixa ver,
/// e o nome de cada um.
fn with_marked_ids(text: &str, xml: &roxmltree::Document) -> (String, Vec<String>) {
    let (mut out, mut names, mut copied) = (String::new(), Vec::new(), 0);
    for (node, name) in marked(xml) {
        let id = format!("id=\"{MARK}{}\"", names.len());
        let (from, to, id) = match node.attribute_node("id") {
            Some(old) => (old.range().start, old.range().end, id),
            None => {
                let start = node.range().start;
                let tag = |c: char| c.is_whitespace() || c == '/' || c == '>';
                let end = start + text[start..].find(tag).unwrap_or(0);
                (end, end, format!(" {id}"))
            }
        };
        out += &text[copied..from];
        out += &id;
        copied = to;
        names.push(name);
    }
    (out + &text[copied..], names)
}

/// O contrário da transformação que a `viewBox` aplica: das medidas da página às do ficheiro.
fn file_transform(root: roxmltree::Node, (w, h): Point) -> tiny_skia::Transform {
    let numbers: Vec<f32> = (root.attribute("viewBox").unwrap_or_default())
        .split([' ', ',', '\t', '\n'])
        .filter_map(|n| n.parse().ok())
        .collect();
    let [x, y, vw, vh] = numbers[..] else {
        return tiny_skia::Transform::identity();
    };
    if vw <= 0.0 || vh <= 0.0 {
        return tiny_skia::Transform::identity();
    }
    let (sx, sy) = (w / vw, h / vh);
    let ts = if (root.attribute("preserveAspectRatio")).is_some_and(|a| a.starts_with("none")) {
        tiny_skia::Transform::from_row(sx, 0.0, 0.0, sy, -x * sx, -y * sy)
    } else {
        let s = sx.min(sy);
        let (dx, dy) = ((w - vw * s) / 2.0, (h - vh * s) / 2.0);
        tiny_skia::Transform::from_row(s, 0.0, 0.0, s, dx - x * s, dy - y * s)
    };
    ts.invert().unwrap_or_default()
}

struct Reader {
    undo: tiny_skia::Transform,
    page: Point,
    pub(super) out: Sketch,
    /// Espessura e comprimento de cada traço, para achar a mais usada.
    widths: Vec<(f32, f32)>,
    /// Os nomes dos bornes com a marca [`with_marked_ids`].
    pub(super) names: Vec<String>,
}

impl Reader {
    fn usual_width(&self) -> f32 {
        let mut total: Vec<(f32, f32)> = Vec::new();
        for &(width, length) in &self.widths {
            match total
                .iter_mut()
                .find(|t| (t.0 - width).abs() < 0.02 * width)
            {
                Some(t) => t.1 += length,
                None => total.push((width, length)),
            }
        }
        (total.into_iter().max_by(|a, b| a.1.total_cmp(&b.1))).map_or(1.0, |t| t.0)
    }

    fn group(&mut self, group: &usvg::Group) {
        for node in group.children() {
            match node {
                usvg::Node::Group(g) => self.group(g),
                usvg::Node::Path(p) if p.is_visible() => self.path(p),
                usvg::Node::Text(t) => self.text(t),
                _ => {}
            }
        }
    }

    fn path(&mut self, path: &usvg::Path) {
        let ts = self.undo.pre_concat(path.abs_transform());
        let Some(data) = path.data().clone().transform(ts) else {
            return;
        };
        let fill = path.fill().map_or(SvgFill::None, fill_of);
        let grow = (ts.sx * ts.sy - ts.kx * ts.ky).abs().sqrt();
        let stroke = path.stroke().filter(|s| s.opacity().get() > 0.05);
        let width = stroke.map_or(0.0, |s| s.width().get() * grow);
        if fill == SvgFill::None && width == 0.0 {
            return;
        }
        let name = path.id().to_ascii_lowercase();
        if name.starts_with("borne") || name.starts_with("terminal") {
            let b = data.bounds();
            let middle = (b.left() + b.width() / 2.0, b.top() + b.height() / 2.0);
            let number = name.strip_prefix(MARK).and_then(|n| n.parse().ok());
            let label = number.and_then(|n: usize| self.names.get(n)).cloned();
            self.out.marks.push((middle, label.unwrap_or_default()));
            return;
        }
        // O fundo branco da página não faz parte do símbolo.
        let b = data.bounds();
        if fill == SvgFill::White && width == 0.0 {
            let mut page = [tiny_skia::Point::zero(), self.page.into()];
            self.undo.map_points(&mut page);
            let covers = |size: f32, page: f32| size >= page.abs() * 0.98;
            if covers(b.width(), page[1].x - page[0].x) && covers(b.height(), page[1].y - page[0].y)
            {
                return;
            }
        }
        let pen = SvgPen {
            width,
            alert: false,
            light: None,
        };
        let dash = stroke.and_then(|s| s.dasharray());
        for run in runs(&data) {
            let length: f32 = (run.points.windows(2))
                .map(|p| (p[1].0 - p[0].0).hypot(p[1].1 - p[0].1))
                .sum();
            // Um `.svg` pinta tudo de preto se não disser o contrário: numa linha não se vê.
            let fill = if run.is_flat() { SvgFill::None } else { fill };
            if width > 0.0 {
                self.widths.push((width, length));
            } else if fill == SvgFill::None {
                continue;
            }
            match (dash, fill) {
                (Some(dash), SvgFill::None) => self.dashed(&run, dash, grow, pen),
                _ => self.out.add(run.shape(fill), pen),
            }
        }
    }

    /// Um traço interrompido: as linhas direitas sabem sê-lo, uma curva corta-se em bocados.
    fn dashed(&mut self, run: &Run, dash: &[f32], grow: f32, pen: SvgPen) {
        let mut points = run.points.clone();
        points.extend(run.points.first().filter(|_| run.closed));
        if !run.curved {
            for p in points.windows(2) {
                let ((x1, y1), (x2, y2)) = (p[0], p[1]);
                let line = SvgShape::Line {
                    x1,
                    y1,
                    x2,
                    y2,
                    dashed: true,
                };
                self.out.add(line, pen);
            }
            return;
        }
        let dash: Vec<f32> = dash.iter().map(|d| (d * grow).max(0.5)).collect();
        let (mut index, mut left, mut on) = (0, dash[0], true);
        let mut piece = vec![points[0]];
        for p in points.windows(2) {
            let (mut from, to) = (p[0], p[1]);
            loop {
                let length = (to.0 - from.0).hypot(to.1 - from.1);
                if length <= left {
                    left -= length;
                    piece.push(to);
                    break;
                }
                let t = left / length;
                from = (from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t);
                piece.push(from);
                if on {
                    let points = std::mem::take(&mut piece);
                    self.out.add(SvgShape::Polyline { points }, pen);
                }
                piece = vec![from];
                on = !on;
                index = (index + 1) % dash.len();
                left = dash[index];
            }
        }
        if on && piece.len() > 1 {
            self.out.add(SvgShape::Polyline { points: piece }, pen);
        }
    }

    fn text(&mut self, text: &usvg::Text) {
        let ts = self.undo.pre_concat(text.abs_transform());
        let size = (ts.kx.hypot(ts.sy)).max(0.001);
        let rotation = ts.ky.atan2(ts.sx).to_degrees().round();
        let left = text.bounding_box().left();
        let alone = text.chunks().len() == 1;
        for chunk in text.chunks() {
            let content = chunk.text().trim();
            if content.is_empty() {
                continue;
            }
            let x = if alone {
                left
            } else {
                chunk.x().unwrap_or(left)
            };
            let y = (chunk.y()).unwrap_or(text.bounding_box().bottom());
            let mut at = [tiny_skia::Point::from_xy(x, y)];
            ts.map_points(&mut at);
            let letters = chunk.spans().first().map_or(10.0, |s| s.font_size().get());
            let shape = SvgShape::Text {
                x: at[0].x,
                y: at[0].y,
                text: content.to_string(),
                size: letters * size,
                rotation,
                exata: true,
            };
            self.out.add(shape, SvgPen::default());
        }
    }
}

/// Branco tapa o que está por baixo, escuro é cheio e uma cor é um preenchimento suave.
fn fill_of(fill: &usvg::Fill) -> SvgFill {
    if fill.opacity().get() < 0.05 {
        return SvgFill::None;
    }
    let usvg::Paint::Color(c) = fill.paint() else {
        return SvgFill::Tint;
    };
    let (low, high) = (
        c.red.min(c.green).min(c.blue),
        c.red.max(c.green).max(c.blue),
    );
    match () {
        _ if low > 235 => SvgFill::White,
        _ if high < 110 && fill.opacity().get() > 0.5 => SvgFill::Solid,
        _ => SvgFill::Tint,
    }
}
