//! O que a tela do editor mostra, já em píxeis: a interface só o pinta, com as cores do tema.

use std::fmt::Write;

use super::super::symbol::{bounds, label_corner, LABEL};
use super::super::{drawing, MODULE, STEP, UNIT};
use super::{Doing, Figure, Handle, Pick, Point, SymbolEditor, Tool, STEPS};
use crate::sheet::viewport::View;
use crate::symbols::svg_symbol::{SvgFill, SvgShape};

/// Traço normal dos nossos desenhos.
const WIDTH: f32 = 1.6;
/// Do topo da linha até à base das letras, em alturas de letra.
const ASCENT: f32 = 0.97;

/// Com que se pinta um traço ou um preenchimento.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Ink {
    #[default]
    None,
    /// O traço do desenho.
    Line,
    /// O vermelho de um aviso.
    Alert,
    /// O fundo da folha, que tapa o que está por baixo.
    Sheet,
    /// Um preenchimento suave.
    Soft,
    /// O outro desenho, por trás.
    Ghost,
    /// À volta do que está escolhido.
    Halo,
    /// O que ainda se está a desenhar.
    Guide,
}

/// Um traçado: os comandos de um caminho SVG, com o traço e o preenchimento.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Layer {
    pub path: String,
    pub stroke: Ink,
    pub width: f32,
    pub fill: Ink,
}

/// Um borne, com o nome onde a folha o escreve.
#[derive(Debug, Clone, PartialEq)]
pub struct Mark {
    pub at: Point,
    pub name: String,
    pub corner: Point,
    /// Altura do nome.
    pub size: f32,
    pub chosen: bool,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Picture {
    /// De baixo para cima.
    pub layers: Vec<Layer>,
    pub marks: Vec<Mark>,
    /// As pegas; `true` nas pontas e nos cantos de uma linha, que são redondas.
    pub handles: Vec<(Point, bool)>,
    /// A caixa de seleção `(x, y, largura, altura)`.
    pub frame: Option<(f32, f32, f32, f32)>,
    /// Onde o rato marcaria um ponto.
    pub cursor: Option<Point>,
}

/// Escreve formas num caminho, em píxeis.
struct Tracer<'a> {
    view: &'a View,
    path: String,
}

impl Tracer<'_> {
    fn new(view: &View) -> Tracer<'_> {
        Tracer {
            view,
            path: String::new(),
        }
    }

    fn put(&mut self, command: char, points: &[Point]) {
        self.path.push(command);
        for p in points {
            let (x, y) = on_screen(self.view, *p);
            let _ = write!(self.path, "{x:.2} {y:.2} ");
        }
    }

    fn line(&mut self, points: &[Point], closed: bool) {
        for (i, p) in points.iter().enumerate() {
            self.put(if i == 0 { 'M' } else { 'L' }, &[*p]);
        }
        if closed {
            self.put('Z', &[]);
        }
    }

    /// Uma linha às riscas, com uma risca em cada ponta. Traçam-se aqui para terem sempre o tamanho
    /// que a espessura `width` pede.
    fn dashes(&mut self, from: Point, to: Point, width: f32) {
        let by = (to.0 - from.0, to.1 - from.1);
        let length = by.0.hypot(by.1) * self.view.zoom;
        let pieces = (length / (2.5 * width).max(4.0)) as usize / 2 * 2 + 1;
        let at = |i: usize| {
            let part = i as f32 / pieces as f32;
            (from.0 + by.0 * part, from.1 + by.1 * part)
        };
        for i in (0..pieces).step_by(2) {
            self.line(&[at(i), at(i + 1)], false);
        }
    }

    fn round(&mut self, (cx, cy): Point, rx: f32, ry: f32) {
        let (a, b) = (rx * self.view.zoom, ry * self.view.zoom);
        self.put('M', &[(cx - rx, cy)]);
        for x in [cx + rx, cx - rx] {
            let (x, y) = on_screen(self.view, (x, cy));
            let _ = write!(self.path, "A{a:.2} {b:.2} 0 1 1 {x:.2} {y:.2} ");
        }
        self.put('Z', &[]);
    }

    fn shape(&mut self, shape: &SvgShape) {
        match shape {
            SvgShape::Line { x1, y1, x2, y2, .. } => {
                self.line(&[(*x1, *y1), (*x2, *y2)], false);
            }
            SvgShape::Polyline { points } => self.line(points, false),
            SvgShape::Polygon { points, .. } => self.line(points, true),
            SvgShape::Circle { cx, cy, r, .. } => self.round((*cx, *cy), *r, *r),
            SvgShape::Ellipse { cx, cy, rx, ry, .. } => self.round((*cx, *cy), *rx, *ry),
            SvgShape::Rect { x, y, w, h, .. } => self.line(&corners(*x, *y, *w, *h), true),
            SvgShape::Text { .. } => {
                drawing::text_contours(shape, &mut |command, points| self.put(command, points));
            }
        }
    }
}

