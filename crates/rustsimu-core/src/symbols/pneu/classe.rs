//! A peça de ar ou de óleo que uma peça da folha é, e os nomes das vias dela.

use crate::base::tables::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

use crate::model::SchematicItem;
use crate::symbols::dictionary::global_concept_dictionary;
use crate::symbols::pneu::symbols::TerminalSimbolo;
use crate::symbols::pneu::{bloqueio, qet_hidraulico, tratamento, valvula, valvulas_fixas};

/// Os bornes do desenho em repouso de uma classe. Guardam-se: a simulação pergunta por eles a cada
/// passo, e fazer o desenho só para os contar demorava mais do que o cálculo.
pub(crate) fn bornes_da_classe(classe: &str) -> Option<Arc<[TerminalSimbolo]>> {
    type Guardados = Mutex<HashMap<String, Option<Arc<[TerminalSimbolo]>>>>;
    static GUARDADOS: OnceLock<Guardados> = OnceLock::new();
    let guardados = GUARDADOS.get_or_init(Guardados::default);
    let trinco = || guardados.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(bornes) = trinco().get(classe) {
        return bornes.clone();
    }
    // Sem o trinco: há desenhos que perguntam por outra classe.
    let bornes = crate::symbols::pneu::svg_v1_classe(classe, false).map(|(_, b)| Arc::from(b));
    trinco().insert(classe.to_string(), bornes.clone());
    bornes
}

/// Os bornes de uma peça da folha: os do desenho que os ajustes dela pedem.
pub(crate) fn bornes_da_peca(item: &SchematicItem, classe: &str) -> Option<Arc<[TerminalSimbolo]>> {
    bornes_da_classe(&valvulas_fixas::desenho_da_peca(item, classe))
}

/// Indica se a peça é desenhada com um símbolo da biblioteca, e não com o da classe FluidSIM.
pub(crate) fn drawn_from_library(item: &SchematicItem) -> bool {
    matches!(item.tipo, 0 | 20000)
        && item.symbol_id_or_slug().is_some_and(|slug| {
            bornes_da_classe(slug).is_none() && crate::symbols::svg_symbol::has_svg(slug)
        })
}

/// Resolve a classe FluidSIM (`PPE1`, `PVWE4`, …) de um item do canvas.
///
/// Um símbolo da biblioteca só se comporta como a classe se tiver o mesmo número de bornes; de
/// outro modo os bornes desenhados não corresponderiam aos simulados.
pub fn fluidsim_class_of(item: &SchematicItem) -> Option<String> {
    // Um fio, um nó ou uma figura nunca são uma peça destas, e são a maior parte da folha.
    if item.is_wire() || item.is_junction() || item.is_graphic() {
        return None;
    }
    // Uma peça nossa sem mais nada escrito é só o tipo dela. São quase todas, e isto pergunta-se de
    // cada uma várias vezes por passo da simulação.
    let named = item.concept_id.is_some() || item.symbol_id_or_slug().is_some();
    if !named && !matches!(item.tipo, 0 | 20000) {
        let concept = global_concept_dictionary().get_by_cade_tipo(item.tipo)?;
        return concept.fluidsim_class.clone();
    }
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
        let expected = bornes_da_classe(&classe)?.len();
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
    let ports = fluidsim_class_of(item).and_then(|c| bornes_da_peca(item, &c));
    let ports = ports.iter().flat_map(|ports| ports.iter());
    ports.map(|port| port.nome.clone()).collect()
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
    /// Se dá ar por si: a fonte (`PPE1`) e os compressores.
    pub fn is_air_supply(&self) -> bool {
        fluidsim_class_of(self)
            .is_some_and(|c| c == tratamento::FONTE || tratamento::e_compressor(&c))
    }

    /// Se nesta peça se escolhe a pressão do ar: as que dão ar, as reguladoras, as unidades de
    /// conservação (`PRV`, `PPE2`) e a válvula de partida.
    pub fn sets_air_pressure(&self) -> bool {
        if let Some(fc) = crate::symbols::pneu::classe::fluidsim_class_of(self) {
            matches!(fc.as_str(), "PRV" | "PPE2" | "AARPR")
                || bloqueio::e_reguladora_de_pressao(&fc)
                || self.is_air_supply()
        } else {
            false
        }
    }
}
