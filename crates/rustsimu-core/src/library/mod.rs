//! A biblioteca de peças: o que há em cada domínio, em que grupo, e a procura.

pub mod articles;
pub mod assemble;
pub mod libraries;

use crate::model::{SchematicDocument, SchematicItem};
use crate::text::i18n::AppLanguage;

/// Famílias do dicionário QElectroTech de cada domínio.
pub fn domain_family(domain: u8) -> &'static str {
    match domain {
        1 => "pneumatic",
        2 => "hydraulic",
        _ => "electric",
    }
}

pub fn native_in_domain(cat: crate::model::symbol::SymbolCategory, domain: u8) -> bool {
    use crate::model::symbol::SymbolCategory as C;
    match domain {
        0 => !matches!(cat, C::PneumaticActuators | C::Retired),
        1 => cat == C::PneumaticActuators,
        _ => false,
    }
}

fn fluidsim_in_domain(entry_domain: &str, domain: u8) -> bool {
    match domain {
        1 => matches!(entry_domain, "pneumatic" | "electropneumatic"),
        2 => entry_domain == "hydraulic",
        _ => false,
    }
}

/// Grupos da paleta de fluidos, pela ordem em que aparecem.
pub const FLUID_GROUPS: &[&str] = &[
    "Ar comprimido",
    "Bombas e reservatório",
    "Válvulas direcionais",
    "Outras válvulas",
    "Cilindros e motores",
    "Sensores e medição",
];

/// Grupo de uma peça de fluidos, pela função (uma eletroválvula é uma válvula).
pub fn fluid_group(classe: &str) -> &'static str {
    use crate::symbols::pneu::{
        alimentacao_oleo, bloqueio, cilindro, giratorios, medida_oleo, medidores, proporcionais,
        regua, sensores, vacuo,
    };
    match classe {
        "PPE1" | "PRV" => "Ar comprimido",
        c if bloqueio::e_reguladora_de_pressao(c) || vacuo::e_gerador(c) => "Ar comprimido",
        c if crate::symbols::pneu::tratamento::CLASSES.contains(&c) => "Ar comprimido",
        c if crate::symbols::pneu::valvulas_fixas::DIRECIONAIS_DE_AR.contains(&c) => {
            "Válvulas direcionais"
        }
        proporcionais::REGULADORA_DE_AR => "Ar comprimido",
        proporcionais::BOMBA => "Bombas e reservatório",
        c if proporcionais::e_de_dois_sentidos(c) => "Válvulas direcionais",
        "HTANQ" | "HBOMB" | "HACUM" => "Bombas e reservatório",
        c if alimentacao_oleo::CLASSES.contains(&c) => "Bombas e reservatório",
        c if crate::symbols::pneu::valvulas_fixas::DIRECIONAIS_DE_OLEO.contains(&c)
            || crate::symbols::pneu::valvula::e_configuravel(c) =>
        {
            "Válvulas direcionais"
        }
        c if cilindro::tem_curso(c) || giratorios::e_motor(c) => "Cilindros e motores",
        vacuo::VENTOSA | "HMOTO" => "Cilindros e motores",
        c if medidores::CLASSES.contains(&c)
            || medida_oleo::CLASSES.contains(&c)
            || sensores::e_sensor(c) =>
        {
            "Sensores e medição"
        }
        regua::REGUA
        | "PSG1"
        | "PSW1"
        | "PEW"
        | bloqueio::VACUOSTATO
        | bloqueio::SENSOR_DE_ANEL
        | "HMANO"
        | "HPRES" => "Sensores e medição",
        _ => "Outras válvulas",
    }
}

/// SVG guardado por chave: a paleta de fluidos descodifica o desenho, não se refaz a cada frame.
fn cached_svg(key: String, make: impl FnOnce() -> Option<String>) -> Option<String> {
    use std::cell::RefCell;
    use std::collections::HashMap;
    thread_local! {
        static CACHE: RefCell<HashMap<String, Option<String>>> = RefCell::new(HashMap::new());
    }
    if let Some(hit) = CACHE.with(|c| c.borrow().get(&key).cloned()) {
        return hit;
    }
    let made = make();
    CACHE.with(|c| c.borrow_mut().insert(key, made.clone()));
    made
}

