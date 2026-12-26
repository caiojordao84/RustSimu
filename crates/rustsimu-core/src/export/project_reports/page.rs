//! Os relatórios em páginas A4 deitadas, todas com o mesmo cabeçalho.

use super::{ink_names, Align, Book, Cell, Column, Kind, Project, Report, Total};
use crate::base::letters::{rough_width, wrap};
use crate::text::i18n::AppLanguage;

pub(super) const W: f32 = 1123.0;
const H: f32 = 794.0;
pub(super) const MARGIN: f32 = 40.0;
/// Onde começa e onde acaba o que muda de página para página.
pub(super) const TOP: f32 = 100.0;
pub(super) const BOTTOM: f32 = H - 36.0;
const LINE: f32 = 14.0;
/// Folga por cima e por baixo do texto de uma linha.
const PAD: f32 = 4.0;
const SIDE: f32 = 5.0;
const HEAD: f32 = 24.0;
pub(super) const SECTION: f32 = 30.0;
pub(super) const SIZE: f32 = 11.0;
pub(super) const INK: &str = "#111827";
pub(super) const SOFT: &str = "#4b5563";
const FONT: &str = "Inter, Arial, DejaVu Sans, sans-serif";

/// Uma página do conjunto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Page {
    /// Página de um relatório, já desenhada em SVG.
    Report(Kind, String),
    /// Uma folha do esquema, pelo índice.
    Sheet(usize),
}

/// As páginas do PDF: a capa e o índice, as folhas (com `sheets`) e o resto dos relatórios.
/// Os relatórios sem linhas ficam de fora.
pub fn layout(project: &Project, reports: &[&Report], sheets: bool) -> Vec<Page> {
    let lang = project.lang;
    let front = |k: Kind| matches!(k, Kind::Cover | Kind::Index);
    let mut drawn: Vec<(Kind, String, Vec<String>)> = (reports.iter())
        .filter(|r| !r.is_empty() && r.kind != Kind::Index)
        .map(|r| (r.kind, r.title.clone(), bodies(lang, r)))
        .collect();
    let sheet_count = if sheets { project.pages.len() } else { 0 };
    if reports.iter().any(|r| r.kind == Kind::Index) {
        let covers = drawn.iter().filter(|d| front(d.0)).count();
        // O número das páginas depende de quantas o índice ocupa, e isso não depende deles.
        let entries = |index_pages: usize| {
            let first = covers + index_pages + 1;
            let mut next = first + sheet_count;
            let mut entries = Vec::new();
            for (_, title, pages) in drawn.iter().filter(|d| !front(d.0)) {
                entries.push((title.clone(), next));
                next += pages.len();
            }
            let first = sheets.then_some(first);
            super::index(project, Some(&Book { first, entries }))
        };
        let index_pages = bodies(lang, &entries(1)).len();
        let index = entries(index_pages);
        let body = bodies(lang, &index);
        drawn.insert(covers, (Kind::Index, index.title.clone(), body));
    }
    let total = sheet_count + drawn.iter().map(|d| d.2.len()).sum::<usize>();
    let mut out: Vec<Page> = Vec::with_capacity(total);
    let split = drawn.iter().take_while(|d| front(d.0)).count();
    let back = drawn.split_off(split);
    let push = |out: &mut Vec<Page>, (kind, title, pages): (Kind, String, Vec<String>)| {
        for body in pages {
            let page = match kind {
                Kind::Cover => frame(&body),
                _ => with_header(project, &title, &body, out.len() + 1, total),
            };
            out.push(Page::Report(kind, page));
        }
    };
    drawn.into_iter().for_each(|d| push(&mut out, d));
    out.extend((0..sheet_count).map(Page::Sheet));
    back.into_iter().for_each(|d| push(&mut out, d));
    out
}

/// Só a lista de peças, com a sua própria numeração (a exportação do projeto em PDF).
pub fn parts_pages(lang: AppLanguage, report: &Report, title: &str) -> Vec<String> {
    let bodies = bodies(lang, report);
    let total = bodies.len();
    (bodies.iter().enumerate())
        .map(|(i, body)| header(lang, (title, ""), &report.title, body, i + 1, total))
        .collect()
}

fn with_header(project: &Project, title: &str, body: &str, page: usize, total: usize) -> String {
    let block = project.pages.first().map(|p| &p.doc.title_block);
    let field = |f: fn(&crate::model::TitleBlock) -> &String| block.map_or("", |b| f(b).trim());
    let right: Vec<&str> = [
        field(|b| &b.entity),
        field(|b| &b.signature),
        field(|b| &b.drawn_date),
    ]
    .into_iter()
    .filter(|t| !t.is_empty())
    .collect();
    let names = (&*project.title(), &*right.join(" · "));
    header(project.lang, names, title, body, page, total)
}

