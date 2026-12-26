//! As peças da janela do programa, para as figuras do guia: iguais às de `ui/`, no tema claro
//! e na língua de quem lê.

use super::draw::*;
use crate::windows::symbol_editor::words;
use rustsimu_core::library::libraries;
use rustsimu_core::library::libraries::editor::{SymbolEditor, Tool, TEXT_SIZES, WIDTHS};
use rustsimu_core::sheet::viewport::View;
use rustsimu_core::symbols::svg_symbol::SvgFill;
use rustsimu_core::text::i18n::AppLanguage;

macro_rules! icons {
    ($($name:ident = $file:literal),* $(,)?) => {
        $(pub const $name: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/ui/icons/", $file, ".svg"));)*
    };
}

icons! {
    SELECT = "select", LINE = "line", POLYLINE = "polyline", RECT = "rect", CIRCLE = "circle",
    ARC = "arc", TEXT = "text", TERMINAL = "terminal", CLOSE = "close", UNDO = "undo",
    REDO = "redo", FIT = "fit", ROTATE = "rotate", MIRROR = "mirror", MIRROR_V = "mirror-v",
    DUPLICATE = "duplicate", FRONT = "front", BACK = "back", DELETE = "delete", CHECK = "check",
    EDIT = "edit", SEARCH = "search", CHEVRON = "chevron", CHEVRON_DOWN = "chevron-down",
    HELP = "help",
}

/// As ferramentas, pela ordem da barra.
pub const TOOLS: [&str; 8] = [SELECT, LINE, POLYLINE, RECT, CIRCLE, ARC, TEXT, TERMINAL];

/// Um botão com texto.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Look {
    Plain,
    Main,
    /// O principal, sem nada para fazer.
    Off,
    Danger,
    /// Sem moldura, e o que está escolhido.
    Flat,
    Chosen,
}

fn style(look: Look) -> Pen {
    match look {
        Look::Main | Look::Off => pen(14.0, WHITE).bold(),
        Look::Danger => pen(14.0, DANGER),
        Look::Chosen => pen(14.0, PRIMARY),
        _ => pen(14.0, INK),
    }
}

/// A largura de um botão.
pub fn button_width(text: &str, look: Look) -> f32 {
    let pad = match look {
        Look::Flat | Look::Chosen => 9.0,
        _ => 12.0,
    };
    let pen = style(look);
    width(text, pen.size, pen.bold) + 2.0 * pad
}

pub fn button(p: &mut Paper, a: Area, text: &str, look: Look) {
    let (fill, stroke) = match look {
        Look::Plain | Look::Danger => (WHITE, STRONG),
        Look::Main => (PRIMARY, ""),
        Look::Off => ("#A5BFED", ""),
        Look::Chosen => (SELECTED, ""),
        Look::Flat => ("none", ""),
    };
    p.block(a, 6.0, fill, stroke);
    p.label(a.center().0, a.center().1, text, style(look).middle());
}

pub fn field(p: &mut Paper, a: Area, text: &str) {
    p.block(a, 6.0, WHITE, STRONG);
    p.label_in(a.x + 10.0, a.center().1, a.w - 20.0, text, pen(14.0, INK));
}

/// O campo de procura, com a lupa.
pub fn search(p: &mut Paper, a: Area, text: &str, written: bool) {
    p.block(a, 6.0, WHITE, if written { PRIMARY } else { STRONG });
    p.icon(SEARCH, (a.x + 19.0, a.center().1), 16.0, SOFT);
    let color = if written { INK } else { SOFT };
    p.label_in(a.x + 36.0, a.center().1, a.w - 46.0, text, pen(14.0, color));
}

