//! Da placa de um motor para as constantes dele: a resistência, o fluxo e o atrito.
//!
//! A placa dá um ponto de trabalho (potência, rotação, tensão e corrente) e a rotação em vazio. As
//! equações são as da máquina em regime, sem saturação, e chegam para as três incógnitas.

use std::f64::consts::TAU;

/// Uma volta por minuto, em rad/s.
pub(in crate::sim) const RPM: f64 = TAU / 60.0;

/// O ponto nominal, e a rotação em vazio.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Plate {
    /// W no veio.
    pub watts: f64,
    /// rad/s.
    pub speed: f64,
    pub volts: f64,
    pub amps: f64,
    /// Quanto a rotação em vazio é maior do que a nominal.
    pub no_load: f64,
}

/// O que sai da placa.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Constants {
    pub ohms: f64,
    /// N·m por ampere, com o fluxo da placa. Numa máquina série, N·m por ampere ao quadrado.
    pub torque: f64,
    /// O atrito em regime nominal (N·m).
    pub friction: f64,
    /// A corrente da placa não chegava para a potência: contou-se a menor que chega.
    pub impossible: bool,
}

/// A folga com que se corrige uma corrente que não chega.
const MARGIN: f64 = 1.001;

/// Onde uma conta que começa negativa passa por zero.
fn root((mut low, mut high): (f64, f64), miss: impl Fn(f64) -> f64) -> f64 {
    for _ in 0..80 {
        let middle = 0.5 * (low + high);
        if miss(middle) < 0.0 {
            low = middle;
        } else {
            high = middle;
        }
    }
    0.5 * (low + high)
}

impl Plate {
    /// N·m no veio.
    pub fn shaft_torque(&self) -> f64 {
        self.watts / self.speed
    }

    /// Fluxo constante: ímanes, derivação e excitação independente. O atrito cresce com a rotação,
    /// para um motor alimentado com pouca tensão arrancar na mesma.
    ///
    /// U = R·I + k·ω, k·I = T + Tₐ e, em vazio, U = R·i + k·ω₀, com k·i = Tₐ·ω₀/ω.
    pub fn constant_flux(&self) -> Constants {
        let torque = self.shaft_torque();
        // Com menos corrente do que esta, o atrito era negativo.
        let least = torque * self.speed * self.no_load / self.volts;
        let impossible = self.amps < least;
        let amps = if impossible {
            least * MARGIN
        } else {
            self.amps
        };
        let friction = |k: f64| k * amps - torque;
        let ohms = |k: f64| (self.volts - k * self.speed) / amps;
        // O que falta para o vazio dar certo.
        let miss =
            |k: f64| self.no_load * (ohms(k) * friction(k) / k + k * self.speed) - self.volts;
        let k = root((torque / amps, self.volts / self.speed), miss);
        Constants {
            ohms: ohms(k).max(1e-6 * self.volts / amps),
            torque: k,
            friction: friction(k).max(0.0),
            impossible,
        }
    }

    /// O fluxo é o da própria corrente, com o mesmo atrito: série e universal.
    /// `steady` é a tensão contínua que dava o mesmo ponto; o que falta para `volts` cai na
    /// reatância. Devolve também essa reatância (Ω).
    ///
    /// E = I·(R + c·ω), c·I² = T + Tₐ e, em vazio, U² = i²·((R + c·ω₀)² + X²), com
    /// c·i² = Tₐ·ω₀/ω.
    pub fn own_flux(&self, steady: f64) -> (Constants, f64) {
        let torque = self.shaft_torque();
        let across = (self.volts.powi(2) - steady.powi(2)).max(0.0).sqrt();
        let mut amps = self.amps;
        // O que falta para o vazio dar certo. Cresce com `c`.
        let miss = |c: f64, amps: f64| {
            let ohms = steady / amps - c * self.speed;
            let free = self.no_load * (amps * amps - torque / c);
            let (real, across) = (ohms + c * self.speed * self.no_load, across / amps);
            (real.powi(2) + across.powi(2)) * free - self.volts.powi(2)
        };
        // Acima daqui a resistência era negativa.
        let most = |amps: f64| steady / (amps * self.speed);
        while miss(most(amps), amps) <= 0.0 {
            amps *= MARGIN;
        }
        let impossible = amps > self.amps;
        let c = root((torque / (amps * amps), most(amps)), |c| miss(c, amps));
        let constants = Constants {
            // Mesmo no limite, um enrolamento tem alguma resistência.
            ohms: (steady / amps - c * self.speed).max(1e-6 * steady / amps),
            torque: c,
            friction: (c * amps * amps - torque).max(0.0),
            impossible,
        };
        (constants, across / amps)
    }
}
