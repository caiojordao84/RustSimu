//! Os motores elétricos (1000–1016), o travão que os segura (1009) e a bancada (1017).
//!
//! Cada motor diz se roda, para que lado e como, só com a tensão nos bornes e as pontes entre
//! eles. Os de corrente alternada estão em [`windings`], os de passo em [`stepper`] e os de escovas em
//! [`brushed`].

mod brushed;
mod stepper;
mod windings;

use crate::base::tables::HashMap;

use crate::model::network::NetworkGraph;
use crate::model::{ItemSimState, MotorMode, Potential, SchematicItem, SimState};
use crate::sim::solver::has_voltage_diff;
use crate::symbols::config::turns;
use crate::symbols::TEST_BENCH;

/// O que a tensão nos bornes manda um motor fazer.
enum Running {
    Stopped,
    /// Tensão que o motor não aceita: falta uma fase ou os dois enrolamentos estão ligados.
    Fault,
    On {
        dir: i8,
        mode: MotorMode,
        /// A velocidade a mostrar, se o motor a souber.
        level: Option<i32>,
    },
}

impl Running {
    fn on(dir: i8, mode: MotorMode) -> Self {
        Self::On {
            dir,
            mode,
            level: None,
        }
    }

    fn at_level(dir: i8, mode: MotorMode, level: i32) -> Self {
        Self::On {
            dir,
            mode,
            level: Some(level),
        }
    }

    /// Escreve-o no estado da peça. O travão aplicado segura o motor que rodaria.
    fn apply(self, s: &mut ItemSimState, held: bool) {
        match self {
            Self::On { .. } if held => {
                s.active = false;
                s.motor_dir = 0;
                s.motor_mode = MotorMode::Braked;
            }
            Self::On { dir, mode, level } => {
                s.active = true;
                s.fault = false;
                s.motor_dir = dir;
                s.motor_mode = mode;
                if let Some(level) = level {
                    s.drive_level_tenths = level;
                }
            }
            Self::Stopped | Self::Fault => {
                s.active = false;
                s.fault = matches!(self, Self::Fault);
                s.motor_dir = 0;
                s.motor_mode = MotorMode::Off;
            }
        }
    }
}

/// Os bornes de um motor: a tensão em cada um e quais estão ligados entre si.
struct Terminals<'a> {
    pins: &'a [usize],
    potentials: &'a [Potential],
    groups: &'a [usize],
    /// O mesmo que `groups`, sem as resistências do rotor.
    groups_without_resistors: &'a [usize],
}

impl Terminals<'_> {
    fn at(&self, pin: usize) -> Potential {
        self.potentials[self.pins[pin]]
    }

    fn three(&self, first: usize) -> [Potential; 3] {
        [0, 1, 2].map(|i| self.at(first + i))
    }

    /// Os três bornes a partir de `first` estão em ponte.
    fn bridged(&self, first: usize) -> bool {
        all_together(self.groups, &self.pins[first..first + 3])
    }

    fn bridged_without_resistors(&self, first: usize) -> bool {
        all_together(self.groups_without_resistors, &self.pins[first..first + 3])
    }
}

fn all_together(groups: &[usize], nodes: &[usize]) -> bool {
    nodes.windows(2).all(|two| groups[two[0]] == groups[two[1]])
}

/// Os aparelhos que alimentam motores e a velocidade de cada um, pelo grupo de nós da saída.
#[derive(Default)]
struct DriveOutputs {
    inverters: HashMap<usize, i32>,
    soft_starters: HashMap<usize, i32>,
}

impl DriveOutputs {
    fn of(
        items: &[SchematicItem],
        sim: &SimState,
        network: &NetworkGraph,
        groups: &[usize],
    ) -> Self {
        let mut outputs = Self::default();
        for (idx, item) in items.iter().enumerate() {
            let Some(p) = network.item_pin_nodes.get(&idx) else {
                continue;
            };
            let st = sim.get(item.id);
            let level = st.drive_level_tenths;
            match item.tipo {
                1053 if p.len() >= 6 && level > 0 => {
                    outputs.soft_starters.insert(groups[p[3]], level);
                }
                1054 | 1055 if p.len() >= 6 && st.active && level > 0 => {
                    outputs.inverters.insert(groups[p[3]], level);
                }
                _ => {}
            }
        }
        outputs
    }

    /// Mostra num motor trifásico já a rodar a velocidade do aparelho que o alimenta.
    fn show_speed(&self, s: &mut ItemSimState, group: usize) {
        if let Some(&hz) = self.inverters.get(&group) {
            s.motor_mode = MotorMode::VfdDrive;
            // 50,0 Hz (500) dão 1500 rpm.
            s.drive_level_tenths = (hz * 3).max(0);
        } else if let Some(&percent) = self.soft_starters.get(&group) {
            if percent < 1000 {
                s.motor_mode = MotorMode::SoftStarting;
            }
            s.drive_level_tenths = percent;
        }
    }
}

