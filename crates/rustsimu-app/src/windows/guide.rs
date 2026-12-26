//! O guia ilustrado do editor de símbolos: um PDF que o programa faz na língua de quem lê. As figuras
//! são desenhadas pelo próprio editor, e por isso mostram sempre o que se vê na janela.
//!
//! Os PDFs de `Docs/utilizador/` são estes: depois de mudar o editor ou o guia, refazem-se com
//! `cargo test -p rustsimu-app escreve_o_guia_em_docs -- --ignored`.

mod draw;
mod drawing;
mod ending;
mod example;
mod start;
mod window;

use draw::*;
use drawing::{changing, first_symbol, grid_and_terminals, tools};
use ending::{keys_and_touch, using};
use start::{opening, the_window};

use rustsimu_core::base::letters::INTER_FONT_DATA;
use rustsimu_core::export::document_to_pdf;
use rustsimu_core::library::libraries::editor::SymbolEditor;
use rustsimu_core::sheet::viewport::View;
use rustsimu_core::text::failure::Failure;
use rustsimu_core::text::i18n::AppLanguage;

const W: f32 = 1123.0;
const H: f32 = 794.0;
const LEFT: f32 = 40.0;
const RIGHT: f32 = W - LEFT;
/// Onde começa o que muda de página para página, e onde tem de acabar.
const TOP: f32 = 118.0;
const BOTTOM: f32 = H - 52.0;

/// Os textos do guia.
const TITLE: Pen = pen(27.0, INK).bold();
const LEAD: Pen = pen(14.0, SOFT);
const NAME: Pen = pen(14.5, INK).bold();
const BODY: Pen = pen(12.5, INK);
const SMALL: Pen = pen(11.0, SOFT);

type Page = fn(&mut Paper, AppLanguage);

const PAGES: [Page; 8] = [
    the_window,
    opening,
    first_symbol,
    tools,
    changing,
    grid_and_terminals,
    using,
    keys_and_touch,
];

/// O nome de um botão ou de um menu, a negrito num parágrafo.
fn ui(lang: AppLanguage, key: &str) -> String {
    format!("*{}*", lang.tr(key).trim_end_matches("..."))
}

/// As páginas, em SVG, e os textos que não couberam no sítio deles.
pub(crate) fn draw_pages(lang: AppLanguage) -> (Vec<String>, Vec<String>) {
    let mut spilled = Vec::new();
    let pages = PAGES.iter().enumerate().map(|(i, page)| {
        let mut p = Paper::default();
        page(&mut p, lang);
        let y = H - 28.0;
        p.line((LEFT, y - 14.0), (RIGHT, y - 14.0), BORDER, 1.0);
        let name = format!("RustSimu · {}", lang.tr("Editor de símbolos"));
        p.label(LEFT, y, &name, SMALL);
        let number = format!("{} / {}", i + 1, PAGES.len());
        p.label(RIGHT, y, &number, SMALL.end());
        let texts = p.spilled.drain(..);
        spilled.extend(texts.map(|t| format!("página {}, {t}", i + 1)));
        format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {W} {H}\" width=\"297mm\" height=\"210mm\"><rect width=\"{W}\" height=\"{H}\" fill=\"{WHITE}\"/>\n{}</svg>\n",
            p.out
        )
    });
    (pages.collect(), spilled)
}

/// O guia em PDF.
pub fn pdf(lang: AppLanguage) -> Result<Vec<u8>, Failure> {
    document_to_pdf(
        &draw_pages(lang).0,
        &[INTER_FONT_DATA, crate::app::gpu::INTER_BOLD],
        lang.tr("Guia do editor de símbolos"),
        lang,
    )
}

fn heading(p: &mut Paper, name: &str, lead: &str) {
    p.text(LEFT, 62.0, name, TITLE);
    let end = p.paragraph(LEFT, 74.0, RIGHT - LEFT, lead, LEAD);
    p.check(lead, end, TOP - 6.0);
}

/// A caixa `n` de uma página dividida em `columns` × `rows`.
fn cell(n: usize, columns: usize, rows: usize, bottom: f32) -> Area {
    const GAP: f32 = 24.0;
    let w = (RIGHT - LEFT - GAP * (columns - 1) as f32) / columns as f32;
    let h = (bottom - TOP - GAP * (rows - 1) as f32) / rows as f32;
    let (column, row) = (n % columns, n / columns);
    area(
        LEFT + (w + GAP) * column as f32,
        TOP + (h + GAP) * row as f32,
        w,
        h,
    )
}

/// O que se escreve por baixo de uma figura: o número, o nome e a frase.
fn caption(p: &mut Paper, a: Area, y: f32, number: Option<usize>, name: &str, text: &str) {
    let mut x = a.x;
    if let Some(n) = number {
        p.number(n, (x + 10.5, y + 19.0));
        x += 29.0;
    }
    p.label(x, y + 19.0, name, NAME);
    p.check(name, x + width(name, NAME.size, true), a.right());
    let end = p.paragraph(a.x, y + 34.0, a.w, text, BODY);
    p.check(text, end, a.bottom());
}

/// Uma figura com a tela do editor, e onde os pontos do símbolo ficam na página.
struct Figure {
    area: Area,
    view: View,
}

impl Figure {
    fn at(&self, (x, y): Point) -> Point {
        (
            self.area.x + x * self.view.zoom + self.view.pan_x,
            self.area.y + y * self.view.zoom + self.view.pan_y,
        )
    }

    /// O arrasto de um ponto do símbolo a outro, com o ponteiro no fim e a seta ao lado, a `beside`.
    fn drag(&self, p: &mut Paper, from: Point, to: Point, beside: Point) {
        let (a, b) = (self.at(from), self.at(to));
        p.arrow(
            (a.0 + beside.0, a.1 + beside.1),
            (b.0 + beside.0, b.1 + beside.1),
        );
        p.pointer(b);
    }
}

/// Mostra `e` na caixa `a`, com o ponto `center` do símbolo a meio.
fn figure(p: &mut Paper, a: Area, e: &SymbolEditor, center: Point, zoom: f32) -> Figure {
    let mut view = View {
        zoom,
        ..Default::default()
    };
    view.center_on(center.0, center.1, a.w, a.h);
    p.canvas(a, 8.0, e, &view);
    p.block(a, 8.0, "none", STRONG);
    Figure { area: a, view }
}

/// O fundo de uma figura que não é a tela do editor.
fn backdrop(p: &mut Paper, a: Area) {
    p.block(a, 8.0, CANVAS, "");
}

/// Uma nota a toda a largura.
fn note(p: &mut Paper, a: Area, text: &str) {
    p.block(a, 8.0, SELECTED, "");
    p.block(area(a.x, a.y, 5.0, a.h), 2.5, PRIMARY, "");
    let room = a.w - 44.0;
    let tall = height(text, room, BODY);
    p.paragraph(a.x + 24.0, a.center().1 - tall / 2.0, room, text, BODY);
    p.check(text, tall, a.h - 8.0);
}

/// O nome que o símbolo do exemplo leva.
fn sample(lang: AppLanguage) -> &'static str {
    lang.tr("Botão NEMA")
}

#[cfg(test)]
mod tests;
