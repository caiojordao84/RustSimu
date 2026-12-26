//! As linhas da biblioteca de peças: grupos que se abrem, ou o resultado da procura.

use std::collections::HashMap;

use slint::Image;

use crate::windows::circuits::Entry;
use rustsimu_core::library::articles::{self, OnSheet};
use rustsimu_core::library::libraries::{Libraries, Library};
use rustsimu_core::library::{self, LibraryPart};
use rustsimu_core::model::symbol::{Symbol, SymbolCategory};
use rustsimu_core::symbols::symbol_catalog;
use rustsimu_core::text::i18n::AppLanguage;

/// Símbolos do QElectroTech mostrados de cada vez.
const MAX_QET: usize = 40;
/// Artigos do utilizador mostrados de cada vez.
const MAX_ARTICLES: usize = 100;
/// Símbolos das bibliotecas do utilizador mostrados numa procura.
const MAX_SYMBOLS: usize = 40;

#[derive(Debug, Clone, PartialEq)]
pub enum Row {
    /// Título de um grupo e quantas peças tem.
    Group {
        name: String,
        count: usize,
        open: bool,
    },
    /// Uma biblioteca de símbolos do utilizador, com o que a distingue das outras.
    Library {
        group: String,
        name: String,
        count: usize,
        open: bool,
    },
    Part {
        name: String,
        part: LibraryPart,
        /// Nota curta à direita: "elétrica" ou "desenho".
        note: String,
    },
    /// Um artigo do catálogo do utilizador, que se põe na folha já com os dados.
    Article {
        id: u32,
        name: String,
        note: String,
        on: OnSheet,
    },
    /// Um bloco pronto.
    Circuit {
        entry: Entry,
        note: String,
    },
    Note(String),
}

/// O que se vê na biblioteca: domínio, grupo aberto e texto procurado.
#[derive(Debug, Default)]
pub struct Catalog {
    pub domain: u8,
    pub open: Option<String>,
    pub query: String,
    icons: HashMap<(LibraryPart, bool), Image>,
}

impl Catalog {
    /// A procurar `query` no separador `domain`.
    pub fn searching(domain: u8, query: &str) -> Self {
        Self {
            domain,
            query: query.to_string(),
            ..Default::default()
        }
    }

    pub fn rows(&self, lang: AppLanguage) -> Vec<Row> {
        let query = self.query.trim().to_lowercase();
        if query.is_empty() {
            self.groups(lang)
        } else {
            self.found(lang, &query)
        }
    }

    /// As mesmas linhas, com os artigos e os símbolos do utilizador em primeiro lugar.
    pub fn rows_with(
        &self,
        lang: AppLanguage,
        articles: &articles::Catalog,
        libraries: &Libraries,
    ) -> Vec<Row> {
        let own: Vec<Row> = (articles.search(&self.query).into_iter())
            .filter(|a| !a.reference.trim().is_empty())
            .filter(|a| a.on_sheet().in_domain(self.domain))
            .map(|a| Row::Article {
                id: a.id,
                name: match a.description.trim() {
                    "" => a.name(),
                    description => format!("{}\n{description}", a.name()),
                },
                note: a.value.trim().to_string(),
                on: a.on_sheet(),
            })
            .collect();
        let mut rows = self.rows(lang);
        if self.domain == 0 {
            rows = self.with_libraries(rows, libraries);
        }
        if own.is_empty() {
            return rows;
        }
        let mut first = own;
        if self.query.trim().is_empty() {
            let name = lang.tr("Meus artigos").to_string();
            let open = self.open.as_deref() == Some(name.as_str());
            let group = Row::Group {
                name,
                count: first.len(),
                open,
            };
            first.truncate(if open { MAX_ARTICLES } else { 0 });
            first.insert(0, group);
        } else {
            first.truncate(MAX_ARTICLES);
            // "Nenhuma peça encontrada."
            if matches!(rows[..], [Row::Note(_)]) {
                rows.clear();
            }
        }
        first.append(&mut rows);
        first
    }

    /// Um grupo por biblioteca do utilizador antes dos outros ou, a procurar, o que há nelas.
    fn with_libraries(&self, mut rows: Vec<Row>, libraries: &Libraries) -> Vec<Row> {
        let row = |library: &Library, symbol: &Symbol, note: &str| Row::Part {
            name: symbol.title().to_string(),
            part: LibraryPart::User(library.id_of(symbol)),
            note: note.to_string(),
        };
        let query = self.query.trim().to_lowercase();
        let mut first = Vec::new();
        if query.is_empty() {
            for library in libraries.list.iter().filter(|l| !l.symbols.is_empty()) {
                // Duas bibliotecas podem ter o mesmo nome: a pasta não.
                let group = format!("{}/", library.key);
                let open = self.open.as_deref() == Some(group.as_str());
                first.push(Row::Library {
                    group,
                    name: library.title().to_string(),
                    count: library.symbols.len(),
                    open,
                });
                if open {
                    first.extend(library.symbols.iter().map(|s| row(library, s, "")));
                }
            }
        } else {
            let found = libraries.search(&query).take(MAX_SYMBOLS);
            first.extend(found.map(|(library, symbol)| row(library, symbol, library.title())));
            if !first.is_empty() && matches!(rows[..], [Row::Note(_)]) {
                rows.clear();
            }
        }
        first.append(&mut rows);
        first
    }