fn header(
    lang: AppLanguage,
    (project, right): (&str, &str),
    title: &str,
    body: &str,
    page: usize,
    total: usize,
) -> String {
    let mut out = String::new();
    let end = W - MARGIN;
    out.push_str(&text(MARGIN, 52.0, title, 20.0, Align::Left, true, INK));
    let number = lang.format("Página {} / {}", &[&page, &total]);
    out.push_str(&text(end, 52.0, &number, SIZE, Align::Right, false, INK));
    let room = W - 2.0 * MARGIN - rough_width(right, 12.0) - 20.0;
    let project = wrap(project, room, 12.0).swap_remove(0);
    out.push_str(&text(
        MARGIN,
        74.0,
        &project,
        12.0,
        Align::Left,
        false,
        SOFT,
    ));
    out.push_str(&text(end, 74.0, right, 12.0, Align::Right, false, SOFT));
    out.push_str(body);
    frame(&out)
}

fn frame(body: &str) -> String {
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" viewBox=\"0 0 {W} {H}\" width=\"297mm\" height=\"210mm\">\n<rect width=\"{W}\" height=\"{H}\" fill=\"#ffffff\"/>\n{body}</svg>\n"
    )
}

pub(super) fn text(
    x: f32,
    y: f32,
    s: &str,
    size: f32,
    align: Align,
    bold: bool,
    fill: &str,
) -> String {
    if s.is_empty() {
        return String::new();
    }
    let anchor = match align {
        Align::Left => "",
        Align::Center => " text-anchor=\"middle\"",
        Align::Right => " text-anchor=\"end\"",
    };
    // A letra embutida só tem o peso normal: o negrito é o contorno da própria letra.
    let weight = match bold {
        true => format!(" stroke=\"{fill}\" stroke-width=\"{:.2}\"", size * 0.04),
        false => String::new(),
    };
    let s = crate::base::encoding::xml_escape(s);
    format!("<text x=\"{x:.1}\" y=\"{y:.1}\" font-size=\"{size}\" font-family=\"{FONT}\"{anchor}{weight} fill=\"{fill}\">{s}</text>\n")
}

pub(super) fn rule(x0: f32, x1: f32, y: f32, color: &str, width: f32) -> String {
    format!("<line x1=\"{x0:.1}\" y1=\"{y:.1}\" x2=\"{x1:.1}\" y2=\"{y:.1}\" stroke=\"{color}\" stroke-width=\"{width}\"/>\n")
}

/// Uma linha de uma célula, já partida.
enum Piece {
    Text(String),
    /// Nome, cor e risca.
    Ink(String, u32, Option<u32>),
    /// Um desenho em SVG com o centro em (0, 0) e [`PICTURE`] de lado; ocupa as linhas vazias
    /// que se lhe seguem.
    Picture(String),
}

/// Lado de uma fotografia e de um QR code na página: 17 mm, para um telemóvel o ler.
const PICTURE: f32 = 64.0;

/// As linhas que um desenho ocupa.
fn picture(svg: String) -> Vec<Piece> {
    let lines = (PICTURE / LINE).ceil() as usize;
    let mut out = vec![Piece::Picture(svg)];
    out.resize_with(lines, || Piece::Text(String::new()));
    out
}

fn photo(jpeg: &[u8]) -> String {
    let half = PICTURE / 2.0;
    let data = crate::base::encoding::encode_base64(jpeg);
    format!("<image x=\"-{half}\" y=\"-{half}\" width=\"{PICTURE}\" height=\"{PICTURE}\" preserveAspectRatio=\"xMidYMid meet\" xlink:href=\"data:image/jpeg;base64,{data}\"/>")
}

fn pieces(lang: AppLanguage, cell: &Cell, column: &Column) -> Vec<Piece> {
    let money = |c: &Option<i64>| {
        let amount = c.map(|c| crate::project::parts::format_money_in(lang, c, ""));
        vec![Piece::Text(amount.unwrap_or_default())]
    };
    match cell {
        Cell::Text(t) => wrap(t, column.width - 2.0 * SIDE, SIZE)
            .into_iter()
            .map(Piece::Text)
            .collect(),
        Cell::Number(n) => vec![Piece::Text(n.to_string())],
        Cell::Money(c) | Cell::Length(c) | Cell::Product(c) => money(c),
        Cell::Photo(jpeg) => {
            let drawn = jpeg.as_ref().map(|j| picture(photo(j)));
            drawn.unwrap_or_default()
        }
        Cell::Link(address) => match super::qr::svg(address, PICTURE) {
            Some(code) => picture(code),
            // Só o sítio: inteiro, enchia a página. As folhas de cálculo levam-no todo.
            None => {
                let site = address.split('/').nth(2).unwrap_or_default();
                pieces(lang, &Cell::text(format!("{site}/…")), column)
            }
        },
        Cell::Inks(inks) => (ink_names(lang, inks).into_iter().zip(inks))
            .map(|(name, ink)| match ink {
                Some(ink) => Piece::Ink(name, ink.rgb, ink.stripe),
                None => Piece::Text(String::new()),
            })
            .collect(),
    }
}

