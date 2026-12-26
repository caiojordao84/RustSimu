//! O papel onde o guia se desenha: textos medidos, caixas, ícones e a tela do editor, em SVG.

use std::fmt::Write;
use std::sync::LazyLock;

use ttf_parser::Face;

use crate::app::gpu::INTER_BOLD;
use rustsimu_core::base::encoding::xml_escape;
use rustsimu_core::base::letters::INTER_FONT_DATA;
use rustsimu_core::library::libraries::editor::{self, Ink, SymbolEditor};
use rustsimu_core::sheet::viewport::View;

// As cores do tema claro (`ui/controls/controls.slint`).
pub const INK: &str = "#1C1C1A";
pub const SOFT: &str = "#5E5C55";
pub const PRIMARY: &str = "#1D5FD1";
pub const ACCENT: &str = "#B4410F";
pub const DANGER: &str = "#B42318";
pub const SURFACE: &str = "#F7F6F3";
pub const WHITE: &str = "#FFFFFF";
pub const BORDER: &str = "#DAD8D1";
pub const STRONG: &str = "#C9C7BF";
pub const SELECTED: &str = "#E1E9F7";
pub const CANVAS: &str = "#E6E4DE";

pub type Point = (f32, f32);

/// As letras embutidas: a normal e a negrita.
static LETTERS: LazyLock<[Option<Face<'static>>; 2]> =
    LazyLock::new(|| [INTER_FONT_DATA, INTER_BOLD].map(|f| Face::parse(f, 0).ok()));

/// Largura de um texto.
pub fn width(text: &str, size: f32, bold: bool) -> f32 {
    let Some(face) = &LETTERS[usize::from(bold)] else {
        return text.chars().count() as f32 * size * 0.6;
    };
    let glyphs = text.chars().filter_map(|c| face.glyph_index(c));
    let units: f32 = glyphs
        .filter_map(|g| face.glyph_hor_advance(g))
        .map(f32::from)
        .sum();
    units * size / f32::from(face.units_per_em())
}

/// O início, o meio ou o fim de um texto.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum At {
    Start,
    Middle,
    End,
}

/// Como se escreve.
#[derive(Debug, Clone, Copy)]
pub struct Pen {
    pub size: f32,
    pub color: &'static str,
    pub bold: bool,
    pub at: At,
    /// De uma linha à seguinte, em relação ao tamanho.
    pub lead: f32,
}

pub const fn pen(size: f32, color: &'static str) -> Pen {
    Pen {
        size,
        color,
        bold: false,
        at: At::Start,
        lead: 1.42,
    }
}

impl Pen {
    pub const fn bold(self) -> Self {
        Self { bold: true, ..self }
    }

    /// Com as linhas juntas, como na janela do programa.
    pub const fn tight(self) -> Self {
        Self { lead: 1.21, ..self }
    }

    pub const fn middle(self) -> Self {
        Self {
            at: At::Middle,
            ..self
        }
    }

    pub const fn end(self) -> Self {
        Self {
            at: At::End,
            ..self
        }
    }
}

/// Uma caixa.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Area {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

pub const fn area(x: f32, y: f32, w: f32, h: f32) -> Area {
    Area { x, y, w, h }
}

impl Area {
    pub fn right(self) -> f32 {
        self.x + self.w
    }

    pub fn bottom(self) -> f32 {
        self.y + self.h
    }

    pub fn center(self) -> Point {
        (self.x + self.w / 2.0, self.y + self.h / 2.0)
    }

    /// Esta caixa com menos `by` de cada lado.
    pub fn inset(self, by: f32) -> Self {
        area(
            self.x + by,
            self.y + by,
            self.w - 2.0 * by,
            self.h - 2.0 * by,
        )
    }
}

/// Um desenho em SVG, a escrever.
#[derive(Default)]
pub struct Paper {
    pub out: String,
    clips: usize,
    /// Os textos que não couberam no sítio deles, para os testes.
    pub spilled: Vec<String>,
}

macro_rules! put {
    ($paper:expr, $($arg:tt)*) => {{
        let _ = write!($paper.out, $($arg)*);
    }};
}

impl Paper {
    // --- Textos -----------------------------------------------------------------------------

    /// Um texto numa linha, com a base das letras em `y`.
    pub fn text(&mut self, x: f32, y: f32, text: &str, pen: Pen) {
        self.runs(x, y, &[(text.to_string(), pen.bold)], pen);
    }

