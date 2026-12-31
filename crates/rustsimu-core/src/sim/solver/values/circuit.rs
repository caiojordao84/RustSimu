//! Uma rede de nós e ramos resolvida passo a passo no tempo.
//!
//! Com bobinas ou condensadores, cada passo resolve ao mesmo tempo o primeiro terço e o fim dele
//! (Radau IIA, de ordem 3 e estável em L). Uma fonte que salta ou um díodo que comuta não deixam
//! oscilações falsas, e uma ressonância mantém a amplitude. A matriz fica fatorizada enquanto o
//! passo e os díodos não mudarem. Com curvas na rede, cada volta tem a sua matriz.

mod conflicts;
mod modes;
mod parts;
mod shafts;

use super::curves::{Controls, Curve, Flow};
use super::factors::Factors;
use super::memory::{State, ANYWHERE, OFF};
use super::{Element, Error, Reading, Source};
pub use conflicts::Imposes;
use parts::{Branch, Coupling, Device, Transformer};

/// Em que ponto do passo fica cada conta, e quanto cada inclinação pesa nela. Sem energia guardada,
/// basta a do fim.
pub(in crate::sim::solver) const POINTS: [f64; 2] = [1.0 / 3.0, 1.0];
const WEIGHTS: Pair2 = [[5.0 / 12.0, -1.0 / 12.0], [0.75, 0.25]];
/// O inverso de `WEIGHTS`.
const SLOPES: Pair2 = [[1.5, 0.5], [-4.5, 2.5]];
/// Um díodo que não conduz (S). Numa ponte com os quatro cortados, só isto diz onde fica a saída:
/// menos do que isto perdia-se nos restos da conta.
const LEAK: f64 = 1e-9;
/// Um díodo só muda de estado se a tensão passar do limiar mais do que isto (V).
const DEAD_BAND: f64 = 1e-6;
/// Um circuito de díodos que não assenta ao fim destas voltas não tem conta.
const MOST_TURNS: usize = 2048;
/// Voltas em que os díodos mudam todos de uma vez. Se andarem em círculo, passam a mudar um a um,
/// sempre o primeiro que está mal (o método de Murty), o que acaba por assentar.
const TURNS_TOGETHER: usize = 12;
/// Uma curva assentou quando a reta dá nela a mesma corrente, com esta margem (parte do valor, mais
/// uns amperes). Em tensão não servia: num díodo cortado, a tensão só está presa pela fuga.
const SETTLED: f64 = 1e-7;
const SETTLED_AMPS: f64 = 1e-11;
/// Voltas dadas às curvas para assentarem. Se não chegarem, cada uma passa a ter ao lado uma
/// condutância (S) que a puxa para o ponto onde estava, cada vez mais fraca. É o que faz um circuito
/// com dois estados estáveis cair num deles, em vez de saltar de um para o outro.
const TURNS_ALONE: usize = 60;
/// Voltas ao fim das quais um operacional que não deixa a conta assentar passa a um limite.
const TURNS_STUCK: usize = 24;
const FIRST_HELP: f64 = 1.0;
/// O que fica dela em cada volta. Sempre que não chega ao fim, repete mais devagar (a raiz disto).
const EASING: f64 = 0.4;
const LAST_HELP: f64 = 1e-11;
/// Combinações de díodos com a matriz guardada.
const MOST_FACTORS: usize = 32;

type Pair2 = [[f64; 2]; 2];
/// O que fica guardado de uma curva: as tensões que mandam nela, o modo e a saída.
pub(in crate::sim::solver) type Bias = [f64; 5];
/// Margem dos restos da conta, em partes da corrente que as tensões dos nós dariam.
const ROUNDING: f64 = 1e-14;

