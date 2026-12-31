//! As peças de controlo na rede da folha: os blocos, o PID e a placa de estado.
//!
//! Quem as calcula é o [`Board`] da bancada. Aqui diz-se que bloco é cada peça, e segue-se o
//! circuito com um relógio que não depende da velocidade da simulação.

use crate::base::tables::HashMap;

use super::chips::{Chip, Mounted, Sense};
use super::solve::Parts;
use super::{Pair, Points, Rail};
use crate::model::{SchematicItem, SimState};
use crate::sim::solver::blocks::{Block, Board, Kind, Pid, Rails, Rules, Servo, State, Supply};
use crate::sim::solver::signals::Span;
use crate::sim::solver::values::{Circuit, Element, Error};
use crate::symbols::control::{self as parts, Element as Does, Pins, Supply as From};
use crate::symbols::params::control as keys;
use crate::symbols::params::lamps::LEAST_VOLTS;
use crate::symbols::params::{choice, number};

/// De quanto em quanto tempo se amostra (s). Todos os passos da simulação são múltiplos disto.
pub(super) const PERIOD: f64 = 5e-4;
/// A resistência de cada borne da alimentação para o zero (Ω): uma alimentação simétrica sem ligação
/// à folha fica com o zero a meio.
const RAIL_OHMS: f64 = 1e7;
/// O filtro da derivada do PID (s). A ficha não o dá.
const PID_FILTER: f64 = 1e-3;

/// Onde se guarda, com a energia da peça, o estado do bloco (quatro números) e o que ele mostrou.
const STATE: u8 = 60;
const OUT: u8 = 64;
/// Até onde a saída podia ir (V). Zero sem alimentação.
const REACH: u8 = 65;
/// Se as saídas não assentaram, por dependerem umas das outras.
const STUCK: u8 = 66;
/// Se um comparador está ligado.
pub(in crate::sim::solver) const ON: u8 = 67;

/// Uma peça de controlo da folha, com o estado do início do passo.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::sim::solver) struct Control {
    pins: Pins,
    /// Vazio com ajustes que não servem, como um limitador sem gama de entrada.
    law: Option<Kind>,
    efficiency: f64,
    least: f64,
    /// Se há alguma coisa ligada a cada borne da alimentação.
    plugged: [bool; 2],
    state: State,
    out: f64,
}

/// O que uma peça de controlo tem no fim do passo.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(in crate::sim) struct Shown {
    pub out: f64,
    pub reach: f64,
    pub stuck: bool,
}

/// O que uma peça mostra, do que ficou guardado com a energia.
pub(in crate::sim) fn shown(sim: &SimState, item: i32) -> Shown {
    let read = |part| (sim.electric.stored.get(&(item, part)).copied()).unwrap_or(0.0);
    Shown {
        out: read(OUT),
        reach: read(REACH),
        stuck: read(STUCK) != 0.0,
    }
}

/// Se a peça tinha alimentação no fim do passo.
pub(super) fn works(stored: &HashMap<(i32, u8), f64>, item: i32) -> bool {
    stored.get(&(item, REACH)).is_some_and(|reach| *reach > 0.0)
}