/// Desenho da peça para a biblioteca: `dark` põe os traços claros.
pub fn part_svg(part: &LibraryPart, dark: bool) -> Option<String> {
    match part {
        LibraryPart::Native(tipo) => crate::symbols::find_symbol(*tipo)
            .map(|s| crate::symbols::get_themed_symbol_svg_string(&s, dark)),
        LibraryPart::Fluid(classe) => {
            let raw = cached_svg(format!("fluid:{classe}"), || {
                crate::symbols::pneu::symbols::svg_v1_classe(classe, false).map(|(s, _)| s)
            })?;
            Some(crate::symbols::adapt_svg_colors(&raw, dark))
        }
        LibraryPart::Qet(id) => {
            let raw = cached_svg(format!("qet:{id}"), || {
                let dict = crate::symbols::canonical::global_dictionary()?;
                crate::base::disk::read_to_string(dict.resolve_svg_path(id, None)?).ok()
            })?;
            Some(crate::symbols::adapt_svg_colors(&raw, dark))
        }
        LibraryPart::User(id) => {
            let definition = crate::library::libraries::known(id)?;
            Some(crate::symbols::adapt_svg_colors(
                &definition.symbol.drawing,
                dark,
            ))
        }
    }
}

/// Início do código de um símbolo do utilizador, também na ferramenta de colocar peças.
pub const USER_PREFIX: &str = "b:";

/// Uma peça da biblioteca, venha de onde vier.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum LibraryPart {
    Native(i32),
    Fluid(String),
    Qet(String),
    /// Símbolo de uma biblioteca do utilizador, pela chave ([`crate::library::libraries`]).
    User(String),
}

impl LibraryPart {
    /// A peça da biblioteca de que veio um elemento da folha.
    pub fn of(item: &SchematicItem) -> Option<Self> {
        if let Some(link) = &item.library {
            let id = link.definition().map_or(link.key(), |d| &d.id);
            return Some(Self::User(id.to_string()));
        }
        match item.symbol_id.as_deref() {
            Some(id) if !id.is_empty() => Some(
                if crate::symbols::pneu::valvula::e_configuravel(id)
                    || crate::symbols::dictionary::global_concept_dictionary()
                        .get_by_fluidsim_class(id)
                        .is_some()
                {
                    Self::Fluid(id.to_string())
                } else {
                    Self::Qet(id.to_string())
                },
            ),
            _ => crate::symbols::find_symbol_ref(item.tipo).map(|_| Self::Native(item.tipo)),
        }
    }
}