fn corners(x: f32, y: f32, w: f32, h: f32) -> [Point; 4] {
    [(x, y), (x + w, y), (x + w, y + h), (x, y + h)]
}

fn on_screen(view: &View, (x, y): Point) -> Point {
    (x * view.zoom + view.pan_x, y * view.zoom + view.pan_y)
}

/// Junta traçados por cima dos outros. Linhas seguidas com o mesmo traço são um caminho só.
fn stack(layers: &mut Vec<Layer>, news: Vec<Layer>) {
    for new in news {
        match layers.last_mut() {
            Some(last)
                if (last.fill, new.fill) == (Ink::None, Ink::None)
                    && (last.stroke, last.width) == (new.stroke, new.width) =>
            {
                last.path.push_str(&new.path);
            }
            _ => layers.push(new),
        }
    }
}

/// Espessura na tela: a proporção do desenho, sem ficar grossa demais ao ampliar.
fn width(view: &View, pen: f32) -> f32 {
    (WIDTH * view.zoom).clamp(1.2, 4.0) * pen
}

/// Os traçados de uma forma: um, ou dois se é tracejada e tem preenchimento.
fn layers(view: &View, figure: &Figure, ink: Option<Ink>) -> Vec<Layer> {
    let mut tracer = Tracer::new(view);
    tracer.shape(&figure.shape);
    let line = match figure.pen.alert {
        true => Ink::Alert,
        false => Ink::Line,
    };
    let line = ink.unwrap_or(line);
    if matches!(figure.shape, SvgShape::Text { .. }) {
        return vec![Layer {
            path: tracer.path,
            fill: line,
            ..Default::default()
        }];
    }
    let fill = match figure.fill() {
        // O desenho de trás só mostra os traços.
        _ if ink == Some(Ink::Ghost) => Ink::None,
        None | Some(SvgFill::None) => Ink::None,
        Some(SvgFill::Solid) => line,
        Some(SvgFill::White) => Ink::Sheet,
        Some(SvgFill::Tint) => Ink::Soft,
    };
    let whole = Layer {
        path: tracer.path,
        stroke: if figure.pen.width > 0.0 {
            line
        } else {
            Ink::None
        },
        width: width(view, figure.pen.width),
        fill,
    };
    let sides = match &figure.shape {
        SvgShape::Line { x1, y1, x2, y2, .. } => vec![(*x1, *y1), (*x2, *y2)],
        SvgShape::Rect { x, y, w, h, .. } => {
            let [a, b, c, d] = corners(*x, *y, *w, *h);
            vec![a, b, c, d, a]
        }
        _ => Vec::new(),
    };
    if figure.dashed() != Some(true) || whole.stroke == Ink::None {
        return vec![whole];
    }
    let mut dashes = Tracer::new(view);
    for side in sides.windows(2) {
        dashes.dashes(side[0], side[1], whole.width);
    }
    let dashed = Layer {
        path: dashes.path,
        fill: Ink::None,
        ..whole
    };
    let under = Layer {
        path: whole.path,
        fill,
        ..Default::default()
    };
    match fill {
        Ink::None => vec![dashed],
        _ => vec![under, dashed],
    }
}

