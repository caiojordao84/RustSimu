//! Quanto vale cada resistência: a tolerância, a temperatura, a luz, o cursor e o elo de um fusível.

use super::Element;
use crate::model::{ItemSimState, SchematicItem};
use crate::sim::rules::{protective_device_poles, regulated};
use crate::sim::solver::grid::chips::Kind;
use crate::sim::solver::paths::open_poles;
use crate::sim::solver::values::{LightOhms, Thermistor, Varistor};
use crate::symbols::config::fused_poles;
use crate::symbols::params::passives as keys;
use crate::symbols::params::{choice, has_fault, number};

/// A temperatura a que uma resistência tem o valor escrito (°C).
const NOMINAL_CELSIUS: f64 = 20.0;
/// A menor parte do valor a que um coeficiente de temperatura a pode levar.
const LEAST_PART: f64 = 1e-3;
/// A corrente a que se escreve a tensão de um varístor (A).
const KNEE_AMPS: f64 = 1e-3;
/// A lei logarítmica: a meio do curso, o cursor tem 10 % da resistência.
const STEEPNESS: f64 = 81.0;

/// Uma resistência (Ω), com a tolerância e a temperatura.
pub(super) fn resistance(item: &SchematicItem) -> Option<f64> {
    let ohms = number(item, "ohms")?;
    let part = number(item, keys::TOLERANCE).unwrap_or(0.0) / 100.0;
    let off = match choice(item, keys::DEVIATION) {
        Some(keys::LOWEST) => -part,
        Some(keys::HIGHEST) => part,
        _ => 0.0,
    };
    let degrees = number(item, "celsius").unwrap_or(NOMINAL_CELSIUS) - NOMINAL_CELSIUS;
    let warm = 1.0 + number(item, keys::DRIFT).unwrap_or(0.0) / 1e6 * degrees;
    Some(ohms * (1.0 + off) * warm.max(LEAST_PART))
}

/// Um LDR, com a lâmpada dele ou sem ela.
pub(in crate::sim::solver::grid) fn light_ohms(item: &SchematicItem) -> Option<LightOhms> {
    Some(LightOhms {
        dark: number(item, "dark_ohms")?,
        bright: number(item, "bright")?,
        exponent: number(item, "light_law")?,
    })
}

/// As duas metades da pista `i` de um potenciómetro (Ω): do primeiro borne ao cursor, e do cursor ao
/// último. Vazio se a peça não tem essa pista.
pub(super) fn halves(item: &SchematicItem, state: &ItemSimState, i: usize) -> Option<[f64; 2]> {
    let (track, guard) = keys::TRACKS[i];
    let ohms = match has_fault(item, "changed") {
        true if number(item, track).is_some() => number(item, "fault_ohms")?,
        _ => number(item, track)? * 1e3,
    };
    // Com o cursor avariado, mexer no eixo já não faz nada.
    let position = match has_fault(item, keys::WRONG_POSITION) {
        true => number(item, "fault_position"),
        false => regulated::now(item, state),
    };
    let position = position? / 100.0;
    let log = |x: f64| (STEEPNESS.powf(x) - 1.0) / (STEEPNESS - 1.0);
    let below = match choice(item, keys::TAPER) {
        Some(keys::LOGARITHMIC) => log(position),
        Some(keys::REVERSE_LOG) => 1.0 - log(1.0 - position),
        _ => position,
    };
    let least = number(item, guard)?;
    Some([1.0 - below, below].map(|part| (ohms * part).max(least)))
}

/// Os elos inteiros de um fusível, cada um uma resistência pequena.
pub(super) fn links(item: &SchematicItem, state: &ItemSimState) -> Vec<((usize, usize), Element)> {
    let poor = has_fault(item, keys::POOR_CONTACT);
    let Some(ohms) = number(item, if poor { "fault_ohms" } else { "link_ohms" }) else {
        return Vec::new();
    };
    let open = open_poles(item, state);
    let poles = protective_device_poles(item.tipo).iter();
    (poles.take(fused_poles(item.tipo)).enumerate())
        .filter(|(pole, _)| open & 1 << pole == 0)
        .map(|(_, &ends)| (ends, Element::Resistor(ohms)))
        .collect()
}

/// Um termístor ou um varístor.
pub(in crate::sim::solver::grid) fn kind(
    item: &SchematicItem,
    state: &ItemSimState,
) -> Option<Kind> {
    let read = |key| number(item, key);
    let points: Vec<(f64, f64)> = match item.tipo {
        1105 => (keys::NTC_POINTS.iter())
            .map(|&(key, celsius)| Some((celsius, read(key)?)))
            .collect::<Option<_>>()?,
        1106 => (keys::PTC_POINTS.iter())
            .map(|&(celsius, ohms)| Some((read(celsius)?, read(ohms)?)))
            .collect::<Option<_>>()?,
        _ => {
            return Some(Kind::Varistor(Varistor {
                volts: read("knee")?,
                amps: KNEE_AMPS,
                exponent: read("exponent")?,
            }))
        }
    };
    let part = Thermistor::new(
        &points,
        regulated::now(item, state)?,
        read("seconds")?,
        read("loss")?,
    )?;
    Some(Kind::Thermistor(part))
}
