//! O voltímetro, o amperímetro e o wattímetro: a média, o valor eficaz e as potências ao longo do
//! intervalo do aparelho.

use crate::model::network::BranchReading;

/// Parte do intervalo que já conta como o fim dele: o resto da soma de muitos passos.
const END: f64 = 1e-9;
/// Abaixo disto não há potência aparente, e o fator de potência não existe (VA).
const NOTHING: f64 = 1e-9;

/// Parte alternada, em quadrado, abaixo da qual um valor é contínuo.
const FLAT: f64 = 1e-9;

/// O que o aparelho mostra.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// O valor da última amostra.
    Instant,
    /// A parte contínua.
    Mean,
    /// O valor eficaz só da parte alternada.
    Alternating,
    /// O valor eficaz total, com a parte contínua.
    Effective,
    /// Com sinal em contínua, e eficaz total se houver alternada.
    Auto,
}

/// Um aparelho de uma só grandeza. Mostra um valor novo no fim de cada intervalo.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gauge {
    pub mode: Mode,
    interval: f64,
    seconds: f64,
    sum: f64,
    squares: f64,
    shown: Option<f64>,
    direct: bool,
}

impl Gauge {
    /// `interval` em segundos.
    pub fn new(mode: Mode, interval: f64) -> Self {
        Self {
            mode,
            interval,
            seconds: 0.0,
            sum: 0.0,
            squares: 0.0,
            shown: None,
            direct: true,
        }
    }

    /// Um valor que durou `seconds`.
    pub fn add(&mut self, seconds: f64, value: f64) {
        self.add_wave(seconds, value, value.abs());
    }

    /// Uma onda que durou `seconds`, com a média e o valor eficaz que ela teve.
    pub fn add_wave(&mut self, mut seconds: f64, mean: f64, effective: f64) {
        if self.mode == Mode::Instant {
            self.shown = Some(mean);
            return;
        }
        // Um passo mais comprido do que o intervalo acaba vários de uma vez.
        while seconds > 0.0 {
            let part = seconds.min(self.interval - self.seconds);
            self.seconds += part;
            self.sum += part * mean;
            self.squares += part * effective.powi(2);
            seconds -= part;
            if self.seconds >= self.interval * (1.0 - END) {
                self.close();
                if seconds > self.interval {
                    seconds %= self.interval;
                }
            }
        }
    }

    fn close(&mut self) {
        let mean = self.sum / self.seconds;
        let square = self.squares / self.seconds;
        self.direct = square - mean.powi(2) <= FLAT * square;
        self.shown = Some(match self.mode {
            Mode::Instant | Mode::Mean => mean,
            Mode::Alternating => (square - mean.powi(2)).max(0.0).sqrt(),
            Mode::Effective => square.sqrt(),
            Mode::Auto if self.direct => mean,
            Mode::Auto => square.sqrt(),
        });
        (self.seconds, self.sum, self.squares) = (0.0, 0.0, 0.0);
    }

    /// Se o que mediu no último intervalo não tinha parte alternada.
    pub fn is_direct(&self) -> bool {
        self.direct
    }

    /// Vazio até ao fim do primeiro intervalo.
    pub fn shown(&self) -> Option<f64> {
        self.shown
    }
}

/// O que um wattímetro calcula: a tensão da bobina dela e a corrente da outra.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Power {
    /// A potência ativa (W). Negativa se a energia volta para a fonte.
    pub watts: f64,
    /// A aparente (VA).
    pub apparent: f64,
    /// A reativa da frequência principal (var). Positiva com a corrente atrasada.
    pub reactive: f64,
}

impl Power {
    pub fn of(reading: &BranchReading) -> Self {
        let (u, i) = (reading.volts, reading.amps);
        Self {
            watts: reading.watts(),
            apparent: (reading.shown_volts() * reading.shown_amps()).abs(),
            reactive: u.im * i.re - u.re * i.im,
        }
    }

    /// As três fases de um wattímetro trifásico.
    pub fn sum(phases: &[Self]) -> Self {
        let add = |part: fn(&Self) -> f64| phases.iter().map(part).sum::<f64>();
        Self {
            watts: add(|p| p.watts),
            apparent: add(|p| p.apparent),
            reactive: add(|p| p.reactive),
        }
    }

    /// O fator de potência. Sem corrente ou sem tensão, não há.
    pub fn factor(&self) -> Option<f64> {
        (self.apparent > NOTHING).then_some(self.watts / self.apparent)
    }
}
