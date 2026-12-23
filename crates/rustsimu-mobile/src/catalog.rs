//! As linhas da biblioteca de peças: grupos que se abrem, ou o resultado da procura.

use std::collections::HashMap;

use rustsimu_core::i18n::AppLanguage;
use rustsimu_core::library::{self, LibraryPart};
use rustsimu_core::symbols::{symbol_catalog, SymbolCategory};
use slint::Image;

/// Símbolos do QElectroTech mostrados de cada vez.
const MAX_QET: usize = 40;

#[derive(Debug, Clone, PartialEq)]
pub enum Row {
    /// Título de um grupo e quantas peças tem.
    Group {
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
    pub fn rows(&self, lang: AppLanguage) -> Vec<Row> {
        let query = self.query.trim().to_lowercase();
        if query.is_empty() {
            self.groups(lang)
        } else {
            self.found(lang, &query)
        }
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
        rows.push(Row::Note(library::more_in_qet(lang, self.domain)));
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
                rows.push(Row::Note("QElectroTech".into()));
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
mod tests {
    use super::*;

    #[test]
    fn so_o_grupo_aberto_mostra_as_pecas() {
        let lang = AppLanguage::default();
        for domain in 0..3 {
            let mut c = Catalog {
                domain,
                ..Default::default()
            };
            let closed = c.rows(lang);
            assert!(closed.len() > 2);
            let (groups, foot) = closed.split_at(closed.len() - 1);
            assert!(groups.iter().all(|r| matches!(r, Row::Group { .. })));
            // No fim, onde procurar mais.
            assert!(matches!(&foot[0], Row::Note(t) if t.contains("QElectroTech")));
            let Row::Group { name, count, .. } = closed[1].clone() else {
                unreachable!()
            };
            c.open = Some(name);
            assert_eq!(c.rows(lang).len(), closed.len() + count);
        }
    }

    #[test]
    fn procurar_encontra_pecas_e_diz_quando_nao_ha() {
        let lang = AppLanguage::default();
        let mut c = Catalog {
            query: "motor".into(),
            ..Default::default()
        };
        let rows = c.rows(lang);
        assert!(matches!(rows[0], Row::Part { .. }));
        c.query = "zzzzzz".into();
        assert!(matches!(c.rows(lang)[..], [Row::Note(_)]));
    }

    /// Como no computador: as peças do FluidSIM com comando elétrico têm uma nota à direita.
    #[test]
    fn nota_das_pecas_com_comando_eletrico() {
        let lang = AppLanguage::default();
        let notes = |c: &Catalog| -> Vec<String> {
            c.rows(lang)
                .into_iter()
                .filter_map(|r| match r {
                    Row::Part { note, .. } if !note.is_empty() => Some(note),
                    _ => None,
                })
                .collect()
        };
        let mut c = Catalog {
            domain: 1,
            ..Default::default()
        };
        let groups: Vec<String> = c
            .rows(lang)
            .into_iter()
            .filter_map(|r| match r {
                Row::Group { name, .. } => Some(name),
                _ => None,
            })
            .collect();
        let electric = groups.into_iter().any(|g| {
            c.open = Some(g);
            notes(&c).iter().any(|n| n == "elétrica")
        });
        assert!(electric);
    }

    #[test]
    fn as_pecas_tem_desenho() {
        let mut c = Catalog::default();
        for part in [LibraryPart::Native(9000), LibraryPart::Fluid("PAL2".into())] {
            for dark in [true, false] {
                assert!(c.icon(&part, dark).size().width > 0, "{part:?}");
            }
        }
    }
}
