//! Comandos de uma folha durante a simulação: o que se pode premir, as proteções que se
//! podem fazer disparar e a leitura curta do estado dos aparelhos.
//!
//! É a mesma lógica para qualquer interface (o painel do computador e o telemóvel).

use super::fluids::{
    lever_of, levers_of, oil_flow_setting, oil_pair, oil_setting, openings_as_one, pair_of_openings,
};
use super::rules::{is_item_manual, is_item_momentary};
use crate::model::symbol::SymbolCategory;
use crate::model::{ItemSimState, SchematicDocument, SchematicItem};
use crate::sim::instruments::panel::has_window;
use crate::sim::instruments::settings;
use crate::sim::rules::regulated::{self, Regulated};
use crate::symbols::dictionary::global_concept_dictionary;
use crate::symbols::params::actuators::EXTERNAL_TORQUE;
use crate::symbols::params::instruments::FORCES;
use crate::symbols::params::oil_supply::FLOW_RATIO;
use crate::symbols::params::{self, air, flow, supply};
use crate::symbols::pneu::classe::fluidsim_class_of;
use crate::symbols::pneu::tratamento::{COMPRESSOR_VARIAVEL, VALVULA_DE_PARTIDA};
use crate::symbols::pneu::{
    alimentacao_oleo, blocos, bloqueio, bloqueio_oleo, caudal_oleo, proporcionais,
};
use crate::symbols::symbol_of;
use crate::text::i18n::AppLanguage;