    /// Um texto numa linha, a meio da altura `y`.
    pub fn label(&mut self, x: f32, y: f32, text: &str, pen: Pen) {
        self.text(x, y + pen.size * 0.364, text, pen);
    }

    /// Como [`Self::label`], cortado se passa de `room`.
    pub fn label_in(&mut self, x: f32, y: f32, room: f32, text: &str, pen: Pen) {
        let fits = |s: &str| width(s, pen.size, pen.bold) <= room;
        let mut shown = text.to_string();
        if !fits(text) {
            let mut kept: Vec<char> = text.chars().collect();
            while kept.pop().is_some() {
                shown = kept.iter().collect::<String>().trim_end().to_string() + "…";
                if fits(&shown) {
                    break;
                }
            }
        }
        self.label(x, y, &shown, pen);
    }

    fn runs(&mut self, x: f32, y: f32, runs: &[(String, bool)], pen: Pen) {
        let anchor = match pen.at {
            At::Start => "",
            At::Middle => " text-anchor=\"middle\"",
            At::End => " text-anchor=\"end\"",
        };
        put!(
            self,
            "<text x=\"{x:.2}\" y=\"{y:.2}\" font-family=\"Inter\" font-size=\"{}\" fill=\"{}\" xml:space=\"preserve\"{anchor}>",
            pen.size,
            pen.color
        );
        for (text, bold) in runs {
            let text = xml_escape(text);
            match bold {
                true => put!(self, "<tspan font-weight=\"600\">{text}</tspan>"),
                false => put!(self, "{text}"),
            }
        }
        self.out.push_str("</text>\n");
    }

    /// Um parágrafo a partir do topo `y`, em linhas de `room`. O que está entre asteriscos fica a
    /// negrito. Devolve onde acaba.
    pub fn paragraph(&mut self, x: f32, y: f32, room: f32, text: &str, pen: Pen) -> f32 {
        let line = pen.size * pen.lead;
        let mut y = y;
        for runs in wrap(text, room, pen) {
            // As letras ficam a meio da linha.
            self.runs(x, y + line / 2.0 + pen.size * 0.364, &runs, pen);
            y += line;
        }
        y
    }

    /// Regista que `what` passou do sítio que tinha.
    pub fn check(&mut self, what: &str, end: f32, limit: f32) {
        if end > limit + 0.5 {
            self.spilled
                .push(format!("{what}: passa {:.0}", end - limit));
        }
    }

    // --- Formas -----------------------------------------------------------------------------

    /// Uma caixa de cantos redondos; sem contorno com `stroke` vazio.
    pub fn block(&mut self, a: Area, corner: f32, fill: &str, stroke: &str) {
        let line = match stroke {
            "" => String::new(),
            s => format!(" stroke=\"{s}\""),
        };
        // O contorno fica por dentro, como na janela.
        let a = if stroke.is_empty() { a } else { a.inset(0.5) };
        put!(
            self,
            "<rect x=\"{:.2}\" y=\"{:.2}\" width=\"{:.2}\" height=\"{:.2}\" rx=\"{corner}\" fill=\"{fill}\"{line}/>\n",
            a.x,
            a.y,
            a.w,
            a.h
        );
    }

    /// Uma sombra leve, para o que está por cima do resto.
    pub fn shadow(&mut self, a: Area, corner: f32) {
        for (grow, alpha) in [(7.0, 0.03), (4.0, 0.04), (1.5, 0.06)] {
            let g = a.inset(-grow);
            put!(
                self,
                "<rect x=\"{:.2}\" y=\"{:.2}\" width=\"{:.2}\" height=\"{:.2}\" rx=\"{:.1}\" fill=\"#000000\" fill-opacity=\"{alpha}\"/>\n",
                g.x,
                g.y + 3.0,
                g.w,
                g.h,
                corner + grow
            );
        }
    }

    pub fn line(&mut self, a: Point, b: Point, color: &str, thick: f32) {
        put!(
            self,
            "<path d=\"M{:.2} {:.2}L{:.2} {:.2}\" stroke=\"{color}\" stroke-width=\"{thick}\" fill=\"none\"/>\n",
            a.0,
            a.1,
            b.0,
            b.1
        );
    }

