//! O que se segue no tempo: os semicondutores, dois geradores de ritmos diferentes, e tudo o que
//! tenha bobinas ou condensadores.
//!
//! Resolve-se o circuito em muitos instantes, até a onda se repetir, e guarda-se o que um aparelho
//! mostra: o valor médio, o eficaz e a potência. Com energia guardada, leva-se primeiro o circuito
//! até ao fim do passo da simulação, e mede-se a partir daí.

use crate::base::tables::HashSet;
use std::cell::RefCell;
use std::f64::consts::{SQRT_2, TAU};

use super::block::Members;
use super::chips::Kind;
use super::controls;
use super::parts::{Element, Windings};
use super::rig::Rig;
use super::solve::{Branch, Couple, Parts, Place};
use super::{Pair, Swing, Trees};
use crate::model::network::{BranchReading, Energy, Level, Track, Wave};
use crate::sim::solver::values::Bias;

/// Instantes em cada período da frequência mais alta: os que se querem e os que chegam.
pub(super) const FINE: f64 = 240.0;
const COARSE: f64 = 24.0;
/// Contas a partir das quais se passa dos primeiros aos segundos, e as que já são de mais.
const MANY: f64 = 4800.0;
const TOO_MANY: f64 = 24_000.0;
/// Períodos da frequência mais baixa em que se procura a repetição.
const MOST_CYCLES: u32 = 40;
/// Se não se repetir, mede-se durante estes.
const CYCLES: f64 = 10.0;

/// Instantes em cada passo da simulação: em contínua e com um gerador lento.
const STILL: f64 = 40.0;
const DRIFTING: f64 = 240.0;
/// Instantes em cada período de uma alternada e de uma oscilação própria do circuito.
const TURN: f64 = 120.0;
const RINGING: f64 = 100.0;
/// Uma oscilação que peça mais instantes do que estes num passo amortece-se.
const MOST: f64 = 6000.0;
/// Instantes em cada troço que um aparelho segue ponto a ponto.
const FOLLOWED: f64 = 1200.0;
/// Sem nada a mudar no tempo, um instante chega (s).
const INSTANT: f64 = 1e-6;
/// Diferença relativa entre o valor eficaz e o do seno, abaixo da qual a onda é um seno.
const PURE: f64 = 1e-4;

/// De onde vem a alternada de um ponto: a frequência, se é um seno, e a fonte. As alimentações com
/// a mesma frequência são todas a mesma.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Tone {
    hz: f64,
    pure: bool,
    signal: Option<usize>,
}

/// As fontes da folha, em cada instante.
#[derive(Clone, Copy)]
pub(super) struct Feed<'a> {
    pub trees: &'a Trees,
    pub pairs: &'a [Pair],
    pub clock: Clock<'a>,
    pub done: &'a Done,
}

/// As contas já feitas neste passo: o comando dá várias voltas, e quase sempre com a mesma rede.
#[derive(Default)]
pub(in crate::sim::solver) struct Done(RefCell<Vec<(Key, Option<Found>)>>);

/// O passo da simulação em que se está: o fim e a duração (s), e a energia do início.
#[derive(Clone, Copy)]
pub(super) struct Clock<'a> {
    pub now: f64,
    pub step: f64,
    start: &'a Energy,
}

/// Os períodos que se seguem num circuito que só depende do que se passou há pouco.
const REMEMBERED: f64 = 20.0;
/// O passo mais comprido com uma lâmpada ou um termístor a aquecer (s).
const WARMING: f64 = 4e-4;
/// O mesmo com um motor a arrancar (s).
const TURNING: f64 = 5e-4;
/// As curvas do semicondutor que tem mais.
const MOST_CURVES: usize = 4;
/// Onde se guarda, na energia de uma peça, o valor `k` de uma curva: a seguir às partes de um
/// transformador.
pub(super) const fn bias_part(curve: usize, k: usize) -> u8 {
    (10 + 5 * curve + k) as u8
}

impl<'a> Clock<'a> {
    pub fn of(energy: &'a Energy) -> Self {
        Self {
            now: energy.seconds,
            step: energy.step,
            start: energy,
        }
    }

