//! As máquinas de contínua e universais e a bancada em que se ensaiam: os enrolamentos, o veio e o
//! que o segura.
//!
//! O veio é mais um ponto da rede, que nenhum fio toca. A «tensão» dele até ao zero da folha é a
//! velocidade (rad/s), a «corrente» é o binário (N·m) e a inércia é um condensador (ver
//! `values/shaft.rs`). As peças encostadas umas às outras têm o mesmo veio.

pub mod plate;

use crate::base::tables::{HashMap, HashSet};

use super::chips::{Mounted, Sense};
use crate::model::network::NetworkGraph;
use crate::model::{SchematicItem, SimState};
use crate::sim::solver::values::{
    Circuit, Curve, Element, Error, Field, Load, Machine, Rotor, Source,
};
use crate::symbols::params::machines as keys;
use crate::symbols::params::{choice, number};
use crate::symbols::TEST_BENCH;
use plate::{Constants, Plate, RPM};

/// Onde se guarda, na energia de uma peça, a velocidade do veio (rad/s), a corrente da armadura, a
/// do campo (A) e o calor dos enrolamentos (1 é o do regime nominal).
pub(in crate::sim) const SPEED: u8 = 40;
const ARMATURE: u8 = 41;
const FIELD: u8 = 42;
pub(in crate::sim) const HEAT: u8 = 43;

/// Abaixo desta velocidade, um motor sem tensão está parado (rad/s).
const STILL: f64 = 0.01;
/// A tensão de um motor de que só se sabe a rotação em vazio (V), o binário com o rotor travado
/// (N·m) e a parte dele que se gasta em atrito.
const SMALL_VOLTS: f64 = 24.0;
const SMALL_STALL: f64 = 40.0;
const SMALL_FRICTION: f64 = 0.01;
/// O travão com a TAG de um motor segura quantas vezes o binário de rotor travado.
const BRAKE: f64 = 10.0;
/// O máximo a que a bancada leva um veio que mais nada segura (rad/s).
const FASTEST: f64 = 30_000.0 * RPM;
/// Ao fim de quanto tempo os enrolamentos chegam a 63 % do calor final (s).
const WARMING: f64 = 60.0;

/// O motor universal de campo separado, que tem um termóstato.
const WITH_THERMOSTAT: i32 = 1014;

/// Os motores de contínua e universais, pelo número da peça.
pub(in crate::sim) fn is_motor(tipo: i32) -> bool {
    matches!(tipo, 1006 | 1007 | 1013..=1016)
}

/// Como o campo está ligado.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Excitation {
    Magnet,
    Series,
    Shunt,
    Separate,
}

/// Um motor com escovas, pelos ajustes dele, e como estava no início do passo.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::sim) struct Motor {
    excitation: Excitation,
    /// Se roda ao contrário com a mesma polaridade.
    reversed: bool,
    ohms: f64,
    henries: f64,
    field: Field,
    /// O atrito dele e o binário que o segura por fora.
    friction: Load,
    outside: f64,
    inertia: f64,
    /// A velocidade, a corrente da armadura e a do campo.
    held: [f64; 3],
    /// Se a placa pede mais potência do que a corrente dá.
    impossible: bool,
    rated_amps: f64,
}

/// O que a bancada faz ao veio.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Control {
    /// Só trava, com este binário.
    Brake(f64),
    /// Empurra sempre para o mesmo lado.
    Drive(f64),
    /// Leva-o a esta velocidade (rad/s), se este binário chegar.
    Speed(f64, f64),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::sim) struct Bench {
    control: Control,
    inertia: f64,
    held: f64,
}

fn held(item: &SchematicItem, sim: &SimState, part: u8) -> f64 {
    (sim.energy.start.get(&(item.id, part)).copied()).unwrap_or(0.0)
}

