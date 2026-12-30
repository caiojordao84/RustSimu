//! As curvas dos semicondutores: que corrente passa entre os bornes, conforme as tensões entre eles.
//!
//! Cada curva diz a corrente e a inclinação dela num ponto. O [`Circuit`](super::Circuit) troca-a
//! pela reta que lhe toca nesse ponto e repete até o ponto não mudar (Newton).

use super::heat::{Thermistor, Varistor};
use super::memory::{Amplifier, Filament, Latch, Remembers, State, Unijunction};
use super::shaft::{Load, Rotor};
use super::windings::Magnet;

/// kT/q a 300 K (V).
pub const THERMAL: f64 = 0.02585;
/// O que passa sempre entre dois bornes, mesmo sem conduzir (S). Uma porta no ar fica a 0 V.
pub(super) const LEAK: f64 = 1e-9;
/// O mesmo num fotodíodo, por cada A da corrente de escuro: esta é tão pequena que a fuga dos
/// outros a escondia.
const DARK_LEAK: f64 = 1e-5;
/// A partir daqui a exponencial segue em reta, para não rebentar com a conta.
const STEEPEST: f64 = 80.0;

/// As tensões que mandam numa curva, até três.
pub(in crate::sim::solver) type Controls = [f64; 3];

/// Uma junção: exponencial em direta e, se a tiver, rutura em inversa.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Junction {
    /// Corrente de saturação (A).
    pub saturation: f64,
    /// Coeficiente de emissão vezes a tensão térmica (V).
    pub slope: f64,
    /// A tensão de rutura e a corrente a que foi medida.
    pub breakdown: Option<(f64, f64)>,
}

impl Junction {
    /// A junção que passa por um ponto da folha de características, com a resistência em série à
    /// parte. `None` se nenhuma passar por lá.
    pub fn through(saturation: f64, volts: f64, amps: f64, ohms: f64) -> Option<Self> {
        let slope = (volts - amps * ohms) / (amps / saturation).ln_1p();
        let new = Self {
            saturation,
            slope,
            breakdown: None,
        };
        new.is_valid().then_some(new)
    }

    pub fn breaking_at(self, volts: f64, amps: f64) -> Self {
        Self {
            breakdown: Some((volts, amps)),
            ..self
        }
    }

    pub(super) fn is_valid(&self) -> bool {
        let (volts, amps) = self.breakdown.unwrap_or((1.0, 1.0));
        [self.saturation, self.slope, volts, amps]
            .into_iter()
            .all(super::circuit::positive)
    }

    /// A corrente e a inclinação a uma tensão.
    pub(super) fn at(&self, volts: f64) -> (f64, f64) {
        let (e, slope) = exponential(volts / self.slope);
        let mut amps = self.saturation * (e - 1.0) + LEAK * volts;
        let mut siemens = self.saturation * slope / self.slope + LEAK;
        if let Some((zener, reference)) = self.breakdown {
            let (e, slope) = exponential((-volts - zener) / THERMAL);
            let (rest, _) = exponential(-zener / THERMAL);
            // Sem tensão não passa nada, e à tensão de rutura passa a corrente de referência.
            let reference = reference / (1.0 - rest);
            amps -= reference * (e - rest);
            siemens += reference * slope / THERMAL;
        }
        (amps, siemens)
    }

    /// Trava a tensão da volta seguinte: numa exponencial, uma reta aponta sempre longe demais.
    fn limit(&self, new: f64, old: f64) -> f64 {
        if let Some((zener, reference)) = self.breakdown.filter(|(zener, _)| new < -0.5 * zener) {
            return -zener - climb(-new - zener, -old - zener, reference, THERMAL);
        }
        climb(new, old, self.saturation, self.slope)
    }
}

/// O travão das junções do SPICE: acima da tensão crítica, sobe-se pelo logaritmo.
pub(super) fn climb(new: f64, old: f64, saturation: f64, slope: f64) -> f64 {
    let critical = slope * (slope / (std::f64::consts::SQRT_2 * saturation)).ln();
    if new <= critical.max(0.0) || (new - old).abs() <= 2.0 * slope {
        new
    } else if old > 0.0 {
        let step = 1.0 + (new - old) / slope;
        if step > 0.0 {
            old + slope * step.ln()
        } else {
            critical.max(0.0)
        }
    } else {
        slope * (new / slope).ln_1p()
    }
}

