//! As peças que se lembram: as que ficam a conduzir depois do disparo (tirístor, TRIAC, DIAC e
//! unijunção), o amplificador operacional, que pode estar encostado a um dos limites, e o filamento de
//! uma lâmpada, que demora a aquecer.
//!
//! O modo não muda a meio da conta de um ponto. O [`Circuit`](super::Circuit) assenta as curvas com o
//! modo que há, pergunta se ele ainda serve, e repete a conta se não servir.

use super::circuit::positive;
use super::curves::{climb, Controls, Flow, Junction, LEAK};
use super::heat::{LightOhms, Thermistor};
use super::shaft::Load;

/// O que uma peça traz do passo anterior.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct State {
    /// Num disparo: 0 cortado, ±1 seguro pela porta, ±2 engatado, com o sinal da corrente.
    /// Num operacional: 0 ainda sem conta, 1 em baixo, 2 linear, 3 em cima.
    pub mode: f64,
    /// A saída de um operacional antes da resistência dela (V), ou que parte da potência nominal o
    /// filamento de uma lâmpada já tem.
    pub level: f64,
}

pub const OFF: f64 = 0.0;
const HELD: f64 = 1.0;
const LATCHED: f64 = 2.0;
const LOW: f64 = 1.0;
const LINEAR: f64 = 2.0;
const HIGH: f64 = 3.0;
/// Margem com que se diz que um operacional saiu de um limite, em partes do valor.
const EDGE: f64 = 1e-9;

/// Um tirístor, um TRIAC (`both`) ou um DIAC (sem porta). Correntes em A.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Latch {
    /// A curva a conduzir.
    pub on: Junction,
    /// A junção da porta e a corrente que dispara.
    pub gate: Option<(Junction, f64)>,
    /// A corrente que engata, e a que ainda segura a condução.
    pub latching: f64,
    pub holding: f64,
    /// A tensão a que dispara sem porta (V).
    pub breakover: f64,
    pub both: bool,
}

/// O emissor e a base 1 de um transístor unijunção, a partir do ponto do meio da barra.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Unijunction {
    pub emitter: Junction,
    /// A resistência até à base 1, cortado e disparado (Ω).
    pub ohms: [f64; 2],
    /// A corrente do emissor que dispara, e a que ainda segura (A).
    pub peak: f64,
    pub valley: f64,
}

/// O que uma lâmpada faz à peça que ilumina, à potência nominal.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Lit {
    /// Uma lâmpada sozinha.
    Nothing,
    /// A corrente que dá a um fotodíodo, do cátodo para o ânodo (A).
    Amps(f64),
    /// Um LDR, e a parte da luz que lhe chega.
    Ohms(LightOhms, f64),
}

/// Uma lâmpada de incandescência e a peça que ela ilumina, sem ligação elétrica entre elas. A
/// parte da potência nominal que o filamento tem é a temperatura dele, e a luz que dá.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Filament {
    /// A resistência à potência nominal (Ω), e que parte dela tem a frio.
    pub ohms: f64,
    pub cold: f64,
    pub watts: f64,
    pub lit: Lit,
}

/// O tempo que o filamento demora a aquecer (s).
const WARMING: f64 = 0.05;
/// Margem com que se diz que um filamento está à temperatura final.
const WARM: f64 = 1e-8;

/// De onde um operacional tira a saída.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Rails {
    /// Uma alimentação que não se vê: a máxima e a mínima em relação ao quarto borne (V).
    Inside(f64, f64),
    /// Os dois bornes de alimentação.
    Pins,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Amplifier {
    pub gain: f64,
    pub input_ohms: f64,
    pub output_ohms: f64,
    /// Soma-se à diferença das entradas (V).
    pub offset: f64,
    pub rails: Rails,
    /// Até que parte de meia alimentação chega a saída, para cima e para baixo. Vazio num
    /// amplificador sem limites.
    pub limits: Option<[f64; 2]>,
    /// O mais que a saída muda (V/s).
    pub slew: f64,
}

/// A corrente de uma junção nos dois sentidos.
fn both_ways(j: &Junction, volts: f64) -> (f64, f64) {
    let ((a, g), (b, h)) = (j.at(volts), j.at(-volts));
    (a - b, g + h)
}

impl Latch {
    pub(super) fn is_valid(&self) -> bool {
        let gate = self
            .gate
            .is_none_or(|(j, amps)| j.is_valid() && positive(amps));
        let amps = [self.latching, self.holding, self.breakover];
        self.on.is_valid() && gate && amps.into_iter().all(positive)
    }

    fn through(&self, j: &Junction, volts: f64) -> (f64, f64) {
        if self.both {
            both_ways(j, volts)
        } else {
            j.at(volts)
        }
    }

