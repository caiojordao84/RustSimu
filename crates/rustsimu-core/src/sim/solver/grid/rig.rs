//! A montagem de um bloco da folha no motor que o resolve no tempo.

use crate::base::tables::HashMap;
use std::f64::consts::TAU;

use super::block::Members;
use super::chips::{Chip, Kind, Mounted, Sense};
use super::controls::Desk;
use super::parts::{Element, SHORT_OHMS};
use super::solve::{Branch, Couple, Parts, Place};
use super::timed::{bias_part, Feed, FINE};
use super::{Ramp, Reference};
use crate::model::network::{BranchReading, Level, Stretch, Track, Wave};
use crate::sim::instruments::ToothedWheel;
use crate::sim::solver::signals::CurrentOutput;
use crate::sim::solver::values::{self, Circuit, Error, Source, POINTS};

/// A partir desta resistência, a fuga de um condensador não conta (Ω).
const NO_LEAK: f64 = 1e12;
/// Um contacto aberto (Ω).
const OPEN_OHMS: f64 = 1e12;
/// Num salto que caia no fim de um intervalo, vale ainda o valor de antes.
const JUST_BEFORE: f64 = 1e-6;

/// O tempo que se dá a um bloco de controlo para passar a saída aos outros (s): nenhum, para as
/// fontes.
const AT_ONCE: f64 = 1e-9;

/// A tensão entre dois nós e as correntes que se somam.
struct Probe {
    ends: (usize, usize),
    amps: Vec<Sense>,
}

/// Uma peça que guarda energia: onde se escreve, o ramo, e se é uma tensão ou uma corrente.
struct Store {
    key: (i32, u8),
    branch: usize,
    volts: bool,
}

/// As somas de um ramo ao longo do tempo.
#[derive(Default, Clone, Copy)]
struct Whole {
    volts: f64,
    amps: f64,
    square_volts: f64,
    square_amps: f64,
    joules: f64,
}

pub(super) struct Rig<'a> {
    feed: Feed<'a>,
    circuit: Circuit,
    /// O nó de cada ponto, pela ordem em que se pediram.
    nodes: Vec<usize>,
    /// Nós com a tensão imposta, e o ponto deles.
    fixed: Vec<(usize, usize)>,
    /// As fontes dentro de um grupo sem referência: o ramo e os dois pontos.
    driven: Vec<(usize, usize, usize)>,
    probes: Vec<Probe>,
    stores: Vec<Store>,
    /// As curvas de cada semicondutor, pela ordem em que se pediram, e a peça.
    curves: Vec<(i32, Vec<usize>)>,
    /// Quantos caminhos tem cada um.
    paths: Vec<usize>,
    /// Os blocos de controlo.
    desk: Desk,
    /// Se há um veio a rodar.
    turns: bool,
    /// As saídas em corrente dos sensores.
    loops: Vec<(CurrentOutput, Ramp)>,
    /// A menor indutância (H) e a menor capacidade (F).
    least: (f64, f64),
    /// Os fusíveis: o ramo da folha, o do circuito e a soma dos quadrados da corrente no tempo.
    fuses: Vec<(usize, usize, f64)>,
    /// O tempo dessa soma (s).
    summed: f64,
    /// O que passou por cada ramo desde o início do passo, para os aparelhos.
    whole: Vec<Whole>,
    /// Quantos dos primeiros são ramos, e os wattímetros: o ramo da corrente e o da tensão.
    branches: usize,
    pairs: Vec<(usize, usize)>,
    products: Vec<f64>,
    /// Os contactos que os dentes de uma roda fecham: o ramo e a roda.
    teeth: Vec<(usize, ToothedWheel)>,
    /// O que os aparelhos seguem ponto a ponto: a leitura, e se se está a guardar.
    followed: Vec<usize>,
    recording: bool,
    tracks: Vec<Track>,
}