    /// Junta a `rows` os blocos prontos deste separador: um grupo no princípio ou, a procurar,
    /// os que se encontram, a seguir às peças.
    pub fn with_circuits(
        &self,
        mut rows: Vec<Row>,
        lang: AppLanguage,
        circuits: Vec<Entry>,
    ) -> Vec<Row> {
        let query = self.query.trim().to_lowercase();
        let mut own = circuits;
        own.retain(|e| e.ready.domain() == self.domain && (query.is_empty() || e.matches(&query)));
        if own.is_empty() {
            return rows;
        }
        let count = own.len();
        let row = |entry: Entry| Row::Circuit {
            note: match query.is_empty() {
                true => String::new(),
                false => lang.tr("bloco").to_string(),
            },
            entry,
        };
        let mut found: Vec<Row> = own.into_iter().map(row).collect();
        if !query.is_empty() {
            // "Nenhuma peça encontrada."
            if matches!(rows[..], [Row::Note(_)]) {
                rows.clear();
            }
            // Antes de "Mais símbolos".
            let at = rows.iter().position(|r| matches!(r, Row::Note(_)));
            let at = at.unwrap_or(rows.len());
            rows.splice(at..at, found);
            return rows;
        }
        let name = lang.tr("Blocos prontos").to_string();
        let open = self.open.as_deref() == Some(name.as_str());
        if !open {
            found.clear();
        }
        found.insert(0, Row::Group { name, count, open });
        found.append(&mut rows);
        found
    }

    /// Os símbolos do utilizador mudaram: voltam a desenhar-se.
    pub fn forget_user_icons(&mut self) {
        (self.icons).retain(|(part, _), _| !matches!(part, LibraryPart::User(_)));
    }

    /// Todos os grupos do domínio, com as peças do que está aberto.
    fn groups(&self, lang: AppLanguage) -> Vec<Row> {
        let mut groups: Vec<(String, Vec<Row>)> = Vec::new();
        let symbols = symbol_catalog();
        for category in SymbolCategory::ALL {
            if library::native_in_domain(category, self.domain) {
                let parts = symbols.iter().filter(|s| s.category == category);
                let rows = parts.map(|s| Row::Part {
                    name: lang.tr(s.name).to_string(),
                    part: LibraryPart::Native(s.tipo),
                    note: String::new(),
                });
                groups.push((lang.tr(category.title()).to_string(), rows.collect()));
            }
        }
        let fluids = library::fluid_entries(self.domain);
        for group in library::FLUID_GROUPS {
            let parts = fluids
                .iter()
                .filter(|e| library::fluid_group(e.classe) == *group);
            let rows = parts.map(|e| Row::Part {
                name: lang.tr(&e.name_pt).to_string(),
                part: LibraryPart::Fluid(e.classe.to_string()),
                note: library::fluid_note(lang, e).to_string(),
            });
            groups.push((lang.tr(group).to_string(), rows.collect()));
        }
        let mut rows = Vec::new();
        for (name, parts) in groups.into_iter().filter(|(_, p)| !p.is_empty()) {
            let open = self.open.as_deref() == Some(name.as_str());
            rows.push(Row::Group {
                name,
                count: parts.len(),
                open,
            });
            if open {
                rows.extend(parts);
            }
        }
        rows
    }

    fn found(&self, lang: AppLanguage, query: &str) -> Vec<Row> {
        let mut rows: Vec<Row> = symbol_catalog()
            .iter()
            .filter(|s| library::native_in_domain(s.category, self.domain))
            .filter(|s| library::matches_symbol(s, query))
            .map(|s| Row::Part {
                name: lang.tr(s.name).to_string(),
                part: LibraryPart::Native(s.tipo),
                note: String::new(),
            })
            .collect();
        rows.extend(
            library::fluid_entries(self.domain)
                .iter()
                .filter(|e| library::matches_fluid(e, lang, query))
                .map(|e| Row::Part {
                    name: lang.tr(&e.name_pt).to_string(),
                    part: LibraryPart::Fluid(e.classe.to_string()),
                    note: library::fluid_note(lang, e).to_string(),
                }),
        );
        if query.chars().count() >= 2 {
            let extra = library::search_qet(lang, query, self.domain);
            if !extra.is_empty() {
                rows.push(Row::Note(lang.tr("Mais símbolos").to_string()));
            }
            rows.extend(extra.iter().take(MAX_QET).map(|el| Row::Part {
                name: lang.qet_name(el).to_string(),
                part: LibraryPart::Qet(el.id.clone()),
                note: library::qet_note(lang, el).to_string(),
            }));
            if extra.len() > MAX_QET {
                let more = extra.len() - MAX_QET;
                rows.push(Row::Note(
                    lang.format("Mais {} · Digite mais para filtrar", &[&more]),
                ));
            }
        }
        if rows.is_empty() {
            rows.push(Row::Note(lang.tr("Nenhuma peça encontrada.").to_string()));
        }
        rows
    }

    /// Desenho da peça, guardado depois de feito.
    pub fn icon(&mut self, part: &LibraryPart, dark: bool) -> Image {
        self.icons
            .entry((part.clone(), dark))
            .or_insert_with(|| {
                library::part_svg(part, dark)
                    .and_then(|svg| Image::load_from_svg_data(svg.as_bytes()).ok())
                    .unwrap_or_default()
            })
            .clone()
    }
}

#[cfg(test)]
mod tests;
