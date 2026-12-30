//! O que gira: a carga e o atrito de um veio, e o rotor de uma máquina com escovas.
//!
//! Um veio é um nó da rede. A «tensão» dele é a velocidade (rad/s), a «corrente» é o binário (N·m)
//! e a inércia é um condensador (kg·m²) até à carcaça, um nó preso a zero. Assim, a corrente e a
//! velocidade saem da mesma conta, e a energia que sai de um lado entra no outro.

use super::curves::{Controls, Flow};
use super::memory::{State, OFF};
use super::{Circuit, Element, Error};
use std::f64::consts::TAU;

/// Modos de uma carga com atrito seco: presa, ou a rodar (±1, o sentido). [`OFF`] é ainda sem conta.
const STUCK: f64 = 3.0;
/// Uma carga presa é um travão muito forte: ao binário de arranque escorrega 1e-7 rad/s.
const GRIP: f64 = 1e7;
/// Abaixo desta velocidade, uma carga acabada de ligar está parada (rad/s).
const STILL: f64 = 1e-6;
/// Abaixo desta parte da corrente nominal do campo, a máquina perdeu a excitação.
const LOST_FIELD: f64 = 0.1;

/// O binário que se opõe a um veio (N·m, com a velocidade em rad/s). Tudo a zero não trava nada.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Load {
    /// O que é preciso vencer para arrancar. Conta-se `dry` se for maior.
    pub stuck: f64,
    /// Atrito seco: o mesmo a qualquer velocidade.
    pub dry: f64,
    /// Atrito viscoso (N·m·s/rad).
    pub viscous: f64,
    /// Ventilador ou bomba centrífuga (N·m·s²/rad²).
    pub square: f64,
    /// Potência constante (W) e o binário máximo dela, que é também o que a segura parada.
    pub power: Option<(f64, f64)>,
}

impl Load {
    pub(super) fn is_valid(&self) -> bool {
        let (watts, most) = self.power.unwrap_or_default();
        [self.stuck, self.dry, self.viscous, self.square, watts, most]
            .into_iter()
            .all(|x| x.is_finite() && x >= 0.0)
    }

    /// O binário que segura a carga parada.
    pub fn breakaway(&self) -> f64 {
        self.stuck.max(self.dry) + self.power.map_or(0.0, |(_, most)| most)
    }

    /// Se há um binário que não depende da velocidade, e que por isso muda de sinal de repente.
    pub(super) fn grips(&self) -> bool {
        self.breakaway() > 0.0
    }

    pub(super) fn flows(&self, u: Controls, state: State) -> Vec<Flow> {
        let speed = u[0];
        let (mut torque, mut slope) = (
            self.viscous * speed + self.square * speed * speed.abs(),
            self.viscous + 2.0 * self.square * speed.abs(),
        );
        if self.grips() {
            if state.mode == STUCK {
                let grip = GRIP * self.breakaway();
                (torque, slope) = (torque + grip * speed, slope + grip);
            } else {
                torque += state.mode * self.dry;
                if let Some((watts, most)) = self.power {
                    if most * speed.abs() > watts {
                        torque += state.mode * watts / speed.abs();
                        slope -= watts / (speed * speed);
                    } else {
                        torque += state.mode * most;
                    }
                }
            }
        }
        vec![Flow {
            from: 0,
            to: 1,
            amps: torque,
            slopes: [slope, 0.0, 0.0],
        }]
    }

    /// O modo de uma carga acabada de ligar a um veio que já vai a esta velocidade.
    pub(super) fn start(&self, speed: f64, state: State) -> f64 {
        match state.mode {
            OFF if speed.abs() > STILL => speed.signum(),
            OFF => STUCK,
            mode => mode,
        }
    }

    /// `came` é o modo de onde veio neste passo. Quem acaba de parar só volta a arrancar no passo
    /// seguinte: neste, o binário que a conta mostra é ainda o da paragem.
    pub(super) fn next(&self, u: Controls, state: State, came: f64) -> f64 {
        let speed = u[0];
        if state.mode != STUCK {
            return if speed * state.mode < 0.0 {
                STUCK
            } else {
                state.mode
            };
        }
        let just_stopped = came != OFF && came != STUCK;
        if !just_stopped && GRIP * speed.abs() > 1.0 {
            speed.signum()
        } else {
            STUCK
        }
    }
}

