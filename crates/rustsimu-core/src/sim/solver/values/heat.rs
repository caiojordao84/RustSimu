//! As resistências que mudam com o calor, com a tensão ou com a luz: termístores, varístor e LDR.

use super::circuit::positive;
use super::curves::{Controls, Flow, LEAK};
use super::memory::State;

const ZERO_CELSIUS: f64 = 273.15;
/// Pontos da curva de um termístor, no máximo.
const MOST_POINTS: usize = 4;
/// Os graus por cada volt do ponto que faz de temperatura, e a condutância com que ele se acerta (S).
const DEGREES: f64 = 100.0;
const BALANCE: f64 = 1e-3;
/// Quanto a temperatura absoluta pode mudar em cada volta da conta (em logaritmo), e quanto esse
/// salto cresce enquanto não muda de sentido.
const BIGGEST: f64 = 0.27;
const GROWS: f64 = 1.5;
/// Para o logaritmo existir, nessa escala.
const COLDEST: f64 = 1e-3;

/// A resistência conforme a temperatura, por pontos dados. Entre eles, o logaritmo dela segue uma
/// curva sem ondas falsas (Fritsch-Carlson) no inverso da temperatura absoluta, que é onde um NTC é
/// quase uma reta. Fora deles, segue a direito.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Table {
    count: usize,
    x: [f64; MOST_POINTS],
    y: [f64; MOST_POINTS],
    slopes: [f64; MOST_POINTS],
}

fn place(celsius: f64) -> f64 {
    -1000.0 / (celsius + ZERO_CELSIUS)
}

/// O declive numa ponta, pelos três primeiros pontos, sem mudar o sentido da curva.
fn at_end([h0, h1]: [f64; 2], [m0, m1]: [f64; 2]) -> f64 {
    let slope = ((2.0 * h0 + h1) * m0 - h0 * m1) / (h0 + h1);
    match () {
        () if slope * m0 <= 0.0 => 0.0,
        () if m0 * m1 <= 0.0 && slope.abs() > 3.0 * m0.abs() => 3.0 * m0,
        () => slope,
    }
}

impl Table {
    /// Pares de temperatura (°C) e resistência (Ω), por qualquer ordem. De dois à mesma temperatura
    /// conta o primeiro.
    fn through(points: &[(f64, f64)]) -> Option<Self> {
        let mut points = points.to_vec();
        points.sort_by(|a, b| a.0.total_cmp(&b.0));
        points.dedup_by_key(|p| p.0);
        let fits = (points.iter()).all(|&(t, r)| t > -ZERO_CELSIUS && t.is_finite() && positive(r));
        let n = points.len();
        if !fits || n == 0 || n > MOST_POINTS {
            return None;
        }
        let mut new = Self {
            count: n,
            x: [0.0; MOST_POINTS],
            y: [0.0; MOST_POINTS],
            slopes: [0.0; MOST_POINTS],
        };
        for (i, (t, r)) in points.into_iter().enumerate() {
            (new.x[i], new.y[i]) = (place(t), r.ln());
        }
        let h: Vec<f64> = new.x[..n].windows(2).map(|x| x[1] - x[0]).collect();
        let m: Vec<f64> = (new.y[..n].windows(2).zip(&h))
            .map(|(y, h)| (y[1] - y[0]) / h)
            .collect();
        match n {
            1 => {}
            2 => new.slopes[..2].fill(m[0]),
            _ => {
                for i in 1..n - 1 {
                    if m[i - 1] * m[i] > 0.0 {
                        let (a, b) = (2.0 * h[i] + h[i - 1], h[i] + 2.0 * h[i - 1]);
                        new.slopes[i] = (a + b) / (a / m[i - 1] + b / m[i]);
                    }
                }
                new.slopes[0] = at_end([h[0], h[1]], [m[0], m[1]]);
                new.slopes[n - 1] = at_end([h[n - 2], h[n - 3]], [m[n - 2], m[n - 3]]);
            }
        }
        Some(new)
    }

