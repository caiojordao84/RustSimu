//! Os pontos que nenhuma fonte fixa: a soma das correntes que saem de cada um é zero.
//!
//! Os pontos de tensão conhecida separam a rede em blocos pequenos, que se resolvem à parte. A
//! parte contínua e a alternada têm as mesmas resistências e resolvem-se de uma vez.

mod colour;
mod readings;

use crate::base::tables::{HashMap, HashSet};

use super::block::{Block, Members};
use super::chips::{Chip, Kind};
use super::machines::{self, Shafts};
use super::parts::meters::{follows, is_silent, is_tester, partner};
use super::parts::{cores, elements, is_on, is_resistive, Element, Windings, THREE_PHASE};
use super::timed::{measure, Clock, Done, Feed, Found};
use super::{controls, find, Known, Pair, Points, Rail, Reference, Trees, SAME};
use crate::model::network::{BranchReading, Energy, Level, NetworkGraph, Track};
use crate::model::{Potential, SchematicItem, SimState};
use crate::sim::instruments::is_instrument;
use crate::sim::rules::fuses;
use crate::symbols::config::fused_poles;

/// Tensão a partir da qual um circuito só com energia guardada se mostra ligado (V).
const CHARGED: f64 = 0.1;
/// Uma corrente que já conta como passagem (A).
const FLOWS: f64 = 1e-6;

/// Um polo de uma peça entre dois pontos.
pub(super) struct Branch {
    pub item: i32,
    pub a: usize,
    pub b: usize,
    pub element: Element,
    pub siemens: f64,
    resistive: bool,
    /// Num fusível, qual dos polos.
    pub pole: Option<u8>,
    /// Os lugares dos dois bornes na peça.
    pub ends: (u8, u8),
    /// Quanto do passo um aparelho quer ver ponto a ponto (s).
    pub follow: Option<f64>,
    /// Na corrente de um wattímetro, o ramo da tensão.
    pub partner: Option<usize>,
    /// É de um aparelho de medida.
    pub meter: bool,
    /// É de um aparelho que ensaia com a corrente dele.
    tester: bool,
    reading: Option<BranchReading>,
}

/// Um transformador: os pontos do primário e os do secundário.
pub(super) struct Couple {
    pub item: i32,
    /// Qual dos três núcleos de um transformador trifásico.
    pub core: u8,
    pub pins: [usize; 4],
    pub windings: Windings,
    /// Quanto a ligação dos enrolamentos aumenta a tensão, além das espiras.
    lift: f64,
    reading: Option<[BranchReading; 2]>,
}

impl Couple {
    /// Os de uma peça, um por núcleo. Aos pontos dos bornes seguem-se os centros das estrelas.
    fn all_of(item: &SchematicItem, nodes: &[usize]) -> Vec<Self> {
        let Some(windings) = Windings::of(item) else {
            return Vec::new();
        };
        let (cores, lift) = cores(item);
        (cores.iter().enumerate())
            .filter(|(_, ends)| ends.iter().all(|&end| end < nodes.len()))
            .map(|(core, ends)| Self {
                item: item.id,
                core: core as u8,
                pins: ends.map(|end| nodes[end]),
                windings,
                lift,
                reading: None,
            })
            .collect()
    }

    /// As pontas do primário e as do secundário.
    pub fn sides(&self) -> [(usize, usize); 2] {
        let [a, b, c, d] = self.pins;
        [(a, b), (c, d)]
    }
}

/// O que há na folha entre os pontos.
pub(super) struct Parts {
    pub branches: Vec<Branch>,
    pub couples: Vec<Couple>,
    pub chips: Vec<Chip>,
}

/// O que se sabe de um ponto antes da conta.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Place {
    Fixed(Reference, Level),
    /// Uma incógnita, mais uma diferença fixa se o ponto estiver num grupo de fontes.
    Free(usize, Level),
}

