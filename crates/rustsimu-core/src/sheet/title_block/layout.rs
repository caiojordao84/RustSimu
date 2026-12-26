//! O desenho da legenda, em unidades da folha: os traços, os textos com a letra já à medida da
//! célula e os logótipos.

use std::sync::Arc;

use super::{expand, scale, template_of, FRAME};
use crate::base::letters::{text_width, wrap_with};
use crate::base::scene::Picture;
use crate::model::title_block::{Align, Cell, Template, VAlign, UNITS};
use crate::model::SchematicDocument;
use crate::text::i18n::AppLanguage;

/// Letra de um rótulo por cima do texto.
const LABEL: f32 = 1.8;
/// Do traço ao texto.
const PAD: f32 = 1.5;
/// Uma linha de texto ocupa isto, em alturas de letra.
const LINE: f32 = 1.2;
/// Até quanto a letra diminui para o texto caber; daí para baixo, corta-se com reticências.
const SMALLEST: f32 = 0.5;
/// O negrito é mais largo do que a letra com que se mede.
const BOLD: f32 = 1.06;

/// Uma linha de texto. `y` é o meio da altura dela.
#[derive(Debug, Clone, PartialEq)]
pub struct Label {
    pub text: String,
    pub x: f32,
    pub y: f32,
    pub size: f32,
    pub align: Align,
    pub bold: bool,
    /// Um rótulo, que se escreve mais claro.
    pub caption: bool,
}

impl Label {
    /// A linha onde as letras assentam, para os formatos que escrevem a partir dela.
    pub fn baseline(&self) -> f32 {
        self.y + 0.364 * self.size
    }

    pub fn width(&self) -> f32 {
        width_of(&self.text, self.size, self.bold)
    }

    /// O lado esquerdo, para os formatos que só escrevem a partir daí.
    pub fn left(&self) -> f32 {
        match self.align {
            Align::Left => self.x,
            Align::Center => self.x - self.width() / 2.0,
            Align::Right => self.x - self.width(),
        }
    }
}

/// Um logótipo e onde fica: `[x, y, largura, altura]`.
#[derive(Debug, Clone)]
pub struct Plate {
    pub area: [f32; 4],
    pub picture: Arc<Picture>,
    /// A imagem como endereço `data:`, para o SVG.
    pub data: Arc<str>,
}

#[derive(Debug, Clone, Default)]
pub struct Layout {
    /// `[x, y, largura, altura]` na folha.
    pub area: [f32; 4],
    /// Traços entre as células: `[x0, y0, x1, y1]`. O contorno é o da `area`.
    pub rules: Vec<[f32; 4]>,
    pub labels: Vec<Label>,
    pub plates: Vec<Plate>,
}

impl Layout {
    fn scaled(mut self, k: f32) -> Self {
        if k != 1.0 {
            self.area = self.area.map(|v| v * k);
            self.rules.iter_mut().for_each(|r| *r = r.map(|v| v * k));
            for label in &mut self.labels {
                (label.x, label.y) = (label.x * k, label.y * k);
                label.size *= k;
            }
            for plate in &mut self.plates {
                plate.area = plate.area.map(|v| v * k);
            }
        }
        self
    }
}

/// A legenda da folha, numa folha com estas medidas; `None` sem legenda.
pub fn of(doc: &SchematicDocument, sheet: (f32, f32), lang: AppLanguage) -> Option<Layout> {
    template_of(doc).map(|t| layout(t, doc, sheet, lang))
}

/// A legenda `template` com os valores da folha `doc`, no canto direito de baixo.
pub fn layout(
    template: &Template,
    doc: &SchematicDocument,
    sheet: (f32, f32),
    lang: AppLanguage,
) -> Layout {
    let k = scale(doc);
    let (w, h) = (
        template.width_in((sheet.0 - 2.0 * FRAME) / k),
        template.height(),
    );
    let at = ((sheet.0 - FRAME) / k - w, (sheet.1 - FRAME) / k - h);
    layout_in(template, doc, at, w, lang).scaled(k)
}

