//! A alimentação dos sensores e as saídas deles, na rede da folha.

use super::{is_one, switched_pins, volts_pin, AMPS, CONVERTER, INPUT, MINUS, PLUS, VOLTS};
use crate::model::network::NetworkGraph;
use crate::model::{SchematicItem, SimState};
use crate::sim::solver::grid::{controls, Drain, Network, Pair, Ramp};
use crate::sim::solver::supply::Supply;
use crate::symbols::proportional::CARD;

/// A resistência da entrada do conversor (Ω).
const INPUT_OHMS: f64 = 1e6;

/// O que a peça faz à rede em qualquer estado: o consumo em repouso e a entrada do conversor.
pub(in crate::sim::solver) fn rest(
    item: &SchematicItem,
    sim: &SimState,
) -> Vec<((usize, usize), f64)> {
    let ohms = sim.sensors.get(&item.id).map(|s| s.supply_ohms);
    let mut all: Vec<_> = (ohms.filter(|ohms| ohms.is_finite() && *ohms > 0.0))
        .map(|ohms| ((PLUS, MINUS), ohms))
        .into_iter()
        .collect();
    if item.tipo == CONVERTER {
        all.push(((INPUT, MINUS), INPUT_OHMS));
    }
    all
}

/// Põe nas saídas o que cada sensor alimentado tem. Numa volta, quem já trabalha não volta a parar:
/// o consumo da saída não pode ligá-lo e desligá-lo sem fim.
pub(in crate::sim::solver) fn feed(
    items: &[SchematicItem],
    sim: &mut SimState,
    network: &NetworkGraph,
    supply: &mut Supply,
    grid: &Network,
) {
    for (idx, item) in items.iter().enumerate().filter(|(_, item)| is_one(item)) {
        let (Some(p), Some(sensor)) = (
            network.item_pin_nodes.get(&idx),
            sim.sensors.get_mut(&item.id),
        ) else {
            continue;
        };
        if !sensor.powered {
            let volts = supply.direct(grid, p[PLUS], p[MINUS]);
            if volts < sensor.least_supply {
                continue;
            }
            sensor.powered = true;
            supply.again();
        }
        if let Some((pin, volts)) = volts_pin(item.tipo).zip(sensor.volts) {
            let before = sim.energy.start.get(&(item.id, VOLTS)).copied();
            let ramp = Ramp {
                from: before.unwrap_or(volts),
                to: volts,
            };
            supply.output(item.id, (p[pin], p[MINUS]), ramp);
        }
        for (&pin, _) in switched_pins(item.tipo)
            .iter()
            .zip(sensor.on)
            .filter(|o| o.1)
        {
            supply.link(p[pin], p[PLUS]);
        }
    }
}

/// Guarda o que cada sensor tem na saída, para o passo seguinte partir daí. Só com peças de controlo
/// na folha: nas outras contas o valor de um sensor muda de passo para passo.
pub(in crate::sim::solver) fn keep(items: &[SchematicItem], sim: &mut SimState) {
    if !controls::any(items) {
        return;
    }
    for item in items.iter().filter(|item| is_one(item)) {
        let Some(sensor) = sim.sensors.get(&item.id).filter(|s| s.powered) else {
            continue;
        };
        for (part, value) in [(VOLTS, sensor.volts), (AMPS, sensor.amps)] {
            if let Some(value) = value {
                sim.electric.stored.insert((item.id, part), value);
            }
        }
    }
}

/// O que as saídas em tensão dão vem da alimentação da peça, do `+` para o `−`.
pub(in crate::sim::solver) fn drains(
    items: &[SchematicItem],
    pairs: &[Pair],
    network: &NetworkGraph,
    grid: &Network,
) -> Vec<Drain> {
    let fed = |item: &SchematicItem| pairs.iter().position(|pair| pair.item == item.id);
    let mut mine = (items.iter().enumerate())
        .filter(|(_, item)| is_one(item) || item.tipo == CARD)
        .filter_map(|(idx, item)| Some((idx, item, fed(item)?)))
        .peekable();
    if mine.peek().is_none() {
        return Vec::new();
    }
    let amps = grid.source_amps(pairs);
    let drain = |(idx, item, at): (usize, &SchematicItem, usize)| {
        let p = network.item_pin_nodes.get(&idx)?;
        let volts = grid.between(p[PLUS], p[MINUS])?.dc;
        let siemens = amps[at]?.dc / volts;
        // Um cartão também gasta quando a saída dele é negativa.
        let siemens = if item.tipo == CARD {
            siemens.abs()
        } else {
            siemens
        };
        (siemens > 0.0 && siemens.is_finite()).then_some(Drain {
            item: item.id,
            pins: (PLUS as u8, MINUS as u8),
            nodes: (p[PLUS], p[MINUS]),
            siemens,
        })
    };
    mine.filter_map(drain).collect()
}