impl<'a> Rig<'a> {
    /// Monta os ramos e os transformadores pedidos, com a energia do início do passo.
    pub fn new(
        feed: Feed<'a>,
        parts: &Parts,
        wanted: &Members,
        points: &[usize],
        places: &[Place],
    ) -> Option<Self> {
        let mut rig = Self {
            feed,
            circuit: Circuit::starting_at(0.0),
            nodes: Vec::with_capacity(points.len()),
            fixed: Vec::new(),
            driven: Vec::new(),
            probes: Vec::new(),
            stores: Vec::new(),
            curves: Vec::new(),
            paths: Vec::new(),
            desk: Desk::default(),
            turns: false,
            loops: Vec::new(),
            least: (f64::INFINITY, f64::INFINITY),
            fuses: Vec::new(),
            summed: 0.0,
            whole: Vec::new(),
            branches: wanted.branches.len(),
            pairs: Vec::new(),
            products: Vec::new(),
            teeth: Vec::new(),
            followed: Vec::new(),
            recording: false,
            tracks: Vec::new(),
        };
        // O primeiro ponto de cada grupo de fontes sem referência, e as fontes até aos outros.
        let mut roots: HashMap<usize, (usize, usize)> = HashMap::default();
        for &p in points {
            let node = rig.circuit.node(None);
            rig.nodes.push(node);
            match places[p] {
                Place::Fixed(..) => {
                    rig.circuit.fix(node, Source::Dc(0.0));
                    rig.fixed.push((node, p));
                }
                Place::Free(u, _) if u < feed.trees.groups => {
                    let (root, at) = *roots.entry(u).or_insert((p, node));
                    if root != p {
                        let branch = rig.join(node, at, values::Element::Voltage(Source::Dc(0.0)));
                        rig.driven.push((branch?, p, root));
                    }
                }
                Place::Free(..) => {}
            }
        }
        let node: HashMap<usize, usize> =
            (points.iter().copied().zip(rig.nodes.iter().copied())).collect();
        for &i in &wanted.branches {
            let branch = &parts.branches[i];
            if branch.follow.is_some() {
                rig.followed.push(rig.probes.len());
            }
            let first = rig.add(branch, (node[&branch.a], node[&branch.b]))?;
            if branch.pole.is_some() {
                rig.fuses.push((i, first, 0.0));
            }
        }
        for &i in &wanted.couples {
            let couple = &parts.couples[i];
            rig.couple(couple, couple.pins.map(|p| node[&p]))?;
        }
        for &i in &wanted.chips {
            let chip = &parts.chips[i];
            let nodes: Vec<usize> = chip.pins.iter().map(|p| node[p]).collect();
            rig.chip(chip, &nodes, places)?;
        }
        Some(rig)
    }

    fn join(&mut self, a: usize, b: usize, element: values::Element) -> Option<usize> {
        self.circuit.connect(a, b, element).ok()
    }

    /// Uma resistência em série com o que vem a seguir. Sem ela, é o mesmo nó.
    fn series(&mut self, from: usize, ohms: f64) -> Option<(usize, Option<usize>)> {
        if ohms <= 0.0 {
            return Some((from, None));
        }
        let inner = self.circuit.node(None);
        let branch = self.join(from, inner, values::Element::Resistor(ohms))?;
        Some((inner, Some(branch)))
    }

    fn store(&mut self, key: (i32, u8), branch: usize, volts: bool, start: f64) -> Option<()> {
        self.circuit.charge(branch, start).ok()?;
        self.stores.push(Store { key, branch, volts });
        Some(())
    }

    /// Devolve o ramo por onde passa a corrente toda, ou parte dela num condensador com fuga.
    fn add(&mut self, branch: &Branch, (a, b): (usize, usize)) -> Option<usize> {
        let held = self.feed.clock.held(branch);
        let amps = match branch.element {
            Element::Capacitor {
                farads,
                series,
                leak,
                ..
            } => {
                let (inner, wire) = self.series(a, series)?;
                let plates = self.join(inner, b, values::Element::Capacitor(farads))?;
                let mut amps = vec![plates];
                if leak < NO_LEAK {
                    amps.push(self.join(inner, b, values::Element::Resistor(leak))?);
                }
                let (key, start) = held?;
                self.store(key, plates, true, start)?;
                self.least.1 = self.least.1.min(farads);
                wire.map_or(amps, |wire| vec![wire])
            }
            Element::Coil { henries, ohms, .. } => {
                let (inner, _) = self.series(a, ohms)?;
                let coil = self.join(inner, b, values::Element::Inductor(henries))?;
                let (key, start) = held?;
                self.store(key, coil, false, start)?;
                self.least.0 = self.least.0.min(henries);
                vec![coil]
            }
            Element::Toothed(wheel) => {
                let contact = self.join(a, b, values::Element::Resistor(SHORT_OHMS))?;
                self.teeth.push((contact, wheel));
                vec![contact]
            }
            Element::Resistor(_) | Element::Load { .. } => {
                vec![self.join(a, b, values::Element::Resistor(1.0 / branch.siemens))?]
            }
        };
        self.probe((a, b), &amps);
        amps.first().copied()
    }

