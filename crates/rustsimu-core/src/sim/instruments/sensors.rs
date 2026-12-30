//! Os dois sensores que não medem a rede: a resistência que depende da força e a roda dentada que
//! passa por um sensor Hall.

const TEETH: f64 = 8.0;
/// Graus por segundo de uma rotação por minuto.
const DEGREES: f64 = 6.0;

/// Uma resistência que muda com a força. A condutância sobe a direito com a força entre os dois
/// pontos, como nas películas sensíveis à força, e fora deles não muda.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ForceSensor {
    /// A força (N) e a resistência (Ω) em cada ponto.
    pub least: (f64, f64),
    pub most: (f64, f64),
}

impl ForceSensor {
    pub fn ohms(&self, newtons: f64) -> f64 {
        let ((f0, r0), (f1, r1)) = (self.least, self.most);
        let span = f1 - f0;
        let part = if span > 0.0 {
            ((newtons - f0) / span).clamp(0.0, 1.0)
        } else {
            f64::from(newtons >= f1)
        };
        1.0 / (1.0 / r0 + part * (1.0 / r1 - 1.0 / r0))
    }
}

/// A roda à frente de um sensor Hall: oito dentes, com os intervalos da largura deles.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ToothedWheel {
    /// Rotações por minuto. Negativas no outro sentido.
    pub rpm: f64,
    /// A posição no instante zero (graus). A zero, o meio de um dente está à frente do sensor.
    pub degrees: f64,
}

impl ToothedWheel {
    pub fn at(&self, seconds: f64) -> f64 {
        (self.degrees + DEGREES * self.rpm * seconds).rem_euclid(360.0)
    }

    pub fn has_tooth(&self, seconds: f64) -> bool {
        let pitch = 360.0 / TEETH;
        let from_middle = (self.at(seconds) + pitch / 2.0) % pitch - pitch / 2.0;
        from_middle.abs() < pitch / 4.0
    }

    /// Quantos dentes passam por segundo.
    pub fn hz(&self) -> f64 {
        self.rpm.abs() * TEETH / 60.0
    }
}
