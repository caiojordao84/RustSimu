//! O que o utilizador preencheu na lista de peças.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

pub const MOEDA_INICIAL: &str = "€";

fn moeda_inicial() -> String {
    MOEDA_INICIAL.to_string()
}

/// O que o utilizador preencheu na lista.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartsList {
    #[serde(default = "moeda_inicial")]
    pub currency: String,
    /// Dados de cada tipo de peça, pela chave de `project::parts::Row::key`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub entries: BTreeMap<String, PartData>,
    /// Linhas escritas à mão: cabo, calha, bornes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub manual: Vec<ManualLine>,
}

impl Default for PartsList {
    fn default() -> Self {
        Self {
            currency: moeda_inicial(),
            entries: BTreeMap::new(),
            manual: Vec::new(),
        }
    }
}

impl PartsList {
    /// Nada preenchido: não precisa de ser gravada.
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    /// Dados de uma linha, criados vazios se ainda não existirem.
    pub fn entry_mut(&mut self, key: &str) -> &mut PartData {
        let entry = self.entries.entry(key.to_string());
        entry.or_insert_with(|| unwritten(key))
    }

    /// Os dados da linha `key`, mesmo que ainda não se tenha escrito nada nela.
    pub fn data(&self, key: &str) -> PartData {
        let written = self.entries.get(key).cloned();
        written.unwrap_or_else(|| unwritten(key))
    }

    /// Retira os dados vazios, para o ficheiro não acumular chaves sem nada.
    pub fn prune(&mut self) {
        self.entries.retain(|_, d| !d.is_empty());
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartData {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub model: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub brand: String,
    /// Preço unitário tal como foi escrito; as contas fazem-se em cêntimos, ver `project::parts::parse_price`.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub price: String,
    /// Descrição do artigo, no lugar do nome da peça (as linhas à mão têm a sua).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub title: String,
    /// Unidade em que se compra: `m`, `par`; vazia se é à peça.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub unit: String,
    /// Endereço da ficha técnica.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub link: String,
    /// Fica fora da lista impressa e do total (peças que não se compram).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub excluded: bool,
}

impl PartData {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManualLine {
    #[serde(default)]
    pub description: String,
    /// Quantidade inteira, tal como foi escrita.
    #[serde(default)]
    pub quantity: String,
    #[serde(flatten)]
    pub data: PartData,
}

/// Os dados de uma linha em que nada se escreveu: vazios, ou a marca e a referência do artigo
/// (uma peça colada de outro projeto traz só isso).
fn unwritten(key: &str) -> PartData {
    let article = key.strip_prefix('a').filter(|_| is_article_key(key));
    let (brand, model) = article.and_then(|a| a.split_once('|')).unwrap_or_default();
    PartData {
        brand: brand.to_string(),
        model: model.to_string(),
        ..Default::default()
    }
}

/// A linha é de um artigo do catálogo, e não de um tipo de peça.
pub fn is_article_key(key: &str) -> bool {
    key.starts_with('a')
}
