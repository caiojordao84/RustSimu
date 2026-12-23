//! A biblioteca de peças: o que há em cada domínio, em que grupo, e a procura.

use crate::i18n::AppLanguage;
use crate::model::{SchematicDocument, SchematicItem};

/// Domínios da biblioteca, pela ordem dos separadores.
pub const DOMAINS: [&str; 3] = ["Elétrico", "Pneumática", "Hidráulica"];

/// Famílias do dicionário QElectroTech de cada domínio.
pub fn domain_family(domain: u8) -> &'static str {
    match domain {
        1 => "pneumatic",
        2 => "hydraulic",
        _ => "electric",
    }
}

pub fn native_in_domain(cat: crate::symbols::SymbolCategory, domain: u8) -> bool {
    use crate::symbols::SymbolCategory as C;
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
    match classe {
        "PPE1" | "PRV" | "PVP1" | "PAV1" => "Ar comprimido",
        "HTANQ" | "HBOMB" | "HACUM" => "Bombas e reservatório",
        c if c.starts_with("PVW")
            || c.starts_with("HV4")
            || crate::pneu::valvula::e_configuravel(c) =>
        {
            "Válvulas direcionais"
        }
        "PAL1" | "PAL2" | "PAR2" | "PAV1S" | "HCILD" | "HCILS" | "HMOTO" => "Cilindros e motores",
        "PSG1" | "PSW1" | "PEW" | "HMANO" | "HPRES" => "Sensores e medição",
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
                crate::pneu::symbols::svg_v1_classe(classe, false).map(|(s, _)| s)
            })?;
            Some(crate::symbols::adapt_svg_colors(&raw, dark))
        }
        LibraryPart::Qet(id) => {
            let raw = cached_svg(format!("qet:{id}"), || {
                let dict = crate::canonical::global_dictionary()?;
                std::fs::read_to_string(dict.resolve_svg_path(id, None)?).ok()
            })?;
            Some(crate::symbols::adapt_svg_colors(&raw, dark))
        }
    }
}

/// Uma peça da biblioteca, venha de onde vier.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum LibraryPart {
    Native(i32),
    Fluid(String),
    Qet(String),
}

impl LibraryPart {
    /// A peça da biblioteca de que veio um elemento da folha.
    pub fn of(item: &SchematicItem) -> Option<Self> {
        match item.symbol_id.as_deref() {
            Some(id) if !id.is_empty() => Some(
                if crate::pneu::valvula::e_configuravel(id)
                    || crate::dictionary::global_concept_dictionary()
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

/// Peças já usadas em todas as folhas dadas, as mais frequentes primeiro.
pub fn used_in_project<'a>(
    lang: AppLanguage,
    docs: impl IntoIterator<Item = &'a SchematicDocument>,
) -> Vec<(String, LibraryPart)> {
    let mut count: std::collections::HashMap<LibraryPart, (usize, String)> = Default::default();
    for item in docs.into_iter().flat_map(|d| &d.items) {
        if !crate::parts::is_part(item) {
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
pub fn fluid_note(lang: AppLanguage, entry: &crate::pneu::palette::EntradaPaleta) -> &str {
    if entry.domain == "electropneumatic" {
        lang.tr("elétrica")
    } else {
        ""
    }
}

/// Nota curta à direita de um símbolo do QElectroTech: os que não têm bornes são só desenho.
pub fn qet_note(lang: AppLanguage, el: &crate::canonical::CanonicalElement) -> &str {
    if el.is_wireable() {
        ""
    } else {
        lang.tr("desenho")
    }
}

/// Rodapé dos grupos: o resto está na procura do QElectroTech.
pub fn more_in_qet(lang: AppLanguage, domain: u8) -> String {
    let kind = match domain {
        1 => lang.tr("pneumáticos"),
        2 => lang.tr("hidráulicos"),
        _ => lang.tr("elétricos"),
    };
    lang.format("Busque mais símbolos {} do QElectroTech.", &[&kind])
}

/// Símbolos do QElectroTech de um domínio que respondem à procura e não têm peça nossa.
pub fn search_qet(
    lang: AppLanguage,
    query: &str,
    domain: u8,
) -> Vec<&'static crate::canonical::CanonicalElement> {
    let Some(dict) = crate::canonical::global_dictionary() else {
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
    .filter(|el| !crate::sovereign::qet_slug_has_native(&el.slug))
    .collect()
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

pub fn matches_symbol(sym: &crate::symbols::SymbolDef, query: &str) -> bool {
    if let Some(codes) = contact_codes(query) {
        return has_contact_code(AppLanguage::Pt.tr(sym.name), codes);
    }
    matches_part(sym.name, query)
        || matches_part(sym.category.title(), query)
        || sym.short_label.to_lowercase().contains(query)
}

pub fn matches_fluid(
    entry: &crate::pneu::palette::EntradaPaleta,
    lang: AppLanguage,
    query: &str,
) -> bool {
    if let Some(codes) = contact_codes(query) {
        return has_contact_code(lang.tr(&entry.name_pt), codes);
    }
    matches_part(&entry.name_pt, query) || entry.classe.to_lowercase().contains(query)
}

/// Peças de fluidos de um domínio, sem as que são as nossas peças elétricas.
pub fn fluid_entries(domain: u8) -> Vec<crate::pneu::palette::EntradaPaleta> {
    if domain == 0 {
        return Vec::new();
    }
    crate::pneu::palette::ensure_svg_registrados();
    let dict = crate::dictionary::global_concept_dictionary();
    crate::pneu::palette::entradas_v1()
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
mod tests {
    use super::*;

    #[test]
    fn sigla_do_contato_nao_se_confunde_com_a_categoria_ou_parte_de_uma_palavra() {
        let open = crate::symbols::find_symbol_ref(7000).unwrap();
        let closed = crate::symbols::find_symbol_ref(7001).unwrap();
        for query in ["nc", "nf", "contacto auxiliar nc", "auxiliary contact nc"] {
            assert!(matches_symbol(closed, query), "{query}");
            assert!(!matches_symbol(open, query), "{query}");
        }
        for query in ["na", "no", "contacto auxiliar na", "auxiliary contact no"] {
            assert!(matches_symbol(open, query), "{query}");
            assert!(!matches_symbol(closed, query), "{query}");
        }
        assert!(!has_contact_code("Contator de potência", ["NF", "NC"]));
        assert!(has_contact_code("Pushbutton NO+NC", ["NF", "NC"]));
    }

    #[test]
    fn eletrovalvulas_ficam_com_as_valvulas() {
        for c in [
            "PVWE1", "PVWE3", "PVWE4", "PVWE5", "PVWE5E", "PVWM1", "PVWP3", "HV42E",
        ] {
            assert_eq!(fluid_group(c), "Válvulas direcionais", "{c}");
        }
        assert_eq!(fluid_group("PSW1"), "Sensores e medição");
        assert_eq!(fluid_group("PAL2"), "Cilindros e motores");
        assert_eq!(fluid_group("PVS1"), "Outras válvulas");
    }

    #[test]
    fn pecas_eletricas_do_fluidsim_nao_se_repetem_na_paleta() {
        let dict = crate::dictionary::global_concept_dictionary();
        for c in ["E_Y001", "E_S011", "E_S031"] {
            assert!(
                dict.get_by_fluidsim_class(c)
                    .and_then(|k| k.cade_tipo)
                    .is_some(),
                "{c}"
            );
        }
    }
}
