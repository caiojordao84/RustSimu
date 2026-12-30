//! O que dispara: relé térmico, disparo magnético, fusível e supervisor de fases.

use super::{usable, Held, SAME};
use std::collections::VecDeque;

/// O valor eficaz ao quadrado de uma corrente que vai a direito de `a` para `b`.
pub fn mean_square(a: f64, b: f64) -> f64 {
    (a * a + a * b + b * b) / 3.0
}

/// Como um relé térmico aquece. O calor vai de 0, a frio, a 1, em que dispara.
#[derive(Debug, Clone, PartialEq)]
pub enum Heating {
    /// Uma só constante de tempo (s): o calor tende para (I/Ir)².
    Constant(f64),
    /// A curva de um fabricante, a frio: vezes Ir e segundos até disparar, por ordem de corrente.
    /// Abaixo do primeiro ponto não dispara: o calor tende para `settled` vezes (I/Ir)², com a
    /// constante de tempo `cooling` (s). `settled` tira-se da curva a quente do fabricante.
    Curve {
        points: Vec<[f64; 2]>,
        cooling: f64,
        settled: f64,
    },
}

impl Heating {
    fn is_valid(&self) -> bool {
        match self {
            Self::Constant(tau) => usable(&[*tau]) && *tau > 0.0,
            Self::Curve {
                points,
                cooling,
                settled,
            } => {
                points.len() > 1
                    && usable(&[*settled])
                    && settled * points[0][0].powi(2) < 1.0
                    && *cooling > 0.0
                    && cooling.is_finite()
                    && points.iter().all(|p| usable(p) && p[0] > 0.0 && p[1] > 0.0)
                    && points
                        .windows(2)
                        .all(|w| w[0][0] < w[1][0] && w[0][1] > w[1][1])
            }
        }
    }
}

/// O tempo da curva para uma corrente, a direito em escalas logarítmicas, que é como se publica.
fn along(points: &[[f64; 2]], times: f64) -> Option<f64> {
    let last = points.len() - 1;
    if times < points[0][0] {
        return None;
    }
    let at = points.partition_point(|p| p[0] <= times).clamp(1, last);
    let [a, b] = [points[at - 1], points[at]].map(|p| p.map(f64::ln));
    let part = (times.ln() - a[0]) / (b[0] - a[0]);
    // Acima do último ponto fica o tempo dele: a curva não diz mais.
    Some((a[1] + part.min(1.0) * (b[1] - a[1])).exp())
}

/// Um relé térmico. O calor não se perde ao cortar a alimentação: só com o tempo.
#[derive(Debug, Clone, PartialEq)]
pub struct Overload {
    heating: Heating,
    /// A corrente de regulação (A).
    pub setting: f64,
    /// Só se rearma com o calor até aqui.
    pub reset_below: f64,
    /// Rearma-se sozinho ao arrefecer.
    pub automatic: bool,
    heat: f64,
    tripped: bool,
}

impl Overload {
    /// `None` se a curva, a regulação ou o rearme não servem.
    pub fn new(heating: Heating, setting: f64, reset_below: f64) -> Option<Self> {
        let good = heating.is_valid()
            && setting.is_finite()
            && setting > 0.0
            && (0.0..1.0).contains(&reset_below);
        good.then_some(Self {
            heating,
            setting,
            reset_below,
            automatic: false,
            heat: 0.0,
            tripped: false,
        })
    }

    /// Começa com calor de antes.
    pub fn warm(mut self, heat: f64) -> Self {
        self.heat = heat.clamp(0.0, 1.0);
        self.tripped = self.heat >= 1.0;
        self
    }

    /// Passa `dt` segundos com esta corrente ao quadrado, em média (A²). Num relé de três polos é a
    /// do que tem mais corrente. Devolve se está disparado.
    pub fn follow(&mut self, square: f64, dt: f64) -> bool {
        self.heat = self.after(square, dt);
        // À corrente de regulação o calor aproxima-se de 1, e nunca lá chega.
        let over = square > self.setting.powi(2);
        self.tripped |= over && self.heat >= 1.0 - SAME;
        if self.automatic && self.heat <= self.reset_below + SAME {
            self.tripped = false;
        }
        self.tripped
    }

