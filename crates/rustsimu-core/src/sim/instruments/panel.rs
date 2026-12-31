//! O que a janela de um aparelho mostra por palavras: as leituras, os botões que se rodam durante a
//! simulação e a tabela que se guarda.

use super::settings;
use super::{screen, Trace};
use crate::model::instruments::Meter;
use crate::model::SchematicItem;
use crate::sim::measures::with_prefix;
use crate::symbols::params::instruments as keys;
use crate::symbols::params::{self, Kind, Param};
use crate::text::i18n::AppLanguage;

/// Abaixo desta parte do valor eficaz, uma média é zero.
const LEAST_PART: f64 = 1e-6;
/// O que não se distingue no ecrã, em divisões: dois cursores com a mesma tensão.
const LEAST_STEP: f64 = 1e-3;
/// Quanto anda o nível do disparo e a posição de um canal, em divisões, e a parte do ecrã antes do
/// disparo (%).
const LEVEL_STEP: f64 = 0.2;
const SHIFT_STEP: f64 = 0.5;
const BEFORE_STEP: f64 = 10.0;

/// Se a peça abre a janela de um aparelho.
pub fn has_window(tipo: i32) -> bool {
    matches!(tipo, 1084 | 1112..=1116 | 1119..=1121)
}

/// Uma leitura, com o canal de que é, num osciloscópio.
#[derive(Debug, Clone, PartialEq)]
pub struct Tile {
    pub name: String,
    pub value: String,
    pub channel: Option<usize>,
}

impl Tile {
    fn new(name: &str, value: String) -> Self {
        Self {
            name: name.to_string(),
            value,
            channel: None,
        }
    }

    fn of(self, channel: usize) -> Self {
        Self {
            channel: Some(channel),
            ..self
        }
    }
}

/// As leituras do aparelho. Uma que ainda não há mostra-se com um traço.
pub fn tiles(lang: AppLanguage, item: &SchematicItem, meter: &Meter) -> Vec<Tile> {
    let tile = |name: &str, value: Option<String>| {
        Tile::new(lang.tr(name), value.unwrap_or_else(|| "—".to_string()))
    };
    let power = settings::power_shown(meter);
    let factor = power.and_then(|p| p.factor()).map(|f| format!("{f:.3}"));
    let factor = || tile("Fator de potência", factor.clone());
    let powers = || {
        [
            tile("Potência ativa", power.map(|p| with_prefix(p.watts, "W"))),
            tile(
                "Potência aparente",
                power.map(|p| with_prefix(p.apparent, "VA")),
            ),
            tile(
                "Potência reativa",
                power.map(|p| with_prefix(p.reactive, "var")),
            ),
        ]
    };
    match item.tipo {
        1113 => match meter.scope.as_deref().and_then(|s| s.trace()) {
            Some(trace) => traced(lang, meter, trace),
            None => Vec::new(),
        },
        1114 => std::iter::once(factor()).chain(powers()).collect(),
        1115 | 1116 => {
            let energy = with_prefix(meter.energy.watt_hours(), "Wh");
            let last = [factor(), tile("Energia", Some(energy))];
            powers().into_iter().chain(last).collect()
        }
        1121 => vec![tile("Tempo", settings::shown(lang, item, meter))],
        _ => vec![tile("Medição", settings::shown(lang, item, meter))],
    }
}

/// O que se mede em cada canal, e quanto um está desfasado do outro.
fn traced(lang: AppLanguage, meter: &Meter, trace: &Trace) -> Vec<Tile> {
    let mut out = Vec::new();
    for k in (0..2).filter(|k| screen::is_seen(meter, trace, *k)) {
        let all = trace.measure(&trace.volts[k]);
        let none = || "—".to_string();
        let hz = all.hz.map_or_else(none, |hz| with_prefix(hz, "Hz"));
        // Uma média um milhão de vezes menor do que a onda é o resto da conta.
        let mean = match all.mean {
            mean if mean.abs() < LEAST_PART * all.effective => 0.0,
            mean => mean,
        };
        let lead = trace.lead().filter(|_| k == 1);
        let last = match lead {
            Some(lead) => ("Defasagem", format!("{lead:.1}°")),
            None => {
                let period = all.hz.map_or_else(none, |hz| with_prefix(1.0 / hz, "s"));
                ("Período", period)
            }
        };
        for (name, value) in [
            ("Pico a pico", with_prefix(all.peak_to_peak(), "V")),
            ("Valor eficaz", with_prefix(all.effective, "V")),
            ("Valor médio", with_prefix(mean, "V")),
            ("Frequência", hz),
            last,
        ] {
            out.push(Tile::new(lang.tr(name), value).of(k));
        }
    }
    out
}

/// O que os cursores leem.
pub fn cursor_tiles(
    lang: AppLanguage,
    item: &SchematicItem,
    meter: &Meter,
    at: [f64; 2],
) -> Vec<Tile> {
    let Some(read) = screen::cursors(item, meter, at) else {
        return Vec::new();
    };
    let mut out = vec![Tile::new("Δt", with_prefix(read.apart, "s"))];
    let hz = match read.apart.abs() {
        apart if apart > 0.0 => with_prefix(1.0 / apart, "Hz"),
        _ => "—".to_string(),
    };
    out.push(Tile::new("1/Δt", hz));
    for (k, volts) in read.volts.into_iter().enumerate() {
        let Some([a, b]) = volts else { continue };
        for (n, value) in [a, b].into_iter().enumerate() {
            let name = lang.format("Cursor {}", &[&(n + 1)]);
            out.push(Tile::new(&name, with_prefix(value, "V")).of(k));
        }
        let apart = match b - a {
            apart if apart.abs() < LEAST_STEP * settings::volts_per_division(item, k) => 0.0,
            apart => apart,
        };
        out.push(Tile::new("ΔV", with_prefix(apart, "V")).of(k));
    }
    out
}

