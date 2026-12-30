//! O que se conta ao longo da simulação: a energia gasta e o tempo entre dois sinais.

const SECONDS_IN_HOUR: f64 = 3600.0;

/// A energia que passou por um wattímetro (J). A que volta para a fonte desconta-se.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Energy {
    pub joules: f64,
}

impl Energy {
    pub fn add(&mut self, seconds: f64, watts: f64) {
        self.joules += seconds * watts;
    }

    pub fn watt_hours(&self) -> f64 {
        self.joules / SECONDS_IN_HOUR
    }
}

/// Um cronómetro comandado por três entradas. Conta a subida de cada sinal, e não o tempo que ele
/// dura.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Stopwatch {
    pub running: bool,
    pub seconds: f64,
    before: [bool; 3],
}

impl Stopwatch {
    /// Mais um passo, com o que as entradas de início, de paragem e de reposição têm no fim dele. Se
    /// chegarem juntas, a reposição vence a paragem, e a paragem vence o início.
    pub fn step(&mut self, seconds: f64, inputs: [bool; 3]) {
        if self.running {
            self.seconds += seconds;
        }
        let rose = |i: usize| inputs[i] && !self.before[i];
        let [start, stop, reset] = [0, 1, 2].map(rose);
        if reset {
            self.seconds = 0.0;
        }
        self.running = (self.running || start) && !stop && !reset;
        self.before = inputs;
    }
}