/// Um item por TAG, pela ordem da folha.
pub fn one_per_tag<'a>(items: impl Iterator<Item = &'a SchematicItem>) -> Vec<&'a SchematicItem> {
    let mut seen = crate::base::tables::HashSet::default();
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
    if let Some(value) = super::solver::sources::reading(item, state) {
        return Some(value);
    }
    if let Some(status) = super::timers::TimerStatus::of(item, state) {
        return Some(status.text(lang));
    }
    if let Some(pos) = super::fluids::cylinder_position(item, state) {
        return Some(format!("{} %", pos / 10));
    }
    let name = crate::symbols::identity::part_name(item).to_lowercase();
    // O curso dos cilindros, da garra, do atuador rotativo e do atuador linear elétrico.
    if name.contains("cilindro") || matches!(item.tipo, 10506 | 10508 | 10550) {
        return Some(format!("{} %", (state.actuator_pos_permille + 5) / 10));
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

/// Junta ao estado o que se mede na peça.
fn with_measures(
    lang: AppLanguage,
    item: &SchematicItem,
    doc: &SchematicDocument,
    state: Option<String>,
) -> Option<String> {
    use super::measures::{
        capacitor_warning, conflict, load_reading, load_warning, passive_state, source_amps,
    };
    if let Some(sensor) = super::measures::sensors::reading(lang, item, &doc.sim) {
        return Some(sensor);
    }
    if let Some(control) = super::measures::control::reading(lang, item, &doc.sim) {
        return Some(control);
    }
    if let Some(shown) = super::measures::proportional::reading(lang, item, &doc.sim) {
        return Some(shown);
    }
    if let Some(problem) = conflict(lang, item, &doc.items, &doc.sim) {
        return Some(problem);
    }
    let state = state.or_else(|| passive_state(item, &doc.sim));
    let state = settings::reading(lang, item, &doc.sim).or(state);
    let load = load_reading(item, &doc.sim);
    let warning = capacitor_warning(lang, item, &doc.sim)
        .or_else(|| settings::warning(lang, item, &doc.sim))
        .or_else(|| load_warning(lang, item, &doc.sim));
    let state = match (state, warning) {
        (Some(state), Some(warning)) => Some(format!("{state} · {warning}")),
        (state, warning) => warning.or(state),
    };
    let measured = match (source_amps(item, &doc.sim), load) {
        // Um conversor: o que dá e o que consome.
        (Some(out), Some(input)) => Some(format!("{out} · {}: {input}", lang.tr("entrada"))),
        (out, load) => out.or(load),
    };
    match (state, measured) {
        (Some(state), Some(measured)) => Some(format!("{state} · {measured}")),
        (state, measured) => state.or(measured),
    }
}

/// Leituras de uma folha, no máximo `limit`.
pub fn readings(lang: AppLanguage, doc: &SchematicDocument, limit: usize) -> Vec<Reading> {
    // Um por TAG, mas o que tem leitura: a bobina de um temporizador, e não os contactos.
    let mut seen = crate::base::tables::HashSet::default();
    doc.items
        .iter()
        .filter(|i| !i.tag.trim().is_empty())
        .filter_map(|i| {
            let state = doc.sim.get(i.id);
            let native = super::fluids::native_reading(lang, i, &doc.sim);
            let air = || {
                super::fluids::treatment_reading(lang, i, &doc.sim)
                    .or_else(|| super::fluids::proportional_reading(lang, i, &doc.sim))
            };
            // Num atuador lê-se o que ele faz, e não o solenoide da válvula dele.
            let value = native.or_else(|| {
                let state = reading(lang, i, &state).or_else(air);
                with_measures(lang, i, doc, state)
            });
            value.map(|value| Reading {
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

/// Um segundo botão que uma peça tem durante a simulação: o teste de uma proteção ou um dreno.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SimTest {
    /// O botão T de um diferencial (`6005`/`6006`).
    Rcd,
    /// A sobretensão de uma proteção IGA + POP (`9044`/`9045`).
    Overvoltage,
    /// O dreno da válvula de partida, em que carregar na peça já move a alavanca.
    Drain,
}

impl SimTest {
    pub fn of(item: &SchematicItem) -> Option<Self> {
        match item.tipo {
            6005 | 6006 => Some(Self::Rcd),
            9044 | 9045 => Some(Self::Overvoltage),
            _ => fluidsim_class_of(item)
                .is_some_and(|c| c == VALVULA_DE_PARTIDA)
                .then_some(Self::Drain),
        }
    }

    /// Texto do botão (chave por traduzir).
    pub fn label(self) -> &'static str {
        match self {
            Self::Rcd => "Testar disparo (T)",
            Self::Overvoltage => "Testar Sobretensão (POP)",
            Self::Drain => "Esvaziar o copo",
        }
    }

    /// O que se diz depois de disparar (chave por traduzir).
    pub fn done(self) -> &'static str {
        match self {
            Self::Rcd => "Teste diferencial (T) acionado: DR desarmado.",
            Self::Overvoltage => "Sobretensão POP acionada: proteção IGA+POP aberta.",
            Self::Drain => "A água do copo saiu pelo dreno.",
        }
    }

    /// O que se diz se não havia nada a fazer (chave por traduzir).
    pub fn refused(self) -> &'static str {
        match self {
            Self::Rcd | Self::Overvoltage => "A proteção já está aberta.",
            Self::Drain => "O copo está vazio.",
        }
    }

    /// Dispara a proteção ou esvazia o copo; `false` se já estava assim.
    pub fn run(self, doc: &mut SchematicDocument, id: i32) -> bool {
        match self {
            Self::Rcd => super::rules::trigger_rcd_test(doc, id),
            Self::Overvoltage => super::rules::trigger_pop_overvoltage(doc, id),
            Self::Drain => super::fluids::empty_bowl(&mut doc.sim, id),
        }
    }
}

/// Peças de um variador: o inversor de frequência, o variador CC e os seus acessórios; e o
/// compressor, as válvulas reguláveis e as peças de [`regulated`], que se regulam da mesma maneira.
pub fn is_drive_part(item: &SchematicItem) -> bool {
    matches!(item.tipo, 1054..=1061 | 1063)
        || is_air_drive(item)
        || is_oil_drive(item)
        || regulated::of(item.tipo).is_some()
}

/// Uma peça de ar que se regula durante a simulação.
fn is_air_drive(item: &SchematicItem) -> bool {
    fluidsim_class_of(item).is_some_and(|c| c == COMPRESSOR_VARIAVEL || bloqueio::e_regulavel(&c))
}

/// Uma peça de óleo que se regula durante a simulação: a cilindrada, o volante, a mola de uma
/// válvula ou as alavancas de um comando.
fn is_oil_drive(item: &SchematicItem) -> bool {
    fluidsim_class_of(item).is_some_and(|c| {
        alimentacao_oleo::e_regulavel(&c)
            || bloqueio_oleo::e_regulavel(&c)
            || caudal_oleo::e_regulavel(&c)
            || proporcionais::e_de_alavanca(&c)
    })
}

/// O variador principal (o que tem a janela): inversor CA, variador CC ou uma peça de ar ou
/// de óleo.
fn is_main_drive(item: &SchematicItem) -> bool {
    matches!(item.tipo, 1054 | 1055 | 1057..=1060)
        || is_air_drive(item)
        || is_oil_drive(item)
        || regulated::of(item.tipo).is_some()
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
    let mut seen = crate::base::tables::HashSet::default();
    doc.items
        .iter()
        .filter(|i| is_main_drive(i))
        .filter(|i| {
            let tag = i.tag.trim().to_uppercase();
            tag.is_empty() || seen.insert(tag)
        })
        .collect()
}

/// O aparelho de medida mais acima no ponto `(wx, wy)`.
pub fn meter_at(doc: &SchematicDocument, wx: f32, wy: f32) -> Option<i32> {
    let inside = |i: &&SchematicItem| {
        let (x1, y1, x2, y2) = crate::symbols::identity::item_bounds(i);
        wx >= x1 as f32 && wx <= x2 as f32 && wy >= y1 as f32 && wy <= y2 as f32
    };
    let mut meters = doc.items.iter().rev().filter(|i| has_window(i.tipo));
    meters.find(inside).map(|i| i.id)
}

/// Os aparelhos de medida de uma folha.
pub fn sheet_meters(doc: &SchematicDocument) -> Vec<&SchematicItem> {
    let meters = doc.items.iter().filter(|i| has_window(i.tipo));
    meters.collect()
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
    pub output_unit: &'static str,
    /// Quanto anda de cada vez, e as casas com que se escreve.
    pub step: f32,
    pub places: usize,
    /// O comando escolhido, um dos de `modes`.
    pub mode: u8,
    /// O que se escolhe além da referência: o nome, por traduzir, e o número.
    pub modes: &'static [(&'static str, u8)],
    /// Os décimos que se guardam por unidade: 10, ou 10 000 numa pressão em MPa, que vai em kPa.
    scale: f32,
    /// As duas aberturas de uma reguladora dupla: a referência é a da escolhida.
    pair: Option<[i32; 2]>,
}

