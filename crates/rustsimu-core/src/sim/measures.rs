//! O que se lê da rede elétrica: a tensão, a corrente e a potência de cada peça.

pub mod control;
pub mod machines;
pub mod proportional;
pub mod sensors;

use crate::model::network::BranchReading;
use crate::model::{SchematicItem, SimState};
use crate::sim::instruments::is_instrument;
use crate::sim::rules::regulated;
use crate::sim::solver::HEAT_PART;
use crate::symbols::params::{number, passives::RATED_AMPS, semiconductors::MAX_WATTS};
use crate::symbols::TEST_BENCH;
use crate::text::i18n::AppLanguage;
use std::f64::consts::SQRT_2;

/// Abaixo disto é zero, e não o resto de uma conta.
const NOTHING: f64 = 1e-9;
/// O mesmo para a potência, em relação à tensão vezes a corrente.
const LEAST_PART: f64 = 1e-6;

/// Uma capacidade, a partir de um picofarad.
pub fn capacity(farads: f64) -> String {
    let text = with_prefix(farads * 1e6, "");
    match farads.abs() {
        small if small < 1e-9 => with_prefix(farads * 1e12, "pF"),
        small if small < 0.999_95e-6 => with_prefix(farads * 1e9, "nF"),
        small if small < 0.999_95e-3 => format!("{}µF", text),
        _ => with_prefix(farads, "F"),
    }
}

/// Um valor com o prefixo que o deixa entre 1 e 1000, com quatro algarismos.
pub fn with_prefix(value: f64, unit: &str) -> String {
    if value.abs() < NOTHING {
        return format!("0 {unit}");
    }
    let prefixes = [(1e6, "M"), (1e3, "k"), (1.0, ""), (1e-3, "m"), (1e-6, "µ")];
    // 999,96 mA lê-se 1 A.
    let fits = |(scale, _): &&(f64, &str)| value.abs() / scale >= 0.999_95;
    let (scale, prefix) = prefixes.iter().find(fits).unwrap_or(&(1e-9, "n"));
    let scaled = value / scale;
    let decimals = 3 - (scaled.abs() * 1.000_05).log10().floor().clamp(0.0, 3.0) as usize;
    let text = format!("{scaled:.decimals$}");
    let text = match text.contains('.') {
        true => text.trim_end_matches('0').trim_end_matches('.'),
        false => &text,
    };
    format!("{text} {prefix}{unit}")
}

fn all_of(reading: &BranchReading) -> String {
    let (volts, amps, watts) = (reading.shown_volts(), reading.shown_amps(), reading.watts());
    // Um condensador não gasta: o que sobra é o resto da conta de um período.
    let spent = watts.abs() > LEAST_PART * (volts * amps).abs();
    let watts = with_prefix(if spent { watts } else { 0.0 }, "W");
    let (volts, amps) = (with_prefix(volts, "V"), with_prefix(amps, "A"));
    format!("{volts} · {amps} · {watts}")
}

/// O que se mede numa resistência ou numa carga: o polo com mais corrente. Num transístor ou num
/// optoacoplador, o caminho principal. Sem tensão, nada.
pub fn load_reading(item: &SchematicItem, sim: &SimState) -> Option<String> {
    let poles = sim.electric.branches.get(&item.id)?;
    let most = |a: &&BranchReading, b: &&BranchReading| {
        (a.shown_amps().abs()).total_cmp(&b.shown_amps().abs())
    };
    let pole = match item.tipo {
        1085 | 1086 | 1091..=1104 | 1109 => poles.first()?,
        // Um aparelho mostra o que mede, e não o que gasta.
        tipo if is_instrument(tipo) => return None,
        // O fio de um fusível só se nota quando a corrente é de mais: ver `passive_state`.
        5000..=5009 => return None,
        3013 => return output(poles),
        1006 | 1007 | 1013..=1017 => return machines::reading(item, sim),
        1110 | 1111 => return tracks(poles),
        _ => poles.iter().max_by(most)?,
    };
    // Uma fonte de corrente e um operacional mostram a que dão, e não a que lhes entra.
    if matches!(item.tipo, 1083 | 1103 | 1104) {
        let amps = pole.amps.scaled(-1.0);
        return Some(all_of(&BranchReading { amps, ..*pole }));
    }
    (pole.shown_volts().abs() > NOTHING).then(|| all_of(pole))
}

/// O que uma ponte retificadora dá: o valor médio da tensão e da corrente, pelos díodos 1, 2 e 3.
fn output(diodes: &[BranchReading]) -> Option<String> {
    let &[first, second, third, _] = diodes else {
        return None;
    };
    let volts = -(first.volts.dc + third.volts.dc);
    let amps = first.amps.dc + second.amps.dc;
    let shown = volts.abs() > NOTHING;
    shown.then(|| format!("{} · {}", with_prefix(volts, "V"), with_prefix(amps, "A")))
}