    fn probe(&mut self, ends: (usize, usize), amps: &[usize]) {
        let amps = amps.iter().copied().map(Sense::Branch).collect();
        self.probes.push(Probe { ends, amps });
    }

    /// Se a alimentação de um operacional está ligada ao zero da folha.
    fn knows_zero(&self, chip: &Chip, places: &[Place]) -> bool {
        let dc = |&p: &usize| matches!(places[p], Place::Fixed(Reference::Dc, _));
        chip.pins[3..].iter().any(dc)
    }

    /// Um semicondutor, a partir do ponto em que estava.
    fn chip(&mut self, chip: &Chip, nodes: &[usize], places: &[Place]) -> Option<()> {
        let mounted = match &chip.kind {
            Kind::Control(part) => self.desk.add(&mut self.circuit, part, (chip.item, nodes)),
            &Kind::Loop(ramp, _) => self.current_loop(ramp, nodes),
            kind => kind.mount(&mut self.circuit, nodes),
        };
        let mounted = mounted.ok()?;
        let bias = self.feed.clock.bias_of(chip.item);
        for (&device, at) in mounted.devices.iter().zip(bias) {
            self.circuit.set_bias(device, at);
        }
        for (part, branch, volts, start) in mounted.stores {
            self.store((chip.item, part), branch, volts, start)?;
        }
        self.turns |= matches!(chip.kind, Kind::Turning(_));
        self.curves.push((chip.item, mounted.devices));
        self.paths.push(mounted.ports.len());
        for (i, amps) in mounted.ports.into_iter().enumerate() {
            // Os díodos de dentro não têm bornes: só se lhes lê a corrente.
            let &(a, b) = chip.kind.ports().get(i).unwrap_or(&(0, 0));
            let mut ends = (nodes[a], nodes[b]);
            let amplifier = matches!(chip.kind, Kind::Amplifier(_));
            if i == 0 && amplifier && self.knows_zero(chip, places) {
                // A saída lê-se em relação ao zero da folha, e não ao borne negativo.
                ends.1 = self.circuit.node(Some(Source::Dc(0.0)));
            }
            self.probes.push(Probe { ends, amps });
        }
        Some(())
    }

    /// Um transformador: a resistência e a fuga do primário, a magnetização, a relação ideal e a
    /// resistência do secundário.
    fn couple(&mut self, couple: &Couple, [a, b, c, d]: [usize; 4]) -> Option<()> {
        let w = couple.windings;
        let [leak, shared] = w.split();
        let [(leak_key, leak_amps), (key, amps)] = self.feed.clock.held_by(couple);
        let (inner, wire) = self.series(a, w.ohms[0])?;
        let core = if leak > 0.0 {
            let core = self.circuit.node(None);
            let branch = self.join(inner, core, values::Element::Inductor(leak))?;
            self.store(leak_key, branch, false, leak_amps)?;
            self.least.0 = self.least.0.min(leak);
            core
        } else {
            inner
        };
        let magnet = self.join(core, b, values::Element::Inductor(shared))?;
        self.store(key, magnet, false, amps)?;
        self.least.0 = self.least.0.min(shared);
        let far = self.circuit.node(None);
        let ratio = w.coupling * w.ratio;
        (self.circuit.transformer((core, b), (far, d), ratio)).ok()?;
        let out = self.join(far, c, values::Element::Resistor(w.ohms[1]))?;
        self.probe((a, b), &[wire?]);
        self.probe((c, d), &[out]);
        Some(())
    }

    /// Se há peças que precisam do tempo todo, além das que guardam energia, com ondas até `hz`.
    pub fn takes_time(&self, hz: f64) -> bool {
        hz > 0.0 && self.circuit.takes_time(1.0 / (hz * FINE))
    }

