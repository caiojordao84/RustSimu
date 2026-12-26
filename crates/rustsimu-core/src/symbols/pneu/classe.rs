//! A peça de ar ou de óleo que uma peça da folha é, e os nomes das vias dela.

use crate::model::SchematicItem;
use crate::symbols::dictionary::global_concept_dictionary;
use crate::symbols::pneu::{qet_hidraulico, valvula};

/// Indica se a peça é desenhada com um símbolo da biblioteca, e não com o da classe FluidSIM.
pub(crate) fn drawn_from_library(item: &SchematicItem) -> bool {
    matches!(item.tipo, 0 | 20000)
        && item.symbol_id_or_slug().is_some_and(|slug| {
            crate::symbols::pneu::svg_v1_classe(slug, false).is_none()
                && crate::symbols::svg_symbol::has_svg(slug)
        })
}

/// Resolve a classe FluidSIM (`PPE1`, `PVWE4`, …) de um item do canvas.
///
/// Um símbolo da biblioteca só se comporta como a classe se tiver o mesmo número de bornes; de
/// outro modo os bornes desenhados não corresponderiam aos simulados.
pub fn fluidsim_class_of(item: &SchematicItem) -> Option<String> {
    if let Some(codigo) = item
        .symbol_id_or_slug()
        .filter(|s| valvula::e_configuravel(s))
    {
        return Some(codigo.to_string());
    }
    if let Some(symbol) = qet_hidraulico::simbolo_do_item(item) {
        return symbol.ok().map(|s| s.classe.to_string());
    }
    let classe = resolve_fluidsim_class(item)?;
    if drawn_from_library(item) {
        let expected = crate::symbols::pneu::svg_v1_classe(&classe, false)?.1.len();
        let drawn = crate::symbols::svg_symbol::get_parsed_svg(item.symbol_id_or_slug()?)?;
        if drawn.terminals().len() != expected {
            return None;
        }
    }
    Some(classe)
}

fn resolve_fluidsim_class(item: &SchematicItem) -> Option<String> {
    let dict = global_concept_dictionary();
    if let Some(ref cid) = item.concept_id {
        if let Some(c) = dict.get_by_id(cid) {
            if let Some(ref fc) = c.fluidsim_class {
                return Some(fc.clone());
            }
        }
    }
    if let Some(r) = dict.resolve_item(item) {
        if let Some(ref fc) = r.concept.fluidsim_class {
            return Some(fc.clone());
        }
    }
    if let Some(sym) = item.symbol_id_or_slug() {
        let key = sym.trim().to_ascii_uppercase();
        if dict.get_by_fluidsim_class(&key).is_some() {
            return Some(key);
        }
    }
    None
}

/// Nomes das vias que o desenho de uma peça traz, pela ordem dos bornes.
pub(crate) fn drawn_ports(item: &SchematicItem) -> Vec<String> {
    if let Some(Ok(symbol)) = qet_hidraulico::simbolo_do_item(item) {
        return symbol.vias.iter().map(|v| (*v).to_string()).collect();
    }
    let drawing =
        fluidsim_class_of(item).and_then(|c| crate::symbols::pneu::svg_v1_classe(&c, false));
    let ports = drawing.map_or(Vec::new(), |(_, ports)| ports);
    ports.into_iter().map(|port| port.nome).collect()
}

/// O nome de uma via de ar ou de óleo. Vem no desenho e não se edita: o que um projeto antigo
/// traga nas propriedades não conta. Um borne elétrico não é uma via.
pub fn fluid_port_name(item: &SchematicItem, pin: usize) -> Option<String> {
    use crate::symbols::dictionary::SimulationDomain as D;
    let class = fluidsim_class_of(item)?;
    let fluid = valvula::e_configuravel(&class)
        || qet_hidraulico::classe_propria(&class)
        || global_concept_dictionary()
            .get_by_fluidsim_class(&class)
            .is_some_and(|c| matches!(c.domain, D::Pneumatic | D::Hydraulic | D::Electropneumatic));
    let electric = crate::symbols::pneu::svg_editaveis::bornes_editaveis(item);
    if !fluid || electric.iter().any(|b| b.0 == pin) {
        return None;
    }
    drawn_ports(item).into_iter().nth(pin)
}

impl SchematicItem {
    /// Verifica se este item é uma fonte de ar comprimido pneumática (`PPE1`, `PRV`, `PVP1`, `PPE2`).
    pub fn is_pneumatic_air_source(&self) -> bool {
        if let Some(fc) = crate::symbols::pneu::classe::fluidsim_class_of(self) {
            matches!(fc.as_str(), "PPE1" | "PRV" | "PVP1" | "PPE2")
        } else {
            false
        }
    }
}