impl Motor {
    pub fn of(item: &SchematicItem, sim: &SimState) -> Option<Self> {
        if !is_motor(item.tipo) {
            return None;
        }
        let read = |key| number(item, key);
        let by_plate = choice(item, keys::MODEL) != Some(keys::BY_NO_LOAD);
        let universal = matches!(item.tipo, 1013 | 1014);
        let series = matches!(item.tipo, 1013..=1015)
            || item.tipo == 1007 && choice(item, keys::DATA) == Some(keys::SERIES);
        let excitation = match item.tipo {
            1006 => Excitation::Magnet,
            1016 => Excitation::Shunt,
            1007 | 1014 => Excitation::Separate,
            _ => Excitation::Series,
        };
        let plate = || {
            Some(Plate {
                watts: read(keys::KILOWATTS)? * 1e3,
                speed: read(keys::RPM)? * RPM,
                volts: read(keys::VOLTS)?,
                amps: read(keys::AMPS)?,
                no_load: read(keys::NO_LOAD_RATIO)?,
            })
        };
        // A resistência e a reatância à frequência da placa, com os dois enrolamentos.
        let (all, reactance, plate) = if !by_plate {
            let free = read(keys::NO_LOAD_RPM)? * RPM;
            let k = SMALL_VOLTS * (1.0 - SMALL_FRICTION) / free;
            let ohms = k * SMALL_VOLTS / SMALL_STALL;
            let small = Constants {
                ohms,
                torque: k,
                friction: SMALL_FRICTION * SMALL_STALL,
                impossible: false,
            };
            let plate = Plate {
                watts: 0.0,
                speed: free,
                volts: SMALL_VOLTS,
                amps: SMALL_VOLTS / ohms,
                no_load: 1.0,
            };
            (small, 0.0, plate)
        } else if series {
            let mut plate = plate()?;
            let by_dc = !universal || choice(item, keys::DATA) == Some(keys::DC);
            let ratio = if universal {
                read(keys::AC_OVER_DC)?
            } else {
                1.0
            };
            let steady = if by_dc {
                plate.volts
            } else {
                plate.volts / ratio
            };
            // A reatância vem da tensão alternada que dá o mesmo ponto; com dados de contínua, o
            // vazio também se mede em contínua.
            let across = steady * (ratio * ratio - 1.0).sqrt() / plate.amps;
            if by_dc {
                plate.volts = steady;
            }
            let (all, _) = plate.own_flux(steady);
            (all, across, plate)
        } else {
            let plate = plate()?;
            (plate.constant_flux(), 0.0, plate)
        };
        let field = match excitation {
            Excitation::Magnet => Field::Magnet(all.torque),
            Excitation::Shunt | Excitation::Separate if !universal => {
                let (volts, rated) = (read(keys::FIELD_VOLTS)?, read(keys::FIELD_AMPS)?);
                // Uma placa de série dá o fluxo que a corrente nominal faz.
                let flux = if series {
                    all.torque * plate.amps
                } else {
                    all.torque
                };
                Field::Wound {
                    ohms: volts / rated,
                    henries: read(keys::FIELD_HENRIES)?,
                    per_amp: flux / rated,
                    rated,
                }
            }
            // O campo em série com a armadura: metade da resistência para cada um.
            _ => Field::Wound {
                ohms: all.ohms / 2.0,
                henries: match read(keys::HZ) {
                    Some(hz) => reactance / (std::f64::consts::TAU * hz) / 2.0,
                    None => read(keys::FIELD_HENRIES)?,
                },
                per_amp: all.torque,
                rated: plate.amps,
            },
        };
        let split = excitation == Excitation::Series || universal;
        Some(Self {
            excitation,
            reversed: choice(item, keys::DIRECTION) == Some(keys::LEFT),
            ohms: if split { all.ohms / 2.0 } else { all.ohms },
            henries: match (universal, field) {
                (true, Field::Wound { henries, .. }) => henries,
                _ => read(keys::HENRIES)?,
            },
            field,
            friction: Load {
                viscous: all.friction / plate.speed,
                ..Load::default()
            },
            outside: read(keys::EXTERNAL_TORQUE)?,
            inertia: read(keys::INERTIA)?,
            held: [SPEED, ARMATURE, FIELD].map(|part| held(item, sim, part)),
            impossible: all.impossible,
            rated_amps: plate.amps,
        })
    }

