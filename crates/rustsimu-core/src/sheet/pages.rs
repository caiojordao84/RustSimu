//! Folhas de um projeto: inserir, apagar, mover, numerar, as propriedades de cada uma
//! (formato, carimbo) e as linhas e colunas da grelha.

use std::sync::Arc;

use crate::model::title_block::Template;
use crate::model::{CajetinStyle, DocumentSettings, PageFormat, ProjectPage};
use crate::sheet::title_block;

/// Folhas numeradas pela ordem: 1, 2, 3…
pub fn renumber(pages: &mut [ProjectPage]) {
    for (i, page) in pages.iter_mut().enumerate() {
        page.id = i + 1;
    }
}

/// Põe `page` na posição `at` (no fim, se passar) e devolve onde ficou.
pub fn insert(pages: &mut Vec<ProjectPage>, at: usize, page: ProjectPage) -> usize {
    let at = at.min(pages.len());
    pages.insert(at, page);
    renumber(pages);
    at
}

/// Apaga a folha `index` e devolve a que fica à vista. A última folha não se apaga:
/// apagá-la é fechar o projeto, e isso decide-o a interface.
pub fn remove(pages: &mut Vec<ProjectPage>, active: usize, index: usize) -> Option<usize> {
    if pages.len() <= 1 || index >= pages.len() {
        return None;
    }
    pages.remove(index);
    renumber(pages);
    Some(if active > index || active >= pages.len() {
        active.saturating_sub(1).min(pages.len() - 1)
    } else {
        active
    })
}

/// Leva a folha `from` para a posição `to` e devolve onde fica a folha que estava à vista.
pub fn move_to(
    pages: &mut Vec<ProjectPage>,
    active: usize,
    from: usize,
    to: usize,
) -> Option<usize> {
    if from >= pages.len() || to >= pages.len() || from == to {
        return None;
    }
    let page = pages.remove(from);
    pages.insert(to, page);
    renumber(pages);
    Some(moved_index(active, from, to))
}

/// Onde fica a folha que estava em `index` depois de mover `from` para `to`.
pub fn moved_index(index: usize, from: usize, to: usize) -> usize {
    if index == from {
        to
    } else if from < index && to >= index {
        index - 1
    } else if from > index && to <= index {
        index + 1
    } else {
        index
    }
}

/// O número pedido para uma folha, entre 1 e o total; `None` se não é um número.
pub fn parse_number(text: &str, count: usize) -> Option<usize> {
    let n: usize = text.trim().parse().ok()?;
    Some(n.clamp(1, count.max(1)))
}

/// O que a janela "Propriedades da folha" mostra e altera.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PageProperties {
    pub name: String,
    pub title: String,
    pub subtitle: String,
    pub entity: String,
    pub drawn_by: String,
    pub drawn_date: String,
    pub checked_by: String,
    pub checked_date: String,
    pub sheet: String,
    pub file_ref: String,
    pub signature: String,
    pub format: PageFormat,
    /// Largura e altura em mm, como texto: só contam no formato personalizado.
    pub width_mm: String,
    pub height_mm: String,
    /// Linhas e colunas da régua da folha.
    pub rows: String,
    pub columns: String,
    pub cajetin: CajetinStyle,
    /// O modelo do utilizador com que a legenda se desenha; sem ele, o do estilo.
    pub design: Option<Arc<Template>>,
    /// Os campos que o modelo tem além dos nossos, e os que a folha já tem preenchidos.
    pub extra: Vec<(String, String)>,
}

