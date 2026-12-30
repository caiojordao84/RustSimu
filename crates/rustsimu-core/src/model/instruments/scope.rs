//! O osciloscópio de dois canais: a aquisição, o disparo e o que se mede no traço.
//!
//! O circuito calcula-se nos instantes dele, e o osciloscópio tira amostras ao seu ritmo. Assim,
//! um ritmo baixo de mais engana como num aparelho a sério, mas o programa sabe-o e avisa.

use std::collections::VecDeque;

/// Uma inversão do sinal conta se passar esta parte da distância entre o máximo e o mínimo.
const REVERSAL: f64 = 0.05;
/// Margem no instante de cada amostra, em intervalos entre amostras.
const EDGE: f64 = 1e-6;
/// Diferença entre as referências dos canais a partir da qual não podem ser a mesma (V).
const SAME: f64 = 1e-6;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Coupling {
    Direct,
    /// Sem a parte contínua.
    Alternating,
    /// A entrada ligada à referência: mostra onde está o zero.
    Ground,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Channel {
    pub coupling: Coupling,
    /// Por quanto a ponta de prova divide a tensão. O visor já a multiplica.
    pub probe: f64,
}

impl Default for Channel {
    fn default() -> Self {
        Self {
            coupling: Coupling::Direct,
            probe: 1.0,
        }
    }
}

impl Channel {
    /// O que chega à entrada do aparelho (V).
    pub fn input(&self, tip: f64) -> f64 {
        match self.coupling {
            Coupling::Ground => 0.0,
            _ => tip / self.probe,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edge {
    Rising,
    Falling,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sweep {
    /// Sem disparo ao fim de um ecrã, mostra o que houver.
    Auto,
    /// Sem disparo, fica o traço anterior.
    Normal,
    /// Uma captura, e para.
    Single,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Trigger {
    pub channel: usize,
    /// Em volts na ponta de prova.
    pub level: f64,
    pub edge: Edge,
    pub sweep: Sweep,
    /// A parte do ecrã que fica antes do disparo.
    pub before: f64,
}

/// Uma captura completa.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Trace {
    /// O instante da primeira amostra em relação ao disparo, e o intervalo entre elas (s).
    pub start: f64,
    pub step: f64,
    /// As tensões de cada canal nas pontas de prova (V).
    pub volts: [Vec<f64>; 2],
    pub triggered: bool,
    /// Os canais que mudam depressa de mais para este ritmo de amostras.
    pub undersampled: [bool; 2],
}

/// O que se mede num traço. Com um ou mais períodos no ecrã, conta-se um número certo deles.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Measures {
    pub most: f64,
    pub least: f64,
    pub mean: f64,
    pub effective: f64,
    pub hz: Option<f64>,
}

impl Measures {
    pub fn peak_to_peak(&self) -> f64 {
        self.most - self.least
    }
}

/// A primeira e a última subida pelo meio da curva, em amostras, e quantos períodos há entre elas.
/// Uma subida só conta se passar bem acima do meio, e a seguinte depois de ir bem abaixo dele.
fn rises(values: &[f64]) -> Option<(f64, f64, f64)> {
    let (least, most) = limits(values);
    if most <= least {
        return None;
    }
    let quarter = (most - least) / 4.0;
    let (middle, low, high) = (least + 2.0 * quarter, least + quarter, most - quarter);
    let mut found = Vec::new();
    let mut passed = None;
    let mut armed = true;
    for (i, v) in values.windows(2).enumerate() {
        if v[0] < middle && v[1] >= middle {
            passed = Some(i as f64 + (middle - v[0]) / (v[1] - v[0]));
        }
        if v[1] <= low {
            armed = true;
        } else if v[1] >= high && armed {
            found.extend(passed);
            armed = false;
        }
    }
    let count = found.len().checked_sub(1).filter(|&n| n > 0)?;
    Some((found[0], found[count], count as f64))
}

/// Uma forma de procurar os períodos de uma curva.
type Edges = fn(&[f64]) -> Option<(f64, f64, f64)>;

/// O mesmo pelas descidas.
fn falls(values: &[f64]) -> Option<(f64, f64, f64)> {
    let turned: Vec<f64> = values.iter().map(|v| -v).collect();
    rises(&turned)
}

/// Os períodos certos que cabem na curva, pelas subidas ou pelas descidas, conforme as que tiverem
/// mais.
fn cycles(values: &[f64]) -> Option<(f64, f64, f64)> {
    let count = |found: &Option<(f64, f64, f64)>| found.map_or(0.0, |(_, _, n)| n);
    let (up, down) = (rises(values), falls(values));
    if count(&down) > count(&up) {
        down
    } else {
        up
    }
}

fn limits(values: &[f64]) -> (f64, f64) {
    let first = (f64::INFINITY, f64::NEG_INFINITY);
    (values.iter()).fold(first, |(a, b), &v| (a.min(v), b.max(v)))
}

/// O integral de `f` entre dois pontos da curva, em amostras, com ela a direito entre amostras.
fn area(values: &[f64], (from, to): (f64, f64), f: impl Fn(f64, f64) -> f64) -> f64 {
    let at = |x: f64| {
        let i = (x as usize).min(values.len() - 2);
        values[i] + (x - i as f64) * (values[i + 1] - values[i])
    };
    let mut sum = 0.0;
    let mut x = from;
    while x < to {
        let next = (x.floor() + 1.0).min(to);
        sum += (next - x) * f(at(x), at(next));
        x = next;
    }
    sum
}

/// A média, o valor eficaz e a frequência em relação ao ritmo das amostras.
fn average(values: &[f64]) -> (f64, f64, Option<f64>) {
    let one = values.first().copied().unwrap_or(0.0);
    if values.len() < 2 {
        return (one, one.abs(), None);
    }
    let found = cycles(values);
    let (from, to, count) = found.unwrap_or((0.0, (values.len() - 1) as f64, 0.0));
    let span = (from, to);
    let mean = area(values, span, |a, b| (a + b) / 2.0) / (to - from);
    let square = area(values, span, |a, b| (a * a + a * b + b * b) / 3.0) / (to - from);
    (mean, square.sqrt(), found.map(|_| count / (to - from)))
}

impl Trace {
    /// O instante de uma amostra em relação ao disparo (s).
    pub fn seconds(&self, sample: usize) -> f64 {
        self.start + self.step * sample as f64
    }

    /// A tensão de um canal num instante, entre as duas amostras mais próximas.
    pub fn at(&self, channel: usize, seconds: f64) -> Option<f64> {
        let values = &self.volts[channel];
        let x = (seconds - self.start) / self.step;
        let i = (x.max(0.0) as usize).min(values.len().checked_sub(2)?);
        let part = x - i as f64;
        let inside = (-EDGE..=1.0 + EDGE).contains(&part);
        inside.then(|| values[i] + part * (values[i + 1] - values[i]))
    }

    /// O primeiro canal menos o segundo.
    pub fn difference(&self) -> Vec<f64> {
        let [a, b] = &self.volts;
        a.iter().zip(b).map(|(a, b)| a - b).collect()
    }

    pub fn measure(&self, values: &[f64]) -> Measures {
        let (least, most) = limits(values);
        let (mean, effective, per_sample) = average(values);
        Measures {
            most,
            least,
            mean,
            effective,
            hz: per_sample.map(|f| f / self.step),
        }
    }

    /// Quanto o segundo canal está adiantado em relação ao primeiro, em graus, de −180 a 180.
    /// Vazio se não tiverem a mesma frequência.
    pub fn lead(&self) -> Option<f64> {
        let [a, b] = &self.volts;
        let both = |edges: Edges| Some((edges(a)?, edges(b)?));
        let ((from, to, count), (other, end, others)) = both(rises).or_else(|| both(falls))?;
        let period = (to - from) / count;
        let theirs = (end - other) / others;
        let same = (period / theirs - 1.0).abs() < 0.01;
        let turn = (from - other) / period * 360.0;
        same.then(|| (turn + 540.0).rem_euclid(360.0) - 180.0)
    }
}

/// O que se seguiu do sinal entre duas amostras, para saber se ele muda mais depressa do que elas.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Reversals {
    turning: f64,
    up: bool,
    count: u32,
}

impl Reversals {
    fn follow(&mut self, value: f64, swing: f64) {
        let beyond = if self.up {
            value - self.turning
        } else {
            self.turning - value
        };
        if beyond >= 0.0 {
            self.turning = value;
        } else if -beyond > REVERSAL * swing {
            self.up = !self.up;
            self.turning = value;
            self.count += 1;
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Sample {
    volts: [f64; 2],
    reversals: [u32; 2],
}

/// O osciloscópio.
#[derive(Debug, Clone, PartialEq)]
pub struct Scope {
    pub channels: [Channel; 2],
    pub trigger: Trigger,
    /// Amostras por segundo, e quantas cabem no ecrã.
    rate: f64,
    size: usize,
    /// O número da primeira amostra guardada, e as que se guardam.
    first: u64,
    samples: VecDeque<Sample>,
    /// O instante a partir do qual se contam as amostras, e o último ponto do circuito.
    origin: Option<f64>,
    last: Option<(f64, [f64; 2])>,
    reversals: [Reversals; 2],
    range: [(f64, f64); 2],
    /// A partir de que amostra se procura o disparo, e onde ele aconteceu.
    armed: u64,
    fired: Option<f64>,
    shown: Option<Trace>,
    held: bool,
    /// O circuito não se conseguiu seguir pelo tempo de um ecrã.
    pub too_fast: bool,
    /// Com a massa comum, as referências dos dois canais têm tensões diferentes.
    pub grounds_differ: bool,
}

impl Scope {
    /// Um ecrã de `seconds`, com `rate` amostras por segundo.
    pub fn new(channels: [Channel; 2], trigger: Trigger, seconds: f64, rate: f64) -> Self {
        Self {
            channels,
            trigger,
            rate,
            size: (seconds * rate).round().max(1.0) as usize + 1,
            first: 0,
            samples: VecDeque::new(),
            origin: None,
            last: None,
            reversals: Default::default(),
            range: [(f64::INFINITY, f64::NEG_INFINITY); 2],
            armed: 0,
            fired: None,
            shown: None,
            held: false,
            too_fast: false,
            grounds_differ: false,
        }
    }

    /// Se tem os ajustes deste.
    pub fn has_same_setup(&self, other: &Self) -> bool {
        (self.channels, self.trigger, self.rate, self.size)
            == (other.channels, other.trigger, other.rate, other.size)
    }

    /// Se alguma entrada já teve tensão.
    pub fn has_signal(&self) -> bool {
        let live = |&(low, high): &(f64, f64)| low < -SAME || high > SAME;
        self.last.is_some() && self.range.iter().any(live)
    }

    /// Um troço novo do circuito começa em `seconds`. Se houve uma falha, as amostras de antes não
    /// se juntam às que vêm.
    pub fn resume(&mut self, seconds: f64) {
        let Some((last, _)) = self.last else {
            return;
        };
        if (seconds - last).abs() <= EDGE / self.rate + 1e-9 {
            return;
        }
        self.first = self.next();
        self.samples.clear();
        self.origin = Some(seconds - self.first as f64 / self.rate);
        self.last = None;
        self.fired = None;
        self.armed = self.first;
    }

    /// O último traço completo.
    pub fn trace(&self) -> Option<&Trace> {
        self.shown.as_ref()
    }

    /// Se está à espera do disparo.
    pub fn is_waiting(&self) -> bool {
        !self.held && self.fired.is_none() && self.trigger.sweep != Sweep::Auto
    }

    /// Se já fez a captura única.
    pub fn is_held(&self) -> bool {
        self.held
    }

    /// Volta a armar o disparo, com outros ajustes ou depois de uma captura única.
    pub fn arm(&mut self, trigger: Trigger) {
        self.trigger = trigger;
        self.held = false;
        self.fired = None;
        self.armed = self.next();
    }

    /// Se dois canais com a massa em comum podem estar onde estão: `between` é a tensão entre as
    /// referências deles, medida sem o osciloscópio. Vazia se não têm relação.
    pub fn shares_ground(between: Option<f64>) -> bool {
        between.is_none_or(|volts| volts.abs() <= SAME)
    }

    fn next(&self) -> u64 {
        self.first + self.samples.len() as u64
    }

    /// As amostras que ficam antes do disparo.
    fn before(&self) -> usize {
        (self.trigger.before.clamp(0.0, 1.0) * (self.size - 1) as f64).round() as usize
    }

    /// A tensão nas duas pontas de prova no instante `seconds` do circuito.
    pub fn add(&mut self, seconds: f64, tips: [f64; 2]) {
        if self.held {
            return;
        }
        let volts: [f64; 2] =
            std::array::from_fn(|k| self.channels[k].input(tips[k]) * self.channels[k].probe);
        for (k, v) in volts.into_iter().enumerate() {
            let (low, high) = &mut self.range[k];
            (*low, *high) = (low.min(v), high.max(v));
            let swing = *high - *low;
            self.reversals[k].follow(v, swing);
        }
        let origin = *self.origin.get_or_insert(seconds);
        let (t, before) = self.last.unwrap_or((seconds, volts));
        loop {
            let at = origin + self.next() as f64 / self.rate;
            if self.held || at > seconds + EDGE / self.rate {
                break;
            }
            let part = if seconds > t {
                (at - t) / (seconds - t)
            } else {
                1.0
            };
            let part = part.clamp(0.0, 1.0);
            self.take(std::array::from_fn(|k| {
                before[k] + part * (volts[k] - before[k])
            }));
        }
        self.last = Some((seconds, volts));
    }

    fn take(&mut self, volts: [f64; 2]) {
        self.samples.push_back(Sample {
            volts,
            reversals: self.reversals.map(|r| r.count),
        });
        // O que fica antes do disparo, um ecrã depois dele e a amostra anterior.
        while self.samples.len() > 2 * self.size + 2 {
            self.samples.pop_front();
            self.first += 1;
        }
        let now = self.next() - 1;
        if self.fired.is_none() {
            self.fired = self.crossing(now);
        }
        let after = (self.size - 1 - self.before()) as u64;
        match self.fired {
            Some(at) if now >= at.floor() as u64 + after => {
                self.capture(at.floor() as u64 - self.before() as u64, Some(at));
            }
            None if self.trigger.sweep == Sweep::Auto
                && now + 1 >= self.armed + 2 * self.size as u64 =>
            {
                self.capture(now + 1 - self.size as u64, None);
            }
            _ => {}
        }
    }

    /// Onde, entre as duas últimas amostras, o sinal passou pelo nível do disparo.
    fn crossing(&self, now: u64) -> Option<f64> {
        let ready = self.armed + self.before() as u64;
        if now <= ready || self.samples.len() < 2 {
            return None;
        }
        let k = self.trigger.channel;
        let offset = match self.channels[k].coupling {
            Coupling::Alternating => self.mean(k),
            _ => 0.0,
        };
        let sign = match self.trigger.edge {
            Edge::Rising => 1.0,
            Edge::Falling => -1.0,
        };
        let [a, b] = [2, 1].map(|back| {
            let sample = &self.samples[self.samples.len() - back];
            sign * (sample.volts[k] - offset - self.trigger.level)
        });
        (a < 0.0 && b >= 0.0).then(|| (now - 1) as f64 + a / (a - b))
    }

    /// A parte contínua do que se tem guardado.
    fn mean(&self, channel: usize) -> f64 {
        let values: Vec<f64> = self.samples.iter().map(|s| s.volts[channel]).collect();
        average(&values).0
    }

    fn capture(&mut self, from: u64, fired: Option<f64>) {
        let skip = from.saturating_sub(self.first) as usize;
        let part: Vec<Sample> = (self.samples.iter().skip(skip).take(self.size))
            .copied()
            .collect();
        let step = 1.0 / self.rate;
        let volts = std::array::from_fn(|k| {
            let direct: Vec<f64> = part.iter().map(|s| s.volts[k]).collect();
            match self.channels[k].coupling {
                Coupling::Alternating => {
                    let mean = average(&direct).0;
                    direct.iter().map(|v| v - mean).collect()
                }
                _ => direct,
            }
        });
        let undersampled = std::array::from_fn(|k| {
            let count = |s: Option<&Sample>| s.map_or(0, |s| s.reversals[k]);
            let turns = count(part.last()) - count(part.first());
            // Duas inversões por período, e pelo menos duas amostras: uma inversão em cada uma.
            turns as usize > part.len()
        });
        self.shown = Some(Trace {
            start: fired.map_or(0.0, |at| (from as f64 - at) * step),
            step,
            volts,
            triggered: fired.is_some(),
            undersampled,
        });
        self.held = self.trigger.sweep == Sweep::Single && fired.is_some();
        self.fired = None;
        self.armed = self.next();
    }
}
