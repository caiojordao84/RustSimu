//! O desenho de uma peça para um ficheiro `.qet`: o mesmo que a folha mostra, passado das formas
//! de [`crate::base::scene`] para as linhas, polígonos, círculos e textos de um elemento do
//! QElectroTech.

use std::collections::HashSet;
use std::fmt::Write;

use crate::base::scene::{
    Color, Frame, Horizontal, Path, PathStep, Point, Shape, Size, Text, Vertical,
};
use crate::model::{SchematicDocument, SchematicItem};
use crate::project::wires::WireColors;
use crate::sheet::sheet_view::{SheetTokens, SheetView};

/// Pixels do QElectroTech por unidade da folha.
pub const SCALE: f32 = 5.0;
/// Pontos de letra por unidade de altura do texto (um ponto são 4/3 de pixel).
pub const POINTS: f32 = SCALE * 0.75;

/// Do canto que o QElectroTech dá a um texto até ao canto que a folha lhe dá: a margem dele e o
/// que a letra dele tem a mais por cima. `turn` é a rotação, em graus.
pub fn text_margin(points: f32, turn: f32) -> (f32, f32) {
    let (x, y) = (4.0, 4.0 + 0.22 * points / 0.75);
    let (sin, cos) = turn.to_radians().sin_cos();
    (x * cos - y * sin, x * sin + y * cos)
}

/// Texto que o outro programa deixa mudar: a etiqueta ou o valor.
#[derive(Debug, Clone, PartialEq)]
pub struct Caption {
    pub text: String,
    /// Canto superior esquerdo, em pixels a partir da peça.
    pub at: (f32, f32),
    pub points: f32,
}

/// O desenho de uma peça, em pixels a partir do seu ponto de inserção.
#[derive(Debug, Clone, Default)]
pub struct Drawing {
    /// Os elementos XML da descrição, sem os bornes.
    pub xml: String,
    pub area: Area,
    pub tag: Option<Caption>,
    pub value: Option<Caption>,
}

/// Retângulo que cresce com os pontos do desenho.
#[derive(Debug, Clone, Copy, Default)]
pub struct Area {
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
}

impl Area {
    pub fn add(&mut self, x: f32, y: f32) {
        (self.x0, self.x1) = (self.x0.min(x), self.x1.max(x));
        (self.y0, self.y1) = (self.y0.min(y), self.y1.max(y));
    }

    /// O lado por onde sai o condutor de um borne: o mais perto dele.
    pub fn side(&self, x: f32, y: f32) -> &'static str {
        [
            (y - self.y0, "n"),
            (self.y1 - y, "s"),
            (x - self.x0, "w"),
            (self.x1 - x, "e"),
        ]
        .into_iter()
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map_or("n", |(_, side)| side)
    }
}

/// O que a folha mostra de `item`, sem os bornes, que cada programa desenha à sua maneira.
pub fn of(item: &SchematicItem) -> Drawing {
    let shapes = |tag: i32, value: i32| {
        let mut alone = item.clone();
        (alone.show_tag, alone.show_value) = (tag, value);
        let doc = SchematicDocument {
            items: vec![alone],
            ..Default::default()
        };
        let (none, colors) = (HashSet::new(), WireColors::default());
        let mut view = SheetView::new(&doc, &none, &colors);
        view.zoom = SCALE;
        view.show_terminals = false;
        view.is_dark = false;
        view.tokens = SheetTokens::light();
        let mut frame = Frame::new(Size::new(4000.0, 4000.0));
        view.draw_item(&mut frame, &doc.items[0]);
        frame.shapes
    };
    let plain = shapes(0, 0);
    let mut out = Writer {
        origin: (item.x1 as f32 * SCALE, item.y1 as f32 * SCALE),
        ..Default::default()
    };
    for shape in &plain {
        out.shape(shape);
    }
    // A etiqueta e o valor são o que o desenho tem a mais com eles à vista.
    let extra = |with: Vec<Shape>| {
        with.into_iter().find_map(|s| match s {
            Shape::Text(t) if !plain.contains(&Shape::Text(t.clone())) => Some(out.caption(&t)),
            _ => None,
        })
    };
    let tag = (item.show_tag == 1).then(|| extra(shapes(1, 0))).flatten();
    let value = (item.show_value == 1)
        .then(|| extra(shapes(0, 1)))
        .flatten();
    Drawing {
        tag,
        value,
        xml: out.xml,
        area: out.area,
    }
}

/// Posição e rotação em que se está a desenhar.
#[derive(Debug, Clone, Copy, Default)]
struct Turn {
    x: f32,
    y: f32,
    angle: f32,
}

impl Turn {
    fn apply(&self, p: Point) -> Point {
        let (sin, cos) = self.angle.sin_cos();
        Point::new(
            self.x + p.x * cos - p.y * sin,
            self.y + p.x * sin + p.y * cos,
        )
    }
}