impl LibraryPart {
    /// Texto que identifica a peça num ficheiro; ver [`LibraryPart::from_code`].
    pub fn code(&self) -> String {
        match self {
            Self::Native(tipo) => format!("t{tipo}"),
            Self::Fluid(id) => format!("f:{id}"),
            Self::Qet(id) => format!("q:{id}"),
            Self::User(id) => format!("{USER_PREFIX}{id}"),
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        let named = |prefix: &str| code.strip_prefix(prefix).filter(|id| !id.is_empty());
        if let Some(id) = named("f:") {
            return Some(Self::Fluid(id.to_string()));
        }
        if let Some(id) = named("q:") {
            return Some(Self::Qet(id.to_string()));
        }
        if let Some(id) = named(USER_PREFIX) {
            return Some(Self::User(id.to_string()));
        }
        let tipo = code.strip_prefix('t')?.parse().ok()?;
        crate::symbols::find_symbol_ref(tipo).map(|_| Self::Native(tipo))
    }

    pub fn name(&self, lang: AppLanguage) -> String {
        match self {
            Self::Native(tipo) => (crate::symbols::find_symbol_ref(*tipo))
                .map_or(String::new(), |s| lang.tr(s.name).to_string()),
            Self::Fluid(id) => match crate::symbols::pneu::valvula::ConfigValvula::de_codigo(id) {
                Some(valve) => valve.descricao_in(lang),
                None => (crate::symbols::dictionary::global_concept_dictionary()
                    .get_by_fluidsim_class(id))
                .map_or(id.clone(), |c| lang.tr(&c.name_pt).to_string()),
            },
            Self::Qet(id) => (crate::symbols::canonical::global_dictionary())
                .and_then(|d| d.get(id))
                .map_or(id.clone(), |el| lang.qet_name(el).to_string()),
            Self::User(id) => crate::library::libraries::known(id)
                .map_or(id.clone(), |d| d.symbol.title().to_string()),
        }
    }

    /// Se a peça se procura no separador `domain`.
    pub fn in_domain(&self, domain: u8) -> bool {
        use crate::symbols::dictionary::SimulationDomain as D;
        match self {
            Self::Native(tipo) => crate::symbols::find_symbol_ref(*tipo)
                .is_some_and(|s| native_in_domain(s.category, domain)),
            Self::Fluid(id) => match crate::symbols::pneu::valvula::ConfigValvula::de_codigo(id) {
                Some(valve) => {
                    domain == 1 + u8::from(valve.meio == crate::symbols::pneu::valvula::Meio::Oleo)
                }
                None => (crate::symbols::dictionary::global_concept_dictionary()
                    .get_by_fluidsim_class(id))
                .is_some_and(|c| domain == 1 + u8::from(c.domain == D::Hydraulic)),
            },
            Self::Qet(id) => (crate::symbols::canonical::global_dictionary())
                .and_then(|d| d.get(id))
                .is_some_and(|el| el.family == domain_family(domain)),
            // São sempre peças elétricas ou desenhos sem ar nem óleo.
            Self::User(_) => domain == 0,
        }
    }
}

/// Peças já usadas em todas as folhas dadas, as mais frequentes primeiro.
pub fn used_in_project<'a>(
    lang: AppLanguage,
    docs: impl IntoIterator<Item = &'a SchematicDocument>,
) -> Vec<(String, LibraryPart)> {
    let mut count: std::collections::HashMap<LibraryPart, (usize, String)> = Default::default();
    for item in docs.into_iter().flat_map(|d| &d.items) {
        if !crate::symbols::identity::is_part(item) {
            continue;
        }
        if let Some(part) = LibraryPart::of(item) {
            count
                .entry(part)
                .or_insert_with(|| (0, lang.part_name(item)))
                .0 += 1;
        }
    }
    let mut v: Vec<_> = count.into_iter().collect();
    v.sort_by(|a, b| b.1 .0.cmp(&a.1 .0).then_with(|| a.1 .1.cmp(&b.1 .1)));
    v.into_iter()
        .take(6)
        .map(|(part, (_, name))| (name, part))
        .collect()
}

/// Nota curta à direita de uma peça de fluidos: as do FluidSIM com comando elétrico.
pub fn fluid_note(lang: AppLanguage, entry: &crate::symbols::pneu::palette::EntradaPaleta) -> &str {
    if entry.domain == "electropneumatic" {
        lang.tr("elétrica")
    } else {
        ""
    }
}

/// Nota curta à direita de um símbolo do QElectroTech: os que não têm bornes são só desenho.
pub fn qet_note(lang: AppLanguage, el: &crate::symbols::canonical::CanonicalElement) -> &str {
    if el.is_wireable() {
        ""
    } else {
        lang.tr("desenho")
    }
}

/// Símbolos do QElectroTech de um domínio que respondem à procura e não têm peça nossa.
pub fn search_qet(
    lang: AppLanguage,
    query: &str,
    domain: u8,
) -> Vec<&'static crate::symbols::canonical::CanonicalElement> {
    let Some(dict) = crate::symbols::canonical::global_dictionary() else {
        return Vec::new();
    };
    let codes = contact_codes(query);
    dict.filter_elements_with(
        if codes.is_some() { "" } else { query },
        Some(domain_family(domain)),
        None,
        |el, query| lang.qet_name(el).to_lowercase().contains(query),
    )
    .into_iter()
    .filter(|el| codes.is_none_or(|codes| has_contact_code(lang.qet_name(el), codes)))
    .filter(|el| !crate::symbols::dictionary::qet_slug_has_native(&el.slug))
    .collect()
}