/// Os índices dos nós são locais; os dos ramos seguem a ordem de entrada.
#[derive(Debug, Clone, Default)]
pub struct Circuit {
    sources: Vec<Option<Source>>,
    branches: Vec<Branch>,
    transformers: Vec<Transformer>,
    couplings: Vec<Coupling>,
    devices: Vec<Device>,
    seconds: f64,
    /// As tensões dos nós no fim do último passo.
    volts: Vec<f64>,
    /// Os veios e o ângulo de cada um.
    angles: Vec<(usize, f64)>,
    /// A linha de cada nó sem fonte. Vazio se a rede mudou desde a última conta.
    rows: Vec<Option<usize>>,
    /// As matrizes já fatorizadas, pelos díodos que conduzem, pelos redutores e pelo passo.
    factors: Vec<(Vec<[bool; 2]>, f64, Factors)>,
    /// O início e a duração do passo que se está a partir em bocados.
    whole: Option<(f64, f64)>,
    /// Se uma peça disparou ou largou durante a última conta, mesmo que tenha voltado atrás.
    fired: bool,
    resting: bool,
    /// Quantas vezes conta cada segundo para o calor.
    pace: Option<f64>,
}

impl Circuit {
    pub(in crate::sim::solver) fn starting_at(seconds: f64) -> Self {
        Self {
            seconds,
            ..Self::default()
        }
    }

    pub fn seconds(&self) -> f64 {
        self.seconds
    }

    pub fn node(&mut self, source: Option<Source>) -> usize {
        self.sources.push(source);
        self.rows.clear();
        self.sources.len() - 1
    }

    /// Fixa a tensão de um nó. Devolve a fonte que lá estava.
    pub(in crate::sim::solver) fn fix(&mut self, node: usize, source: Source) -> Option<Source> {
        let old = self.sources[node].replace(source);
        if old.is_none() {
            self.rows.clear();
        }
        old
    }

    /// Muda a tensão de uma fonte de dois bornes.
    pub(in crate::sim::solver) fn drive(&mut self, branch: usize, source: Source) {
        self.branches[branch].element = Element::Voltage(source);
    }

    /// Volta a outro instante, com as peças e a energia como estão.
    pub(in crate::sim::solver) fn rewind(&mut self, seconds: f64) {
        self.seconds = seconds;
    }

    /// A tensão de um nó no fim do último passo.
    pub fn volts(&self, node: usize) -> f64 {
        self.volts.get(node).copied().unwrap_or_default()
    }

    pub fn connect(&mut self, a: usize, b: usize, element: Element) -> Result<usize, Error> {
        if a.max(b) >= self.sources.len() {
            return Err(Error::MissingPin);
        }
        let valid = match element {
            Element::Voltage(src) => src.at(0.0).is_finite(),
            Element::Current(amps) => amps.is_finite(),
            Element::Resistor(v) | Element::Capacitor(v) | Element::Inductor(v) => positive(v),
            Element::Diode { threshold, ohms } => {
                threshold.is_finite() && threshold >= 0.0 && positive(ohms)
            }
        };
        if !valid {
            return Err(Error::InvalidValue);
        }
        self.branches.push(Branch {
            a,
            b,
            element,
            last: Reading::default(),
        });
        self.rows.clear();
        Ok(self.branches.len() - 1)
    }

    /// Um transformador ideal. O primeiro nó de cada par é o do ponto.
    pub fn transformer(
        &mut self,
        primary: (usize, usize),
        secondary: (usize, usize),
        ratio: f64,
    ) -> Result<usize, Error> {
        let pins = [primary.0, primary.1, secondary.0, secondary.1];
        if pins.iter().any(|&n| n >= self.sources.len()) {
            return Err(Error::MissingPin);
        }
        if !positive(ratio) {
            return Err(Error::InvalidValue);
        }
        self.transformers.push(Transformer {
            primary,
            secondary,
            ratio,
            efficiency: 1.0,
            last: Default::default(),
        });
        self.rows.clear();
        Ok(self.transformers.len() - 1)
    }

    /// Enrolamentos no mesmo ferro: a soma das tensões de cada par de nós, vezes o peso, é zero.
    pub(super) fn couple(&mut self, pairs: &[((usize, usize), f64)]) -> Result<(), Error> {
        let missing = |&((a, b), _): &((usize, usize), f64)| a.max(b) >= self.sources.len();
        if pairs.iter().any(missing) {
            return Err(Error::MissingPin);
        }
        let pairs = pairs.to_vec();
        self.couplings.push(Coupling { pairs });
        self.rows.clear();
        Ok(())
    }

