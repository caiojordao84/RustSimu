//! A realimentação de estado: u = N·r − K·x, com cada estado pelo nome e na unidade dele.

use crate::sim::solver::signals::Unit;

/// O ganho de um estado, na unidade em que o estado se conta.
#[derive(Debug, Clone, PartialEq)]
pub struct Gain {
    pub state: String,
    pub unit: Unit,
    pub gain: f64,
}

/// O valor de um estado, medido ou calculado.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Measure<'a> {
    pub state: &'a str,
    pub unit: Unit,
    pub value: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Mismatch {
    /// Quantos estados a lei tem e quantos recebeu.
    Count {
        wanted: usize,
        given: usize,
    },
    Missing(String),
    /// Este estado vem noutra grandeza.
    Unlike(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct StateFeedback {
    /// O ganho do pedido (N).
    pub request: f64,
    pub gains: Vec<Gain>,
}

impl StateFeedback {
    /// O comando. A ordem dos estados não conta: vão pelo nome.
    pub fn command(&self, request: f64, states: &[Measure]) -> Result<f64, Mismatch> {
        if states.len() != self.gains.len() {
            return Err(Mismatch::Count {
                wanted: self.gains.len(),
                given: states.len(),
            });
        }
        let mut out = self.request * request;
        for Gain { state, unit, gain } in &self.gains {
            let found = states.iter().find(|m| m.state == state);
            let found = found.ok_or_else(|| Mismatch::Missing(state.clone()))?;
            let value = found.unit.convert(found.value, *unit);
            out -= gain * value.ok_or_else(|| Mismatch::Unlike(state.clone()))?;
        }
        Ok(out)
    }
}

/// A velocidade e a aceleração calculadas das diferenças da posição, amostra a amostra.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Motion {
    last: Option<f64>,
    speed: Option<f64>,
    acceleration: f64,
}

impl Motion {
    /// Uma posição nova, `period` segundos depois da anterior.
    pub fn follow(&mut self, position: f64, period: f64) {
        let speed = self.last.map(|last| (position - last) / period);
        self.acceleration = match (speed, self.speed) {
            (Some(new), Some(old)) => (new - old) / period,
            _ => 0.0,
        };
        (self.last, self.speed) = (Some(position), speed);
    }

    /// A amostra anterior, como se o período fosse `times` vezes o que foi.
    fn stretch(&mut self, position: f64, times: f64) {
        self.last = self.last.map(|last| position - (position - last) * times);
    }

    pub fn speed(&self) -> f64 {
        self.speed.unwrap_or(0.0)
    }

    pub fn acceleration(&self) -> f64 {
        self.acceleration
    }
}

/// Uma placa de controlo de estado: o erro, a velocidade e a aceleração da medida, cada um com o
/// ganho dele, e um ganho para tudo. Tempos em segundos.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Servo {
    pub error: f64,
    pub speed: f64,
    pub acceleration: f64,
    pub total: f64,
    pub offset: f64,
    pub limits: [f64; 2],
    motion: Motion,
}

impl Servo {
    /// Com os ganhos do erro, da velocidade e da aceleração, o de tudo, o desvio e os limites da
    /// saída.
    pub fn new(
        [error, speed, acceleration]: [f64; 3],
        total: f64,
        offset: f64,
        limits: [f64; 2],
    ) -> Self {
        Self {
            error,
            speed,
            acceleration,
            total,
            offset,
            limits,
            motion: Motion::default(),
        }
    }

    pub(super) fn is_valid(&self) -> bool {
        let gains = [self.error, self.speed, self.acceleration, self.total];
        let real = gains.iter().chain(&self.limits).all(|x| x.is_finite());
        real && self.offset.is_finite() && self.limits[0] < self.limits[1]
    }

    /// O comando com esta amostra, antes dos limites e sem mudar nada.
    pub(super) fn raw(&self, [request, read]: [f64; 2], period: f64) -> f64 {
        let mut motion = self.motion;
        motion.follow(read, period);
        let sum = self.error * (request - read)
            - self.speed * motion.speed()
            - self.acceleration * motion.acceleration();
        self.total * sum + self.offset
    }

    pub(super) fn limited(&self, raw: f64) -> f64 {
        raw.clamp(self.limits[0], self.limits[1])
    }

    pub(super) fn follow(&mut self, read: f64, period: f64) {
        self.motion.follow(read, period);
    }

    pub(super) fn stretch(&mut self, read: f64, times: f64) {
        self.motion.stretch(read, times);
    }

    /// A última medida, a velocidade e quantas destas se conhecem. A aceleração calcula-se outra vez.
    pub(super) fn state(&self) -> super::State {
        let Motion { last, speed, .. } = self.motion;
        let known = usize::from(last.is_some()) + usize::from(speed.is_some());
        [last.unwrap_or(0.0), self.motion.speed(), known as f64, 0.0]
    }

    pub(super) fn restore(&mut self, [last, speed, known, _]: super::State) {
        self.motion = Motion {
            last: (known > 0.5).then_some(last),
            speed: (known > 1.5).then_some(speed),
            acceleration: 0.0,
        };
    }
}
