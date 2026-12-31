//! Os blocos de comando (1056, 1061, 1062 e 1063), que mandam no aparelho com a mesma TAG.

use crate::base::tables::HashMap;

use super::pin_potentials;
use crate::model::network::NetworkGraph;
use crate::model::{Potential, SchematicItem};
use crate::sim::solver::has_voltage_diff;

/// O que um bloco pede a um variador.
#[derive(Clone, Copy)]
pub(super) struct SpeedCommand {
    pub dir: i8,
    /// A velocidade fixa escolhida pelas entradas, em décimas de hertz ou de volt.
    pub preset: Option<i32>,
    /// O `id` do bloco, para ficar atuado com o aparelho.
    pub id: i32,
}

/// Os comandos da folha, pela TAG.
#[derive(Default)]
pub(super) struct Commands {
    /// Marcha do arrancador suave, e o `id` do bloco.
    pub soft_starters: HashMap<String, (bool, i32)>,
    pub inverters: HashMap<String, SpeedCommand>,
    pub direct_current: HashMap<String, SpeedCommand>,
}

impl Commands {
    pub(super) fn of(
        items: &[SchematicItem],
        network: &NetworkGraph,
        node_potentials: &[Potential],
    ) -> Self {
        let mut commands = Self::default();
        for (idx, item) in items.iter().enumerate() {
            let needed = match item.tipo {
                1062 => 4,
                1056 | 1061 => 5,
                1063 => 7,
                _ => continue,
            };
            let tag = item.tag.trim().to_uppercase();
            let Some(pins) = network.item_pin_nodes.get(&idx) else {
                continue;
            };
            if tag.is_empty() || pins.len() < needed {
                continue;
            }
            let pots = pin_potentials(pins, node_potentials);
            let on = |signal: usize, common: usize| has_voltage_diff(pots[signal], pots[common]);
            match item.tipo {
                1062 => {
                    let run = on(0, 1) && on(2, 1) && !on(3, 1);
                    commands.soft_starters.insert(tag, (run, item.id));
                }
                // O 1063 tem alimentação própria e só dá o sentido com ela.
                1063 => {
                    let supplied = on(0, 1);
                    let command = SpeedCommand {
                        dir: direction(supplied && on(2, 6), supplied && on(3, 6)),
                        preset: preset(on(4, 6), on(5, 6), [250, 500, 600]),
                        id: item.id,
                    };
                    commands.inverters.insert(tag, command);
                }
                _ => {
                    let is_inverter = item.tipo == 1056;
                    let speeds = if is_inverter {
                        [250, 500, 600]
                    } else {
                        [900, 1800, 2400]
                    };
                    let command = SpeedCommand {
                        dir: direction(on(0, 4), on(1, 4)),
                        preset: preset(on(2, 4), on(3, 4), speeds),
                        id: item.id,
                    };
                    if is_inverter {
                        commands.inverters.insert(tag, command);
                    } else {
                        commands.direct_current.insert(tag, command);
                    }
                }
            }
        }
        commands
    }
}

/// O sentido pedido. Os dois ao mesmo tempo param o motor.
fn direction(forward: bool, reverse: bool) -> i8 {
    i8::from(forward) - i8::from(reverse)
}

/// Uma de três velocidades, pelas duas entradas V1 e V2: só a primeira, só a segunda ou as duas.
fn preset(v1: bool, v2: bool, speeds: [i32; 3]) -> Option<i32> {
    match (v1, v2) {
        (true, true) => Some(speeds[2]),
        (false, true) => Some(speeds[1]),
        (true, false) => Some(speeds[0]),
        (false, false) => None,
    }
}
