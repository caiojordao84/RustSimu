//! Um símbolo e o de uma biblioteca do utilizador, com a ligação que uma peça da folha tem a ele.

use std::sync::Arc;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::model::ProjectPage;

/// Categorias da paleta de componentes do CADe_SIMU 4.0.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SymbolCategory {
    PowerSupply,
    Fuses,
    BreakersRelays,
    ContactorsSwitches,
    Motors,
    PowerElectronics,
    Semiconductors,
    Instruments,
    Controllers,
    ElectronicRelays,
    AuxiliaryContacts,
    PushbuttonsActuators,
    Detectors,
    CoilsTimersLamps,
    PneumaticActuators,
    WiresConnections,
    /// Peças retiradas do programa, só presentes em projetos antigos (fora da paleta).
    Retired,
}

/// Terminal de conexão elétrica de um símbolo, com coordenada local exata e coordenada do texto.
#[derive(Debug, Clone)]
pub struct SymbolPin {
    pub index: usize,
    pub default_label: &'static str,
    /// Coordenada local `(dx, dy)` de conexão do cabo (fórmula exata de `0x0084c0e9` em `CADe_SIMU.exe`).
    pub conn_pos: (i32, i32),
    /// Coordenada local `(lx, ly)` onde o número/nome do borne é desenhado (`NUME,+lx,+ly`).
    pub label_pos: (i32, i32),
}

/// Definição de um símbolo do catálogo CADe_SIMU.
#[derive(Debug, Clone)]
pub struct SymbolDef {
    pub tipo: i32,
    pub category: SymbolCategory,
    pub name: &'static str,
    pub short_label: &'static str,
    pub default_tag: &'static str,
    pub default_value: &'static str,
    pub pins: Vec<SymbolPin>,
    pub idle_cmds: &'static [&'static str],
    pub active_cmds: &'static [&'static str],
    /// Caixa delimitadora local `(min_x, min_y, max_x, max_y)` para seleção/clique.
    pub bounds: (i32, i32, i32, i32),
}

/// Um borne, nas medidas do desenho a partir da âncora da peça.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(default)]
pub struct Terminal {
    pub name: String,
    #[serde(deserialize_with = "whole")]
    pub x: i32,
    #[serde(deserialize_with = "whole")]
    pub y: i32,
}

/// `48` ou `48.0`: quem escreve o ficheiro à mão não tem de saber a diferença.
pub(crate) fn whole<'de, D: Deserializer<'de>>(d: D) -> Result<i32, D::Error> {
    f64::deserialize(d).map(|v| v.round() as i32)
}

/// Um símbolo de uma biblioteca. No ficheiro dela, `drawing` e `active` são nomes de `.svg`; em
/// memória e dentro de um projeto, são o próprio desenho.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(default)]
pub struct Symbol {
    pub id: String,
    pub name: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub group: String,
    /// A peça nossa que ele é ([`crate::library::LibraryPart::code`]); vazio: só o desenho.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub like: String,
    /// Início da etiqueta (`-K`); vazio: a da peça nossa.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub tag: String,
    pub drawing: String,
    /// Desenho da peça acionada; vazio: o mesmo, com outra cor.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub active: String,
    /// Pela ordem dos da peça nossa.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub terminals: Vec<Terminal>,
}

/// Um símbolo pronto a usar na folha. Vive até o programa fechar: as peças apontam para ele.
#[derive(Debug)]
pub struct Definition {
    /// `biblioteca/símbolo`.
    pub id: String,
    pub symbol: Symbol,
    pub(crate) def: SymbolDef,
}

impl Definition {
    /// A peça nossa que ele é.
    pub fn base(&self) -> Option<i32> {
        (self.def.tipo != DRAWING_ONLY).then_some(self.def.tipo)
    }

    pub fn def(&'static self) -> &'static SymbolDef {
        &self.def
    }

    /// A pasta da biblioteca de que é.
    pub fn library(&self) -> &str {
        self.id.split_once('/').map_or("", |(library, _)| library)
    }

    /// Uma ligação a ele, para pôr numa peça da folha.
    pub fn link(&'static self) -> LibraryLink {
        LibraryLink {
            key: self.id.as_str().into(),
            definition: Some(self),
        }
    }
}

/// O símbolo com que uma peça da folha se desenha. Num ficheiro é só a chave dele, que se resolve
/// com a tabela do projeto (`library::libraries::link`).
#[derive(Debug, Clone)]
pub struct LibraryLink {
    pub(crate) key: Arc<str>,
    pub(crate) definition: Option<&'static Definition>,
}

impl LibraryLink {
    /// A ligação lida de um ficheiro, ainda por resolver.
    pub fn unresolved(key: &str) -> Self {
        Self {
            key: key.into(),
            definition: None,
        }
    }

    pub fn key(&self) -> &str {
        &self.key
    }

    pub fn definition(&self) -> Option<&'static Definition> {
        self.definition
    }

    pub fn symbol(&self) -> Option<&'static SymbolDef> {
        self.definition.map(Definition::def)
    }

    fn address(&self) -> usize {
        self.definition
            .map_or(0, |d| std::ptr::from_ref(d) as usize)
    }
}

impl PartialEq for LibraryLink {
    fn eq(&self, other: &Self) -> bool {
        self.key == other.key && self.address() == other.address()
    }
}

impl Eq for LibraryLink {}

impl std::hash::Hash for LibraryLink {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.key.hash(state);
        self.address().hash(state);
    }
}

impl Serialize for LibraryLink {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.key)
    }
}

impl<'de> Deserialize<'de> for LibraryLink {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        String::deserialize(d).map(|key| Self::unresolved(&key))
    }
}

/// Separa a chave de uma segunda versão do mesmo símbolo no mesmo projeto.
pub(crate) const VERSION: char = '#';

/// Os símbolos que as folhas usam, para guardar com elas. Um símbolo que mudou na biblioteca entre
/// duas peças fica com as duas versões, e as peças da segunda passam a dizer qual é a sua.
pub fn gather(pages: &mut [ProjectPage]) -> Vec<Symbol> {
    let mut used: Vec<(String, &'static Definition)> = Vec::new();
    let items = pages.iter_mut().flat_map(|p| &mut p.doc.items);
    for link in items.filter_map(|i| i.library.as_mut()) {
        let Some(definition) = link.definition else {
            continue;
        };
        let known = (used.iter()).find(|(_, d)| std::ptr::eq(*d, definition));
        let key = match known {
            Some((key, _)) => key.clone(),
            None => {
                let versions = used.iter().filter(|(_, d)| d.id == definition.id).count();
                let key = match versions {
                    0 => definition.id.clone(),
                    n => format!("{}{VERSION}{}", definition.id, n + 1),
                };
                used.push((key.clone(), definition));
                key
            }
        };
        if *link.key != *key {
            link.key = key.as_str().into();
        }
    }
    let stored = |(id, definition): (String, &Definition)| Symbol {
        id,
        ..definition.symbol.clone()
    };
    used.into_iter().map(stored).collect()
}

/// Tipo de uma peça que é só desenho, como as que vêm de outros programas.
pub(crate) const DRAWING_ONLY: i32 = 20000;
