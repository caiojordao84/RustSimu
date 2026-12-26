//! O editor de símbolos: os dois desenhos de um símbolo (em repouso e acionado), os bornes, as
//! ferramentas, a seleção e o desfazer.
//!
//! As medidas são as dos desenhos, [`MODULE`] por módulo da folha. A interface diz onde se tocou e
//! se arrastou ([`SymbolEditor::tap`], [`SymbolEditor::start_drag`]) e mostra a [`Picture`].

mod change;
mod drag;
mod draw;
mod figure;
mod history;
mod picture;
mod select;
#[cfg(test)]
mod tests;

use std::collections::BTreeSet;

use history::Past;
use select::joined;

use super::drawing::{self, Map, Point, Sketch};
use super::{Symbol, Terminal, MODULE, STEP, UNIT};
use crate::symbols::svg_symbol::{SvgFill, SvgShape};
use crate::text::failure::Failure;

pub use figure::{Arc, Figure, Handle};
pub use history::Unsaved;
pub use picture::{grid, Ink, Layer, Mark, Picture};

/// Os passos da grelha fina que se podem escolher.
pub const STEPS: [i32; 4] = [8, 4, 2, 1];
/// As espessuras que se escolhem com um toque, em relação ao traço normal.
pub const WIDTHS: [f32; 3] = [0.75, 1.0, 1.5];
/// As alturas das letras: as dos textos da folha.
pub const TEXT_SIZES: [f32; 4] = {
    let sizes = crate::sheet::labels::TEXT_SIZES;
    let unit = UNIT as f32;
    [
        sizes[0] * unit,
        sizes[1] * unit,
        sizes[2] * unit,
        sizes[3] * unit,
    ]
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tool {
    #[default]
    Select,
    Line,
    /// Linha com vários cantos; no primeiro ponto fecha-se numa figura.
    Polyline,
    Rect,
    /// Do centro para fora.
    Circle,
    /// Meia volta entre dois pontos; a altura muda-se depois pela pega do meio.
    Arc,
    Text,
    Terminal,
}

impl Tool {
    pub const ALL: [Self; 8] = [
        Self::Select,
        Self::Line,
        Self::Polyline,
        Self::Rect,
        Self::Circle,
        Self::Arc,
        Self::Text,
        Self::Terminal,
    ];
}

/// Uma forma do desenho à vista ou um borne, pelo número de ordem.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Pick {
    Shape(usize),
    Terminal(usize),
}

/// Com que se toca na tela.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct How {
    /// Folga à volta do ponto, nas medidas do desenho.
    pub reach: f32,
    /// O rato arrasta uma forma por escolher e abre uma caixa no vazio; um dedo move a vista.
    pub mouse: bool,
    /// Junta à seleção.
    pub add: bool,
    /// Arrastar leva uma cópia.
    pub copy: bool,
    /// Endireita as linhas e iguala os lados.
    pub straight: bool,
    /// Escolhe o que está por baixo.
    pub under: bool,
}

/// O que um toque ou o fim de um arrasto fez.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Done {
    Nothing,
    /// Mudou a seleção ou o que se está a desenhar.
    Shown,
    Changed,
    /// Há um texto novo, à espera das letras.
    Text,
}

/// Como se desenha o que é novo.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Style {
    width: f32,
    dashed: bool,
    alert: bool,
    fill: SvgFill,
    size: f32,
}

#[derive(Debug, Clone, Default, PartialEq)]
struct Content {
    idle: Vec<Figure>,
    /// O desenho da peça acionada; sem ele, é o mesmo com outra cor.
    active: Option<Vec<Figure>>,
    terminals: Vec<Terminal>,
    /// A peça nossa que ele é, que fixa quantos bornes tem; vazia, é só um desenho.
    like: String,
}