    /// A resistência a uma temperatura, e quanto muda por grau, em partes dela.
    fn at(&self, celsius: f64) -> (f64, f64) {
        let last = self.count - 1;
        let x = place(celsius);
        let (y, slope) = match () {
            () if x <= self.x[0] => (self.y[0] + self.slopes[0] * (x - self.x[0]), self.slopes[0]),
            () if x >= self.x[last] => (
                self.y[last] + self.slopes[last] * (x - self.x[last]),
                self.slopes[last],
            ),
            () => {
                let i = (1..last).rev().find(|&i| x >= self.x[i]).unwrap_or(0);
                let h = self.x[i + 1] - self.x[i];
                let t = (x - self.x[i]) / h;
                let (y0, y1) = (self.y[i], self.y[i + 1]);
                let (d0, d1) = (h * self.slopes[i], h * self.slopes[i + 1]);
                let (a, b) = (3.0 * (y1 - y0) - 2.0 * d0 - d1, 2.0 * (y0 - y1) + d0 + d1);
                (
                    y0 + t * (d0 + t * (a + t * b)),
                    (d0 + t * (2.0 * a + 3.0 * t * b)) / h,
                )
            }
        };
        let kelvin = celsius + ZERO_CELSIUS;
        (y.exp(), slope * 1000.0 / kelvin.powi(2))
    }
}

/// Um termístor: aquece com a potência que gasta e arrefece para o ambiente. Guarda-se quantos graus
/// está acima dele, no terceiro ponto da peça.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Thermistor {
    table: Table,
    /// A temperatura ambiente (°C).
    ambient: f64,
    /// Quanto tempo leva a fazer 63 % do caminho (s).
    seconds: f64,
    /// Os watts que perde por cada grau acima do ambiente.
    loss: f64,
}

impl Thermistor {
    /// `points` são pares de temperatura (°C) e resistência (Ω).
    pub fn new(points: &[(f64, f64)], ambient: f64, seconds: f64, loss: f64) -> Option<Self> {
        let new = Self {
            table: Table::through(points)?,
            ambient,
            seconds,
            loss,
        };
        new.is_valid().then_some(new)
    }

    /// A resistência com a peça a uma temperatura (Ω).
    pub fn ohms(&self, celsius: f64) -> f64 {
        self.table.at(celsius).0
    }

    pub(super) fn is_valid(&self) -> bool {
        let warm = self.ambient.is_finite() && self.ambient > -ZERO_CELSIUS;
        warm && [self.seconds, self.loss].into_iter().all(positive)
    }

    /// Que parte do caminho até à temperatura final se faz em `seconds`.
    pub(super) fn part(&self, seconds: f64) -> f64 {
        -(-seconds / self.seconds).exp_m1()
    }

    /// Quantos graus fica acima do ambiente ao fim do passo, se até lá gastar `watts`.
    fn heated(&self, watts: f64, state: State, part: f64) -> f64 {
        // Antes do primeiro passo ainda não se sabe quanto tempo passa.
        state.level + part.min(1.0) * (watts / self.loss - state.level)
    }

    /// Entre os dois bornes, a corrente; entre o terceiro ponto e o segundo, o que falta à
    /// temperatura para ser a certa. Assim a tensão e a temperatura acertam-se ao mesmo tempo, mesmo
    /// onde mais corrente dá menos tensão.
    pub(super) fn flows(&self, u: Controls, state: State, part: f64) -> Vec<Flow> {
        let rise = u[1] * DEGREES;
        let (ohms, per_degree) = self.table.at(self.ambient + rise);
        let amps = u[0] / ohms;
        let share = part.min(1.0) / self.loss;
        let missing = rise - self.heated(amps * u[0], state, part);
        vec![
            Flow {
                from: 0,
                to: 1,
                amps,
                slopes: [1.0 / ohms, -amps * per_degree * DEGREES, 0.0],
            },
            Flow {
                from: 2,
                to: 1,
                amps: BALANCE * missing / DEGREES,
                slopes: [
                    -2.0 * BALANCE * share * amps / DEGREES,
                    BALANCE * (1.0 + share * amps * u[0] * per_degree),
                    0.0,
                ],
            },
        ]
    }