/// O corpo de cada página: tudo menos o cabeçalho.
fn bodies(lang: AppLanguage, report: &Report) -> Vec<String> {
    if report.kind == Kind::Cover {
        return vec![cover(report)];
    }
    if report.kind == Kind::CableDiagrams {
        return super::cables::pages(lang, report);
    }
    let mut sheet = Sheet {
        lang,
        report,
        pages: Vec::new(),
        body: String::new(),
        y: TOP,
    };
    for section in &report.sections {
        let rows: Vec<Vec<Vec<Piece>>> = (section.rows.iter())
            .map(|row| {
                let cells = row.iter().zip(&report.columns);
                cells.map(|(cell, c)| pieces(lang, cell, c)).collect()
            })
            .collect();
        // O título e o cabeçalho não ficam sozinhos no fundo de uma página.
        let title = if section.title.is_empty() {
            0.0
        } else {
            SECTION
        };
        let first = rows.first().map_or(0.0, |r| height(lines(r)));
        if sheet.y > TOP {
            sheet.y += 14.0;
            if sheet.y + title + HEAD + first > BOTTOM {
                sheet.turn();
            }
        }
        sheet.head(&section.title);
        for row in &rows {
            sheet.row(row, &section.title);
        }
    }
    if let Some(total) = &report.total {
        sheet.total(total);
    }
    sheet.turn();
    sheet.pages
}

fn lines(row: &[Vec<Piece>]) -> usize {
    row.iter().map(Vec::len).max().unwrap_or(0).max(1)
}

fn height(lines: usize) -> f32 {
    lines as f32 * LINE + 2.0 * PAD
}

/// A página que se está a encher.
struct Sheet<'a> {
    lang: AppLanguage,
    report: &'a Report,
    pages: Vec<String>,
    body: String,
    y: f32,
}

impl Sheet<'_> {
    fn turn(&mut self) {
        self.pages.push(std::mem::take(&mut self.body));
        self.y = TOP;
    }

    /// Título da secção e nomes das colunas.
    fn head(&mut self, section: &str) {
        if !section.is_empty() {
            let y = self.y + 20.0;
            self.body
                .push_str(&text(MARGIN, y, section, 14.0, Align::Left, true, INK));
            self.y += SECTION;
        }
        let mut x = MARGIN;
        for column in &self.report.columns {
            let name = column.short.as_ref().unwrap_or(&column.title);
            let name = wrap(name, column.width - 2.0 * SIDE + 4.0, SIZE).swap_remove(0);
            let at = anchor(x, column.width, column.align, SIDE);
            let y = self.y + 16.0;
            self.body
                .push_str(&text(at, y, &name, SIZE, column.align, true, INK));
            x += column.width;
        }
        self.y += HEAD;
        self.body
            .push_str(&rule(MARGIN, W - MARGIN, self.y, INK, 1.2));
    }

    fn row(&mut self, row: &[Vec<Piece>], section: &str) {
        let count = lines(row);
        let mut from = 0;
        while from < count {
            // Uma linha que não cabe numa página inteira continua na seguinte.
            let start = TOP + HEAD + if section.is_empty() { 0.0 } else { SECTION };
            let whole = ((BOTTOM - start - 2.0 * PAD) / LINE) as usize;
            let to = count.min(from + whole);
            if self.y + height(to - from) > BOTTOM {
                self.turn();
                let again = match section {
                    "" => String::new(),
                    s => self.lang.format("{} (continuação)", &[&s]),
                };
                self.head(&again);
            }
            self.part(row, from, to);
            from = to;
        }
    }

    /// As linhas de texto `from..to` de uma linha da tabela.
    fn part(&mut self, row: &[Vec<Piece>], from: usize, to: usize) {
        let columns = &self.report.columns;
        let tall = height(to - from);
        let mut x = MARGIN;
        for (i, (cell, column)) in row.iter().zip(columns).enumerate() {
            if column.boxed {
                self.body.push_str(&format!("<rect x=\"{x:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{tall:.1}\" fill=\"#f3f4f6\" stroke=\"{INK}\" stroke-width=\"1\"/>\n", self.y, column.width));
            }
            // O fio encosta ao borne desenhado ao lado.
            let beside = |k: Option<usize>| k.and_then(|k| columns.get(k)).is_some_and(|c| c.boxed);
            let touches = beside(i.checked_sub(1)) || beside(Some(i + 1));
            for (n, piece) in cell.iter().enumerate().take(to).skip(from) {
                let y = self.y + PAD + (n - from) as f32 * LINE;
                match piece {
                    Piece::Text(t) => {
                        let at = anchor(x, column.width, column.align, SIDE);
                        let bold = column.boxed && n == 0;
                        self.body
                            .push_str(&text(at, y + 11.0, t, SIZE, column.align, bold, INK));
                    }
                    Piece::Picture(svg) => {
                        let x = x + column.width / 2.0;
                        let y = self.y + tall / 2.0;
                        (self.body).push_str(&format!(
                            "<g transform=\"translate({x:.1} {y:.1})\">{svg}</g>\n"
                        ));
                    }
                    Piece::Ink(name, rgb, stripe) => {
                        let side = if touches { 0.0 } else { SIDE };
                        let at = anchor(x, column.width, column.align, side);
                        let out = if column.align == Align::Right {
                            -1.0
                        } else {
                            1.0
                        };
                        let y = y + LINE / 2.0;
                        self.body
                            .push_str(&wire(at, at + out * 28.0, y, *rgb, *stripe));
                        let at = at + out * 34.0;
                        self.body.push_str(&text(
                            at,
                            y + 4.0,
                            name,
                            SIZE,
                            column.align,
                            false,
                            INK,
                        ));
                    }
                }
            }
            x += column.width;
        }
        self.y += tall;
        let y = self.y;
        // A risca passa ao lado dos bornes desenhados.
        let mut x = MARGIN;
        for column in columns {
            if !column.boxed {
                self.body
                    .push_str(&rule(x, x + column.width, y, "#d1d5db", 0.6));
            }
            x += column.width;
        }
    }

    fn total(&mut self, total: &Total) {
        if self.y + 30.0 > BOTTOM {
            self.turn();
            self.head("");
        }
        let y = self.y + 24.0;
        let end = |column: usize| {
            let widths = self.report.columns[..=column].iter().map(|c| c.width);
            MARGIN + widths.sum::<f32>() - SIDE
        };
        let amount =
            crate::project::parts::format_money_in(self.lang, total.cents, &self.report.currency);
        let (label, value) = (end(total.column - 1), end(total.column));
        let mut out = text(label, y, "Total", SIZE, Align::Right, true, INK);
        out.push_str(&text(value, y, &amount, SIZE, Align::Right, true, INK));
        out.push_str(&text(
            MARGIN + SIDE,
            y,
            &total.note,
            SIZE,
            Align::Left,
            false,
            INK,
        ));
        self.body.push_str(&out);
        self.y += 30.0;
    }
}