fn law(item: &SchematicItem) -> Option<Kind> {
    let read = |key: &str| number(item, key).unwrap_or(0.0);
    let sum = |weights, offset| Kind::Sum { weights, offset };
    let limits = match choice(item, keys::MODE) {
        Some(keys::TO_POSITIVE) => [0.0, 10.0],
        _ => [-10.0, 10.0],
    };
    let ms = |key| read(key) / 1e3;
    Some(match (item.tipo, parts::element(item.tipo)) {
        (parts::PID, _) => Kind::Pid(Pid::new(Rules {
            kp: read(keys::PID[0]),
            ki: read(keys::PID[1]),
            kd: ms(keys::PID[2]),
            filter: PID_FILTER,
            limits,
            offset: read(keys::OFFSET),
            holds_at_limit: true,
            ..Rules::default()
        })),
        (parts::STATE, _) => {
            let [error, speed, acceleration] = keys::STATE.map(read);
            let gains = [error, speed / 1e3, acceleration / 1e6];
            Kind::Servo(Servo::new(
                gains,
                read(keys::TOTAL),
                read(keys::OFFSET),
                limits,
            ))
        }
        (_, does) => match does? {
            Does::Sum => sum([1.0; 3], read(keys::OFFSET)),
            Does::Difference => sum([1.0, -1.0, 0.0], 0.0),
            Does::Gain => sum([read(keys::GAIN), 0.0, 0.0], 0.0),
            Does::Derivative => Kind::Slope {
                gain: ms(keys::GAIN),
                seconds: ms(keys::FILTER),
            },
            Does::Integral => Kind::Integrator {
                gain: read(keys::GAIN),
                start: 0.0,
            },
            Does::Lag => Kind::Lag {
                gain: read(keys::GAIN),
                seconds: read(keys::SECONDS),
            },
            Does::SecondOrder => Kind::SecondOrder {
                gain: read(keys::GAIN),
                seconds: read(keys::SECONDS),
                damping: read(keys::DAMPING),
            },
            Does::Hysteresis => {
                // Sem histerese, uma entrada a zero fica como está.
                let half = read(keys::HYSTERESIS).max(f64::MIN_POSITIVE);
                let end = |key| number(item, key);
                Kind::Switch {
                    on: half,
                    off: -half,
                    low: end(keys::OUTPUT[0]).unwrap_or(-SATURATED),
                    high: end(keys::OUTPUT[1]).unwrap_or(SATURATED),
                    starts_on: false,
                }
            }
            Does::Limiter => {
                let (from, to) = match choice(item, keys::MODE) {
                    Some(keys::MANUAL) => (keys::INPUT.map(read), keys::OUTPUT.map(read)),
                    _ => ([-10.0, 10.0], limits),
                };
                match to[0] == to[1] {
                    // Uma gama de saída vazia é um valor só.
                    true if from[0] != from[1] => sum([0.0; 3], to[0]),
                    _ => Kind::Map(Span::new(from, to)?),
                }
            }
        },
    })
}

/// A saída de um bloco que vai até onde a alimentação deixar (V).
const SATURATED: f64 = 1e6;

impl Control {
    pub fn of(item: &SchematicItem, sim: &SimState) -> Option<Self> {
        let pins = Pins::of(item.tipo).filter(|_| item.tipo != parts::COMPARATOR)?;
        let kept = |part| (sim.energy.start.get(&(item.id, part)).copied()).unwrap_or(0.0);
        Some(Self {
            pins,
            law: law(item),
            efficiency: number(item, keys::EFFICIENCY).unwrap_or(1.0),
            least: number(item, LEAST_VOLTS).unwrap_or(0.0),
            plugged: [true; 2],
            state: std::array::from_fn(|k| kept(STATE + k as u8)),
            out: kept(OUT),
        })
    }

    /// Quantos bornes tem.
    pub fn pins(&self) -> usize {
        self.pins.out() + 1
    }

    /// Se o zero dela é o da folha.
    pub fn is_grounded(&self) -> bool {
        self.pins.supply != From::Card
    }

    /// O ponto da saída.
    pub fn output(&self) -> usize {
        self.pins.out()
    }