    pub fn path(&mut self, d: &str, attributes: &str) {
        put!(self, "<path d=\"{d}\" {attributes}/>\n");
    }

    /// Desenha com a origem em `at` e a escala `scale`.
    pub fn placed(&mut self, at: Point, scale: f32, draw: impl FnOnce(&mut Self)) {
        put!(
            self,
            "<g transform=\"translate({:.2} {:.2}) scale({scale})\">\n",
            at.0,
            at.1
        );
        draw(self);
        self.out.push_str("</g>\n");
    }

    /// Desenha só dentro de `a`.
    pub fn clipped(&mut self, a: Area, corner: f32, draw: impl FnOnce(&mut Self)) {
        self.clips += 1;
        put!(
            self,
            "<clipPath id=\"c{}\"><rect x=\"{:.2}\" y=\"{:.2}\" width=\"{:.2}\" height=\"{:.2}\" rx=\"{corner}\"/></clipPath><g clip-path=\"url(#c{})\">\n",
            self.clips,
            a.x,
            a.y,
            a.w,
            a.h,
            self.clips
        );
        draw(self);
        self.out.push_str("</g>\n");
    }

    /// Um ícone do programa, com o centro em `at`.
    pub fn icon(&mut self, svg: &str, at: Point, size: f32, color: &str) {
        let inside = svg.find("<svg").and_then(|start| {
            let from = start + svg[start..].find('>')? + 1;
            svg.get(from..svg.rfind("</svg>")?)
        });
        let scale = size / 24.0;
        put!(
            self,
            "<g transform=\"translate({:.2} {:.2}) scale({scale:.4})\" fill=\"none\" stroke=\"{color}\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\">{}</g>\n",
            at.0 - size / 2.0,
            at.1 - size / 2.0,
            inside.unwrap_or_default()
        );
    }

    /// Um desenho em SVG inteiro, à medida da caixa.
    pub fn picture(&mut self, svg: &str, a: Area) {
        let view = svg.split("viewBox=\"").nth(1).unwrap_or_default();
        self.nested(svg, view.split('"').next().unwrap_or_default(), a);
    }

    /// Só a parte `view` de um desenho em SVG, à medida da caixa.
    pub fn part_of(&mut self, svg: &str, view: Area, a: Area) {
        let view = format!("{} {} {} {}", view.x, view.y, view.w, view.h);
        self.nested(svg, &view, a);
    }

    fn nested(&mut self, svg: &str, view: &str, a: Area) {
        let Some(start) = svg.find("<svg") else {
            return;
        };
        let Some(end) = svg[start..].find('>') else {
            return;
        };
        let rest = &svg[start + end..];
        put!(
            self,
            "<svg x=\"{:.2}\" y=\"{:.2}\" width=\"{:.2}\" height=\"{:.2}\" viewBox=\"{view}\" font-family=\"Inter\"{rest}\n",
            a.x,
            a.y,
            a.w,
            a.h
        );
    }

    // --- Marcas do guia ---------------------------------------------------------------------

    /// O número de um passo ou de uma legenda, com o centro em `at`.
    pub fn number(&mut self, n: usize, at: Point) {
        put!(
            self,
            "<circle cx=\"{:.2}\" cy=\"{:.2}\" r=\"10.5\" fill=\"{ACCENT}\" stroke=\"{WHITE}\" stroke-width=\"1.5\"/>\n",
            at.0,
            at.1
        );
        self.label(at.0, at.1, &n.to_string(), pen(12.0, WHITE).bold().middle());
    }

    /// Uma tecla, a partir da esquerda e a meio da altura `y`. Devolve onde acaba.
    pub fn key(&mut self, x: f32, y: f32, name: &str) -> f32 {
        let wide = (width(name, 11.0, false) + 12.0).max(20.0);
        let a = area(x, y - 10.0, wide, 20.0);
        self.block(area(a.x, a.y + 1.5, a.w, a.h), 4.0, STRONG, "");
        self.block(a, 4.0, WHITE, STRONG);
        self.label(a.center().0, y, name, pen(11.0, INK).middle());
        a.right()
    }

