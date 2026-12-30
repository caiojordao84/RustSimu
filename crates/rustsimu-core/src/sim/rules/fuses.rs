//! Quanto tempo um fusível aguenta uma corrente, e quando funde.

use crate::model::{SchematicItem, SimState};
use crate::symbols::config::fused_poles;
use crate::symbols::params::number;
use crate::symbols::params::passives::{HOUR_MULTIPLE, RATED_AMPS, SECONDS_AT_TEN};

const HOUR: f64 = 3600.0;
/// Sem corrente que o funda, o elo arrefece 63 % neste tempo (s).
const COOLING: f64 = 60.0;

/// O tempo até fundir com uma corrente constante (s). Vazio se nunca funde.
///
/// Os dois pontos da ficha, o de uma hora e o de dez vezes a corrente nominal, dão uma reta em
/// escala logarítmica. Para lá do segundo, o calor já não tem tempo de sair e o que conta é I²t.
pub fn melting_seconds(item: &SchematicItem, amps: f64) -> Option<f64> {
    let read = |key| number(item, key);
    let (ten, hour) = (read(SECONDS_AT_TEN)?, read(HOUR_MULTIPLE)?);
    let times = amps.abs() / read(RATED_AMPS)?;
    if times.is_nan() || times < hour {
        return None;
    }
    let steep = (HOUR / ten).ln() / (10.0 / hour).ln();
    let power = if times > 10.0 { 2.0 } else { steep };
    Some(ten * (10.0 / times).powf(power))
}

/// Que parte da vida do elo está gasta ao fim de `seconds` com esta corrente. Funde quando chega a 1.
pub fn spent(item: &SchematicItem, amps: f64, start: f64, seconds: f64) -> f64 {
    match melting_seconds(item, amps) {
        Some(whole) => (start + seconds / whole).min(1.0),
        None => start * (-seconds / COOLING).exp(),
    }
}

/// Os polos que a corrente já fundiu, um bit por fase.
pub(super) fn melted(item: &SchematicItem, sim: &SimState) -> u8 {
    let done = |pole: usize| {
        let spent = sim.electric.stored.get(&(item.id, pole as u8));
        spent.is_some_and(|&spent| spent >= 1.0)
    };
    (0..fused_poles(item.tipo))
        .filter(|&pole| done(pole))
        .fold(0, |mask, pole| mask | 1 << pole)
}
