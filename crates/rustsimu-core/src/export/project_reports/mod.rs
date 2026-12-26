//! Relatórios do projeto: capa, índice das folhas, listas de peças, réguas de bornes e lista
//! de ligações.
//!
//! Cada relatório é uma tabela ([`Report`]). A mesma tabela sai em páginas A4 ([`page`]), que
//! se juntam às folhas no PDF e na impressão, em Excel ([`xlsx`]) e em CSV.

mod cables;
pub mod connections;
mod page;
mod qr;
#[cfg(test)]
mod tests;
mod xlsx;

use std::sync::Arc;

use connections::{Connection, End, Ink};

use crate::library::articles::{self, Photos};
use crate::model::parts_list::PartsList;
use crate::model::ProjectPage;
use crate::project::numbering::section_text;
use crate::project::parts::{self, Row};
use crate::project::wires::{pin_name, WireColors};
use crate::sheet::sheet_tree::Group;
use crate::text::i18n::AppLanguage;

pub use page::{layout, parts_pages, Page};
pub use xlsx::to_xlsx;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Cover,
    Index,
    Parts,
    Devices,
    Terminals,
    Connections,
    Cables,
    CableDiagrams,
}

impl Kind {
    pub const ALL: [Kind; 8] = [
        Kind::Cover,
        Kind::Index,
        Kind::Parts,
        Kind::Devices,
        Kind::Terminals,
        Kind::Connections,
        Kind::Cables,
        Kind::CableDiagrams,
    ];

    /// Nome por traduzir.
    pub fn label(self) -> &'static str {
        match self {
            Kind::Cover => "Capa",
            Kind::Index => "Índice das folhas",
            Kind::Parts => "Lista de peças",
            Kind::Devices => "Lista de peças por aparelho",
            Kind::Terminals => "Réguas de bornes",
            Kind::Connections => "Lista de ligações",
            Kind::Cables => "Resumo dos cabos",
            Kind::CableDiagrams => "Diagramas dos cabos",
        }
    }
}

/// De onde saem os relatórios.
#[derive(Clone, Copy)]
pub struct Project<'a> {
    pub lang: AppLanguage,
    pub pages: &'a [ProjectPage],
    pub parts: &'a PartsList,
    pub colors: WireColors,
    /// As fotografias dos artigos, do catálogo deste computador.
    pub photos: &'a Photos,
    /// Nome do ficheiro, para quando o carimbo não tem título.
    pub name: &'a str,
}

impl Project<'_> {
    pub fn title(&self) -> String {
        (self.pages.first())
            .map(|p| p.doc.title_block.title.trim())
            .filter(|t| !t.is_empty())
            .unwrap_or(self.name)
            .to_string()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone)]
pub struct Column {
    pub title: String,
    /// Título mais curto, para as páginas.
    short: Option<String>,
    /// Largura na página, em pixels (a folha tem 1043 úteis).
    width: f32,
    align: Align,
    /// O número de um borne, desenhado como o borne numa régua.
    boxed: bool,
}

impl Column {
    fn new(title: impl Into<String>, width: f32) -> Self {
        Self {
            title: title.into(),
            short: None,
            width,
            align: Align::Left,
            boxed: false,
        }
    }

