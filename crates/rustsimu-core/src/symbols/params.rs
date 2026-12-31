//! Os ajustes e as falhas de cada peça, declarados uma só vez: o nome, a unidade, a faixa e o valor
//! inicial.
//!
//! O painel de propriedades, a gravação e a simulação leem-nos daqui: uma peça nova só acrescenta
//! uma linha a uma das tabelas de `params/`. Na peça ([`SchematicItem::params`]) fica só o que não
//! está no valor inicial.

pub mod actuators;
pub mod air;
pub mod blocks;
pub mod commands;
pub mod control;
pub mod electric;
pub mod flow;
pub mod instruments;
pub mod lamps;
pub mod machines;
pub mod mains;
pub mod meters;
pub mod native;
pub mod oil_actuators;
pub mod oil_flow;
pub mod oil_meters;
pub mod oil_regulators;
pub mod oil_supply;
pub mod oil_values;
pub mod oil_valves;
pub mod passives;
pub mod proportional;
pub mod ruler;
pub mod semiconductors;
pub mod sensors;
pub mod supply;
pub mod vacuum;
pub mod valves;

use std::collections::HashMap;
use std::sync::LazyLock;

use crate::model::SchematicItem;

/// O que se pode escrever num ajuste.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    /// Ligado ou desligado, e como começa.
    Switch(bool),
    Number {
        unit: &'static str,
        min: f64,
        max: f64,
        start: f64,
    },
    /// Uma de várias opções: a chave e o nome de cada uma, e a inicial.
    Choice {
        options: &'static [(&'static str, &'static str)],
        start: usize,
    },
    /// Um nome, com este número máximo de letras. Começa vazio.
    Text(usize),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Param {
    /// Vai para os projetos: não muda.
    pub key: &'static str,
    /// Chave do catálogo das línguas.
    pub name: &'static str,
    /// O nome na ficha, em `Docs/Component-Library-RustSimu/Fichas.md`. Vazio se o ajuste é nosso.
    pub sheet_name: &'static str,
    pub kind: Kind,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fault {
    /// Vai para os projetos: não muda.
    pub key: &'static str,
    pub name: &'static str,
    /// O nome na ficha.
    pub sheet_name: &'static str,
    /// Falhas que não podem estar ligadas ao mesmo tempo que esta.
    pub excludes: &'static [&'static str],
    /// Os ajustes da própria falha.
    pub params: &'static [Param],
}

/// O que se ajusta e o que pode falhar numa peça.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PartParams {
    /// O tipo (`8000`) ou a classe (`PVWE1`), como na `Matriz.csv`.
    pub part: &'static str,
    /// As fichas que a peça cumpre.
    pub sheets: &'static [&'static str],
    pub params: &'static [Param],
    pub faults: &'static [Fault],
}

/// Todas as peças com ajustes ou falhas declarados.
pub fn all() -> impl Iterator<Item = &'static PartParams> {
    (commands::PARTS.iter())
        .chain(electric::PARTS)
        .chain(mains::PARTS)
        .chain(passives::PARTS)
        .chain(instruments::PARTS)
        .chain(lamps::PARTS)
        .chain(machines::PARTS)
        .chain(semiconductors::PARTS)
        .chain(sensors::PARTS)
        .chain(control::PARTS)
        .chain(proportional::PARTS)
        .chain(ruler::PARTS)
        .chain(actuators::PARTS)
        .chain(native::PARTS)
        .chain(meters::PARTS)
        .chain(flow::PARTS)
        .chain(vacuum::PARTS)
        .chain(blocks::PARTS)
        .chain(supply::PARTS)
        .chain(oil_supply::PARTS)
        .chain(oil_flow::PARTS)
        .chain(oil_regulators::PARTS)
        .chain(oil_actuators::PARTS)
        .chain(oil_meters::PARTS)
        .chain(oil_valves::PARTS)
        .chain(valves::PARTS)
}

/// Os ajustes e as falhas da peça com este tipo ou classe.
pub fn of_part(part: &str) -> Option<&'static PartParams> {
    static BY_PART: LazyLock<HashMap<&str, &PartParams>> =
        LazyLock::new(|| all().map(|p| (p.part, p)).collect());
    (BY_PART.get(part).copied()).or_else(|| valves::library_part(part))
}

/// Os ajustes e as falhas de uma peça da folha.
pub fn of(item: &SchematicItem) -> Option<&'static PartParams> {
    static BY_TIPO: LazyLock<HashMap<i32, &PartParams>> = LazyLock::new(|| {
        all()
            .filter_map(|p| Some((p.part.parse().ok()?, p)))
            .collect()
    });
    match crate::symbols::pneu::classe::fluidsim_class_of(item) {
        Some(class) => of_part(&class),
        None => BY_TIPO.get(&item.tipo).copied(),
    }
}