    /// Se a placa pede mais potência do que a corrente dela dá.
    pub fn is_impossible(&self) -> bool {
        self.impossible
    }

    /// Se o campo tem uma corrente que se veja. Só se sabe num campo com bornes próprios.
    pub fn has_field(&self, amps: f64) -> bool {
        match self.field {
            Field::Wound { rated, .. } => amps.abs() > 0.1 * rated,
            _ => true,
        }
    }

    /// Junta ao que segura o veio o travão com a mesma TAG.
    fn braked(self) -> Self {
        // O binário de rotor travado, com a corrente que a resistência deixa passar à tensão da
        // placa, não passa disto.
        let flux = match self.field {
            Field::Magnet(k) | Field::Flux(k) => k,
            Field::Wound { per_amp, rated, .. } => per_amp * rated,
        };
        let stall = flux * self.rated_amps * 30.0;
        Self {
            outside: self.outside + BRAKE * stall,
            ..self
        }
    }

    fn pins(&self) -> usize {
        match self.excitation {
            Excitation::Separate => 4,
            _ => 2,
        }
    }

    fn is_moving(&self) -> bool {
        self.held[0].abs() > STILL
    }

    fn mount(&self, c: &mut Circuit, n: &[usize]) -> Result<Mounted, Error> {
        let [shaft, zero] = [n[n.len() - 2], n[n.len() - 1]];
        let turned = |a: usize, b: usize| if self.reversed { [b, a] } else { [a, b] };
        let (armature, field) = match self.excitation {
            Excitation::Magnet => (turned(n[0], n[1]), [zero, zero]),
            Excitation::Separate => ([n[0], n[1]], [n[2], n[3]]),
            Excitation::Shunt => ([n[0], n[1]], turned(n[0], n[1])),
            Excitation::Series => {
                let inner = c.node(None);
                ([n[0], inner], turned(inner, n[1]))
            }
        };
        let rotor = Rotor {
            ohms: self.ohms,
            field: self.field,
        };
        let machine = Machine::wire(c, rotor, self.henries, armature, field, [shaft, zero])?;
        let device = machine.device();
        let mut stores = Vec::new();
        for (coil, (part, amps)) in
            (machine.coils().into_iter()).zip([(ARMATURE, self.held[1]), (FIELD, self.held[2])])
        {
            stores.extend(coil.map(|branch| (part, branch, false, amps)));
        }
        let mass = c.connect(shaft, zero, Element::Capacitor(self.inertia))?;
        stores.push((SPEED, mass, true, self.held[0]));
        c.spin(shaft, self.held[0])?;

        // O que sai pela ponta do veio é o que a máquina faz menos o atrito dela.
        let mut torque = vec![Sense::Into(device, rotor.pins() - 2)];
        if self.friction != Load::default() {
            let friction = c.device(&[shaft, zero], Curve::Load(self.friction))?;
            torque.push(Sense::Into(friction, 0));
        }
        if self.outside > 0.0 {
            let load = Load {
                dry: self.outside,
                ..Load::default()
            };
            c.device(&[shaft, zero], Curve::Load(load))?;
        }
        let back = usize::from(self.reversed);
        let ports = match self.excitation {
            Excitation::Magnet => vec![vec![Sense::Into(device, back)], torque],
            Excitation::Series => vec![vec![Sense::Into(device, 0)], torque],
            Excitation::Shunt => vec![
                vec![Sense::Into(device, 0), Sense::Into(device, 2 + back)],
                torque,
            ],
            Excitation::Separate => vec![
                vec![Sense::Into(device, 0)],
                vec![Sense::Into(device, 2)],
                torque,
            ],
        };
        Ok(Mounted {
            devices: Vec::new(),
            ports,
            stores,
        })
    }
}

