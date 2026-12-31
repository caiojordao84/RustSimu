//! Os blocos de controlo: soma, ganho, limites, integrador, atrasos, comparador e PID.
//!
//! Um bloco é sempre o mesmo, desenhado em circuito ou em diagrama. A saída sai do estado e das
//! entradas de agora ([`Block::output`]), sem mudar nada; o estado só anda depois
//! ([`Block::advance`]), com as entradas paradas durante o período. Quem os liga entre si é o
//! [`Diagram`] ou, na rede elétrica, a [`Board`].

mod board;
mod diagram;
mod pid;
mod second_order;
mod state;

use std::collections::VecDeque;

pub use board::{Board, BoardFault, Paths, Rails, Supply, Wired};
pub use diagram::{Diagram, DiagramFault, Placed, Wire};
pub use pid::{Mode, Pid, Rules, Terms};
use second_order::SecondOrder;
pub use state::{Gain, Measure, Mismatch, Motion, Servo, StateFeedback};

use super::signals::{Quality, Sample, Span, SAME};

/// As entradas de um bloco. As que ele não tem ficam a zero.
pub type Inputs = [Sample; 3];

/// O estado de um bloco, em números. O que não usa fica a zero.
pub type State = [f64; 4];

/// O que o bloco faz. Tempos em segundos.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    Sum {
        weights: [f64; 3],
        offset: f64,
    },
    Product,
    /// A primeira entrada a dividir pela segunda.
    Quotient,
    Limit {
        low: f64,
        high: f64,
    },
    /// Leva uma gama da entrada a outra da saída, e não passa dela.
    Map(Span),
    /// Dentro de ± este valor não há saída; fora, desconta-se.
    DeadZone(f64),
    /// Liga a partir de `on` e desliga até `off`. Entre os dois fica como está.
    Switch {
        on: f64,
        off: f64,
        low: f64,
        high: f64,
        starts_on: bool,
    },
    /// Persegue a entrada sem subir nem descer mais depressa do que isto (por segundo).
    Ramp {
        up: f64,
        down: f64,
        start: f64,
    },
    /// Com a segunda entrada ativa, volta a `start` e fica lá.
    Integrator {
        gain: f64,
        start: f64,
    },
    /// Com o filtro que evita uma saída infinita num salto.
    Derivative {
        gain: f64,
        seconds: f64,
    },
    /// A mesma derivada em média de cada período: numa rampa dá a inclinação certa por mais curto que
    /// seja o filtro, e num salto a área é a mesma.
    Slope {
        gain: f64,
        seconds: f64,
    },
    Lag {
        gain: f64,
        seconds: f64,
    },
    SecondOrder {
        gain: f64,
        seconds: f64,
        damping: f64,
    },
    /// Um atraso puro, em períodos do relógio.
    Delay(usize),
    /// Lê a entrada de tanto em tanto tempo e segura-a.
    Hold(f64),
    /// O pedido na primeira entrada e a medida na segunda.
    Pid(Pid),
    /// O mesmo, com a velocidade e a aceleração da medida.
    Servo(Servo),
}

impl Kind {
    pub fn inputs(&self) -> usize {
        match self {
            Self::Sum { .. } => 3,
            Self::Product | Self::Quotient | Self::Integrator { .. } | Self::Pid(_) => 2,
            Self::Servo(_) => 2,
            _ => 1,
        }
    }

    /// Se a saída de agora depende da entrada `input` de agora.
    pub fn feeds(&self, input: usize) -> bool {
        match self {
            Self::Ramp { .. } | Self::Lag { .. } | Self::SecondOrder { .. } => false,
            // A entrada só conta depois, mas o reset é logo.
            Self::Integrator { .. } => input == 1,
            Self::Delay(periods) => *periods == 0,
            _ => input < self.inputs(),
        }
    }

    fn is_valid(&self) -> bool {
        let real = |values: &[f64]| values.iter().all(|x| x.is_finite());
        let above = |values: &[f64]| values.iter().all(|x| x.is_finite() && *x > 0.0);
        match self {
            Self::Sum { weights, offset } => real(weights) && offset.is_finite(),
            Self::Limit { low, high } => real(&[*low, *high]) && low <= high,
            Self::DeadZone(width) => width.is_finite() && *width >= 0.0,
            Self::Switch {
                on, off, low, high, ..
            } => real(&[*on, *off, *low, *high]) && off <= on,
            Self::Ramp { up, down, start } => above(&[*up, *down]) && start.is_finite(),
            Self::Integrator { gain, start } => real(&[*gain, *start]),
            Self::Derivative { gain, seconds }
            | Self::Slope { gain, seconds }
            | Self::Lag { gain, seconds } => gain.is_finite() && above(&[*seconds]),
            Self::SecondOrder {
                gain,
                seconds,
                damping,
            } => gain.is_finite() && above(&[*seconds, *damping]),
            Self::Hold(seconds) => above(&[*seconds]),
            Self::Pid(pid) => pid.is_valid(),
            Self::Servo(servo) => servo.is_valid(),
            Self::Product | Self::Quotient | Self::Map(_) | Self::Delay(_) => true,
        }
    }
}

