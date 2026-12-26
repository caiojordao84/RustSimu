//! Comandos de uma folha durante a simulação: o que se pode premir, as proteções que se
//! podem fazer disparar e a leitura curta do estado dos aparelhos.
//!
//! É a mesma lógica para qualquer interface (o painel do computador e o telemóvel).

use super::rules::{is_item_manual, is_item_momentary};
use crate::model::symbol::SymbolCategory;
use crate::model::{ItemSimState, SchematicDocument, SchematicItem};
use crate::symbols::symbol_of;
use crate::text::i18n::AppLanguage;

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

/// Proteções: o clique simula uma avaria (fusível fundido, térmico ou contactor disjuntor
/// disparado).
pub fn is_protection(item: &SchematicItem) -> bool {
    if matches!(item.tipo, 5000..=5004) || super::rules::is_contactor_breaker(item) {
        return true;
    }
    let name = crate::symbols::identity::part_name(item).to_lowercase();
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
    if let Some(status) = super::timers::TimerStatus::of(item, state) {
        return Some(status.text(lang));
    }
    if let Some(pos) = super::fluids::cylinder_position(item, state) {
        return Some(format!("{} %", pos / 10));
    }
    let name = crate::symbols::identity::part_name(item).to_lowercase();
    // O curso dos cilindros, da garra, do atuador rotativo e do atuador linear elétrico.
    if name.contains("cilindro") || matches!(item.tipo, 10506 | 10508 | 10550) {
        return Some(format!("{} %", state.actuator_pos_permille / 10));
    }
    match symbol_of(item).map(|s| s.category) {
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

/// Leitura do estado de um aparelho, para o painel da simulação.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reading {
    pub id: i32,
    pub tag: String,
    pub value: String,
    /// Temporizador: pode recomeçar a contar ([`super::timers::reset_timer`]).
    pub timer: bool,
    /// Está a trabalhar: ligado, a girar, a contar ou fora da posição de repouso.
    pub active: bool,
}

/// Leituras de uma folha, no máximo `limit`.
pub fn readings(lang: AppLanguage, doc: &SchematicDocument, limit: usize) -> Vec<Reading> {
    // Um por TAG, mas o que tem leitura: a bobina de um temporizador, e não os contactos.
    let mut seen = std::collections::HashSet::new();
    doc.items
        .iter()
        .filter(|i| !i.tag.trim().is_empty())
        .filter_map(|i| {
            let state = doc.sim.get(i.id);
            reading(lang, i, &state).map(|value| Reading {
                id: i.id,
                tag: i.tag.trim().to_string(),
                value,
                timer: super::timers::TimerStatus::of(i, &state).is_some(),
                active: state.active
                    || state.motor_dir != 0
                    || super::fluids::cylinder_position(i, &state)
                        .map_or(state.actuator_pos_permille > 0, |pos| pos > 0),
            })
        })
        .filter(|r| seen.insert(r.tag.to_uppercase()))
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
            let (x1, y1, x2, y2) = crate::symbols::identity::item_bounds(i);
            wx >= x1 as f32 && wx <= x2 as f32 && wy >= y1 as f32 && wy <= y2 as f32
        })
        .map(|i| i.id)
}

/// Um teste que uma proteção tem durante a simulação, além de armar e desarmar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SimTest {
    /// O botão T de um diferencial (`6005`/`6006`).
    Rcd,
    /// A sobretensão de uma proteção IGA + POP (`9044`/`9045`).
    Overvoltage,
}

impl SimTest {
    pub fn of(item: &SchematicItem) -> Option<Self> {
        match item.tipo {
            6005 | 6006 => Some(Self::Rcd),
            9044 | 9045 => Some(Self::Overvoltage),
            _ => None,
        }
    }

    /// Texto do botão (chave por traduzir).
    pub fn label(self) -> &'static str {
        match self {
            Self::Rcd => "Testar disparo (T)",
            Self::Overvoltage => "Testar Sobretensão (POP)",
        }
    }

    /// O que se diz depois de disparar (chave por traduzir).
    pub fn done(self) -> &'static str {
        match self {
            Self::Rcd => "Teste diferencial (T) acionado: DR desarmado.",
            Self::Overvoltage => "Sobretensão POP acionada: proteção IGA+POP aberta.",
        }
    }

    /// Dispara a proteção; `false` se ela já estava aberta.
    pub fn run(self, doc: &mut SchematicDocument, id: i32) -> bool {
        match self {
            Self::Rcd => super::rules::trigger_rcd_test(doc, id),
            Self::Overvoltage => super::rules::trigger_pop_overvoltage(doc, id),
        }
    }
}

