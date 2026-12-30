//! O que os ajustes de cada aparelho pedem, e o que ele mostra no visor.

use super::{Channel, Coupling, Edge, Mode, Power, Scope, Shown, Sweep, Trigger};
use crate::model::instruments::{Meter, Phase};
use crate::model::{SchematicItem, SimState};
use crate::sim::measures::{capacity, with_prefix};
use crate::sim::solver::meters;
use crate::symbols::params::instruments as keys;
use crate::symbols::params::{choice, is_on, number};
use crate::text::i18n::AppLanguage;

/// O intervalo de medida de um multímetro (s).
pub const INTERVAL: f64 = 0.1;
/// As amostras em cada ecrã, se o ritmo não estiver escolhido, e as que já são de mais.
const PER_SCREEN: f64 = 1000.0;
const MOST_SAMPLES: f64 = 20_000.0;
/// Referências a partir desta diferença não podem estar ligadas uma à outra (V).
const SAME: f64 = 1e-3;

/// O que um voltímetro, um amperímetro ou um multímetro mede.
pub fn mode(item: &SchematicItem) -> Mode {
    if item.tipo == 1084 {
        return match choice(item, keys::DIAL) {
            Some(keys::DC_VOLTS) => Mode::Mean,
            Some(keys::AC_VOLTS) => Mode::Alternating,
            _ => Mode::Auto,
        };
    }
    match choice(item, keys::MODE) {
        Some(keys::INSTANT) => Mode::Instant,
        Some(keys::ALTERNATING) => Mode::Alternating,
        Some(keys::EFFECTIVE) => Mode::Effective,
        Some(keys::MEAN) => Mode::Mean,
        _ => Mode::Auto,
    }
}

fn scale(item: &SchematicItem, key: &str) -> f64 {
    let written = choice(item, key).and_then(|text| text.parse().ok());
    written.unwrap_or(1.0)
}

/// Os volts por divisão de um canal.
pub fn volts_per_division(item: &SchematicItem, channel: usize) -> f64 {
    scale(item, keys::VOLTS_DIV[channel])
}

/// O osciloscópio que os ajustes pedem, ainda sem amostras.
pub fn scope(item: &SchematicItem) -> Scope {
    let channels = [0, 1].map(|k| Channel {
        coupling: match choice(item, keys::COUPLING[k]) {
            Some(keys::ALTERNATING) => Coupling::Alternating,
            Some(keys::GROUND) => Coupling::Ground,
            _ => Coupling::Direct,
        },
        probe: scale(item, keys::TIP[k]),
    });
    let trigger = Trigger {
        channel: usize::from(choice(item, keys::TRIGGER) == Some("2")),
        level: number(item, keys::LEVEL).unwrap_or_default(),
        edge: match choice(item, keys::SLOPE) {
            Some(keys::FALLING) => Edge::Falling,
            _ => Edge::Rising,
        },
        sweep: match choice(item, keys::SWEEP) {
            Some(keys::NORMAL) => Sweep::Normal,
            Some(keys::SINGLE) => Sweep::Single,
            _ => Sweep::Auto,
        },
        before: number(item, keys::BEFORE).unwrap_or(50.0) / 100.0,
    };
    let seconds = meters::screen(item);
    let rate = (number(item, keys::RATE).filter(|rate| *rate > 0.0))
        .unwrap_or(PER_SCREEN / seconds)
        .min(MOST_SAMPLES / seconds);
    Scope::new(channels, trigger, seconds, rate)
}

/// Com a massa comum pedida, se as duas referências estão em pontos com tensões diferentes.
pub(super) fn grounds_differ(item: &SchematicItem, sim: &SimState) -> bool {
    is_on(item, keys::COMMON) && between(item, sim, (2, 3)).is_some_and(|v| v.abs() > SAME)
}

fn between(item: &SchematicItem, sim: &SimState, (a, b): (usize, usize)) -> Option<f64> {
    let network = sim.network_cache.as_ref()?;
    let pins = crate::symbols::symbol_of(item)?.world_pins(item);
    let node = |k: usize| {
        pins.get(k)
            .and_then(|(_, _, (x, y))| network.node_at(*x, *y))
    };
    Some(sim.electric.between(node(a)?, node(b)?)?.shown())
}

