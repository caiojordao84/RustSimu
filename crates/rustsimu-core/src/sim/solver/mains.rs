//! As alimentações com vários condutores e as peças trifásicas: que potencial cada borne tem, o que
//! falta com um condutor interrompido e o que uma fonte CA/CC exige à entrada.

use super::grid::{Drain, Network, Pair, Points};
use super::paths::with_resistors;
use super::supply::{reached_from, Supply, LEAST_INPUT_VOLTS};
use crate::model::network::{Level, NetworkGraph};
use crate::model::{Potential, SchematicItem, SimState};
use crate::symbols::params::mains::{BROKEN, WIRE};
use crate::symbols::params::{choice, has_fault, number};
use Potential::{DcNeg, DcPos, L1, L2, L3, N, PE};

/// O potencial de cada borne de uma alimentação, pela ordem deles.
pub(super) fn conductors(tipo: i32) -> &'static [Potential] {
    match tipo {
        3000 => &[L1],
        3001 => &[N],
        3002 | 3015 => &[PE],
        3003 => &[L1, N],
        3004 => &[L1, L2, L3],
        3005 => &[L1, L2, L3, PE],
        3006 => &[L1, L2, L3, N],
        3007 => &[L1, L2, L3, N, PE],
        3008 => &[DcPos],
        3009 => &[DcNeg],
        3010 => &[DcPos, DcNeg],
        3011 => &[L1, N, PE],
        _ => &[],
    }
}

/// As que têm tensão, frequência e condutores que se interrompem.
pub(super) fn is_adjustable(tipo: i32) -> bool {
    matches!(tipo, 3003 | 3005 | 3007 | 3011)
}

/// O condutor interrompido.
fn broken(item: &SchematicItem) -> Option<Potential> {
    let wire = choice(item, WIRE).filter(|_| has_fault(item, BROKEN))?;
    Some(match wire {
        "l1" => L1,
        "l2" => L2,
        "l3" => L3,
        "n" => N,
        _ => PE,
    })
}

/// Os bornes que dão o potencial deles.
pub(super) fn whole(item: &SchematicItem) -> impl Iterator<Item = (usize, Potential)> {
    let broken = broken(item);
    (conductors(item.tipo).iter().copied().enumerate()).filter(move |&(_, pot)| Some(pot) != broken)
}

/// O borne que liga à terra de proteção.
pub(in crate::sim) fn earth_pin(item: &SchematicItem) -> Option<usize> {
    whole(item).find(|&(_, pot)| pot == PE).map(|(pin, _)| pin)
}

/// O atraso de uma fase em relação a L1 (graus).
pub(super) fn lag(pot: Potential) -> f64 {
    match pot {
        L2 => 120.0,
        L3 => 240.0,
        _ => 0.0,
    }
}

/// A tensão e a frequência escritas numa destas alimentações, se não forem as de sempre.
pub(super) fn reading(item: &SchematicItem) -> Option<String> {
    let (rms, hz) = (number(item, "rms")?, number(item, "hz")?);
    let usual = rms == super::grid::PHASE_VOLTS && hz == super::grid::HERTZ;
    (!usual).then(|| format!("{rms} V · {hz} Hz"))
}

impl Supply {
    /// Uma alimentação com vários condutores. Diz se a peça é uma delas.
    pub(super) fn feed_mains(&mut self, item: &SchematicItem, p: &[usize]) -> bool {
        if !is_adjustable(item.tipo) {
            return false;
        }
        let read = |key| number(item, key).unwrap_or_default();
        let (rms, hz) = (read("rms"), read("hz"));
        for (pin, pot) in whole(item) {
            let Some(&node) = p.get(pin) else { continue };
            match pot {
                PE => self.inject(node, PE),
                N => self.set_rail(node, N, Level::default(), Some(hz)),
                _ if rms > 0.0 => self.set_rail(node, pot, Level::ac(rms, lag(pot)), Some(hz)),
                _ => {}
            }
        }
        true
    }

    /// Uma ponte retificadora: a cor da saída, que a tensão vem da conta. Um curto-circuito na
    /// saída é também um entre os dois bornes de entrada.
    pub(super) fn tint_bridge(&mut self, p: &[usize], points: &Points, grid: &Network) {
        let fed = super::has_voltage_diff(self.potentials[p[0]], self.potentials[p[1]]);
        let shorted = points.at(p[2]) == points.at(p[3]);
        let gives = match grid.between(p[2], p[3]) {
            Some(volts) if !shorted => volts.dc >= LEAST_INPUT_VOLTS,
            _ => fed,
        };
        if !fed || !gives {
            return;
        }
        if shorted {
            let (first, second) = (self.potentials[p[0]], self.potentials[p[1]]);
            self.tint(p[0], second);
            self.tint(p[1], first);
        }
        self.tint(p[2], DcPos);
        self.tint(p[3], DcNeg);
    }