fn exponential(x: f64) -> (f64, f64) {
    let e = x.min(STEEPEST).exp();
    (e * (1.0 + (x - STEEPEST).max(0.0)), e)
}

/// Uma peça de curvas. Os bornes vão pela ordem indicada em cada uma.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Curve {
    /// Ânodo e cátodo.
    Junction(Junction),
    /// Ânodo e cátodo de um fotodíodo, e a corrente que a luz lhe dá do cátodo para o ânodo.
    Photodiode { junction: Junction, light: f64 },
    /// Coletor, base e emissor (Ebers-Moll, com a tensão de Early se a houver).
    Bipolar {
        saturation: f64,
        gain: f64,
        reverse_gain: f64,
        early: Option<f64>,
        pnp: bool,
    },
    /// Dreno, porta e fonte (Shichman-Hodges). `beta` em A/V²: na zona ativa, I = β/2·(Vgs − Vth)².
    Fet {
        threshold: f64,
        beta: f64,
        lambda: f64,
        p_channel: bool,
    },
    /// Ânodo, cátodo, coletor e base: um LED cuja luz tira corrente do coletor para a base.
    Light { led: Junction, gain: f64 },
    /// Ânodo, cátodo e, se a tiver, porta.
    Latch(Latch),
    /// Emissor, meio da barra e base 1.
    Unijunction(Unijunction),
    /// Os dois bornes da lâmpada e os dois da peça que ela ilumina.
    Filament(Filament),
    /// Os dois bornes, em qualquer sentido, e o ponto que faz de temperatura.
    Thermistor(Thermistor),
    /// Os dois bornes, em qualquer sentido.
    Varistor(Varistor),
    /// Entrada inversora, entrada não inversora, saída, e a referência ou os dois bornes de
    /// alimentação.
    Amplifier(Amplifier),
    /// O veio e a carcaça.
    Load(Load),
    /// Os da armadura, os do campo se for enrolado, o veio e a carcaça.
    Rotor(Rotor),
    /// A tensão entre os dois primeiros faz sair do terceiro para a rede uma corrente, tantas vezes
    /// maior, que volta pelo quarto.
    Transfer(f64),
    /// O eixo, a carcaça, a corrente que magnetiza o outro eixo, o ângulo e o veio.
    Magnet(Magnet),
}

/// A corrente de um borne para outro, e quanto muda com cada tensão que manda nela.
#[derive(Debug, Clone, Copy)]
pub(super) struct Flow {
    pub from: usize,
    pub to: usize,
    pub amps: f64,
    pub slopes: Controls,
}

impl Curve {
    pub(super) fn pins(&self) -> usize {
        match self {
            Self::Junction(_) | Self::Photodiode { .. } | Self::Varistor(_) | Self::Load(_) => 2,
            Self::Bipolar { .. } | Self::Fet { .. } | Self::Thermistor(_) => 3,
            Self::Light { .. } | Self::Filament(_) | Self::Transfer(_) => 4,
            Self::Magnet(_) => 5,
            Self::Latch(p) => 2 + usize::from(p.gate.is_some()),
            Self::Unijunction(_) => 3,
            Self::Amplifier(p) => p.pins(),
            Self::Rotor(p) => p.pins(),
        }
    }

    /// A peça que se lembra do passo anterior, se for uma delas.
    pub(super) fn memory(&self) -> Option<Remembers> {
        match *self {
            Self::Latch(p) => Some(Remembers::Latch(p)),
            Self::Unijunction(p) => Some(Remembers::Unijunction(p)),
            Self::Filament(p) => Some(Remembers::Filament(p)),
            Self::Amplifier(p) => Some(Remembers::Amplifier(p)),
            Self::Thermistor(p) => Some(Remembers::Thermistor(p)),
            Self::Load(p) if p.grips() => Some(Remembers::Load(p)),
            _ => None,
        }
    }

    pub(super) fn is_latch(&self) -> bool {
        matches!(self, Self::Latch(_) | Self::Unijunction(_))
    }

    pub(super) fn amplifier(&self) -> Option<&Amplifier> {
        match self {
            Self::Amplifier(p) => Some(p),
            _ => None,
        }
    }

