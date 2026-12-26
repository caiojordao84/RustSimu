//! Relatórios de cabos: o resumo de todos e o diagrama de cada um, com os condutores e os
//! bornes a que vão de um lado e do outro.

use super::connections::{self, Cut, End, Ink};
use super::page::{rule, text, wire, BOTTOM, INK, MARGIN, SECTION, SIZE, SOFT, TOP, W};
use super::{Align, Cell, Column, Kind, Project, Report, Section, Total};
use crate::base::letters::{rough_width, wrap};
use crate::project::cables::{self, Cable, Core};
use crate::project::numbering::{length_text, section, section_text, Nets};
use crate::text::i18n::AppLanguage;

/// Um condutor com o que está ligado de cada lado do traço do cabo: por cima e por baixo, ou à
/// esquerda e à direita.
struct Traced {
    core: Core,
    ends: [Option<End>; 2],
    /// Número do fio, se o tem.
    number: String,
    section: String,
}

fn trace(project: &Project) -> Vec<(Cable, Vec<Traced>)> {
    let all = cables::collect(project.pages);
    if all.is_empty() {
        return Vec::new();
    }
    let item = |page: usize, id: i32| {
        let mut items = project.pages[page].doc.items.iter();
        items.find(|i| i.id == id)
    };
    let cores: Vec<&Core> = all.iter().flat_map(|c| &c.cores).collect();
    let cuts: Vec<Cut> = cores.iter().map(|c| (c.page, c.wire, c.at)).collect();
    let flat = |n: usize| item(cores[n].page, cores[n].line).is_some_and(cables::is_flat);
    let mut sides = connections::sides(project.lang, project.pages, &cuts, flat).into_iter();
    let nets = Nets::of(project.pages);
    all.iter()
        .map(|cable| {
            let traced = |core: &Core| Traced {
                core: core.clone(),
                ends: sides.next().unwrap_or_default(),
                number: nets.number(project.pages, core.page, core.wire),
                section: (item(core.page, core.wire).and_then(section))
                    .map(section_text)
                    .unwrap_or_default(),
            };
            (cable.clone(), cable.cores.iter().map(traced).collect())
        })
        .collect()
}

fn push_new(list: &mut Vec<String>, text: &str) {
    if !text.is_empty() && !list.iter().any(|t| t == text) {
        list.push(text.to_string());
    }
}

/// Uma linha por cabo.
pub(super) fn summary(project: &Project) -> Report {
    let lang = project.lang;
    let columns = vec![
        Column::new(lang.tr("Cabo"), 90.0),
        Column::new(lang.tr("Tipo"), 203.0),
        Column::new(lang.tr("De"), 200.0),
        Column::new(lang.tr("Para"), 200.0),
        Column::new(lang.tr("Onde está"), 140.0),
        Column::new(lang.tr("Condutores"), 90.0).align(Align::Right),
        Column::new(lang.tr("Comprimento (m)"), 120.0).align(Align::Right),
    ];
    let mut report = Report::new(lang, Kind::Cables, columns);
    let mut rows = Vec::new();
    let mut lengths = Vec::new();
    for (cable, cores) in trace(project) {
        let mut sides = [Vec::new(), Vec::new()];
        for (side, tags) in sides.iter_mut().enumerate() {
            for end in cores.iter().filter_map(|c| c.ends[side].as_ref()) {
                push_new(tags, &end.tag);
            }
        }
        let mut places = Vec::new();
        for &(page, id) in &cable.lines {
            let p = &project.pages[page];
            if let Some(line) = p.doc.items.iter().find(|i| i.id == id) {
                push_new(&mut places, &connections::place(page, line, p));
            }
        }
        lengths.push(cable.length_cm);
        rows.push(vec![
            Cell::Text(cable.name),
            Cell::Text(cable.kind),
            Cell::Text(sides[0].join(", ")),
            Cell::Text(sides[1].join(", ")),
            Cell::Text(places.join(", ")),
            Cell::Number(cores.len() as u32),
            Cell::Length(cable.length_cm.map(i64::from)),
        ]);
    }
    if lengths.iter().any(Option::is_some) {
        report.total = Some(Total {
            column: 6,
            cents: lengths.iter().flatten().map(|cm| i64::from(*cm)).sum(),
            note: match lengths.iter().filter(|cm| cm.is_none()).count() {
                0 => String::new(),
                n => lang.format("Cabos sem comprimento excluídos do total: {}", &[&n]),
            },
        });
    }
    report.sections = vec![Section {
        rows,
        ..Default::default()
    }];
    report
}