    pub(super) fn flows(&self, u: Controls, state: State) -> Vec<Flow> {
        let (amps, slope) = match state.mode == OFF {
            true => (LEAK * u[0], LEAK),
            false => self.through(&self.on, u[0]),
        };
        let mut flows = vec![Flow {
            from: 0,
            to: 1,
            amps,
            slopes: [slope, 0.0, 0.0],
        }];
        if let Some((gate, _)) = &self.gate {
            let (amps, slope) = self.through(gate, u[1]);
            flows.push(Flow {
                from: 2,
                to: 1,
                amps,
                slopes: [0.0, slope, 0.0],
            });
        }
        flows
    }

    pub(super) fn limit(&self, new: Controls, old: Controls, state: State) -> Controls {
        let climb = |j: &Junction, i: usize| {
            let side = if self.both { new[i].signum() } else { 1.0 };
            side * climb(side * new[i], side * old[i], j.saturation, j.slope)
        };
        let main = match state.mode == OFF {
            true => new[0],
            false => climb(&self.on, 0),
        };
        [main, self.gate.map_or(0.0, |(j, _)| climb(&j, 1)), 0.0]
    }

    /// O modo que serve às tensões e correntes de agora.
    fn next(&self, u: Controls, state: State, came: f64) -> f64 {
        let amps = |i: usize| self.flows(u, state).get(i).map_or(0.0, |f| f.amps);
        let gated = self.gate.is_some_and(|(_, least)| {
            let amps = amps(1);
            amps >= least || self.both && -amps >= least
        });
        let side = u[0].signum();
        let forward = u[0] > 0.0 || self.both && u[0] < 0.0;
        // O pico de quem acaba de largar a corrente de uma bobina só dura este bocado de passo, e o
        // tamanho dele vem do passo: não é uma tensão que a peça tenha de aguentar.
        let broken = came == OFF && u[0].abs() >= self.breakover;
        if state.mode == OFF {
            return match () {
                () if broken && forward => side * LATCHED,
                () if gated && forward => side * HELD,
                () => OFF,
            };
        }
        let way = state.mode.signum();
        let main = way * amps(0);
        let latched = main >= self.latching || state.mode.abs() == LATCHED && main >= self.holding;
        match () {
            () if latched => way * LATCHED,
            () if gated && forward => side * HELD,
            () => OFF,
        }
    }
}

impl Unijunction {
    pub(super) fn is_valid(&self) -> bool {
        let values = [self.ohms[0], self.ohms[1], self.peak, self.valley];
        self.emitter.is_valid() && values.into_iter().all(positive)
    }

    pub(super) fn flows(&self, u: Controls, state: State) -> Vec<Flow> {
        let (amps, slope) = self.emitter.at(u[0]);
        let siemens = 1.0 / self.ohms[usize::from(state.mode != OFF)];
        vec![
            Flow {
                from: 0,
                to: 1,
                amps,
                slopes: [slope, 0.0, 0.0],
            },
            Flow {
                from: 1,
                to: 2,
                amps: siemens * u[1],
                slopes: [0.0, siemens, 0.0],
            },
        ]
    }

    pub(super) fn limit(&self, new: Controls, old: Controls) -> Controls {
        let j = &self.emitter;
        [climb(new[0], old[0], j.saturation, j.slope), new[1], 0.0]
    }

    fn next(&self, u: Controls, state: State) -> f64 {
        let least = if state.mode == OFF {
            self.peak
        } else {
            self.valley
        };
        if self.emitter.at(u[0]).0 >= least {
            LATCHED
        } else {
            OFF
        }
    }
}

impl Filament {
    pub(super) fn is_valid(&self) -> bool {
        let light = match self.lit {
            Lit::Nothing => true,
            Lit::Amps(amps) => amps.is_finite() && amps >= 0.0,
            Lit::Ohms(part, share) => part.is_valid() && (0.0..=1.0).contains(&share),
        };
        light && [self.ohms, self.cold, self.watts].into_iter().all(positive)
    }

    fn siemens(&self, heat: f64) -> f64 {
        1.0 / (self.ohms * (self.cold + (1.0 - self.cold) * heat.min(1.0)))
    }

    pub(super) fn flows(&self, u: Controls, state: State) -> Vec<Flow> {
        let siemens = self.siemens(state.level);
        let lit = match self.lit {
            Lit::Nothing => Flow {
                from: 3,
                to: 2,
                amps: 0.0,
                slopes: [0.0; 3],
            },
            // A luz tira a corrente do cátodo.
            Lit::Amps(amps) => Flow {
                from: 3,
                to: 2,
                amps: amps * state.level,
                slopes: [0.0; 3],
            },
            Lit::Ohms(part, share) => {
                let siemens = part.siemens(share * state.level);
                Flow {
                    from: 2,
                    to: 3,
                    amps: siemens * u[1],
                    slopes: [0.0, siemens, 0.0],
                }
            }
        };
        let lamp = Flow {
            from: 0,
            to: 1,
            amps: siemens * u[0],
            slopes: [siemens, 0.0, 0.0],
        };
        vec![lamp, lit]
    }

