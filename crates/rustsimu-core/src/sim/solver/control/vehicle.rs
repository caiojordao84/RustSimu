//! O automóvel: chave, luzes, intermitência, limpa-vidros, interruptor térmico e sensores do motor.

use super::{usable, Held, SAME};
use crate::sim::solver::values::Thermistor;
use std::f64::consts::TAU;

/// As posições de uma chave de ignição.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Key {
    #[default]
    Off,
    Accessories,
    Run,
    /// Só enquanto se segura.
    Start,
}

impl Key {
    /// Larga-se a chave: a mola tira-a do arranque.
    pub fn released(self) -> Self {
        match self {
            Self::Start => Self::Run,
            other => other,
        }
    }
}

/// Que saídas a chave alimenta em cada posição: acessórios, ignição e arranque.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyTable(pub [[bool; 3]; 4]);

impl Default for KeyTable {
    /// No arranque, os acessórios ficam sem corrente.
    fn default() -> Self {
        Self([
            [false, false, false],
            [true, false, false],
            [true, true, false],
            [false, true, true],
        ])
    }
}

impl KeyTable {
    pub fn outputs(&self, key: Key) -> [bool; 3] {
        self.0[key as usize]
    }
}

/// As posições de um comutador de luzes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Lights {
    #[default]
    Off,
    Side,
    Dipped,
    Main,
}

impl Lights {
    /// Presença, médios e máximos. Os médios e os máximos nunca estão juntos.
    pub fn outputs(self) -> [bool; 3] {
        match self {
            Self::Off => [false, false, false],
            Self::Side => [true, false, false],
            Self::Dipped => [true, true, false],
            Self::Main => [true, false, true],
        }
    }
}

/// O relé dos piscas. Começa sempre aceso, e os quatro piscam juntos na emergência.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Flasher {
    hz: f64,
    /// A parte do período em que está aceso.
    duty: f64,
    /// Períodos desde que se ligou.
    periods: f64,
    on: bool,
}

impl Flasher {
    pub fn new(hz: f64, duty: f64) -> Option<Self> {
        let good = usable(&[hz]) && hz > 0.0 && duty > 0.0 && duty < 1.0;
        good.then_some(Self {
            hz,
            duty,
            periods: 0.0,
            on: false,
        })
    }

    /// Devolve o lado esquerdo e o direito.
    pub fn follow(&mut self, left: bool, right: bool, hazard: bool, dt: f64) -> [bool; 2] {
        if left || right || hazard {
            if self.on {
                self.periods += dt * self.hz;
            }
            self.on = true;
        } else {
            (self.periods, self.on) = (0.0, false);
        }
        let lit = self.on && self.part() < self.duty;
        [left || hazard, right || hazard].map(|side| side && lit)
    }

    /// Em que parte do período está. Um arredondamento não o deixa no fim do anterior.
    fn part(&self) -> f64 {
        (self.periods + 1e-9).fract()
    }

    pub fn due(&self) -> Option<f64> {
        let part = self.part();
        let to = if part < self.duty { self.duty } else { 1.0 };
        self.on.then_some((to - part) / self.hz + SAME)
    }
}

/// O comando do limpa-vidros.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Wipe {
    #[default]
    Off,
    Intermittent,
    Slow,
    Fast,
}

/// Como fica o motor do limpa-vidros.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Feed {
    Slow,
    Fast,
    /// Sem alimentação, a meio do percurso.
    Open,
    /// No parque, com a armadura em curto-circuito, que o trava.
    Brake,
}

/// O limpa-vidros com contacto de parque: desligado a meio, segue até lá.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Wiper {
    /// Quanto dura a pausa, a contar do parque (s).
    pause: f64,
    /// Quantos graus tem a zona do parque, a seguir a zero.
    width: f64,
    turns: f64,
    turning: bool,
    rest: Held,
    /// O modo em que estava, para uma ordem nova não esperar pela pausa.
    was: Wipe,
}

impl Wiper {
    /// Começa no parque.
    pub fn new(pause: f64, width: f64) -> Option<Self> {
        (usable(&[pause, width]) && width < 360.0).then_some(Self {
            pause,
            width,
            turns: 0.0,
            turning: false,
            rest: Held::default(),
            was: Wipe::Off,
        })
    }

    /// `degrees` é o ângulo da manivela, a contar todas as voltas.
    pub fn follow(&mut self, wipe: Wipe, powered: bool, degrees: f64, dt: f64) -> Feed {
        let turns = (degrees / 360.0 + 1e-9).floor();
        let passed = turns > self.turns;
        self.turns = turns;
        let parked = passed || (degrees / 360.0 + 1e-9).fract() * 360.0 <= self.width + 1e-6;
        let fresh = self.was != wipe;
        self.was = wipe;
        match wipe {
            Wipe::Slow | Wipe::Fast => self.turning = true,
            Wipe::Off => self.turning = !parked,
            Wipe::Intermittent => {
                if passed {
                    self.turning = false;
                    self.rest = Held::default();
                } else if !self.turning {
                    let rested = self.rest.follow(powered, dt, self.pause);
                    self.turning = powered && (fresh || rested || !parked);
                }
            }
        }
        if self.turning {
            self.rest = Held::default();
        }
        match (self.turning, powered) {
            (false, _) => Feed::Brake,
            (true, false) => Feed::Open,
            (true, true) if wipe == Wipe::Fast => Feed::Fast,
            (true, true) => Feed::Slow,
        }
    }

