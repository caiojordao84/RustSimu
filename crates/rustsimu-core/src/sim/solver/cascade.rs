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

use std::collections::HashSet;

use super::contacts::{set_contacts, switched_by_hand, Commands};
use super::interlocks::{tripped_contactors, Interlocks};
use super::loads::energize_loads;
use super::paths::closed_paths;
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
    ext: Option<&ExternalSimContext>,
) -> Resolved {
    let mut last = (
        vec![Potential::None; network.num_nodes()],
        network.base_adj.clone(),
    );
    let interlocks = Interlocks::of(items, sim);
    let mut sensors = actuators::collect_native_actuator_sensor_triggers(items, sim);
    let fluid = fluids::collect_triggers(items, sim, ext);
    sensors.extend(fluid.iter().cloned());
    let diodes = Diodes::of(items, network);

    for pass in 0..MOST_PASSES {
        let mut commands = Commands {
            coils,
            timers,
            sensors: &sensors,
            fluid: &fluid,
            switched: switched_by_hand(items, sim, ext),
            tripped: tripped_contactors(items, sim),
            blocked: HashSet::new(),
        };
        if let Some(e) = ext {
            (commands.tripped).extend(e.tripped_contactors.iter().cloned());
        }
        commands.blocked = interlocks.blocked(|tag| commands.wants_to_close(tag));

        detectors::refresh_detector_triggers(items, sim, &sensors);
        set_contacts(items, sim, &commands);
        let adj = closed_paths(items, sim, network);

        let mut supply = Supply::new(network.num_nodes());
        supply.feed_sources(items, sim, network);
        if let Some(e) = ext {
            supply.feed_from_other_sheets(items, network, &e.cross_sheet_potentials);
        }
        for _ in 0..MOST_ROUNDS {
            supply.spread(&adj, &diodes);
            supply.feed_converters(items, sim, network, &adj);
            detectors::update_detectors_in_cascade(items, sim, network, &mut supply, &sensors);
            if supply.is_settled() {
                break;
            }
        }
        let potentials = supply.potentials;

        let mut next_coils = energize_loads(items, sim, network, &potentials);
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
        last = (potentials, adj);
        if next_coils == *coils && !relays_changed && pass >= 1 {
            break;
        }
        *coils = next_coils;
    }
    last
}