    fn align(self, align: Align) -> Self {
        Self { align, ..self }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Cell {
    /// Pode ter várias linhas.
    Text(String),
    Number(u32),
    /// Em cêntimos.
    Money(Option<i64>),
    /// Em centímetros; mostra-se em metros.
    Length(Option<i64>),
    /// Quantidade × preço da mesma linha (ver [`Report::product`]).
    Product(Option<i64>),
    /// Uma cor de fio por linha.
    Inks(Vec<Option<Ink>>),
    /// Fotografia em JPEG; só nas páginas.
    Photo(Option<Arc<Vec<u8>>>),
    /// Endereço: nas páginas é um QR code, nas folhas de cálculo uma ligação.
    Link(String),
}

impl Cell {
    fn text(text: impl Into<String>) -> Self {
        Self::Text(text.into())
    }

    /// Um endereço que um navegador abre passa a ligação; outra coisa continua a ser texto.
    fn link(text: &str) -> Self {
        match articles::web_address(text) {
            Some(address) => Self::Link(address),
            None => Self::text(text),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Section {
    /// Vazio se a tabela não se divide.
    pub title: String,
    pub rows: Vec<Vec<Cell>>,
}

#[derive(Debug, Clone)]
pub struct Total {
    /// Coluna que se soma.
    pub column: usize,
    pub cents: i64,
    pub note: String,
}

#[derive(Debug, Clone)]
pub struct Report {
    pub kind: Kind,
    pub title: String,
    pub columns: Vec<Column>,
    pub sections: Vec<Section>,
    /// Nome da coluna que diz a secção, nas folhas de cálculo.
    group: String,
    /// Colunas da quantidade e do preço que dão os [`Cell::Product`].
    product: (usize, usize),
    pub total: Option<Total>,
    pub currency: String,
}

impl Report {
    fn new(lang: AppLanguage, kind: Kind, columns: Vec<Column>) -> Self {
        Self {
            kind,
            title: lang.tr(kind.label()).to_string(),
            columns,
            sections: Vec::new(),
            group: String::new(),
            product: (0, 0),
            total: None,
            currency: String::new(),
        }
    }

    /// Linhas de todas as secções.
    pub fn len(&self) -> usize {
        self.sections.iter().map(|s| s.rows.len()).sum()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// O mesmo relatório sem as fotografias, para as folhas de cálculo.
    fn without_photos(&self) -> std::borrow::Cow<'_, Report> {
        use std::borrow::Cow;
        let row = self.sections.iter().flat_map(|s| &s.rows).next();
        let photo = |c: &Cell| matches!(c, Cell::Photo(_));
        let Some(at) = row.and_then(|r| r.iter().position(photo)) else {
            return Cow::Borrowed(self);
        };
        let before = |column: usize| column - usize::from(column > at);
        let mut out = self.clone();
        out.columns.remove(at);
        for row in out.sections.iter_mut().flat_map(|s| &mut s.rows) {
            row.remove(at);
        }
        out.product = (before(self.product.0), before(self.product.1));
        if let Some(total) = &mut out.total {
            total.column = before(total.column);
        }
        Cow::Owned(out)
    }
}

/// O relatório, tal como vai para uma folha de cálculo. No PDF, o índice leva também as
/// páginas: ver [`layout`].
pub fn build(project: &Project, kind: Kind) -> Report {
    match kind {
        Kind::Cover => cover(project),
        Kind::Index => index(project, None),
        Kind::Parts => {
            let rows = parts::build_rows_in(project.lang, project.pages, project.parts);
            let currency = &project.parts.currency;
            parts_list_with(project.lang, &rows, currency, project.photos)
        }
        Kind::Devices => devices(project),
        Kind::Terminals => terminals(project),
        Kind::Connections => wiring(project),
        Kind::Cables => cables::summary(project),
        Kind::CableDiagrams => cables::diagrams(project),
    }
}

fn cover(project: &Project) -> Report {
    let lang = project.lang;
    let columns = vec![
        Column::new(lang.tr("Campo"), 300.0),
        Column::new(lang.tr("Valor"), 500.0),
    ];
    let mut report = Report::new(lang, Kind::Cover, columns);
    let block = project.pages.first().map(|p| &p.doc.title_block);
    let field = |get: fn(&crate::model::TitleBlock) -> &String| {
        Cell::Text(block.map_or(String::new(), |b| get(b).trim().to_string()))
    };
    let sheets = u32::try_from(project.pages.len()).unwrap_or(u32::MAX);
    let rows = [
        ("Título do projeto", Cell::Text(project.title())),
        ("Entidade / Cliente:", field(|b| &b.entity)),
        ("Autor / Projetista:", field(|b| &b.drawn_by)),
        ("Verificado por:", field(|b| &b.checked_by)),
        ("Revisão / Assinatura Técnica:", field(|b| &b.signature)),
        ("Data do desenho", field(|b| &b.drawn_date)),
        ("Número de folhas", Cell::Number(sheets)),
    ];
    let rows = rows
        .into_iter()
        .filter(|(_, value)| *value != Cell::text(""))
        .map(|(name, value)| {
            let name = lang.tr(name).trim_end_matches(':').to_string();
            vec![Cell::Text(name), value]
        })
        .collect();
    report.sections = vec![Section {
        rows,
        ..Default::default()
    }];
    report
}

/// As páginas do PDF que o índice indica.
struct Book {
    /// A da primeira folha, se as folhas vão no PDF.
    first: Option<usize>,
    /// Os relatórios que vêm depois das folhas, cada um com a sua.
    entries: Vec<(String, usize)>,
}

/// O índice. O local e a função só têm coluna se alguma folha os tiver.
fn index(project: &Project, book: Option<&Book>) -> Report {
    let lang = project.lang;
    let groups: Vec<Group> = project.pages.iter().map(Group::of).collect();
    let locations = groups.iter().any(|g| !g.location.is_empty());
    let functions = groups.iter().any(|g| !g.function.is_empty());
    let grouped = [
        locations.then(|| Column::new(lang.tr("Local"), 170.0)),
        functions.then(|| Column::new(lang.tr("Função"), 170.0)),
    ];
    let mut columns = vec![Column::new(lang.tr("Folha"), 80.0)];
    columns.extend(grouped.into_iter().flatten());
    // O que resta da página, a contar com o número da página, ao fim.
    let left = 883.0 - 170.0 * (columns.len() - 1) as f32;
    columns.push(Column::new(lang.tr("Nome"), left / 2.0));
    columns.push(Column::new(lang.tr("Descrição"), left / 2.0));
    if book.is_some() {
        columns.push(Column::new(lang.tr("Página"), 80.0).align(Align::Right));
    }
    let mut report = Report::new(lang, Kind::Index, columns);
    let mut rows = Vec::new();
    for (i, page) in project.pages.iter().enumerate() {
        let block = &page.doc.title_block;
        let group = &groups[i];
        let mut row = vec![Cell::Number(i as u32 + 1)];
        row.extend(locations.then(|| Cell::text(&group.location)));
        row.extend(functions.then(|| Cell::text(&group.function)));
        row.push(Cell::text(page.name.trim()));
        row.push(Cell::text(block.subtitle.trim()));
        if let Some(book) = book {
            let page = book.first.map(|f| (f + i).to_string()).unwrap_or_default();
            row.push(Cell::Text(page));
        }
        rows.push(row);
    }
    for (title, page) in book.into_iter().flat_map(|b| &b.entries) {
        let blank = 1 + usize::from(locations) + usize::from(functions);
        let mut row = vec![Cell::text(""); blank];
        row.extend([
            Cell::text(title),
            Cell::text(""),
            Cell::Text(page.to_string()),
        ]);
        rows.push(row);
    }
    report.sections = vec![Section {
        rows,
        ..Default::default()
    }];
    report
}

/// Lista de peças: TAG, descrição, quantidade, modelo, marca, preço e subtotal, com o total.
/// As linhas postas fora da lista não aparecem.
pub fn parts_list(lang: AppLanguage, rows: &[Row], currency: &str) -> Report {
    parts_list_with(lang, rows, currency, &Photos::new())
}

/// A lista de peças com as fotografias dos artigos. A fotografia, a unidade e a ficha técnica
/// só têm coluna se alguma linha as tiver.
pub fn parts_list_with(lang: AppLanguage, rows: &[Row], currency: &str, photos: &Photos) -> Report {
    let rows: Vec<&Row> = rows.iter().filter(|r| !r.data.excluded).collect();
    let photo = |r: &Row| articles::photo_of(photos, &r.data).cloned();
    let with_photo = rows.iter().any(|r| photo(r).is_some());
    let with_unit = rows.iter().any(|r| !r.data.unit.trim().is_empty());
    let with_link = rows.iter().any(|r| !r.data.link.trim().is_empty());
    let currency = currency.trim();
    let unit = match currency {
        "" => String::new(),
        c => format!(" ({c})"),
    };
    let price = format!("{}{unit}", lang.tr("Preço unitário"));
    let mut quantity = Column::new(lang.tr("Quantidade"), 50.0).align(Align::Right);
    quantity.short = Some(lang.tr("Qtd.").to_string());
    // Cada coluna a mais tira o seu lugar às do texto.
    let extra = [(with_photo, 80.0), (with_unit, 50.0), (with_link, 80.0)];
    let extra: f32 = extra.iter().filter(|e| e.0).map(|e| e.1).sum();
    let mut columns = vec![Column::new("TAG", 170.0 - extra * 0.2)];
    if with_photo {
        columns.push(Column::new(lang.tr("Foto"), 80.0).align(Align::Center));
    }
    columns.push(Column::new(lang.tr("Descrição"), 353.0 - extra * 0.8));
    let counted = columns.len();
    columns.push(quantity);
    if with_unit {
        let mut column = Column::new(lang.tr("Unidade"), 50.0);
        column.short = Some(lang.tr("Un.").to_string());
        columns.push(column);
    }
    columns.push(Column::new(lang.tr("Modelo"), 140.0));
    columns.push(Column::new(lang.tr("Marca"), 110.0));
    let priced = columns.len();
    columns.push(Column::new(price, 120.0).align(Align::Right));
    columns.push(Column::new(format!("Subtotal{unit}"), 100.0).align(Align::Right));
    if with_link {
        let mut column = Column::new(lang.tr("Ficha técnica"), 80.0).align(Align::Center);
        column.short = Some(lang.tr("Ficha").to_string());
        columns.push(column);
    }
    let mut report = Report::new(lang, Kind::Parts, columns);
    let rows_out = (rows.iter())
        .map(|r| {
            let mut row = vec![Cell::Text(r.tags_label())];
            if with_photo {
                row.push(Cell::Photo(photo(r)));
            }
            row.push(Cell::text(&*r.description));
            row.push(Cell::Number(r.quantity));
            if with_unit {
                row.push(Cell::text(r.data.unit.trim()));
            }
            row.push(Cell::text(&*r.data.model));
            row.push(Cell::text(&*r.data.brand));
            row.push(Cell::Money(r.unit_cents));
            row.push(Cell::Product(r.subtotal_cents));
            if with_link {
                row.push(Cell::link(r.data.link.trim()));
            }
            row
        })
        .collect();
    report.sections = vec![Section {
        rows: rows_out,
        ..Default::default()
    }];
    report.product = (counted, priced);
    report.currency = currency.to_string();
    let missing = rows.iter().filter(|r| r.lacks_price()).count();
    report.total = Some(Total {
        column: priced + 1,
        cents: parts::total_cents(rows.iter().copied()),
        note: match missing {
            0 => String::new(),
            n => lang.format("Linhas sem preço excluídas do total: {}", &[&n]),
        },
    });
    report
}

/// Uma linha por aparelho, com o sítio de cada uma das suas partes no esquema.
fn devices(project: &Project) -> Report {
    let lang = project.lang;
    let columns = vec![
        Column::new("TAG", 110.0),
        Column::new(lang.tr("Descrição"), 383.0),
        Column::new(lang.tr("Modelo"), 170.0),
        Column::new(lang.tr("Marca"), 130.0),
        Column::new(lang.tr("Onde está"), 250.0),
    ];
    let mut report = Report::new(lang, Kind::Devices, columns);
    let rows = parts::listed_devices(lang, project.pages, project.parts)
        .into_iter()
        .map(|d| {
            let mut places: Vec<String> = Vec::new();
            for (page, id) in d.places {
                let p = &project.pages[page];
                if let Some(item) = p.doc.items.iter().find(|i| i.id == id) {
                    let place = connections::place(page, item, p);
                    if !places.contains(&place) {
                        places.push(place);
                    }
                }
            }
            vec![
                Cell::Text(d.tag),
                Cell::Text(d.description),
                Cell::Text(d.data.model),
                Cell::Text(d.data.brand),
                Cell::Text(places.join(", ")),
            ]
        })
        .collect();
    report.sections = vec![Section {
        rows,
        ..Default::default()
    }];
    report
}

/// Uma secção por régua; em cada borne, o que está ligado de um lado e do outro.
fn terminals(project: &Project) -> Report {
    let lang = project.lang;
    let mut number = Column::new(lang.tr("Borne"), 90.0).align(Align::Center);
    number.boxed = true;
    let side = |n: i32| lang.format("Ligado ao lado {}", &[&n]);
    let columns = vec![
        Column::new(side(1), 313.0).align(Align::Right),
        Column::new(lang.format("Cor {}", &[&1]), 120.0).align(Align::Right),
        number,
        Column::new(lang.format("Cor {}", &[&2]), 120.0),
        Column::new(side(2), 313.0),
        Column::new(lang.tr("Onde está"), 87.0),
    ];
    let mut report = Report::new(lang, Kind::Terminals, columns);
    report.group = lang.tr("Régua").to_string();

    let wires = connections::collect(lang, project.pages, &project.colors);
    // Um lado de um borne: as outras pontas dos fios que lá chegam e as cores deles.
    type Side = Vec<(End, Option<Ink>)>;
    struct Terminal {
        number: String,
        sides: [Side; 2],
        place: String,
    }
    let mut strips: Vec<(String, Vec<Terminal>)> = Vec::new();
    for (page, p) in project.pages.iter().enumerate() {
        for item in &p.doc.items {
            if !crate::symbols::is_terminal_item(item) {
                continue;
            }
            let count = crate::sim::graph::item_pin_points(item).len();
            let names: Vec<String> = (0..count).map(|i| pin_name(item, i)).collect();
            let at = |pin: usize| -> Vec<(&End, &End, &Connection)> {
                let own = |e: &End| e.item == item.id && e.pin == Some(pin);
                (wires.iter().filter(|c| c.page == page))
                    .flat_map(|c| [(&c.from, &c.to, c), (&c.to, &c.from, c)])
                    .filter(|(me, _, _)| own(me))
                    .collect()
            };
            let tag = match item.tag.trim() {
                "" => "-X".to_string(),
                tag => tag.to_string(),
            };
            let position = strips.iter().position(|s| s.0.eq_ignore_ascii_case(&tag));
            let position = position.unwrap_or_else(|| {
                strips.push((tag, Vec::new()));
                strips.len() - 1
            });
            let mut used = vec![false; count];
            for first in 0..count {
                if std::mem::replace(&mut used[first], true) {
                    continue;
                }
                // O outro lado do mesmo borne tem o mesmo nome.
                let second = (first + 1..count).find(|&k| !used[k] && names[k] == names[first]);
                let mut sides = [Side::new(), Side::new()];
                for (me, other, c) in at(first) {
                    // Um borne desenhado com um só ponto: o lado é o de onde vem o fio.
                    let below = (other.at.1, other.at.0) > (me.at.1, me.at.0);
                    let side = usize::from(second.is_none() && below);
                    sides[side].push((other.clone(), c.ink.clone()));
                }
                if let Some(second) = second {
                    used[second] = true;
                    let more = at(second).into_iter();
                    sides[1].extend(more.map(|(_, other, c)| (other.clone(), c.ink.clone())));
                }
                strips[position].1.push(Terminal {
                    number: names[first].clone(),
                    sides,
                    place: connections::place(page, item, p),
                });
            }
        }
    }
    strips.sort_by(|a, b| crate::base::order::natural_cmp(&a.0, &b.0));
    report.sections = strips
        .into_iter()
        .map(|(tag, mut terminals)| {
            terminals.sort_by(|a, b| crate::base::order::natural_cmp(&a.number, &b.number));
            let numbers: Vec<String> = terminals.iter().map(|t| t.number.clone()).collect();
            let rows = terminals.into_iter().map(|t| {
                let repeated = numbers.iter().filter(|n| **n == t.number).count() > 1;
                let number = match repeated {
                    true => format!("{}\n{}", t.number, lang.tr("(repetido)")),
                    false => t.number,
                };
                let targets = |side: &Side| {
                    let lines: Vec<String> = side.iter().map(|(e, _)| target(e)).collect();
                    Cell::Text(lines.join("\n"))
                };
                let inks = |side: &Side| Cell::Inks(side.iter().map(|s| s.1.clone()).collect());
                vec![
                    targets(&t.sides[0]),
                    inks(&t.sides[0]),
                    Cell::Text(number),
                    inks(&t.sides[1]),
                    targets(&t.sides[1]),
                    Cell::Text(t.place),
                ]
            });
            Section {
                rows: rows.collect(),
                title: tag,
            }
        })
        .collect();
    report
}

/// `-KM1:13 (2.C4)`.
fn target(end: &End) -> String {
    let mut out = end.tag.clone();
    if !end.label.is_empty() {
        out.push(':');
        out.push_str(&end.label);
    }
    if !end.place.is_empty() {
        out.push_str(&format!(" ({})", end.place));
    }
    out
}

/// De que borne a que borne vai cada fio, e à parte os tubos.
fn wiring(project: &Project) -> Report {
    let lang = project.lang;
    let wires = connections::collect(lang, project.pages, &project.colors);
    // A secção e o comprimento só ocupam a folha se algum fio os tiver.
    let sized = (project.pages.iter().flat_map(|p| &p.doc.items))
        .any(|i| i.section.is_some() || i.length_cm.is_some());
    let (end, pin, line, ink, at) = match sized {
        true => (180.0, 60.0, 55.0, 130.0, 140.0),
        false => (205.0, 70.0, 70.0, 150.0, 210.0),
    };
    let mut columns = vec![
        Column::new(lang.tr("De"), end),
        Column::new(lang.tr("Borne"), pin),
        Column::new(lang.tr("Para"), end),
        Column::new(lang.tr("Borne"), pin),
        Column::new(lang.tr("Linha"), line),
        Column::new(lang.tr("Cor"), ink),
        Column::new(lang.tr("Fio"), 63.0),
    ];
    if sized {
        columns.extend([
            Column::new(lang.tr("Seção"), 70.0),
            Column::new(lang.tr("Comprimento (m)"), 105.0).align(Align::Right),
        ]);
    }
    let length = columns.len() - 1;
    columns.push(Column::new(lang.tr("Onde está"), at));
    let mut report = Report::new(lang, Kind::Connections, columns);
    report.group = lang.tr("Tipo").to_string();
    for (title, medium) in [
        ("Fios", None),
        ("Tubos de ar", Some(false)),
        ("Tubos de óleo", Some(true)),
    ] {
        let rows: Vec<Vec<Cell>> = (wires.iter().filter(|c| c.oil == medium))
            .map(|c| {
                let place = match (&c.from.place, &c.to.place) {
                    (a, b) if a == b || b.is_empty() => a.clone(),
                    (a, b) if a.is_empty() => b.clone(),
                    (a, b) => format!("{a} → {b}"),
                };
                let mut row = vec![
                    Cell::text(&*c.from.tag),
                    Cell::text(&*c.from.label),
                    Cell::text(&*c.to.tag),
                    Cell::text(&*c.to.label),
                    Cell::text(c.conductor.map_or("", |l| l.short())),
                    Cell::Inks(vec![c.ink.clone()]),
                    Cell::text(&*c.number),
                ];
                if sized {
                    let sections = c.sections.iter().map(|s| section_text(s));
                    row.push(Cell::Text(sections.collect::<Vec<_>>().join(" / ")));
                    row.push(Cell::Length(c.length_cm.map(i64::from)));
                }
                row.push(Cell::Text(place));
                row
            })
            .collect();
        if !rows.is_empty() {
            report.sections.push(Section {
                title: lang.tr(title).to_string(),
                rows,
            });
        }
    }
    // Um tubo ou dois bornes encostados não têm comprimento de fio.
    let cut: Vec<_> = (wires.iter())
        .filter(|c| c.oil.is_none() && c.ink.is_some())
        .map(|c| c.length_cm)
        .collect();
    if cut.iter().any(Option::is_some) {
        report.total = Some(Total {
            column: length,
            cents: cut.iter().flatten().map(|cm| i64::from(*cm)).sum(),
            note: match cut.iter().filter(|cm| cm.is_none()).count() {
                0 => String::new(),
                n => lang.format("Fios sem comprimento excluídos do total: {}", &[&n]),
            },
        });
    }
    report
}

/// As cores de uma célula, escritas.
fn ink_names(lang: AppLanguage, inks: &[Option<Ink>]) -> Vec<String> {
    let one = |ink: &Ink| {
        let name = lang.tr(&ink.name).to_string();
        let stripe = ink.stripe.and_then(|rgb| {
            let found = crate::project::wires::SWATCHES
                .iter()
                .find(|s| s.0 == rgb)?;
            Some(lang.tr(found.1).to_lowercase())
        });
        match stripe {
            Some(stripe) => format!("{name}/{stripe}"),
            None => name,
        }
    };
    inks.iter()
        .map(|i| i.as_ref().map(one).unwrap_or_default())
        .collect()
}

/// CSV com `;` e vírgula decimal, que as folhas de cálculo em português abrem sem perguntas.
pub fn to_csv(lang: AppLanguage, report: &Report) -> String {
    fn cell(s: &str) -> String {
        if s.contains([';', '"', '\n', '\r']) {
            format!("\"{}\"", s.replace('"', "\"\""))
        } else {
            s.to_string()
        }
    }
    let report = &*report.without_photos();
    let decimal = if lang == AppLanguage::En { '.' } else { ',' };
    let amount = |c: i64| format!("{}{decimal}{:02}", c / 100, c % 100);
    let grouped = !report.group.is_empty();
    let mut lines: Vec<Vec<String>> = Vec::new();
    let titles = report.columns.iter().map(|c| cell(&c.title));
    let group = grouped.then(|| cell(&report.group));
    lines.push(group.into_iter().chain(titles).collect());
    for section in &report.sections {
        for row in &section.rows {
            let values = row.iter().map(|value| match value {
                Cell::Text(t) => cell(&t.replace('\n', ", ")),
                Cell::Number(n) => n.to_string(),
                Cell::Money(c) | Cell::Length(c) | Cell::Product(c) => {
                    c.map(amount).unwrap_or_default()
                }
                Cell::Inks(inks) => cell(&ink_names(lang, inks).join(", ")),
                Cell::Link(address) => cell(address),
                Cell::Photo(_) => String::new(),
            });
            let group = grouped.then(|| cell(&section.title));
            lines.push(group.into_iter().chain(values).collect());
        }
    }
    if let Some(total) = &report.total {
        let mut line = vec![String::new(); report.columns.len()];
        line[total.column - 1] = "Total".into();
        line[total.column] = amount(total.cents);
        lines.push(line);
    }
    let mut out = String::from("\u{feff}");
    for line in lines {
        out.push_str(&line.join(";"));
        out.push_str("\r\n");
    }
    out
}

/// A lista de peças em CSV.
pub fn to_csv_in(lang: AppLanguage, rows: &[Row], currency: &str) -> String {
    to_csv(lang, &parts_list(lang, rows, currency))
}
