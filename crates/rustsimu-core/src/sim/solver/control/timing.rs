//! Os temporizadores e o relé de impulso.

use super::Held;

/// Atraso ao ligar: a saída liga quando a entrada já está ligada há `after` segundos.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OnDelay {
    after: f64,
    held: Held,
    on: bool,
}

impl OnDelay {
    pub fn new(after: f64) -> Self {
        Self {
            after,
            held: Held::default(),
            on: false,
        }
    }

    pub fn follow(&mut self, input: bool, dt: f64) -> bool {
        self.on = self.held.follow(input, dt, self.after);
        self.on
    }

    pub fn due(&self, input: bool) -> Option<f64> {
        self.held.due(input, self.after)
    }

    pub fn on(&self) -> bool {
        self.on
    }
}

/// Atraso ao desligar: a saída fica ligada `after` segundos depois de a entrada cair. Se a entrada
/// volta entretanto, essa queda não conta.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OffDelay {
    after: f64,
    held: Held,
    on: bool,
}

impl OffDelay {
    pub fn new(after: f64) -> Self {
        Self {
            after,
            held: Held::default(),
            on: false,
        }
    }

    pub fn follow(&mut self, input: bool, dt: f64) -> bool {
        let over = self.held.follow(!input && self.on, dt, self.after);
        self.on = input || (self.on && !over);
        self.on
    }

    pub fn due(&self, input: bool) -> Option<f64> {
        self.held.due(!input && self.on, self.after)
    }

    pub fn on(&self) -> bool {
        self.on
    }
}

/// O relé de impulso: cada vez que a entrada liga, a saída troca. Fica como está sem alimentação.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Impulse {
    was: bool,
    on: bool,
}

impl Impulse {
    pub fn follow(&mut self, input: bool) -> bool {
        self.on ^= input && !self.was;
        self.was = input;
        self.on
    }

    pub fn on(&self) -> bool {
        self.on
    }
}