    /// Quanto falta para o parque ou para o fim da pausa, com a manivela a esta velocidade (°/s).
    pub fn due(&self, degrees: f64, speed: f64) -> Option<f64> {
        if self.turning {
            let left = (self.turns + 1.0) * 360.0 - degrees;
            return (speed > 0.0).then_some(left / speed);
        }
        self.rest.due(self.was == Wipe::Intermittent, self.pause)
    }
}

/// Um interruptor térmico: liga ao subir a `on` e só desliga ao descer a `off`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ThermalSwitch {
    pub on: f64,
    pub off: f64,
    pub closed: bool,
}

impl ThermalSwitch {
    pub fn follow(&mut self, celsius: f64) -> bool {
        self.closed = celsius >= self.on || (self.closed && celsius > self.off);
        self.closed
    }
}

/// A roda dentada da cambota, com dentes em falta no fim da volta. Os ângulos são em radianos.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ToothedWheel {
    /// Quantos dentes teria, sem falhas.
    teeth: u32,
    missing: u32,
}

impl ToothedWheel {
    pub fn new(teeth: u32, missing: u32) -> Option<Self> {
        (missing < teeth).then_some(Self { teeth, missing })
    }

    /// Em que dente está, e em que parte dele.
    fn place(&self, angle: f64) -> (u32, f64) {
        let at = (angle / TAU).rem_euclid(1.0) * f64::from(self.teeth);
        ((at.floor() as u32).min(self.teeth - 1), at.fract())
    }

    fn exists(&self, tooth: u32) -> bool {
        tooth < self.teeth - self.missing
    }

    /// Um sensor de Hall: vê o dente, mesmo parado. O dente ocupa a primeira metade do passo.
    pub fn hall(&self, angle: f64) -> bool {
        let (tooth, part) = self.place(angle);
        self.exists(tooth) && part < 0.5
    }

    /// Um sensor indutivo: a tensão cresce com a velocidade (rad/s), e parado não dá nada.
    /// `per_speed` é o pico por rad/s.
    pub fn inductive(&self, angle: f64, speed: f64, per_speed: f64) -> f64 {
        let (tooth, part) = self.place(angle);
        if self.exists(tooth) {
            per_speed * speed * (TAU * part).cos()
        } else {
            0.0
        }
    }

    /// Quantos dentes começam até este ângulo.
    fn before(&self, angle: f64) -> f64 {
        let turns = angle / TAU + 1e-12;
        let teeth = (turns.rem_euclid(1.0) * f64::from(self.teeth)).floor() + 1.0;
        let real = f64::from(self.teeth - self.missing);
        turns.floor() * real + teeth.min(real)
    }

    /// Os flancos contados entre dois ângulos, um por dente que existe, em qualquer sentido.
    pub fn edges(&self, from: f64, to: f64) -> u32 {
        (self.before(to) - self.before(from)).abs() as u32
    }

    /// Quanto falta para o flanco seguinte, a rodar para a frente (s).
    pub fn due(&self, angle: f64, speed: f64) -> Option<f64> {
        let teeth = f64::from(self.teeth);
        let at = (angle / TAU + 1e-12).rem_euclid(1.0) * teeth;
        let next = at.floor() + 1.0;
        let next = if next < f64::from(self.teeth - self.missing) {
            next
        } else {
            teeth
        };
        (speed > 0.0).then_some(((next - at) / teeth * TAU + 1e-12) / speed)
    }
}

/// O que se percebe de um sensor de temperatura.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Sensed {
    Celsius(f64),
    /// O fio está partido: a tensão é a da alimentação.
    Open,
    /// O sensor está em curto-circuito com a massa.
    Short,
}

/// Uma NTC à massa, com uma resistência até à alimentação.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Probe {
    pub supply: f64,
    pub pull_up: f64,
    pub sensor: Thermistor,
    /// As temperaturas que podem ser verdadeiras (°C). Fora delas é uma avaria.
    pub range: [f64; 2],
}

impl Probe {
    /// A tensão que se lê com esta resistência no sensor.
    pub fn volts(&self, ohms: f64) -> f64 {
        self.supply * ohms / (ohms + self.pull_up)
    }

    pub fn read(&self, volts: f64) -> Sensed {
        let [mut low, mut high] = self.range;
        let at = |celsius: f64| self.volts(self.sensor.ohms(celsius));
        // Com o calor a resistência desce, e a tensão com ela.
        if volts > at(low) + 1e-9 {
            return Sensed::Open;
        }
        if volts < at(high) - 1e-9 {
            return Sensed::Short;
        }
        for _ in 0..60 {
            let middle = (low + high) / 2.0;
            if at(middle) > volts {
                low = middle;
            } else {
                high = middle;
            }
        }
        Sensed::Celsius((low + high) / 2.0)
    }
}