    fn heat(&self, u: Controls, state: State) -> f64 {
        u[0] * u[0] * self.siemens(state.level) / self.watts
    }
}

/// Um valor e quanto muda com cada tensão que manda.
type Line = (f64, Controls);

impl Amplifier {
    pub(super) fn is_valid(&self) -> bool {
        let [up, down] = self.limits.unwrap_or([1.0; 2]);
        let rails = match self.rails {
            Rails::Inside(most, least) => (most - least).is_finite() && most >= least,
            Rails::Pins => true,
        };
        let values = [self.gain, self.input_ohms, self.output_ohms, self.slew];
        rails && self.offset.is_finite() && values.into_iter().chain([up, down]).all(positive)
    }

    pub(super) fn pins(&self) -> usize {
        match self.rails {
            Rails::Inside(..) => 4,
            Rails::Pins => 5,
        }
    }

    /// As duas entradas, a saída e a alimentação, em relação ao último borne.
    pub(super) fn controls(&self) -> &'static [(usize, usize)] {
        match self.rails {
            Rails::Inside(..) => &[(1, 0), (2, 3)],
            Rails::Pins => &[(1, 0), (2, 4), (3, 4)],
        }
    }

    /// O meio e metade da alimentação.
    fn supply(&self, u: Controls) -> [Line; 2] {
        match self.rails {
            Rails::Inside(most, least) => {
                [(most + least) / 2.0, (most - least) / 2.0].map(|v| (v, [0.0; 3]))
            }
            Rails::Pins => [(u[2] / 2.0, [0.0, 0.0, 0.5]); 2],
        }
    }

    fn powered(&self, u: Controls) -> bool {
        self.limits.is_none() || self.supply(u)[1].0 > 0.0
    }

    /// Se a saída não tem tempo de ir de um limite ao outro em `seconds`.
    pub(super) fn is_slow(&self, u: Controls, seconds: f64) -> bool {
        self.limits.is_some() && 2.0 * self.supply(u)[1].0 > self.slew * seconds
    }

    /// O que a saída daria sem limites. Com alimentação à vista, conta-se do meio dela.
    fn open(&self, u: Controls) -> Line {
        let zero = match self.rails {
            Rails::Inside(..) => (0.0, [0.0; 3]),
            Rails::Pins => self.supply(u)[0],
        };
        let mut slopes = zero.1;
        slopes[0] = self.gain;
        (zero.0 + self.gain * (u[0] + self.offset), slopes)
    }

    /// O limite de baixo e o de cima, contando com o que a saída pode mudar neste passo.
    fn edges(&self, u: Controls, window: [f64; 2]) -> [Line; 2] {
        let [middle, half] = self.supply(u);
        let at = |part: f64| {
            let slopes = std::array::from_fn(|i| middle.1[i] + part * half.1[i]);
            (middle.0 + part * half.0, slopes)
        };
        let [up, down] = self.limits.unwrap_or([1.0; 2]);
        let [mut low, mut high] = [at(-down), at(up)];
        let still = |v: f64| (v, [0.0; 3]);
        if window[0] > low.0 {
            // A saída não chega lá neste passo, nem passa do outro limite.
            low = if window[0] < high.0 {
                still(window[0])
            } else {
                high
            };
        }
        if window[1] < high.0 {
            high = if window[1] > low.0 {
                still(window[1])
            } else {
                low
            };
        }
        [low, high]
    }

    fn target(&self, u: Controls, state: State, window: [f64; 2]) -> Line {
        let [low, high] = self.edges(u, window);
        match state.mode {
            _ if self.limits.is_none() => self.open(u),
            LINEAR => self.open(u),
            HIGH => high,
            _ => low,
        }
    }

    pub(super) fn flows(&self, u: Controls, state: State, window: [f64; 2]) -> Vec<Flow> {
        let last = self.pins() - 1;
        let flow = |from, to, (amps, slopes)| Flow {
            from,
            to,
            amps,
            slopes,
        };
        let leak = (LEAK * u[1], [0.0, LEAK, 0.0]);
        let siemens = 1.0 / self.input_ohms;
        let mut flows = vec![
            flow(1, 0, (siemens * u[0], [siemens, 0.0, 0.0])),
            flow(2, last, leak),
        ];
        // O que sai da peça pela saída.
        let given = if self.powered(u) {
            let (volts, slopes) = self.target(u, state, window);
            let slope = |i: usize| (slopes[i] - f64::from(i == 1)) / self.output_ohms;
            (
                (volts - u[1]) / self.output_ohms,
                std::array::from_fn(slope),
            )
        } else {
            (0.0, [0.0; 3])
        };
        let back = (-given.0, given.1.map(|g| -g));
        flows.extend(match self.rails {
            Rails::Inside(..) => vec![flow(2, 3, back)],
            // A corrente que sai vem do borne positivo, e a que entra vai para o negativo.
            Rails::Pins if given.0 > 0.0 => {
                vec![flow(3, 2, given), flow(2, 4, (0.0, [0.0; 3]))]
            }
            Rails::Pins => vec![flow(3, 2, (0.0, [0.0; 3])), flow(2, 4, back)],
        });
        flows
    }

    /// `came` é o modo de onde veio neste passo, e `unstable` diz se a malha se afasta do ponto em
    /// que está: numa realimentação positiva, a saída salta para o outro limite.
    fn next(&self, u: Controls, state: State, window: [f64; 2], came: f64, unstable: bool) -> f64 {
        if self.limits.is_none() || !self.powered(u) {
            return if state.mode == OFF {
                LINEAR
            } else {
                state.mode
            };
        }
        let open = self.open(u).0;
        let [low, high] = self.edges(u, window).map(|line| line.0);
        let margin = EDGE * (1.0 + low.abs().max(high.abs()));
        match state.mode {
            LINEAR if open < low - margin => [LOW, HIGH][usize::from(came == LOW)],
            LINEAR if open > high + margin => [HIGH, LOW][usize::from(came == HIGH)],
            LINEAR if unstable => [LOW, HIGH][usize::from(open > (low + high) / 2.0)],
            LINEAR => LINEAR,
            HIGH if open < high - margin => LINEAR,
            HIGH => HIGH,
            _ if open > low + margin => LINEAR,
            _ => LOW,
        }
    }

    /// Se vale a pena ver se a malha se afasta: só no modo linear de um amplificador com limites.
    pub(super) fn may_run_away(&self, state: State) -> bool {
        self.limits.is_some() && state.mode == LINEAR
    }
}