/// Uma opção que se liga e desliga. Devolve onde acaba.
fn check(p: &mut Paper, (x, y, room): (f32, f32, f32), text: &str, on: bool) -> f32 {
    let pen = pen(14.0, INK).tight();
    let lines = height(text, room - 32.0, pen);
    let tall = lines.max(32.0);
    let a = area(x, y + tall / 2.0 - 11.0, 22.0, 22.0);
    match on {
        true => {
            p.block(a, 5.0, PRIMARY, "");
            p.icon(CHECK, a.center(), 16.0, WHITE);
        }
        false => p.block(a, 5.0, WHITE, STRONG),
    }
    p.paragraph(x + 32.0, a.center().1 - lines / 2.0, room - 32.0, text, pen);
    y + tall
}

/// Opções lado a lado, que passam de linha. Devolve onde acabam.
fn chips(p: &mut Paper, x: f32, y: f32, room: f32, all: &[&str], on: Option<usize>) -> f32 {
    let (mut left, mut top) = (x, y);
    for (i, text) in all.iter().enumerate() {
        let wide = width(text, 13.0, false) + 24.0;
        if left > x && left + wide > x + room {
            (left, top) = (x, top + 42.0);
        }
        let a = area(left, top, wide, 36.0);
        let (fill, stroke, ink) = match on == Some(i) {
            true => (SELECTED, PRIMARY, PRIMARY),
            false => (WHITE, STRONG, INK),
        };
        p.block(a, 6.0, fill, stroke);
        p.label(a.center().0, a.center().1, text, pen(13.0, ink).middle());
        left += wide + 6.0;
    }
    top + 36.0
}

fn label(p: &mut Paper, x: f32, y: f32, text: &str) -> f32 {
    p.label(x, y + 8.0, text, pen(13.0, SOFT));
    y + 21.0
}

fn index_of(all: &[f32], value: Option<f32>) -> Option<usize> {
    all.iter()
        .position(|a| value.is_some_and(|v| (a - v).abs() < 0.06))
}