    /// Onde se guarda a energia de um ramo, e a do início do passo.
    pub fn held(&self, branch: &Branch) -> Option<((i32, u8), f64)> {
        let (Element::Capacitor { start, .. } | Element::Coil { start, .. }) = branch.element
        else {
            return None;
        };
        let key = (branch.item, 0);
        Some((key, self.start.start.get(&key).copied().unwrap_or(start)))
    }

    /// O ponto em que estava cada curva de um semicondutor, pela ordem delas.
    pub fn bias_of(&self, item: i32) -> [Bias; MOST_CURVES] {
        std::array::from_fn(|curve| {
            let part = |k| (item, bias_part(curve, k));
            std::array::from_fn(|k| self.start.start.get(&part(k)).copied().unwrap_or(0.0))
        })
    }

    /// O mesmo para um transformador: a corrente da fuga e a que o magnetiza.
    pub fn held_by(&self, couple: &Couple) -> [((i32, u8), f64); 2] {
        [1, 2].map(|part| {
            let key = (couple.item, part + 2 * couple.core);
            (key, self.start.start.get(&key).copied().unwrap_or(0.0))
        })
    }
}

impl Feed<'_> {
    /// A parte que não vem de geradores: a contínua e a alternada das alimentações.
    fn base(&self, point: usize) -> Level {
        let level = self.trees.known[point].map_or(Level::default(), |k| k.level);
        let swings = self.trees.swings[point].iter();
        swings.fold(level, |sum, &(i, sign)| {
            sum - self.pairs[i].level.scaled(sign)
        })
    }

    /// A tensão imposta a um ponto no instante `t`.
    pub fn volts(&self, point: usize, t: f64) -> f64 {
        let base = self.base(point);
        let sine = match (base.re, base.im) {
            (0.0, 0.0) => 0.0,
            (re, im) => {
                let turn = TAU * self.trees.hz[point].unwrap_or(0.0) * t;
                SQRT_2 * (re * turn.sin() + im * turn.cos())
            }
        };
        let swings = self.trees.swings[point].iter();
        let signals = swings.filter_map(|&(i, sign)| Some(sign * self.pairs[i].signal()?.at(t)));
        base.dc + sine + signals.sum::<f64>() + self.drift(point, t)
    }

    /// Se a tensão imposta a um ponto é sempre a mesma.
    pub fn is_still(&self, point: usize) -> bool {
        let base = self.base(point);
        let is_direct = (base.re, base.im) == (0.0, 0.0);
        is_direct && self.trees.swings[point].is_empty() && !self.is_drifting(point)
    }

    /// Quanto os geradores lentos ainda vão mudar até ao fim do passo. A partir daí ficam parados.
    fn drift(&self, point: usize, t: f64) -> f64 {
        let before = t - self.clock.now;
        if before >= 0.0 {
            return 0.0;
        }
        let drifts = self.trees.drifts[point].iter();
        drifts
            .map(|&(i, sign)| match self.pairs[i].swing {
                Swing::Slow(signal, end) => sign * (signal.at(end + before) - signal.at(end)),
                Swing::Sensor(ramp) => sign * (ramp.at(before, self.clock.step) - ramp.to),
                _ => 0.0,
            })
            .sum()
    }

    fn tones(&self, points: impl Iterator<Item = usize>) -> Vec<Tone> {
        let mut all: Vec<Tone> = Vec::new();
        let mut add = |tone: Tone| {
            if !all.contains(&tone) {
                all.push(tone);
            }
        };
        for p in points {
            if self.base(p).is_ac() {
                add(Tone {
                    hz: self.trees.hz[p].unwrap_or(0.0),
                    pure: true,
                    signal: None,
                });
            }
            for &(i, _) in &self.trees.swings[p] {
                if let Some(signal) = self.pairs[i].signal() {
                    add(Tone {
                        hz: signal.hz(),
                        pure: signal.is_sine(),
                        signal: Some(i),
                    });
                }
            }
        }
        all
    }

    /// Se um gerador lento muda a tensão deste ponto durante o passo.
    pub fn is_drifting(&self, point: usize) -> bool {
        !self.trees.drifts[point].is_empty()
    }

    /// Se uma só conta com fasores chega para estes pontos, sem semicondutores: tudo em contínua,
    /// tudo em seno à mesma frequência, ou uma só onda de outra forma.
    pub fn is_steady(&self, points: impl Iterator<Item = usize>) -> bool {
        let tones = self.tones(points);
        match tones.as_slice() {
            [] | [_] => true,
            [first, rest @ ..] => first.pure && rest.iter().all(|t| t.pure && t.hz == first.hz),
        }
    }
}

