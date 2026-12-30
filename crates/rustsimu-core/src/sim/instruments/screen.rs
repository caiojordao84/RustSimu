//! O ecrã de um aparelho: as curvas, já na medida do sítio onde se desenham, e o que os cursores
//! leem nelas.

use super::settings;
use super::{Coupling, Trace};
use crate::model::instruments::Meter;
use crate::model::SchematicItem;
use crate::sim::measures::with_prefix;
use crate::sim::solver::meters;
use crate::symbols::params::instruments as keys;
use crate::symbols::params::number;
use std::fmt::Write;

/// As divisões do ecrã de um osciloscópio, na largura e na altura.
pub const DIVISIONS: (usize, usize) = (10, 8);
/// Até onde se desenha uma curva que sai do ecrã, em alturas dele.
const BEYOND: f64 = 1.0;
/// O espaço livre por cima e por baixo de um gráfico, em partes da distância entre os extremos.
const MARGIN: f64 = 0.1;
/// Uma curva com menos do que isto entre os extremos é uma reta, em partes do valor dela.
const FLAT: f64 = 1e-3;

/// A medida do sítio onde se desenha.
pub type Size = (f64, f64);

/// Um gráfico do que o aparelho mostrou nos últimos segundos.
#[derive(Debug, Clone, PartialEq)]
pub struct Chart {
    pub curve: String,
    /// O que valem o cimo e o fundo.
    pub top: f64,
    pub bottom: f64,
    /// A altura do zero, se estiver à vista.
    pub zero: Option<f64>,
    pub least: f64,
    pub most: f64,
    pub mean: f64,
}

/// O gráfico dos últimos `seconds`. Vazio enquanto não há duas medições.
pub fn chart(meter: &Meter, seconds: f64, (width, height): Size) -> Option<Chart> {
    let points = meter.history.last(seconds);
    if points.len() < 2 {
        return None;
    }
    let each = points.iter().map(|p| p.1);
    let least = each.clone().fold(f64::INFINITY, f64::min);
    let most = each.fold(f64::NEG_INFINITY, f64::max);
    let size = least.abs().max(most.abs());
    let margin = match most - least {
        span if span > FLAT * size => MARGIN * span,
        _ if size > 0.0 => MARGIN * size,
        _ => 1.0,
    };
    let (top, bottom) = (most + margin, least - margin);
    let y = |value: f64| (top - value) / (top - bottom) * height;
    let at = |&(t, value): &(f64, f64)| ((1.0 + t / seconds) * width, y(value));
    // Cada valor vale desde a medição anterior até à dele.
    let span = points[points.len() - 1].0 - points[0].0;
    let area: f64 = (points.windows(2))
        .map(|two| (two[1].0 - two[0].0) * two[1].1)
        .sum();
    Some(Chart {
        curve: path(points.iter().map(at)),
        top,
        bottom,
        zero: (bottom..=top).contains(&0.0).then(|| y(0.0)),
        least,
        most,
        mean: if span > 0.0 { area / span } else { points[0].1 },
    })
}

/// O ecrã de um osciloscópio.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Screen {
    /// A curva de cada canal. Vazia num canal sem sinal.
    pub curves: [String; 2],
    /// A altura do zero de cada canal.
    pub zeros: [f64; 2],
    /// A altura do nível do disparo, no canal dele.
    pub level: f64,
    /// Onde está o instante do disparo, na largura.
    pub fired: Option<f64>,
}

/// Um canal só se mostra com sinal, ou com a entrada ligada à referência para se ver o zero.
pub fn is_seen(meter: &Meter, trace: &Trace, channel: usize) -> bool {
    let grounded = (meter.scope.as_deref())
        .is_some_and(|scope| scope.channels[channel].coupling == Coupling::Ground);
    grounded || trace.volts[channel].iter().any(|v| *v != 0.0)
}

/// O que um osciloscópio desenha com os ajustes dele.
pub fn screen(item: &SchematicItem, meter: &Meter, (width, height): Size) -> Option<Screen> {
    let scope = meter.scope.as_deref()?;
    let trace = scope.trace()?;
    let seconds = meters::screen(item);
    let y = |channel: usize, volts: f64| {
        let shift = number(item, keys::SHIFT[channel]).unwrap_or_default();
        let up = volts / settings::volts_per_division(item, channel) + shift;
        let part = 0.5 - up / DIVISIONS.1 as f64;
        part.clamp(-BEYOND, 1.0 + BEYOND) * height
    };
    let curve = |channel: usize| {
        if !is_seen(meter, trace, channel) {
            return String::new();
        }
        let part = trace.step / seconds * width;
        let values = trace.volts[channel].iter().enumerate();
        path(thinned(
            values.map(|(i, v)| (i as f64 * part, y(channel, *v))),
        ))
    };
    Some(Screen {
        curves: [0, 1].map(curve),
        zeros: [0, 1].map(|k| y(k, 0.0)),
        level: y(scope.trigger.channel, scope.trigger.level),
        fired: (trace.triggered).then_some(-trace.start / seconds * width),
    })
}

/// O que os dois cursores leem: `at` em partes da largura do ecrã.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Cursors {
    /// O tempo entre eles (s).
    pub apart: f64,
    /// A tensão de cada canal em cada cursor. Vazia num canal sem sinal.
    pub volts: [Option<[f64; 2]>; 2],
}

pub fn cursors(item: &SchematicItem, meter: &Meter, at: [f64; 2]) -> Option<Cursors> {
    let trace = meter.scope.as_deref()?.trace()?;
    let seconds = meters::screen(item);
    let times = at.map(|part| trace.start + part.clamp(0.0, 1.0) * seconds);
    let read = |channel: usize| {
        if !is_seen(meter, trace, channel) {
            return None;
        }
        Some([trace.at(channel, times[0])?, trace.at(channel, times[1])?])
    };
    Some(Cursors {
        apart: times[1] - times[0],
        volts: [0, 1].map(read),
    })
}

/// A escala de um canal ou do tempo: «5 V/div».
pub fn per_division(value: f64, unit: &str) -> String {
    format!("{}/div", with_prefix(value, unit))
}

/// Com várias amostras em cada píxel, ficam a primeira, a menor, a maior e a última: os picos
/// não se perdem.
fn thinned(points: impl Iterator<Item = (f64, f64)>) -> Vec<(f64, f64)> {
    let all: Vec<(f64, f64)> = points.collect();
    let mut out = Vec::new();
    for same in all.chunk_by(|a, b| a.0.floor() == b.0.floor()) {
        if same.len() <= 4 {
            out.extend_from_slice(same);
            continue;
        }
        let by = |a: &usize, b: &usize| same[*a].1.total_cmp(&same[*b].1);
        let least = (0..same.len()).min_by(by).unwrap_or(0);
        let most = (0..same.len()).max_by(by).unwrap_or(0);
        let mut kept = [0, least, most, same.len() - 1];
        kept.sort_unstable();
        out.extend(kept.map(|i| same[i]));
    }
    out
}

/// Uma linha por estes pontos, como o Slint e o SVG a escrevem.
fn path(points: impl IntoIterator<Item = (f64, f64)>) -> String {
    let mut out = String::new();
    for (i, (x, y)) in points.into_iter().enumerate() {
        let step = if i == 0 { 'M' } else { 'L' };
        let _ = write!(out, "{step}{x:.1} {y:.1} ");
    }
    out
}