/// A saída de um bloco.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Output {
    pub sample: Sample,
    /// Se o valor pedido passava dos limites.
    pub cut: bool,
    /// Se o defeito nasceu aqui, em vez de vir de uma entrada.
    pub fault: bool,
}

/// O que um bloco guarda de um período para o outro.
#[derive(Debug, Clone, PartialEq, Default)]
struct Memory {
    value: f64,
    /// A qualidade da entrada com que se chegou a `value`.
    quality: Quality,
    second: SecondOrder,
    on: bool,
    queue: VecDeque<Sample>,
    /// A última leitura segura, e quanto falta para a próxima.
    held: Sample,
    left: f64,
}

/// Um bloco com o estado dele.
#[derive(Debug, Clone, PartialEq)]
pub struct Block {
    kind: Kind,
    memory: Memory,
}

impl Block {
    /// `None` se um dos valores não servir, como um tempo de zero ou limites trocados.
    pub fn new(kind: Kind) -> Option<Self> {
        if !kind.is_valid() {
            return None;
        }
        let mut memory = Memory::default();
        match kind {
            Kind::Switch { starts_on, .. } => memory.on = starts_on,
            Kind::Ramp { start, .. } | Kind::Integrator { start, .. } => memory.value = start,
            Kind::Delay(periods) => memory.queue = vec![Sample::default(); periods].into(),
            _ => {}
        }
        Some(Self { kind, memory })
    }

    pub fn kind(&self) -> &Kind {
        &self.kind
    }

    /// Para passar um PID a manual ou confirmar uma falha.
    pub fn pid(&mut self) -> Option<&mut Pid> {
        match &mut self.kind {
            Kind::Pid(pid) => Some(pid),
            _ => None,
        }
    }

    /// A saída com estas entradas. `period` é o do relógio.
    pub fn output(&self, inputs: &Inputs, period: f64) -> Output {
        let m = &self.memory;
        let [a, b, c] = inputs.map(|s| s.value);
        let kept = |value| Sample::with(value, m.quality);
        let plain = |sample| Output {
            sample,
            ..Output::default()
        };
        let value = match &self.kind {
            Kind::Sum { weights, offset } => {
                a * weights[0] + b * weights[1] + c * weights[2] + offset
            }
            Kind::Product => a * b,
            Kind::Quotient => a / b,
            Kind::DeadZone(width) => a.signum() * (a.abs() - width).max(0.0),
            Kind::Switch { low, high, .. } => match self.switched(a) {
                true => *high,
                false => *low,
            },
            Kind::Derivative { gain, seconds } => gain / seconds * (a - m.value),
            Kind::Slope { gain, seconds } => {
                let decay = -(-period / seconds).exp_m1();
                gain / period * decay * (a - m.value)
            }
            Kind::Limit { low, high } => {
                return Output {
                    cut: a < *low || a > *high,
                    ..self.checked(a.clamp(*low, *high), inputs)
                };
            }
            Kind::Map(span) => {
                let to = span.signal(a);
                return Output {
                    cut: !to.is_good(),
                    ..self.checked(to.value, inputs)
                };
            }
            Kind::Integrator { start, .. } if b > RESET => *start,
            Kind::Ramp { .. } | Kind::Integrator { .. } | Kind::Lag { .. } => {
                return plain(kept(m.value))
            }
            Kind::SecondOrder { .. } => return plain(kept(m.second.value())),
            Kind::Delay(_) => return plain(m.queue.front().copied().unwrap_or(inputs[0])),
            Kind::Hold(_) if m.left > SAME => return plain(m.held),
            Kind::Hold(_) => a,
            Kind::Servo(servo) => {
                let raw = servo.raw([a, b], period);
                let out = servo.limited(raw);
                return Output {
                    cut: raw != out,
                    ..self.checked(out, inputs)
                };
            }
            Kind::Pid(pid) => {
                let terms = pid.look(a, inputs[1], inputs[0].is_good(), period);
                let sample = Sample::with(terms.out, terms.quality);
                return Output {
                    sample,
                    cut: terms.cut,
                    fault: !sample.is_good() && inputs[..2].iter().all(|s| s.is_good()),
                };
            }
        };
        self.checked(value, inputs)
    }