/// As propriedades, como `Properties` em `ui/windows/symbol-editor.slint`. Devolve onde acabam.
pub fn properties(
    p: &mut Paper,
    lang: AppLanguage,
    (x, y, room): (f32, f32, f32),
    e: &SymbolEditor,
) -> f32 {
    const GAP: f32 = 14.0;
    let look = e.look();
    let whole = look.shapes + look.terminals == 0 && e.tool() == Tool::Select;
    p.label(
        x,
        y + 10.0,
        &words::heading(lang, e, &look),
        pen(16.0, INK).bold(),
    );
    let mut y = y + 19.0 + GAP;
    if let Some(text) = &look.text {
        y = label(p, x, y, lang.tr("Texto"));
        field(p, area(x, y, room, 36.0), text);
        y += 36.0 + GAP;
    }
    if look.size.is_some() {
        y = label(p, x, y, lang.tr("Tamanho do texto"));
        let sizes = [lang.tr("P"), "M", lang.tr("G"), lang.tr("GG")];
        y = chips(p, x, y, room, &sizes, index_of(&TEXT_SIZES, look.size)) + GAP;
    }
    if look.stroke {
        y = label(p, x, y, lang.tr("Traço"));
        let widths = [lang.tr("Fino"), lang.tr("Normal"), lang.tr("Grosso")];
        y = chips(p, x, y, room, &widths, index_of(&WIDTHS, look.width)) + GAP;
    }
    if look.fillable {
        y = label(p, x, y, lang.tr("Preenchimento"));
        let fills = [
            lang.tr("Nenhum"),
            lang.tr("Suave"),
            lang.tr("Cheio"),
            lang.tr("Cor do fundo"),
        ];
        let kinds = [SvgFill::None, SvgFill::Tint, SvgFill::Solid, SvgFill::White];
        let on = look.fill.and_then(|f| kinds.iter().position(|k| *k == f));
        y = chips(p, x, y, room, &fills, on) + GAP;
    }
    if let Some(dashed) = look.dashed {
        y = check(p, (x, y, room), lang.tr("Tracejado"), dashed) + 2.0;
    }
    if look.shapes > 0 || look.stroke || look.size.is_some() {
        let text = lang.tr("Vermelho, de aviso");
        y = check(p, (x, y, room), text, look.alert) + GAP;
    }
    if look.shapes > 0 {
        for line in [
            &[ROTATE, MIRROR, MIRROR_V, DUPLICATE][..],
            &[FRONT, BACK, DELETE],
        ] {
            for (i, icon) in line.iter().enumerate() {
                let at = (x + 11.0 + 40.0 * i as f32, y + 20.0);
                p.icon(icon, at, 20.0, INK);
            }
            y += 42.0;
        }
        y += GAP;
    }
    if whole {
        y = label(p, x, y, lang.tr("Nome"));
        field(p, area(x, y, room, 36.0), e.name());
        y += 36.0 + GAP;
        y = label(p, x, y, lang.tr("Simula como"));
        y = simulates(p, lang, (x, y, room), e.like()) + GAP;
        if !e.terminals().is_empty() {
            y = label(p, x, y, lang.tr("Nomes dos bornes"));
        }
        let wide = (room - 12.0) / 3.0;
        for (i, t) in e.terminals().iter().enumerate() {
            let at = x + (wide + 6.0) * (i % 3) as f32;
            field(p, area(at, y, wide, 36.0), &t.name);
            if i % 3 == 2 || i + 1 == e.terminals().len() {
                y += 41.0;
            }
        }
        let note = match libraries::base(e.like()).is_some() {
            true => lang.tr("Os bornes são os da peça: aqui só mudam de nome e de lugar."),
            false => lang.tr("Sem peça, os bornes são os que colocar no desenho."),
        };
        y = p.paragraph(x, y, room, note, pen(13.0, SOFT).tight()) + GAP;
        if e.has_active() {
            let text = lang.tr("Ver o outro desenho por trás");
            y = check(p, (x, y, room), text, e.ghost) + GAP;
            if e.shows_active() {
                let a = area(x, y - 8.0, room, 36.0);
                button(p, a, lang.tr("Remover o desenho acionado"), Look::Danger);
                y += 28.0 + GAP;
            }
        }
        p.icon(HELP, (x + 8.0, y + 18.0), 16.0, INK);
        let text = lang.tr("Ver o guia (PDF)");
        p.label(x + 22.0, y + 18.0, text, pen(14.0, INK));
        y += 36.0 + GAP;
    }
    y - GAP
}

/// A peça que o símbolo simula, com o botão de a escolher. Devolve onde acaba.
pub fn simulates(
    p: &mut Paper,
    lang: AppLanguage,
    (x, y, room): (f32, f32, f32),
    like: &str,
) -> f32 {
    let choose = lang.tr("Escolher...");
    let wide = button_width(choose, Look::Plain);
    let part = libraries::base(like).map(|d| d.name);
    let part = lang.tr(part.unwrap_or("Nenhuma peça: é só um desenho"));
    let left = room - wide - 8.0;
    let pen = pen(14.0, INK).tight();
    let tall = height(part, left, pen).max(32.0);
    let top = y + (tall - height(part, left, pen)) / 2.0;
    p.paragraph(x, top, left, part, pen);
    let a = area(x + room - wide, y + (tall - 32.0) / 2.0, wide, 32.0);
    button(p, a, choose, Look::Plain);
    y + tall
}

/// O que muda de uma janela do editor para outra.
pub struct Shown<'a> {
    pub editor: &'a SymbolEditor,
    /// Onde o símbolo fica, por baixo do nome.
    pub place: String,
    pub view: View,
}

/// Os sítios da janela que uma legenda aponta.
#[derive(Default)]
pub struct Spots {
    pub tools: Point,
    pub tabs: Point,
    pub save: Point,
    pub canvas: Area,
    pub fit: Point,
    pub panel: Point,
    pub hint: Point,
    pub step: Point,
}