    /// Se há uma lâmpada ou um termístor, que aquecem devagar também em contínua.
    pub fn heats(&self) -> bool {
        self.circuit.heats()
    }

    /// Se há um motor ou uma bancada, que mudam de velocidade ao longo do passo.
    pub fn turns(&self) -> bool {
        self.turns
    }

    pub fn hurry_heat(&mut self, pace: f64) {
        self.circuit.hurry_heat(pace);
    }

    /// Se o que se passou há muitos períodos já não conta: só um filamento e a energia guardada
    /// demoram.
    pub fn forgets(&self) -> bool {
        !self.stores() && !self.circuit.warms()
    }

    pub fn stores(&self) -> bool {
        !self.stores.is_empty() || self.controls()
    }

    /// Se há blocos de controlo, que querem um relógio certo.
    pub fn controls(&self) -> bool {
        !self.desk.is_empty()
    }

    /// Só se quer a leitura: o estado dos blocos não anda.
    pub fn freeze_controls(&mut self) {
        self.desk.frozen = true;
    }

    pub fn has_curves(&self) -> bool {
        !self.paths.is_empty()
    }

    /// Quantos caminhos se leem em cada semicondutor.
    pub fn paths(&self) -> &[usize] {
        &self.paths
    }

    /// A frequência mais alta a que o circuito pode oscilar por si (Hz).
    pub fn rings_at(&self) -> f64 {
        let (henries, farads) = self.least;
        if henries.is_finite() && farads.is_finite() {
            1.0 / (TAU * (henries * farads).sqrt())
        } else {
            0.0
        }
    }

    pub fn seconds(&self) -> f64 {
        self.circuit.seconds()
    }

    fn current_loop(&mut self, ramp: Ramp, nodes: &[usize]) -> Result<Mounted, Error> {
        let mut out = CurrentOutput::wire(&mut self.circuit, [nodes[0], nodes[1]], 0.0)?;
        out.drive(&mut self.circuit, ramp.to)?;
        self.loops.push((out, ramp));
        Ok(Mounted {
            devices: Vec::new(),
            ports: vec![vec![Sense::Branch(out.exit())]],
            stores: Vec::new(),
        })
    }

    pub fn rewind(&mut self, seconds: f64) {
        self.circuit.rewind(seconds);
    }

    /// Nada muda no tempo: a conta é a de um circuito já assente.
    pub fn rest(&mut self) {
        self.circuit.rest();
    }

    pub fn step(&mut self, dt: f64) -> Option<()> {
        if self.controls() {
            self.set_sources(AT_ONCE);
            self.desk.before(&mut self.circuit, dt)?;
        }
        let from = self.circuit.seconds();
        self.set_sources(dt);
        for &(branch, wheel) in &self.teeth {
            // A roda conta o tempo a partir do fim do passo da simulação.
            let closed = wheel.has_tooth(from + 0.5 * dt - self.feed.clock.now);
            let ohms = if closed { SHORT_OHMS } else { OPEN_OHMS };
            let element = values::Element::Resistor(ohms);
            self.circuit.replace(branch, element).ok()?;
        }
        self.circuit.step(dt).ok()?;
        for (_, branch, squares) in &mut self.fuses {
            *squares += dt * self.circuit.reading(*branch)?.amps.powi(2);
        }
        self.summed += dt;
        self.sum_up(dt)?;
        if self.controls() {
            self.set_sources(AT_ONCE);
            self.desk.settle(&mut self.circuit);
        }
        if self.recording {
            let seconds = self.circuit.seconds();
            for (k, &probe) in self.followed.iter().enumerate() {
                let value = self.read(&self.probes[probe])?;
                let stretch = self.tracks[k].stretches.last_mut()?;
                stretch.points.push((seconds, value.0, value.1));
            }
        }
        Some(())
    }

