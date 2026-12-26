//! Interface do RustSimu. Cada janela tem o seu idioma. Os códigos e nomes
//! internos de símbolos, as TAGs e os textos do utilizador não são traduzidos.

mod catalog;
mod components;

use std::{collections::HashMap, fmt, sync::LazyLock};

use serde::{Deserialize, Serialize};

/// RE: DAT_00bd9580 (`0=ES`, `1=EN`, `2=IT`, `3=FR`, `4=PT`)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum AppLanguage {
    #[serde(rename = "es-419", alias = "Es")]
    Es = 0,
    #[serde(rename = "en-US", alias = "En")]
    En = 1,
    #[default]
    #[serde(rename = "pt-BR", alias = "Pt")]
    Pt = 4,
    #[serde(rename = "pt-PT")]
    PtPt,
}

impl AppLanguage {
    /// Idiomas disponíveis nos dois seletores da interface.
    pub const ALL: [Self; 4] = [Self::Pt, Self::PtPt, Self::Es, Self::En];

    /// A língua do sistema, ou inglês se não a temos. Sem saber qual é, fica a inicial.
    pub fn from_system() -> Self {
        sys_locale::get_locale().map_or(Self::default(), |tag| Self::from_locale(&tag))
    }

    /// Língua para um código como `pt-PT`, `es_AR.UTF-8` ou `en`.
    pub fn from_locale(tag: &str) -> Self {
        let tag = tag.to_ascii_lowercase();
        let mut parts = tag.split(['-', '_', '.', '@']);
        match (parts.next().unwrap_or(""), parts.next()) {
            ("pt", None | Some("br")) => Self::Pt,
            ("pt", _) => Self::PtPt,
            ("es", _) => Self::Es,
            ("" | "c" | "posix", _) => Self::default(),
            _ => Self::En,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::Pt => "pt-BR",
            Self::PtPt => "pt-PT",
            Self::Es => "es-419",
            Self::En => "en-US",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Pt => "Português (Brasil)",
            Self::PtPt => "Português (Portugal)",
            Self::Es => "Español (Latinoamérica)",
            Self::En => "English (United States)",
        }
    }

    /// O texto desta chave, se o catálogo a tem.
    pub(crate) fn find(self, key: &str) -> Option<&'static str> {
        MESSAGES.get(key).map(|row| row[self.column()])
    }

    fn column(self) -> usize {
        match self {
            Self::PtPt => 1,
            Self::Es => 2,
            Self::En => 3,
            _ => 0,
        }
    }

    /// Texto de interface em pt-BR ou nome original de catálogo. As entradas
    /// externas sem tradução conservam o nome fornecido pela biblioteca.
    pub fn tr(self, key: &str) -> &str {
        MESSAGES.get(key).map_or(key, |row| row[self.column()])
    }

    /// O catálogo tem este texto?
    pub fn has_text(key: &str) -> bool {
        MESSAGES.contains_key(key)
    }

    /// Substitui cada {} uma vez, pela ordem dos argumentos. Um nome de ficheiro
    /// ou uma TAG que contenha chaves nunca é interpretado como parte do formato.
    pub fn format(self, key: &str, values: &[&dyn fmt::Display]) -> String {
        use fmt::Write;
        let mut parts = self.tr(key).split("{}");
        let mut output = parts.next().unwrap_or_default().to_owned();
        debug_assert_eq!(parts.clone().count(), values.len(), "argumentos para {key}");
        for (suffix, value) in parts.zip(values) {
            write!(output, "{value}{suffix}").unwrap();
        }
        output
    }
}

type Row = [&'static str; 4];

static MESSAGES: LazyLock<HashMap<&str, &Row>> = LazyLock::new(|| {
    catalog::MESSAGES
        .iter()
        .map(|row| (row[0], row))
        .chain(components::NAMES.iter().map(|(key, row)| (*key, row)))
        .collect()
});

#[cfg(test)]
mod tests;
