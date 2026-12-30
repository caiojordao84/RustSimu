//! Os símbolos com que o programa vem, em duas bibliotecas na pasta [`crate::base::paths::SYMBOLS`]:
//! [`IEC`], os nossos, e [`QET`], os da coleção do QElectroTech.
//!
//! Cada uma é uma pasta com um [`FILE`] e um `.svg` por desenho, no formato das bibliotecas do
//! utilizador ([`crate::library::libraries`]) e com mais alguns campos. O ficheiro diz que desenhos tem cada
//! peça nossa ([`drawings_of`]) e o que cada símbolo do QElectroTech é na simulação.

mod subdivisions;
#[cfg(test)]
mod tests;

use crate::base::disk::OnDisk as _;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, OnceLock};

use crate::base::paths::{IEC, LIBRARY_FILE as FILE};

/// A pasta dos símbolos do QElectroTech.
pub const QET: &str = "QET";
/// A família das nossas peças; as outras são o domínio delas (`electric`, `pneumatic`…).
const OURS: &str = "cade_native";

/// Um borne, nas medidas do desenho.
#[derive(Debug, Clone, serde::Deserialize)]
pub struct TerminalMetadata {
    pub name: String,
    pub x: f64,
    pub y: f64,
}

/// Tipo canônico do elemento na biblioteca padronizada (Decisões D2 e D3).
/// Tipado como enum com serde snake_case para verificação exaustiva no compilador.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CanonicalKind {
    Block,
    CircuitBreaker,
    Connector,
    ContactorContact,
    DirectionalValve,
    Disconnector,
    EmergencyStop,
    Fuse,
    Lamp,
    LatchingSwitch,
    LimitSwitch,
    Load,
    MomentaryButton,
    Motor,
    Passive,
    PneumaticCylinder,
    PneumaticExhaust,
    PneumaticSource,
    PressureLogicValve,
    PressureSwitch,
    RelayCoil,
    SelectorSwitch,
    Source,
    Terminal,
    ThermalContact,
}

impl CanonicalKind {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Block => "block",
            Self::CircuitBreaker => "circuit_breaker",
            Self::Connector => "connector",
            Self::ContactorContact => "contactor_contact",
            Self::DirectionalValve => "directional_valve",
            Self::Disconnector => "disconnector",
            Self::EmergencyStop => "emergency_stop",
            Self::Fuse => "fuse",
            Self::Lamp => "lamp",
            Self::LatchingSwitch => "latching_switch",
            Self::LimitSwitch => "limit_switch",
            Self::Load => "load",
            Self::MomentaryButton => "momentary_button",
            Self::Motor => "motor",
            Self::Passive => "passive",
            Self::PneumaticCylinder => "pneumatic_cylinder",
            Self::PneumaticExhaust => "pneumatic_exhaust",
            Self::PneumaticSource => "pneumatic_source",
            Self::PressureLogicValve => "pressure_logic_valve",
            Self::PressureSwitch => "pressure_switch",
            Self::RelayCoil => "relay_coil",
            Self::SelectorSwitch => "selector_switch",
            Self::Source => "source",
            Self::Terminal => "terminal",
            Self::ThermalContact => "thermal_contact",
        }
    }

    #[inline]
    pub const fn is_wireable(&self) -> bool {
        !matches!(self, Self::Block)
    }

    pub const fn default_tag_prefix(&self) -> &'static str {
        match self {
            Self::Block => "-BK",
            Self::CircuitBreaker => "-Q",
            Self::Fuse => "-F",
            Self::Disconnector => "-Q",
            Self::RelayCoil | Self::ContactorContact => "-KM",
            Self::ThermalContact => "-F",
            Self::MomentaryButton | Self::EmergencyStop => "-S",
            Self::LatchingSwitch | Self::SelectorSwitch => "-S",
            Self::LimitSwitch => "-SQ",
            Self::Motor => "-M",
            Self::Lamp => "-H",
            Self::Source => "-G",
            Self::Terminal | Self::Connector => "-X",
            Self::Load => "-R",
            Self::Passive => "-E",
            Self::DirectionalValve | Self::PressureLogicValve | Self::PneumaticExhaust => "-V",
            Self::PneumaticCylinder => "-A",
            Self::PneumaticSource => "-Z",
            Self::PressureSwitch => "-B",
        }
    }
}

