//! O atuador linear elétrico (`10550`): os comandos, o curso e os fins de curso. Os de ar com a
//! eletroválvula embutida estão em `fluids/native.rs`.

use crate::base::tables::HashSet;

use crate::model::network::NetworkGraph;
use crate::model::{ItemSimState, Potential, SchematicItem, SimState};
use crate::sim::solver::has_voltage_diff;
use crate::symbols::config::{parse_native_actuator_config, NativeActuatorConfig};

/// As TAGs dos fins de curso e dos detectores que a posição dos atuadores aciona agora.
pub fn collect_linear_actuator_triggers(
    items: &[SchematicItem],
    sim: &SimState,
) -> HashSet<String> {
    let mut triggers = HashSet::default();
    for item in items.iter().filter(|i| i.tipo == 10550) {
        let cfg = parse_native_actuator_config(item);
        let pos = sim.get(item.id).actuator_pos_permille.clamp(0, 1000);
        let middle = i32::from(cfg.mid_pos_pct) * 10;
        for (tag, there) in [
            (&cfg.fc_retracted_tag, pos <= 50),
            (&cfg.fc_extended_tag, pos >= 950),
            (&cfg.fc_mid_tag, (pos - middle).abs() <= 50),
        ] {
            if there && !tag.is_empty() {
                triggers.insert(tag.to_ascii_uppercase());
            }
        }
    }
    triggers
}

/// Move os atuadores durante `dt_ms`. Devolve `true` se algum passou por um fim de curso.
pub fn step_linear_actuators(
    items: &[SchematicItem],
    sim: &mut SimState,
    network: &NetworkGraph,
    node_potentials: &[Potential],
    energized_coils: &HashSet<String>,
    dt_ms: u64,
) -> bool {
    let mut changed = false;
    for (idx, item) in items.iter().enumerate().filter(|(_, i)| i.tipo == 10550) {
        let pins = network.item_pin_nodes.get(&idx);
        let actuator = Actuator {
            cfg: parse_native_actuator_config(item),
            pins: pins.map_or(&[], Vec::as_slice),
            potentials: node_potentials,
            coils: energized_coils,
            dt_ms,
        };
        changed |= actuator.step(sim.get_mut(item.id));
    }
    changed
}

/// Um atuador durante um passo.
struct Actuator<'a> {
    cfg: NativeActuatorConfig,
    pins: &'a [usize],
    potentials: &'a [Potential],
    coils: &'a HashSet<String>,
    dt_ms: u64,
}

/// Um comando elétrico: pelos bornes ou por uma bobina com a TAG das propriedades.
struct Command {
    on: bool,
    /// A tensão no borne, se vem dos bornes.
    potential: Option<Potential>,
}

impl Actuator<'_> {
    /// O comando entre os bornes `a` e `b`, ou pela bobina `tag`.
    fn command(&self, [a, b]: [usize; 2], tag: &str) -> Command {
        let node = |pin: usize| self.potentials[self.pins[pin]];
        let wired = self.pins.len() >= 3 && has_voltage_diff(node(a), node(b));
        let by_tag = !tag.is_empty() && self.coils.contains(&tag.to_ascii_uppercase());
        Command {
            on: wired || by_tag,
            potential: wired.then(|| node(a)),
        }
    }

    /// A posição depois do passo, em permilagem do curso.
    fn moved(&self, position: i32, direction: i8) -> i32 {
        let speed = if direction > 0 {
            self.cfg.advance_speed_pct
        } else {
            self.cfg.retract_speed_pct
        };
        let step =
            ((self.dt_ms as i32) * i32::from(speed) / 50).max(if self.dt_ms > 0 { 1 } else { 0 });
        match direction {
            1.. => (position + step).min(1000),
            0 => position,
            _ => (position - step).max(0),
        }
    }

    /// Se a haste passou por um fim de curso ou pela posição do meio.
    fn crossed_limit(&self, old: i32, new: i32) -> bool {
        let middle = i32::from(self.cfg.mid_pos_pct) * 10;
        (old > 50) != (new > 50)
            || (old < 950) != (new < 950)
            || ((old - middle).abs() > 50) != ((new - middle).abs() > 50)
    }

    fn step(&self, st: &mut ItemSimState) -> bool {
        let advance = self.command([0, 2], &self.cfg.coil_advance_tag);
        let retract = self.command([1, 2], &self.cfg.coil_retract_tag);
        let direction = i8::from(advance.on && !retract.on) - i8::from(retract.on && !advance.on);
        let old = st.actuator_pos_permille.clamp(0, 1000);
        let new = self.moved(old, direction);

        st.actuator_pos_permille = new;
        let at_end = (direction > 0 && old >= 1000) || (direction < 0 && old <= 0);
        st.motor_dir = if at_end { 0 } else { direction };
        st.valve_spool = direction;
        st.active = advance.on ^ retract.on;
        st.potential = (advance.potential.or(retract.potential)).unwrap_or(Potential::None);
        self.crossed_limit(old, new)
    }
}
