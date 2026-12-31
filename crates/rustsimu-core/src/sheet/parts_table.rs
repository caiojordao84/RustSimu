//! Tabela de peças dentro da folha.
//!
//! O ficheiro guarda só o canto da tabela e as escolhas dela: que peças mostra, a altura das
//! letras e em quantas colunas se divide. As linhas saem sempre do esquema, com [`refresh`],
//! e ficam em [`Tables`] para a folha, o PDF e as imagens desenharem o mesmo.

use std::sync::Arc;

use crate::base::letters::{rough_width, wrap};
use crate::base::order::natural_cmp;
use crate::model::parts_list::PartsList;
use crate::model::tables::{Label, Table, Tables};
use crate::model::{ProjectPage, SchematicDocument, SchematicItem};
use crate::project::parts::{self, Row};
use crate::text::i18n::AppLanguage;

/// Colunas em que se pode dividir à mão.
pub const MAX_COLUMNS: i32 = 4;
const START_HEIGHT: f32 = 2.4;
/// Espaço entre as colunas da tabela.
const GAP: i32 = 3;
/// Da borda da folha à tabela.
const MARGIN: i32 = 12;

/// As peças que a tabela mostra (`subvariant`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    /// A lista de peças inteira, com as linhas escritas à mão.
    Project,
    /// Os aparelhos da folha onde está a tabela.
    Sheet,
}

impl Scope {
    pub const ALL: [Scope; 2] = [Scope::Project, Scope::Sheet];

    pub fn of(item: &SchematicItem) -> Self {
        match item.subvariant {
            1 => Self::Sheet,
            _ => Self::Project,
        }
    }

    pub fn set(self, item: &mut SchematicItem) {
        item.subvariant = i32::from(self == Self::Sheet);
    }

    /// Nome por traduzir.
    pub fn label(self) -> &'static str {
        match self {
            Self::Project => "Projeto inteiro",
            Self::Sheet => "Só esta folha",
        }
    }

    fn title(self) -> &'static str {
        match self {
            Self::Project => "Lista de peças",
            Self::Sheet => "Lista de peças desta folha",
        }
    }
}

/// Uma linha por aparelho; sem isto, os iguais juntam-se com a quantidade.
const EACH: &str = "linhas";
const ORDER: &str = "ordem";

pub fn one_per_device(item: &SchematicItem) -> bool {
    item.params.contains_key(EACH)
}

pub fn set_one_per_device(item: &mut SchematicItem, each: bool) {
    match each {
        true => item.params.insert(EACH.into(), "aparelho".into()),
        false => item.params.remove(EACH),
    };
}

/// A ordem das linhas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Order {
    Tag,
    Description,
    /// Da maior para a menor.
    Quantity,
}

impl Order {
    pub const ALL: [Order; 3] = [Order::Tag, Order::Description, Order::Quantity];

    pub fn of(item: &SchematicItem) -> Self {
        match item.params.get(ORDER).map(String::as_str) {
            Some("descricao") => Self::Description,
            Some("quantidade") => Self::Quantity,
            _ => Self::Tag,
        }
    }

    pub fn set(self, item: &mut SchematicItem) {
        let written = match self {
            Self::Tag => {
                item.params.remove(ORDER);
                return;
            }
            Self::Description => "descricao",
            Self::Quantity => "quantidade",
        };
        item.params.insert(ORDER.into(), written.into());
    }

    /// Nome por traduzir.
    pub fn label(self) -> &'static str {
        match self {
            Self::Tag => "Por TAG",
            Self::Description => "Por descrição",
            Self::Quantity => "Por quantidade",
        }
    }

    /// As linhas chegam por TAG, e assim ficam as que empatam.
    fn sort(self, rows: &mut [&Row]) {
        match self {
            Self::Tag => {}
            Self::Description => rows.sort_by(|a, b| {
                let [a, b] = [a, b].map(|r| r.description.to_lowercase());
                natural_cmp(&a, &b)
            }),
            Self::Quantity => rows.sort_by_key(|r| std::cmp::Reverse(r.quantity)),
        }
    }
}

/// Uma tabela nova, com o canto em `at`.
pub fn new_item(id: i32, at: (i32, i32)) -> SchematicItem {
    let mut item =
        SchematicItem::new_graphic(id, crate::model::TABELA_DE_PECAS, at.0, at.1, at.0, at.1);
    item.set_text_world_height(START_HEIGHT);
    item
}

