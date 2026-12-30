//! O que mostram o ohmímetro, a continuidade e o capacímetro, e em que ponto do ensaio estão.

/// Com mais do que isto no circuito, o aparelho não mede: a tensão não é a dele (V).
pub const LIVE: f64 = 0.01;

/// O que aparece no visor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shown {
    Value(f64),
    /// Fora da escala: aberto, ou um díodo ao contrário.
    Over,
    /// Há tensão no circuito, e a corrente de teste não se liga.
    Live,
}

/// O sinal sonoro da continuidade: liga abaixo de uma resistência e só desliga acima de outra.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Continuity {
    pub below: f64,
    pub above: f64,
    pub sounds: bool,
}

impl Default for Continuity {
    fn default() -> Self {
        Self {
            below: 30.0,
            above: 40.0,
            sounds: false,
        }
    }
}

impl Continuity {
    pub fn hear(&mut self, shown: Shown) -> bool {
        self.sounds = match shown {
            Shown::Value(ohms) if ohms < self.below => true,
            Shown::Value(ohms) if ohms <= self.above => self.sounds,
            _ => false,
        };
        self.sounds
    }
}

/// As tensões entre as quais se cronometra a carga (V).
const FROM: f64 = 1.0;
const HALF: f64 = 1.5;
const TO: f64 = 2.0;
/// Diferença entre as duas metades da subida a partir da qual há outro caminho para a corrente.
const BENT: f64 = 0.01;

/// Um capacímetro: carrega com corrente certa e mede o tempo da subida.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Capacimeter {
    last: Option<(f64, f64)>,
    /// Os instantes em que passou por cada uma das três tensões (s).
    passed: [Option<f64>; 3],
}

impl Capacimeter {
    /// A tensão nas pontas no instante `seconds`.
    pub fn add(&mut self, seconds: f64, volts: f64) {
        if let Some((t, u)) = self.last {
            for (passed, level) in self.passed.iter_mut().zip([FROM, HALF, TO]) {
                if passed.is_none() && u < level && volts >= level {
                    *passed = Some(t + (level - u) / (volts - u) * (seconds - t));
                }
            }
        }
        self.last = Some((seconds, volts));
    }

    /// A capacidade (F), com a corrente de carga `amps`. Vazia até a carga acabar.
    pub fn farads(&self, amps: f64) -> Option<f64> {
        let [from, _, to] = self.passed;
        Some(amps * (to? - from?) / (TO - FROM))
    }

    /// Se a subida não foi a direito: há outro caminho, e o valor é maior do que o do condensador.
    pub fn has_other_path(&self) -> bool {
        let [Some(from), Some(half), Some(to)] = self.passed else {
            return false;
        };
        ((to - half) / (half - from) - 1.0).abs() > BENT
    }
}

/// Em que ponto está um aparelho que dá a sua própria corrente.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Phase {
    /// Com as pontas soltas, a ver se o circuito já tem tensão.
    #[default]
    Check,
    Test,
    /// A descarregar o condensador que se acabou de medir.
    Discharge,
}

/// O ensaio de um ohmímetro ou de um multímetro.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Ohms {
    pub phase: Phase,
    /// A escala da corrente de teste, da maior para a menor.
    pub range: usize,
    pub shown: Option<Shown>,
    pub continuity: Continuity,
    pub capacimeter: Capacimeter,
    /// O condensador não era o único caminho da corrente.
    pub other_path: bool,
}