#[derive(Default)]
struct Writer {
    origin: (f32, f32),
    turn: Turn,
    saved: Vec<Turn>,
    xml: String,
    area: Area,
}

/// Uma linha seguida, com os arcos já em pontos, ou um círculo inteiro.
enum Run {
    Points { points: Vec<Point>, closed: bool },
    Circle { center: Point, radius: f32 },
}

impl Writer {
    fn shape(&mut self, shape: &Shape) {
        match shape {
            Shape::Save => self.saved.push(self.turn),
            Shape::Restore => self.turn = self.saved.pop().unwrap_or_default(),
            Shape::Translate(v) => {
                let p = self.turn.apply(Point::new(v.x, v.y));
                (self.turn.x, self.turn.y) = (p.x, p.y);
            }
            Shape::Rotate(angle) => self.turn.angle += angle,
            // Os brilhos e os véus só fazem sentido no ecrã.
            Shape::Fill(_, color) if color.a < 0.5 => {}
            Shape::Fill(path, color) => {
                let name = color_name(*color);
                let style =
                    format!("line-style:normal;line-weight:none;filling:{name};color:{name}");
                self.path(path, &style, true);
            }
            Shape::Stroke(_, stroke) if stroke.color.a < 0.5 => {}
            Shape::Stroke(path, stroke) => {
                let weight = match stroke.width {
                    w if w < 0.9 => "thin",
                    w if w < 1.8 => "normal",
                    w if w < 3.5 => "strong",
                    _ => "eleve",
                };
                let line = match stroke.dash.as_slice() {
                    [] => "normal",
                    [on, ..] if *on <= stroke.width * 1.5 => "dotted",
                    [_, _] => "dashed",
                    _ => "dashdotted",
                };
                let style = format!(
                    "line-style:{line};line-weight:{weight};filling:none;color:{}",
                    color_name(stroke.color)
                );
                self.path(path, &style, false);
            }
            Shape::Text(text) => self.text(text),
            // Só a legenda da folha tem imagens, e essa não se escreve aqui.
            Shape::Image(..) => {}
        }
    }

    fn local(&mut self, p: Point) -> (f32, f32) {
        let p = self.turn.apply(p);
        let (x, y) = (p.x - self.origin.0, p.y - self.origin.1);
        self.area.add(x, y);
        (x, y)
    }

    fn path(&mut self, path: &Path, style: &str, filled: bool) {
        for run in runs(path) {
            match run {
                Run::Circle { center, radius } => {
                    let (x, y) = self.local(center);
                    let (x, y, d) = (x - radius, y - radius, radius * 2.0);
                    self.area.add(x, y);
                    self.area.add(x + d, y + d);
                    let (x, y, d) = (number(x), number(y), number(d));
                    let _ = writeln!(self.xml, "              <circle x=\"{x}\" y=\"{y}\" diameter=\"{d}\" style=\"{style}\" antialias=\"true\"/>");
                }
                Run::Points { points, closed } => {
                    let points: Vec<_> = points.into_iter().map(|p| self.local(p)).collect();
                    match points[..] {
                        [] | [_] => {}
                        [a, b] if !filled => {
                            let [x1, y1, x2, y2] = [a.0, a.1, b.0, b.1].map(number);
                            let _ = writeln!(self.xml, "              <line x1=\"{x1}\" y1=\"{y1}\" x2=\"{x2}\" y2=\"{y2}\" end1=\"none\" end2=\"none\" length1=\"1.5\" length2=\"1.5\" style=\"{style}\" antialias=\"false\"/>");
                        }
                        _ => {
                            self.xml.push_str("              <polygon");
                            for (i, (x, y)) in points.iter().enumerate() {
                                let (n, x, y) = (i + 1, number(*x), number(*y));
                                let _ = write!(self.xml, " x{n}=\"{x}\" y{n}=\"{y}\"");
                            }
                            let closed = closed || filled;
                            let _ = writeln!(
                                self.xml,
                                " closed=\"{closed}\" style=\"{style}\" antialias=\"true\"/>"
                            );
                        }
                    }
                }
            }
        }
    }

    /// Canto superior esquerdo e largura de um texto, antes da rotação.
    fn corner(text: &Text) -> (Point, f32) {
        let width = text_width(&text.content) * text.size;
        let x = match text.horizontal_alignment {
            Horizontal::Left => 0.0,
            Horizontal::Center => width / 2.0,
            Horizontal::Right => width,
        };
        let y = match text.vertical_alignment {
            Vertical::Top => 0.0,
            Vertical::Center => text.size / 2.0,
            Vertical::Bottom => text.size,
        };
        let corner = Point::new(text.position.x - x, text.position.y - y);
        (corner, width)
    }