/// Se ao fim deste tempo todas as ondas estão como no princípio.
fn repeats(tones: &[Tone], seconds: f64) -> bool {
    tones.iter().all(|t| {
        let cycles = t.hz * seconds;
        (cycles - cycles.round()).abs() < 1e-6 * cycles
    })
}

/// Quanto dura a medição (s) e em quantos instantes.
fn window(tones: &[Tone]) -> Option<(f64, usize)> {
    let hz = || tones.iter().map(|t| t.hz);
    let (low, high) = (hz().fold(f64::INFINITY, f64::min), hz().fold(0.0, f64::max));
    let mut lengths = (1..=MOST_CYCLES).map(|k| f64::from(k) / low);
    let seconds = lengths.find(|&s| repeats(tones, s)).unwrap_or(CYCLES / low);
    let cycles = high * seconds;
    let steps = (cycles * FINE).min(MANY.max(cycles * COARSE)).ceil();
    (steps.is_finite() && steps <= TOO_MANY).then_some((seconds, steps as usize))
}

/// A soma de uma grandeza ao longo da medição.
#[derive(Default, Clone, Copy)]
struct Sum {
    mean: f64,
    sin: f64,
    cos: f64,
    square: f64,
}

impl Sum {
    fn add(&mut self, x: f64, (sin, cos): (f64, f64)) {
        self.mean += x;
        self.sin += x * sin;
        self.cos += x * cos;
        self.square += x * x;
    }

    /// O valor médio e a componente à frequência principal.
    fn level(&self, n: f64) -> Level {
        Level {
            dc: self.mean / n,
            re: self.sin * SQRT_2 / n,
            im: self.cos * SQRT_2 / n,
        }
    }

    fn rms(&self, n: f64) -> f64 {
        (self.square / n).sqrt()
    }
}

/// O que se mediu: a tensão de cada ponto, a leitura de cada ramo, a do primário e a do secundário
/// de cada transformador, e a energia e o ponto de cada curva no fim do passo.
#[derive(Clone)]
pub(super) struct Found {
    pub points: Vec<(usize, Level)>,
    pub branches: Vec<(usize, BranchReading)>,
    pub couples: Vec<(usize, [BranchReading; 2])>,
    /// Os caminhos de cada semicondutor.
    pub chips: Vec<(usize, Vec<BranchReading>)>,
    pub stored: Vec<((i32, u8), f64)>,
    /// A corrente eficaz em cada fusível ao longo do passo, se ele se seguiu no tempo.
    pub heating: Vec<(usize, f64)>,
    /// Os ramos de corrente dos wattímetros, com a tensão da outra bobina.
    pub powers: Vec<(usize, BranchReading)>,
    /// O que os aparelhos seguiram ponto a ponto, pelo ramo.
    pub tracks: Vec<(usize, Track)>,
    /// O que os ramos mediram ao longo do passo, se ele não acabou como começou.
    pub during: Vec<(usize, BranchReading)>,
}

/// Mede o que se pede. Vazio se a onda for longa de mais ou a conta não tiver resposta.
pub(super) fn measure(
    feed: Feed,
    parts: &Parts,
    wanted: &Members,
    places: &[Place],
) -> Option<Found> {
    let mut seen = HashSet::default();
    let points: Vec<usize> = wanted.points(parts).filter(|&p| seen.insert(p)).collect();
    let key = Key::new(feed, parts, wanted, &points, places);
    if let Some((_, found)) = feed.done.0.borrow().iter().find(|(k, _)| *k == key) {
        return found.clone();
    }
    let found = Rig::new(feed, parts, wanted, &points, places)
        .and_then(|rig| follow(rig, feed, parts, wanted, &points));
    feed.done.0.borrow_mut().push((key, found.clone()));
    found
}