impl std::fmt::Display for CanonicalKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// Um símbolo do programa.
#[derive(Debug, Clone)]
pub struct CanonicalElement {
    /// Cinco algarismos hexadecimais (`00020`). Os projetos guardam-no: não muda.
    pub id: String,
    /// O nome de origem (`ac_motor_3-phases`). Os projetos também o guardam.
    pub slug: String,
    /// `electric`, `pneumatic`, `hydraulic` ou, nas nossas peças, `cade_native`.
    pub family: String,
    /// A pasta em que estava na coleção de origem; nas nossas peças, nada.
    pub category: String,
    pub kind: CanonicalKind,
    pub name_pt: String,
    pub name_en: String,
    /// Os desenhos, a partir da raiz dos dados: em repouso, acionado e, nas seletoras, os das
    /// outras posições.
    pub files: Vec<String>,
    pub terminals: Vec<TerminalMetadata>,
    /// A peça nossa de que é o desenho.
    pub tipo: Option<i32>,
}

impl CanonicalElement {
    /// Indica se o elemento é cabável (pode ser conectado eletricamente/ligado por fios).
    /// Retorna `false` para blocos de montagem visual (painel, trilhos DIN, módulos CLP e acessórios de layout).
    #[inline]
    pub fn is_wireable(&self) -> bool {
        self.kind.is_wireable() && !self.terminals.is_empty()
    }

    /// O desenho no estado `state` (`'0'`: em repouso) ou, se não tem esse, o de repouso.
    pub fn file(&self, state: char) -> Option<&str> {
        let at = state.to_digit(10).unwrap_or(0) as usize;
        let file = self.files.get(at).or(self.files.first());
        file.map(String::as_str)
    }
}

/// Um símbolo tal como está no [`FILE`].
#[derive(serde::Deserialize)]
struct Entry {
    id: String,
    name: String,
    #[serde(default)]
    name_en: String,
    #[serde(default)]
    category: String,
    #[serde(default)]
    like: String,
    kind: CanonicalKind,
    slug: String,
    drawing: String,
    #[serde(default)]
    active: String,
    #[serde(default)]
    positions: Vec<String>,
    #[serde(default)]
    terminals: Vec<TerminalMetadata>,
}

/// Lê uma das bibliotecas do programa, na pasta `symbols`.
fn read(symbols: &Path, library: &str) -> Result<Vec<CanonicalElement>, String> {
    #[derive(serde::Deserialize)]
    struct Stored {
        symbols: Vec<Entry>,
    }
    let path = symbols.join(library).join(FILE);
    let failed = |e: &dyn std::fmt::Display| format!("{}: {e}", path.display());
    let text = crate::base::disk::read_to_string(&path).map_err(|e| failed(&e))?;
    let stored: Stored = toml::from_str(&text).map_err(|e| failed(&e))?;
    let element = |e: Entry| {
        let drawn = [e.drawing, e.active].into_iter().chain(e.positions);
        let family = match e.category.split('/').next() {
            None | Some("") => OURS,
            Some(domain) => domain,
        };
        CanonicalElement {
            family: family.to_string(),
            files: (drawn.filter(|f| !f.is_empty()))
                .map(|f| format!("{}/{library}/{f}", crate::base::paths::SYMBOLS))
                .collect(),
            tipo: e.like.strip_prefix('t').and_then(|t| t.parse().ok()),
            name_en: match e.name_en.as_str() {
                "" => e.name.clone(),
                _ => e.name_en,
            },
            id: e.id,
            slug: e.slug,
            category: e.category,
            kind: e.kind,
            name_pt: e.name,
            terminals: e.terminals,
        }
    };
    Ok(stored.symbols.into_iter().map(element).collect())
}

/// As nossas peças, lidas à parte: a folha precisa delas mesmo num projeto sem símbolos do
/// QElectroTech, que são muitos mais.
static OUR_ELEMENTS: LazyLock<Vec<CanonicalElement>> = LazyLock::new(|| {
    let symbols = crate::base::paths::find_symbols_dir();
    symbols
        .and_then(|dir| read(&dir, IEC).ok())
        .unwrap_or_default()
});

/// Os desenhos da peça nossa `tipo`: em repouso, acionada e, nas seletoras, os das outras posições.
/// Vazio se é desenhada pelo código.
pub fn drawings_of(tipo: i32) -> &'static [String] {
    static BY_TYPE: LazyLock<HashMap<i32, &'static [String]>> = LazyLock::new(|| {
        let ours = OUR_ELEMENTS.iter();
        ours.filter_map(|e| Some((e.tipo?, e.files.as_slice())))
            .collect()
    });
    BY_TYPE.get(&tipo).copied().unwrap_or_default()
}

/// O desenho da peça acionada, a partir do ficheiro da peça em repouso.
pub(crate) fn active_of(idle: &str) -> Option<&'static str> {
    let element = OUR_ELEMENTS.iter().find(|e| e.file('0') == Some(idle))?;
    element.file('1')
}

/// Os símbolos das duas bibliotecas, para os encontrar pelo que os projetos guardam.
pub struct CanonicalDictionary {
    /// A pasta das duas bibliotecas.
    pub base_dir: PathBuf,
    pub elements: Vec<CanonicalElement>,
    by_id: HashMap<String, usize>,
    by_slug: HashMap<String, usize>,
}

