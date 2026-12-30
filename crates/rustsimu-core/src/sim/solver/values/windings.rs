//! As máquinas de campo girante: indução em gaiola, síncrona e monofásica, no tempo.
//!
//! Os enrolamentos, quantos forem e com o ângulo que tiverem, passam a dois eixos parados, α e β.
//! Em cada eixo há a indutância que magnetiza e um rotor igual ao de uma máquina com escovas, em que o
//! fluxo é o do outro eixo. Um íman, ou um campo com corrente contínua, é uma corrente que roda com o
//! veio. Os eixos conservam a potência: as grandezas de cada fase não mudam de escala.

use super::circuit::positive;
use super::curves::{Controls, Flow};
use super::shaft::{Field, Rotor};
use super::{Circuit, Curve, Element, Error, Source};
use std::f64::consts::{FRAC_PI_2, PI, TAU};

/// Um enrolamento do estator.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Winding {
    /// Onde está, em graus elétricos.
    pub degrees: f64,
    /// As espiras, em relação às dos eixos.
    pub turns: f64,
    pub ohms: f64,
    /// A indutância que não chega ao rotor (H).
    pub leakage: f64,
}

/// Três enrolamentos iguais, a 120° uns dos outros.
pub fn three_phase(ohms: f64, leakage: f64) -> [Winding; 3] {
    [0.0, 120.0, 240.0].map(|degrees| Winding {
        degrees,
        turns: (2.0_f64 / 3.0).sqrt(),
        ohms,
        leakage,
    })
}

/// O ferro e a gaiola, por fase e vistos do estator. São as constantes do esquema equivalente.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cage {
    /// A indutância que magnetiza e a de fugas do rotor (H).
    pub magnetizing: f64,
    pub leakage: f64,
    pub ohms: f64,
    /// Pares de polos.
    pub pairs: u32,
}

/// Uma corrente presa ao rotor, vista num dos eixos: um íman ou um campo em contínua. Bornes: o
/// eixo, a carcaça, a corrente que magnetiza o outro eixo, o ângulo elétrico e o veio.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Magnet {
    amps: f64,
    /// O fluxo por ampere vezes os pares de polos, com o sinal do eixo.
    twist: f64,
    /// Quanto este eixo vai à frente (rad).
    lead: f64,
}

impl Magnet {
    pub(super) fn is_valid(&self) -> bool {
        self.amps.is_finite() && self.twist.is_finite()
    }

    pub(super) fn flows(&self, u: Controls) -> Vec<Flow> {
        let (sin, cos) = (u[1] + self.lead).sin_cos();
        let pull = self.twist * self.amps;
        let flow = |to, amps, slopes| Flow {
            from: 1,
            to,
            amps,
            slopes,
        };
        vec![
            flow(0, self.amps * sin, [0.0, self.amps * cos, 0.0]),
            flow(4, pull * u[0] * sin, [pull * sin, pull * u[0] * cos, 0.0]),
        ]
    }
}

/// O que uma máquina de indução faz em regime, com três fases equilibradas e o veio a uma
/// velocidade: as grandezas de um enrolamento, em valor eficaz, e o binário no veio.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Steady {
    pub slip: f64,
    pub amps: f64,
    /// A potência que entra nos três enrolamentos (W).
    pub watts: f64,
    pub torque: f64,
}

/// A velocidade do campo (rpm), com o número de polos.
pub fn synchronous_rpm(hz: f64, poles: u32) -> f64 {
    120.0 * hz / f64::from(poles)
}

/// Quanto o rotor fica para trás do campo, em partes da velocidade dele.
pub fn slip(synchronous: f64, speed: f64) -> f64 {
    (synchronous - speed) / synchronous
}

type Complex = (f64, f64);

fn inverse((re, im): Complex) -> Complex {
    let size = re * re + im * im;
    (re / size, -im / size)
}

fn times(a: Complex, b: Complex) -> Complex {
    (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0)
}

impl Cage {
    fn is_valid(&self) -> bool {
        self.pairs > 0
            && positive(self.magnetizing)
            && positive(self.ohms)
            && self.leakage.is_finite()
            && self.leakage >= 0.0
    }

    /// O campo de uma máquina síncrona de três fases que dá esta tensão em vazio, por enrolamento
    /// (V eficazes). É a corrente a dar a [`Motor::wire`] ou a [`Motor::excite`].
    pub fn field_for(&self, volts: f64, hz: f64) -> f64 {
        let core = self.magnetizing.powi(2) / (self.magnetizing + self.leakage);
        3.0_f64.sqrt() * volts / (TAU * hz * core)
    }