/// A rede de uma folha, resolvida.
pub(in crate::sim::solver) struct Network {
    points: Points,
    levels: Vec<Option<(usize, Level)>>,
    parts: Parts,
    /// A energia no fim do passo.
    stored: HashMap<(i32, u8), f64>,
    /// A corrente eficaz dos fusíveis que se seguiram no tempo, por ramo.
    heating: HashMap<usize, f64>,
    /// A corrente dos wattímetros com a tensão da outra bobina, por ramo.
    powers: HashMap<usize, BranchReading>,
    tracks: HashMap<usize, Track>,
    during: HashMap<usize, BranchReading>,
    /// As referências dos circuitos que só têm a energia que guardaram.
    charged: HashSet<usize>,
    /// A tensão da rede a que cada ponto pertence.
    supply: Vec<f64>,
    outflow: Vec<Level>,
    railed: Vec<bool>,
    /// Pontos com uma corrente que não é um seno: a soma dela não tem o valor eficaz certo.
    waved: Vec<bool>,
    conflicts: Vec<(i32, i32)>,
    /// As fontes de dois bornes a trabalhar.
    sources: Vec<i32>,
}

/// O consumo de um conversor entre dois bornes de entrada.
pub(in crate::sim::solver) struct Drain {
    pub item: i32,
    pub pins: (u8, u8),
    pub nodes: (usize, usize),
    pub siemens: f64,
}

impl Drain {
    fn branch(&self, points: &Points) -> Branch {
        Branch {
            item: self.item,
            a: points.at(self.nodes.0),
            b: points.at(self.nodes.1),
            element: Element::Resistor(1.0 / self.siemens),
            siemens: self.siemens,
            resistive: false,
            pole: None,
            ends: self.pins,
            follow: None,
            partner: None,
            meter: false,
            tester: false,
            reading: None,
        }
    }
}

