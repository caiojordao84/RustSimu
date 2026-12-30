//! O que há em cada cilindro de óleo e a conta à parte dele: a velocidade e as pressões em que o
//! óleo que entra é o que enche a câmara, e as forças se equilibram.

use std::f64::consts::PI;

use crate::circuito_oleo::{attach, opening, pumped, root, End};
use crate::comum::bancada::{near, Bench};
use crate::ensaio::{fluid, set, PART};
use fluidos::oleo::PecaOleo;
use rustsimu_core::editing::properties::Change;
use rustsimu_core::symbols::params::actuators as p;
use rustsimu_core::symbols::params::air::{PISTON_POSITION, STROKE};
use rustsimu_core::symbols::params::oil_actuators as o;

/// O que a mola faz.
#[derive(Clone, Copy, PartialEq)]
pub enum Spring {
    None,
    Retracts,
    Extends,
}

#[derive(Clone, Copy)]
pub struct Kind {
    pub class: &'static str,
    /// Os ajustes que escolhem a construção do configurável.
    pub picks: &'static [(&'static str, &'static str)],
    pub pistons: f64,
    /// Se a haste ocupa o lado de trás e o da frente.
    pub rods: [bool; 2],
    pub spring: Spring,
    /// Se tem o amortecimento que se regula.
    pub cushion: bool,
}

pub const DOUBLE: Kind = Kind {
    class: "HCILD",
    picks: &[],
    pistons: 1.0,
    rods: [false, true],
    spring: Spring::None,
    cushion: false,
};