    /// O esquema equivalente por fase, com `volts` em cada enrolamento e o veio a `speed` (rad/s).
    pub fn steady(&self, winding: &Winding, volts: f64, hz: f64, speed: f64) -> Steady {
        let omega = TAU * hz;
        let field = omega / f64::from(self.pairs);
        let slip = slip(field, speed);
        // A admitância do rotor, sem dividir pelo escorregamento, que passa por zero.
        let rotor = times(
            (slip, 0.0),
            inverse((self.ohms, slip * omega * self.leakage)),
        );
        let core = inverse((rotor.0, rotor.1 - 1.0 / (omega * self.magnetizing)));
        let all = (winding.ohms + core.0, omega * winding.leakage + core.1);
        let amps = times((volts, 0.0), inverse(all));
        let gap = times(amps, core);
        Steady {
            slip,
            amps: amps.0.hypot(amps.1),
            watts: 3.0 * volts * amps.0,
            torque: 3.0 * (gap.0 * gap.0 + gap.1 * gap.1) * rotor.0 / field,
        }
    }
}

/// Os dados de um motor de passo de duas fases.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stepper {
    /// Passos inteiros por volta.
    pub steps: u32,
    pub ohms: f64,
    pub henries: f64,
    /// N·m por ampere.
    pub torque: f64,
    /// N·m por rad/s.
    pub damping: f64,
}

/// Uma máquina de campo girante ligada à rede e ao veio.
#[derive(Debug, Clone, PartialEq)]
pub struct Motor {
    /// O ramo de cada enrolamento, para ler a corrente.
    windings: Vec<usize>,
    /// As peças que fazem binário. Em todas, o veio é o quinto borne.
    twisting: Vec<usize>,
    magnets: Option<[usize; 2]>,
    shaft: usize,
    turn: usize,
}

/// O borne do veio nas peças que fazem binário.
const SHAFT_PIN: usize = 4;

impl Motor {
    /// Liga a máquina: os dois nós de cada enrolamento, e o veio e a carcaça. `field` é a corrente
    /// do íman ou do campo, como a dá [`Cage::field_for`]; sem ela, a máquina é só de indução.
    pub fn wire(
        c: &mut Circuit,
        windings: &[(Winding, [usize; 2])],
        cage: Cage,
        field: Option<f64>,
        [shaft, frame]: [usize; 2],
    ) -> Result<Self, Error> {
        let bad = |(w, _): &(Winding, _)| {
            !(positive(w.turns) && positive(w.ohms) && w.leakage >= 0.0 && w.degrees.is_finite())
                || !w.leakage.is_finite()
        };
        if windings.is_empty() || windings.iter().any(bad) || !cage.is_valid() {
            return Err(Error::InvalidValue);
        }
        // As fugas do rotor passam para o lado do estator, e o que ele liga fica sem elas.
        let inductance = cage.magnetizing + cage.leakage;
        let share = cage.magnetizing / inductance;
        let (core, ohms) = (share * cage.magnetizing, share * share * cage.ohms);
        let twist = f64::from(cage.pairs) * core;

        let outer = [c.node(None), c.node(None)];
        let mut axes = outer;
        for axis in &mut axes {
            *axis = behind(c, *axis, share * cage.leakage)?;
        }
        // Em cada eixo, um nó que tem por tensão a corrente que magnetiza.
        let mirrors = [c.node(None), c.node(None)];
        for (axis, mirror) in axes.into_iter().zip(mirrors) {
            c.connect(mirror, frame, Element::Capacitor(core))?;
            c.device(&[axis, frame, mirror, frame], Curve::Transfer(1.0))?;
            c.device(&[mirror, frame, frame, axis], Curve::Transfer(1.0))?;
        }
        let mut twisting = Vec::new();
        for (axis, twist) in [(0, -twist), (1, twist)] {
            let rotor = Rotor {
                ohms,
                field: Field::Flux(twist),
            };
            let pins = [axes[axis], frame, mirrors[1 - axis], frame, shaft, frame];
            twisting.push(c.device(&pins, Curve::Rotor(rotor))?);
        }
        let turn = c.node(None);
        c.connect(turn, frame, Element::Capacitor(1.0))?;
        let pairs = f64::from(cage.pairs);
        c.device(&[shaft, frame, turn, frame], Curve::Transfer(pairs))?;
        let mut magnets = None;
        if let Some(amps) = field {
            let mut wire = |axis: usize, twist: f64, lead: f64| {
                let magnet = Magnet { amps, twist, lead };
                let pins = [axes[axis], frame, mirrors[1 - axis], turn, shaft];
                c.device(&pins, Curve::Magnet(magnet))
            };
            let both = [wire(0, twist, FRAC_PI_2)?, wire(1, -twist, 0.0)?];
            twisting.extend(both);
            magnets = Some(both);
        }
        let mut branches = Vec::new();
        for (w, [a, b]) in windings {
            let inside = c.node(None);
            branches.push(c.connect(*a, inside, Element::Resistor(w.ohms))?);
            let inside = behind(c, inside, w.leakage)?;
            let (sin, cos) = w.degrees.to_radians().sin_cos();
            c.couple(&[
                ((inside, *b), 1.0),
                ((outer[0], frame), -w.turns * cos),
                ((outer[1], frame), -w.turns * sin),
            ])?;
        }
        Ok(Self {
            windings: branches,
            twisting,
            magnets,
            shaft,
            turn,
        })
    }