    /// Os caminhos da corrente: a saída, as entradas e a alimentação, todos para o zero dela.
    pub fn ports(&self) -> &'static [(usize, usize)] {
        match (self.pins.supply, self.pins.inputs) {
            (From::Rails, 1) => &[(3, 4), (2, 4), (0, 4), (1, 4)],
            (From::Rails, 2) => &[(4, 5), (2, 5), (3, 5), (0, 5), (1, 5)],
            (From::Rails, _) => &[(5, 6), (2, 6), (3, 6), (4, 6), (0, 6), (1, 6)],
            (From::Card, _) => &[(4, 1), (2, 1), (3, 1), (0, 1)],
            (From::None, 1) => &[(1, 2), (0, 2)],
            (From::None, 2) => &[(2, 3), (0, 3), (1, 3)],
            (From::None, _) => &[(3, 4), (0, 4), (1, 4), (2, 4)],
        }
    }

    /// O que fica guardado de uma peça que não entrou em conta nenhuma: o estado, sem saída.
    pub fn kept(&self) -> impl Iterator<Item = (u8, f64)> {
        let state = (0..).map(|k| STATE + k).zip(self.state);
        state.chain([(OUT, 0.0), (REACH, 0.0), (STUCK, 0.0)])
    }

    fn supply(&self, nodes: &[usize]) -> Supply {
        match self.pins.supply {
            From::Rails => {
                let end = |k: usize| self.plugged[k].then_some(nodes[k]);
                Supply::Rails(Rails {
                    plus: end(0),
                    minus: end(1),
                    efficiency: self.efficiency,
                    least: self.least,
                })
            }
            From::Card => Supply::Card {
                plus: nodes[0],
                zero: nodes[1],
                least: self.least,
            },
            From::None => Supply::Ideal,
        }
    }
}

/// Vê que bornes de alimentação não têm nada ligado. Outro bloco ou um voltímetro não contam: não
/// dão tensão.
pub(super) fn plug(all: &mut Parts, points: &Points, rails: &[Rail], pairs: &[Pair]) {
    use super::chips::Kind::Control as Block;
    let is_block = |chip: &Chip| matches!(chip.kind, Block(_));
    if !all.chips.iter().any(is_block) {
        return;
    }
    let mut fed = vec![false; points.count];
    let nodes = (rails.iter().map(|r| r.node)).chain(pairs.iter().flat_map(|p| [p.plus, p.minus]));
    for p in nodes.map(|node| points.at(node)) {
        fed[p] = true;
    }
    let branches = all.branches.iter().filter(|b| !b.meter);
    let others = all.chips.iter().filter(|c| !is_block(c));
    let touched = (branches.flat_map(|b| [b.a, b.b]))
        .chain(all.couples.iter().flat_map(|c| c.pins))
        .chain(others.flat_map(|c| c.pins.iter().copied()));
    for p in touched {
        fed[p] = true;
    }
    for chip in &mut all.chips {
        if let Block(control) = &mut chip.kind {
            control.plugged = [0, 1].map(|k| fed[chip.pins[k]]);
        }
    }
}

/// As peças de controlo de um bloco da rede, todas com o mesmo relógio.
#[derive(Default)]
pub(super) struct Desk {
    board: Option<Board>,
    /// O número de cada peça, o estado do início do passo e a saída.
    kept: Vec<(i32, State, f64)>,
    /// Se cada uma tem ajustes que sirvam.
    works: Vec<bool>,
    awake: bool,
    /// Só se quer a leitura: o estado não anda.
    pub frozen: bool,
    stuck: bool,
}

impl Desk {
    pub fn is_empty(&self) -> bool {
        self.board.is_none()
    }

