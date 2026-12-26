//! O desenho de um símbolo do utilizador: lê um `.svg` nosso ou de outro programa e reescreve-o só
//! com as formas que a folha, a simulação e as exportações sabem desenhar.
//!
//! As medidas são as dos nossos desenhos: 48 por módulo da folha, com a origem na âncora da peça.

mod fit;
mod reader;
mod runs;
mod text;
mod write;

use text::CAPITALS;

use crate::base::letters::text_width;
use crate::symbols::svg_symbol::{ParsedSvgSymbol, SvgPen, SvgShape};

pub use fit::{fit, Fitted};
pub use reader::read;
pub(super) use text::{center_text, text_contours, text_middle, turn_text};

/// Traço dos nossos desenhos, nas medidas do ficheiro.
const BASE_WIDTH: f32 = 1.6;
/// Medidas do ficheiro para as da folha.
const SCALE: f32 = 0.125;
/// Um desenho de um símbolo não precisa de mais, e a folha redesenha-o a cada imagem.
const MOST_SHAPES: usize = 3000;
const MOST_BYTES: usize = 4 * 1024 * 1024;

pub(super) type Point = (f32, f32);

/// As formas de um desenho, com o traço de cada uma.
#[derive(Debug, Clone, Default)]
pub struct Sketch {
    pub shapes: Vec<SvgShape>,
    pub pens: Vec<SvgPen>,
    /// Bornes marcados no próprio ficheiro: círculos com a classe `qet-terminal`, ou formas cujo
    /// `id` começa por `borne` ou `terminal`. Com o nome, se o ficheiro o diz.
    pub marks: Vec<(Point, String)>,
    /// O ficheiro já está nas medidas da folha.
    exact: bool,
}

impl Sketch {
    /// As formas de um símbolo já lido, com os bornes à parte e sem nome.
    fn of(parsed: &ParsedSvgSymbol) -> Self {
        let mut out = Self::default();
        for (shape, pen) in parsed.shapes_with_pens() {
            match shape {
                SvgShape::Circle {
                    cx,
                    cy,
                    is_terminal: true,
                    ..
                } => out.marks.push(((*cx, *cy), String::new())),
                shape => out.add(shape.clone(), pen),
            }
        }
        out
    }

    /// Formas já nas nossas medidas.
    pub(super) fn ours(shapes: Vec<SvgShape>, pens: Vec<SvgPen>) -> Self {
        Self {
            shapes,
            pens,
            marks: Vec::new(),
            exact: true,
        }
    }

    /// Um símbolo do programa tal como a folha o mostra, nas nossas medidas.
    pub(super) fn on_sheet(parsed: &ParsedSvgSymbol) -> Self {
        let mut out = Self::of(parsed).moved(false, parsed.scale_factor() / SCALE, (0.0, 0.0));
        for shape in &mut out.shapes {
            // O nosso cabeçalho faz ler os textos sem esta marca com outra medida.
            if let SvgShape::Text { exata, .. } = shape {
                *exata = true;
            }
        }
        out
    }

    fn add(&mut self, shape: SvgShape, pen: SvgPen) {
        self.shapes.push(shape);
        self.pens.push(pen);
    }

    /// Todas as posições do desenho, com a caixa de cada círculo e uma estimativa dos textos.
    fn points(&self) -> Vec<Point> {
        self.shapes.iter().flat_map(outline).collect()
    }

    /// Caixa `(x0, y0, x1, y1)`.
    pub fn area(&self) -> (f32, f32, f32, f32) {
        area(&self.points())
    }