/// Colunas escolhidas à mão; 0 é o que couber na folha.
pub fn columns(item: &SchematicItem) -> i32 {
    item.extra_int2.clamp(0, MAX_COLUMNS)
}

/// Refaz as tabelas e os cabos de todas as folhas e o tamanho das tabelas. Diz se algum mudou.
pub fn refresh(lang: AppLanguage, pages: &mut [ProjectPage], list: &PartsList) -> bool {
    let has_table = |p: &ProjectPage| p.doc.items.iter().any(SchematicItem::is_parts_table);
    // Por juntar e já juntas: cada tabela escolhe.
    let mut whole: [Option<Vec<Row>>; 2] = [None, None];
    let mut changed = false;
    let cables = crate::sheet::cable_drawing::drawings(lang, pages);
    for (index, mut tables) in cables.into_iter().enumerate() {
        if has_table(&pages[index]) {
            let mut here: [Option<Vec<Row>>; 2] = [None, None];
            for item in pages[index].doc.items.iter().filter(|i| i.is_parts_table()) {
                let each = one_per_device(item);
                let kept = usize::from(each);
                let rows = match Scope::of(item) {
                    Scope::Project => whole[kept]
                        .get_or_insert_with(|| parts::project_rows_in(lang, pages, list, each)),
                    Scope::Sheet => here[kept].get_or_insert_with(|| {
                        parts::sheet_rows_in(lang, pages, list, index, each)
                    }),
                };
                tables.insert(item.id, draw(lang, item, rows, room(&pages[index].doc)));
            }
        }
        let doc = &mut pages[index].doc;
        if *doc.tables.0 == tables {
            continue;
        }
        for item in doc.items.iter_mut().filter(|i| i.is_parts_table()) {
            if let Some(table) = tables.get(&item.id) {
                item.x2 = item.x1 + table.width;
                item.y2 = item.y1 + table.height;
            }
        }
        doc.tables = Tables(Arc::new(tables));
        changed = true;
    }
    changed
}

/// Até onde uma tabela pode ir, para a direita e para baixo, sem tapar o carimbo.
pub(crate) fn limits(doc: &SchematicDocument) -> (i32, i32) {
    let (w, h) = crate::model::page::sheet_dimensions_cad(doc);
    // O carimbo assenta na moldura, a 6 unidades da borda.
    let below = match crate::sheet::title_block::height(doc).ceil() as i32 {
        0 => MARGIN,
        block => 6 + block + GAP,
    };
    (w as i32 - MARGIN, h as i32 - below)
}

/// Largura e altura que uma tabela pode ocupar na folha.
fn room(doc: &SchematicDocument) -> (i32, i32) {
    let (right, bottom) = limits(doc);
    (right - MARGIN, bottom - MARGIN)
}

/// Põe uma tabela na folha `page` com o centro perto de `center`, sem sair da folha se couber.
/// Devolve o número dela.
pub fn place(
    lang: AppLanguage,
    pages: &mut [ProjectPage],
    list: &PartsList,
    page: usize,
    center: (f32, f32),
) -> i32 {
    let id = pages[page].doc.next_id();
    pages[page].doc.items.push(new_item(id, (0, 0)));
    refresh(lang, pages, list);
    let doc = &mut pages[page].doc;
    let (right, bottom) = limits(doc);
    let Some(item) = doc.items.iter_mut().find(|i| i.id == id) else {
        return id;
    };
    let corner = |center: f32, size: i32, limit: i32| {
        let last = (limit - size).max(MARGIN);
        let free = (center - size as f32 / 2.0).round() as i32;
        // Para baixo na grelha, para não passar do limite.
        free.clamp(MARGIN, last) / 3 * 3
    };
    let (dx, dy) = (
        corner(center.0, item.x2, right),
        corner(center.1, item.y2, bottom),
    );
    (item.x1, item.y1) = (dx, dy);
    (item.x2, item.y2) = (item.x2 + dx, item.y2 + dy);
    id
}

struct Column {
    title: String,
    cells: Vec<String>,
    /// Largura máxima do texto, em alturas de letra.
    most: f32,
    right: bool,
}