/// A tensão entre as pontas de um aparelho de ensaio, com ele como está (V).
pub(super) fn between_tips(item: &SchematicItem, sim: &SimState) -> Option<f64> {
    between(item, sim, meters::test_ends(item))
}

/// O valor que vai para o gráfico.
pub fn main_value(item: &SchematicItem, meter: &Meter) -> Option<f64> {
    let first = || meter.gauges.first()?.shown();
    match item.tipo {
        1114 => power_shown(meter)?.factor(),
        1084 | 1112 if tests(item) => match meter.ohms.shown? {
            Shown::Value(value) => Some(value),
            _ => None,
        },
        1084 | 1115 | 1116 | 1119 | 1120 => first(),
        _ => None,
    }
}

fn tests(item: &SchematicItem) -> bool {
    item.tipo == 1112
        || matches!(
            choice(item, keys::DIAL),
            Some(keys::OHMS | keys::DIODE | keys::CONTINUITY | keys::FARADS)
        )
}

/// As potências de um wattímetro no último intervalo.
pub fn power_shown(meter: &Meter) -> Option<Power> {
    let [watts, apparent, reactive] = [0, 1, 2].map(|k| meter.gauges.get(k)?.shown());
    Some(Power {
        watts: watts?,
        apparent: apparent?,
        reactive: reactive?,
    })
}

/// A unidade do valor que vai para o gráfico.
pub fn unit(item: &SchematicItem) -> &'static str {
    match item.tipo {
        1115 | 1116 => "W",
        1119 => "V",
        1120 => "A",
        1112 => "Ω",
        1084 => match choice(item, keys::DIAL) {
            Some(keys::DC_VOLTS | keys::AC_VOLTS | keys::DIODE) => "V",
            Some(keys::OHMS | keys::CONTINUITY) => "Ω",
            Some(keys::FARADS) => "F",
            _ => "A",
        },
        _ => "",
    }
}

/// Um valor na unidade do aparelho.
pub fn written(item: &SchematicItem, value: f64) -> String {
    match unit(item) {
        "F" => capacity(value),
        "" => format!("{value:.3}"),
        unit => with_prefix(value, unit),
    }
}

/// O que o visor mostra. Vazio se ainda não mediu, ou desligado.
pub fn display(lang: AppLanguage, item: &SchematicItem, sim: &SimState) -> Option<String> {
    shown(lang, item, sim.meters.get(&item.id)?)
}

pub(super) fn shown(lang: AppLanguage, item: &SchematicItem, meter: &Meter) -> Option<String> {
    let gauge = || {
        let gauge = meter.gauges.first()?;
        let kind = match gauge.mode {
            Mode::Instant => "inst.",
            Mode::Mean => "CC",
            Mode::Alternating => "CA",
            Mode::Effective => "ef.",
            Mode::Auto if gauge.is_direct() => "CC",
            Mode::Auto => "ef.",
        };
        Some(format!(
            "{} {}",
            written(item, gauge.shown()?),
            lang.tr(kind)
        ))
    };
    match item.tipo {
        1084 if choice(item, keys::DIAL) == Some(keys::OFF) => None,
        1084 | 1112 if tests(item) => tested(lang, item, meter),
        1084 | 1119 | 1120 => gauge(),
        1114 => Some(match power_shown(meter)?.factor() {
            Some(factor) => format!("cos φ {factor:.3}"),
            None => "cos φ —".to_string(),
        }),
        1115 | 1116 => Some(with_prefix(power_shown(meter)?.watts, "W")),
        1121 => Some(clock(meter.watch.seconds)),
        _ => None,
    }
}