    /// O desenho com cada ponto `p` em `p * scale + (dx, dy)`, depois de rodar `turned` um quarto de
    /// volta no sentido dos ponteiros.
    fn moved(&self, turned: bool, scale: f32, (dx, dy): Point) -> Self {
        let map = Map {
            swap: turned,
            sx: if turned { -scale } else { scale },
            sy: scale,
            dx,
            dy,
        };
        let shapes = self.shapes.iter().map(|shape| {
            let mut shape = map.shape(shape);
            // Um texto direito continua direito; um que já vinha rodado roda com o resto.
            if let SvgShape::Text { rotation, .. } = &shape {
                if turned && *rotation != 0.0 {
                    turn_text(&mut shape, 90.0);
                }
            }
            shape
        });
        Self {
            shapes: shapes.collect(),
            pens: self.pens.clone(),
            marks: (self.marks.iter())
                .map(|(p, name)| (map.point(*p), name.clone()))
                .collect(),
            exact: self.exact,
        }
    }

    /// O desenho pronto para a folha.
    pub fn symbol(&self) -> ParsedSvgSymbol {
        let (x0, y0, x1, y1) = self.area();
        ParsedSvgSymbol {
            view_box: (x0, y0, x1 - x0, y1 - y0),
            shapes: self.shapes.clone(),
            pens: self.pens.clone(),
            term_top_y: y0,
            term_bottom_y: y1,
            min_term_x: x0,
            max_term_x: x1,
            is_cade_svg: true,
            is_qet_native: false,
            normalized_scale: SCALE,
            pre_grid_terminals: Vec::new(),
        }
    }

    /// Se o retângulo fica livre de traços.
    pub(super) fn is_clear(&self, area: (f32, f32, f32, f32)) -> bool {
        self.shapes.iter().all(|s| is_clear(s, area))
    }
}

/// Se o traço da forma não passa por dentro do retângulo `(x0, y0, x1, y1)`.
pub(super) fn is_clear(shape: &SvgShape, (x0, y0, x1, y1): (f32, f32, f32, f32)) -> bool {
    let crosses = |a: Point, b: Point| {
        let steps = ((b.0 - a.0).hypot(b.1 - a.1) / 2.0).ceil().max(1.0) as usize;
        (0..=steps).any(|i| {
            let t = i as f32 / steps as f32;
            let (x, y) = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
            x > x0 && x < x1 && y > y0 && y < y1
        })
    };
    !outline(shape).windows(2).any(|p| crosses(p[0], p[1]))
}

/// Leva um eixo a um eixo: `(x, y)` fica em `(sx * x + dx, sy * y + dy)`, com o `x` e o `y` trocados
/// antes se `swap`. Chega para mover, esticar, espelhar e rodar em quartos de volta.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Map {
    pub swap: bool,
    pub sx: f32,
    pub sy: f32,
    pub dx: f32,
    pub dy: f32,
}

impl Map {
    pub fn shift((dx, dy): Point) -> Self {
        Self {
            swap: false,
            sx: 1.0,
            sy: 1.0,
            dx,
            dy,
        }
    }

    /// Estica à volta de `at`; com um fator negativo, espelha.
    pub fn scale(at: Point, sx: f32, sy: f32) -> Self {
        Self {
            swap: false,
            sx,
            sy,
            dx: at.0 - at.0 * sx,
            dy: at.1 - at.1 * sy,
        }
    }

    /// Um quarto de volta à volta de `at`, no sentido dos ponteiros.
    pub fn turn(at: Point) -> Self {
        Self {
            swap: true,
            sx: -1.0,
            sy: 1.0,
            dx: at.0 + at.1,
            dy: at.1 - at.0,
        }
    }

    pub fn point(&self, (x, y): Point) -> Point {
        let (x, y) = if self.swap { (y, x) } else { (x, y) };
        (x * self.sx + self.dx, y * self.sy + self.dy)
    }

