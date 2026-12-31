//! O tempo de um sinal: o filtro do sensor, a leitura por períodos e o conversor para números.

use super::{Quality, Sample, SAME};

/// Um filtro de primeira ordem. Conta-se com a exponencial, e por isso não depende do passo quando
/// a entrada está parada.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lag {
    seconds: f64,
    value: f64,
}

impl Lag {
    /// `seconds` é a constante de tempo. Zero é não ter filtro.
    pub fn new(seconds: f64, value: f64) -> Self {
        Self { seconds, value }
    }

    /// A entrada esteve em `input` durante `dt`.
    pub fn follow(&mut self, input: f64, dt: f64) -> f64 {
        let left = match self.seconds > 0.0 {
            true => (-dt / self.seconds).exp(),
            false => 0.0,
        };
        self.value = input + (self.value - input) * left;
        self.value
    }
}

/// Uma leitura e o instante dela.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Last {
    pub value: f64,
    pub at: f64,
}

/// Um instante a menos desta parte do período de uma amostra é o dela.
const NEAR: f64 = 1e-6;

/// Um relógio de amostras, a contar do instante zero.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Clock {
    period: f64,
    /// O número da próxima amostra.
    next: u64,
}

impl Clock {
    /// Sem período não há amostras.
    pub fn new(period: f64) -> Option<Self> {
        (period.is_finite() && period > 0.0).then_some(Self { period, next: 0 })
    }

    pub fn period(&self) -> f64 {
        self.period
    }

    /// Quanto falta para a próxima amostra.
    pub fn due(&self, now: f64) -> f64 {
        (self.next as f64 * self.period - now).max(0.0)
    }

    /// Chegou-se a `now`. Quantas amostras passaram a ser devidas; perguntar outra vez dá zero.
    pub fn take(&mut self, now: f64) -> u64 {
        // O instante vem de uma soma de passos, e pode ficar um nada abaixo da amostra.
        let near = NEAR * self.period;
        if self.due(now) > near {
            return 0;
        }
        let after = ((now + near) / self.period).floor() as u64 + 1;
        let samples = after.max(self.next + 1) - self.next;
        self.next += samples;
        samples
    }
}

/// A aquisição de um canal: uma leitura por período, que vale durante um prazo.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Channel {
    clock: Clock,
    valid_for: f64,
    last: Option<Last>,
}

impl Channel {
    pub fn new(period: f64, valid_for: f64) -> Option<Self> {
        let clock = Clock::new(period).filter(|_| valid_for > 0.0)?;
        Some(Self {
            clock,
            valid_for,
            last: None,
        })
    }

    /// Quanto falta para a próxima leitura.
    pub fn due(&self, now: f64) -> f64 {
        self.clock.due(now)
    }

    /// Chegou-se ao instante `now`, depois dos acontecimentos dele, com o sensor em `source`
    /// (`None` se ele não der nada). Diz se houve leitura nova. As que um passo grande saltou não
    /// se fazem: já não havia sensor para ler nesses instantes.
    pub fn offer(&mut self, now: f64, source: Option<f64>) -> bool {
        if self.clock.take(now) == 0 {
            return false;
        }
        if let Some(value) = source {
            self.last = Some(Last { value, at: now });
        }
        source.is_some()
    }

    /// A leitura que vale em `now`. Ao chegar ao prazo deixa de valer, e diz-se qual era.
    pub fn read(&self, now: f64) -> Sample {
        match self.last {
            Some(l) if now - l.at < self.valid_for - SAME => Sample::good(l.value),
            last => Sample::with(last.map_or(0.0, |l| l.value), Quality::Expired),
        }
    }

    pub fn last(&self) -> Option<Last> {
        self.last
    }
}

/// Um conversor de tensão para número.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Adc {
    pub bits: u32,
    /// A tensão do primeiro número e a do último.
    pub volts: [f64; 2],
}

impl Adc {
    fn most(&self) -> f64 {
        (1u64 << self.bits) as f64 - 1.0
    }

    /// O número mais próximo; a meio, o de cima.
    pub fn count(&self, volts: f64) -> (u64, Quality) {
        let [low, high] = self.volts;
        let quality = match volts {
            v if v < low => Quality::Under,
            v if v > high => Quality::Over,
            _ => Quality::Good,
        };
        let exact = (volts.clamp(low, high) - low) / (high - low) * self.most();
        // Os restos da conta não desempatam para baixo.
        let count = (exact + 0.5 + 1e-9).floor().min(self.most());
        (count as u64, quality)
    }

    /// A tensão que um número representa.
    pub fn volts(&self, count: u64) -> f64 {
        let [low, high] = self.volts;
        low + (high - low) * count as f64 / self.most()
    }
}