/// Uma peça com memória.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Remembers {
    Latch(Latch),
    Unijunction(Unijunction),
    Filament(Filament),
    Amplifier(Amplifier),
    Thermistor(Thermistor),
    Load(Load),
}

impl Remembers {
    pub fn next(
        &self,
        u: Controls,
        state: State,
        window: [f64; 2],
        came: f64,
        unstable: bool,
    ) -> f64 {
        match self {
            Self::Latch(p) => p.next(u, state, came),
            Self::Unijunction(p) => p.next(u, state),
            Self::Filament(_) | Self::Thermistor(_) => state.mode,
            Self::Amplifier(p) => p.next(u, state, window, came, unstable),
            Self::Load(p) => p.next(u, state, came),
        }
    }

    /// O que fica guardado para o passo seguinte, com o modo já assente, ao fim de `seconds`.
    pub fn level(&self, u: Controls, state: State, window: [f64; 2], seconds: f64) -> f64 {
        match self {
            Self::Filament(p) => {
                let part = -(-seconds / WARMING).exp_m1();
                state.level + part * (p.heat(u, state) - state.level)
            }
            Self::Amplifier(p) => p.target(u, state, window).0,
            Self::Thermistor(_) => Thermistor::level(u),
            _ => 0.0,
        }
    }

    /// Num circuito parado, o filamento já está à temperatura final: um valor mais perto dela, se
    /// ainda lá não estiver.
    pub fn closer(&self, u: Controls, state: State) -> Option<f64> {
        let Self::Filament(p) = self else { return None };
        let missing = p.heat(u, state) - state.level;
        (missing.abs() > WARM * (1.0 + state.level)).then_some(state.level + missing / 2.0)
    }

    /// Entre que valores pode ficar a saída ao fim de `seconds`. Num termístor, o segundo é a parte do
    /// caminho que a temperatura faz nesse tempo, contado `pace` vezes.
    pub fn window(&self, state: State, seconds: f64, pace: f64) -> [f64; 2] {
        match self {
            Self::Amplifier(p) if state.mode != OFF => {
                [-1.0, 1.0].map(|way| state.level + way * p.slew * seconds)
            }
            Self::Thermistor(p) => [0.0, p.part(seconds * pace)],
            _ => ANYWHERE,
        }
    }
}

pub(super) const ANYWHERE: [f64; 2] = [f64::NEG_INFINITY, f64::INFINITY];
