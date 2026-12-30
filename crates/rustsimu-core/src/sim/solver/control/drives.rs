//! O que alimenta um motor aos poucos: rampas, arrancador suave, variador e o disparo de um relé de
//! estado sólido.
//!
//! O arrancador e o variador dão a componente fundamental da tensão, sem o recorte dos tirístores
//! nem dos transístores.

use super::{usable, SAME};
use std::f64::consts::{FRAC_PI_3, SQRT_2, TAU};

/// Um valor que vai para outro sem saltar. `up` é a pressa a afastar-se de zero e `down` a voltar,
/// em unidades por segundo.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ramp {
    pub up: f64,
    pub down: f64,
    value: f64,
}

impl Ramp {
    /// `None` se uma das duas não anda.
    pub fn new(up: f64, down: f64, value: f64) -> Option<Self> {
        let good = usable(&[up, down]) && up > 0.0 && down > 0.0 && value.is_finite();
        good.then_some(Self { up, down, value })
    }

    /// Até onde vai este troço, e com que pressa: a troca de sinal passa por zero.
    fn leg(&self, target: f64) -> (f64, f64) {
        let away =
            self.value == 0.0 || (target * self.value > 0.0 && target.abs() > self.value.abs());
        match away {
            true => (target, self.up),
            false if target * self.value < 0.0 => (0.0, self.down),
            false => (target, self.down),
        }
    }

    pub fn follow(&mut self, target: f64, dt: f64) -> f64 {
        let mut left = dt;
        while left > 0.0 && self.value != target {
            let (to, rate) = self.leg(target);
            let needs = (to - self.value).abs() / rate;
            if needs <= left + SAME {
                self.value = to;
            } else {
                self.value += (to - self.value).signum() * rate * left;
            }
            left -= needs;
        }
        self.value
    }

    /// Quanto falta para chegar ao fim deste troço.
    pub fn due(&self, target: f64) -> Option<f64> {
        let (to, rate) = self.leg(target);
        (to != self.value).then_some((to - self.value).abs() / rate)
    }

    pub fn value(&self) -> f64 {
        self.value
    }
}

/// Um arrancador suave: a parte da tensão da rede que dá, e o contacto que o deixa de fora no fim.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SoftStart {
    from: f64,
    ramp: Ramp,
    running: bool,
    bypass: bool,
    fault: bool,
}

impl SoftStart {
    /// Começa na parte `from` da tensão e chega a toda em `seconds`.
    pub fn new(from: f64, seconds: f64) -> Option<Self> {
        if !(0.0..1.0).contains(&from) {
            return None;
        }
        let rate = (1.0 - from) / seconds;
        Some(Self {
            from,
            ramp: Ramp::new(rate, rate, from)?,
            running: false,
            bypass: false,
            fault: false,
        })
    }

    /// `allowed` é a autorização de quem comanda o contacto. Uma falha fica até [`Self::reset`].
    pub fn follow(&mut self, run: bool, allowed: bool, fault: bool, dt: f64) {
        self.fault |= fault;
        let running = run && !self.fault;
        if running && self.running {
            self.ramp.follow(1.0, dt);
        } else {
            self.ramp.value = self.from;
        }
        self.running = running;
        self.bypass = running && allowed && self.ramp.value == 1.0;
    }

    pub fn due(&self) -> Option<f64> {
        self.running.then(|| self.ramp.due(1.0)).flatten()
    }

    /// A parte da tensão da rede que sai do arrancador. Zero, parado.
    pub fn share(&self) -> f64 {
        if self.running {
            self.ramp.value
        } else {
            0.0
        }
    }

    pub fn bypass(&self) -> bool {
        self.bypass
    }

    pub fn fault(&self) -> bool {
        self.fault
    }

    pub fn reset(&mut self) {
        self.fault = false;
    }
}

/// A tensão entre linhas que um variador dá a cada frequência.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VoltsPerHertz {
    /// O ponto nominal: V eficazes entre linhas e Hz.
    pub volts: f64,
    pub hz: f64,
    /// A tensão a mais a baixa frequência, que desce até ao ponto nominal (V).
    pub boost: f64,
    /// O máximo que a alimentação deixa dar (V).
    pub ceiling: f64,
}