    /// A temperatura não salta mais do que uma parte dela em cada volta da conta, e só desce se a
    /// potência que recebe não chega para a manter: numa peça que embala, a reta que toca na curva
    /// manda-a para o lado errado.
    pub(super) fn limit(&self, new: Controls, old: Controls, state: State, part: f64) -> Controls {
        let zero = (self.ambient + ZERO_CELSIUS) / DEGREES;
        let kelvin = old[1] + zero;
        let rise = old[1] * DEGREES;
        let (ohms, per_degree) = self.table.at(self.ambient + rise);
        let warm = |watts: f64| self.heated(watts, state, part) > rise;
        let mut warms = warm(old[0].powi(2) / ohms);
        // A tensão de antes pode já não servir. O ponto novo está sempre na reta do circuito: se a
        // potência dele é possível e não chega, é ele que conta.
        let bend = old[0] / ohms * per_degree * DEGREES * (new[1] - old[1]);
        let reached = new[0] * (new[0] / ohms - bend);
        if warms && reached >= 0.0 {
            warms = warm(reached);
        }
        let next = kelvin.max(COLDEST).ln();
        let ask = (new[1] + zero).max(COLDEST).ln() - next;
        let side = if warms { 1.0 } else { -1.0 };
        // Cada vez que muda de sentido, o salto maior passa a metade: não anda às voltas da resposta.
        let most = match old[2] * side {
            0.0 => BIGGEST,
            same if same > 0.0 => (same * GROWS).min(BIGGEST),
            back => -back / 2.0,
        };
        let step = if ask * side > 0.0 {
            ask.abs().min(most)
        } else {
            most / 2.0
        };
        // Nunca fica mais fria do que estava nem do que o ar à volta.
        let next = ((next + side * step).exp() - zero).max(self.least(state));
        [new[0], next, side * most]
    }

    /// O mais fria que pode estar ao fim do passo, na escala do terceiro ponto.
    fn least(&self, state: State) -> f64 {
        (state.level / DEGREES).min(0.0)
    }

    /// Se é uma temperatura a que pode chegar: a reta que toca na curva não sabe onde fica o zero.
    pub(super) fn reaches(&self, u: Controls, state: State) -> bool {
        u[1] >= self.least(state) - 1e-9
    }

    pub(super) fn level(u: Controls) -> f64 {
        u[1] * DEGREES
    }
}

/// Um varístor: a corrente cresce com uma potência da tensão, igual nos dois sentidos.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Varistor {
    /// A tensão a que passa a corrente de referência (V, A).
    pub volts: f64,
    pub amps: f64,
    pub exponent: f64,
}

/// A partir desta corrente (A), a curva segue a direito.
const MOST_AMPS: f64 = 1e4;

impl Varistor {
    pub(super) fn is_valid(&self) -> bool {
        [self.volts, self.amps, self.exponent]
            .into_iter()
            .all(positive)
            && self.exponent >= 1.0
    }

    /// A corrente e a inclinação a uma tensão.
    pub(super) fn at(&self, volts: f64) -> (f64, f64) {
        let side = if volts < 0.0 { -1.0 } else { 1.0 };
        let part = volts.abs() / self.volts;
        let most = (MOST_AMPS / self.amps).powf(1.0 / self.exponent);
        let x = part.min(most);
        let amps = self.amps * x.powf(self.exponent);
        let slope = self.exponent * self.amps * x.powf(self.exponent - 1.0) / self.volts;
        let beyond = slope * (part - x) * self.volts;
        (side * (amps + beyond) + LEAK * volts, slope + LEAK)
    }
}

/// Uma resistência que a luz baixa: às escuras, a plena luz, e o expoente da lei entre as duas.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LightOhms {
    pub dark: f64,
    pub bright: f64,
    pub exponent: f64,
}

impl LightOhms {
    pub(super) fn is_valid(&self) -> bool {
        [self.dark, self.bright, self.exponent]
            .into_iter()
            .all(positive)
    }

    /// A condutância com uma parte da plena luz (S).
    pub fn siemens(&self, light: f64) -> f64 {
        let dark = 1.0 / self.dark;
        // Uma peça com os valores trocados não fica negativa com luz a mais.
        let more = (1.0 / self.bright - dark) * light.max(0.0).powf(self.exponent);
        (dark + more).max(1.0 / self.dark.max(self.bright))
    }
}
