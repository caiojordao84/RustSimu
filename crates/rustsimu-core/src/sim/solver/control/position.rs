//! O aviso de uma posição que não chega à pedida.

use super::Held;

/// Dispara se o erro passar de `allowed` durante `after` segundos seguidos, e fica disparado.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Deviation {
    allowed: f64,
    after: f64,
    held: Held,
    tripped: bool,
}

impl Deviation {
    pub fn new(allowed: f64, after: f64) -> Self {
        Self {
            allowed,
            after,
            held: Held::default(),
            tripped: false,
        }
    }

    /// A posição medida esteve a este erro da pedida durante `dt`.
    pub fn follow(&mut self, error: f64, dt: f64) -> bool {
        let far = error.abs() > self.allowed;
        self.tripped |= self.held.follow(far, dt, self.after);
        self.tripped
    }

    pub fn due(&self, error: f64) -> Option<f64> {
        let far = error.abs() > self.allowed;
        self.held.due(far && !self.tripped, self.after)
    }

    pub fn reset(&mut self) {
        (self.held, self.tripped) = (Held::default(), false);
    }
}