impl VoltsPerHertz {
    pub fn is_valid(&self) -> bool {
        usable(&[self.volts, self.hz, self.boost, self.ceiling])
            && self.hz > 0.0
            && self.boost <= self.volts
    }

    pub fn at(&self, hz: f64) -> f64 {
        if hz == 0.0 {
            return 0.0;
        }
        let line = self.boost + (self.volts - self.boost) * hz.abs() / self.hz;
        line.min(self.ceiling)
    }
}

/// Um variador de frequência. A frequência tem sinal: negativa, o campo roda ao contrário.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Inverter {
    pub law: VoltsPerHertz,
    /// A frequência mais alta que aceita (Hz).
    pub most: f64,
    ramp: Ramp,
    /// O ângulo da primeira fase (rad).
    angle: f64,
    fault: bool,
}

impl Inverter {
    /// `up` e `down` são as rampas (Hz/s).
    pub fn new(law: VoltsPerHertz, most: f64, up: f64, down: f64) -> Option<Self> {
        let good = law.is_valid() && usable(&[most]);
        let ramp = Ramp::new(up, down, 0.0)?;
        good.then_some(Self {
            law,
            most,
            ramp,
            angle: 0.0,
            fault: false,
        })
    }

    /// Avança um passo para a frequência pedida. Devolve a tensão de cada fase para o neutro, a um
    /// terço e no fim do passo: é o que a rede pede a uma fonte.
    pub fn follow(&mut self, asked: f64, dt: f64) -> [[f64; 2]; 3] {
        let asked = asked.clamp(-self.most, self.most);
        let mut points = [[0.0; 2]; 3];
        for (stage, part) in [1.0 / 3.0, 2.0 / 3.0].into_iter().enumerate() {
            let before = self.ramp.value;
            if !self.fault {
                self.ramp.follow(asked, dt * part);
            }
            let hz = self.ramp.value;
            self.angle += TAU * (before + hz) / 2.0 * dt * part;
            let peak = self.volts() * SQRT_2 / 3.0_f64.sqrt();
            for (i, phase) in points.iter_mut().enumerate() {
                phase[stage] = peak * (self.angle - 2.0 * FRAC_PI_3 * i as f64).sin();
            }
        }
        self.angle %= TAU;
        points
    }

    pub fn due(&self, asked: f64) -> Option<f64> {
        let asked = asked.clamp(-self.most, self.most);
        (!self.fault).then(|| self.ramp.due(asked)).flatten()
    }

    /// A frequência que sai agora (Hz).
    pub fn hz(&self) -> f64 {
        self.ramp.value
    }

    /// A tensão que sai agora, entre linhas (V eficazes).
    pub fn volts(&self) -> f64 {
        self.law.at(self.ramp.value)
    }

    /// Uma falha: a saída fica sem tensão, e o motor segue pela inércia.
    pub fn trip(&mut self) {
        self.fault = true;
        self.ramp.value = 0.0;
    }

    pub fn fault(&self) -> bool {
        self.fault
    }

    pub fn reset(&mut self) {
        self.fault = false;
    }
}

/// Quando é que um relé de estado sólido dispara. Só diz se há corrente de porta: quem corta é o
/// tirístor, quando a corrente dele passa por zero.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Firing {
    /// Assim que há comando.
    Random,
    /// Só com a tensão aos bornes do relé abaixo deste valor (V), ou ao passar por zero.
    ZeroCross(f64),
}

impl Firing {
    /// Se há corrente de porta. `volts` é a tensão aos bornes do relé no passo anterior e agora: um
    /// zero que caia entre os dois também conta. A conduzir a tensão é quase nada, por isso um
    /// comando que se mantém não deixa a corrente parar em cada zero.
    pub fn fires(&self, command: bool, [before, now]: [f64; 2]) -> bool {
        let ready = match self {
            Self::Random => true,
            Self::ZeroCross(window) => now.abs() <= *window || before * now < 0.0,
        };
        command && ready
    }
}