fn same(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

impl PageProperties {
    pub fn of(page: &ProjectPage) -> Self {
        let tb = &page.doc.title_block;
        let settings = &page.doc.settings;
        let mut all = Self {
            name: page.name.clone(),
            title: tb.title.clone(),
            subtitle: tb.subtitle.clone(),
            entity: tb.entity.clone(),
            drawn_by: tb.drawn_by.clone(),
            drawn_date: tb.drawn_date.clone(),
            checked_by: tb.checked_by.clone(),
            checked_date: tb.checked_date.clone(),
            sheet: title_block::own_number(&page.doc).unwrap_or("").to_string(),
            file_ref: tb.file_ref.clone(),
            signature: tb.signature.clone(),
            format: settings.page_format(),
            width_mm: settings.custom_width_mm.to_string(),
            height_mm: settings.custom_height_mm.to_string(),
            rows: settings.effective_grid_rows().to_string(),
            columns: settings.effective_grid_cols().to_string(),
            cajetin: settings.cajetin_style(),
            design: tb.design.as_ref().and_then(|d| d.template()).cloned(),
            extra: Vec::new(),
        };
        all.add_fields();
        for (name, value) in &tb.extra {
            match all.extra.iter_mut().find(|(n, _)| same(n, name)) {
                Some((_, v)) => v.clone_from(value),
                None => all.extra.push((name.clone(), value.clone())),
            }
        }
        all
    }

    /// Muda o modelo da legenda: os campos dele que ainda faltam ficam por preencher, e os que
    /// ele não tem só ficam se tiverem alguma coisa escrita.
    pub fn pick_design(&mut self, style: CajetinStyle, design: Option<Arc<Template>>) {
        (self.cajetin, self.design) = (style, design);
        self.extra.retain(|(_, value)| !value.trim().is_empty());
        self.add_fields();
    }

    fn add_fields(&mut self) {
        let Some(template) = (self.design.as_ref()).or(title_block::builtin(self.cajetin)) else {
            return;
        };
        for name in title_block::own_fields(template) {
            if !self.extra.iter().any(|(n, _)| same(n, &name)) {
                self.extra.push((name, String::new()));
            }
        }
    }

    /// Muda o formato; um formato fixo escreve as suas medidas nos campos.
    pub fn pick_format(&mut self, format: PageFormat) {
        self.format = format;
        if format != PageFormat::Custom {
            let (w, h) = format.dimensions_mm(0, 0);
            self.width_mm = (w.round() as i32).to_string();
            self.height_mm = (h.round() as i32).to_string();
        }
    }

    /// Escreve as propriedades na folha. Um nome vazio fica o anterior; sem número escrito à
    /// mão, o carimbo conta as folhas.
    pub fn apply(&self, page: &mut ProjectPage) {
        let name = self.name.trim();
        if !name.is_empty() {
            page.name = name.to_string();
        }
        let sheet = self.sheet.trim();
        if sheet != title_block::own_number(&page.doc).unwrap_or("") {
            page.doc.title_block.sheet = sheet.to_string();
        }
        let tb = &mut page.doc.title_block;
        tb.title.clone_from(&self.title);
        tb.subtitle.clone_from(&self.subtitle);
        tb.entity.clone_from(&self.entity);
        tb.drawn_by.clone_from(&self.drawn_by);
        tb.checked_by.clone_from(&self.checked_by);
        tb.checked_date.clone_from(&self.checked_date);
        tb.drawn_date.clone_from(&self.drawn_date);
        tb.file_ref.clone_from(&self.file_ref);
        tb.signature.clone_from(&self.signature);
        for (name, value) in &self.extra {
            tb.extra.retain(|n, _| !same(n, name));
            if !value.trim().is_empty() {
                tb.extra.insert(name.clone(), value.trim().to_string());
            }
        }
        let now = tb.design.as_ref().and_then(|d| d.template());
        if self.design.as_ref() != now || self.cajetin != page.doc.settings.cajetin_style() {
            title_block::set(&mut page.doc, self.cajetin, self.design.clone());
        }
        let settings = &mut page.doc.settings;
        settings.set_page_format(self.format);
        let number = |text: &str, range: std::ops::RangeInclusive<i32>| {
            let n = text.trim().parse::<i32>().ok()?;
            Some(n.clamp(*range.start(), *range.end()))
        };
        if let Some(rows) = number(&self.rows, ROWS) {
            if rows != settings.effective_grid_rows() {
                settings.grid_rows = rows;
            }
        }
        if let Some(columns) = number(&self.columns, COLUMNS) {
            if columns != settings.effective_grid_cols() {
                settings.grid_cols = columns;
            }
        }
        if let Ok(w) = self.width_mm.trim().parse::<i32>() {
            settings.custom_width_mm = w.clamp(100, 2000);
        }
        if let Ok(h) = self.height_mm.trim().parse::<i32>() {
            settings.custom_height_mm = h.clamp(100, 2000);
        }
    }
}

/// Linhas (A, B, C…) e colunas (1, 2, 3…) da grelha de referências da folha.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Grid {
    AddRow,
    RemoveRow,
    AddColumn,
    RemoveColumn,
}

