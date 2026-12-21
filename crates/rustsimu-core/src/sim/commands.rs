//! Comandos de uma folha durante a simulação: o que se pode premir, as proteções que se
//! podem fazer disparar e a leitura curta do estado dos aparelhos.
//!
//! É a mesma lógica para qualquer interface (o painel do computador e o telemóvel).

use crate::i18n::AppLanguage;
use crate::model::{ItemSimState, SchematicDocument, SchematicItem};
use crate::symbols::{find_symbol, SymbolCategory};

use super::rules::{is_item_manual, is_item_momentary};

/// Um item por TAG, pela ordem da folha.
pub fn one_per_tag<'a>(items: impl Iterator<Item = &'a SchematicItem>) -> Vec<&'a SchematicItem> {
    let mut seen = std::collections::HashSet::new();
    items
        .filter(|i| {
            let tag = i.tag.trim();
            !tag.is_empty() && seen.insert(tag.to_uppercase())
        })
        .collect()
}

/// Proteções: o clique simula uma avaria (fusível fundido, térmico disparado).
pub fn is_protection(item: &SchematicItem) -> bool {
    if matches!(item.tipo, 5000..=5004) {
        return true;
    }
    let name = crate::parts::part_name(item).to_lowercase();
    name.contains("térmico") && !name.contains("disjuntor") && !name.contains("contato")
}

/// Uma peça que o utilizador pode acionar durante a simulação.
pub fn is_command(item: &SchematicItem) -> bool {
    is_item_momentary(item) || is_item_manual(item)
}

/// Comandos e proteções de uma folha, um por TAG: `(comandos, proteções)`.
pub fn sheet_commands(doc: &SchematicDocument) -> (Vec<&SchematicItem>, Vec<&SchematicItem>) {
    one_per_tag(doc.items.iter().filter(|i| is_command(i)))
        .into_iter()
        .partition(|i| !is_protection(i))
}

/// Texto do botão de um comando (chave por traduzir).
pub fn control_label(item: &SchematicItem, latched: bool) -> &'static str {
    match (is_item_momentary(item), latched) {
        (true, true) => "Pressionado",
        (true, false) => "Pressionar",
        (false, true) => "Ligado",
        (false, false) => "Desligado",
    }
}

/// Texto do botão de uma proteção (chave por traduzir).
pub fn protection_label(item: &SchematicItem, latched: bool) -> &'static str {
    match (matches!(item.tipo, 5000..=5004), latched) {
        (true, true) => "Queimado",
        (true, false) => "Bom",
        (false, true) => "Disparado",
        (false, false) => "Armado",
    }
}

/// Leitura curta do estado de um aparelho, se ele tiver uma.
pub fn reading(lang: AppLanguage, item: &SchematicItem, state: &ItemSimState) -> Option<String> {
    if let Some(pos) = super::fluids::cylinder_position(item, state) {
        return Some(format!("{} %", pos / 10));
    }
    let name = crate::parts::part_name(item).to_lowercase();
    if name.contains("cilindro") {
        return Some(format!("{} %", state.actuator_pos_permille / 10));
    }
    match find_symbol(item.tipo).map(|s| s.category) {
        Some(SymbolCategory::Motors) => Some(
            match state.motor_dir {
                0 => lang.tr("parado"),
                1 => lang.tr("girando"),
                _ => lang.tr("girando em sentido inverso"),
            }
            .to_string(),
        ),
        Some(SymbolCategory::CoilsTimersLamps) => Some(
            if name.contains("sinal") || name.contains("lâmpada") || name.contains("piloto") {
                if state.active {
                    lang.tr("acesa")
                } else {
                    lang.tr("apagada")
                }
            } else if state.active {
                lang.tr("ligado")
            } else {
                lang.tr("desligado")
            }
            .to_string(),
        ),
        _ => None,
    }
}

/// Leituras de uma folha, `(TAG, estado)`, no máximo `limit`.
pub fn readings(lang: AppLanguage, doc: &SchematicDocument, limit: usize) -> Vec<(String, String)> {
    one_per_tag(doc.items.iter())
        .into_iter()
        .filter_map(|i| reading(lang, i, &doc.sim.get(i.id)).map(|r| (i.tag.trim().to_string(), r)))
        .take(limit)
        .collect()
}

/// O comando mais acima no ponto `(wx, wy)` da folha, em unidades do mundo.
pub fn command_at(doc: &SchematicDocument, wx: f32, wy: f32) -> Option<i32> {
    doc.items
        .iter()
        .rev()
        .filter(|i| is_command(i))
        .find(|i| {
            let (x1, y1, x2, y2) = crate::transform::item_bounds(i);
            wx >= x1 as f32 && wx <= x2 as f32 && wy >= y1 as f32 && wy <= y2 as f32
        })
        .map(|i| i.id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partida_direta_tem_comandos_e_protecoes() {
        let doc = crate::io::build_dol_starter_preset();
        let (controls, protections) = sheet_commands(&doc);
        assert!(!controls.is_empty(), "a partida direta tem botões");
        assert!(protections.iter().all(|p| is_protection(p)));
        let first = controls[0];
        let (x1, y1, x2, y2) = crate::transform::item_bounds(first);
        let hit = command_at(&doc, (x1 + x2) as f32 / 2.0, (y1 + y2) as f32 / 2.0);
        assert!(hit.is_some());
        assert_eq!(command_at(&doc, -1000.0, -1000.0), None);
    }

    #[test]
    fn leitura_do_cilindro_segue_a_haste() {
        let mut project = crate::io::load_project(
            &std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../Projetos/Prensa Eletro-hidráulica.json"),
        )
        .unwrap();
        let doc = &mut project.pages[0].doc;
        let id = doc.items.iter().find(|i| i.tag == "-A1").unwrap().id;
        doc.sim_state_mut(id).timer_elapsed_ms = 640;
        let shown = readings(AppLanguage::default(), doc, 30);
        assert!(shown.contains(&("-A1".into(), "64 %".into())), "{shown:?}");
    }
}