/// De onde vem o fluxo de uma máquina com escovas.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Field {
    /// Ímanes permanentes: N·m por ampere, que é o mesmo que V·s por radiano.
    Magnet(f64),
    /// Um enrolamento, sem saturação.
    Wound {
        ohms: f64,
        henries: f64,
        /// O binário por ampere de armadura e por ampere de campo (N·m/A²).
        per_amp: f64,
        /// A corrente nominal, para dizer quando falta o campo (A).
        rated: f64,
    },
    /// O fluxo é a tensão entre os bornes do campo, tantas vezes maior, e não gasta corrente.
    Flux(f64),
}

/// O rotor: a armadura, o fluxo e o binário. Bornes: armadura, campo se for enrolado, veio e
/// carcaça.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rotor {
    pub ohms: f64,
    pub field: Field,
}

impl Rotor {
    pub(super) fn is_valid(&self) -> bool {
        let positive = super::circuit::positive;
        positive(self.ohms)
            && match self.field {
                Field::Magnet(k) => positive(k),
                Field::Flux(k) => k.is_finite(),
                Field::Wound {
                    ohms,
                    henries,
                    per_amp,
                    rated,
                } => {
                    [ohms, per_amp, rated].into_iter().all(positive)
                        && henries.is_finite()
                        && henries >= 0.0
                }
            }
    }

    pub(in crate::sim::solver) fn pins(&self) -> usize {
        match self.field {
            Field::Magnet(_) => 4,
            Field::Wound { .. } | Field::Flux(_) => 6,
        }
    }

    pub(super) fn controls(&self) -> &'static [(usize, usize)] {
        match self.field {
            Field::Magnet(_) => &[(0, 1), (2, 3)],
            Field::Wound { .. } | Field::Flux(_) => &[(0, 1), (2, 3), (4, 5)],
        }
    }

    pub(super) fn flows(&self, u: Controls) -> Vec<Flow> {
        let flow = |from, to, amps, slopes| Flow {
            from,
            to,
            amps,
            slopes,
        };
        let g = 1.0 / self.ohms;
        match self.field {
            Field::Magnet(k) => {
                let amps = g * (u[0] - k * u[1]);
                vec![
                    flow(0, 1, amps, [g, -g * k, 0.0]),
                    flow(3, 2, k * amps, [g * k, -g * k * k, 0.0]),
                ]
            }
            Field::Wound { .. } | Field::Flux(_) => {
                let (rise, field) = match self.field {
                    Field::Wound { ohms, per_amp, .. } => (per_amp / ohms, 1.0 / ohms),
                    Field::Flux(k) => (k, 0.0),
                    Field::Magnet(_) => unreachable!("já saiu acima"),
                };
                let flux = rise * u[1];
                let amps = g * (u[0] - flux * u[2]);
                let slopes = [g, -g * rise * u[2], -g * flux];
                let twist = [
                    flux * slopes[0],
                    flux * slopes[1] + rise * amps,
                    flux * slopes[2],
                ];
                vec![
                    flow(0, 1, amps, slopes),
                    flow(2, 3, field * u[1], [0.0, field, 0.0]),
                    flow(5, 4, flux * amps, twist),
                ]
            }
        }
    }
}

/// Uma máquina com escovas ligada à rede e ao veio.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Machine {
    rotor: Rotor,
    device: usize,
    shaft: usize,
    /// Os ramos das bobinas da armadura e do campo, se as houver.
    coils: [Option<usize>; 2],
}

/// O que uma máquina faz no fim de um passo. Como motor, o binário tem o sinal da velocidade.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Running {
    pub amps: f64,
    pub field_amps: f64,
    /// A força contraeletromotriz (V).
    pub emf: f64,
    /// N·m e rad/s.
    pub torque: f64,
    pub speed: f64,
    /// O que aquece os enrolamentos (W).
    pub copper: f64,
    /// Se um campo enrolado está sem corrente que se veja.
    pub lost_field: bool,
}