/// O gesto em curso.
#[derive(Debug, Clone, PartialEq, Default)]
enum Doing {
    #[default]
    Nothing,
    /// A desenhar: os pontos já marcados e onde está agora o rato ou o dedo.
    Drawing {
        points: Vec<Point>,
        to: Point,
    },
    /// A mover o que está escolhido, desde `start`. Com uma cópia, `before` ainda não a tem.
    Moving {
        from: Point,
        before: Past,
        start: Past,
    },
    /// A puxar uma pega da forma, ou da caixa à volta de várias.
    Pulling {
        handle: Handle,
        before: Past,
    },
    Boxing {
        from: Point,
        to: Point,
        add: bool,
    },
}

/// O que uma forma é, para lhe dar um nome.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Line,
    Polyline,
    Arc,
    /// Uma linha de vários cantos fechada.
    Polygon,
    Circle,
    Ellipse,
    Rect,
    Text,
}

/// Uma medida para mostrar em números.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Measure {
    /// Um sítio do desenho.
    At(Point),
    /// Largura e altura.
    Size(Point),
}

/// O que o painel mostra: o que está escolhido ou, sem nada escolhido, o que se vai desenhar.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Look {
    pub shapes: usize,
    pub terminals: usize,
    /// O que é a forma escolhida, se é uma só.
    pub kind: Option<Kind>,
    /// Há traço para mudar (um texto não tem).
    pub stroke: bool,
    /// `None`: as formas escolhidas não são iguais nisto.
    pub width: Option<f32>,
    pub alert: bool,
    /// `None`: não se aplica.
    pub dashed: Option<bool>,
    pub fillable: bool,
    pub fill: Option<SvgFill>,
    pub closed: Option<bool>,
    /// O texto escolhido e a altura das letras.
    pub text: Option<String>,
    pub size: Option<f32>,
    /// O borne escolhido.
    pub terminal: Option<usize>,
}

/// Um símbolo aberto no editor.
#[derive(Debug, Clone)]
pub struct SymbolEditor {
    /// O que não se desfaz: o nome, o grupo.
    symbol: Symbol,
    now: Content,
    /// Onde estavam os bornes ao abrir; `None` num símbolo por começar.
    places: Option<Vec<Point>>,
    /// Está à vista o desenho da peça acionada.
    active: bool,
    chosen: BTreeSet<Pick>,
    saved: (String, Content),
    undo: Vec<Past>,
    redo: Vec<Past>,
    /// Escrever várias letras ou carregar várias vezes numa seta é um passo só.
    merging: Option<&'static str>,
    tool: Tool,
    style: Style,
    step: i32,
    /// O outro desenho aparece por trás.
    pub ghost: bool,
    doing: Doing,
    /// Onde o rato marcaria um ponto.
    hover: Option<Point>,
    /// Rodar quatro vezes volta ao mesmo sítio: o centro só muda com a seleção.
    pivot: Option<Point>,
}

/// As formas de um desenho lido, com os textos todos à medida exata.
fn figures(sketch: Sketch) -> Vec<Figure> {
    let pairs = sketch.shapes.into_iter().zip(sketch.pens);
    let exact = pairs.map(|(mut shape, pen)| {
        // Os textos antigos têm o `y` no topo das letras e metade do tamanho.
        if let SvgShape::Text { y, size, exata, .. } = &mut shape {
            if !*exata {
                *size *= 2.0;
                *y += *size * 0.78;
                *exata = true;
            }
        }
        Figure { shape, pen }
    });
    exact.collect()
}

fn text_of(figures: &[Figure]) -> String {
    let some = figures.iter().filter(|f| !f.is_blank());
    let (shapes, pens): (Vec<_>, Vec<_>) = some.map(|f| (f.shape.clone(), f.pen)).unzip();
    if shapes.is_empty() {
        return String::new();
    }
    Sketch::ours(shapes, pens).write()
}