    fn text(&mut self, text: &Text) {
        if text.content.trim().is_empty() || text.color.a < 0.5 {
            return;
        }
        let (corner, width) = Self::corner(text);
        self.local(Point::new(corner.x + width, corner.y));
        self.local(Point::new(corner.x, corner.y));
        // O ponto do texto, no outro programa, é o da linha de base.
        let (x, y) = self.local(Point::new(corner.x, corner.y + text.size * 0.8));
        let (x, y, points) = (number(x), number(y), number(text.size * 0.75));
        let turned = number(self.turn.angle.to_degrees().rem_euclid(360.0));
        let color = text.color.hex();
        let content = crate::base::encoding::xml_escape(&text.content);
        let _ = writeln!(self.xml, "              <text x=\"{x}\" y=\"{y}\" text=\"{content}\" font=\"Sans Serif,{points},-1,5,50,0,0,0,0,0\" rotation=\"{turned}\" color=\"#{color:06x}\"/>");
    }

    fn caption(&self, text: &Text) -> Caption {
        let (corner, _) = Self::corner(text);
        Caption {
            text: text.content.clone(),
            at: (corner.x - self.origin.0, corner.y - self.origin.1),
            points: text.size * 0.75,
        }
    }
}

/// Largura média de um texto, para uma letra de altura 1. O outro programa só alinha à esquerda, e
/// uma medida por excesso punha os textos centrados ao lado do centro.
fn text_width(text: &str) -> f32 {
    let wide = |c| match c {
        ' ' | '.' | ',' | ':' | ';' | '|' | 'i' | 'l' | 'j' | 'I' | '\'' | '!' => 0.28,
        'f' | 't' | 'r' | '(' | ')' | '-' | '/' | '[' | ']' => 0.36,
        'm' | 'w' | 'M' | 'W' | '%' | '@' | '→' | '—' => 0.9,
        c if c.is_uppercase() => 0.65,
        _ => 0.58,
    };
    text.chars().map(wide).sum()
}

fn runs(path: &Path) -> Vec<Run> {
    let mut out = Vec::new();
    let mut points: Vec<Point> = Vec::new();
    let mut circle: Option<()> = None;
    let mut finish = |points: &mut Vec<Point>, closed: bool| {
        let points = std::mem::take(points);
        if points.len() > 1 {
            out.push(Run::Points { points, closed });
        }
    };
    let mut circles = Vec::new();
    for step in &path.steps {
        match *step {
            PathStep::MoveTo(p) => {
                circle = None;
                finish(&mut points, false);
                points.push(p);
            }
            PathStep::LineTo(p) => points.push(p),
            PathStep::Arc {
                center,
                radius,
                start,
                end,
            } => {
                let sweep = end - start;
                if sweep.abs() >= std::f32::consts::TAU - 0.01 && points.len() <= 1 {
                    circle = Some(());
                    points.clear();
                    circles.push(Run::Circle { center, radius });
                    continue;
                }
                let steps = (sweep.abs() / 10f32.to_radians()).ceil().max(1.0) as usize;
                for i in 0..=steps {
                    let angle = start + sweep * i as f32 / steps as f32;
                    let p = Point::new(
                        center.x + radius * angle.cos(),
                        center.y + radius * angle.sin(),
                    );
                    let near = |q: &Point| (q.x - p.x).abs() + (q.y - p.y).abs() < 0.02;
                    if !points.last().is_some_and(near) {
                        points.push(p);
                    }
                }
            }
            PathStep::Close => {
                if circle.take().is_none() {
                    finish(&mut points, true);
                }
            }
        }
    }
    finish(&mut points, false);
    out.extend(circles);
    out
}

/// Um número com duas casas no máximo.
pub fn number(value: f32) -> String {
    let text = format!("{value:.2}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text == "-0" { "0" } else { text }.to_string()
}

/// O nome mais parecido entre as cores que um elemento do QElectroTech pode ter.
pub fn color_name(color: Color) -> &'static str {
    let [r, g, b, _] = color.into_rgba8().map(f32::from);
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    if max - min < 40.0 {
        return match (max + min) / 2.0 {
            l if l < 100.0 => "black",
            l if l < 180.0 => "gray",
            l if l < 235.0 => "lightgray",
            _ => "white",
        };
    }
    let spread = max - min;
    let hue = 60.0
        * if max == r {
            ((g - b) / spread).rem_euclid(6.0)
        } else if max == g {
            (b - r) / spread + 2.0
        } else {
            (r - g) / spread + 4.0
        };
    match hue {
        h if !(18.0..345.0).contains(&h) => "red",
        h if h < 45.0 && max < 180.0 => "brun",
        h if h < 45.0 => "orange",
        h if h < 70.0 => "yellow",
        h if h < 165.0 => "green",
        h if h < 190.0 => "cyan",
        h if h < 260.0 => "blue",
        h if h < 295.0 => "purple",
        _ => "magenta",
    }
}

#[cfg(test)]
mod tests;