/// Tudo de que a conta depende. Compara-se por valores: escrevê-los custava tanto como a conta.
#[derive(PartialEq)]
struct Key {
    time: [f64; 2],
    branches: Vec<BranchKey>,
    couples: Vec<CoupleKey>,
    chips: Vec<(usize, Vec<usize>, Kind, [Bias; MOST_CURVES])>,
    points: Vec<(usize, Place, Option<f64>)>,
    /// As fontes de cada ponto, com o sinal, pela ordem dos pontos.
    sources: Vec<(usize, usize, f64, Level, Swing)>,
}

/// Um ramo: o número, os pontos, a peça, a condutância, a energia e o que se segue nele.
type BranchKey = (
    usize,
    [usize; 2],
    Element,
    f64,
    Option<((i32, u8), f64)>,
    Option<f64>,
);

/// Um transformador: o número, os pontos, os enrolamentos e a energia.
type CoupleKey = (usize, [usize; 4], Windings, [((i32, u8), f64); 2]);

impl Key {
    fn new(
        feed: Feed,
        parts: &Parts,
        wanted: &Members,
        points: &[usize],
        places: &[Place],
    ) -> Self {
        let trees = feed.trees;
        let branch = |&i: &usize| {
            let b = &parts.branches[i];
            let held = feed.clock.held(b);
            (i, [b.a, b.b], b.element, b.siemens, held, b.follow)
        };
        let couple = |&i: &usize| {
            let c = &parts.couples[i];
            (i, c.pins, c.windings, feed.clock.held_by(c))
        };
        let chip = |&i: &usize| {
            let c = &parts.chips[i];
            (i, c.pins.clone(), c.kind, feed.clock.bias_of(c.item))
        };
        let sources = points.iter().flat_map(|&p| {
            let all = trees.swings[p].iter().chain(&trees.drifts[p]);
            all.map(move |&(i, sign)| (p, i, sign, feed.pairs[i].level, feed.pairs[i].swing))
        });
        Self {
            time: [feed.clock.now, feed.clock.step],
            branches: wanted.branches.iter().map(branch).collect(),
            couples: wanted.couples.iter().map(couple).collect(),
            chips: wanted.chips.iter().map(chip).collect(),
            points: (points.iter())
                .map(|&p| (p, places[p], trees.hz[p]))
                .collect(),
            sources: sources.collect(),
        }
    }
}

