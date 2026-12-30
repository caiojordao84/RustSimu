//! O relé de segurança de dois canais, com retorno dos contactores e rearme monitorizado.
//!
//! É uma lógica de ensino: não serve para validar a segurança de uma máquina.

use super::{usable, Held};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SafetyTimes {
    /// Quanto demora a permissão a cair, depois de abrir qualquer canal (s).
    pub off_after: f64,
    /// Quanto tempo podem os dois canais estar diferentes (s).
    pub discrepancy: f64,
}

impl SafetyTimes {
    pub fn is_valid(&self) -> bool {
        usable(&[self.off_after, self.discrepancy])
    }
}

/// Dá permissão, e não a ordem de marcha: essa é de outro circuito.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Safety {
    times: SafetyTimes,
    allowed: bool,
    /// Um canal abriu: a permissão vai cair, mesmo que ele volte a fechar.
    falling: bool,
    fall: Held,
    apart: Held,
    fault: bool,
    was_reset: bool,
}

impl Safety {
    pub fn new(times: SafetyTimes) -> Self {
        Self {
            times,
            allowed: false,
            falling: false,
            fall: Held::default(),
            apart: Held::default(),
            fault: false,
            // Um rearme já premido ao ligar não conta como um novo.
            was_reset: true,
        }
    }

    /// Os canais e o retorno contam como fechados quando são verdadeiros. O retorno é a série dos
    /// contactos NF dos contactores de potência.
    pub fn follow(&mut self, channels: [bool; 2], feedback: bool, reset: bool, dt: f64) -> bool {
        let edge = reset && !self.was_reset;
        self.was_reset = reset;
        self.falling |= self.allowed && channels != [true; 2];
        if self.fall.follow(self.falling, dt, self.times.off_after) {
            self.allowed = false;
            self.falling = false;
            self.fall = Held::default();
        }
        let apart = channels[0] != channels[1];
        self.fault |= self.apart.follow(apart, dt, self.times.discrepancy);
        if edge && !self.allowed && channels == [true; 2] && feedback {
            self.allowed = true;
            self.fault = false;
        }
        self.allowed
    }

    pub fn due(&self, channels: [bool; 2]) -> Option<f64> {
        let falling = self.falling || (self.allowed && channels != [true; 2]);
        let apart = channels[0] != channels[1] && !self.fault;
        let both = [
            self.fall.due(falling, self.times.off_after),
            self.apart.due(apart, self.times.discrepancy),
        ];
        both.into_iter().flatten().reduce(f64::min)
    }

    /// A permissão de marcha.
    pub fn allowed(&self) -> bool {
        self.allowed
    }

    /// Os canais estiveram diferentes tempo demais. Fica até um rearme válido.
    pub fn fault(&self) -> bool {
        self.fault
    }
}