/// O ajuste que se escolhe entre poucas posições: o seletor de um multímetro ou o modo de medida.
pub struct Positions {
    pub key: &'static str,
    pub options: &'static [(&'static str, &'static str)],
    pub now: usize,
}

pub fn positions(item: &SchematicItem) -> Option<Positions> {
    let key = match item.tipo {
        1084 => keys::DIAL,
        1119 | 1120 => keys::MODE,
        _ => return None,
    };
    let param = params::of(item)?.param(key)?;
    let Kind::Choice { options, .. } = param.kind else {
        return None;
    };
    let now = params::text(item, param);
    Some(Positions {
        key,
        options,
        now: options.iter().position(|o| o.0 == now)?,
    })
}

/// Um botão que se roda: o valor de agora, e se ainda anda para cada lado.
#[derive(Debug, Clone, PartialEq)]
pub struct Knob {
    pub key: &'static str,
    pub name: String,
    pub value: String,
    pub less: bool,
    pub more: bool,
}

/// Os botões de um osciloscópio. A resistência de entrada e o ritmo das amostras ficam só nas
/// propriedades.
pub fn knobs(lang: AppLanguage, item: &SchematicItem) -> Vec<Knob> {
    if item.tipo != 1113 {
        return Vec::new();
    }
    let Some(declared) = params::of(item) else {
        return Vec::new();
    };
    let shown = |p: &&Param| ![keys::INPUT, keys::RATE].contains(&p.key);
    (declared.params.iter().filter(shown))
        .map(|param| Knob {
            key: param.key,
            name: lang.tr(param.name).to_string(),
            value: written(lang, item, param),
            less: turned(item, param.key, false).is_some(),
            more: turned(item, param.key, true).is_some(),
        })
        .collect()
}

fn written(lang: AppLanguage, item: &SchematicItem, param: &Param) -> String {
    let text = params::text(item, param);
    match param.kind {
        Kind::Switch(_) => {
            let key = if text == "1" { "Ligado" } else { "Desligado" };
            lang.tr(key).to_string()
        }
        Kind::Choice { options, .. } => {
            let now = options.iter().find(|o| o.0 == text);
            now.map_or(text, |o| lang.tr(o.1).to_string())
        }
        Kind::Number { unit: "V", .. } => with_prefix(text.parse().unwrap_or_default(), "V"),
        Kind::Number { unit, .. } => format!("{text} {unit}"),
        Kind::Text(_) => text,
    }
}

/// O valor com o botão rodado uma posição. Vazio se já está no fim.
pub fn turned(item: &SchematicItem, key: &str, up: bool) -> Option<String> {
    let param = params::of(item)?.param(key)?;
    let text = params::text(item, param);
    match param.kind {
        Kind::Switch(_) => {
            let on = text == "1";
            (on != up).then(|| u8::from(up).to_string())
        }
        Kind::Choice { options, .. } => {
            let now = options.iter().position(|o| o.0 == text)?;
            let next = if up { now + 1 } else { now.checked_sub(1)? };
            options.get(next).map(|o| o.0.to_string())
        }
        Kind::Text(_) => None,
        Kind::Number { min, max, .. } => {
            let now: f64 = text.parse().ok()?;
            let step = match key {
                keys::LEVEL => {
                    let channel = usize::from(params::choice(item, keys::TRIGGER) == Some("2"));
                    LEVEL_STEP * settings::volts_per_division(item, channel)
                }
                keys::BEFORE => BEFORE_STEP,
                _ => SHIFT_STEP,
            };
            // Contado em passos, para o zero voltar a ser zero.
            let steps = (now / step).round() + if up { 1.0 } else { -1.0 };
            let next = rounded(steps * step).clamp(min, max);
            (next != now).then(|| next.to_string())
        }
    }
}

/// Nove algarismos: sem o resto das contas.
fn rounded(value: f64) -> f64 {
    format!("{value:.8e}").parse().unwrap_or(value)
}

/// O que está no ecrã, em CSV: `;` e a vírgula decimal da língua, como as tabelas do projeto.
/// Vazio se ainda não há nada.
pub fn csv(lang: AppLanguage, item: &SchematicItem, meter: &Meter, seconds: f64) -> Option<String> {
    let number = |value: f64| {
        let text = rounded(value).to_string();
        match lang {
            AppLanguage::En => text,
            _ => text.replace('.', ","),
        }
    };
    let row = |values: &[f64]| {
        let cells: Vec<String> = values.iter().map(|v| number(*v)).collect();
        cells.join(";")
    };
    let mut lines = Vec::new();
    if item.tipo == 1113 {
        let trace = meter.scope.as_deref()?.trace()?;
        let channel = |k: usize| format!("{} (V)", lang.format("Canal {}", &[&k]));
        lines.push(format!("t (s);{};{}", channel(1), channel(2)));
        let both = trace.volts[0].iter().zip(&trace.volts[1]);
        lines.extend((both.enumerate()).map(|(i, (a, b))| row(&[trace.seconds(i), *a, *b])));
    } else {
        let points = meter.history.last(seconds);
        if points.is_empty() {
            return None;
        }
        let head = match settings::unit(item) {
            "" => lang.tr("Fator de potência").to_string(),
            unit => format!("{} ({unit})", lang.tr("Medição")),
        };
        lines.push(format!("t (s);{head}"));
        lines.extend(points.iter().map(|p| row(&[p.0, p.1])));
    }
    // Com a marca UTF-8, uma folha de cálculo acerta nos acentos.
    Some(format!("\u{feff}{}\r\n", lines.join("\r\n")))
}