impl PartParams {
    /// O ajuste com esta chave, da peça ou de uma das falhas dela.
    pub fn param(&self, key: &str) -> Option<&'static Param> {
        let of_faults = self.faults.iter().flat_map(|f| f.params);
        self.params.iter().chain(of_faults).find(|p| p.key == key)
    }

    pub fn fault(&self, key: &str) -> Option<&'static Fault> {
        self.faults.iter().find(|f| f.key == key)
    }
}

impl Param {
    /// O valor como se guarda, dentro da faixa. `None` se o texto não é um valor deste ajuste.
    fn read(&self, text: &str) -> Option<String> {
        let text = text.trim();
        match self.kind {
            Kind::Switch(_) => ["0", "1"].contains(&text).then(|| text.to_string()),
            Kind::Number { min, max, .. } => {
                let number: f64 = text.replace(',', ".").parse().ok()?;
                (number.is_finite()).then(|| number.clamp(min, max).to_string())
            }
            Kind::Choice { options, .. } => {
                (options.iter().any(|(key, _)| *key == text)).then(|| text.to_string())
            }
            Kind::Text(max) => Some(text.chars().take(max).collect()),
        }
    }

    /// O valor inicial, como se guarda.
    pub fn start(&self) -> String {
        match self.kind {
            Kind::Switch(on) => u8::from(on).to_string(),
            Kind::Number { start, .. } => start.to_string(),
            Kind::Choice { options, start } => options[start].0.to_string(),
            Kind::Text(_) => String::new(),
        }
    }
}

/// Os ajustes que as peças de ar já tinham antes de haver esta tabela: guardam-se com a unidade em
/// que se escreveram, e é aí que os projetos os têm.
#[derive(Clone, Copy)]
enum Stored {
    /// Nas casas dos bornes.
    Pressure,
    Flow,
    /// No valor da peça: a abertura de uma reguladora de caudal («50 %») e a pressão de um
    /// pressostato («3 bar»).
    Opening,
    Switching,
    /// Nas casas do `.cad` de um atuador com eletroválvula.
    Native(native::InCad),
    /// A tensão de saída da fonte CA/CC, também nos projetos que dizem «24VCC».
    DcVoltage,
    /// No valor de uma resistência («4,7 kΩ»).
    Ohms,
    /// A corrente nominal, no valor de um fusível («10 A»).
    Amps,
    /// As espiras do secundário, no valor de um transformador que diz as duas tensões («230/24V»).
    Ratio,
    /// No valor de uma bomba ou de um acumulador de óleo («10 l/min»).
    InValue(oil_values::InValue),
}

/// Uma reguladora de caudal com o valor vazio esteve sempre a meio.
const OPENING_UNWRITTEN: f64 = 50.0;
/// Um pressostato com o valor vazio fechou sempre com qualquer pressão (MPa).
const SWITCHING_UNWRITTEN: f64 = 0.01;

impl Stored {
    fn of(item: &SchematicItem, key: &str) -> Option<Self> {
        if let Some(stored) = native::InCad::of(item, key) {
            return Some(Self::Native(stored));
        }
        if let Some(stored) = oil_values::InValue::of(item, key) {
            return Some(Self::InValue(stored));
        }
        let class = || crate::symbols::pneu::classe::fluidsim_class_of(item);
        let is = |classes: &[&str]| class().is_some_and(|c| classes.contains(&c.as_str()));
        match key {
            "volts"
                if matches!(item.tipo, 3014 | 3018)
                    && (item.value.is_empty()
                        || with_unit(&item.value).is_some_and(|(_, unit)| {
                            matches!(unit.as_str(), "v" | "vcc" | "vdc")
                        })) =>
            {
                Some(Self::DcVoltage)
            }
            electric::TURNS_2 if written_ratio(item).is_some() => Some(Self::Ratio),
            "ohms" if item.value.is_empty() || written_ohms(&item.value).is_some() => {
                Some(Self::Ohms)
            }
            passives::RATED_AMPS
                if item.value.is_empty() || written_amps(&item.value).is_some() =>
            {
                Some(Self::Amps)
            }
            supply::PRESSURE => Some(Self::Pressure),
            supply::MAX_FLOW => Some(Self::Flow),
            air::OPENING => is(&["PVS4"]).then_some(Self::Opening),
            flow::SWITCH_PRESSURE => is(&["PSW1", "PEW"]).then_some(Self::Switching),
            _ => None,
        }
    }