    /// As cores do secundário de um transformador trifásico. Uma ponta que já tem uma linha fica
    /// com ela, e duas unidas por um fio são um curto-circuito.
    pub(super) fn tint_three(&mut self, p: &[usize], points: &Points) {
        let at = [3, 4, 5].map(|pin| points.at(p[pin]));
        for (k, pot) in self.first_three(p).into_iter().enumerate() {
            let shorted = (0..3).any(|other| other != k && at[other] == at[k]);
            if shorted || self.is_uncoloured(p[3 + k]) {
                self.tint(p[3 + k], pot);
            }
        }
    }
}

/// Os pares de bornes por onde uma fonte ou um conversor se alimenta.
fn inputs(tipo: i32) -> &'static [(usize, usize)] {
    match tipo {
        3014 | 3031 => &[(0, 1)],
        3018 => &[(0, 1), (1, 2), (2, 0)],
        _ => &[],
    }
}

/// O que as fontes CA/CC e os conversores CC/CC a trabalhar pedem à entrada. O conversor não tem
/// perdas; a fonte tem as do rendimento dela. Uma trifásica pede o mesmo às três fases.
pub(super) fn drains(
    items: &[SchematicItem],
    pairs: &[Pair],
    network: &NetworkGraph,
    grid: &Network,
) -> Vec<Drain> {
    let converters: Vec<_> = (items.iter().enumerate())
        .filter(|(_, i)| !inputs(i.tipo).is_empty() && pairs.iter().any(|p| p.item == i.id))
        .collect();
    if converters.is_empty() {
        return Vec::new();
    }
    let amps = grid.source_amps(pairs);
    let drain = |&(idx, item): &(usize, &SchematicItem)| {
        let p = network.item_pin_nodes.get(&idx)?;
        let at = pairs.iter().position(|pair| pair.item == item.id)?;
        let watts = pairs[at].level.dc * amps[at]?.dc;
        let watts = watts / number(item, "efficiency").unwrap_or(1.0);
        let ends = inputs(item.tipo);
        let mut squares = 0.0;
        for &(a, b) in ends {
            squares += grid.between(p[a], p[b])?.shown().powi(2);
        }
        let siemens = watts / squares;
        let one = |&(a, b): &(usize, usize)| Drain {
            item: item.id,
            pins: (a as u8, b as u8),
            nodes: (p[a], p[b]),
            siemens,
        };
        (watts > 0.0 && squares > 0.0).then(|| ends.iter().map(one).collect::<Vec<_>>())
    };
    converters.iter().filter_map(drain).flatten().collect()
}

/// Se a tensão e a frequência à entrada de uma fonte CA/CC chegam para ela arrancar. A tensão é a
/// da conta ou, onde ela não chega, a nominal.
pub(super) fn ac_ready(
    items: &[SchematicItem],
    item: &SchematicItem,
    sim: &SimState,
    network: &NetworkGraph,
    (adj, grid): (&[Vec<usize>], &Network),
    pots: &[Potential],
) -> bool {
    let read = |key| number(item, key).unwrap_or_default();
    let idx = items.iter().position(|i| i.id == item.id);
    let Some(p) = idx.and_then(|idx| network.item_pin_nodes.get(&idx)) else {
        return false;
    };
    let volts = |&(a, b): &(usize, usize)| match grid.between(p[a], p[b]) {
        Some(volts) => volts.shown().abs(),
        None => f64::from(super::nominal_volts(pots[p[a]], pots[p[b]])),
    };
    let least = inputs(item.tipo)
        .iter()
        .map(volts)
        .fold(f64::INFINITY, f64::min);
    if least < read("min_rms") || super::sources::voltage(item) <= 0.0 {
        return false;
    }
    let phase = if pots[p[0]] == N { p[1] } else { p[0] };
    let seen = reached_from(&with_resistors(adj.to_vec(), items, sim, network), phase);
    let hz = (items.iter().enumerate())
        .filter(|(_, s)| matches!(s.tipo, 3025 | 3027..=3029) || is_adjustable(s.tipo))
        .find(|(i, _)| {
            let pins = network.item_pin_nodes.get(i);
            pins.is_some_and(|pins| pins.iter().any(|&node| seen[node]))
        })
        .and_then(|(_, source)| number(source, "hz"));
    hz.unwrap_or(super::grid::HERTZ) >= read("min_hz")
}