/// O que mudar a grelha deu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GridChange {
    /// Ficou com este número de linhas ou de colunas.
    Now(i32),
    /// Já está no limite: 4 a 16 linhas, 4 a 24 colunas.
    Limit,
}

pub const ROWS: std::ops::RangeInclusive<i32> = 4..=16;
pub const COLUMNS: std::ops::RangeInclusive<i32> = 4..=24;

pub fn change_grid(settings: &mut DocumentSettings, change: Grid) -> GridChange {
    let (now, range, step) = match change {
        Grid::AddRow => (settings.effective_grid_rows(), ROWS, 1),
        Grid::RemoveRow => (settings.effective_grid_rows(), ROWS, -1),
        Grid::AddColumn => (settings.effective_grid_cols(), COLUMNS, 1),
        Grid::RemoveColumn => (settings.effective_grid_cols(), COLUMNS, -1),
    };
    let next = now + step;
    if !range.contains(&next) {
        return GridChange::Limit;
    }
    match change {
        Grid::AddRow | Grid::RemoveRow => settings.grid_rows = next,
        Grid::AddColumn | Grid::RemoveColumn => settings.grid_cols = next,
    }
    GridChange::Now(next)
}

/// Frase da barra de estado depois de mudar a grelha.
pub fn grid_text(change: Grid, result: GridChange, lang: crate::text::i18n::AppLanguage) -> String {
    match (change, result) {
        (Grid::AddRow, GridChange::Now(n)) => {
            lang.format("Linha adicionada à grade: {} linhas.", &[&n])
        }
        (Grid::RemoveRow, GridChange::Now(n)) => {
            lang.format("Linha removida da grade: {} linhas.", &[&n])
        }
        (Grid::AddColumn, GridChange::Now(n)) => {
            lang.format("Coluna adicionada à grade: {} colunas.", &[&n])
        }
        (Grid::RemoveColumn, GridChange::Now(n)) => {
            lang.format("Coluna removida da grade: {} colunas.", &[&n])
        }
        (Grid::AddRow, GridChange::Limit) => lang
            .tr("Limite máximo de 16 linhas (A-P) atingido.")
            .to_string(),
        (Grid::RemoveRow, GridChange::Limit) => lang
            .tr("Limite mínimo de 4 linhas na folha atingido.")
            .to_string(),
        (Grid::AddColumn, GridChange::Limit) => {
            lang.tr("Limite máximo de 24 colunas atingido.").to_string()
        }
        (Grid::RemoveColumn, GridChange::Limit) => lang
            .tr("Limite mínimo de 4 colunas na folha atingido.")
            .to_string(),
    }
}

/// Fundos da folha, como no menu Exibir: `None` segue o tema.
pub const SHEET_BACKGROUNDS: [(Option<i32>, &str); 4] = [
    (None, "Do tema"),
    (Some(0xFF_FFFF), "Branco"),
    (Some(0xFA_F5E4), "Creme"),
    (Some(0xEA_F2FA), "Azul claro"),
];

/// O que a janela "Propriedades do projeto" muda: os campos do carimbo que valem para
/// todas as folhas.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProjectInfo {
    pub title: String,
    pub entity: String,
    pub author: String,
    /// Revisão ou assinatura técnica (`signature` do carimbo).
    pub revision: String,
}

impl ProjectInfo {
    /// Os valores da folha `active`; sem revisão, sugere "Rev 1.0".
    pub fn of(pages: &[ProjectPage], active: usize) -> Self {
        let Some(page) = pages.get(active).or(pages.first()) else {
            return Self::default();
        };
        let block = &page.doc.title_block;
        let revision = match block.signature.trim() {
            "" => "Rev 1.0".to_string(),
            _ => block.signature.clone(),
        };
        Self {
            title: block.title.clone(),
            entity: block.entity.clone(),
            author: block.drawn_by.clone(),
            revision,
        }
    }

    /// Escreve os campos em todas as folhas; diz se alguma mudou.
    pub fn apply(&self, pages: &mut [ProjectPage]) -> bool {
        let mut changed = false;
        for page in pages {
            let block = &mut page.doc.title_block;
            for (field, value) in [
                (&mut block.title, &self.title),
                (&mut block.entity, &self.entity),
                (&mut block.drawn_by, &self.author),
                (&mut block.signature, &self.revision),
            ] {
                if field != value {
                    field.clone_from(value);
                    changed = true;
                }
            }
        }
        changed
    }
}

#[cfg(test)]
mod tests;