impl Running {
    /// O que a máquina entrega ao veio (W). Negativo a travar ou a gerar.
    pub fn shaft_watts(&self) -> f64 {
        self.torque * self.speed
    }

    /// O que os enrolamentos pedem à rede, fora o que as bobinas guardam (W).
    pub fn electric_watts(&self) -> f64 {
        self.copper + self.shaft_watts()
    }
}

/// A parte da potência que se aproveita. Vazio sem potência a entrar.
pub fn efficiency(useful: f64, absorbed: f64) -> Option<f64> {
    (absorbed > 0.0).then(|| (useful / absorbed).max(0.0))
}

impl Machine {
    /// Liga a máquina: os dois nós da armadura, os dois do campo (não contam com ímanes), e o veio e
    /// a carcaça. As bobinas entram em série com os enrolamentos, se as houver.
    pub fn wire(
        c: &mut Circuit,
        rotor: Rotor,
        henries: f64,
        armature: [usize; 2],
        field: [usize; 2],
        [shaft, frame]: [usize; 2],
    ) -> Result<Self, Error> {
        if matches!(rotor.field, Field::Flux(_)) {
            return Err(Error::InvalidValue);
        }
        if !rotor.is_valid() || !henries.is_finite() || henries < 0.0 {
            return Err(Error::InvalidValue);
        }
        let mut behind = |node: usize, henries: f64| {
            if henries == 0.0 {
                return Ok((node, None));
            }
            let inside = c.node(None);
            let coil = c.connect(node, inside, Element::Inductor(henries))?;
            Ok((inside, Some(coil)))
        };
        let (inside, coil) = behind(armature[0], henries)?;
        let mut pins = vec![inside, armature[1]];
        let mut coils = [coil, None];
        if let Field::Wound { henries, .. } = rotor.field {
            let (inside, coil) = behind(field[0], henries)?;
            pins.extend([inside, field[1]]);
            coils[1] = coil;
        }
        pins.extend([shaft, frame]);
        let device = c.device(&pins, super::Curve::Rotor(rotor))?;
        Ok(Self {
            rotor,
            device,
            shaft,
            coils,
        })
    }

    /// O rotor dela no circuito, para ler o que entra por cada borne.
    pub(in crate::sim::solver) fn device(&self) -> usize {
        self.device
    }

    /// Os ramos das bobinas da armadura e do campo.
    pub(in crate::sim::solver) fn coils(&self) -> [Option<usize>; 2] {
        self.coils
    }

    pub fn running(&self, c: &Circuit) -> Running {
        let entering = c.entering(self.device).expect("a máquina está ligada");
        let (amps, speed) = (entering[0], c.volts(self.shaft));
        let torque = -entering[self.rotor.pins() - 2];
        let (field_amps, flux, field_watts, lost_field) = match self.rotor.field {
            Field::Magnet(k) | Field::Flux(k) => (0.0, k, 0.0, false),
            Field::Wound {
                ohms,
                per_amp,
                rated,
                ..
            } => {
                let i = entering[2];
                (i, per_amp * i, ohms * i * i, i.abs() < LOST_FIELD * rated)
            }
        };
        Running {
            amps,
            field_amps,
            emf: flux * speed,
            torque,
            speed,
            copper: self.rotor.ohms * amps * amps + field_watts,
            lost_field,
        }
    }
}

/// O óleo que uma bomba ou um motor ideal leva em cada volta (cm³): é o que liga o veio à rede do
/// óleo, nos dois sentidos.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Displacement(pub f64);

impl Displacement {
    /// O caudal a esta velocidade (rad/s), em l/min.
    pub fn litres_per_minute(self, speed: f64) -> f64 {
        self.0 / 1000.0 * speed * 60.0 / TAU
    }

    /// O binário que esta diferença de pressão (kPa) pede ao veio (N·m).
    pub fn torque(self, kpa: f64) -> f64 {
        self.0 / 1000.0 * kpa / TAU
    }
}