impl SymbolEditor {
    /// Abre um símbolo. Sem desenho, começa em branco.
    pub fn open(symbol: Symbol) -> Result<Self, Failure> {
        let read = |text: &str| match text.trim() {
            "" => Ok(Vec::new()),
            text => drawing::read(text).map(figures),
        };
        let now = Content {
            idle: read(&symbol.drawing)?,
            active: match symbol.active.trim() {
                "" => None,
                text => Some(read(text)?),
            },
            terminals: symbol.terminals.clone(),
            like: symbol.like.clone(),
        };
        let places = now.terminals.iter().map(place).collect();
        let started = !now.idle.is_empty() || !now.terminals.is_empty();
        Ok(Self {
            saved: (symbol.name.clone(), now.clone()),
            places: started.then_some(places),
            symbol,
            now,
            active: false,
            chosen: BTreeSet::new(),
            undo: Vec::new(),
            redo: Vec::new(),
            merging: None,
            tool: Tool::Select,
            style: Style {
                width: 1.0,
                dashed: false,
                alert: false,
                fill: SvgFill::None,
                size: TEXT_SIZES[1],
            },
            step: STEPS[0],
            ghost: true,
            doing: Doing::Nothing,
            hover: None,
            pivot: None,
        })
    }

    // --- O símbolo --------------------------------------------------------------------------

    pub fn name(&self) -> &str {
        &self.symbol.name
    }

    pub fn set_name(&mut self, name: &str) {
        self.symbol.name = name.to_string();
    }

    /// A peça nossa que ele é, que fixa quantos bornes tem.
    pub fn like(&self) -> &str {
        &self.now.like
    }

    /// Faz dele o desenho de uma peça nossa, ou só um desenho com `like` vazio. Os bornes passam a
    /// ser os dela: os que já há ficam onde estão, se são tantos como os dela; senão, vão todos para
    /// os lugares que têm na peça.
    pub fn set_part(&mut self, like: &str) {
        self.cancel();
        self.edit(None, |e| {
            let Some(part) = super::base(like) else {
                e.now.like.clear();
                return;
            };
            e.now.like = like.to_string();
            let ours = super::terminals_of(part);
            if e.now.terminals.len() != ours.len() {
                e.now.terminals = ours;
                e.clear();
                return;
            }
            for (i, (t, o)) in e.now.terminals.iter_mut().zip(ours).enumerate() {
                // Um nome que o utilizador escreveu é para ficar.
                if t.name == (i + 1).to_string() {
                    t.name = o.name;
                }
            }
        });
    }

    pub fn terminals(&self) -> &[Terminal] {
        &self.now.terminals
    }

    /// Há alterações por salvar.
    pub fn is_modified(&self) -> bool {
        self.symbol.name != self.saved.0 || self.now != self.saved.1
    }

    pub fn mark_saved(&mut self) {
        self.saved = (self.symbol.name.clone(), self.now.clone());
    }

    /// O símbolo para guardar numa biblioteca.
    pub fn symbol(&self) -> Result<Symbol, Failure> {
        let out = self.draft();
        if out.drawing.is_empty() {
            return Err(crate::failure!("O desenho não tem linhas nem figuras."));
        }
        Ok(out)
    }

    /// O desenho no sítio da peça: mudar tudo de lugar no editor não a tira do cursor nem mexe nos
    /// fios de quem já a usa.
    fn settled(&self) -> Content {
        let now: Vec<Point> = self.now.terminals.iter().map(place).collect();
        let shift = match (&self.places, now.first()) {
            // Outra peça, com outros bornes.
            (Some(places), _) if places.len() != now.len() => (0.0, 0.0),
            // Os bornes continuam onde estavam, se só mudaram todos juntos.
            (Some(places), _) => {
                let mut by = (now.iter().zip(places)).map(|(t, o)| (o.0 - t.0, o.1 - t.1));
                let first = by.next().unwrap_or_default();
                match by.all(|d| d == first) {
                    true => first,
                    false => (0.0, 0.0),
                }
            }
            // Num símbolo novo, a peça segura-se pelo primeiro borne, como a nossa.
            (None, Some(first)) => {
                let ours = super::base(&self.now.like).map(super::terminals_of);
                let ours = ours.and_then(|t| t.first().map(place));
                let to = ours.unwrap_or_default();
                (to.0 - first.0, to.1 - first.1)
            }
            // Sem bornes, pelo canto, se foi desenhado longe da origem.
            (None, None) => {
                let (x0, y0, x1, y1) = area_of(&self.now.idle).unwrap_or_default();
                let step = STEP as f32;
                let near = |a: f32, b: f32| a <= step && b >= -step;
                match near(x0, x1) && near(y0, y1) {
                    true => (0.0, 0.0),
                    false => on_grid((-x0, -y0), step),
                }
            }
        };
        let mut out = self.now.clone();
        if shift == (0.0, 0.0) {
            return out;
        }
        let map = Map::shift(shift);
        for figure in out.idle.iter_mut().chain(out.active.iter_mut().flatten()) {
            *figure = figure.mapped(&map);
        }
        for t in &mut out.terminals {
            put_at(t, map.point(place(t)));
        }
        out
    }