    fn after(&self, square: f64, dt: f64) -> f64 {
        let share = square / self.setting.powi(2);
        let fall = |to: f64, tau: f64| to + (self.heat - to) * (-dt / tau).exp();
        match &self.heating {
            Heating::Constant(tau) => fall(share, *tau),
            Heating::Curve {
                points,
                cooling,
                settled,
            } => match along(points, share.sqrt()) {
                Some(seconds) => self.heat + dt / seconds,
                None => fall(settled * share, *cooling),
            },
        }
    }

    /// Quanto falta para disparar, ou para o calor deixar rearmar.
    pub fn due(&self, square: f64) -> Option<f64> {
        let share = square / self.setting.powi(2);
        let target = if self.tripped { self.reset_below } else { 1.0 };
        let wait = |to: f64, tau: f64| {
            let left = (self.heat - to) / (target - to);
            (left > 1.0 && left.is_finite()).then(|| tau * left.ln())
        };
        match &self.heating {
            Heating::Constant(tau) => wait(share, *tau),
            Heating::Curve {
                points,
                cooling,
                settled,
            } => match along(points, share.sqrt()) {
                Some(seconds) => (!self.tripped).then_some((1.0 - self.heat) * seconds),
                None => wait(settled * share, *cooling),
            },
        }
        .filter(|&s| s > SAME)
    }

    /// O rearme à mão. Só pega depois de arrefecer; devolve se ficou rearmado.
    pub fn reset(&mut self) -> bool {
        if self.heat <= self.reset_below + SAME {
            self.tripped = false;
        }
        !self.tripped
    }

    pub fn heat(&self) -> f64 {
        self.heat
    }

    pub fn tripped(&self) -> bool {
        self.tripped
    }
}

/// O que fez disparar um disjuntor-motor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trip {
    Overload,
    ShortCircuit,
}

/// O disparo magnético: a corrente chega ao limiar, incluído, e dura `after`. Os contactos abrem
/// `opening` depois da ordem.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Magnetic {
    /// O limiar (A).
    pub threshold: f64,
    pub after: f64,
    pub opening: f64,
    held: Held,
    open: Held,
    ordered: bool,
    opened: bool,
}

impl Magnetic {
    pub fn new(threshold: f64, after: f64, opening: f64) -> Self {
        Self {
            threshold,
            after,
            opening,
            held: Held::default(),
            open: Held::default(),
            ordered: false,
            opened: false,
        }
    }

    /// Devolve se os contactos já abriram.
    pub fn follow(&mut self, amps: f64, dt: f64) -> bool {
        if self.ordered {
            self.opened |= self.open.follow(true, dt, self.opening);
        } else if self.held.follow(self.over(amps), dt, self.after) {
            self.ordered = true;
            self.opened = self.opening == 0.0;
        }
        self.opened
    }

    fn over(&self, amps: f64) -> bool {
        // 8 vezes In, feitas as contas, pode ficar um arredondamento abaixo.
        amps.abs() >= self.threshold * (1.0 - SAME)
    }

    pub fn due(&self, amps: f64) -> Option<f64> {
        if self.ordered {
            self.open.due(!self.opened, self.opening)
        } else {
            self.held.due(self.over(amps), self.after)
        }
    }

    /// A ordem de disparo, que vem antes de os contactos abrirem.
    pub fn ordered(&self) -> bool {
        self.ordered
    }

    pub fn opened(&self) -> bool {
        self.opened
    }

    pub fn reset(&mut self) {
        *self = Self::new(self.threshold, self.after, self.opening);
    }
}

/// Um fusível que não arrefece: funde quando junta a energia do pré-arco, e corta logo.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fuse {
    /// A²s.
    melting: f64,
    energy: f64,
}

impl Fuse {
    pub fn new(melting: f64) -> Self {
        Self {
            melting,
            energy: 0.0,
        }
    }

    /// Passa `dt` segundos com esta corrente ao quadrado (A²). Devolve se está fundido.
    pub fn follow(&mut self, square: f64, dt: f64) -> bool {
        if !self.blown() {
            self.energy += square * dt;
        }
        self.blown()
    }

    pub fn due(&self, square: f64) -> Option<f64> {
        (!self.blown() && square > 0.0).then_some((self.melting - self.energy) / square)
    }

    pub fn energy(&self) -> f64 {
        self.energy
    }