/// O mesmo com o canto em `at` e `width` de largura.
pub fn layout_in(
    template: &Template,
    doc: &SchematicDocument,
    at: (f32, f32),
    width: f32,
    lang: AppLanguage,
) -> Layout {
    let mut xs = template.column_edges(width);
    let mut ys = template.row_edges();
    xs.iter_mut().for_each(|x| *x += at.0);
    ys.iter_mut().for_each(|y| *y += at.1);
    let mut out = Layout {
        area: [at.0, at.1, width, template.height()],
        rules: rules(template, &xs, &ys),
        ..Default::default()
    };
    for cell in &template.cells {
        let (x0, x1) = (xs[cell.col], xs[cell.col + cell.cols]);
        let (y0, y1) = (ys[cell.row], ys[cell.row + cell.rows]);
        let area = [x0, y0, x1 - x0, y1 - y0];
        if let Some(logo) = template.logo(&cell.logo) {
            if let Some(picture) = logo.picture() {
                let area = contained(area, picture.width as f32 / picture.height.max(1) as f32);
                let data = logo.address();
                out.plates.push(Plate {
                    area,
                    picture,
                    data,
                });
            }
            continue;
        }
        let told = |s: &str| match template.ours {
            true => lang.tr(s).to_string(),
            false => s.to_string(),
        };
        let text = expand(doc, &told(&cell.text));
        write(&mut out.labels, cell, area, &told(&cell.label), &text);
    }
    out
}

/// Os traços entre células diferentes, com os seguidos num só.
fn rules(t: &Template, xs: &[f32], ys: &[f32]) -> Vec<[f32; 4]> {
    let (rows, cols) = (t.rows.len(), t.columns.len());
    let mut out = Vec::new();
    let mut run =
        |parted: &dyn Fn(usize) -> bool, n: usize, rule: &dyn Fn(usize, usize) -> [f32; 4]| {
            let mut from = None;
            for i in 0..=n {
                match (i < n && parted(i), from) {
                    (true, None) => from = Some(i),
                    (false, Some(start)) => {
                        out.push(rule(start, i));
                        from = None;
                    }
                    _ => {}
                }
            }
        };
    for (c, x) in xs.iter().enumerate().take(cols).skip(1) {
        run(
            &|r| t.block_at(r, c - 1) != t.block_at(r, c),
            rows,
            &|a, b| [*x, ys[a], *x, ys[b]],
        );
    }
    for (r, y) in ys.iter().enumerate().take(rows).skip(1) {
        run(
            &|c| t.block_at(r - 1, c) != t.block_at(r, c),
            cols,
            &|a, b| [xs[a], *y, xs[b], *y],
        );
    }
    out
}

/// O maior retângulo com a proporção da imagem que cabe na célula, ao meio.
fn contained([x, y, w, h]: [f32; 4], ratio: f32) -> [f32; 4] {
    let margin = (w.min(h) * 0.08).min(1.0);
    let (w1, h1) = ((w - 2.0 * margin).max(0.1), (h - 2.0 * margin).max(0.1));
    let (pw, ph) = match w1 / h1 > ratio {
        true => (h1 * ratio, h1),
        false => (w1, w1 / ratio.max(0.001)),
    };
    [x + (w - pw) / 2.0, y + (h - ph) / 2.0, pw, ph]
}

fn width_of(text: &str, size: f32, bold: bool) -> f32 {
    text_width(text, size) * if bold { BOLD } else { 1.0 }
}