    /// Um motor de passo de duas fases: um íman com muitos polos e dois enrolamentos a 90°. `torque`
    /// é o binário por ampere de uma fase, e `damping` o que as correntes no ferro travam, em N·m por
    /// rad/s.
    pub fn stepper(
        c: &mut Circuit,
        part: Stepper,
        phases: [[usize; 2]; 2],
        ends: [usize; 2],
    ) -> Result<Self, Error> {
        let good = [part.torque, part.damping, part.henries].map(positive) == [true; 3];
        if !good || part.steps == 0 || !part.steps.is_multiple_of(4) {
            return Err(Error::InvalidValue);
        }
        let pairs = part.steps / 4;
        let p = f64::from(pairs);
        let magnet = part.torque / (p * part.henries);
        let cage = Cage {
            magnetizing: part.henries,
            leakage: 0.0,
            ohms: part.torque.powi(2) / part.damping,
            pairs,
        };
        let windings = [0.0, 90.0].map(|degrees| Winding {
            degrees,
            turns: 1.0,
            ohms: part.ohms,
            leakage: 0.0,
        });
        let windings = [(windings[0], phases[0]), (windings[1], phases[1])];
        Self::wire(c, &windings, cage, Some(magnet), ends)
    }

    /// A corrente em cada enrolamento no fim do passo (A), do primeiro nó para o segundo.
    pub fn amps(&self, c: &Circuit, winding: usize) -> f64 {
        c.reading(self.windings[winding]).map_or(0.0, |r| r.amps)
    }

    /// O binário que a máquina dá ao veio (N·m).
    pub fn torque(&self, c: &Circuit) -> f64 {
        let given = |&d: &usize| c.entering(d).map_or(0.0, |pins| -pins[SHAFT_PIN]);
        self.twisting.iter().map(given).sum()
    }

    /// A velocidade do veio (rad/s).
    pub fn speed(&self, c: &Circuit) -> f64 {
        c.volts(self.shaft)
    }

    /// O ângulo elétrico que o rotor já deu (rad).
    pub fn turned(&self, c: &Circuit) -> f64 {
        c.volts(self.turn)
    }

    /// Muda a corrente do campo de uma máquina síncrona.
    pub fn excite(&self, c: &mut Circuit, amps: f64) -> Result<(), Error> {
        if !amps.is_finite() {
            return Err(Error::InvalidValue);
        }
        for device in self.magnets.ok_or(Error::MissingPin)? {
            c.excite(device, amps);
        }
        Ok(())
    }
}

/// O nó que fica depois de uma bobina em série, ou o mesmo se não a houver.
fn behind(c: &mut Circuit, node: usize, henries: f64) -> Result<usize, Error> {
    if henries == 0.0 {
        return Ok(node);
    }
    let inside = c.node(None);
    c.connect(node, inside, Element::Inductor(henries))?;
    Ok(inside)
}

impl Magnet {
    pub(super) fn with(self, amps: f64) -> Self {
        Self { amps, ..self }
    }
}

/// Diz se uma máquina síncrona ainda acompanha o campo. Perdeu-o quando já ficou um polo inteiro para
/// trás ou para a frente do ângulo em que estava.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Synchronism {
    start: Option<f64>,
    lost: bool,
}

impl Synchronism {
    /// Segue os ângulos elétricos do campo e do rotor (rad). Devolve se o sincronismo se perdeu.
    pub fn follow(&mut self, field: f64, rotor: f64) -> bool {
        let gap = field - rotor;
        let start = *self.start.get_or_insert(gap);
        self.lost |= (gap - start).abs() > PI;
        self.lost
    }
}

/// O interruptor centrífugo de um motor monofásico (rad/s). Entre as duas velocidades fica como está.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Centrifugal {
    pub opens: f64,
    pub closes: f64,
    pub closed: bool,
}

impl Centrifugal {
    /// Segue a velocidade do veio, em qualquer sentido. Devolve se está fechado.
    pub fn follow(&mut self, speed: f64) -> bool {
        self.closed = match speed.abs() {
            s if s >= self.opens => false,
            s if s < self.closes => true,
            _ => self.closed,
        };
        self.closed
    }
}

/// As três fontes de uma estrela com o neutro à massa, pela ordem L1, L2 e L3.
pub fn mains(phase_volts: f64, hz: f64) -> [Source; 3] {
    [0.0, -TAU / 3.0, TAU / 3.0].map(|radians| Source::Sine {
        rms: phase_volts,
        hz,
        radians,
    })
}