    /// A forma no sítio novo. Um texto fica sempre direito: muda de sítio e de tamanho, não de
    /// orientação.
    pub fn shape(&self, shape: &SvgShape) -> SvgShape {
        let mut shape = shape.clone();
        let sides = |a: f32, b: f32| {
            let (a, b) = if self.swap { (b, a) } else { (a, b) };
            (a * self.sx.abs(), b * self.sy.abs())
        };
        match &mut shape {
            SvgShape::Line { x1, y1, x2, y2, .. } => {
                (*x1, *y1) = self.point((*x1, *y1));
                (*x2, *y2) = self.point((*x2, *y2));
            }
            SvgShape::Polyline { points } | SvgShape::Polygon { points, .. } => {
                points.iter_mut().for_each(|p| *p = self.point(*p));
            }
            SvgShape::Circle {
                cx, cy, r, fill, ..
            } => {
                (*cx, *cy) = self.point((*cx, *cy));
                let (rx, ry) = sides(*r, *r);
                if (rx - ry).abs() > 0.01 {
                    return SvgShape::Ellipse {
                        cx: *cx,
                        cy: *cy,
                        rx,
                        ry,
                        fill: *fill,
                    };
                }
                *r = rx;
            }
            SvgShape::Ellipse { cx, cy, rx, ry, .. } => {
                (*cx, *cy) = self.point((*cx, *cy));
                (*rx, *ry) = sides(*rx, *ry);
            }
            SvgShape::Rect { x, y, w, h, .. } => {
                let (a, b) = (self.point((*x, *y)), self.point((*x + *w, *y + *h)));
                (*x, *y) = (a.0.min(b.0), a.1.min(b.1));
                (*w, *h) = ((a.0 - b.0).abs(), (a.1 - b.1).abs());
            }
            SvgShape::Text { size, .. } => {
                let grown = *size * self.sy.abs();
                let middle = self.point(text_middle(&shape));
                if let SvgShape::Text { size, .. } = &mut shape {
                    *size = grown;
                }
                center_text(&mut shape, middle);
            }
        }
        shape
    }
}

pub(super) fn area(points: &[Point]) -> (f32, f32, f32, f32) {
    let first = points.first().copied().unwrap_or_default();
    (points.iter()).fold((first.0, first.1, first.0, first.1), |a, p| {
        (a.0.min(p.0), a.1.min(p.1), a.2.max(p.0), a.3.max(p.1))
    })
}

/// Os pontos do contorno de uma forma, seguidos. Num texto, a caixa das letras.
pub(super) fn outline(shape: &SvgShape) -> Vec<Point> {
    let round = |cx: f32, cy: f32, rx: f32, ry: f32| {
        (0..=24).map(move |i| {
            // O último ponto é o primeiro, sem diferença nenhuma: a linha fica fechada.
            let (sin, cos) = ((i % 24) as f32 * std::f32::consts::TAU / 24.0).sin_cos();
            (cx + rx * cos, cy + ry * sin)
        })
    };
    match shape {
        SvgShape::Line { x1, y1, x2, y2, .. } => vec![(*x1, *y1), (*x2, *y2)],
        SvgShape::Polyline { points } => points.clone(),
        SvgShape::Polygon { points, .. } => points.iter().chain(points.first()).copied().collect(),
        SvgShape::Circle { cx, cy, r, .. } => round(*cx, *cy, *r, *r).collect(),
        SvgShape::Ellipse { cx, cy, rx, ry, .. } => round(*cx, *cy, *rx, *ry).collect(),
        SvgShape::Rect { x, y, w, h, .. } => {
            vec![(*x, *y), (x + w, *y), (x + w, y + h), (*x, y + h), (*x, *y)]
        }
        SvgShape::Text {
            x,
            y,
            text,
            size,
            rotation,
            ..
        } => {
            let (sin, cos) = rotation.to_radians().sin_cos();
            let (w, h) = (text_width(text, *size), size * CAPITALS);
            [(0.0, 0.0), (w, 0.0), (w, -h), (0.0, -h), (0.0, 0.0)]
                .map(|(a, b)| (x + a * cos - b * sin, y + a * sin + b * cos))
                .to_vec()
        }
    }
}