/// Peças de um variador: o inversor de frequência, o variador CC e os seus acessórios.
pub fn is_drive_part(item: &SchematicItem) -> bool {
    matches!(item.tipo, 1054..=1061 | 1063)
}

/// O variador principal (o que tem a janela): inversor CA ou variador CC.
fn is_main_drive(item: &SchematicItem) -> bool {
    matches!(item.tipo, 1054 | 1055 | 1057..=1060)
}

/// O variador que a peça `id` abre: ela própria ou, num acessório, o principal com a
/// mesma TAG. `None` se não é peça de variador.
pub fn drive_for(doc: &SchematicDocument, id: i32) -> Option<i32> {
    let item = doc.items.iter().find(|i| i.id == id)?;
    if !is_drive_part(item) {
        return None;
    }
    if is_main_drive(item) {
        return Some(id);
    }
    let tag = item.tag.trim();
    let main = doc
        .items
        .iter()
        .find(|o| is_main_drive(o) && !tag.is_empty() && o.tag.trim().eq_ignore_ascii_case(tag));
    Some(main.map_or(id, |o| o.id))
}

/// O variador que abre a peça de variador mais acima no ponto `(wx, wy)`.
pub fn drive_at(doc: &SchematicDocument, wx: f32, wy: f32) -> Option<i32> {
    let hit = doc
        .items
        .iter()
        .rev()
        .filter(|i| is_drive_part(i))
        .find(|i| {
            let (x1, y1, x2, y2) = crate::symbols::identity::item_bounds(i);
            wx >= x1 as f32 && wx <= x2 as f32 && wy >= y1 as f32 && wy <= y2 as f32
        })?;
    drive_for(doc, hit.id)
}

/// Os variadores de uma folha, um por TAG.
pub fn sheet_drives(doc: &SchematicDocument) -> Vec<&SchematicItem> {
    let mut seen = std::collections::HashSet::new();
    doc.items
        .iter()
        .filter(|i| is_main_drive(i))
        .filter(|i| {
            let tag = i.tag.trim().to_uppercase();
            tag.is_empty() || seen.insert(tag)
        })
        .collect()
}

/// O que a janela de um variador mostra.
#[derive(Debug, Clone, PartialEq)]
pub struct DriveView {
    /// Nome por traduzir.
    pub title: &'static str,
    pub unit: &'static str,
    pub min: f32,
    pub max: f32,
    /// A referência pedida.
    pub setpoint: f32,
    /// O que sai agora.
    pub output: f32,
    /// Está a dar saída.
    pub on: bool,
    /// O comando escolhido: 0 pelos bornes, 1 avanço, 2 reverso, 3 parar.
    pub mode: u8,
}

impl DriveView {
    pub fn of(item: &SchematicItem, state: &ItemSimState) -> Self {
        let dc = matches!(item.tipo, 1057..=1061);
        let (min, max, unit, title, default) = if dc {
            let min = if matches!(item.tipo, 1058 | 1060) {
                -240.0
            } else {
                0.0
            };
            (min, 240.0, "V", "Acionamento CC", 120.0)
        } else {
            (0.0, 120.0, "Hz", "Inversor de frequência CA (VFD)", 50.0)
        };
        let setpoint = if state.drive_setpoint_custom {
            state.drive_setpoint_tenths as f32 / 10.0
        } else {
            item.value
                .split([';', ','])
                .next()
                .and_then(|s| s.trim().parse::<f32>().ok())
                .unwrap_or(default)
                .clamp(min, max)
        };
        Self {
            title,
            unit,
            min,
            max,
            setpoint,
            output: state.drive_level_tenths as f32 / 10.0,
            on: state.active,
            mode: state.switch_pos,
        }
    }

    /// A referência em décimos, como `set_drive_setpoint` a quer, arredondada a meia unidade.
    pub fn tenths(&self, value: f32) -> i32 {
        ((value.clamp(self.min, self.max) * 2.0).round() * 5.0) as i32
    }
}

#[cfg(test)]
mod tests;