    pub(super) fn is_valid(&self) -> bool {
        let positive = super::circuit::positive;
        match *self {
            Self::Junction(j) => j.is_valid(),
            Self::Photodiode { junction, light } => {
                junction.is_valid() && light.is_finite() && light >= 0.0
            }
            Self::Bipolar {
                saturation,
                gain,
                reverse_gain,
                early,
                ..
            } => [saturation, gain, reverse_gain, early.unwrap_or(1.0)]
                .into_iter()
                .all(positive),
            Self::Fet {
                threshold,
                beta,
                lambda,
                ..
            } => threshold.is_finite() && positive(beta) && lambda.is_finite() && lambda >= 0.0,
            Self::Light { led, gain } => led.is_valid() && positive(gain),
            Self::Latch(p) => p.is_valid(),
            Self::Unijunction(p) => p.is_valid(),
            Self::Filament(p) => p.is_valid(),
            Self::Amplifier(p) => p.is_valid(),
            Self::Thermistor(p) => p.is_valid(),
            Self::Varistor(p) => p.is_valid(),
            Self::Load(p) => p.is_valid(),
            Self::Rotor(p) => p.is_valid(),
            Self::Transfer(gain) => gain.is_finite(),
            Self::Magnet(p) => p.is_valid(),
        }
    }

