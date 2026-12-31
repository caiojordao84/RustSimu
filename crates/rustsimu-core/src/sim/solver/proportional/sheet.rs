//! O cartão, os solenoides e os amplificadores na folha: o que fazem à rede, o que pedem às válvulas e
//! o que se vê neles.

use crate::base::tables::HashMap;

use super::{Amplifier, Next, Place, SetpointCard};
use crate::model::network::NetworkGraph;
use crate::model::{Drive, Potential, SchematicItem, SimState};
use crate::sim::solver::grid::{Network, Ramp};
use crate::sim::solver::nominal_volts;
use crate::sim::solver::signals::Sample;
use crate::sim::solver::supply::Supply;
use crate::symbols::params::lamps::LEAST_VOLTS;
use crate::symbols::params::proportional::{
    BY_INPUTS, CARD_MODE, DWELL, JUMP, MOST_AMPS, ON_ARRIVAL, RAMPS, RATED_AMPS, USED, VALUES,
};
use crate::symbols::params::sensors::SUPPLY_OHMS;
use crate::symbols::params::{choice, number};
use crate::symbols::proportional::{
    is_amplifier, is_one, Shown, CARD, ONE_CHANNEL, POSITIONED, VIEWER,
};

/// Os lugares dos bornes. O pedido de um amplificador, e a primeira entrada e a saída do cartão.
const PLUS: usize = 0;
const MINUS: usize = 1;
const SIGNAL: usize = 2;
const FIRST_INPUT: usize = 2;
const INPUTS: usize = 3;
const OUT: usize = 5;
/// A resistência de uma entrada (Ω).
const INPUT_OHMS: f64 = 1e7;
/// O que o cartão gasta (Ω), a alimentação de que precisa e a tensão que liga uma entrada (V).
const CARD_OHMS: f64 = 1000.0;
const CARD_LEAST: f64 = 20.0;
const INPUT_ON: f64 = 15.0;
/// O pedido que leva o comando ao fim (V).
pub const FULL: f64 = 10.0;
/// O que a conta da rede pode deixar a menos (V).
const SETTLED: f64 = 1e-6;

/// O que o cartão guarda de um passo para o outro: a saída, o valor escolhido e há quanto tempo.
const KEPT: [u8; 3] = [70, 71, 72];

fn each(items: &[SchematicItem], tipo: i32) -> impl Iterator<Item = (usize, &SchematicItem)> {
    (items.iter().enumerate()).filter(move |(_, item)| item.tipo == tipo)
}

/// O que a peça faz à rede em qualquer estado.
pub(in crate::sim::solver) fn rest(item: &SchematicItem) -> Vec<((usize, usize), f64)> {
    let mut all = vec![(
        (PLUS, MINUS),
        number(item, SUPPLY_OHMS).unwrap_or(CARD_OHMS),
    )];
    let inputs = if item.tipo == CARD { INPUTS } else { 1 };
    all.extend((0..inputs).map(|k| ((FIRST_INPUT + k, MINUS), INPUT_OHMS)));
    all
}

/// O cartão da folha, com os ajustes dele e onde ia no princípio do passo.
fn card(item: &SchematicItem, sim: &SimState) -> SetpointCard {
    let read = |key| number(item, key).unwrap_or(0.0);
    let kept = KEPT.map(|part| sim.energy.start.get(&(item.id, part)).copied());
    let [out, chosen, elapsed] = kept.map(|value| value.unwrap_or(0.0));
    let next = match choice(item, CARD_MODE) {
        Some(BY_INPUTS) => Next::ByInputs,
        Some(ON_ARRIVAL) => Next::OnArrival,
        _ => Next::After(read(DWELL)),
    };
    let used = match next {
        Next::ByInputs => VALUES.len(),
        _ => (read(USED).round() as usize).clamp(1, VALUES.len()),
    };
    SetpointCard {
        values: VALUES[..used].iter().map(|key| read(key)).collect(),
        ramps: RAMPS.map(read),
        next,
        least_supply: CARD_LEAST,
        place: Place {
            out,
            chosen: if (chosen as usize) < used {
                chosen as usize
            } else {
                0
            },
            elapsed,
        },
    }
}

/// Os cartões da folha durante uma volta da conta.
#[derive(Default)]
pub(in crate::sim::solver) struct Cards(HashMap<i32, Place>);

impl Cards {
    /// Põe na saída de cada um o valor a que chega neste passo.
    pub fn feed(
        &mut self,
        items: &[SchematicItem],
        sim: &SimState,
        network: &NetworkGraph,
        supply: &mut Supply,
        grid: &Network,
    ) {
        for (idx, item) in each(items, CARD) {
            let Some(p) = network.item_pin_nodes.get(&idx).filter(|p| p.len() > OUT) else {
                continue;
            };
            let volts = supply.direct(grid, p[PLUS], p[MINUS]);
            // Quem já trabalha nesta volta não volta a parar nela.
            if volts < CARD_LEAST && !self.0.contains_key(&item.id) {
                continue;
            }
            let on = |k: usize| {
                let input = grid.between(p[FIRST_INPUT + k], p[MINUS]);
                input.is_some_and(|volts| volts.dc >= INPUT_ON - SETTLED)
            };
            let chosen = (0..INPUTS).map(|k| usize::from(on(k)) << k).sum();
            let mut card = card(item, sim);
            let from = card.place.out;
            card.follow(chosen, volts.max(CARD_LEAST), sim.energy.step);
            let ramp = Ramp {
                from,
                to: card.place.out,
            };
            supply.set_output(item.id, (p[OUT], p[MINUS]), ramp);
            self.0.insert(item.id, card.place);
        }
    }