impl Bench {
    fn of(item: &SchematicItem, sim: &SimState) -> Option<Self> {
        if item.tipo != TEST_BENCH {
            return None;
        }
        let read = |key| number(item, key);
        let most = read(keys::MOST_TORQUE)?;
        let torque = read(keys::TORQUE)?.clamp(-most, most);
        Some(Self {
            control: match choice(item, keys::CONTROL) {
                Some(keys::DRIVE) => Control::Drive(torque),
                Some(keys::SPEED) => Control::Speed(read(keys::BENCH_RPM)? * RPM, most),
                _ => Control::Brake(torque.abs()),
            },
            inertia: read(keys::INERTIA)?,
            held: held(item, sim, SPEED),
        })
    }

    fn mount(&self, c: &mut Circuit, n: &[usize]) -> Result<Mounted, Error> {
        let [shaft, zero] = [n[0], n[1]];
        let mass = c.connect(shaft, zero, Element::Capacitor(self.inertia))?;
        c.spin(shaft, self.held)?;
        let dry = |dry| {
            Curve::Load(Load {
                dry,
                ..Load::default()
            })
        };
        let torque = match self.control {
            Control::Brake(torque) if torque > 0.0 => {
                Some(Sense::Into(c.device(&[shaft, zero], dry(torque))?, 0))
            }
            Control::Drive(torque) if torque != 0.0 => {
                let source = c.current_source((shaft, zero), torque, FASTEST)?;
                Some(Sense::Source(source))
            }
            Control::Speed(speed, most) => {
                let asked = c.node(Some(Source::Dc(speed)));
                c.spin(asked, speed)?;
                Some(Sense::Into(c.device(&[shaft, asked], dry(most))?, 0))
            }
            _ => None,
        };
        Ok(Mounted {
            devices: Vec::new(),
            ports: vec![torque.into_iter().collect()],
            stores: vec![(SPEED, mass, true, self.held)],
        })
    }

    /// Se mexe um veio que estava parado.
    fn drives(&self) -> bool {
        match self.control {
            Control::Brake(_) => false,
            Control::Drive(torque) => torque != 0.0,
            Control::Speed(speed, _) => speed != 0.0,
        }
    }
}

/// O que está encostado a um veio.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::sim) enum Turning {
    Motor(Motor),
    Bench(Bench),
}

impl Turning {
    pub fn of(item: &SchematicItem, sim: &SimState) -> Option<Self> {
        let motor = || Some(Self::Motor(Motor::of(item, sim)?));
        motor().or_else(|| Some(Self::Bench(Bench::of(item, sim)?)))
    }

    /// Os bornes elétricos.
    pub fn pins(&self) -> usize {
        match self {
            Self::Motor(motor) => motor.pins(),
            Self::Bench(_) => 0,
        }
    }

    /// Os caminhos da corrente e, no fim, o veio até ao zero.
    pub fn ports(&self) -> &'static [(usize, usize)] {
        match self.pins() {
            0 => &[(0, 1)],
            2 => &[(0, 1), (2, 3)],
            _ => &[(0, 1), (2, 3), (4, 5)],
        }
    }

    /// Se mexe o veio ou dá corrente sem ninguém a alimentar.
    pub fn feeds(&self) -> bool {
        match self {
            Self::Motor(motor) => motor.is_moving(),
            Self::Bench(bench) => bench.drives() || bench.held.abs() > STILL,
        }
    }

    pub(super) fn mount(&self, c: &mut Circuit, n: &[usize]) -> Result<Mounted, Error> {
        match self {
            Self::Motor(motor) => motor.mount(c, n),
            Self::Bench(bench) => bench.mount(c, n),
        }
    }

    /// Onde se guarda cada parte da energia, e a que fica se o bloco dela não se calcular.
    pub fn kept(&self) -> Vec<(u8, f64)> {
        let moving = |value: f64| if self.feeds() { value } else { 0.0 };
        match self {
            Self::Motor(motor) => ([SPEED, ARMATURE, FIELD].into_iter())
                .zip(motor.held.map(moving))
                .collect(),
            Self::Bench(bench) => vec![(SPEED, moving(bench.held))],
        }
    }
}

