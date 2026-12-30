//! O controlador de um motor de passo: conta os impulsos e reparte a corrente pelas duas fases.
//!
//! Só sabe a posição que mandou. A do rotor é do motor, e sem sensor o controlador não a conhece.

use std::f64::consts::{FRAC_PI_2, SQRT_2};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StepDriver {
    /// Passos inteiros por volta.
    steps: u32,
    /// Micropassos em cada passo inteiro. Com 1, as duas fases têm sempre corrente.
    micro: u32,
    /// A corrente de uma fase sozinha (A).
    amps: f64,
    count: i64,
    was: bool,
    enabled: bool,
}

impl StepDriver {
    /// `None` com valores que não servem.
    pub fn new(steps: u32, micro: u32, amps: f64) -> Option<Self> {
        let good = steps > 0 && micro > 0 && amps.is_finite() && amps > 0.0;
        good.then_some(Self {
            steps,
            micro,
            amps,
            count: 0,
            was: true,
            enabled: false,
        })
    }

    /// Conta cada vez que STEP liga, para o lado que DIR diz. Sem ENABLE não conta, e as fases ficam
    /// sem corrente. Um STEP já ligado no arranque não é um impulso.
    pub fn follow(&mut self, step: bool, forward: bool, enable: bool) {
        self.enabled = enable;
        if step && !self.was && enable {
            self.count += if forward { 1 } else { -1 };
        }
        self.was = step;
    }

    /// Os micropassos mandados.
    pub fn count(&self) -> i64 {
        self.count
    }

    /// A posição mandada (graus do veio).
    pub fn degrees(&self) -> f64 {
        self.count as f64 * 360.0 / f64::from(self.steps) / f64::from(self.micro)
    }

    /// A corrente que o controlador põe em cada fase.
    pub fn phases(&self) -> [f64; 2] {
        if !self.enabled {
            return [0.0; 2];
        }
        // Quatro passos inteiros são uma volta elétrica: só o resto conta.
        let turn = 4 * i64::from(self.micro);
        let part = self.count.rem_euclid(turn) as f64 / f64::from(self.micro);
        let (at, amps) = match self.micro {
            1 => (part + 0.5, self.amps * SQRT_2),
            _ => (part, self.amps),
        };
        let (sin, cos) = (at * FRAC_PI_2).sin_cos();
        [amps * cos, amps * sin]
    }
}