    // --- O desenho à vista --------------------------------------------------------------------

    pub fn shows_active(&self) -> bool {
        self.active
    }

    /// Mostra o desenho em repouso ou o da peça acionada.
    pub fn show_active(&mut self, active: bool) {
        if self.active != active {
            self.cancel();
            self.active = active;
            self.clear();
        }
    }

    /// A peça acionada tem um desenho dela.
    pub fn has_active(&self) -> bool {
        self.now.active.is_some()
    }

    /// Começa o desenho da peça acionada, a partir do outro ou em branco.
    pub fn start_active(&mut self, copy: bool) {
        self.edit(None, |e| {
            if e.now.active.is_none() {
                e.now.active = Some(match copy {
                    true => e.now.idle.clone(),
                    false => Vec::new(),
                });
            }
        });
    }

    /// Tira-lhe o desenho: acionada, volta a ser a mesma com outra cor.
    pub fn remove_active(&mut self) {
        self.edit(None, |e| {
            e.now.active = None;
            e.chosen.clear();
        });
    }

    /// Acionada e sem desenho próprio, não há o que mudar.
    pub fn is_editable(&self) -> bool {
        !self.active || self.now.active.is_some()
    }

    /// Ainda não há nada desenhado no desenho à vista.
    pub fn is_blank(&self) -> bool {
        self.shown().is_empty()
    }

    fn shown(&self) -> &[Figure] {
        match &self.now.active {
            Some(active) if self.active => active,
            _ => &self.now.idle,
        }
    }

    fn shown_mut(&mut self) -> &mut Vec<Figure> {
        match &mut self.now.active {
            Some(active) if self.active => active,
            _ => &mut self.now.idle,
        }
    }

    /// O outro desenho, para o ver por trás.
    fn behind(&self) -> &[Figure] {
        match &self.now.active {
            Some(active) if !self.active => active,
            Some(_) => &self.now.idle,
            None => &[],
        }
    }

    /// Caixa `(x, y, largura, altura)` do que há para ver: os dois desenhos e os bornes, com
    /// margem. Em branco, o tamanho de um contacto.
    pub fn area(&self) -> (f32, f32, f32, f32) {
        let module = MODULE as f32;
        let places = self.now.terminals.iter().map(place);
        let places = places.map(|(x, y)| (x, y, x, y));
        let drawn = [Some(&self.now.idle), self.now.active.as_ref()];
        let drawn = drawn.into_iter().flatten().filter_map(|f| area_of(f));
        let (x0, y0, x1, y1) =
            (places.chain(drawn).reduce(joined)).unwrap_or((-module, 0.0, module, 2.0 * module));
        let margin = module / 2.0;
        (x0 - margin, y0 - margin, x1 - x0 + module, y1 - y0 + module)
    }

    // --- Desfazer -----------------------------------------------------------------------------

    // --- A ferramenta e a grelha ----------------------------------------------------------------

    pub fn tool(&self) -> Tool {
        self.tool
    }

    pub fn set_tool(&mut self, tool: Tool) {
        self.cancel();
        self.tool = tool;
        self.hover = None;
        if tool != Tool::Select {
            self.clear();
        }
    }