/// O sentido de rotação de um variador.
const DIRECTIONS: &[(&str, u8)] = &[
    ("Avanço", 1),
    ("Parar", 3),
    ("Reverso", 2),
    ("Auto (Bornes)", 0),
];
/// Qual das duas se regula numa reguladora dupla.
const HALVES: &[(&str, u8)] = &[("1.1–2.1", 0), ("1.2–2.2", 1)];
/// O mesmo numa válvula de óleo com uma mola em cada ramal, e num comando manual.
const LINES: &[(&str, u8)] = &[("Ramal A", 0), ("Ramal B", 1)];
const CHANNELS: &[(&str, u8)] = &[("Canal 1", 0), ("Canal 2", 1)];
const SECTIONS: &[(&str, u8)] = &[("Seção 1", 0), ("Seção 2", 1)];

impl DriveView {
    pub fn of(item: &SchematicItem, state: &ItemSimState) -> Self {
        let dc = matches!(item.tipo, 1057..=1061);
        if let Some(class) = fluidsim_class_of(item).filter(|c| bloqueio::e_regulavel(c)) {
            return Self::of_air_valve(item, &class, state);
        }
        if let Some(class) = fluidsim_class_of(item).filter(|c| bloqueio_oleo::e_regulavel(c)) {
            return Self::of_oil_valve(item, &class, state);
        }
        if let Some(class) = fluidsim_class_of(item).filter(|c| caudal_oleo::e_regulavel(c)) {
            return Self::of_oil_regulator(item, &class, state);
        }
        let class = fluidsim_class_of(item);
        if let Some(class) = class.filter(|c| proporcionais::e_de_alavanca(c)) {
            return Self::of_lever(item, &class, state);
        }
        if let Some(class) = fluidsim_class_of(item).filter(|_| is_oil_drive(item)) {
            return Self::of_oil_part(item, &class, state);
        }
        if let Some(part) = regulated::of(item.tipo) {
            return Self::of_passive(item, part, state);
        }
        let air = is_air_drive(item);
        let (min, max, unit, title, default) = if dc {
            let min = if matches!(item.tipo, 1058 | 1060) {
                -240.0
            } else {
                0.0
            };
            (min, 240.0, "V", "Acionamento CC", 120.0)
        } else if air {
            let most = item.pneu_flow_lpm();
            (0.0, most, "l/min", "Compressor de vazão variável", most)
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
            output_unit: unit,
            on: state.active,
            step: 0.5,
            places: 1,
            mode: state.switch_pos,
            modes: if air { &[] } else { DIRECTIONS },
            scale: 10.0,
            pair: None,
        }
    }