    /// Guarda onde cada um ficou, para o passo seguinte partir daí.
    pub fn keep(self, sim: &mut SimState) {
        for (item, place) in self.0 {
            let values = [place.out, place.chosen as f64, place.elapsed];
            for (part, value) in KEPT.into_iter().zip(values) {
                sim.electric.stored.insert((item, part), value);
            }
        }
    }
}

/// O valor escolhido (a contar do zero) e a saída (V) de um cartão alimentado.
pub fn card_place(sim: &SimState, item: i32) -> Option<(usize, f64)> {
    let read = |part| sim.electric.stored.get(&(item, part)).copied();
    Some((read(KEPT[1])? as usize, read(KEPT[0])?))
}

/// O que um amplificador pede. `None` sem alimentação que chegue.
fn drive(
    item: &SchematicItem,
    p: &[usize],
    sim: &SimState,
    potentials: &[Potential],
) -> Option<Drive> {
    let read = |key| number(item, key).unwrap_or(0.0);
    let (plus, minus) = (p[PLUS], p[MINUS]);
    let supply = match sim.electric.between(plus, minus) {
        Some(volts) => volts.dc,
        None if (potentials[plus], potentials[minus]) == (Potential::DcPos, Potential::DcNeg) => {
            f64::from(nominal_volts(Potential::DcPos, Potential::DcNeg))
        }
        None => 0.0,
    };
    if supply < read(LEAST_VOLTS) - SETTLED {
        return None;
    }
    let asked = (sim.electric.between(p[SIGNAL], minus)).map_or(0.0, |volts| volts.dc);
    let most = read(MOST_AMPS);
    // Mais do que isto não passa na bobina com esta alimentação.
    let reach = (supply / read(SUPPLY_OHMS) / most).min(1.0);
    if item.tipo == POSITIONED {
        let volts = asked.clamp(-FULL, FULL);
        return Some(Drive::Position { volts, reach });
    }
    let amplifier = Amplifier {
        gain: most / FULL,
        most,
        jump: read(JUMP) / 100.0,
        least_supply: read(LEAST_VOLTS) - SETTLED,
    };
    // A conta deixa uns milionésimos de volt numa entrada que está a zero.
    let asked = if asked.abs() < SETTLED { 0.0 } else { asked };
    let [first, second] = amplifier.channels(Sample::good(asked), supply);
    let part = |amps: f64| (amps / most).min(reach);
    Some(match item.tipo {
        ONE_CHANNEL => Drive::Current(part(first)),
        _ => Drive::Pair([part(first), part(second)]),
    })
}

fn drive_of(
    (idx, item): (usize, &SchematicItem),
    sim: &SimState,
    network: &NetworkGraph,
    potentials: &[Potential],
) -> Option<Drive> {
    let pins = network.item_pin_nodes.get(&idx)?;
    drive(item, pins.get(..=SIGNAL).and(Some(pins))?, sim, potentials)
}

/// O que cada amplificador alimentado da folha pede, pela TAG.
pub(in crate::sim::solver) fn drives(
    items: &[SchematicItem],
    sim: &SimState,
    network: &NetworkGraph,
    potentials: &[Potential],
) -> HashMap<String, Drive> {
    let all = items.iter().enumerate();
    all.filter(|(_, item)| is_amplifier(item.tipo) && !item.tag.trim().is_empty())
        .filter_map(|one| {
            let asked = drive_of(one, sim, network, potentials)?;
            Some((one.1.tag.trim().to_uppercase(), asked))
        })
        .collect()
}

/// A parte do curso a que chega o solenoide que o mostra: a da corrente nominal, de 0 a 1.
pub fn stroke(item: &SchematicItem, sim: &SimState) -> f64 {
    let amps = (sim.electric.branches.get(&item.id)).and_then(|all| all.first());
    let amps = amps.map_or(0.0, |branch| branch.shown_amps().abs());
    (amps / number(item, RATED_AMPS).unwrap_or(1.0)).clamp(0.0, 1.0)
}

/// Passa ao desenho a régua, o valor escolhido e a borboleta.
pub(in crate::sim::solver) fn show(
    items: &[SchematicItem],
    sim: &mut SimState,
    network: &NetworkGraph,
    potentials: &[Potential],
) {
    for one in (items.iter().enumerate()).filter(|(_, item)| is_one(item.tipo)) {
        let item = one.1;
        let shown = match item.tipo {
            CARD => card_place(sim, item.id).map(|(chosen, out)| Shown {
                level: out / FULL,
                chosen: chosen as u8,
            }),
            VIEWER => Some(stroke(item, sim))
                .filter(|part| *part > 1e-3)
                .map(|part| Shown {
                    level: 2.0 * part - 1.0,
                    chosen: 0,
                }),
            _ => drive_of(one, sim, network, potentials).map(|asked| Shown {
                level: match asked {
                    // A posição medida é a do carretel, se a válvula estiver nesta folha.
                    Drive::Position { volts, .. } => {
                        crate::sim::fluids::spool_driven_by(items, sim, &item.tag)
                            .unwrap_or(volts / FULL)
                    }
                    Drive::Pair([a, b]) => a - b,
                    Drive::Current(part) => 2.0 * part - 1.0,
                },
                chosen: 0,
            }),
        };
        let state = sim.get_mut(item.id);
        state.active = shown.is_some();
        state.timer_elapsed_ms = shown.map_or(0, Shown::pack);
    }
}