impl Network {
    pub fn new(
        items: &[SchematicItem],
        (sim, done): (&SimState, &Done),
        graph: &NetworkGraph,
        mut points: Points,
        (rails, pairs, drains): (&[Rail], &[Pair], &[Drain]),
        potentials: &[Potential],
    ) -> Self {
        // O zero da folha, para as peças com uma alimentação que não se vê.
        let mut rails = rails.to_vec();
        let shafts = Shafts::new(items, sim, graph, || points.extra());
        let grounded = |i: &&SchematicItem| Kind::of(i, sim).is_some_and(|kind| kind.is_grounded());
        let zero = (items.iter())
            .find(grounded)
            .or(items.first().filter(|_| !shafts.is_empty()));
        let zero = zero.map(|item| {
            let node = points.extra();
            rails.push(Rail {
                node,
                level: Level::default(),
                hz: None,
                item: item.id,
            });
            node
        });
        let rails = &rails[..];
        // Os dois centros das estrelas de um transformador trifásico, que não têm borne.
        let stars: HashMap<usize, [usize; 2]> = (items.iter().enumerate())
            .filter(|(_, item)| item.tipo == THREE_PHASE)
            .map(|(idx, _)| (idx, [points.extra(), points.extra()]))
            .collect();
        let trees = Trees::new(&points, rails, pairs);
        let mut outside = trees.short.clone();
        for (node, pot) in potentials.iter().enumerate() {
            let p = points.at(node);
            outside[p] |= *pot == Potential::ShortCircuit
                || (*pot == Potential::PE && trees.known[p].is_none());
        }
        let mut branches = Vec::new();
        let mut couples = Vec::new();
        let mut chips = Vec::new();
        for (idx, item) in items.iter().enumerate() {
            let turning = shafts.part(idx, item, sim);
            let pins = graph.item_pin_nodes.get(&idx);
            if let (Some((part, shaft)), Some(zero)) = (turning, zero) {
                let own = pins.map_or(&[][..], |pins| &pins[..]);
                if own.len() >= part.pins() {
                    let all = own[..part.pins()].iter().chain([&shaft, &zero]);
                    chips.push(Chip {
                        item: item.id,
                        pins: all.map(|&node| points.at(node)).collect(),
                        kind: Kind::Turning(part),
                        reading: Vec::new(),
                    });
                }
            }
            let Some(pins) = pins else {
                continue;
            };
            let stars = stars.get(&idx).into_iter().flatten();
            let nodes = pins.iter().chain(stars).map(|&node| points.at(node));
            couples.extend(Couple::all_of(item, &nodes.collect::<Vec<_>>()));
            let kind = Kind::of(item, sim).map(|kind| (kind.taken(), kind));
            let there = |pin: &usize| pins.get(*pin);
            if let Some((taken, kind)) =
                kind.filter(|(taken, _)| taken.iter().all(|p| *p < pins.len()))
            {
                let pins = taken.iter().filter_map(there);
                chips.push(Chip {
                    item: item.id,
                    pins: (pins.chain(zero.as_ref().filter(|_| kind.is_grounded())))
                        .map(|&node| points.at(node))
                        .collect(),
                    kind,
                    reading: Vec::new(),
                });
            }
            let fuse = fused_poles(item.tipo) > 0;
            let first = branches.len();
            for (pole, (ends, element)) in elements(item, sim).into_iter().enumerate() {
                if let (Some(&a), Some(&b)) = (pins.get(ends.0), pins.get(ends.1)) {
                    branches.push(Branch {
                        item: item.id,
                        a: points.at(a),
                        b: points.at(b),
                        element,
                        siemens: 0.0,
                        resistive: is_resistive(item) && !is_silent(item, pole) || fuse,
                        pole: fuse.then_some(ends.0 as u8),
                        ends: (ends.0 as u8, ends.1 as u8),
                        follow: follows(item, ends),
                        partner: partner(item, pole).map(|other| first + other),
                        meter: is_instrument(item.tipo),
                        tester: is_tester(item),
                        reading: None,
                    });
                }
            }
        }
        branches.extend(drains.iter().map(|drain| drain.branch(&points)));
        let mut parts = Parts {
            branches,
            couples,
            chips,
        };
        controls::plug(&mut parts, &points, rails, pairs);
        let supply = supplies(&points, rails, pairs, &parts);
        for b in &mut parts.branches {
            b.siemens = b.element.conductance(supply[b.a]);
        }
        let count = points.count;
        let mut railed = vec![false; count];
        for r in rails {
            railed[points.at(r.node)] = true;
        }
        let mut network = Self {
            points,
            levels: vec![None; count],
            parts,
            stored: HashMap::default(),
            heating: HashMap::default(),
            powers: HashMap::default(),
            tracks: HashMap::default(),
            during: HashMap::default(),
            charged: HashSet::default(),
            supply,
            outflow: vec![Level::default(); count],
            railed,
            waved: vec![false; count],
            conflicts: [&trees.conflicts[..], &shafts.conflicts].concat(),
            sources: pairs.iter().map(|p| p.item).collect(),
        };
        network.solve(
            Feed {
                trees: &trees,
                pairs,
                clock: Clock::of(&sim.energy),
                done,
            },
            &outside,
        );
        network.warm_fuses(items, &sim.energy);
        network.warm_windings(items, sim);
        network
    }

