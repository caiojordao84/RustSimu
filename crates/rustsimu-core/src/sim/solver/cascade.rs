//! Que peças ficam atuadas: repete o cálculo até nada mudar.
//!
//! Uma bobina fecha contactos, que alimentam outras bobinas. Cada volta atua os contactos
//! ([`contacts`]), liga os bornes que eles fecham ([`paths`]), leva a tensão a partir das
//! alimentações ([`supply`]) e vê que bobinas ficam ligadas ([`loads`]).
//!
//! [`contacts`]: super::contacts
//! [`paths`]: super::paths
//! [`supply`]: super::supply
//! [`loads`]: super::loads

use crate::base::tables::HashSet;

use super::comparator;
use super::contacts::{set_contacts, switched_by_hand, Commands};
use super::grid::{is_resistive, Done};
use super::interlocks::{tripped_contactors, Interlocks};
use super::loads::energize_loads;
use super::paths::{has_fuses, paths_except, with_resistors, without_fuses};
use super::proportional;
use super::sensors as measuring;
use super::supply::{Diodes, Supply};
use super::ExternalSimContext;
use crate::model::network::NetworkGraph;
use crate::model::{Potential, SchematicItem, SimState};
use crate::sim::timers::ActiveTimers;
use crate::sim::{actuators, detectors, drives, fluids};

/// Voltas ao fim das quais se desiste: um circuito que oscila nunca assenta.
const MOST_PASSES: usize = 32;
/// Vezes que a tensão recomeça de cada volta, ao passar por transformadores e fontes em cadeia.
const MOST_ROUNDS: usize = 16;

/// O potencial de cada nó da rede e os nós a que cada um está ligado.
pub(super) type Resolved = (Vec<Potential>, Vec<Vec<usize>>);

pub(super) fn resolve_cascade_inner(
    items: &[SchematicItem],
    sim: &mut SimState,
    network: &NetworkGraph,
    coils: &mut HashSet<String>,
    timers: &ActiveTimers,
    (ext, done): (Option<&ExternalSimContext>, &Done),
) -> Resolved {
    let mut last = (
        vec![Potential::None; network.num_nodes()],
        network.base_adj.clone(),
    );
    let interlocks = Interlocks::of(items, sim);
    let mut sensors = actuators::collect_linear_actuator_triggers(items, sim);
    let fluid = fluids::collect_triggers(items, sim, ext);
    sensors.extend(fluid.iter().cloned());
    let diodes = Diodes::of(items, network);

    for pass in 0..MOST_PASSES {
        let before = (pass == 0).then(|| (sim.items.clone(), sim.sensors.clone()));
        let mut commands = Commands {
            coils,
            timers,
            sensors: &sensors,
            fluid: &fluid,
            switched: switched_by_hand(items, sim, ext),
            tripped: tripped_contactors(items, sim),
            blocked: HashSet::default(),
        };
        if let Some(e) = ext {
            (commands.tripped).extend(e.tripped_contactors.iter().cloned());
        }
        commands.blocked = interlocks.blocked(|tag| commands.wants_to_close(tag));

        detectors::refresh_detector_triggers(items, sim, &sensors);
        set_contacts(items, sim, &commands);
        let resistive = |item: &SchematicItem| is_resistive(item);
        let adj = paths_except(items, sim, network, resistive);

        let cut = has_fuses(items).then(|| without_fuses(&adj, items, sim, network));
        let wired = cut.as_ref().unwrap_or(&adj);

        let mut supply = Supply::new(network.num_nodes());
        supply.feed_sources(items, sim, network);
        if let Some(e) = ext {
            let (pots, volts) = (&e.cross_sheet_potentials, &e.cross_sheet_volts);
            supply.feed_from_other_sheets(items, network, pots, volts);
        }
        for item in items.iter().filter(|item| measuring::is_one(item)) {
            if let Some(sensor) = sim.sensors.get_mut(&item.id) {
                sensor.powered = false;
            }
        }
        comparator::release(items, sim);
        let mut cards = proportional::Cards::default();
        let mut grid = None;
        for _ in 0..MOST_ROUNDS {
            supply.restart(&adj);
            supply.spread(&adj, &diodes);
            let solved = grid.insert(supply.solve(items, sim, network, wired, done));
            supply.feed_converters(items, sim, network, &adj, solved);
            measuring::feed(items, sim, network, &mut supply, solved);
            comparator::feed(items, sim, network, &mut supply, solved);
            cards.feed(items, sim, network, &mut supply, solved);
            detectors::update_detectors_in_cascade(items, sim, network, &mut supply, &sensors);
            if supply.is_settled() {
                break;
            }
        }
        let grid = grid.expect("há pelo menos uma volta");
        let mut next_coils = energize_loads(items, sim, network, &supply.potentials, &grid);
        sim.electric = supply.reading(grid);
        sim.electric.untested = supply.untested(items, sim, network, wired);
        measuring::keep(items, sim);
        cards.keep(sim);
        comparator::settle(items, sim, &mut next_coils);
        let potentials = supply.potentials;
        let relays_changed = drives::update_electronic_and_phase_relays(
            items,
            sim,
            network,
            &potentials,
            &mut next_coils,
        );
        if let Some(e) = ext {
            next_coils.extend(e.coils.iter().cloned());
        }
        last = (potentials, with_resistors(adj, items, sim, network));
        if next_coils == *coils && !relays_changed {
            // Uma volta que deixa as peças como estavam repetia-se igual: do que ela escreve, só isto
            // volta a entrar na conta. Um aparelho de ensaio olha também para a energia guardada.
            let still = |(parts, sensors)| {
                parts == sim.items && sensors == sim.sensors && sim.electric.untested.is_empty()
            };
            if before.is_none_or(still) {
                break;
            }
        }
        *coils = next_coils;
    }
    last
}

#[cfg(test)]
mod tests;