    /// O ponteiro do rato, com a ponta em `at`.
    pub fn pointer(&mut self, at: Point) {
        self.placed(at, 1.15, |p| {
            p.path(
                "M0 0V15.5L3.7 12.2L6.2 17.6L8.6 16.5L6.2 11.2H11.2Z",
                &format!("fill=\"{INK}\" stroke=\"{WHITE}\" stroke-width=\"1.3\" stroke-linejoin=\"round\""),
            );
        });
    }

    /// Por onde se arrasta, de `a` a `b`.
    pub fn arrow(&mut self, a: Point, b: Point) {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let long = dx.hypot(dy).max(0.01);
        let (ux, uy) = (dx / long, dy / long);
        let base = (b.0 - ux * 8.0, b.1 - uy * 8.0);
        put!(
            self,
            "<path d=\"M{:.2} {:.2}L{:.2} {:.2}\" stroke=\"{ACCENT}\" stroke-width=\"1.8\" stroke-dasharray=\"4 3\" fill=\"none\"/>\n",
            a.0,
            a.1,
            base.0,
            base.1
        );
        let side = |k: f32| (base.0 - uy * k, base.1 + ux * k);
        let (l, r) = (side(4.5), side(-4.5));
        put!(
            self,
            "<path d=\"M{:.2} {:.2}L{:.2} {:.2}L{:.2} {:.2}Z\" fill=\"{ACCENT}\"/>\n",
            b.0,
            b.1,
            l.0,
            l.1,
            r.0,
            r.1
        );
    }

    /// Uma cota entre dois pontos, com a medida ao lado.
    pub fn dimension(&mut self, a: Point, b: Point, text: &str) {
        let upright = (a.0 - b.0).abs() < 0.5;
        self.line(a, b, ACCENT, 1.4);
        for end in [a, b] {
            let (p, q) = match upright {
                true => ((end.0 - 5.0, end.1), (end.0 + 5.0, end.1)),
                false => ((end.0, end.1 - 5.0), (end.0, end.1 + 5.0)),
            };
            self.line(p, q, ACCENT, 1.4);
        }
        let middle = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
        match upright {
            true => self.label(
                middle.0 - 10.0,
                middle.1,
                text,
                pen(12.5, ACCENT).bold().end(),
            ),
            false => {
                let pen = pen(12.5, ACCENT).bold().middle();
                self.label(middle.0, middle.1 - 14.0, text, pen);
            }
        }
    }

    // --- A tela do editor -------------------------------------------------------------------

    /// A tela do editor com `e`, como a janela a mostra com a vista `view`.
    pub fn canvas(&mut self, a: Area, corner: f32, e: &SymbolEditor, view: &View) {
        let handle = 10.0;
        self.clipped(a, corner, |p| {
            p.block(a, 0.0, WHITE, "");
            p.placed((a.x, a.y), 1.0, |p| {
                let [fine, modules] = editor::grid(view, (a.w, a.h), e.step());
                p.path(
                    &fine,
                    &format!("fill=\"none\" stroke=\"{BORDER}\" stroke-opacity=\"0.7\""),
                );
                p.path(
                    &modules,
                    &format!("fill=\"none\" stroke=\"{STRONG}\" stroke-opacity=\"0.8\""),
                );
                let picture = e.picture(view);
                for layer in &picture.layers {
                    let style = format!(
                        "{} stroke-width=\"{:.2}\" stroke-linecap=\"round\" stroke-linejoin=\"round\"",
                        paint(layer.fill, "fill") + &paint(layer.stroke, "stroke"),
                        layer.width
                    );
                    p.path(&layer.path, &style);
                }
                for mark in &picture.marks {
                    let (x, y) = mark.at;
                    let style = match mark.chosen {
                        true => format!("r=\"7.5\" fill=\"{PRIMARY}\" fill-opacity=\"0.25\" stroke=\"{PRIMARY}\" stroke-width=\"2\""),
                        false => format!("r=\"4.5\" fill=\"{PRIMARY}\""),
                    };
                    put!(p, "<circle cx=\"{x:.2}\" cy=\"{y:.2}\" {style}/>\n");
                    let (x, y) = mark.corner;
                    p.text(x, y + mark.size * 0.969, &mark.name, pen(mark.size, PRIMARY));
                }
                for ((x, y), round) in &picture.handles {
                    let at = area(x - handle / 2.0, y - handle / 2.0, handle, handle);
                    let corner = if *round { handle / 2.0 - 1.0 } else { 1.5 };
                    let at = at.inset(1.0);
                    put!(
                        p,
                        "<rect x=\"{:.2}\" y=\"{:.2}\" width=\"{:.2}\" height=\"{:.2}\" rx=\"{corner}\" fill=\"{SURFACE}\" stroke=\"{PRIMARY}\" stroke-width=\"2\"/>\n",
                        at.x, at.y, at.w, at.h
                    );
                }
                if let Some((x, y)) = picture.cursor {
                    put!(p, "<circle cx=\"{x:.2}\" cy=\"{y:.2}\" r=\"4.5\" fill=\"none\" stroke=\"{PRIMARY}\" stroke-width=\"2\"/>\n");
                }
                if let Some((x, y, w, h)) = picture.frame {
                    put!(p, "<rect x=\"{x:.2}\" y=\"{y:.2}\" width=\"{w:.2}\" height=\"{h:.2}\" fill=\"{PRIMARY}\" fill-opacity=\"0.12\" stroke=\"{PRIMARY}\"/>\n");
                }
            });
        });
    }
}