/// Segue o circuito no tempo e mede-o.
fn follow(
    mut rig: Rig,
    feed: Feed,
    parts: &Parts,
    wanted: &Members,
    points: &[usize],
) -> Option<Found> {
    let mut tones = feed.tones(points.iter().copied());
    // Os dentes de uma roda são um ritmo como o de um gerador.
    for &i in &wanted.branches {
        if let Element::Toothed(wheel) = parts.branches[i].element {
            tones.push(Tone {
                hz: wheel.hz(),
                pure: false,
                signal: Some(usize::MAX - i),
            });
        }
    }
    let pairs = wattmeters(parts, wanted);
    let asked = (wanted.branches.iter()).filter_map(|&i| parts.branches[i].follow);
    let asked = asked.fold(0.0, f64::max);
    let fastest = tones.iter().map(|t| t.hz).fold(0.0, f64::max);
    let drifting = points.iter().any(|&p| feed.is_drifting(p));
    // Uma onda que se repete mede-se por períodos inteiros; o que muda devagar, ao longo do passo.
    let changing = drifting || tones.is_empty() && rig.stores();
    let metered = (wanted.branches.iter()).any(|&i| parts.branches[i].meter);
    if changing && metered {
        rig.sum_whole(pairs.iter().map(|&(_, own, other)| (own, other)).collect());
    }
    let stores = changing && metered
        || rig.stores()
        || rig.heats()
        || rig.is_followed()
        || rig.takes_time(fastest);
    let mut heating = Vec::new();
    if stores {
        advance(&mut rig, feed, &tones, points, asked)?;
        heating = rig.heating();
    } else if tones.is_empty() {
        rig.rewind(feed.clock.now);
        rig.rest();
        rig.step(INSTANT)?;
    }
    let mut stored = rig.stored();
    let followed =
        (wanted.branches.iter().copied()).filter(|&i| parts.branches[i].follow.is_some());
    let tracks = followed.zip(rig.take_tracks()).collect();
    let (during, whole_powers) = rig.whole(feed.clock.step).unwrap_or_default();
    let during = (wanted.branches.iter().copied()).zip(during).collect();
    if tones.is_empty() {
        let r = rig.readings()?;
        let steady = |&(volts, amps): &(f64, f64)| BranchReading {
            volts: Level::dc(volts),
            amps: Level::dc(amps),
            wave: None,
        };
        return Some(Found {
            points: (points.iter().copied())
                .zip(rig.volts().map(Level::dc))
                .collect(),
            branches: (wanted.branches.iter().copied())
                .zip(r.iter().map(steady))
                .collect(),
            couples: pairs_of(wanted, &r, steady),
            chips: chips_of(&rig, wanted, &r, steady),
            stored,
            heating,
            powers: match whole_powers.is_empty() {
                true => (pairs.iter())
                    .map(|&(i, own, other)| (i, steady(&(r[other].0, r[own].1))))
                    .collect(),
                false => (pairs.iter().map(|p| p.0)).zip(whole_powers).collect(),
            },
            tracks,
            during,
        });
    }
    let (seconds, steps) = window(&tones)?;
    let dt = seconds / steps as f64;
    let main = (tones.iter().find(|t| t.signal.is_none())).unwrap_or(tones.first()?);
    if !stores {
        // A meio de cada intervalo, para um salto não cair em cima de um instante.
        rig.rewind(-0.5 * dt);
    }
    let mut volts = vec![Sum::default(); points.len()];
    let mut sums: Vec<(Sum, Sum, f64)> = Vec::new();
    let mut products = vec![0.0; pairs.len()];
    for _ in 0..steps {
        rig.step(dt)?;
        let turn = (TAU * main.hz * rig.seconds()).sin_cos();
        for (sum, v) in volts.iter_mut().zip(rig.volts()) {
            sum.add(v, turn);
        }
        let readings = rig.readings()?;
        sums.resize_with(readings.len(), Default::default);
        for (sum, &(_, own, other)) in products.iter_mut().zip(&pairs) {
            *sum += readings[other].0 * readings[own].1;
        }
        for ((volts, amps, watts), (u, i)) in sums.iter_mut().zip(readings) {
            volts.add(u, turn);
            amps.add(i, turn);
            *watts += u * i;
        }
    }
    if !stores {
        stored = rig.stored();
    }
    let n = steps as f64;
    let one_sine = tones.iter().all(|t| t.pure && t.hz == main.hz);
    let reading = |(volts, amps, watts): &(Sum, Sum, f64)| {
        // Com energia guardada, passado o arranque, volta a ser um seno como os outros.
        let is_sine = |sum: &Sum| {
            let all = sum.rms(n);
            (all - sum.level(n).shown().abs()).abs() <= PURE * all
        };
        let wave = Wave {
            volts: volts.rms(n),
            amps: amps.rms(n),
            watts: watts / n,
        };
        let steady = stores && one_sine && is_sine(volts) && is_sine(amps);
        BranchReading {
            volts: volts.level(n),
            amps: amps.level(n),
            wave: (!steady).then_some(wave),
        }
    };
    Some(Found {
        points: (points.iter().copied())
            .zip(volts.iter().map(|s| s.level(n)))
            .collect(),
        branches: (wanted.branches.iter().copied())
            .zip(sums.iter().map(reading))
            .collect(),
        couples: pairs_of(wanted, &sums, reading),
        chips: chips_of(&rig, wanted, &sums, reading),
        stored,
        heating,
        powers: match whole_powers.is_empty() {
            true => (pairs.iter().zip(&products))
                .map(|(&(i, own, other), &watts)| {
                    (i, reading(&(sums[other].0, sums[own].1, watts)))
                })
                .collect(),
            false => (pairs.iter().map(|p| p.0)).zip(whole_powers).collect(),
        },
        tracks,
        during,
    })
}