    /// Uma peça de curvas, com os nós pela ordem dos bornes dela.
    pub fn device(&mut self, pins: &[usize], curve: Curve) -> Result<usize, Error> {
        if pins.len() != curve.pins() || pins.iter().any(|&n| n >= self.sources.len()) {
            return Err(Error::MissingPin);
        }
        if !curve.is_valid() {
            return Err(Error::InvalidValue);
        }
        self.devices.push(Device {
            pins: pins.to_vec(),
            curve,
            at: Controls::default(),
            state: State::default(),
            window: [ANYWHERE; 2],
            last: vec![0.0; pins.len()],
        });
        self.rows.clear();
        Ok(self.devices.len() - 1)
    }

    /// A corrente que entra em cada borne de uma peça de curvas (A).
    pub fn entering(&self, device: usize) -> Option<&[f64]> {
        self.devices.get(device).map(|d| d.last.as_slice())
    }

    /// O ponto em que uma curva está e o que ela guarda. É a memória de um biestável ou de um
    /// tirístor, e de onde a conta seguinte parte.
    pub(in crate::sim::solver) fn bias(&self, device: usize) -> Bias {
        let Device { at, state, .. } = &self.devices[device];
        [at[0], at[1], at[2], state.mode, state.level]
    }

    pub(in crate::sim::solver) fn set_bias(&mut self, device: usize, bias: Bias) {
        let [a, b, c, mode, level] = bias;
        let device = &mut self.devices[device];
        (device.at, device.state) = ([a, b, c], State { mode, level });
    }

    /// Se um tirístor, um TRIAC, um DIAC ou um unijunção está disparado.
    pub fn is_fired(&self, device: usize) -> bool {
        self.devices[device].state.mode != OFF
    }

    /// O circuito está parado: a saída de um operacional já chegou onde ia.
    pub(in crate::sim::solver) fn rest(&mut self) {
        self.resting = true;
    }

    /// O calor conta-se `pace` vezes mais depressa: quem só segue uma parte do tempo, numa onda que se
    /// repete, aquece o que aquecia no tempo todo.
    pub(in crate::sim::solver) fn hurry_heat(&mut self, pace: f64) {
        self.pace = Some(pace);
    }

    /// Troca um ramo por outro, como quem abre ou fecha um contacto. A energia guardada mantém-se se
    /// o tipo de peça for o mesmo.
    pub fn replace(&mut self, branch: usize, element: Element) -> Result<(), Error> {
        let (a, b) = match self.branches.get(branch) {
            Some(old) => (old.a, old.b),
            None => return Err(Error::MissingPin),
        };
        if let (Element::Current(_), Element::Current(amps)) =
            (self.branches[branch].element, element)
        {
            // Uma corrente não entra na matriz, só no que se lhe pede: com o resto na mesma, as
            // contas já feitas servem. Um controlador muda a dele a cada instante.
            if amps.is_finite() && self.devices.is_empty() {
                self.branches[branch].element = element;
                return Ok(());
            }
        }
        self.connect(a, b, element)?;
        let mut new = self.branches.pop().expect("acabou de entrar");
        if std::mem::discriminant(&new.element)
            == std::mem::discriminant(&self.branches[branch].element)
        {
            new.last = self.branches[branch].last;
        }
        self.branches[branch] = new;
        Ok(())
    }

    /// Começa com um condensador carregado (V) ou uma bobina percorrida por corrente (A).
    pub fn charge(&mut self, branch: usize, value: f64) -> Result<(), Error> {
        if !value.is_finite() {
            return Err(Error::InvalidValue);
        }
        let b = self.branches.get_mut(branch).ok_or(Error::MissingPin)?;
        match b.element {
            Element::Capacitor(_) => b.last.volts = value,
            Element::Inductor(_) => b.last.amps = value,
            _ => return Err(Error::InvalidValue),
        }
        Ok(())
    }

    pub(super) fn start_from(&mut self, branch: usize, last: Reading) {
        self.branches[branch].last = last;
    }

    pub fn reading(&self, branch: usize) -> Option<Reading> {
        self.branches.get(branch).map(|b| b.last)
    }