/// O nome e o sítio do símbolo, no cabeçalho.
fn title(p: &mut Paper, x: f32, y: f32, room: f32, shown: &Shown) {
    p.icon(CLOSE, (x + 20.0, y), 20.0, INK);
    let name = pen(15.0, INK).bold();
    p.label_in(x + 44.0, y - 7.5, room, shown.editor.name(), name);
    p.label_in(x + 44.0, y + 9.5, room, &shown.place, pen(12.0, SOFT));
}

fn frame(p: &mut Paper, a: Area, corner: f32) {
    p.shadow(a, corner);
    p.block(a, corner, SURFACE, "");
}

/// A janela do editor num computador, com a origem no canto.
pub fn desktop(p: &mut Paper, lang: AppLanguage, (w, h): (f32, f32), shown: &Shown) -> Spots {
    let e = shown.editor;
    let mut spots = Spots::default();
    let whole = area(0.0, 0.0, w, h);
    frame(p, whole, 10.0);
    // A barra de menus.
    let menus = [
        lang.tr("Arquivo"),
        lang.tr("Editar"),
        lang.tr("Inserir"),
        lang.tr("Folha"),
        lang.tr("Simular"),
        lang.tr("Exibir"),
        lang.tr("Ajuda"),
    ];
    let mut x = 16.0;
    for name in menus {
        p.label(x, 17.0, name, pen(13.0, INK));
        x += width(name, 13.0, false) + 22.0;
    }
    let top = 34.0;
    let middle = top + 26.0;
    // O cabeçalho: o nome, os dois desenhos e guardar.
    let save = lang.tr("Salvar");
    let look = match e.is_modified() {
        true => Look::Main,
        false => Look::Off,
    };
    let wide = button_width(save, look);
    let a = area(w - 14.0 - wide, middle - 18.0, wide, 36.0);
    button(p, a, save, look);
    spots.save = (a.x - 44.0, middle);
    p.icon(REDO, (a.x - 24.0, middle), 20.0, faded(e.can_redo()));
    p.icon(UNDO, (a.x - 68.0, middle), 20.0, faded(e.can_undo()));
    let tabs = [lang.tr("Em repouso"), lang.tr("Acionado")];
    let wides = tabs.map(|t| button_width(t, Look::Flat));
    let mut x = (w - 264.0) / 2.0 - (wides[0] + wides[1]) / 2.0 + 40.0;
    title(p, 6.0, middle, x - 66.0, shown);
    spots.tabs = (x - 6.0, middle);
    for (i, name) in tabs.into_iter().enumerate() {
        let look = match e.shows_active() == (i == 1) {
            true => Look::Chosen,
            false => Look::Flat,
        };
        button(p, area(x, middle - 17.0, wides[i], 34.0), name, look);
        x += wides[i] + 4.0;
    }
    let top = top + 52.0;
    let bottom = h - 35.0;
    // As ferramentas.
    let mut y = top + 7.0;
    for (i, icon) in TOOLS.iter().enumerate() {
        let a = area(6.0, y, 42.0, 42.0);
        tool(p, a, icon, Tool::ALL[i] == e.tool());
        y += 46.0;
    }
    spots.tools = (27.0, top + 7.0);
    // A tela.
    let canvas = area(55.0, top + 1.0, w - 55.0 - 265.0, bottom - top - 1.0);
    p.canvas(canvas, 0.0, e, &shown.view);
    spots.canvas = canvas;
    let fit = area(canvas.right() - 56.0, canvas.bottom() - 54.0, 48.0, 46.0);
    p.block(fit, 8.0, SURFACE, STRONG);
    p.icon(FIT, fit.center(), 20.0, INK);
    spots.fit = fit.center();
    // As propriedades.
    let left = w - 264.0;
    properties(p, lang, (left + 14.0, top + 15.0, 236.0), e);
    spots.panel = (left, top + 24.0);
    // A barra de baixo.
    let middle = bottom + 18.0;
    let hint = words::hint(lang, true, e, &e.look());
    p.label_in(12.0, middle, w - 260.0, &hint, pen(13.0, SOFT));
    spots.hint = (12.0, middle);
    let step = lang.format("Grade {}", &[&e.step()]);
    let wide = width(&step, 14.0, false);
    p.label(w - 15.0, middle, &step, pen(14.0, INK).end());
    let measure = words::measure(e);
    p.label(w - 35.0 - wide, middle, &measure, pen(13.0, SOFT).end());
    spots.step = (w - 15.0 - wide, middle);
    for (a, b) in [
        ((0.0, top + 0.5), (w, top + 0.5)),
        ((0.0, bottom + 0.5), (w, bottom + 0.5)),
        ((54.5, top), (54.5, bottom)),
        ((left - 0.5, top), (left - 0.5, bottom)),
    ] {
        p.line(a, b, BORDER, 1.0);
    }
    outline(p, whole, 10.0);
    spots
}