/// Escreve o rótulo e o texto de uma célula.
fn write(out: &mut Vec<Label>, cell: &Cell, [x, y, w, h]: [f32; 4], label: &str, text: &str) {
    let pad = PAD.min(w * 0.12);
    let (left, room) = (x + pad, w - 2.0 * pad);
    let size = cell.size as f32 * UNITS;
    let (mut top, mut bottom) = (y + 0.3, y + h - 0.3);
    let anchor = |align| match align {
        Align::Left => left,
        Align::Center => x + w / 2.0,
        Align::Right => left + room,
    };
    // Sem altura para os dois, o rótulo vai para o lado mesmo que o modelo o peça por cima.
    let beside = cell.beside || h < LABEL * LINE + size * SMALLEST * LINE;
    if !label.is_empty() && beside {
        let caption = format!("{label}:");
        // O rótulo diminui com o texto, e nunca ocupa mais de metade da linha.
        let gap = 0.35 * size;
        let own = LABEL.max(size * 0.8).min((bottom - top) / LINE);
        let own = own.min(own * room * 0.5 / width_of(&caption, own, false).max(0.001));
        let used = width_of(&caption, own, false) + gap;
        let (lines, fitted) = fit(text, size, cell.bold, room - used, bottom - top);
        let widest = (lines.iter())
            .map(|l| width_of(l, fitted, cell.bold))
            .fold(0.0, f32::max);
        let start = match cell.align {
            Align::Left => left,
            Align::Center => left + (room - used - widest) / 2.0,
            Align::Right => left + room - used - widest,
        };
        let first = place(cell.valign, top, bottom, lines.len().max(1), fitted);
        out.push(Label {
            text: caption,
            x: start,
            y: first,
            size: own,
            align: Align::Left,
            bold: false,
            caption: true,
        });
        push(out, lines, cell, Align::Left, start + used, first, fitted);
        return;
    }
    if !label.is_empty() {
        let own = LABEL.min(LABEL * room / width_of(label, LABEL, false).max(0.001));
        out.push(Label {
            text: label.to_string(),
            x: anchor(cell.align),
            y: top + 0.4 + LABEL * 0.5,
            size: own,
            align: cell.align,
            bold: false,
            caption: true,
        });
        top += 0.4 + LABEL * LINE;
        bottom = bottom.max(top + 0.1);
    }
    let (lines, fitted) = fit(text, size, cell.bold, room, bottom - top);
    let first = place(cell.valign, top, bottom, lines.len(), fitted);
    push(
        out,
        lines,
        cell,
        cell.align,
        anchor(cell.align),
        first,
        fitted,
    );
}

/// O meio da primeira de `lines` linhas.
fn place(valign: VAlign, top: f32, bottom: f32, lines: usize, size: f32) -> f32 {
    let tall = lines as f32 * size * LINE;
    let from = match valign {
        VAlign::Top => top,
        VAlign::Center => (top + bottom - tall) / 2.0,
        VAlign::Bottom => bottom - tall,
    };
    from + size * LINE / 2.0
}

fn push(
    out: &mut Vec<Label>,
    lines: Vec<String>,
    cell: &Cell,
    align: Align,
    x: f32,
    first: f32,
    size: f32,
) {
    for (i, text) in lines.into_iter().enumerate() {
        if !text.is_empty() {
            out.push(Label {
                text,
                x,
                y: first + i as f32 * size * LINE,
                size,
                align,
                bold: cell.bold,
                caption: false,
            });
        }
    }
}

/// As linhas de um texto e a letra com que cabem em `room` × `tall`: a maior possível até `size`,
/// partindo-o pelas palavras quando a altura dá para mais do que uma linha.
fn fit(text: &str, size: f32, bold: bool, room: f32, tall: f32) -> (Vec<String>, f32) {
    if text.is_empty() {
        return (Vec::new(), size);
    }
    let smallest = size * SMALLEST;
    let mut now = size;
    while now >= smallest - 0.001 {
        let measure = |s: &str| width_of(s, now, bold);
        let rows = (tall / (now * LINE)).floor() as usize;
        let written: Vec<String> = text.split('\n').map(str::to_string).collect();
        if written.len() <= rows && written.iter().all(|l| measure(l) <= room) {
            return (written, now);
        }
        // Partir uma palavra ao meio só quando já não há letra mais pequena.
        let whole = text.split_whitespace().all(|word| measure(word) <= room);
        if rows > written.len() && whole {
            let wrapped = wrap_with(text, room, &measure);
            if wrapped.len() <= rows {
                return (wrapped, now);
            }
        }
        now -= size * 0.05;
    }
    // Nem assim: fica o que couber.
    let now = smallest.min(tall / LINE);
    let measure = |s: &str| width_of(s, now, bold);
    let rows = ((tall / (now * LINE)).floor() as usize).max(1);
    let mut lines = match rows {
        1 => vec![text.replace('\n', " ")],
        _ => wrap_with(text, room, &measure),
    };
    let more = lines.len() > rows;
    lines.truncate(rows);
    if let Some(last) = lines.last_mut() {
        if more || measure(last) > room {
            while !last.is_empty() && measure(&format!("{last}…")) > room {
                last.pop();
            }
            *last = format!("{}…", last.trim_end());
        }
    }
    (lines, now)
}