    pub(super) fn readings(&self) -> impl Iterator<Item = Reading> + '_ {
        self.branches.iter().map(|b| b.last)
    }

    /// O primário e o secundário. A corrente é positiva quando entra pelo ponto.
    pub fn windings(&self, transformer: usize) -> Option<[Reading; 2]> {
        self.transformers.get(transformer).map(|t| t.last)
    }

    /// A energia guardada nos condensadores e nas bobinas (J).
    pub fn stored(&self) -> f64 {
        let energy = |b: &Branch| match b.element {
            Element::Capacitor(c) => 0.5 * c * b.last.volts.powi(2),
            Element::Inductor(l) => 0.5 * l * b.last.amps.powi(2),
            _ => 0.0,
        };
        self.branches.iter().map(energy).sum()
    }

    /// Dá uma linha da matriz a cada nó sem fonte. Uma ilha sem fonte precisa de uma referência
    /// qualquer, mesmo com carga armazenada: o primeiro nó dela.
    fn place_rows(&mut self) {
        let mut adj = vec![vec![]; self.sources.len()];
        let pairs = (self.branches.iter().map(|b| (b.a, b.b))).chain(
            self.transformers
                .iter()
                .flat_map(|t| [t.primary, t.secondary]),
        );
        let pairs = pairs.chain(self.couplings.iter().flat_map(|c| {
            let ends = c.pairs.iter();
            ends.map(|&(pair, _)| pair)
        }));
        let through = self.devices.iter().flat_map(|d| {
            let flows = d.flows(1, d.at).into_iter();
            flows.map(|f| (d.pins[f.from], d.pins[f.to]))
        });
        for (a, b) in pairs.chain(through) {
            adj[a].push(b);
            adj[b].push(a);
        }
        let mut fixed: Vec<bool> = self.sources.iter().map(Option::is_some).collect();
        let mut seen = vec![false; adj.len()];
        for i in 0..adj.len() {
            let mut stack = vec![i];
            let mut fed = seen[i];
            while let Some(n) = stack.pop() {
                if !std::mem::replace(&mut seen[n], true) {
                    fed |= fixed[n];
                    stack.extend(&adj[n]);
                }
            }
            fixed[i] |= !fed;
        }
        let mut next = 0..;
        self.rows = (fixed.iter())
            .map(|fixed| if *fixed { None } else { next.next() })
            .collect();
        self.factors.clear();
    }

    /// Avança um passo em segundos. A leitura é positiva do primeiro borne para o segundo. Se a
    /// conta falhar, fica tudo como estava. Com [`Error::Conflict`], [`Circuit::conflicts`] diz quem é.
    pub fn step(&mut self, dt: f64) -> Result<(), Error> {
        if !(self.seconds + dt).is_finite() || dt <= 0.0 {
            return Err(Error::InvalidValue);
        }
        if self.rows.len() != self.sources.len() {
            self.place_rows();
            if !self.conflicts().is_empty() {
                self.rows.clear();
                return Err(Error::Conflict);
            }
        }
        if self.devices.iter().all(|d| d.curve.memory().is_none()) {
            return self.solve_step(dt);
        }
        self.step_in_parts(dt)
    }

    fn solve_step(&mut self, dt: f64) -> Result<(), Error> {
        let t = self.seconds + dt;
        // As contas do passo: a do fim, e a do meio se houver energia guardada.
        let first = usize::from(!self.stores());
        let ways = self.transformers.iter().map(|t| [t.was_forward(); 2]);
        let on = self.branches.iter().map(|b| [b.was_on(); 2]);
        let mut on: Vec<[bool; 2]> = on.chain(ways).collect();
        let mut volts = [0, 1].map(|stage| -> Vec<f64> {
            let at = self.seconds + POINTS[stage] * dt;
            let volts = (self.sources.iter()).map(|s| s.map_or(0.0, |s| self.driven(s, stage, at)));
            volts.collect()
        });
        if volts.iter().flatten().any(|v| !v.is_finite()) {
            return Err(Error::InvalidValue);
        }
        let pace = self.pace.unwrap_or(1.0);
        let mut points: Vec<[Controls; 2]> = self.devices.iter().map(|d| [d.at; 2]).collect();
        for d in &mut self.devices {
            if let Some(memory) = d.curve.memory().filter(|_| !self.resting) {
                d.window = POINTS.map(|part| memory.window(d.state, part * dt, pace));
            }
        }
        self.fired = false;
        // O modo de onde cada peça com memória veio, e quantas vezes já mudou.
        let mut changes = vec![(OFF, 0); self.devices.len()];
        let (mut help, mut easing, mut alone) = (0.0, EASING, 0);
        for turn in 0..MOST_TURNS {
            alone += 1;
            if !points.is_empty() && alone > TURNS_ALONE {
                if help <= LAST_HELP {
                    (help, easing) = (FIRST_HELP, easing.sqrt());
                }
                help *= easing;
            }
            let lines: Vec<[Vec<Flow>; 2]> = (self.devices.iter().zip(&points))
                .map(|(d, at)| [0, 1].map(|stage| d.tangents(stage, at[stage], help)))
                .collect();
            let mut x = self.right_side(first, dt, &on, &volts, &lines);
            self.factors_for(first, dt, &on, &lines)?.solve(&mut x);
            let size = x.len() / (2 - first);
            for (stage, x) in (first..2).zip(x.chunks(size.max(1))) {
                for (v, row) in volts[stage].iter_mut().zip(&self.rows) {
                    if let Some(i) = row {
                        *v = x[*i];
                    }
                }
            }
            let mut changed = false;
            for (b, on) in self.branches.iter().zip(&mut on) {
                if let Element::Diode { threshold, .. } = b.element {
                    for (volts, on) in volts.iter().zip(on).skip(first) {
                        let conducts = {
                            let margin = if *on { -DEAD_BAND } else { DEAD_BAND };
                            volts[b.a] - volts[b.b] > threshold + margin
                        };
                        if *on != conducts && !(changed && turn >= TURNS_TOGETHER) {
                            changed = true;
                            *on = conducts;
                        }
                    }
                }
            }
            changed |= self.turn_gears(first, &x, &volts, &mut on);
            changed |= self.follow_curves(first, help, &volts, &mut points);
            let stuck = changed && alone % TURNS_STUCK == 0;
            if (!changed || stuck)
                && self.change_modes((first, stuck), &volts, &mut points, &mut changes)
            {
                (help, easing, alone) = (0.0, EASING, 0);
                changed = true;
            }
            if !changed {
                for (d, [_, end]) in self.devices.iter_mut().zip(points) {
                    d.at = end;
                }
                self.settle(&x[x.len() - size..], dt, &on, &volts)?;
                self.turn_shafts(first, dt, &volts);
                self.seconds = t;
                [_, self.volts] = volts;
                return Ok(());
            }
        }
        Err(Error::NoConvergence)
    }

    /// Leva cada curva para o ponto que a última volta deu. Diz se alguma ainda está a andar.
    fn follow_curves(
        &self,
        first: usize,
        help: f64,
        volts: &[Vec<f64>; 2],
        points: &mut [[Controls; 2]],
    ) -> bool {
        let mut moving = false;
        for (d, points) in self.devices.iter().zip(points) {
            for (stage, (volts, at)) in volts.iter().zip(points).enumerate().skip(first) {
                let aim = d.across(volts);
                let highest = volts.iter().fold(1.0_f64, |most, v| most.max(v.abs()));
                let used = 0..d.curve.controls().len();
                let helped = help * used.map(|i| (aim[i] - at[i]).abs()).sum::<f64>();
                // Um valor sem conta também conta como por assentar.
                let settled =
                    (d.flows(stage, *at).iter().zip(d.flows(stage, aim))).all(|(f, g)| {
                        let rise = f.slopes.iter().zip(aim).zip(*at);
                        let line = f.amps + rise.map(|((s, aim), at)| s * (aim - at)).sum::<f64>();
                        let missing = (line - g.amps).abs() + helped;
                        let steep = f.slopes.iter().map(|s| s.abs()).sum::<f64>();
                        let rest = ROUNDING * steep * highest;
                        missing <= SETTLED_AMPS + SETTLED * g.amps.abs() + rest
                    });
                let settled = settled && d.curve.reaches(aim, d.state);
                moving |= !settled;
                *at = if settled {
                    aim
                } else {
                    d.curve.limit(aim, *at, d.state, d.window[stage])
                };
            }
        }
        moving
    }

    /// Guarda as leituras do fim do passo. `x` tem as tensões e as correntes das fontes.
    fn settle(
        &mut self,
        x: &[f64],
        dt: f64,
        on: &[[bool; 2]],
        volts: &[Vec<f64>; 2],
    ) -> Result<(), Error> {
        let mut unknown = x[self.rows.iter().flatten().count()..].iter();
        let mut readings = Vec::with_capacity(self.branches.len());
        for (b, &on) in self.branches.iter().zip(on) {
            let [u, end] = [0, 1].map(|i| volts[i][b.a] - volts[i][b.b]);
            let amps = if b.is_source() {
                *unknown.next().expect("uma incógnita por fonte")
            } else {
                let (g, j) = b.linear(dt, on);
                // Sem conta a meio, o peso dela é zero.
                g[1][0] * u + g[1][1] * end + j[1]
            };
            if !amps.is_finite() || !end.is_finite() {
                return Err(Error::InvalidValue);
            }
            readings.push(Reading { volts: end, amps });
        }
        for (b, r) in self.branches.iter_mut().zip(readings) {
            b.last = r;
        }
        let pace = self.pace.unwrap_or(1.0);
        let seconds = if self.resting {
            f64::INFINITY
        } else {
            dt * pace
        };
        for d in &mut self.devices {
            d.last.fill(0.0);
            let u = d.across(&volts[1]);
            if let Some(memory) = d.curve.memory() {
                d.state.level = memory.level(u, d.state, d.window[1], seconds);
            }
            for f in d.tangents(1, d.at, 0.0) {
                let amps = f.amps + f.slopes.iter().zip(u).map(|(g, u)| g * u).sum::<f64>();
                d.last[f.from] += amps;
                d.last[f.to] -= amps;
            }
        }
        let unknown = unknown.skip(self.couplings.len());
        let ways = &on[self.branches.len()..];
        for ((t, &k), way) in self.transformers.iter_mut().zip(unknown).zip(ways) {
            let across = |(a, b): (usize, usize), amps| Reading {
                volts: volts[1][a] - volts[1][b],
                amps,
            };
            t.last = [
                across(t.primary, k),
                across(t.secondary, -t.ratio * t.passes(way[1]) * k),
            ];
        }
        Ok(())
    }

    /// Cada ligação entre a tensão de um nó e uma equação própria: a de uma fonte de dois bornes
    /// (Va − Vb = U), a de enrolamentos no mesmo ferro ou a de um transformador. A incógnita é a corrente.
    fn constraints(&self) -> impl Iterator<Item = Vec<(usize, f64)>> + '_ {
        let sources = (self.branches.iter())
            .filter(|b| b.is_source())
            .map(|b| vec![(b.a, 1.0), (b.b, -1.0)]);
        let couplings = self.couplings.iter().map(|c| {
            let ends = c.pairs.iter();
            ends.flat_map(|&((a, b), weight)| [(a, weight), (b, -weight)])
                .collect()
        });
        let sources = sources.chain(couplings);
        sources.chain(self.transformers.iter().map(|t| {
            vec![
                (t.primary.0, 1.0),
                (t.primary.1, -1.0),
                (t.secondary.0, -t.ratio),
                (t.secondary.1, t.ratio),
            ]
        }))
    }

    /// O que as fontes e a energia guardada trazem a cada equação, conta a conta.
    fn right_side(
        &self,
        first: usize,
        dt: f64,
        on: &[[bool; 2]],
        volts: &[Vec<f64>; 2],
        lines: &[[Vec<Flow>; 2]],
    ) -> Vec<f64> {
        let nodes = self.rows.iter().flatten().count();
        let mut all = Vec::new();
        for stage in first..2 {
            let at = self.seconds + POINTS[stage] * dt;
            let start = all.len();
            all.resize(start + nodes, 0.0);
            let x = &mut all[start..];
            for (b, &on) in self.branches.iter().zip(on).filter(|(b, _)| !b.is_source()) {
                let (g, j) = b.linear(dt, on);
                for (here, there, j) in [(b.a, b.b, j[stage]), (b.b, b.a, -j[stage])] {
                    let Some(i) = self.rows[here] else { continue };
                    x[i] -= j;
                    if self.rows[there].is_none() {
                        let known = (first..2).map(|k| g[stage][k] * volts[k][there]);
                        x[i] += known.sum::<f64>();
                    }
                }
            }
            for (d, lines) in self.devices.iter().zip(lines) {
                for f in &lines[stage] {
                    let known = (d.curve.controls().iter().zip(f.slopes))
                        .flat_map(|(&(p, q), g)| [(d.pins[p], g), (d.pins[q], -g)])
                        .filter(|(n, _)| self.rows[*n].is_none())
                        .map(|(n, g)| g * volts[stage][n]);
                    let amps = f.amps + known.sum::<f64>();
                    for (pin, amps) in [(f.from, amps), (f.to, -amps)] {
                        if let Some(i) = self.rows[d.pins[pin]] {
                            x[i] -= amps;
                        }
                    }
                }
            }
            let driven = self.branches.iter().filter_map(|b| match b.element {
                Element::Voltage(src) => Some(self.driven(src, stage, at)),
                _ => None,
            });
            let still = self.couplings.len() + self.transformers.len();
            let driven = driven.chain(std::iter::repeat_n(0.0, still));
            for (ends, across) in self.constraints().zip(driven) {
                let known = ends.iter().filter(|(n, _)| self.rows[*n].is_none());
                let known: f64 = known.map(|&(n, sign)| sign * volts[stage][n]).sum();
                all.push(across - known);
            }
        }
        all
    }

    fn factors_for(
        &mut self,
        first: usize,
        dt: f64,
        on: &[[bool; 2]],
        lines: &[[Vec<Flow>; 2]],
    ) -> Result<&Factors, Error> {
        if !lines.is_empty() {
            // As retas mudam a cada volta.
            self.factors.clear();
        }
        let known = (self.factors.iter()).position(|(k, step, _)| k == on && *step == dt);
        let at = match known {
            Some(at) => at,
            None => {
                if self.factors.len() == MOST_FACTORS {
                    self.factors.clear();
                }
                let factors = Factors::new(self.matrix(first, dt, on, lines))?;
                self.factors.push((on.to_vec(), dt, factors));
                self.factors.len() - 1
            }
        };
        Ok(&self.factors[at].2)
    }

    fn matrix(
        &self,
        first: usize,
        dt: f64,
        on: &[[bool; 2]],
        lines: &[[Vec<Flow>; 2]],
    ) -> Vec<Vec<f64>> {
        let nodes = self.rows.iter().flatten().count();
        let constraints: Vec<_> = self.constraints().collect();
        let size = nodes + constraints.len();
        let n = size * (2 - first);
        let mut m = vec![vec![0.0; n]; n];
        for (b, &on) in self.branches.iter().zip(on).filter(|(b, _)| !b.is_source()) {
            let (g, _) = b.linear(dt, on);
            for (row, g) in g[first..].iter().enumerate() {
                for (column, g) in g[first..].iter().enumerate() {
                    for (here, there) in [(b.a, b.b), (b.b, b.a)] {
                        let Some(i) = self.rows[here] else { continue };
                        m[row * size + i][column * size + i] += g;
                        if let Some(k) = self.rows[there] {
                            m[row * size + i][column * size + k] -= g;
                        }
                    }
                }
            }
        }
        for (d, lines) in self.devices.iter().zip(lines) {
            for (block, lines) in lines[first..].iter().enumerate() {
                let row = |pin: usize| self.rows[d.pins[pin]].map(|i| block * size + i);
                for f in lines {
                    for (&(p, q), g) in d.curve.controls().iter().zip(f.slopes) {
                        for (pin, g) in [(f.from, g), (f.to, -g)] {
                            let Some(i) = row(pin) else { continue };
                            for (control, g) in [(p, g), (q, -g)] {
                                if let Some(k) = row(control) {
                                    m[i][k] += g;
                                }
                            }
                        }
                    }
                }
            }
        }
        let sources = constraints.len() - self.transformers.len();
        for (stage, from) in (first..2).zip((0..n).step_by(size.max(1))) {
            for (c, ends) in constraints.iter().enumerate() {
                let k = from + nodes + c;
                let gear = c.checked_sub(sources).map(|i| {
                    let forward = on[self.branches.len() + i][stage];
                    self.transformers[i].passes(forward)
                });
                for (end, &(node, sign)) in ends.iter().enumerate() {
                    if let Some(i) = self.rows[node] {
                        // As perdas de um redutor ficam do lado do segundo veio.
                        let passes = gear.filter(|_| end >= 2).unwrap_or(1.0);
                        m[from + i][k] += sign * passes;
                        m[k][from + i] += sign;
                    }
                }
            }
        }
        m
    }
}

pub(super) fn positive(x: f64) -> bool {
    x.is_finite() && x > 0.0
}