fn outline(p: &mut Paper, a: Area, corner: f32) {
    p.block(a, corner, "none", STRONG);
}

/// Um ícone que se pode usar, ou que está apagado.
fn faded(on: bool) -> &'static str {
    match on {
        true => INK,
        false => "#ABA9A4",
    }
}

/// Uma ferramenta da barra.
pub fn tool(p: &mut Paper, a: Area, icon: &str, on: bool) {
    if on {
        p.block(a, 6.0, SELECTED, PRIMARY);
    }
    let color = if on { PRIMARY } else { INK };
    p.icon(icon, a.center(), 20.0, color);
}

/// O editor num telemóvel, com a origem no canto.
pub fn phone(p: &mut Paper, lang: AppLanguage, (w, h): (f32, f32), shown: &Shown) -> Spots {
    let e = shown.editor;
    let mut spots = Spots::default();
    let whole = area(0.0, 0.0, w, h);
    frame(p, area(-9.0, -9.0, w + 18.0, h + 18.0), 34.0);
    p.block(area(-9.0, -9.0, w + 18.0, h + 18.0), 34.0, INK, "");
    p.clipped(whole, 26.0, |p| {
        p.block(whole, 0.0, SURFACE, "");
        let top = 26.0;
        let middle = top + 26.0;
        let save = lang.tr("Salvar");
        let look = match e.is_modified() {
            true => Look::Main,
            false => Look::Off,
        };
        let wide = button_width(save, look);
        let a = area(w - 10.0 - wide, middle - 18.0, wide, 36.0);
        button(p, a, save, look);
        p.icon(REDO, (a.x - 24.0, middle), 20.0, faded(e.can_redo()));
        p.icon(UNDO, (a.x - 68.0, middle), 20.0, faded(e.can_undo()));
        title(p, 6.0, middle, a.x - 90.0 - 50.0, shown);
        spots.save = (a.x, middle);
        // Os dois desenhos, a toda a largura.
        let y = top + 52.0;
        let half = (w - 20.0) / 2.0;
        for (i, name) in [lang.tr("Em repouso"), lang.tr("Acionado")]
            .into_iter()
            .enumerate()
        {
            let look = match e.shows_active() == (i == 1) {
                true => Look::Chosen,
                false => Look::Flat,
            };
            let a = area(8.0 + (half + 4.0) * i as f32, y + 1.0, half, 34.0);
            button(p, a, name, look);
        }
        spots.tabs = (w / 2.0, y + 18.0);
        let top = y + 40.0;
        let bottom = h - 96.0;
        let canvas = area(0.0, top + 1.0, w, bottom - top - 1.0);
        p.canvas(canvas, 0.0, e, &shown.view);
        spots.canvas = canvas;
        // O que se faz ao que está escolhido, e as propriedades.
        if e.look().shapes > 0 {
            let all = [ROTATE, MIRROR, DUPLICATE, DELETE];
            let a = area(8.0, bottom - 54.0, 8.0 + 40.0 * all.len() as f32, 46.0);
            p.block(a, 8.0, SURFACE, STRONG);
            for (i, icon) in all.iter().enumerate() {
                let at = (a.x + 24.0 + 40.0 * i as f32, a.center().1);
                p.icon(icon, at, 20.0, INK);
            }
        }
        let a = area(w - 96.0, bottom - 54.0, 88.0, 46.0);
        p.block(a, 8.0, SURFACE, STRONG);
        p.icon(EDIT, (a.x + 24.0, a.center().1), 20.0, INK);
        p.icon(FIT, (a.x + 64.0, a.center().1), 20.0, INK);
        spots.panel = (a.x + 24.0, a.y);
        // O que fazer a seguir e o passo da grelha.
        let hint = words::hint(lang, false, e, &e.look());
        let small = pen(13.0, SOFT).tight();
        let tall = height(&hint, w - 110.0, small);
        p.paragraph(12.0, bottom + 23.0 - tall / 2.0, w - 110.0, &hint, small);
        let step = lang.format("Grade {}", &[&e.step()]);
        p.label(w - 12.0, bottom + 23.0, &step, pen(13.0, INK).bold().end());
        spots.step = (w - 12.0 - width(&step, 13.0, true), bottom + 23.0);
        // As ferramentas, em baixo.
        let y = bottom + 45.0;
        let each = (w - 8.0 - 14.0) / 8.0;
        for (i, icon) in TOOLS.iter().enumerate() {
            let a = area(4.0 + (each + 2.0) * i as f32, y, each, 46.0);
            tool(p, a, icon, Tool::ALL[i] == e.tool());
        }
        spots.tools = (w / 2.0, y);
        for y in [top, bottom] {
            p.line((0.0, y + 0.5), (w, y + 0.5), BORDER, 1.0);
        }
    });
    spots
}