    fn read(self, item: &SchematicItem) -> String {
        match self {
            Self::Ohms => {
                (written_ohms(&item.value).unwrap_or(passives::OHMS_UNWRITTEN)).to_string()
            }
            Self::Amps => {
                (written_amps(&item.value).unwrap_or(passives::AMPS_UNWRITTEN)).to_string()
            }
            Self::Ratio => {
                let read = |key| number(item, key).unwrap_or(1.0);
                let ratio = written_ratio(item).unwrap_or(1.0);
                // As duas tensões são entre fases, seja qual for a ligação.
                let step = match choice(item, mains::GROUP) {
                    Some(mains::DY11) => 3f64.sqrt().recip(),
                    Some(mains::YD11) => 3f64.sqrt(),
                    _ => 1.0,
                };
                let turns = read("turns_1") * ratio * step / read("coupling").max(0.01);
                // Cinco algarismos: 69,565 em vez de 69,56521739130434.
                let short = format!("{turns:.4e}").parse().unwrap_or(turns);
                short.to_string()
            }
            Self::DcVoltage => {
                let unwritten = if item.tipo == 3018 { 24. } else { 12. };
                with_unit(&item.value)
                    .map_or(unwritten, |(v, _)| v)
                    .to_string()
            }
            Self::Native(stored) => stored.read(item),
            Self::InValue(stored) => stored.read(),
            Self::Pressure => item.pneu_pressure_mpa().to_string(),
            Self::Flow => item.pneu_flow_lpm().to_string(),
            Self::Opening => {
                let percent = with_unit(&item.value).map(|(number, _)| number);
                percent.unwrap_or(OPENING_UNWRITTEN).to_string()
            }
            Self::Switching => {
                let mpa = with_unit(&item.value).map(|(number, unit)| match unit.as_str() {
                    "mpa" => number,
                    "psi" => number * 0.006_894_76,
                    _ => number / 10.0,
                });
                // Sem os restos da conversão.
                let mpa = mpa.unwrap_or(SWITCHING_UNWRITTEN);
                ((mpa * 1e6).round() / 1e6).to_string()
            }
        }
    }

    fn write(self, item: &mut SchematicItem, value: String) {
        let (at, unit) = match self {
            Self::Ohms => {
                item.value = value.parse().map_or(value, ohms_text);
                return;
            }
            Self::Amps => {
                item.value = format!("{value} A");
                return;
            }
            // Quem escreve as espiras já não quer a relação que o valor dizia.
            Self::Ratio => {
                item.value.clear();
                item.params.insert(electric::TURNS_2.into(), value);
                return;
            }
            Self::DcVoltage => {
                item.value = format!("{value} VCC");
                return;
            }
            Self::Native(stored) => return stored.write(item, &value),
            Self::InValue(stored) => return stored.write(item, value),
            Self::Pressure => (1, "MPa"),
            Self::Flow => (3, "l/min"),
            Self::Opening => {
                item.value = format!("{value} %");
                return;
            }
            Self::Switching => {
                item.value = format!("{value} MPa");
                return;
            }
        };
        item.pins[at] = unit.to_string();
        item.pins[at + 1] = value;
    }
}

/// Se este ajuste tem no painel as linhas próprias, com a escolha da unidade.
pub fn has_own_rows(key: &str) -> bool {
    [supply::PRESSURE, supply::MAX_FLOW].contains(&key)
}

/// Um número e a unidade que vem a seguir, em minúsculas.
fn with_unit(text: &str) -> Option<(f64, String)> {
    let text = text.trim().replace(',', ".").to_lowercase();
    let of_number = |c: char| c.is_ascii_digit() || matches!(c, '.' | '-' | '+');
    let end = text.find(|c| !of_number(c)).unwrap_or(text.len());
    let number: f64 = text[..end].parse().ok()?;
    Some((number, text[end..].trim().to_string()))
}

/// A tensão nominal escrita no valor de uma peça («12 V», «24VCC»).
pub fn written_volts(item: &SchematicItem) -> Option<f64> {
    let (volts, unit) = with_unit(&item.value)?;
    (volts > 0.0 && unit.starts_with('v')).then_some(volts)
}

/// A tensão do secundário por cada volt do primário, escrita num transformador: «230/24V».
fn written_ratio(item: &SchematicItem) -> Option<f64> {
    if !matches!(item.tipo, 3012 | 3017) {
        return None;
    }
    let (first, second) = item.value.split_once('/')?;
    let (first, _) = with_unit(first)?;
    let (second, _) = with_unit(second)?;
    let ratio = second / first;
    (ratio.is_finite() && ratio > 0.0).then_some(ratio)
}

/// Uma resistência escrita: «100», «4,7 kΩ», «4k7», «2 MΩ».
fn written_ohms(text: &str) -> Option<f64> {
    let text = text.trim().replace(',', ".");
    let text = text.trim_end_matches("ohms").trim_end_matches("ohm");
    let text = text.trim_end_matches(['Ω', 'Ω', 'R']).trim_end();
    let end = text.find(['k', 'K', 'M', 'm', 'R']);
    let (whole, rest) = text.split_at(end.unwrap_or(text.len()));
    let mut rest = rest.chars();
    let scale = match rest.next() {
        Some('k' | 'K') => 1e3,
        Some('M') => 1e6,
        Some('m') => 1e-3,
        _ => 1.0,
    };
    let after = rest.as_str().trim();
    let number: f64 = if after.is_empty() {
        whole.trim().parse().ok()?
    } else {
        after.parse::<u32>().ok()?;
        format!("{}.{after}", whole.trim()).parse().ok()?
    };
    (number > 0.0).then_some(number * scale)
}