/// Uma linha já partida: as linhas de texto de cada célula e a altura.
struct Line {
    cells: Vec<Vec<String>>,
    height: i32,
}

/// Com as colunas automáticas, uma lista comprida alarga os textos até caber na folha: partem-se
/// em menos linhas. Se não couber de maneira nenhuma, fica com as larguras do costume.
fn draw(lang: AppLanguage, item: &SchematicItem, rows: &[Row], room: (i32, i32)) -> Table {
    let table = draw_with(lang, item, rows, room.1, 1.0);
    let fits = |t: &Table| t.width <= room.0 && t.height <= room.1;
    if columns(item) != 0 || fits(&table) {
        return table;
    }
    let wider = [1.2, 1.4, 1.7, 2.0].into_iter();
    let mut wider = wider.map(|k| draw_with(lang, item, rows, room.1, k));
    wider.find(fits).unwrap_or(table)
}

/// `widen` multiplica a largura máxima dos textos.
fn draw_with(
    lang: AppLanguage,
    item: &SchematicItem,
    rows: &[Row],
    room: i32,
    widen: f32,
) -> Table {
    let size = item.text_world_height();
    let side = size * 0.45;
    let step = size * 1.32;
    let height = |lines: usize| (lines as f32 * step + size * 0.6).ceil() as i32;
    // As maiúsculas (0,73 da altura da letra) ficam a meio de uma linha simples; a linha de
    // base está a 0,78 do cimo.
    let top = (height(1) as f32 + size * 0.73) / 2.0 - size * 0.78;

    let mut rows: Vec<&Row> = rows.iter().filter(|r| !r.data.excluded).collect();
    Order::of(item).sort(&mut rows);
    let counts = !one_per_device(item) || rows.iter().any(|r| r.quantity != 1);
    let column = |title: &str, most: f32, cell: fn(&Row) -> String| Column {
        title: title.to_string(),
        cells: rows.iter().map(|r| cell(r)).collect(),
        most,
        right: false,
    };
    let mut columns = vec![
        column("TAG", 18.0, Row::tags_label),
        column(lang.tr("Descrição"), 24.0, |r| r.description.clone()),
        column(lang.tr("Qtd."), 8.0, |r| r.quantity.to_string()),
        column(lang.tr("Modelo"), 14.0, |r| r.data.model.trim().to_string()),
        column(lang.tr("Marca"), 12.0, |r| r.data.brand.trim().to_string()),
    ];
    columns[2].right = true;
    // O modelo e a marca só aparecem quando alguma peça os tem, e a quantidade quando conta.
    let mut index = 0;
    columns.retain(|c| {
        index += 1;
        index <= 2 || (index == 3 && counts) || index > 3 && c.cells.iter().any(|t| !t.is_empty())
    });

    let widths: Vec<i32> = (columns.iter())
        .map(|c| {
            let texts = c.cells.iter().chain([&c.title]);
            let widest = texts.map(|t| rough_width(t, size)).fold(0.0, f32::max);
            (widest.min(c.most * widen * size) + 2.0 * side).ceil() as i32
        })
        .collect();
    let width: i32 = widths.iter().sum();
    let lines: Vec<Line> = (0..rows.len())
        .map(|r| {
            let cells: Vec<Vec<String>> = (columns.iter().zip(&widths))
                .map(|(c, w)| wrap(&c.cells[r], *w as f32 - 2.0 * side, size))
                .collect();
            let most = cells.iter().map(Vec::len).max().unwrap_or(1);
            Line {
                height: height(most),
                cells,
            }
        })
        .collect();

    let title_size = size * 1.25;
    let title_height = (title_size * 1.32 + size * 0.6).ceil() as i32;
    let head = height(1);
    let heights: Vec<i32> = lines.iter().map(|l| l.height).collect();
    let blocks = split(
        &heights,
        self::columns(item),
        (room - title_height - head).max(head),
    );

    let mut table = Table::default();
    table.labels.push(Label {
        text: lang.tr(Scope::of(item).title()).to_string(),
        x: 0.0,
        y: size * 0.3,
        size: title_size,
        right: false,
    });
    let mut x0 = 0;
    for block in blocks {
        let mut edges = vec![x0];
        edges.extend(widths.iter().scan(x0, |x, w| {
            *x += w;
            Some(*x)
        }));
        let x1 = x0 + width;
        let mut write = |column: usize, line: usize, y: i32, text: &str| {
            let right = columns[column].right;
            if !text.is_empty() {
                table.labels.push(Label {
                    text: text.to_string(),
                    x: match right {
                        true => edges[column + 1] as f32 - side,
                        false => edges[column] as f32 + side,
                    },
                    y: y as f32 + top + line as f32 * step,
                    size,
                    right,
                });
            }
        };
        let mut y = title_height;
        for (c, column) in columns.iter().enumerate() {
            write(c, 0, y, &column.title);
        }
        table.heads.push([x0, y, x1, y + head]);
        y += head;
        let mut inner = vec![y];
        if rows.is_empty() {
            write(1, 0, y, lang.tr("Sem peças"));
            y += head;
        }
        for line in &lines[block] {
            for (c, cell) in line.cells.iter().enumerate() {
                for (n, text) in cell.iter().enumerate() {
                    write(c, n, y, text);
                }
            }
            y += line.height;
            inner.push(y);
        }
        inner.pop_if(|last| *last == y);
        let rule = |r: [i32; 4], strong: bool| (r, strong);
        for (k, at) in inner.into_iter().enumerate() {
            table.rules.push(rule([x0, at, x1, at], k == 0));
        }
        for at in &edges[1..edges.len() - 1] {
            table.rules.push(rule([*at, title_height, *at, y], false));
        }
        for side in [
            [x0, title_height, x1, title_height],
            [x0, y, x1, y],
            [x0, title_height, x0, y],
            [x1, title_height, x1, y],
        ] {
            table.rules.push(rule(side, true));
        }
        table.width = table.width.max(x1);
        table.height = table.height.max(y);
        x0 = x1 + GAP;
    }
    let title = rough_width(&table.labels[0].text, title_size).ceil() as i32;
    table.width = table.width.max(title);
    table
}