/// Uma secção por cabo, com uma linha por condutor. No PDF é um desenho: ver [`pages`].
pub(super) fn diagrams(project: &Project) -> Report {
    let lang = project.lang;
    let column = |name: &str, width: f32| Column::new(lang.tr(name), width);
    let columns = vec![
        column("De", 160.0),
        column("Borne", 60.0),
        column("Onde está", 100.0),
        column("Condutor", 80.0),
        column("Cor", 123.0),
        column("Fio", 80.0),
        column("Seção", 120.0),
        column("Para", 160.0),
        column("Borne", 60.0),
        column("Onde está", 100.0),
    ];
    let mut report = Report::new(lang, Kind::CableDiagrams, columns);
    report.group = lang.tr("Cabo").to_string();
    for (cable, cores) in trace(project) {
        if cores.is_empty() {
            continue;
        }
        let length = (cable.length_cm).map(|cm| format!("{} m", length_text(lang, cm)));
        let title: Vec<String> = [cable.name, cable.kind, length.unwrap_or_default()]
            .into_iter()
            .filter(|t| !t.is_empty())
            .collect();
        let rows = cores.into_iter().map(|c| {
            let side = |end: &Option<End>| {
                let end = end.as_ref();
                let of = |get: fn(&End) -> &String| Cell::text(end.map_or("", |e| get(e)));
                [of(|e| &e.tag), of(|e| &e.label), of(|e| &e.place)]
            };
            let core = [
                Cell::text(&*c.core.mark),
                Cell::Inks(vec![mark_ink(&c.core.mark)]),
                Cell::Text(c.number),
                Cell::Text(c.section),
            ];
            let [from, to] = &c.ends;
            side(from).into_iter().chain(core).chain(side(to)).collect()
        });
        report.sections.push(Section {
            title: title.join(" · "),
            rows: rows.collect(),
        });
    }
    report
}

/// A cor que a marca de um condutor diz.
fn mark_ink(mark: &str) -> Option<Ink> {
    let (rgb, stripe) = cables::mark_colors(mark)?;
    let swatch = crate::project::wires::SWATCHES
        .iter()
        .find(|s| s.0 == rgb)?;
    Some(Ink {
        name: swatch.1.to_string(),
        rgb,
        stripe,
    })
}

// --- Desenho --------------------------------------------------------------------------------

/// Altura de um condutor no diagrama.
const ROW: f32 = 30.0;
/// Espaço entre dois cabos.
const BETWEEN: f32 = 26.0;
/// Largura do aparelho e do borne.
const DEVICE: f32 = 200.0;
const PIN: f32 = 56.0;
/// Metade da largura da bainha.
const SHEATH: f32 = 62.0;

/// Os diagramas em páginas: os aparelhos dos dois lados e os condutores a passar na bainha.
pub(super) fn pages(lang: AppLanguage, report: &Report) -> Vec<String> {
    let mut pages = Vec::new();
    let mut body = String::new();
    let mut y = TOP;
    for section in &report.sections {
        let rows: Vec<Vec<&str>> = (section.rows.iter())
            .map(|row| row.iter().map(written).collect())
            .collect();
        let whole = SECTION + rows.len() as f32 * ROW;
        // Um cabo só se parte se não couber numa página.
        let most = if whole <= BOTTOM - TOP {
            whole
        } else {
            SECTION + ROW
        };
        if y > TOP && y + most > BOTTOM {
            pages.push(std::mem::take(&mut body));
            y = TOP;
        }
        let mut title = section.title.clone();
        let mut rest = &rows[..];
        while !rest.is_empty() {
            let room = ((BOTTOM - y - SECTION) / ROW) as usize;
            let (now, later) = rest.split_at(room.clamp(1, rest.len()));
            let named = text(MARGIN, y + 18.0, &title, 14.0, Align::Left, true, INK);
            body.push_str(&named);
            y += SECTION;
            body.push_str(&block(now, y));
            y += now.len() as f32 * ROW + BETWEEN;
            rest = later;
            if !rest.is_empty() {
                pages.push(std::mem::take(&mut body));
                y = TOP;
                title = lang.format("{} (continuação)", &[&section.title]);
            }
        }
    }
    pages.push(body);
    pages
}