    /// O cursor de um potenciómetro, a luz de um LDR, a temperatura à volta de um termístor, a força
    /// num sensor ou a rotação de uma roda dentada.
    fn of_passive(item: &SchematicItem, part: Regulated, state: &ItemSimState) -> Self {
        let now = regulated::now(item, state).unwrap_or(0.0) as f32;
        Self {
            title: symbol_of(item).map_or("", |s| s.name),
            unit: part.unit,
            min: part.min,
            max: match params::number(item, FORCES[1]) {
                // A força a que a resistência deixa de descer.
                Some(most) if item.tipo == 1117 => most as f32,
                _ => part.max,
            },
            setpoint: now,
            output: now,
            output_unit: part.unit,
            on: true,
            step: part.step,
            places: part.places,
            mode: 0,
            modes: &[],
            scale: part.scale,
            pair: None,
        }
    }

    /// A parte da cilindrada de uma bomba variável, ou o binário no volante de uma direção.
    fn of_oil_part(item: &SchematicItem, class: &str, state: &ItemSimState) -> Self {
        let wheel = alimentacao_oleo::e_direcao(class);
        let (key, unit, range, output_unit) = match wheel {
            true => (EXTERNAL_TORQUE, "N·m", (-10.0, 10.0), "1/min"),
            false => (FLOW_RATIO, "%", (0.0, 100.0), "l/min"),
        };
        let kept = || params::number(item, key).unwrap_or(0.0) as f32;
        let title = global_concept_dictionary().get_by_fluidsim_class(class);
        Self {
            title: title.map_or("", |c| c.name_pt.as_str()),
            unit,
            min: range.0,
            max: range.1,
            setpoint: match state.drive_setpoint_custom {
                true => state.drive_setpoint_tenths as f32 / 10.0,
                false => kept(),
            },
            output: state.drive_level_tenths as f32 / 10.0,
            output_unit,
            on: state.active,
            step: if wheel { 0.1 } else { 1.0 },
            places: usize::from(wheel),
            mode: 0,
            modes: &[],
            scale: 10.0,
            pair: None,
        }
    }

    /// Uma reguladora de caudal de óleo: a abertura, ou o caudal que ela mantém.
    fn of_oil_regulator(item: &SchematicItem, class: &str, state: &ItemSimState) -> Self {
        let title = global_concept_dictionary().get_by_fluidsim_class(class);
        let (key, unit) = oil_flow_setting(item, class);
        let kept = params::number(item, key).unwrap_or(0.0) as f32;
        let scale = caudal_oleo::PASSOS_DO_CURSOR as f32;
        let by_flow = unit == "l/min";
        let level = state.drive_level_tenths as f32 / 10.0;
        Self {
            title: title.map_or("", |c| c.name_pt.as_str()),
            unit,
            min: 0.0,
            // Até ao dobro do que está escrito, para o cursor não saltar de litro em litro.
            max: if by_flow {
                (kept * 2.0).clamp(10.0, 1000.0)
            } else {
                100.0
            },
            setpoint: match state.drive_setpoint_custom {
                true => state.drive_setpoint_tenths as f32 / scale,
                false => kept,
            },
            output: level,
            output_unit: "l/min",
            on: level >= 0.05,
            step: if by_flow { 0.1 } else { 1.0 },
            places: usize::from(by_flow),
            mode: 0,
            modes: &[],
            scale,
            pair: None,
        }
    }

    /// Uma válvula de óleo regulável: a pressão da mola, ou a inclinação de uma alavanca.
    fn of_oil_valve(item: &SchematicItem, class: &str, state: &ItemSimState) -> Self {
        let title = global_concept_dictionary().get_by_fluidsim_class(class);
        let now = (state.drive_setpoint_custom).then_some(state.drive_setpoint_tenths);
        let level = state.drive_level_tenths as f32 / 10.0;
        let mode = state.switch_pos.min(1);
        let joystick = class == bloqueio_oleo::COMANDO_MANUAL;
        let both = bloqueio_oleo::e_dupla(class).then(|| oil_pair(item, class, now));
        let (min, scale) = match (joystick, &both) {
            (true, _) => (-bloqueio_oleo::TODA_INCLINADA as f32, 1.0),
            (_, Some(_)) => (0.0, bloqueio_oleo::PASSOS_POR_MPA as f32),
            _ => (0.0, 10_000.0),
        };
        let setpoint = match &both {
            Some(pair) => pair[usize::from(mode)] as f32,
            None => now.map_or_else(
                || params::number(item, oil_setting(class)).unwrap_or(0.0) as f32,
                |tenths| tenths as f32 / scale,
            ),
        };
        Self {
            title: title.map_or("", |c| c.name_pt.as_str()),
            unit: if joystick { "%" } else { "MPa" },
            min,
            max: if joystick { 100.0 } else { 40.0 },
            setpoint,
            output: level / 1000.0,
            output_unit: "MPa",
            on: level > 0.5,
            step: if joystick { 1.0 } else { 0.05 },
            places: if joystick { 0 } else { 2 },
            mode,
            modes: match (joystick, &both) {
                (true, _) => CHANNELS,
                (_, Some(_)) => LINES,
                _ => &[],
            },
            scale,
            pair: both.map(|pair| pair.map(|v| ((v as f32 - min) * scale).round() as i32)),
        }
    }