    fn solve(&mut self, feed: Feed, outside: &[bool]) {
        let trees = feed.trees;
        // Cada ponto por conhecer é uma incógnita; um grupo de fontes sem referência, uma só.
        let mut unknowns = trees.groups;
        let places: Vec<Place> = (trees.known.iter())
            .map(|known| match *known {
                Some(Known {
                    reference: Reference::Floating(group),
                    level,
                }) => Place::Free(group, level),
                Some(Known { reference, level }) => Place::Fixed(reference, level),
                None => {
                    unknowns += 1;
                    Place::Free(unknowns - 1, Level::default())
                }
            })
            .collect();
        let mut touching = vec![Members::default(); unknowns];
        for (i, b) in self.parts.branches.iter().enumerate() {
            if b.a == b.b || outside[b.a] || outside[b.b] {
                continue;
            }
            for p in [b.a, b.b] {
                if let Place::Free(u, _) = places[p] {
                    touching[u].branches.push(i);
                }
            }
        }
        for (i, c) in self.parts.couples.iter().enumerate() {
            if c.pins.iter().any(|&p| outside[p]) {
                continue;
            }
            for p in c.pins {
                if let Place::Free(u, _) = places[p] {
                    touching[u].couples.push(i);
                }
            }
        }
        for (i, c) in self.parts.chips.iter().enumerate() {
            if c.pins.iter().any(|&p| outside[p]) {
                continue;
            }
            for &p in &c.pins {
                if let Place::Free(u, _) = places[p] {
                    touching[u].chips.push(i);
                }
            }
        }
        let mut values: Vec<Option<(usize, Level)>> = vec![None; unknowns];
        let mut block_of = vec![usize::MAX; unknowns];
        for first in 0..unknowns {
            if block_of[first] != usize::MAX {
                continue;
            }
            let parts = &self.parts;
            let block = Block::around(first, parts, &places, &touching, &mut block_of);
            let frames = block.frames(parts, &places, trees.groups);
            if frames.iter().any(|(_, frame)| frame.is_none()) {
                continue;
            }
            let stores = block.stores(parts);
            let chips = !block.members.chips.is_empty();
            if chips && !block.is_fed(parts, &places, trees.groups) {
                continue;
            }
            let mut asked = (block.members.branches.iter()).map(|&i| &parts.branches[i]);
            let timed = asked.any(|b| {
                b.follow.is_some()
                    || b.element.switches()
                    || b.meter && (block.members.points(parts)).any(|p| feed.is_drifting(p))
            });
            if !stores && !chips && !timed && feed.is_steady(block.members.points(parts)) {
                let frame = frames[0].1.expect("já se viu que tem");
                block.solve(parts, &places, &block_of, frame, &mut values);
                continue;
            }
            let wanted = self.with_partners(&block, &places, &block_of);
            let Some(found) = measure(feed, parts, &wanted, &places) else {
                continue;
            };
            let frame_of: HashMap<usize, usize> = (frames.iter())
                .filter_map(|&(u, frame)| Some((u, frame?)))
                .collect();
            for &(p, level) in &found.points {
                if let Place::Free(u, offset) = places[p] {
                    values[u] = Some((frame_of[&u], level - offset));
                }
            }
            // A corrente de ensaio de um aparelho não põe o circuito sob tensão.
            let probe = |&i: &usize| matches!(parts.chips[i].kind, Kind::Probe(..));
            let tested = (block.members.chips.iter()).any(probe)
                || (block.members.branches.iter()).any(|&i| parts.branches[i].tester);
            if (stores || chips) && !tested {
                let own = frame_of
                    .iter()
                    .filter(|(&u, &frame)| u >= trees.groups && frame > 1);
                self.charged.extend(own.map(|(_, &frame)| frame));
            }
            self.keep(found);
        }
        for (p, place) in places.iter().enumerate() {
            self.levels[p] = match *place {
                _ if outside[p] => None,
                Place::Fixed(Reference::Ac, level) => Some((1, level)),
                Place::Fixed(_, level) => Some((0, level)),
                Place::Free(u, offset) => values[u].map(|(frame, v)| (frame, v + offset)),
            };
        }
        self.settle_floating();
        self.read_branches(feed, &places);
        self.hold_energy(feed);
    }

    /// As peças do bloco, mais a bobina de tensão de cada wattímetro cuja corrente está nele, se os
    /// bornes dela também estiverem ou tiverem uma tensão conhecida.
    fn with_partners(&self, block: &Block, places: &[Place], block_of: &[usize]) -> Members {
        let mut wanted = block.members.clone();
        let inside = |p: usize| match places[p] {
            Place::Fixed(..) => true,
            Place::Free(u, _) => block.unknowns.get(block_of[u]) == Some(&u),
        };
        for &i in &block.members.branches {
            let Some(j) = self.parts.branches[i].partner else {
                continue;
            };
            let other = &self.parts.branches[j];
            if !wanted.branches.contains(&j) && inside(other.a) && inside(other.b) {
                wanted.branches.push(j);
            }
        }
        wanted
    }

