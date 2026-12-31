//! Dois solenoides, um de cada lado do carretel, contra a mola que o centra.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Solenoids {
    /// A força de cada um por ampere (N/A). O segundo empurra ao contrário; zero se não existe.
    pub newton_per_amp: [f64; 2],
    /// A mola (N/m).
    pub spring: f64,
    /// Do centro a cada ponta (m).
    pub stroke: f64,
}

impl Solenoids {
    /// A força que sobra para o lado do primeiro (N). Cada um puxa com qualquer sentido da
    /// corrente.
    pub fn force(&self, amps: [f64; 2]) -> f64 {
        let [a, b] = [0, 1].map(|i| self.newton_per_amp[i] * amps[i].abs());
        a - b
    }

    /// Onde a mola equilibra essa força (m), sem passar da ponta.
    pub fn rest(&self, amps: [f64; 2]) -> f64 {
        (self.force(amps) / self.spring).clamp(-self.stroke, self.stroke)
    }

    /// O mesmo em parte do curso, de −1 a 1: o que o carretel persegue.
    pub fn target(&self, amps: [f64; 2]) -> f64 {
        self.rest(amps) / self.stroke
    }
}