    /// A alavanca de uma válvula proporcional, ou as duas de um bloco.
    fn of_lever(item: &SchematicItem, class: &str, state: &ItemSimState) -> Self {
        let title = global_concept_dictionary().get_by_fluidsim_class(class);
        let two = class == proporcionais::BLOCO;
        let mode = state.switch_pos.min(1);
        let both = levers_of(state);
        let level = state.drive_level_tenths as f32 / 10.0;
        Self {
            title: title.map_or("", |c| c.name_pt.as_str()),
            unit: "%",
            min: -100.0,
            max: 100.0,
            setpoint: match two {
                true => both[usize::from(mode)] as f32,
                false => (lever_of(item, state) * 100.0) as f32,
            },
            output: level,
            output_unit: "l/min",
            on: level >= 0.05,
            step: 1.0,
            places: 0,
            mode,
            modes: if two { SECTIONS } else { &[] },
            scale: if two { 1.0 } else { 10.0 },
            pair: two.then(|| both.map(|at| (at + 100.0).round() as i32)),
        }
    }

    /// Uma válvula de ar regulável: a abertura, ou a pressão da mola.
    fn of_air_valve(item: &SchematicItem, class: &str, state: &ItemSimState) -> Self {
        let title = global_concept_dictionary()
            .get_by_fluidsim_class(class)
            .map_or("", |c| c.name_pt.as_str());
        let kept = |key: &str| params::number(item, key).unwrap_or(0.0) as f32;
        let now = state
            .drive_setpoint_custom
            .then_some(state.drive_setpoint_tenths);
        let level = state.drive_level_tenths as f32 / 10.0;
        if !bloqueio::e_abertura(class) {
            let key = match class {
                c if bloqueio::e_compensador(c) => flow::NOMINAL_PRESSURE,
                c if blocos::e_comutada(c) => flow::SWITCH_PRESSURE,
                _ => supply::PRESSURE,
            };
            // Uma regula-se pelo vácuo, e outra tem o ajuste em bar.
            let (min, max) = match class == blocos::COMUTADA_POR_VACUO {
                true => (-0.1, 0.0),
                false => (0.0, 2.0),
            };
            let kept = |key| match class == blocos::DE_SEQUENCIA {
                true => kept(key) / 10.0,
                false => kept(key),
            };
            let scale = 10_000.0;
            return Self {
                title,
                unit: "MPa",
                min,
                max,
                setpoint: now.map_or(kept(key), |t| t as f32 / scale),
                output: level / 1000.0,
                output_unit: "MPa",
                on: level > 0.5,
                step: 0.005,
                places: 3,
                mode: 0,
                modes: &[],
                scale,
                pair: None,
            };
        }
        let mode = state.switch_pos.min(1);
        let pair = (class == bloqueio::REGULADORA_DUPLA).then(|| {
            let kept = || {
                [air::OPENING, flow::SECOND_OPENING].map(|key| (kept(key) * 10.0).round() as i32)
            };
            now.map_or_else(kept, pair_of_openings)
        });
        let tenths = match pair {
            Some(pair) => Some(pair[usize::from(mode)]),
            None => now,
        };
        Self {
            title,
            unit: "%",
            min: 0.0,
            max: 100.0,
            setpoint: tenths.map_or(kept(air::OPENING), |t| t as f32 / 10.0),
            output: level,
            output_unit: "l/min",
            on: level > 0.5,
            step: 1.0,
            places: 0,
            mode,
            modes: if pair.is_some() { HALVES } else { &[] },
            scale: 10.0,
            pair,
        }
    }

    /// A referência em décimos, como `set_drive_setpoint` a quer, arredondada ao passo.
    pub fn tenths(&self, value: f32) -> i32 {
        let steps = (value.clamp(self.min, self.max) / self.step).round();
        // Os de um par contam-se a partir do mínimo: não levam sinal.
        let from = if self.pair.is_some() { self.min } else { 0.0 };
        let tenths = ((steps * self.step - from) * self.scale).round() as i32;
        match self.pair {
            Some(mut pair) => {
                pair[usize::from(self.mode)] = tenths;
                openings_as_one(pair)
            }
            None => tenths,
        }
    }
}

#[cfg(test)]
mod tests;