/// Os números de um ensaio; os que faltam são os iniciais da ficha.
pub type Sizes<'a> = &'a [(&'static str, f64)];

pub fn size(sizes: Sizes, key: &str) -> f64 {
    let found = sizes.iter().rev().find(|(k, _)| *k == key);
    let first = match key {
        p::BORE => 16.0,
        p::ROD_DIAMETER => 10.0,
        STROKE => 200.0,
        p::BREAKAWAY_FORCE => 65.0,
        p::FRICTION_FORCE => 55.0,
        o::VISCOUS_FRICTION => 215.0,
        p::MASS => 0.3,
        p::SPRING_START => 0.4,
        p::SPRING_END => 1.0,
        p::CUSHION_LENGTH | p::CUSHION_OPENING => 10.0,
        _ => 0.0,
    };
    found.map_or(first, |(_, v)| *v)
}

/// O que se liga: a bomba (l/min, bar) e a mangueira da outra via (bar·min²/l²).
#[derive(Clone, Copy)]
pub struct Feed {
    pub lpm: f64,
    pub bar: f64,
    pub hose: f64,
}

pub const FEED: Feed = Feed {
    lpm: 6.0,
    bar: 300.0,
    hose: 0.5,
};

/// O que se mede: a velocidade (m/s) e a pressão em cada via (bar).
#[derive(Clone, Copy, Debug)]
pub struct Moving {
    pub speed: f64,
    pub into: f64,
    pub out: f64,
}

/// Newton por bar e por cm².
const N: f64 = 10.0;
/// l/min por m/s e por cm².
const LPM: f64 = 6.0;

/// Quantos litros sem pressão cabem num litro com esta: o óleo cede um por cento em 140 bar.
pub fn packed(bar: f64) -> f64 {
    1.0 + bar / 14_000.0
}

pub const EXTENDS: bool = true;
pub const RETRACTS: bool = false;

impl Kind {
    /// As áreas dos dois lados (cm²).
    pub fn areas(&self, sizes: Sizes) -> [f64; 2] {
        let bore = size(sizes, p::BORE) / 10.0;
        let rod = (size(sizes, p::ROD_DIAMETER) / 10.0).min(bore);
        self.rods.map(|has| {
            let hole = if has { rod * rod } else { 0.0 };
            self.pistons * PI / 4.0 * (bore * bore - hole)
        })
    }

    pub fn ways(&self) -> &'static [&'static str] {
        match self.spring {
            Spring::None => &["A", "B"],
            Spring::Retracts => &["A"],
            Spring::Extends => &["B"],
        }
    }

    /// O que se opõe ao movimento sem depender da velocidade, a menos do atrito seco (N), com esta
    /// parte do curso feita.
    fn against(&self, extends: bool, sizes: Sizes, x: f64) -> f64 {
        let n = |key| size(sizes, key);
        let weight = n(p::MASS) * 9.81 * n(p::MOUNTING_ANGLE).to_radians().sin();
        let [start, end] = [p::SPRING_START, p::SPRING_END].map(|key| n(key) * 10.0);
        let [front, back] = self.areas(sizes);
        // O que empurra para dentro. A primeira pressão é a da mola solta.
        let inward = weight
            + match self.spring {
                Spring::None => 0.0,
                Spring::Retracts => (start + (end - start) * x) * front * N,
                Spring::Extends => -(end + (start - end) * x) * back * N,
            };
        match extends {
            true => inward + n(o::LOAD_OUT),
            false => -inward + n(o::LOAD_IN),
        }
    }

    /// Onde a velocidade e as pressões assentam. `needle` é a abertura da agulha, se já só o óleo
    /// dela sai; `leaks` e `extra`, o que as avarias juntam.
    pub fn expected(&self, extends: bool, feed: Feed, sizes: Sizes, more: Extra) -> Moving {
        let n = |key| size(sizes, key);
        let [front, back] = self.areas(sizes);
        let ([area, other], alone) = match extends {
            true => ([front, back], self.spring == Spring::Retracts),
            false => ([back, front], self.spring == Spring::Extends),
        };
        let leak = n(p::LEAKAGE) + more.leaks;
        let slow = if extends { 0.0 } else { n(o::RETURN_FRICTION) };
        let brake = n(o::VISCOUS_FRICTION) + slow + more.friction;
        let fixed = self.against(extends, sizes, more.at) + n(p::FRICTION_FORCE);
        let behind = |v: f64| {
            more.needle
                .map_or(0.0, |open| N * v * v.abs() / (open * open))
        };
        // As pressões com esta velocidade: a da mangueira, com este caudal, e a que as forças pedem.
        let bars = |v: f64, lpm: f64| {
            let out = if alone {
                0.0
            } else {
                feed.hose * lpm * lpm.abs()
            };
            let held = if alone {
                0.0
            } else {
                (out + behind(v)) * other * N
            };
            [(fixed + brake * v + held) / (area * N), out]
        };
        // O que sobra do que a bomba dá: enche a câmara e passa pelo êmbolo.
        let left = |v: f64| {
            let leaves = |out: f64| other * v * LPM * packed(out);
            if leak == 0.0 {
                let out = root([-1.0, 1000.0], |out| bars(v, leaves(out))[1] - out);
                let [into, out] = bars(v, leaves(out));
                return (
                    pumped(feed.lpm, into, feed.bar) - v * area * LPM * packed(into),
                    into,
                    out,
                );
            }
            // O que não enche a câmara passa: é isso que diz a diferença entre as duas pressões.
            let mut now = [0.0; 2];
            for _ in 0..50 {
                let passes = feed.lpm - v * area * LPM * packed(now[0]);
                now = bars(v, leaves(now[1]) + passes);
            }
            let passes = feed.lpm - v * area * LPM * packed(now[0]);
            let out = if alone { 0.0 } else { now[1] };
            (passes - leak * (now[0] - out), now[0], now[1])
        };
        let moves = root([0.0, 100.0], |v| left(v).0);
        if moves > 1e-9 {
            let (_, into, out) = left(moves);
            return Moving {
                speed: moves,
                into,
                out,
            };
        }
        // Preso, a bomba só dá o que passa pelo êmbolo.
        let lost = root([0.0, feed.lpm], |lpm| {
            let behind = if alone { 0.0 } else { feed.hose * lpm * lpm };
            let into = if leak > 0.0 {
                behind + lpm / leak
            } else {
                feed.bar
            };
            pumped(feed.lpm, into, feed.bar) - lpm
        });
        let out = if alone { 0.0 } else { feed.hose * lost * lost };
        Moving {
            speed: 0.0,
            into: if leak > 0.0 {
                out + lost / leak
            } else {
                feed.bar
            },
            out,
        }
    }

    pub fn bench(&self, extends: bool, feed: Feed, sizes: Sizes) -> Bench {
        let mut b = Bench::new(1);
        fluid(&mut b, self.class, PART, (300, 300));
        for (key, value) in self.picks {
            b.change(PART, Change::Param(key, value.to_string()));
        }
        for (key, value) in sizes {
            set(&mut b, PART, key, *value);
        }
        for (k, &way) in self.ways().iter().enumerate() {
            let end = match (way == "A") == extends {
                true => End::Pump(feed.lpm, feed.bar),
                false => End::Hose(feed.hose),
            };
            attach(&mut b, way, &format!("9Z{way}"), end, k as i32);
        }
        b
    }

    /// Em movimento, a velocidade e as pressões são as da conta.
    #[track_caller]
    pub fn moves(&self, extends: bool, feed: Feed, sizes: Sizes) {
        let mut b = self.bench(extends, feed, sizes);
        self.steady(&mut b, extends, feed, sizes, Extra::default());
    }

    #[track_caller]
    pub fn steady(&self, b: &mut Bench, extends: bool, feed: Feed, sizes: Sizes, more: Extra) {
        b.tick_ms = 10;
        b.run_ms(1000);
        let from = position(b);
        b.run_ms(200);
        let moved = (position(b) - from).abs();
        let expected = self.expected(
            extends,
            feed,
            sizes,
            Extra {
                at: from + (position(b) - from) / 2.0,
                ..more
            },
        );
        let what = format!("{} {:?} {extends} {sizes:?}", self.class, self.picks);
        let speed = moved * size(sizes, STROKE) / 1000.0 / 0.2;
        near(
            &format!("{what}: velocidade"),
            speed,
            expected.speed,
            expected.speed * 0.01 + 2e-4,
        );
        let [into, out] = if extends { ["A", "B"] } else { ["B", "A"] };
        let margin = |bar: f64| bar.abs() * 0.015 + 0.15;
        near(
            &format!("{what}: entrada"),
            b.oil_bar(PART, into),
            expected.into,
            margin(expected.into),
        );
        if self.ways().contains(&out) {
            near(
                &format!("{what}: saída"),
                b.oil_bar(PART, out),
                expected.out,
                margin(expected.out),
            );
        }
    }

    /// A pressão que o tira do lugar (bar): não sai com 3 % a menos, sai com o mesmo a mais.
    #[track_caller]
    pub fn starts_at(&self, extends: bool, sizes: Sizes) {
        let areas = self.areas(sizes);
        let area = areas[usize::from(!extends)];
        let dry = size(sizes, p::BREAKAWAY_FORCE).max(size(sizes, p::FRICTION_FORCE));
        // A posição de que parte conta-se do repouso, que é avançado se for a mola a avançá-lo.
        let from = size(sizes, PISTON_POSITION) / size(sizes, STROKE);
        let at = if self.spring == Spring::Extends {
            1.0 - from
        } else {
            from
        };
        let bar = (self.against(extends, sizes, at) + dry) / (area * N);
        for (side, moves) in [(-1.0, false), (1.0, true)] {
            // A bomba acaba na máxima dela, que nunca passa dos 400.
            if moves && bar > 380.0 {
                continue;
            }
            let feed = Feed {
                lpm: 20.0,
                bar: bar + side * (bar * 0.03 + 0.1),
                hose: 0.001,
            };
            let mut b = self.bench(extends, feed, sizes);
            b.tick_ms = 50;
            b.run_ms(1500);
            let moved = (position(&b) - at).abs() * size(sizes, STROKE);
            let what = format!("{} {:?} {extends} {sizes:?}", self.class, self.picks);
            assert_eq!(
                moved > 0.1,
                moves,
                "{what} com {} bar: {moved} mm",
                feed.bar
            );
        }
    }
}

/// O que não está nos ajustes de sempre.
#[derive(Clone, Copy, Default)]
pub struct Extra {
    pub at: f64,
    pub leaks: f64,
    pub friction: f64,
    pub needle: Option<f64>,
}

/// A parte do curso já feita, sem a arredondar.
pub fn position(b: &Bench) -> f64 {
    let id = b.id_of(PART).1 as u32;
    let fluids = &b.pages[0].doc.sim.fluids;
    let piston = fluids.pecas_oleo(id).find_map(|part| match part {
        PecaOleo::Atuador { pistao, .. } => Some(pistao.posicao),
        _ => None,
    });
    piston.unwrap()
}

/// A pressão a que uma limitadora de `opens` bar deixa passar este caudal, e abre toda em 1 bar.
pub fn relieved(opens: f64, lpm: f64, resistance: f64) -> f64 {
    root([0.0, 1000.0], |bar| {
        lpm - opening(bar - opens, 1.0) * (bar / resistance).sqrt()
    })
}
