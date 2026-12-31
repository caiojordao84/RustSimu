//! Lista de formas de uma folha, sem interface gráfica.
//!
//! O desenho da folha (`sheet_view`) escreve aqui linhas, caminhos, textos e
//! preenchimentos, em pixels do ecrã. A aplicação reproduz a lista com o seu motor de
//! desenho. A forma da API segue a do `canvas` do Iced 0.13, de onde o desenho veio.

use std::sync::Arc;

pub mod changes;

/// Cor RGBA, componentes de 0 a 1.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Color {
    pub const BLACK: Self = Self::from_rgb(0.0, 0.0, 0.0);
    pub const WHITE: Self = Self::from_rgb(1.0, 1.0, 1.0);

    pub const fn from_rgb(r: f32, g: f32, b: f32) -> Self {
        Self { r, g, b, a: 1.0 }
    }

    pub const fn from_rgba(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }

    pub fn from_rgb8(r: u8, g: u8, b: u8) -> Self {
        Self::from_rgb(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0)
    }

    /// `0xRRGGBB`.
    pub fn from_hex(rgb: u32) -> Self {
        Self::from_rgb8((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
    }

    pub fn into_rgba8(self) -> [u8; 4] {
        let c = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        [c(self.r), c(self.g), c(self.b), c(self.a)]
    }

    /// `0xRRGGBB`, sem a transparência.
    pub fn hex(self) -> u32 {
        let [r, g, b, _] = self.into_rgba8();
        u32::from_be_bytes([0, r, g, b])
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

impl Point {
    pub const ORIGIN: Self = Self::new(0.0, 0.0);

    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Size {
    pub width: f32,
    pub height: f32,
}

impl Size {
    pub const fn new(width: f32, height: f32) -> Self {
        Self { width, height }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vector {
    pub x: f32,
    pub y: f32,
}

impl Vector {
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}

/// Passo de um caminho.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PathStep {
    MoveTo(Point),
    LineTo(Point),
    /// Arco de círculo, ângulos em radianos.
    Arc {
        center: Point,
        radius: f32,
        start: f32,
        end: f32,
    },
    Close,
}

/// Caminho: linhas e arcos, aberto ou fechado.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Path {
    pub steps: Vec<PathStep>,
}

/// Construtor de caminhos.
#[derive(Debug, Default)]
pub struct Builder {
    steps: Vec<PathStep>,
}

impl Builder {
    pub fn move_to(&mut self, p: Point) {
        self.steps.push(PathStep::MoveTo(p));
    }

    pub fn line_to(&mut self, p: Point) {
        self.steps.push(PathStep::LineTo(p));
    }

    pub fn arc(&mut self, center: Point, radius: f32, start: f32, end: f32) {
        self.steps.push(PathStep::Arc {
            center,
            radius,
            start,
            end,
        });
    }

    pub fn close(&mut self) {
        self.steps.push(PathStep::Close);
    }

    pub fn circle(&mut self, center: Point, radius: f32) {
        self.move_to(Point::new(center.x + radius, center.y));
        self.arc(center, radius, 0.0, std::f32::consts::TAU);
        self.close();
    }

    pub fn rectangle(&mut self, p: Point, s: Size) {
        self.move_to(p);
        self.line_to(Point::new(p.x + s.width, p.y));
        self.line_to(Point::new(p.x + s.width, p.y + s.height));
        self.line_to(Point::new(p.x, p.y + s.height));
        self.close();
    }

    pub fn build(self) -> Path {
        Path { steps: self.steps }
    }
}

impl Path {
    pub fn new(f: impl FnOnce(&mut Builder)) -> Self {
        let mut b = Builder::default();
        f(&mut b);
        b.build()
    }

    pub fn line(a: Point, b: Point) -> Self {
        Self::new(|p| {
            p.move_to(a);
            p.line_to(b);
        })
    }

    pub fn rectangle(p: Point, s: Size) -> Self {
        Self::new(|b| b.rectangle(p, s))
    }

    pub fn circle(center: Point, radius: f32) -> Self {
        Self::new(|b| b.circle(center, radius))
    }

    pub fn rounded_rectangle(p: Point, s: Size, radius: f32) -> Self {
        use std::f32::consts::{FRAC_PI_2, PI};
        let r = radius.min(s.width / 2.0).min(s.height / 2.0).max(0.0);
        Self::new(|b| {
            let (x0, y0, x1, y1) = (p.x, p.y, p.x + s.width, p.y + s.height);
            b.move_to(Point::new(x0 + r, y0));
            b.line_to(Point::new(x1 - r, y0));
            b.arc(Point::new(x1 - r, y0 + r), r, -FRAC_PI_2, 0.0);
            b.line_to(Point::new(x1, y1 - r));
            b.arc(Point::new(x1 - r, y1 - r), r, 0.0, FRAC_PI_2);
            b.line_to(Point::new(x0 + r, y1));
            b.arc(Point::new(x0 + r, y1 - r), r, FRAC_PI_2, PI);
            b.line_to(Point::new(x0, y0 + r));
            b.arc(Point::new(x0 + r, y0 + r), r, PI, PI + FRAC_PI_2);
            b.close();
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LineCap {
    #[default]
    Butt,
    Square,
    Round,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LineJoin {
    #[default]
    Miter,
    Round,
    Bevel,
}

/// Tracejado: comprimentos alternados de traço e intervalo.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct LineDash<'a> {
    pub segments: &'a [f32],
    pub offset: usize,
}

/// Traço; a cor é sempre sólida.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stroke<'a> {
    pub color: Color,
    pub width: f32,
    pub line_cap: LineCap,
    pub line_join: LineJoin,
    pub line_dash: LineDash<'a>,
}

impl Default for Stroke<'_> {
    fn default() -> Self {
        Self {
            color: Color::BLACK,
            width: 1.0,
            line_cap: LineCap::default(),
            line_join: LineJoin::default(),
            line_dash: LineDash::default(),
        }
    }
}

impl<'a> Stroke<'a> {
    pub fn with_color(self, color: Color) -> Self {
        Self { color, ..self }
    }

    pub fn with_width(self, width: f32) -> Self {
        Self { width, ..self }
    }

    pub fn with_line_cap(self, line_cap: LineCap) -> Self {
        Self { line_cap, ..self }
    }
}

/// Traço guardado na lista, com o tracejado copiado.
#[derive(Debug, Clone, PartialEq)]
pub struct OwnedStroke {
    pub color: Color,
    pub width: f32,
    pub line_cap: LineCap,
    pub line_join: LineJoin,
    pub dash: Vec<f32>,
    pub dash_offset: usize,
}

impl From<Stroke<'_>> for OwnedStroke {
    fn from(s: Stroke<'_>) -> Self {
        Self {
            color: s.color,
            width: s.width,
            line_cap: s.line_cap,
            line_join: s.line_join,
            dash: s.line_dash.segments.to_vec(),
            dash_offset: s.line_dash.offset,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Family {
    /// A letra por omissão da interface.
    #[default]
    Default,
    /// Inter.
    Ui,
    /// JetBrains Mono.
    Mono,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Weight {
    #[default]
    Normal,
    Bold,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Font {
    pub family: Family,
    pub weight: Weight,
}

impl Font {
    pub const UI: Self = Self {
        family: Family::Ui,
        weight: Weight::Normal,
    };
    pub const MONO: Self = Self {
        family: Family::Mono,
        weight: Weight::Normal,
    };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Horizontal {
    #[default]
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Vertical {
    #[default]
    Top,
    Center,
    Bottom,
}

/// Texto numa linha; `position` é o canto dado pelos alinhamentos.
#[derive(Debug, Clone, PartialEq)]
pub struct Text {
    pub content: String,
    pub position: Point,
    pub color: Color,
    /// Altura da letra em pixels.
    pub size: f32,
    pub font: Font,
    pub horizontal_alignment: Horizontal,
    pub vertical_alignment: Vertical,
}

impl Default for Text {
    fn default() -> Self {
        Self {
            content: String::new(),
            position: Point::ORIGIN,
            color: Color::BLACK,
            size: 16.0,
            font: Font::default(),
            horizontal_alignment: Horizontal::Left,
            vertical_alignment: Vertical::Top,
        }
    }
}

/// Uma imagem já em píxeis, RGBA sem pré-multiplicar.
#[derive(Debug, Clone)]
pub struct Picture {
    /// Identifica o conteúdo, para o motor de desenho não a carregar outra vez.
    pub id: u64,
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

impl PartialEq for Picture {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

/// Uma operação da lista, pela ordem de desenho.
#[derive(Debug, Clone, PartialEq)]
pub enum Shape {
    Fill(Path, Color),
    Stroke(Path, OwnedStroke),
    Text(Text),
    Image(Arc<Picture>, Point, Size),
    /// Guarda a transformação atual.
    Save,
    /// Volta à última transformação guardada.
    Restore,
    Translate(Vector),
    /// Radianos, no sentido dos ponteiros do relógio (y para baixo).
    Rotate(f32),
}

/// Recolhe as formas de uma folha.
#[derive(Debug, Clone, Default)]
pub struct Frame {
    size: Size,
    pub shapes: Vec<Shape>,
}

impl Frame {
    pub fn new(size: Size) -> Self {
        Self {
            size,
            shapes: Vec::new(),
        }
    }

    pub fn size(&self) -> Size {
        self.size
    }

    pub fn fill(&mut self, path: &Path, color: Color) {
        self.shapes.push(Shape::Fill(path.clone(), color));
    }

    pub fn fill_rectangle(&mut self, p: Point, s: Size, color: Color) {
        self.fill(&Path::rectangle(p, s), color);
    }

    pub fn stroke(&mut self, path: &Path, stroke: Stroke<'_>) {
        self.shapes
            .push(Shape::Stroke(path.clone(), OwnedStroke::from(stroke)));
    }

    pub fn fill_text(&mut self, text: Text) {
        self.shapes.push(Shape::Text(text));
    }

    pub fn image(&mut self, picture: Arc<Picture>, p: Point, s: Size) {
        self.shapes.push(Shape::Image(picture, p, s));
    }

    pub fn translate(&mut self, v: Vector) {
        self.shapes.push(Shape::Translate(v));
    }

    pub fn rotate(&mut self, radians: f32) {
        self.shapes.push(Shape::Rotate(radians));
    }

    pub fn with_save(&mut self, f: impl FnOnce(&mut Self)) {
        self.shapes.push(Shape::Save);
        f(self);
        self.shapes.push(Shape::Restore);
    }
}

/// Largura de um carácter em relação à altura da letra.
pub(crate) const CHAR_WIDTH: f32 = 0.62;

/// Ponto da folha, em unidades, e a parte do texto que lá fica.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Place {
    pub x: f32,
    pub y: f32,
    pub h: Horizontal,
    pub v: Vertical,
}

impl Place {
    /// O canto superior esquerdo do texto.
    pub(crate) fn corner(x: f32, y: f32) -> Self {
        Self {
            x,
            y,
            h: Horizontal::Left,
            v: Vertical::Top,
        }
    }

    /// O texto a meia altura de `y`.
    pub(crate) fn level(x: f32, y: f32, h: Horizontal) -> Self {
        Self {
            x,
            y,
            h,
            v: Vertical::Center,
        }
    }

    /// Canto superior esquerdo de um texto de `chars` caracteres com letra de altura `size`.
    pub fn top_left(&self, chars: usize, size: f32) -> (f32, f32) {
        let w = chars as f32 * size * CHAR_WIDTH;
        let x = match self.h {
            Horizontal::Left => self.x,
            Horizontal::Center => self.x - w / 2.0,
            Horizontal::Right => self.x - w,
        };
        let y = match self.v {
            Vertical::Top => self.y,
            Vertical::Center => self.y - size / 2.0,
            Vertical::Bottom => self.y - size,
        };
        (x, y)
    }

    /// Para um `<text>` de SVG: x e linha de base em pixels, e o atributo `text-anchor`.
    pub fn svg(&self, scale: f32, font_px: f32) -> (f32, f32, &'static str) {
        let baseline = match self.v {
            Vertical::Top => 0.78,
            Vertical::Center => 0.33,
            Vertical::Bottom => -0.22,
        };
        let anchor = match self.h {
            Horizontal::Left => "",
            Horizontal::Center => r#" text-anchor="middle""#,
            Horizontal::Right => r#" text-anchor="end""#,
        };
        (self.x * scale, self.y * scale + font_px * baseline, anchor)
    }
}

#[cfg(test)]
mod tests;