/// Os símbolos que o programa tem além das nossas peças e que respondem à procura, também os que
/// têm peça nossa: servem de desenho a uma biblioteca do utilizador.
pub fn extra_symbols(
    lang: AppLanguage,
    query: &str,
) -> impl Iterator<Item = &'static crate::symbols::canonical::CanonicalElement> {
    let found = crate::symbols::canonical::global_dictionary().map(|dict| {
        dict.filter_elements_with(query, None, None, |el, query| {
            lang.qet_name(el).to_lowercase().contains(query)
        })
    });
    (found.into_iter().flatten()).filter(|el| el.tipo.is_none())
}

/// Uma sigla isolada identifica a função do contacto. Procurá-la como
/// substring também devolveria "potência" e toda a categoria "NA/NF".
pub fn contact_codes(query: &str) -> Option<[&'static str; 2]> {
    match query {
        "na" | "no" => Some(["NA", "NO"]),
        "nf" | "nc" => Some(["NF", "NC"]),
        _ => None,
    }
}

pub fn has_contact_code(name: &str, codes: [&str; 2]) -> bool {
    name.split(|c: char| !c.is_alphanumeric())
        .any(|word| codes.contains(&word))
}

/// O formador pode mudar o idioma com uma pesquisa ainda escrita no idioma anterior.
pub fn matches_part(name: &str, query: &str) -> bool {
    name.to_lowercase().contains(query)
        || AppLanguage::ALL
            .iter()
            .any(|lang| lang.tr(name).to_lowercase().contains(query))
}

pub fn matches_symbol(sym: &crate::model::symbol::SymbolDef, query: &str) -> bool {
    if let Some(codes) = contact_codes(query) {
        return has_contact_code(AppLanguage::Pt.tr(sym.name), codes);
    }
    matches_part(sym.name, query)
        || matches_part(sym.category.title(), query)
        || sym.short_label.to_lowercase().contains(query)
}

pub fn matches_fluid(
    entry: &crate::symbols::pneu::palette::EntradaPaleta,
    lang: AppLanguage,
    query: &str,
) -> bool {
    if let Some(codes) = contact_codes(query) {
        return has_contact_code(lang.tr(&entry.name_pt), codes);
    }
    // Uma válvula configurável também se procura pelo que ela é: vias, posições e acionamentos.
    let valve = crate::symbols::pneu::valvula::ConfigValvula::de_codigo(entry.classe);
    matches_part(&entry.name_pt, query)
        || entry.classe.to_lowercase().contains(query)
        || valve.is_some_and(|valve| {
            let mut names = AppLanguage::ALL.iter().map(|l| valve.descricao_in(*l));
            names.any(|name| name.to_lowercase().contains(query))
        })
}

/// Peças de fluidos de um domínio, sem as que são as nossas peças elétricas.
pub fn fluid_entries(domain: u8) -> Vec<crate::symbols::pneu::palette::EntradaPaleta> {
    if domain == 0 {
        return Vec::new();
    }
    crate::symbols::pneu::palette::ensure_svg_registrados();
    let dict = crate::symbols::dictionary::global_concept_dictionary();
    crate::symbols::pneu::palette::entradas_v1()
        .into_iter()
        .filter(|e| fluidsim_in_domain(&e.domain, domain))
        // Bobina, botão e seletor do FluidSIM são as nossas peças elétricas: estão no
        // separador Elétrico, não aqui.
        .filter(|e| {
            dict.get_by_fluidsim_class(e.classe)
                .and_then(|c| c.cade_tipo)
                .is_none()
        })
        .collect()
}

#[cfg(test)]
mod tests;