/// Uma linha de um menu.
pub enum Entry<'a> {
    Item(&'a str),
    /// A que se escolhe.
    This(&'a str),
    Gap,
}

/// Um menu aberto, com o canto em `(x, y)`. Devolve a linha escolhida.
pub fn menu(p: &mut Paper, (x, y): Point, entries: &[Entry]) -> Area {
    let wide = |e: &Entry| match e {
        Entry::Item(t) | Entry::This(t) => width(t, 13.0, false),
        Entry::Gap => 0.0,
    };
    let w = entries.iter().map(wide).fold(0.0, f32::max) + 44.0;
    let tall = |e: &Entry| if matches!(e, Entry::Gap) { 9.0 } else { 27.0 };
    let h = entries.iter().map(tall).sum::<f32>() + 10.0;
    let a = area(x, y, w, h);
    p.shadow(a, 6.0);
    p.block(a, 6.0, SURFACE, STRONG);
    let mut y = y + 5.0;
    let mut chosen = a;
    for entry in entries {
        let row = area(x + 4.0, y, w - 8.0, tall(entry));
        match entry {
            Entry::Gap => {
                let middle = row.center().1;
                p.line((x + 8.0, middle), (a.right() - 8.0, middle), BORDER, 1.0);
            }
            Entry::Item(text) => p.label(x + 16.0, row.center().1, text, pen(13.0, INK)),
            Entry::This(text) => {
                p.block(row, 4.0, PRIMARY, "");
                p.label(x + 16.0, row.center().1, text, pen(13.0, WHITE));
                chosen = row;
            }
        }
        y += row.h;
    }
    chosen
}

/// Uma janela por cima das outras, com o título e a cruz.
pub fn card(p: &mut Paper, a: Area, name: &str) {
    p.shadow(a, 12.0);
    p.block(a, 12.0, SURFACE, STRONG);
    p.label(a.x + 20.0, a.y + 31.0, name, pen(16.0, INK).bold());
    p.icon(CLOSE, (a.right() - 27.0, a.y + 31.0), 20.0, INK);
}
