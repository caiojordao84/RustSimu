//! O atraso de segunda ordem: T²·y″ + 2·D·T·y′ + y = u.

/// A saída e a velocidade dela, esta multiplicada por T.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct SecondOrder {
    value: f64,
    slope: f64,
}

/// Tão perto do amortecimento crítico, as duas raízes contam como uma.
const CRITICAL: f64 = 1e-6;

impl SecondOrder {
    pub(super) fn value(&self) -> f64 {
        self.value
    }

    pub(super) fn state(&self) -> [f64; 2] {
        [self.value, self.slope]
    }

    pub(super) fn at([value, slope]: [f64; 2]) -> Self {
        Self { value, slope }
    }

    /// A solução exata com a entrada parada em `end` durante `t` constantes de tempo.
    pub(super) fn follow(&mut self, end: f64, damping: f64, t: f64, most: f64) {
        let square = damping * damping - 1.0;
        // O cosseno e o seno (hiperbólicos ou não) já com o amortecimento.
        let (cos, sin) = if square.abs() < CRITICAL {
            let fade = (-damping * t).exp();
            (fade, t * fade)
        } else if square > 0.0 {
            let root = square.sqrt();
            // D − √(D² − 1), sem subtrair dois números quase iguais.
            let slow = (-t / (damping + root)).exp();
            let fast = (-(damping + root) * t).exp();
            ((slow + fast) / 2.0, (slow - fast) / (2.0 * root))
        } else {
            let root = (-square).sqrt();
            let fade = (-damping * t).exp();
            (fade * (root * t).cos(), fade * (root * t).sin() / root)
        };
        let (off, slope) = (self.value - end, self.slope);
        let value = end + (cos + damping * sin) * off + sin * slope;
        self.slope = -sin * off + (cos - damping * sin) * slope;
        self.value = value.clamp(-most, most);
        if self.value != value {
            self.slope = 0.0;
        }
    }
}