    /// O que cada fusível já gastou da vida dele ao fim do passo: funde quando chega a 1.
    fn warm_fuses(&mut self, items: &[SchematicItem], energy: &Energy) {
        for (i, b) in self.parts.branches.iter().enumerate() {
            let Some((pole, reading)) = b.pole.zip(b.reading) else {
                continue;
            };
            let Some(item) = items.iter().find(|item| item.id == b.item) else {
                continue;
            };
            let followed = self.heating.get(&i).copied();
            let amps = followed.unwrap_or_else(|| reading.shown_amps().abs());
            let key = (b.item, pole);
            let start = energy.start.get(&key).copied().unwrap_or(0.0);
            let spent = fuses::spent(item, amps, start, energy.step);
            self.stored.insert(key, spent);
        }
    }

    /// O calor dos enrolamentos de um motor com termóstato.
    fn warm_windings(&mut self, items: &[SchematicItem], sim: &SimState) {
        for item in items {
            let mine = self.parts.chips.iter().find(|c| c.item == item.id);
            let paths = mine.map_or(&[][..], |c| &c.reading);
            let electric = &paths[..paths.len().saturating_sub(1)];
            let amps = electric.iter().map(|r| r.shown_amps().abs());
            if let Some(heat) = machines::heat(item, sim, amps.fold(0.0, f64::max)) {
                self.stored.insert((item.id, machines::HEAT), heat);
            }
        }
    }

    fn keep(&mut self, found: Found) {
        for (i, reading) in found.branches {
            self.parts.branches[i].reading = Some(reading);
        }
        for (i, reading) in found.couples {
            self.parts.couples[i].reading = Some(reading);
        }
        for (i, reading) in found.chips {
            self.parts.chips[i].reading = reading;
        }
        self.stored.extend(found.stored);
        self.heating.extend(found.heating);
        self.powers.extend(found.powers);
        self.tracks.extend(found.tracks);
        self.during.extend(found.during);
    }

    /// O que não entrou em conta nenhuma guarda a energia que tinha. Entre bornes unidos, um
    /// condensador fica sem ela, e a corrente de uma bobina continua às voltas.
    fn hold_energy(&mut self, feed: Feed) {
        for b in &mut self.parts.branches {
            let Some((key, held)) = feed.clock.held(b) else {
                continue;
            };
            let empty = b.a == b.b && matches!(b.element, Element::Capacitor { .. });
            let value = if empty { 0.0 } else { held };
            self.stored.entry(key).or_insert(value);
            if b.a == b.b && matches!(b.element, Element::Coil { .. }) {
                b.reading = Some(steady(Level::default(), Level::dc(held)));
            }
        }
        for c in &self.parts.chips {
            let mut hold = |part: u8, held: f64| {
                self.stored.entry((c.item, part)).or_insert(held);
            };
            match &c.kind {
                Kind::Turning(part) => part.kept().into_iter().for_each(|(k, v)| hold(k, v)),
                Kind::Control(part) => part.kept().for_each(|(k, v)| hold(k, v)),
                _ => {}
            }
        }
        for c in &self.parts.couples {
            for (key, held) in feed.clock.held_by(c) {
                self.stored.entry(key).or_insert(held);
            }
        }
    }

    /// Num grupo sem referência, o ponto mais baixo é o zero.
    fn settle_floating(&mut self) {
        let mut low: HashMap<usize, f64> = HashMap::default();
        for (frame, level) in self.levels.iter().flatten() {
            if *frame > 1 {
                let least = low.entry(*frame).or_insert(f64::INFINITY);
                *least = least.min(level.dc);
            }
        }
        for (frame, level) in self.levels.iter_mut().flatten() {
            level.dc -= low.get(frame).copied().unwrap_or(0.0);
        }
    }