/// Diz que motores e travões trabalham, com a tensão que a rede tem no fim do passo.
pub(super) fn run_motors(
    items: &[SchematicItem],
    sim: &mut SimState,
    network: &NetworkGraph,
    adj: &[Vec<usize>],
    potentials: &[Potential],
) {
    let groups = connected_groups(adj);
    let groups_without_resistors = connected_groups(&without_rotor_resistors(items, network, adj));
    let brakes = release_brakes(items, sim, network, potentials);
    let outputs = DriveOutputs::of(items, sim, network, &groups);

    for (idx, item) in items.iter().enumerate() {
        if item.tipo == TEST_BENCH {
            brushed::show_bench(items, idx, sim, network);
        }
        let Some(pins) = network.item_pin_nodes.get(&idx) else {
            continue;
        };
        if !turns(item.tipo) {
            continue;
        }
        let t = Terminals {
            pins,
            potentials,
            groups: &groups,
            groups_without_resistors: &groups_without_resistors,
        };
        if matches!(item.tipo, 1011 | 1012) {
            if pins.len() >= 4 {
                let phase = stepper::phase(item.tipo, &t);
                stepper::advance(sim.get_mut(item.id), phase);
            }
            continue;
        }
        // O travão segura o motor com a mesma TAG enquanto não tem tensão.
        let held = brakes.get(&item.tag.trim().to_uppercase()) == Some(&false);
        if brushed::is_brushed(item.tipo) {
            brushed::show(item, sim, held);
            continue;
        }
        let running = windings::running(item.tipo, &t);
        match item.tipo {
            1000 | 1001 => {
                if let Some(running) = running {
                    running.apply(sim.get_mut(item.id), false);
                }
                let Some(&first) = pins.first() else {
                    continue;
                };
                let s = sim.get_mut(item.id);
                if s.active && held {
                    s.active = false;
                    s.motor_dir = 0;
                    s.motor_mode = MotorMode::Braked;
                    s.drive_level_tenths = 0;
                } else if s.active {
                    outputs.show_speed(s, groups[first]);
                }
            }
            // O travão não atua no motor monofásico simples.
            1002 => {
                if let Some(running) = running {
                    running.apply(sim.get_mut(item.id), false);
                }
            }
            _ => {
                if let Some(running) = running {
                    running.apply(sim.get_mut(item.id), held);
                }
            }
        }
    }
}

/// Solta os travões (1009) com tensão. Devolve, por TAG, se algum está solto.
fn release_brakes(
    items: &[SchematicItem],
    sim: &mut SimState,
    network: &NetworkGraph,
    potentials: &[Potential],
) -> HashMap<String, bool> {
    let mut brakes: HashMap<String, bool> = HashMap::default();
    for (idx, item) in items.iter().enumerate() {
        if item.tipo != 1009 {
            continue;
        }
        let Some(p) = network.item_pin_nodes.get(&idx) else {
            continue;
        };
        let released = p.len() >= 2 && has_voltage_diff(potentials[p[0]], potentials[p[1]]);
        let s = sim.get_mut(item.id);
        s.active = released;
        s.brake_released = released;
        s.potential = if released {
            potentials[p[0]]
        } else {
            Potential::None
        };
        let tag = item.tag.trim().to_uppercase();
        if !tag.is_empty() {
            *brakes.entry(tag).or_default() |= released;
        }
    }
    brakes
}

/// O grupo de cada nó: dois nós no mesmo grupo estão ligados.
fn connected_groups(adj: &[Vec<usize>]) -> Vec<usize> {
    let mut groups = vec![usize::MAX; adj.len()];
    let mut next = 0;
    for start in 0..adj.len() {
        if groups[start] != usize::MAX {
            continue;
        }
        groups[start] = next;
        let mut stack = vec![start];
        while let Some(node) = stack.pop() {
            for &other in &adj[node] {
                if groups[other] == usize::MAX {
                    groups[other] = next;
                    stack.push(other);
                }
            }
        }
        next += 1;
    }
    groups
}

/// A rede sem as resistências trifásicas (1051), para ver se o rotor está em curto-circuito direto.
fn without_rotor_resistors(
    items: &[SchematicItem],
    network: &NetworkGraph,
    adj: &[Vec<usize>],
) -> Vec<Vec<usize>> {
    let mut clean = adj.to_vec();
    for (idx, item) in items.iter().enumerate() {
        if item.tipo != 1051 {
            continue;
        }
        let Some(p) = network.item_pin_nodes.get(&idx) else {
            continue;
        };
        for (a, b) in [(0, 3), (1, 4), (2, 5)] {
            if a < p.len() && b < p.len() {
                clean[p[a]].retain(|&v| v != p[b]);
                clean[p[b]].retain(|&v| v != p[a]);
            }
        }
    }
    clean
}

/// Roda o veio dos motores contínuos, para a seta do desenho. A velocidade é ilustrativa: uma
/// volta em 2 s; nos motores de duas velocidades, a alta anda ao dobro da baixa. Os motores de
/// passo avançam 90° por pulso em [`stepper::advance`].
pub(super) fn turn_motor_shafts(items: &[SchematicItem], sim: &mut SimState, dt_ms: u64) {
    /// Mais do que isto num só passo da simulação e deixava de se perceber o sentido.
    const LARGEST_STEP: i32 = 600;
    for item in items {
        if !turns(item.tipo) || matches!(item.tipo, 1011 | 1012) {
            continue;
        }
        let state = sim.get(item.id);
        if state.motor_dir == 0 {
            continue;
        }
        let degrees_per_second = match state.motor_mode {
            MotorMode::LowSpeed => 120,
            MotorMode::HighSpeed => 240,
            // Um motor muito lento mostra-se à velocidade dele.
            MotorMode::DcDrive => (6 * state.drive_level_tenths).min(180),
            _ => 180,
        };
        let step = (dt_ms.min(1000) as i32 * degrees_per_second / 100).min(LARGEST_STEP);
        let angle = state.stepper_angle_tenths + i32::from(state.motor_dir) * step;
        sim.get_mut(item.id).stepper_angle_tenths = angle.rem_euclid(3600);
    }
}
