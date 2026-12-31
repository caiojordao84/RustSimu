//! O que fica ligado com a tensão que chega: bobinas, lâmpadas, fontes e cargas de fora.

use crate::base::tables::HashSet;

use super::grid::{is_chip, lamps, Network};
use super::{has_voltage_diff, is_ac_diff};
use crate::model::network::NetworkGraph;
use crate::model::{Potential, SchematicItem, SimState};
use crate::sim::drives::has_three_phases;
use crate::sim::rules::is_qet_load;
use crate::sim::timers::weekly_timer_is_on;
use crate::symbols::canonical::{kind_of, CanonicalKind};

/// Impulsos ao fim dos quais um contador (9016) atua, se a peça não disser outros.
const COUNTER_PRESET: u32 = 5;

/// Os impulsos a que um contador atua.
pub(super) fn counter_preset(item: &SchematicItem) -> u32 {
    let written = item.value.trim().parse().unwrap_or(COUNTER_PRESET);
    written.max(1)
}

/// Liga as cargas com tensão e diz as TAGs das bobinas atuadas.
pub(super) fn energize_loads(
    items: &[SchematicItem],
    sim: &mut SimState,
    network: &NetworkGraph,
    potentials: &[Potential],
    grid: &Network,
) -> HashSet<String> {
    let mut coils = HashSet::default();
    for item in items.iter().filter(|i| is_chip(i.tipo)) {
        let s = sim.get_mut(item.id);
        (s.active, s.glow) = (false, [0; 2]);
    }
    for (id, active, glow) in grid.conducting() {
        let s = sim.get_mut(id);
        (s.active, s.glow) = (active, glow);
    }
    for item in items.iter().filter(|i| lamps::glows(i)) {
        let mut glow = [0; 2];
        for (k, &ends) in lamps::filaments(item.tipo).iter().enumerate() {
            let pole = grid.pole(item.id, ends).unwrap_or_default();
            glow[k] = lamps::glow(item, k, pole.watts(), pole.shown_amps());
        }
        let s = sim.get_mut(item.id);
        (s.active, s.glow) = (glow != [0; 2], glow);
    }
    for (idx, item) in items.iter().enumerate() {
        let Some(p) = network.item_pin_nodes.get(&idx) else {
            continue;
        };
        let at = |pin: usize| potentials[p[pin]];
        match item.tipo {
            9008 if lamps::glows(item) => {}
            9000..=9016 if p.len() >= 2 => {
                if let Some(tag) = energize_coil(item, sim, network, (potentials, grid), p) {
                    coils.insert(tag);
                }
            }
            3031 if p.len() >= 4 => sim.get_mut(item.id).active = grid.has_source(item.id),
            3014 if p.len() >= 5 => {
                sim.get_mut(item.id).active = is_ac_diff(at(0), at(1)) && grid.has_source(item.id);
            }
            3018 if p.len() >= 6 => {
                sim.get_mut(item.id).active =
                    has_three_phases(at(0), at(1), at(2)) && grid.has_source(item.id);
            }
            3012..=3013 if p.len() >= 2 => {
                sim.get_mut(item.id).active = is_ac_diff(at(0), at(1));
            }
            3017 if p.len() >= 3 => {
                sim.get_mut(item.id).active = has_three_phases(at(0), at(1), at(2));
            }
            3020 if p.len() >= 3 => {
                sim.get_mut(item.id).active = has_voltage_diff(at(0), at(2));
            }
            _ => {
                if let Some(slug) = item.symbol_id_or_slug().filter(|slug| is_load(slug)) {
                    let powered = is_foreign_load_powered(slug, potentials, p);
                    let s = sim.get_mut(item.id);
                    s.active = powered;
                    s.motor_dir = i8::from(powered);
                }
            }
        }
    }
    coils
}

/// Atua uma bobina, um temporizador ou um sinal. Devolve a TAG se os contactos dela comutam já:
/// os dos temporizadores esperam pelo tempo, e uma lâmpada não os tem.
fn energize_coil(
    item: &SchematicItem,
    sim: &mut SimState,
    network: &NetworkGraph,
    (potentials, grid): (&[Potential], &Network),
    p: &[usize],
) -> Option<String> {
    let at = |pin: usize| potentials[p[pin]];
    // Pela tensão da conta. Onde ela não chega, pelos potenciais dos dois fios.
    let powers = |a: usize, b: usize| {
        (grid.powers(item, p[a], p[b])).unwrap_or_else(|| has_voltage_diff(at(a), at(b)))
    };
    let powered = powers(0, 1);
    let minutes = sim.sim_clock_minutes;
    let s = sim.get_mut(item.id);
    s.potential = if powered { at(0) } else { Potential::None };
    s.active = match item.tipo {
        // Biestável: a segunda bobina, A3-A4, desliga-a.
        9001 => {
            if p.len() >= 4 && powers(2, 3) {
                s.latched_coil = false;
            } else if powered {
                s.latched_coil = true;
            }
            s.latched_coil
        }
        // Telerruptor: muda no impulso, contado uma vez por passo.
        9002 => s.latched_coil,
        // Interruptor horário: sem fios, trabalha só pelo relógio.
        9014 => {
            let wired = p[..2]
                .iter()
                .any(|&node| !network.base_adj[node].is_empty());
            if !wired {
                s.potential = Potential::None;
            }
            (powered || !wired) && weekly_timer_is_on(item, minutes)
        }
        9016 => s.counter_value >= counter_preset(item),
        _ => powered,
    };
    let switches = matches!(item.tipo, 9000..=9003 | 9014 | 9016);
    let tag = item.tag.trim().to_uppercase();
    (s.active && switches && !tag.is_empty()).then_some(tag)
}

/// Uma peça de fora é uma carga: motor, lâmpada, bobina ou outra.
fn is_load(slug: &str) -> bool {
    match kind_of(slug) {
        Some(kind) => matches!(
            kind,
            CanonicalKind::Motor
                | CanonicalKind::Lamp
                | CanonicalKind::Load
                | CanonicalKind::RelayCoil
        ),
        None => is_qet_load(slug),
    }
}

/// Chega tensão a uma carga de fora: entre dois bornes quaisquer ou, num motor de arranque de
/// automóvel, com a massa, a bateria e a chave ligadas.
fn is_foreign_load_powered(slug: &str, potentials: &[Potential], p: &[usize]) -> bool {
    let is_starter = slug.to_ascii_lowercase().contains("starter") && p.len() >= 3;
    if is_starter {
        let with = |pot: Potential| p.iter().filter(|&&n| potentials[n] == pot).count();
        return with(Potential::DcNeg) > 0 && with(Potential::DcPos) >= 2;
    }
    p.iter().enumerate().any(|(i, &a)| {
        let mut others = p[i + 1..].iter();
        others.any(|&b| has_voltage_diff(potentials[a], potentials[b]))
    })
}