    /// A tensão das fontes nos próximos `dt` segundos.
    fn set_sources(&mut self, dt: f64) {
        let from = self.circuit.seconds();
        let at = POINTS.map(|part| from + (part - JUST_BEFORE) * dt);
        for &(node, p) in &self.fixed {
            let values = at.map(|t| self.feed.volts(p, t));
            self.circuit.fix(node, Source::Step(values));
        }
        // Uma contínua fica como está: não é preciso voltar a pô-la em cada instante.
        let feed = self.feed;
        self.fixed.retain(|&(_, p)| !feed.is_still(p));
        for &(branch, p, root) in &self.driven {
            let values = at.map(|t| self.feed.volts(p, t) - self.feed.volts(root, t));
            self.circuit.drive(branch, Source::Step(values));
        }
        let before = from + dt - self.feed.clock.now;
        for (out, ramp) in &mut self.loops {
            if ramp.from != ramp.to {
                let amps = ramp.at(before, self.feed.clock.step);
                // Mudar a corrente de uma fonte que já existe não falha.
                let _ = out.drive(&mut self.circuit, amps);
            }
        }
    }

    /// Começa a somar o que passa em cada ramo.
    pub fn sum_whole(&mut self, pairs: Vec<(usize, usize)>) {
        self.whole = vec![Whole::default(); self.branches];
        self.products = vec![0.0; pairs.len()];
        self.pairs = pairs;
        self.summed = 0.0;
    }

    fn sum_up(&mut self, dt: f64) -> Option<()> {
        if self.whole.is_empty() {
            return Some(());
        }
        let read = |probe: &Probe| self.read(probe);
        let now: Vec<_> = (self.probes[..self.branches].iter())
            .map(read)
            .collect::<Option<_>>()?;
        for (sum, &(volts, amps)) in self.whole.iter_mut().zip(&now) {
            sum.volts += dt * volts;
            sum.amps += dt * amps;
            sum.square_volts += dt * volts * volts;
            sum.square_amps += dt * amps * amps;
            sum.joules += dt * volts * amps;
        }
        for (sum, &(own, other)) in self.products.iter_mut().zip(&self.pairs) {
            *sum += dt * now[other].0 * now[own].1;
        }
        Some(())
    }

    /// O que os ramos e os wattímetros mediram ao longo de `seconds`. Vazio se se saltou por cima
    /// de parte do tempo.
    pub fn whole(&self, seconds: f64) -> Option<(Vec<BranchReading>, Vec<BranchReading>)> {
        if self.whole.is_empty() || (self.summed / seconds - 1.0).abs() > 1e-6 {
            return None;
        }
        let of = |volts: &Whole, amps: &Whole, joules: f64| BranchReading {
            volts: Level::dc(volts.volts / seconds),
            amps: Level::dc(amps.amps / seconds),
            wave: Some(Wave {
                volts: (volts.square_volts / seconds).sqrt(),
                amps: (amps.square_amps / seconds).sqrt(),
                watts: joules / seconds,
            }),
        };
        let branches = self.whole.iter().map(|w| of(w, w, w.joules)).collect();
        let powers = (self.pairs.iter().zip(&self.products))
            .map(|(&(own, other), &joules)| of(&self.whole[other], &self.whole[own], joules))
            .collect();
        Some((branches, powers))
    }

    /// Se há aparelhos a seguir o circuito ponto a ponto.
    pub fn is_followed(&self) -> bool {
        !self.followed.is_empty()
    }

    /// Avança e guarda cada instante, num troço novo.
    pub fn record(&mut self, seconds: f64, steps: usize) -> Option<()> {
        let from = self.circuit.seconds();
        self.tracks.resize_with(self.followed.len(), Track::default);
        for track in &mut self.tracks {
            track.stretches.push(Stretch {
                from,
                points: Vec::with_capacity(steps),
            });
        }
        self.recording = true;
        let done = self.run(seconds, steps);
        self.recording = false;
        done
    }

    /// O que se guardou, pela ordem dos ramos seguidos.
    pub fn take_tracks(&mut self) -> Vec<Track> {
        std::mem::take(&mut self.tracks)
    }

    /// Diz que não se conseguiu seguir o passo como se pedia.
    pub fn missed(&mut self) {
        self.tracks.resize_with(self.followed.len(), Track::default);
        for track in &mut self.tracks {
            track.missed = true;
        }
    }

    /// A corrente eficaz em cada fusível desde o início. Vazia se se saltou por cima do tempo.
    pub fn heating(&self) -> Vec<(usize, f64)> {
        let whole = |&(i, _, squares): &(usize, usize, f64)| (i, (squares / self.summed).sqrt());
        let known = self.summed > 0.0;
        self.fuses.iter().filter(|_| known).map(whole).collect()
    }