fn anchor(x: f32, width: f32, align: Align, side: f32) -> f32 {
    match align {
        Align::Left => x + side,
        Align::Center => x + width / 2.0,
        Align::Right => x + width - side,
    }
}

/// Um bocado de fio com a sua cor; os claros levam contorno.
pub(super) fn wire(x0: f32, x1: f32, y: f32, rgb: u32, stripe: Option<u32>) -> String {
    let mut out = String::new();
    if crate::project::wires::luminance(rgb) > 0.7 {
        out.push_str(&rule(x0, x1, y, "#6b7280", 5.0));
    }
    out.push_str(&rule(x0, x1, y, &format!("#{rgb:06x}"), 3.5));
    if let Some(stripe) = stripe {
        out.push_str(&format!("<line x1=\"{x0:.1}\" y1=\"{y:.1}\" x2=\"{x1:.1}\" y2=\"{y:.1}\" stroke=\"#{stripe:06x}\" stroke-width=\"3.5\" stroke-dasharray=\"4 4\"/>\n"));
    }
    out
}

/// A capa: o título grande e os dados do projeto por baixo.
fn cover(report: &Report) -> String {
    const LEFT: f32 = 120.0;
    let rows: Vec<(&str, &str)> = (report.sections.iter().flat_map(|s| &s.rows))
        .filter_map(|row| match &row[..] {
            [Cell::Text(name), Cell::Text(value)] => Some((&**name, &**value)),
            _ => None,
        })
        .collect();
    let Some(((_, title), rest)) = rows.split_first() else {
        return String::new();
    };
    let mut out = String::new();
    let mut y = 250.0;
    for line in wrap(title, W - 2.0 * LEFT, 36.0).iter().take(4) {
        out.push_str(&text(LEFT, y, line, 36.0, Align::Left, true, INK));
        y += 44.0;
    }
    out.push_str(&rule(LEFT, LEFT + 120.0, y - 14.0, "#1d4ed8", 4.0));
    y += 34.0;
    for (name, value) in rest {
        out.push_str(&text(LEFT, y, name, 14.0, Align::Left, false, SOFT));
        for line in wrap(value, W - 2.0 * LEFT - 260.0, 14.0).iter().take(3) {
            out.push_str(&text(LEFT + 260.0, y, line, 14.0, Align::Left, false, INK));
            y += 20.0;
        }
        y += 8.0;
    }
    out
}