/// A tensão que o cursor dá em cada pista, até ao último borne. Só com o primeiro borne e o cursor
/// ligados, é a da parte que trabalha.
fn tracks(poles: &[BranchReading]) -> Option<String> {
    let shown = poles.as_chunks::<2>().0.iter().filter_map(|halves| {
        let idle = |half: &BranchReading| half.shown_amps().abs() < NOTHING;
        let half = &halves[usize::from(!idle(&halves[1]) || idle(&halves[0]))];
        let on = halves.iter().any(|h| h.shown_volts().abs() > NOTHING);
        on.then(|| with_prefix(half.shown_volts(), "V"))
    });
    let shown: Vec<_> = shown.collect();
    (!shown.is_empty()).then(|| shown.join(" · "))
}

/// A que temperatura está um termístor, com quanta luz está um LDR, ou onde está o cursor de um
/// potenciómetro.
pub fn passive_state(item: &SchematicItem, sim: &SimState) -> Option<String> {
    let now = regulated::now(item, &sim.get(item.id))?;
    match item.tipo {
        1105 | 1106 => {
            let rise = sim.electric.stored.get(&(item.id, HEAT_PART));
            Some(format!("{:.0} °C", now + rise.copied().unwrap_or(0.0)))
        }
        1108 | 1110 | 1111 => Some(format!("{now:.0} %")),
        1117 => Some(with_prefix(now, "N")),
        1118 => Some(format!("{now:.0} 1/min")),
        _ => None,
    }
}

/// Um condensador polarizado ao contrário aguenta um volt; daí para cima, estraga-se.
const REVERSE_VOLTS: f64 = 1.0;

/// O que está mal num condensador: a polaridade ou a tensão.
pub fn capacitor_warning(
    lang: AppLanguage,
    item: &SchematicItem,
    sim: &SimState,
) -> Option<String> {
    if !matches!(item.tipo, 1080 | 1081) {
        return None;
    }
    let pole = sim.electric.branches.get(&item.id)?.first()?;
    let swing = SQRT_2 * pole.volts.alternating();
    let text = if item.tipo == 1081 && pole.volts.dc - swing < -REVERSE_VOLTS {
        "polaridade invertida"
    } else if pole.volts.dc.abs() + swing > number(item, "rated_volts")? {
        "tensão acima da nominal"
    } else {
        return None;
    };
    Some(lang.tr(text).to_string())
}

/// Parte do limite de tensão a partir da qual uma fonte de corrente já não dá a corrente toda.
const AT_LIMIT: f64 = 0.999;

/// O que está mal numa resistência, num semicondutor, numa fonte de corrente ou num fusível: a
/// potência, o limite de tensão ou a corrente.
pub fn load_warning(lang: AppLanguage, item: &SchematicItem, sim: &SimState) -> Option<String> {
    if let Some(text) = machines::warning(item, sim) {
        return Some(lang.tr(text).to_string());
    }
    let paths = sim.electric.branches.get(&item.id)?;
    let amps = || paths.iter().map(|p| p.shown_amps().abs());
    let text = if matches!(item.tipo, 5000..=5009) {
        let rated = number(item, RATED_AMPS)?;
        amps()
            .any(|amps| amps > rated)
            .then_some("corrente acima da nominal")?
    } else if item.tipo == 1083 {
        let volts = paths.first()?.volts.dc.abs();
        (volts > AT_LIMIT * number(item, "limit")?).then_some("limite de tensão atingido")?
    } else {
        let watts: f64 = paths.iter().map(BranchReading::watts).sum();
        (watts > number(item, MAX_WATTS)?).then_some("potência acima da máxima")?
    };
    Some(lang.tr(text).to_string())
}

/// A corrente que uma fonte de dois bornes fornece.
pub fn source_amps(item: &SchematicItem, sim: &SimState) -> Option<String> {
    let reading = sim.electric.sources.get(&item.id)?;
    Some(with_prefix(reading.shown_amps(), "A"))
}

/// As outras fontes que querem outra tensão no mesmo ponto que esta.
pub fn conflict(
    lang: AppLanguage,
    item: &SchematicItem,
    items: &[SchematicItem],
    sim: &SimState,
) -> Option<String> {
    let mut mine = (sim.electric.conflicts.iter())
        .filter(|&&(a, b)| a == item.id || b == item.id)
        .peekable();
    mine.peek()?;
    let mut others: Vec<&str> = Vec::new();
    // Uma fonte com os próprios bornes unidos está em conflito com ela mesma.
    for id in mine
        .filter(|(a, b)| a != b)
        .map(|&(a, b)| if a == item.id { b } else { a })
    {
        let tag = items
            .iter()
            .find(|i| i.id == id)
            .map_or("", |i| i.tag.trim());
        if !tag.is_empty() && !others.contains(&tag) {
            others.push(tag);
        }
    }
    let text = lang.tr(match item.tipo {
        TEST_BENCH => "Velocidades diferentes no mesmo eixo",
        _ => "Tensões diferentes no mesmo ponto",
    });
    Some(match others.is_empty() {
        true => text.to_string(),
        false => format!("{text}: {}", others.join(", ")),
    })
}

#[cfg(test)]
mod tests;