/// O que o painel da simulação diz de um aparelho: o visor e o que ele também mediu.
pub fn reading(lang: AppLanguage, item: &SchematicItem, sim: &SimState) -> Option<String> {
    let meter = sim.meters.get(&item.id)?;
    let shown = display(lang, item, sim);
    match item.tipo {
        1115 | 1116 => {
            let power = power_shown(meter)?;
            let mut parts = vec![shown?];
            parts.push(with_prefix(power.apparent, "VA"));
            parts.push(with_prefix(power.reactive, "var"));
            parts.extend(power.factor().map(|factor| format!("cos φ {factor:.3}")));
            parts.push(with_prefix(meter.energy.watt_hours(), "Wh"));
            Some(parts.join(" · "))
        }
        1113 => {
            let scope = meter.scope.as_deref()?;
            if scope.is_waiting() {
                return Some(lang.tr("à espera do disparo").to_string());
            }
            let trace = scope.trace()?;
            let channel = |k: usize| {
                let all = trace.measure(&trace.volts[k]);
                let volts = with_prefix(all.peak_to_peak(), "Vpp");
                let hz = all
                    .hz
                    .map_or(String::new(), |hz| format!(" {}", with_prefix(hz, "Hz")));
                (all.most != 0.0 || all.least != 0.0).then(|| format!("CH{} {volts}{hz}", k + 1))
            };
            let both: Vec<_> = [0, 1].into_iter().filter_map(channel).collect();
            (!both.is_empty()).then(|| both.join(" · "))
        }
        _ => shown,
    }
}

/// O tempo de um cronómetro, com centésimos.
pub fn clock(seconds: f64) -> String {
    let hundredths = (seconds * 100.0).round() as u64;
    let (minutes, rest) = (hundredths / 6000, hundredths % 6000);
    format!("{minutes:02}:{:02}.{:02}", rest / 100, rest % 100)
}

fn tested(lang: AppLanguage, item: &SchematicItem, meter: &Meter) -> Option<String> {
    Some(match meter.ohms.shown? {
        Shown::Over => "OL".to_string(),
        Shown::Live => lang.tr("circuito com tensão").to_string(),
        Shown::Value(value) if choice(item, keys::DIAL) == Some(keys::DIODE) => {
            format!("{value:.3} V")
        }
        Shown::Value(value) => {
            let text = written(item, value);
            match meter.ohms.continuity.sounds {
                true => format!("{text} · {}", lang.tr("som")),
                false => text,
            }
        }
    })
}

/// O que está mal na medição.
pub fn warning(lang: AppLanguage, item: &SchematicItem, sim: &SimState) -> Option<String> {
    let meter = sim.meters.get(&item.id)?;
    let amps = |a: u8, b: u8| {
        let pole = sim.electric.poles.get(&(item.id, a, b));
        pole.map_or(0.0, |r| r.shown_amps().abs())
    };
    let blown = sim.get(item.id).blown_poles;
    let fuse =
        |k: usize| blown & 1 << k != 0 || crate::symbols::params::has_fault(item, keys::BLOWN[k]);
    let key = match item.tipo {
        1120 if amps(0, 1) > number(item, keys::MOST_AMPS)? => "corrente acima da máxima",
        1084 => match choice(item, keys::DIAL) {
            Some(keys::MILLIAMPS) if fuse(0) => "fusível queimado",
            Some(keys::AMPS) if fuse(1) => "fusível queimado",
            Some(keys::FARADS) if meter.ohms.other_path => "há outro caminho em paralelo",
            _ => return None,
        },
        1113 => {
            let scope = meter.scope.as_deref()?;
            let undersampled = |t: &super::Trace| t.undersampled.contains(&true);
            if scope.grounds_differ {
                "as referências têm tensões diferentes"
            } else if scope.too_fast {
                "sinal rápido demais para esta base de tempo"
            } else if scope.trace().is_some_and(undersampled) {
                "poucas amostras para este sinal"
            } else {
                return None;
            }
        }
        _ => return None,
    };
    Some(lang.tr(key).to_string())
}

/// Se um ohmímetro está a fazer passar a corrente dele.
pub fn is_testing(meter: &Meter) -> bool {
    meter.ohms.phase == Phase::Test
}