    fn read_branches(&mut self, feed: Feed, places: &[Place]) {
        for i in 0..self.parts.branches.len() {
            let b = &self.parts.branches[i];
            let (Some((f, u)), Some((g, v))) = (self.levels[b.a], self.levels[b.b]) else {
                self.parts.branches[i].reading = None;
                continue;
            };
            if f != g || b.a == b.b {
                continue;
            }
            let volts = u - v;
            let reading = match b.element {
                _ if b.reading.is_some() => b.reading,
                // Entre duas fontes de ritmos diferentes, ou com energia guardada.
                element
                    if element.stores()
                        || element.switches()
                        || b.follow.is_some()
                        || b.meter && [b.a, b.b].into_iter().any(|p| feed.is_drifting(p))
                        || !feed.is_steady([b.a, b.b].into_iter()) =>
                {
                    let mut branches = vec![i];
                    // A corrente de um wattímetro leva a bobina de tensão, se ela também estiver
                    // entre tensões conhecidas.
                    let fixed = |&j: &usize| {
                        let other = &self.parts.branches[j];
                        [other.a, other.b]
                            .into_iter()
                            .all(|p| matches!(places[p], Place::Fixed(..)))
                    };
                    branches.extend(b.partner.filter(fixed));
                    let alone = Members {
                        branches,
                        ..Members::default()
                    };
                    self.measure_alone(feed, &alone, places);
                    self.parts.branches[i].reading
                }
                _ => Some(steady(volts, volts.scaled(b.siemens))),
            };
            let Some(reading) = reading else { continue };
            let b = &mut self.parts.branches[i];
            b.reading = Some(reading);
            let ends = (b.a, b.b);
            self.flow(ends, reading);
        }
        // Com todos os bornes em tensões conhecidas, não entraram em nenhum bloco.
        let known = |network: &Self, p: usize| {
            matches!(places[p], Place::Fixed(..)) && network.levels[p].is_some()
        };
        for i in 0..self.parts.couples.len() {
            let c = &self.parts.couples[i];
            if c.reading.is_none() && c.pins.into_iter().all(|p| known(self, p)) {
                let alone = Members {
                    couples: vec![i],
                    ..Members::default()
                };
                self.measure_alone(feed, &alone, places);
            }
            let c = &self.parts.couples[i];
            let (sides, reading) = (c.sides(), c.reading);
            for (k, reading) in reading.into_iter().flatten().enumerate() {
                // O secundário dá corrente pelo primeiro borne.
                let sign = if k == 0 { 1.0 } else { -1.0 };
                let amps = reading.amps.scaled(sign);
                self.flow(sides[k], BranchReading { amps, ..reading });
            }
        }
        for i in 0..self.parts.chips.len() {
            let c = &self.parts.chips[i];
            if c.reading.is_empty() && c.pins.iter().all(|&p| known(self, p)) {
                let alone = Members {
                    chips: vec![i],
                    ..Members::default()
                };
                self.measure_alone(feed, &alone, places);
            }
            let c = &self.parts.chips[i];
            let flows: Vec<_> = c.ends().zip(c.reading.iter().copied()).collect();
            for (ends, reading) in flows {
                self.flow(ends, reading);
            }
        }
    }

    fn measure_alone(&mut self, feed: Feed, alone: &Members, places: &[Place]) {
        if let Some(found) = measure(feed, &self.parts, alone, places) {
            self.keep(found);
        }
    }

    /// Junta a corrente de um ramo à que sai dos pontos dele.
    fn flow(&mut self, (a, b): (usize, usize), reading: BranchReading) {
        self.outflow[a] = self.outflow[a] + reading.amps;
        self.outflow[b] = self.outflow[b] - reading.amps;
        for p in [a, b] {
            self.waved[p] |= reading.wave.is_some();
        }
    }