/// Reparte as linhas por `wanted` colunas de altura parecida; com 0, pelas que forem precisas
/// para nenhuma passar de `room`.
fn split(heights: &[i32], wanted: i32, room: i32) -> Vec<std::ops::Range<usize>> {
    let fill = |limit: i32| {
        let mut blocks = Vec::new();
        let (mut start, mut used) = (0, 0);
        for (i, h) in heights.iter().enumerate() {
            if used + h > limit && i > start {
                blocks.push(start..i);
                (start, used) = (i, 0);
            }
            used += h;
        }
        blocks.push(start..heights.len());
        blocks
    };
    let wanted = match wanted {
        0 => fill(room).len(),
        n => n as usize,
    };
    let total: i32 = heights.iter().sum();
    let mut limit = total / wanted as i32;
    loop {
        let blocks = fill(limit);
        if blocks.len() <= wanted {
            return blocks;
        }
        limit += 1;
    }
}

/// Os elementos da folha com cada tabela e cada cabo trocados pelas linhas e textos que os
/// desenham, para os formatos que não os conhecem; `None` se não há nenhum.
pub fn flattened(doc: &SchematicDocument) -> Option<Vec<SchematicItem>> {
    if !doc.items.iter().any(SchematicItem::is_computed) {
        return None;
    }
    let mut id = doc.next_id();
    let mut next = || {
        id += 1;
        id - 1
    };
    let mut out = Vec::with_capacity(doc.items.len());
    for item in &doc.items {
        if !item.is_computed() {
            out.push(item.clone());
            continue;
        }
        let Some(table) = doc.tables.get(item.id) else {
            continue;
        };
        for ([x0, y0, x1, y1], _) in &table.rules {
            let (x, y) = (item.x1, item.y1);
            out.push(SchematicItem::new_graphic(
                next(),
                1,
                x + x0,
                y + y0,
                x + x1,
                y + y1,
            ));
        }
        for label in &table.labels {
            let x = item.x1 + label.left().round() as i32;
            let y = item.y1 + label.y.round() as i32;
            let mut text = SchematicItem::new_graphic(next(), 8, x, y, x, y);
            // O asterisco separa os campos no `.cad`.
            text.trailing_str = label.text.replace('*', "×");
            text.set_text_world_height(label.size);
            text.sync_text_bounds();
            out.push(text);
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests;