/// Os wattímetros medidos por inteiro: o ramo da corrente, e o lugar dele e o da tensão entre os
/// ramos pedidos.
fn wattmeters(parts: &Parts, wanted: &Members) -> Vec<(usize, usize, usize)> {
    let place = |j: usize| wanted.branches.iter().position(|&i| i == j);
    let pair = |(own, &i): (usize, &usize)| Some((i, own, place(parts.branches[i].partner?)?));
    wanted
        .branches
        .iter()
        .enumerate()
        .filter_map(pair)
        .collect()
}

/// As leituras dos transformadores vêm a seguir às dos ramos, duas a duas.
fn pairs_of<T>(
    wanted: &Members,
    all: &[T],
    read: impl Fn(&T) -> BranchReading,
) -> Vec<(usize, [BranchReading; 2])> {
    let first = wanted.branches.len();
    let two = all[first..first + 2 * wanted.couples.len()]
        .as_chunks::<2>()
        .0;
    (wanted.couples.iter().copied())
        .zip(two.iter().map(|r| r.each_ref().map(&read)))
        .collect()
}

/// As dos semicondutores vêm no fim, tantas quantos os caminhos de cada um.
fn chips_of<T>(
    rig: &Rig,
    wanted: &Members,
    all: &[T],
    read: impl Fn(&T) -> BranchReading,
) -> Vec<(usize, Vec<BranchReading>)> {
    let mut rest = &all[wanted.branches.len() + 2 * wanted.couples.len()..];
    let mut take = |count: usize| {
        let (mine, others) = rest.split_at(count);
        rest = others;
        mine.iter().map(&read).collect()
    };
    (wanted.chips.iter().zip(rig.paths()))
        .map(|(&i, &count)| (i, take(count)))
        .collect()
}

/// Leva o circuito do início ao fim do passo da simulação. `asked` é o que os aparelhos querem ver
/// de uma vez (s).
fn advance(rig: &mut Rig, feed: Feed, tones: &[Tone], points: &[usize], asked: f64) -> Option<()> {
    let Clock { now, step, .. } = feed.clock;
    // Antes do primeiro passo, só se quer a leitura.
    let mut step = step.max(1e-9);
    let hz = tones.iter().map(|t| t.hz).fold(0.0, f64::max);
    if rig.controls() {
        // Vai o passo todo, como abaixo.
    } else if hz > 0.0 && rig.forgets() {
        step = step.min(asked.max(REMEMBERED / hz));
    } else if !rig.stores() && hz * step * COARSE > TOO_MANY {
        // Só o calor precisa do tempo todo: numa onda muito rápida, uma parte dela vale pelo resto.
        let part = MOST / COARSE / hz;
        rig.hurry_heat(step / part);
        step = part;
    }
    let start = now - step;
    let drifting = points.iter().any(|&p| feed.is_drifting(p));
    let least = if drifting { DRIFTING } else { STILL };
    let ringing = (rig.rings_at() * step * RINGING).min(MOST);
    let cycles = hz * step;
    let warming = if rig.heats() { step / WARMING } else { 0.0 };
    let turning = if rig.turns() { step / TURNING } else { 0.0 };
    let slow = warming.max(turning).min(MOST);
    if rig.controls() {
        // O relógio dos blocos é o mesmo a qualquer velocidade: não se salta por cima de nada, e o
        // que os aparelhos seguem é um troço só.
        let shape = match asked {
            _ if !rig.is_followed() || asked == 0.0 => 0.0,
            f64::INFINITY => FOLLOWED,
            _ => FOLLOWED * step / asked,
        };
        let wanted = ringing.max(slow).max(cycles * TURN).max(shape);
        let steps = controls::samples(step, wanted.min(MOST.max(cycles * COARSE)));
        if steps > TOO_MANY {
            return None;
        }
        if feed.clock.step == 0.0 {
            rig.freeze_controls();
        }
        rig.rewind(start);
        return match rig.is_followed() {
            true => rig.record(step, steps as usize),
            false => rig.run(step, steps as usize),
        };
    }
    let steps = least.max(ringing).max(cycles * TURN).max(slow);
    if rig.is_followed() {
        return record(rig, tones, (start, step), (steps, asked));
    }
    if steps <= MOST {
        rig.rewind(start);
        return rig.run(step, steps.ceil() as usize);
    }
    // Muitos períodos num passo: sem semicondutores, salta-se por eles.
    if let Some((period, steps)) = window(tones).filter(|_| !rig.has_curves()) {
        let whole = (step / period).floor();
        if whole >= 1.0 && repeats(tones, period) {
            rig.leap(start, period, steps, whole as u64)?;
            let rest = step - whole * period;
            let part = (steps as f64 * rest / period).ceil() as usize;
            rig.rewind(now - rest);
            return if part > 0 {
                rig.run(rest, part)
            } else {
                Some(())
            };
        }
    }
    let steps = MOST.max(cycles * COARSE);
    if steps > TOO_MANY {
        return None;
    }
    rig.rewind(start);
    rig.run(step, steps.ceil() as usize)
}