    /// Entre que bornes se mede cada tensão que manda na curva.
    pub(super) fn controls(&self) -> &'static [(usize, usize)] {
        match self {
            Self::Junction(_)
            | Self::Photodiode { .. }
            | Self::Light { .. }
            | Self::Varistor(_)
            | Self::Load(_)
            | Self::Transfer(_) => &[(0, 1)],
            Self::Magnet(_) => &[(2, 1), (3, 1)],
            Self::Thermistor(_) => &[(0, 1), (2, 1)],
            Self::Filament(_) => &[(0, 1), (2, 3)],
            Self::Bipolar { pnp: false, .. } => &[(1, 2), (1, 0)],
            Self::Bipolar { pnp: true, .. } => &[(2, 1), (0, 1)],
            Self::Fet {
                p_channel: false, ..
            } => &[(1, 2), (0, 2)],
            Self::Fet {
                p_channel: true, ..
            } => &[(2, 1), (2, 0)],
            Self::Latch(Latch { gate: None, .. }) => &[(0, 1)],
            Self::Latch(_) => &[(0, 1), (2, 1)],
            Self::Unijunction(_) => &[(0, 1), (1, 2)],
            Self::Amplifier(p) => p.controls(),
            Self::Rotor(p) => p.controls(),
        }
    }

    /// Se a peça pode mesmo ficar neste ponto.
    pub(super) fn reaches(&self, u: Controls, state: State) -> bool {
        match self {
            Self::Thermistor(p) => p.reaches(u, state),
            _ => true,
        }
    }

    /// Até onde se vai numa volta da conta, para uma reta não atirar o ponto para longe da curva.
    pub(super) fn limit(
        &self,
        new: Controls,
        old: Controls,
        state: State,
        window: [f64; 2],
    ) -> Controls {
        match *self {
            Self::Junction(j)
            | Self::Photodiode { junction: j, .. }
            | Self::Light { led: j, .. } => [j.limit(new[0], old[0]), 0.0, 0.0],
            Self::Bipolar { saturation, .. } => {
                let climb = |i: usize| climb(new[i], old[i], saturation, THERMAL);
                [climb(0), climb(1), 0.0]
            }
            Self::Fet { .. } | Self::Amplifier(_) | Self::Filament(_) | Self::Varistor(_) => new,
            Self::Load(_) | Self::Rotor(_) | Self::Transfer(_) | Self::Magnet(_) => new,
            Self::Thermistor(p) => p.limit(new, old, state, window[1]),
            Self::Latch(p) => p.limit(new, old, state),
            Self::Unijunction(p) => p.limit(new, old),
        }
    }

    /// As correntes no ponto dado. `state` e `window` são os de uma peça com memória.
    pub(super) fn flows(&self, u: Controls, state: State, window: [f64; 2]) -> Vec<Flow> {
        let flow = |from, to, amps, slopes| Flow {
            from,
            to,
            amps,
            slopes,
        };
        match *self {
            Self::Latch(p) => p.flows(u, state),
            Self::Unijunction(p) => p.flows(u, state),
            Self::Filament(p) => p.flows(u, state),
            Self::Amplifier(p) => p.flows(u, state, window),
            Self::Thermistor(p) => p.flows(u, state, window[1]),
            Self::Load(p) => p.flows(u, state),
            Self::Rotor(p) => p.flows(u),
            Self::Transfer(gain) => vec![flow(3, 2, gain * u[0], [gain, 0.0, 0.0])],
            Self::Magnet(p) => p.flows(u),
            Self::Varistor(p) => {
                let (amps, slope) = p.at(u[0]);
                vec![flow(0, 1, amps, [slope, 0.0, 0.0])]
            }
            Self::Junction(j) => {
                let (amps, slope) = j.at(u[0]);
                vec![flow(0, 1, amps, [slope, 0.0, 0.0])]
            }
            Self::Photodiode { junction, light } => {
                let (amps, slope) = junction.at(u[0]);
                // Troca a fuga dos outros pela dele.
                let leak = DARK_LEAK * junction.saturation - LEAK;
                let slope = [slope + leak, 0.0, 0.0];
                vec![flow(0, 1, amps + leak * u[0] - light, slope)]
            }
            Self::Light { led, gain } => {
                let (amps, slope) = led.at(u[0]);
                let mut flows = vec![flow(0, 1, amps, [slope, 0.0, 0.0])];
                // Em inversa o LED não dá luz.
                let light = if amps > 0.0 { gain } else { 0.0 };
                flows.push(flow(2, 3, light * amps, [light * slope, 0.0, 0.0]));
                flows
            }
            Self::Bipolar {
                saturation,
                gain,
                reverse_gain,
                early,
                pnp,
            } => {
                let junction = |volts: f64| {
                    let (e, slope) = exponential(volts / THERMAL);
                    (saturation * (e - 1.0), saturation * slope / THERMAL)
                };
                let ((forward, gf), (reverse, gr)) = (junction(u[0]), junction(u[1]));
                let widening = early.map_or(1.0, |v| 1.0 - u[1] / v);
                let narrowing = early.map_or(0.0, |v| -1.0 / v);
                let across = forward - reverse;
                let mut flows = vec![
                    flow(
                        1,
                        2,
                        forward / gain + LEAK * u[0],
                        [gf / gain + LEAK, 0.0, 0.0],
                    ),
                    flow(
                        1,
                        0,
                        reverse / reverse_gain + LEAK * u[1],
                        [0.0, gr / reverse_gain + LEAK, 0.0],
                    ),
                    flow(
                        0,
                        2,
                        across * widening,
                        [gf * widening, across * narrowing - gr * widening, 0.0],
                    ),
                ];
                turn(&mut flows, pnp);
                flows
            }
            Self::Fet {
                threshold,
                beta,
                lambda,
                p_channel,
            } => {
                let channel = |gate: f64, across: f64| {
                    let over = gate - threshold;
                    if over <= 0.0 {
                        return [0.0; 3];
                    }
                    let long = 1.0 + lambda * across;
                    let (i, by_gate, by_across) = if across < over {
                        let i = beta * (over * across - across * across / 2.0);
                        (i, beta * across, beta * (over - across))
                    } else {
                        (beta * over * over / 2.0, beta * over, 0.0)
                    };
                    [i * long, by_gate * long, by_across * long + i * lambda]
                };
                // Com a tensão trocada, o dreno faz de fonte.
                let [amps, by_gate, by_across] = if u[1] >= 0.0 {
                    channel(u[0], u[1])
                } else {
                    let [i, gate, across] = channel(u[0] - u[1], -u[1]);
                    [-i, -gate, gate + across]
                };
                let mut flows = vec![
                    flow(0, 2, amps + LEAK * u[1], [by_gate, by_across + LEAK, 0.0]),
                    flow(1, 2, LEAK * u[0], [LEAK, 0.0, 0.0]),
                ];
                turn(&mut flows, p_channel);
                flows
            }
        }
    }
}

/// Uma peça P é a N com todas as tensões e correntes ao contrário.
fn turn(flows: &mut [Flow], opposite: bool) {
    if opposite {
        for flow in flows {
            std::mem::swap(&mut flow.from, &mut flow.to);
        }
    }
}