/// As peças encostadas a um veio, pela ordem da folha, e o nó do veio de cada uma.
pub(super) struct Shafts {
    nodes: HashMap<usize, usize>,
    /// As que não entram na conta, por imporem duas velocidades ao mesmo veio, duas a duas.
    pub conflicts: Vec<(i32, i32)>,
    /// As TAGs com um travão aplicado.
    braked: HashSet<String>,
}

fn tag_of(item: &SchematicItem) -> String {
    item.tag.trim().to_uppercase()
}

impl Shafts {
    /// `extra` dá um nó novo por cada veio.
    pub fn new(
        items: &[SchematicItem],
        sim: &SimState,
        graph: &NetworkGraph,
        mut extra: impl FnMut() -> usize,
    ) -> Self {
        let mut of_group: HashMap<usize, usize> = HashMap::default();
        let mut nodes = HashMap::default();
        // As bancadas que impõem uma velocidade: o veio, a peça e a velocidade.
        let mut asked: Vec<(usize, i32, f64)> = Vec::new();
        for (idx, item) in items.iter().enumerate() {
            if !is_motor(item.tipo) && item.tipo != TEST_BENCH {
                continue;
            }
            let group = graph.shafts.get(&idx).and_then(|ports| ports.first());
            let node = match group {
                Some(&group) => *of_group.entry(group).or_insert_with(&mut extra),
                None => extra(),
            };
            nodes.insert(idx, node);
            if let Some(Control::Speed(speed, _)) = Bench::of(item, sim).map(|b| b.control) {
                asked.push((node, item.id, speed));
            }
        }
        let mut conflicts = Vec::new();
        for (i, a) in asked.iter().enumerate() {
            for b in &asked[i + 1..] {
                if a.0 == b.0 && a.2 != b.2 {
                    conflicts.push((a.1.min(b.1), a.1.max(b.1)));
                }
            }
        }
        // Uma TAG com vários travões fica solta se um deles tiver tensão.
        let brakes = || items.iter().filter(|item| item.tipo == 1009);
        let released = |item: &&SchematicItem| sim.get(item.id).brake_released;
        let mut braked: HashSet<String> = brakes().map(tag_of).collect();
        for tag in brakes().filter(released).map(tag_of) {
            braked.remove(&tag);
        }
        braked.remove("");
        Self {
            nodes,
            conflicts,
            braked,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// O que a peça é e o nó do veio dela, se entra na conta.
    pub fn part(
        &self,
        idx: usize,
        item: &SchematicItem,
        sim: &SimState,
    ) -> Option<(Turning, usize)> {
        let node = *self.nodes.get(&idx)?;
        let clashes = |&(a, b): &(i32, i32)| a == item.id || b == item.id;
        if self.conflicts.iter().any(clashes) {
            return None;
        }
        let part = match Turning::of(item, sim)? {
            Turning::Motor(motor) if self.braked.contains(&tag_of(item)) => {
                Turning::Motor(motor.braked())
            }
            part => part,
        };
        Some((part, node))
    }
}

/// O calor dos enrolamentos ao fim do passo, em partes do que têm em regime nominal. Vazio numa
/// peça sem termóstato.
pub(super) fn heat(item: &SchematicItem, sim: &SimState, amps: f64) -> Option<f64> {
    if item.tipo != WITH_THERMOSTAT {
        return None;
    }
    let rated = number(item, keys::AMPS)?;
    let start = held(item, sim, HEAT);
    let end = (amps / rated).powi(2);
    Some(end + (start - end) * (-sim.energy.step / WARMING).exp())
}