    pub fn step(&self) -> i32 {
        self.step
    }

    pub fn set_step(&mut self, step: i32) {
        if STEPS.contains(&step) {
            self.step = step;
        }
    }

    // --- A seleção ------------------------------------------------------------------------------

    // --- Tocar e arrastar -------------------------------------------------------------------------

    // --- Mudar o que está escolhido -----------------------------------------------------------------

    /// Caixa `(x0, y0, x1, y1)` do que está escolhido.
    pub fn chosen_area(&self) -> Option<(f32, f32, f32, f32)> {
        let marks = self.chosen.iter().filter_map(|pick| match pick {
            Pick::Terminal(i) => self.now.terminals.get(*i).map(place),
            Pick::Shape(_) => None,
        });
        let marks = marks.map(|(x, y)| (x, y, x, y));
        let figures = self.chosen_figures().map(Figure::area);
        figures.chain(marks).reduce(joined)
    }

    /// O que o painel mostra.
    pub fn look(&self) -> Look {
        let shapes: Vec<&Figure> = self.chosen_figures().collect();
        let terminals = self.chosen.len() - shapes.len();
        let mut out = Look {
            shapes: shapes.len(),
            terminals,
            ..Default::default()
        };
        if let (1, Some(Pick::Terminal(i))) = (self.chosen.len(), self.chosen.first()) {
            out.terminal = Some(*i);
        }
        if shapes.is_empty() {
            let style = self.style;
            out.stroke = !matches!(self.tool, Tool::Select | Tool::Text | Tool::Terminal);
            out.width = Some(style.width);
            out.alert = style.alert;
            let dashable = matches!(self.tool, Tool::Line | Tool::Rect);
            out.dashed = dashable.then_some(style.dashed);
            out.fillable = matches!(self.tool, Tool::Rect | Tool::Circle);
            out.fill = Some(style.fill);
            out.size = (self.tool == Tool::Text).then_some(style.size);
            return out;
        }
        let is_text = |f: &&Figure| matches!(f.shape, SvgShape::Text { .. });
        let lines: Vec<&&Figure> = shapes.iter().filter(|f| !is_text(f)).collect();
        out.stroke = !lines.is_empty();
        out.width = same(lines.iter().map(|f| f.pen.width));
        out.alert = shapes.iter().all(|f| f.pen.alert);
        let mut dashed = shapes.iter().filter_map(|f| f.dashed()).peekable();
        out.dashed = dashed.peek().is_some().then(|| dashed.all(|d| d));
        let fills: Vec<SvgFill> = shapes.iter().filter_map(|f| f.fill()).collect();
        out.fillable = !fills.is_empty();
        out.fill = same(fills.into_iter());
        if let [one] = shapes[..] {
            out.kind = Some(one.kind());
            out.closed = one.closed();
            if let SvgShape::Text { text, .. } = &one.shape {
                out.text = Some(text.clone());
            }
        }
        let sizes = shapes.iter().filter_map(|f| match f.shape {
            SvgShape::Text { size, .. } => Some(size),
            _ => None,
        });
        out.size = same(sizes);
        out
    }
}

/// O valor, se são todos iguais.
fn same<T: PartialEq>(mut all: impl Iterator<Item = T>) -> Option<T> {
    let first = all.next()?;
    all.all(|v| v == first).then_some(first)
}

fn place(t: &Terminal) -> Point {
    (t.x as f32, t.y as f32)
}

fn put_at(t: &mut Terminal, (x, y): Point) {
    (t.x, t.y) = (x.round() as i32, y.round() as i32);
}

fn far(a: Point, b: Point) -> f32 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

fn on_grid(p: Point, step: f32) -> Point {
    ((p.0 / step).round() * step, (p.1 / step).round() * step)
}

fn area_of(figures: &[Figure]) -> Option<(f32, f32, f32, f32)> {
    figures.iter().map(Figure::area).reduce(joined)
}