    /// A tensão entre dois nós. Vazia se a conta não a sabe.
    pub fn between(&self, a: usize, b: usize) -> Option<Level> {
        let (f, u) = self.levels[self.points.at(a)]?;
        let (g, v) = self.levels[self.points.at(b)]?;
        (f == g).then(|| u - v)
    }

    /// Se esta fonte de dois bornes está a dar tensão: não a dá em curto-circuito.
    pub fn has_source(&self, item: i32) -> bool {
        let shorted = |&(a, b): &(i32, i32)| item == a || item == b;
        self.sources.contains(&item) && !self.conflicts.iter().any(shorted)
    }

    /// Se uma carga trabalha com a tensão entre estes dois nós. Vazio se a conta não a sabe.
    pub fn powers(&self, item: &SchematicItem, a: usize, b: usize) -> Option<bool> {
        let supply = self.supply[self.points.at(a)];
        let ends = (self.points.at(a), self.points.at(b));
        let measured = || {
            let mine = |br: &&Branch| br.item == item.id && (br.a, br.b) == ends;
            self.parts.branches.iter().find(mine)?.reading?.wave
        };
        let wave = if self.waved[ends.0] { measured() } else { None };
        let volts = match wave {
            Some(wave) => wave.volts,
            None => self.between(a, b)?.shown(),
        };
        Some(is_on(item, volts, supply))
    }

    /// Que semicondutores conduzem: a peça, se conduz, e o brilho de cada LED dela.
    pub fn conducting(&self) -> impl Iterator<Item = (i32, bool, [u8; 2])> + '_ {
        (self.parts.chips.iter()).filter_map(|c| {
            let (active, glow) = c.shown()?;
            Some((c.item, active, glow))
        })
    }
}

/// A tensão da rede de cada ponto: a menor das fontes que lá estão, a que uma bobina sem valor
/// escrito tem de servir.
fn supplies(points: &Points, rails: &[Rail], pairs: &[Pair], parts: &Parts) -> Vec<f64> {
    let mut root: Vec<usize> = (0..points.count).collect();
    let joined = (parts.branches.iter().map(|b| (b.a, b.b)))
        .chain((pairs.iter()).map(|p| (points.at(p.plus), points.at(p.minus))))
        .chain((parts.couples.iter()).flat_map(Couple::sides))
        // Um bloco de controlo só junta os circuitos pelo zero.
        .chain(
            (parts.chips.iter())
                .filter(|c| !is_control(c))
                .flat_map(Chip::ends),
        );
    for (a, b) in joined {
        let (a, b) = (find(&mut root, a), find(&mut root, b));
        root[a] = b;
    }
    let mut least = vec![f64::INFINITY; points.count];
    let sources = (rails.iter().map(|r| (r.node, r.level.shown().abs())))
        .chain(pairs.iter().map(|p| (p.plus, p.level.shown().abs())));
    for (node, volts) in sources {
        if volts > SAME {
            let r = find(&mut root, points.at(node));
            least[r] = least[r].min(volts);
        }
    }
    // Um transformador leva a tensão ao outro lado. Em cadeia, é preciso uma volta por cada um.
    for _ in &parts.couples {
        for c in &parts.couples {
            let [a, b] = [0, 2].map(|k| find(&mut root, c.pins[k]));
            if !least[b].is_finite() {
                least[b] = least[a] * c.windings.open() * c.lift;
            } else if !least[a].is_finite() {
                least[a] = least[b] / (c.windings.open() * c.lift);
            }
        }
    }
    (0..points.count)
        .map(|i| {
            let volts = least[find(&mut root, i)];
            if volts.is_finite() {
                volts
            } else {
                super::DC_VOLTS
            }
        })
        .collect()
}

fn is_control(chip: &Chip) -> bool {
    matches!(chip.kind, Kind::Control(_))
}

fn steady(volts: Level, amps: Level) -> BranchReading {
    BranchReading {
        volts,
        amps,
        wave: None,
    }
}