/// As linhas da grelha numa tela `w` × `h`: as finas (de `step` em `step`, se não ficam coladas) e
/// as dos módulos.
pub fn grid(view: &View, (w, h): Point, step: i32) -> [String; 2] {
    let wide = |every: &i32| *every as f32 * view.zoom >= 7.0;
    let fine = [step, STEPS[0], STEP].into_iter().find(wide);
    let lines = |every: i32, skip: i32| {
        let mut out = String::new();
        let across = |from: f32, size: f32| {
            let (first, last) = (-from / view.zoom, (size - from) / view.zoom);
            let first = (first / every as f32).ceil() as i32;
            let last = (last / every as f32).floor() as i32;
            // No meio de um píxel, a linha fica nítida.
            (first..=last)
                .map(move |i| i * every)
                .filter(move |v| skip == 0 || v % skip != 0)
                .map(move |v| (v as f32 * view.zoom + from).floor() + 0.5)
        };
        for x in across(view.pan_x, w) {
            let _ = write!(out, "M{x} 0L{x} {h:.0}");
        }
        for y in across(view.pan_y, h) {
            let _ = write!(out, "M0 {y}L{w:.0} {y}");
        }
        out
    };
    [
        fine.map(|every| lines(every, MODULE)).unwrap_or_default(),
        lines(MODULE, 0),
    ]
}

impl SymbolEditor {
    /// O que a tela mostra com a vista `view`.
    pub fn picture(&self, view: &View) -> Picture {
        let mut out = Picture::default();
        if self.ghost {
            for figure in self.behind() {
                stack(&mut out.layers, layers(view, figure, Some(Ink::Ghost)));
            }
        }
        // O realce fica por baixo de tudo, para não esconder a cor do que está escolhido.
        let mut halo = Tracer::new(view);
        for figure in self.chosen_figures() {
            match figure.shape {
                SvgShape::Text { .. } => {
                    let (x0, y0, x1, y1) = figure.area();
                    let box_ = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)];
                    halo.line(&box_, true);
                }
                _ => halo.shape(&figure.shape),
            }
        }
        if !halo.path.is_empty() {
            out.layers.push(Layer {
                path: halo.path,
                stroke: Ink::Halo,
                width: width(view, 1.0) + 6.0,
                ..Default::default()
            });
        }
        // Acionada e ainda sem desenho dela, o que se vê é o outro, que aqui não se muda.
        let ink = (!self.is_editable()).then_some(Ink::Ghost);
        for figure in self.shown() {
            stack(&mut out.layers, layers(view, figure, ink));
        }
        if let Doing::Drawing { points, to } = &self.doing {
            if let Some(figure) = self.made(points, *to) {
                let mut guide = layers(view, &figure, None);
                for layer in guide.iter_mut().filter(|l| l.stroke != Ink::None) {
                    layer.stroke = Ink::Guide;
                }
                out.layers.append(&mut guide);
            }
            // Os cantos já marcados, para se ver onde fechar a figura.
            if self.tool == Tool::Polyline {
                let points = points.iter();
                out.handles
                    .extend(points.map(|p| (on_screen(view, *p), true)));
            }
        }
        out.marks = self.marks(view);
        if let Doing::Boxing { from, to, .. } = &self.doing {
            let (a, b) = (on_screen(view, *from), on_screen(view, *to));
            out.frame = Some((
                a.0.min(b.0),
                a.1.min(b.1),
                (a.0 - b.0).abs(),
                (a.1 - b.1).abs(),
            ));
        }
        if !matches!(self.doing, Doing::Moving { .. } | Doing::Boxing { .. }) {
            let handles = self.handles().into_iter();
            out.handles.extend(handles.map(|(handle, at)| {
                let round = !matches!(handle, Handle::Side(..));
                (on_screen(view, at), round)
            }));
        }
        let cursor = self.hover.or(self.points_to());
        out.cursor = cursor.map(|p| on_screen(view, p));
        out
    }

    fn marks(&self, view: &View) -> Vec<Mark> {
        let drawings = [Some(&self.now.idle), self.now.active.as_ref()];
        let figures = || drawings.into_iter().flatten().flatten();
        let area = bounds(&self.now.terminals, figures().map(Figure::area));
        let clear = |area| figures().all(|f| drawing::is_clear(&f.shape, area));
        let marks = self.now.terminals.iter().enumerate().map(|(i, t)| {
            let (x, y) = label_corner(t, area, clear);
            let base = (y * UNIT + 15) as f32;
            let corner = ((x * UNIT) as f32, base - ASCENT * LABEL as f32);
            Mark {
                at: on_screen(view, (t.x as f32, t.y as f32)),
                name: t.name.clone(),
                corner: on_screen(view, corner),
                size: LABEL as f32 * view.zoom,
                chosen: self.chosen.contains(&Pick::Terminal(i)),
            }
        });
        marks.collect()
    }
}