/// A cor de um traçado da tela, no atributo `name`.
fn paint(ink: Ink, name: &str) -> String {
    let (color, alpha) = match ink {
        Ink::None => return format!("{name}=\"none\" "),
        Ink::Line => (INK, 1.0),
        Ink::Alert => (DANGER, 1.0),
        Ink::Sheet => (WHITE, 1.0),
        Ink::Soft => (INK, 0.1),
        Ink::Ghost => (SOFT, 0.4),
        Ink::Halo => (PRIMARY, 0.4),
        Ink::Guide => (PRIMARY, 1.0),
    };
    match alpha < 1.0 {
        true => format!("{name}=\"{color}\" {name}-opacity=\"{alpha}\" "),
        false => format!("{name}=\"{color}\" "),
    }
}

/// Uma palavra: os bocados dela, normais ou a negrito.
type Word = Vec<(String, bool)>;

/// Parte um texto em linhas que cabem em `room`, com os bocados a negrito à parte.
fn wrap(text: &str, room: f32, pen: Pen) -> Vec<Word> {
    let mut words: Vec<Word> = vec![Vec::new()];
    for (i, piece) in text.split('*').enumerate() {
        let bold = pen.bold || i % 2 == 1;
        for (n, part) in piece.split(' ').enumerate() {
            if n > 0 {
                words.push(Vec::new());
            }
            if let (false, Some(word)) = (part.is_empty(), words.last_mut()) {
                word.push((part.to_string(), bold));
            }
        }
    }
    words.retain(|w| !w.is_empty());
    // Uma combinação de teclas ("Ctrl + clique") não muda de linha a meio.
    while let Some(i) = words.iter().position(|w| w.len() == 1 && w[0].0 == "+") {
        if i == 0 || i + 1 == words.len() {
            break;
        }
        let next = words.remove(i + 1);
        words.remove(i);
        let bold = words[i - 1].last().is_some_and(|(_, bold)| *bold);
        words[i - 1].push(("\u{a0}+\u{a0}".to_string(), bold));
        words[i - 1].extend(next);
    }
    let long = |word: &Word| -> f32 { word.iter().map(|(t, b)| width(t, pen.size, *b)).sum() };
    let space = width(" ", pen.size, false);
    let mut lines: Vec<Word> = Vec::new();
    let mut used = 0.0;
    for word in words {
        let wide = long(&word);
        match lines.last_mut() {
            Some(line) if used + space + wide <= room => {
                used += space + wide;
                for (i, (text, bold)) in word.into_iter().enumerate() {
                    let gap = if i == 0 { " " } else { "" };
                    match line.last_mut() {
                        Some((last, same)) if *same == bold => {
                            last.push_str(gap);
                            last.push_str(&text);
                        }
                        // O espaço fica do lado que não é negrito.
                        Some((last, false)) => {
                            last.push_str(gap);
                            line.push((text, bold));
                        }
                        _ => line.push((format!("{gap}{text}"), bold)),
                    }
                }
            }
            _ => {
                used = wide;
                lines.push(word);
            }
        }
    }
    lines
}

/// A altura de um parágrafo.
pub fn height(text: &str, room: f32, pen: Pen) -> f32 {
    wrap(text, room, pen).len() as f32 * pen.size * pen.lead
}

#[cfg(test)]
mod tests;