impl CanonicalDictionary {
    /// Lê as duas bibliotecas da pasta `base_dir`.
    pub fn load(base_dir: PathBuf) -> Result<Self, String> {
        let mut elements = read(&base_dir, IEC)?;
        elements.extend(read(&base_dir, QET)?);
        let index = |key: fn(&CanonicalElement) -> &String| {
            let elements = elements.iter().enumerate();
            elements.map(|(i, e)| (key(e).clone(), i)).collect()
        };
        Ok(Self {
            by_id: index(|e| &e.id),
            by_slug: index(|e| &e.slug),
            base_dir,
            elements,
        })
    }

    /// Retorna uma referência ao elemento pelo ID de 5 hex maiúsculo.
    pub fn get_by_id(&self, id: &str) -> Option<&CanonicalElement> {
        let at = self.by_id.get(&id.trim().to_ascii_uppercase())?;
        self.elements.get(*at)
    }

    /// Retorna uma referência ao elemento pelo seu slug original.
    pub fn get_by_slug(&self, slug: &str) -> Option<&CanonicalElement> {
        self.elements.get(*self.by_slug.get(slug.trim())?)
    }

    /// Retorna uma referência ao elemento por ID canônico ou slug.
    pub fn get(&self, id_or_slug: &str) -> Option<&CanonicalElement> {
        self.get_by_id(id_or_slug)
            .or_else(|| self.get_by_slug(id_or_slug))
    }

    /// Retorna o caminho absoluto do arquivo SVG correspondente a um elemento e estado.
    pub fn resolve_svg_path(&self, id_or_slug: &str, state: Option<char>) -> Option<PathBuf> {
        let file = self.get(id_or_slug)?.file(state.unwrap_or('0'))?;
        Some(self.base_dir.parent()?.join(file)).filter(|p| p.on_disk())
    }

    /// Retorna o kind canônico de um elemento.
    pub fn kind(&self, id_or_slug: &str) -> Option<CanonicalKind> {
        self.get(id_or_slug).map(|el| el.kind)
    }

    /// Busca textual rápida por query sobre id, slug, tags e nomes pt/en.
    pub fn search(&self, query: &str) -> Vec<&CanonicalElement> {
        self.filter_elements(query, None, None)
    }

    /// Verifica se um elemento corresponde a uma subdivisão temática (kind, família ou subcategoria).
    pub fn element_matches_subdivision(&self, el: &CanonicalElement, sub: &str) -> bool {
        subdivisions::matches(el, sub)
    }

    /// Filtra elementos por query de busca opcional, família opcional, subdivisão temática opcional e escopo.
    pub fn filter_elements(
        &self,
        query: &str,
        family: Option<&str>,
        subdivision: Option<&str>,
    ) -> Vec<&CanonicalElement> {
        self.filter_elements_with(query, family, subdivision, |_, _| false)
    }

    /// Permite à interface incluir o nome traduzido sem alterar o catálogo nem a busca por IDs.
    pub fn filter_elements_with(
        &self,
        query: &str,
        family: Option<&str>,
        subdivision: Option<&str>,
        also_matches: impl Fn(&CanonicalElement, &str) -> bool,
    ) -> Vec<&CanonicalElement> {
        let q = query.trim().to_lowercase();
        self.elements
            .iter()
            .filter(|el| {
                if let Some(f) = family {
                    if !el.family.eq_ignore_ascii_case(f) {
                        return false;
                    }
                }
                if let Some(sub) = subdivision {
                    if !self.element_matches_subdivision(el, sub) {
                        return false;
                    }
                }
                if q.is_empty() {
                    return true;
                }
                el.id.to_lowercase().contains(&q)
                    || el.slug.to_lowercase().contains(&q)
                    || el.name_pt.to_lowercase().contains(&q)
                    || el.name_en.to_lowercase().contains(&q)
                    || el.category.to_lowercase().contains(&q)
                    || el.kind.as_str().contains(&q)
                    || also_matches(el, &q)
            })
            .collect()
    }
}

static GLOBAL_DICT: OnceLock<Option<CanonicalDictionary>> = OnceLock::new();

/// Retorna a instância global singleton do dicionário canônico.
pub fn global_dictionary() -> Option<&'static CanonicalDictionary> {
    GLOBAL_DICT
        .get_or_init(|| {
            crate::base::paths::find_symbols_dir()
                .and_then(|dir| CanonicalDictionary::load(dir).ok())
        })
        .as_ref()
}

/// O que uma peça é, pelo `id` ou `slug` do símbolo. `None` se o catálogo não a conhece.
pub fn kind_of(id_or_slug: &str) -> Option<CanonicalKind> {
    global_dictionary()?.kind(id_or_slug)
}