fn written(cell: &Cell) -> &str {
    match cell {
        Cell::Text(text) => text,
        _ => "",
    }
}

fn block(rows: &[Vec<&str>], top: f32) -> String {
    let middle = W / 2.0;
    let (left, right) = (MARGIN + DEVICE + PIN, W - MARGIN - DEVICE - PIN);
    let tall = rows.len() as f32 * ROW;
    let mut out = format!(
        "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"12\" fill=\"#f3f4f6\" stroke=\"{SOFT}\" stroke-width=\"1.2\"/>\n",
        middle - SHEATH,
        top + 1.0,
        2.0 * SHEATH,
        tall - 2.0,
    );
    let centered = |x: f32, y: f32, t: &str, size: f32, bold: bool, ink: &str| {
        text(x, y, t, size, Align::Center, bold, ink)
    };
    for (n, row) in rows.iter().enumerate() {
        let y = top + (n as f32 + 0.5) * ROW;
        let mark = row[3];
        let (rgb, stripe) = cables::mark_colors(mark).unwrap_or((0x111827, None));
        out.push_str(&wire(left, right, y, rgb, stripe));
        let half = rough_width(mark, SIZE) / 2.0 + 6.0;
        out.push_str(&format!(
            "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"17\" rx=\"4\" fill=\"#ffffff\" stroke=\"{SOFT}\" stroke-width=\"0.8\"/>\n",
            middle - half,
            y - 8.5,
            2.0 * half,
        ));
        out.push_str(&centered(middle, y + 4.0, mark, SIZE, true, INK));
        let beside = (middle - SHEATH - left) / 2.0;
        out.push_str(&centered(left + beside, y - 5.0, row[5], 10.0, false, SOFT));
        out.push_str(&centered(
            right - beside,
            y - 5.0,
            row[6],
            10.0,
            false,
            SOFT,
        ));
    }
    let sides = [
        (0, MARGIN, MARGIN + DEVICE, left),
        (7, W - MARGIN - DEVICE, right, right),
    ];
    for (first, device, pin, tip) in sides {
        let own = |row: &[&str]| (row[first].to_string(), row[first + 2].to_string());
        let mut from = 0;
        while from < rows.len() {
            let (tag, place) = own(&rows[from]);
            let same = rows[from..]
                .iter()
                .take_while(|r| own(r) == own(&rows[from]));
            let to = from + same.count();
            let (y0, y1) = (top + from as f32 * ROW, top + to as f32 * ROW);
            if tag.is_empty() {
                // Um fio por ligar deste lado: acaba numa ponta solta.
                for n in from..to {
                    let y = top + (n as f32 + 0.5) * ROW;
                    out.push_str(&format!("<circle cx=\"{tip:.1}\" cy=\"{y:.1}\" r=\"4\" fill=\"#ffffff\" stroke=\"{INK}\" stroke-width=\"1.2\"/>\n"));
                }
                from = to;
                continue;
            }
            for (x, width) in [(device, DEVICE), (pin, PIN)] {
                out.push_str(&format!("<rect x=\"{x:.1}\" y=\"{y0:.1}\" width=\"{width:.1}\" height=\"{:.1}\" fill=\"#ffffff\" stroke=\"{INK}\" stroke-width=\"1\"/>\n", y1 - y0));
            }
            let (x, y) = (device + DEVICE / 2.0, (y0 + y1) / 2.0);
            let tag = wrap(&tag, DEVICE - 12.0, 12.0).swap_remove(0);
            let up = if place.is_empty() { 4.0 } else { -2.0 };
            out.push_str(&centered(x, y + up, &tag, 12.0, true, INK));
            let place = wrap(&place, DEVICE - 12.0, 9.5).swap_remove(0);
            out.push_str(&centered(x, y + 10.5, &place, 9.5, false, SOFT));
            for (n, row) in rows.iter().enumerate().take(to).skip(from) {
                let y = top + (n as f32 + 0.5) * ROW;
                let x = pin + PIN / 2.0;
                out.push_str(&centered(x, y + 4.0, row[first + 1], SIZE, false, INK));
                if n > from {
                    let y = top + n as f32 * ROW;
                    out.push_str(&rule(pin, pin + PIN, y, "#d1d5db", 0.8));
                }
            }
            from = to;
        }
    }
    out
}