    pub fn blown(&self) -> bool {
        self.energy >= self.melting * (1.0 - SAME)
    }

    /// Um cartucho novo.
    pub fn replace(&mut self) {
        self.energy = 0.0;
    }
}

/// O valor eficaz do último período de uma tensão ou corrente.
#[derive(Debug, Clone, PartialEq)]
pub struct WindowRms {
    period: f64,
    /// A duração e o quadrado médio de cada passo.
    parts: VecDeque<[f64; 2]>,
    last: f64,
}

impl WindowRms {
    pub fn new(period: f64) -> Self {
        Self {
            period,
            parts: VecDeque::new(),
            last: 0.0,
        }
    }

    pub fn follow(&mut self, value: f64, dt: f64) -> f64 {
        self.parts.push_back([dt, mean_square(self.last, value)]);
        self.last = value;
        let mut spare = self.parts.iter().map(|p| p[0]).sum::<f64>() - self.period;
        while spare > SAME {
            let first = &mut self.parts[0];
            let cut = spare.min(first[0]);
            first[0] -= cut;
            spare -= cut;
            if first[0] <= SAME {
                self.parts.pop_front();
            }
        }
        self.value()
    }

    /// Antes do primeiro período completo, o que falta conta como zero.
    pub fn value(&self) -> f64 {
        let sum: f64 = self.parts.iter().map(|[dt, square]| dt * square).sum();
        (sum / self.period).sqrt()
    }
}

/// O que o supervisor encontrou.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// A tensão desta fase está abaixo do limiar (0 a 2).
    Missing(usize),
    /// As fases vêm pela ordem contrária.
    Reversed,
}

/// O supervisor de fases. Vê tensões, e não correntes: uma carga parada não é uma fase em falta.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PhaseMonitor {
    /// Abaixo desta tensão, a fase está em falta (V eficazes).
    pub threshold: f64,
    pub after: f64,
    /// Quanto tempo têm as três de estar bem para voltar a dar permissão (s).
    pub back_after: f64,
    /// Vigia também a ordem das fases.
    pub order: bool,
    held: Held,
    cause: Option<Phase>,
    allowed: bool,
}

impl PhaseMonitor {
    pub fn new(threshold: f64, after: f64, back_after: f64, order: bool) -> Self {
        Self {
            threshold,
            after,
            back_after,
            order,
            held: Held::default(),
            cause: None,
            allowed: true,
        }
    }

    fn wrong(&self, volts: [f64; 3], reversed: bool) -> Option<Phase> {
        let missing = volts.iter().position(|&v| v < self.threshold);
        let missing = missing.map(Phase::Missing);
        missing.or((self.order && reversed).then_some(Phase::Reversed))
    }

    /// As três tensões eficazes e se a ordem está trocada. Devolve a permissão.
    pub fn follow(&mut self, volts: [f64; 3], reversed: bool, dt: f64) -> bool {
        let wrong = self.wrong(volts, reversed);
        let (change, after) = self.changing(wrong);
        if self.held.follow(change, dt, after) {
            self.allowed = !self.allowed;
            self.held = Held::default();
            self.cause = wrong;
        }
        self.allowed
    }

    fn changing(&self, wrong: Option<Phase>) -> (bool, f64) {
        if self.allowed {
            (wrong.is_some(), self.after)
        } else {
            (wrong.is_none(), self.back_after)
        }
    }

    pub fn due(&self, volts: [f64; 3], reversed: bool) -> Option<f64> {
        let (change, after) = self.changing(self.wrong(volts, reversed));
        self.held.due(change, after)
    }

    pub fn allowed(&self) -> bool {
        self.allowed
    }

    /// Porque caiu a permissão.
    pub fn cause(&self) -> Option<Phase> {
        self.cause
    }

    /// Se as fases rodam ao contrário, por duas amostras seguidas das três tensões.
    pub fn is_reversed(before: [f64; 3], now: [f64; 3]) -> bool {
        let axes = |[a, b, c]: [f64; 3]| ((2.0 * a - b - c) / 3.0, (b - c) / 3.0_f64.sqrt());
        let ((x0, y0), (x1, y1)) = (axes(before), axes(now));
        x0 * y1 - y0 * x1 < 0.0
    }
}