    /// Põe a peça no circuito, com os nós pela ordem dos bornes e o zero no fim.
    pub fn add(
        &mut self,
        c: &mut Circuit,
        control: &Control,
        (item, nodes): (i32, &[usize]),
    ) -> Result<Mounted, Error> {
        let pins = control.pins;
        let zero = match control.is_grounded() {
            true => nodes[pins.out() + 1],
            false => nodes[1],
        };
        let block = control.law.and_then(Block::new);
        self.works.push(block.is_some());
        // Com ajustes que não servem, a saída fica a zero.
        let nothing = Kind::Sum {
            weights: [0.0; 3],
            offset: 0.0,
        };
        let block = block.or_else(|| Block::new(nothing));
        let block = block.expect("uma soma de zeros serve sempre");
        let inputs = std::array::from_fn(|k| (k < pins.inputs).then(|| nodes[pins.first + k]));
        let new = || Board::new(PERIOD, zero).expect("o período é positivo");
        let board = self.board.get_or_insert_with(new);
        let at = board.add(c, block, inputs, nodes[pins.out()], control.supply(nodes))?;
        self.kept.push((item, control.state, control.out));
        let paths = board.paths(at);
        let mut ports = vec![vec![Sense::Out(paths.out)]];
        ports.extend(
            paths
                .inputs
                .iter()
                .flatten()
                .map(|i| vec![Sense::Branch(*i)]),
        );
        // O que cada borne da alimentação dá: ao zero, por uma resistência, e à saída.
        if pins.supply == From::Rails {
            let senses = [Sense::Branch as fn(usize) -> Sense, Sense::Out];
            for (k, sense) in senses.into_iter().enumerate() {
                let load = c.connect(nodes[k], zero, Element::Resistor(RAIL_OHMS))?;
                let drawn = paths.draws[k].map(sense);
                ports.push([Sense::Branch(load)].into_iter().chain(drawn).collect());
            }
        } else if let [Some(drawn), _] = paths.draws {
            ports.push(vec![Sense::Branch(drawn)]);
        }
        Ok(Mounted {
            devices: Vec::new(),
            ports,
            stores: Vec::new(),
        })
    }

    /// Antes de um intervalo de `dt` segundos: recomeça de onde estava e faz andar o estado, com as
    /// entradas de agora paradas até ao fim dele.
    pub fn before(&mut self, c: &mut Circuit, dt: f64) -> Option<()> {
        if !std::mem::replace(&mut self.awake, true) {
            let kept: Vec<_> = self
                .kept
                .iter()
                .map(|&(_, state, out)| (state, out))
                .collect();
            self.board.as_mut()?.resume(c, &kept).ok()?;
            self.settle(c);
        }
        let board = self.board.as_mut()?;
        match self.frozen {
            true => board.draw(c).ok(),
            false => board.advance(c, dt).ok(),
        }
    }

    /// No fim do intervalo: as saídas com as entradas de agora.
    pub fn settle(&mut self, c: &mut Circuit) {
        let settled = self.board.as_mut().map(|board| board.settle(c));
        self.stuck = matches!(settled, Some(Err(_)));
    }

    /// O estado de cada peça e o que ela mostra.
    pub fn stored(&self, c: &Circuit) -> Vec<((i32, u8), f64)> {
        let Some(board) = &self.board else {
            return Vec::new();
        };
        let one = |(at, &(item, ..)): (usize, &(i32, State, f64))| {
            let state = (0..).map(|k| STATE + k).zip(board.state(at));
            let reach = board.reach(at, c).filter(|_| self.works[at]);
            let shown = [
                (OUT, board.output(at).sample.value),
                (REACH, reach.unwrap_or(0.0)),
                (STUCK, f64::from(self.stuck)),
            ];
            (state.chain(shown)).map(move |(part, value)| ((item, part), value))
        };
        self.kept.iter().enumerate().flat_map(one).collect()
    }
}

/// Em quantos intervalos se divide um passo que pede `wanted` por outras razões: o período de
/// amostragem, ou uma fração inteira dele.
pub(super) fn samples(step: f64, wanted: f64) -> f64 {
    let periods = (step / PERIOD).round().max(1.0);
    periods * (wanted / periods).ceil().max(1.0)
}

/// Se há peças de controlo na folha: aí a tensão de um sensor não salta de passo para passo.
pub(in crate::sim::solver) fn any(items: &[SchematicItem]) -> bool {
    (items.iter()).any(|i| parts::is_one(i.tipo) && i.tipo != parts::COMPARATOR)
}