/// O mesmo, a guardar o que os aparelhos seguem: o princípio e o fim do passo, com o tempo que eles
/// pedem em cada um. Se couber, guarda-se tudo. `steps` são os instantes que o passo todo pede.
fn record(
    rig: &mut Rig,
    tones: &[Tone],
    (start, step): (f64, f64),
    (steps, asked): (f64, f64),
) -> Option<()> {
    let hz = tones.iter().map(|t| t.hz).fold(0.0, f64::max);
    // Os instantes para um troço, com o tamanho que ele pode ter.
    let instants = |seconds: f64| {
        let wanted = steps * seconds / step;
        let shape = match asked {
            0.0 => 0.0,
            // Um capacímetro cronometra uma subida que pode ser muito curta.
            f64::INFINITY => FOLLOWED,
            _ => FOLLOWED * (seconds / asked).min(1.0),
        };
        let coarse = (hz * seconds * COARSE).max(MOST);
        wanted.max(shape).min(coarse).max(1.0).ceil()
    };
    rig.rewind(start);
    if step <= 2.0 * asked || steps <= MOST && asked == 0.0 {
        let all = instants(step);
        if all <= TOO_MANY {
            return rig.record(step, all as usize);
        }
    }
    // O que se consegue seguir de uma onda rápida.
    let most = if hz > 0.0 { MOST / COARSE / hz } else { step };
    let part = asked.min(most).min(step / 2.0);
    if part < asked.min(step / 2.0) {
        rig.missed();
    }
    if part > 0.0 {
        rig.record(part, instants(part) as usize)?;
    }
    let rest = step - 2.0 * part;
    if rest > 0.0 {
        between(rig, tones, (start + part, rest), steps * rest / step)?;
    }
    let last = part.max(INSTANT.min(step / 2.0));
    rig.record(last, instants(last) as usize)
}

/// O meio de um passo, que ninguém segue.
fn between(rig: &mut Rig, tones: &[Tone], (start, seconds): (f64, f64), steps: f64) -> Option<()> {
    let hz = tones.iter().map(|t| t.hz).fold(0.0, f64::max);
    if steps > MOST {
        if let Some((period, each)) = window(tones).filter(|_| !rig.has_curves()) {
            let whole = (seconds / period).floor();
            if whole >= 1.0 && repeats(tones, period) {
                rig.leap(start, period, each, whole as u64)?;
                let rest = seconds - whole * period;
                rig.rewind(start + seconds - rest);
                let part = (each as f64 * rest / period).ceil() as usize;
                return if part > 0 {
                    rig.run(rest, part)
                } else {
                    Some(())
                };
            }
        }
    }
    let steps = steps.min(MOST.max(hz * seconds * COARSE));
    (steps <= TOO_MANY).then_some(())?;
    rig.run(seconds, steps.max(1.0).ceil() as usize)
}