/// A corrente nominal escrita num fusível: «10», «10A», «500 mA», «2A gG».
fn written_amps(text: &str) -> Option<f64> {
    let (number, rest) = with_unit(text)?;
    let scale = match rest.split_whitespace().next().unwrap_or_default() {
        "" | "a" => 1.0,
        "ma" => 1e-3,
        _ => return None,
    };
    (number > 0.0).then_some(number * scale)
}

/// Uma resistência com o prefixo que a deixa mais curta.
fn ohms_text(ohms: f64) -> String {
    let (number, unit) = match ohms {
        o if o >= 1e6 => (o / 1e6, "MΩ"),
        o if o >= 1e3 => (o / 1e3, "kΩ"),
        o => (o, "Ω"),
    };
    format!("{} {unit}", (number * 1e9).round() / 1e9)
}

/// Se o valor da peça é um destes ajustes, e não um texto que alguém lhe pôs.
pub fn is_in_value(item: &SchematicItem) -> bool {
    if oil_values::is_technical(item) {
        return true;
    }
    ["volts", air::OPENING, flow::SWITCH_PRESSURE]
        .iter()
        .any(|key| Stored::of(item, key).is_some())
}

/// O valor de um ajuste da peça, como se guarda. Um valor estragado num ficheiro conta como o inicial.
pub fn text(item: &SchematicItem, param: &Param) -> String {
    if let Some(stored) = Stored::of(item, param.key) {
        let written = stored.read(item);
        return param.read(&written).unwrap_or(written);
    }
    let written = item.params.get(param.key);
    (written.and_then(|v| param.read(v))).unwrap_or_else(|| param.start())
}

/// Se o ajuste `key` está ligado. Uma peça que não o tem está desligada.
pub fn is_on(item: &SchematicItem, key: &str) -> bool {
    let param = of(item).and_then(|p| p.param(key));
    param.is_some_and(|p| text(item, p) == "1")
}

/// Uma unidade como se mostra: `kg.m2` é `kg·m²`.
pub fn shown_unit(unit: &str) -> String {
    match unit {
        "deg" => "°".into(),
        "uF" => "µF".into(),
        unit => unit
            .replace('.', "·")
            .replace("m2", "m²")
            .replace("s2", "s²"),
    }
}

/// O valor de um ajuste numérico. `None` se a peça não o tem.
pub fn number(item: &SchematicItem, key: &str) -> Option<f64> {
    let param = of(item)?.param(key)?;
    text(item, param).parse().ok()
}

/// A opção escolhida num ajuste. `None` se a peça não o tem.
pub fn choice(item: &SchematicItem, key: &str) -> Option<&'static str> {
    let param = of(item)?.param(key)?;
    let Kind::Choice { options, .. } = param.kind else {
        return None;
    };
    let now = text(item, param);
    options.iter().map(|o| o.0).find(|key| *key == now)
}

/// Se a peça tem a falha `key` ligada.
pub fn has_fault(item: &SchematicItem, key: &str) -> bool {
    // A pergunta faz-se em cada passo da simulação, e quase nenhuma peça tem falhas.
    item.params.contains_key(key) && of(item).is_some_and(|p| p.fault(key).is_some())
}

/// Escreve um ajuste. O valor inicial não se guarda, e um texto que não é um valor não muda nada.
pub fn set(item: &mut SchematicItem, key: &str, value: &str) {
    let Some(param) = of(item).and_then(|p| p.param(key)) else {
        return;
    };
    let value = match value.trim() {
        "" => param.start(),
        text => match param.read(text) {
            Some(value) => value,
            None => return,
        },
    };
    if let Some(stored) = Stored::of(item, key) {
        stored.write(item, value);
    } else if value == param.start() && !oil_values::always_kept(item, key) {
        item.params.remove(key);
    } else {
        item.params.insert(key.to_string(), value);
    }
}

/// Liga ou desliga uma falha, com as que não podem estar ligadas ao mesmo tempo.
pub fn set_fault(item: &mut SchematicItem, key: &str, on: bool) {
    let Some(fault) = of(item).and_then(|p| p.fault(key)) else {
        return;
    };
    item.params.remove(key);
    if on {
        for other in fault.excludes {
            item.params.remove(*other);
        }
        item.params.insert(key.to_string(), "1".into());
    }
}

#[cfg(test)]
mod tests;