    /// Passa um período com as entradas paradas nestes valores. A saída não passa de ± `most`, e um
    /// estado que é a própria saída também não: um integrador no limite volta logo que a entrada
    /// muda de sinal.
    pub fn advance(&mut self, inputs: &Inputs, period: f64, most: f64) {
        let on = self.switched(inputs[0].value);
        let m = &mut self.memory;
        let Sample { value: a, quality } = inputs[0];
        let good = inputs[0].is_good();
        match &mut self.kind {
            Kind::Pid(pid) => {
                pid.sample(a, inputs[1], good, period);
                return;
            }
            Kind::Servo(servo) => {
                servo.follow(inputs[1].value, period);
                return;
            }
            Kind::Delay(_) => {
                m.queue.push_back(inputs[0]);
                m.queue.pop_front();
                return;
            }
            Kind::Hold(every) => {
                if m.left <= SAME {
                    m.held = inputs[0];
                    m.left += *every;
                }
                m.left -= period;
                return;
            }
            _ => {}
        }
        m.quality = quality;
        // Uma entrada que não é medida não faz andar o estado.
        if !good {
            return;
        }
        match &self.kind {
            Kind::Switch { .. } => m.on = on,
            Kind::Ramp { up, down, .. } => {
                m.value += (a - m.value).clamp(-down * period, up * period);
            }
            Kind::Integrator { start, .. } if inputs[1].value > RESET => m.value = *start,
            Kind::Integrator { gain, .. } => {
                m.value = (m.value + gain * a * period).clamp(-most, most);
            }
            Kind::Derivative { seconds, .. } | Kind::Slope { seconds, .. } => {
                m.value = a + (m.value - a) * (-period / seconds).exp();
            }
            Kind::Lag { gain, seconds } => {
                let end = gain * a;
                let value = end + (m.value - end) * (-period / seconds).exp();
                m.value = value.clamp(-most, most);
            }
            Kind::SecondOrder {
                gain,
                seconds,
                damping,
            } => m.second.follow(gain * a, *damping, period / seconds, most),
            _ => {}
        }
    }

    /// O que passa de um período para o outro, em números, para a folha o guardar. Um atraso puro e
    /// uma leitura segura não estão na folha.
    pub fn state(&self) -> State {
        let m = &self.memory;
        match &self.kind {
            Kind::Pid(pid) => pid.state(),
            Kind::Servo(servo) => servo.state(),
            Kind::Switch { .. } => [f64::from(m.on), 0.0, 0.0, 0.0],
            Kind::SecondOrder { .. } => {
                let [value, slope] = m.second.state();
                [value, slope, 0.0, 0.0]
            }
            _ => [m.value, 0.0, 0.0, 0.0],
        }
    }

    pub fn restore(&mut self, state: State) {
        let m = &mut self.memory;
        match &mut self.kind {
            Kind::Pid(pid) => pid.restore(state),
            Kind::Servo(servo) => servo.restore(state),
            Kind::Switch { .. } => m.on = state[0] != 0.0,
            Kind::SecondOrder { .. } => m.second = SecondOrder::at([state[0], state[1]]),
            _ => m.value = state[0],
        }
    }

    /// O período mudou `times` vezes: a amostra anterior passa para onde estaria com o novo, para as
    /// diferenças darem a mesma velocidade.
    pub(super) fn stretch(&mut self, inputs: &Inputs, times: f64) {
        match &mut self.kind {
            Kind::Pid(pid) => pid.stretch(inputs[1].value, times),
            Kind::Servo(servo) => servo.stretch(inputs[1].value, times),
            _ => {}
        }
    }

    /// Um comparador, com a entrada em `x`.
    fn switched(&self, x: f64) -> bool {
        match self.kind {
            Kind::Switch { on, .. } if x >= on => true,
            Kind::Switch { off, .. } if x <= off => false,
            _ => self.memory.on,
        }
    }

    /// Um valor que saiu de contas. Se não for um número, diz-se aqui e fica zero: não se espalha
    /// pelas contas seguintes.
    fn checked(&self, value: f64, inputs: &Inputs) -> Output {
        let used = &inputs[..self.kind.inputs()];
        let bad = used.iter().find(|s| !s.is_good()).map(|s| s.quality);
        let real = value.is_finite();
        let own = if real {
            Quality::Good
        } else {
            Quality::Undefined
        };
        Output {
            sample: Sample::with(if real { value } else { 0.0 }, bad.unwrap_or(own)),
            cut: false,
            fault: bad.is_none() && !real,
        }
    }
}

/// Uma entrada de reset está ativa acima disto.
const RESET: f64 = 0.5;