    pub fn run(&mut self, seconds: f64, steps: usize) -> Option<()> {
        let dt = seconds / steps as f64;
        (0..steps).try_for_each(|_| self.step(dt))
    }

    fn energy(&self) -> Option<Vec<f64>> {
        let value = |s: &Store| {
            let r = self.circuit.reading(s.branch)?;
            Some(if s.volts { r.volts } else { r.amps })
        };
        self.stores.iter().map(value).collect()
    }

    fn set_energy(&mut self, values: &[f64]) -> Option<()> {
        (self.stores.iter().zip(values))
            .try_for_each(|(s, &v)| self.circuit.charge(s.branch, v).ok())
    }

    /// Onde a energia chega ao fim de um período que comece com `values`.
    fn period(
        &mut self,
        start: f64,
        values: &[f64],
        (period, steps): (f64, usize),
    ) -> Option<Vec<f64>> {
        self.rewind(start);
        self.set_energy(values)?;
        self.run(period, steps)?;
        self.energy()
    }

    /// Avança `times` períodos iguais de uma vez. Sem semicondutores, um período leva a energia `x` a
    /// `m x + b`, e juntar dois dá outra conta da mesma forma.
    pub fn leap(&mut self, start: f64, period: f64, steps: usize, mut times: u64) -> Option<()> {
        let mut x = self.energy()?;
        let n = x.len();
        let one = (period, steps);
        let mut b = self.period(start, &vec![0.0; n], one)?;
        let mut m = vec![vec![0.0; n]; n];
        for k in 0..n {
            let mut unit = vec![0.0; n];
            unit[k] = 1.0;
            let end = self.period(start, &unit, one)?;
            for (row, (end, b)) in m.iter_mut().zip(end.iter().zip(&b)) {
                row[k] = end - b;
            }
        }
        let apply = |m: &[Vec<f64>], x: &[f64], b: &[f64]| -> Vec<f64> {
            let row = |(row, b): (&Vec<f64>, &f64)| {
                row.iter().zip(x).map(|(m, x)| m * x).sum::<f64>() + b
            };
            m.iter().zip(b).map(row).collect()
        };
        while times > 0 {
            if times & 1 == 1 {
                x = apply(&m, &x, &b);
            }
            b = apply(&m, &b, &b);
            let square = |i: usize, j: usize| (0..n).map(|k| m[i][k] * m[k][j]).sum::<f64>();
            m = (0..n)
                .map(|i| (0..n).map(|j| square(i, j)).collect())
                .collect();
            times >>= 1;
        }
        self.set_energy(&x)?;
        self.fuses.clear();
        self.whole.clear();
        Some(())
    }

    /// A energia, e o ponto em que está cada curva.
    pub fn stored(&self) -> Vec<((i32, u8), f64)> {
        let values = self.energy().unwrap_or_default();
        let mut all: Vec<_> = self.stores.iter().map(|s| s.key).zip(values).collect();
        for (item, devices) in &self.curves {
            for (curve, &device) in devices.iter().enumerate() {
                for (k, at) in self.circuit.bias(device).into_iter().enumerate() {
                    all.push(((*item, bias_part(curve, k)), at));
                }
            }
        }
        all.extend(self.desk.stored(&self.circuit));
        all
    }

    /// A tensão de cada ponto, pela ordem em que se pediram.
    pub fn volts(&self) -> impl Iterator<Item = f64> + '_ {
        self.nodes.iter().map(|&n| self.circuit.volts(n))
    }

    /// A tensão e a corrente dos ramos e, a seguir, as dos dois lados de cada transformador e as
    /// dos caminhos de cada semicondutor.
    pub fn readings(&self) -> Option<Vec<(f64, f64)>> {
        self.probes.iter().map(|probe| self.read(probe)).collect()
    }

    fn read(&self, probe: &Probe) -> Option<(f64, f64)> {
        let (a, b) = probe.ends;
        let amps = (probe.amps.iter()).map(|sense| sense.amps(&self.circuit));
        let volts = self.circuit.volts(a) - self.circuit.volts(b);
        Some((volts, amps.sum::<Option<f64>>()?))
    }
}
