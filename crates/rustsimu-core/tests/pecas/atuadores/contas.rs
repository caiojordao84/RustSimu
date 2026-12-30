//! O que há em cada cilindro, a conta à parte dele, e como se monta e se mede.

use std::f64::consts::PI;

use crate::comum::bancada::{near, Bench};
use crate::ensaio::{rig, set, End, PART};
use crate::movimento::{Needle, Slide};
use rustsimu_core::editing::properties::Change;
use rustsimu_core::symbols::params::actuators as p;
use rustsimu_core::symbols::params::air::{PISTON_POSITION, STROKE};
use End::{Air, Empty};

/// O que há num cilindro.
#[derive(Clone, Copy)]
pub struct Kind {
    pub class: &'static str,
    /// Os ajustes que escolhem a construção do configurável.
    pub picks: &'static [(&'static str, &'static str)],
    pub pistons: f64,
    /// Se a haste ocupa o lado de trás e o da frente.
    pub rods: [bool; 2],
    pub ways: &'static [&'static str],
    /// `Some(true)` com a agulha regulável, `Some(false)` com o amortecimento fixo.
    pub cushion: Option<bool>,
}

pub const BOTH: &[&str] = &["1", "2"];

pub const fn double(class: &'static str, pistons: f64, rods: [bool; 2]) -> Kind {
    Kind {
        class,
        picks: &[],
        pistons,
        rods,
        ways: BOTH,
        cushion: None,
    }
}

pub const fn cushioned(kind: Kind) -> Kind {
    Kind {
        cushion: Some(true),
        ..kind
    }
}

pub const PAL2: Kind = cushioned(double("PAL2", 1.0, [false, true]));

/// Os números de um ensaio; os que faltam são os iniciais da ficha.
pub type Sizes<'a> = &'a [(&'static str, f64)];

pub fn size(sizes: Sizes, key: &str) -> f64 {
    let found = sizes.iter().rev().find(|(k, _)| *k == key);
    let first = match key {
        p::BORE => 20.0,
        p::ROD_DIAMETER => 8.0,
        STROKE => 200.0,
        p::REFERENCE_PRESSURE => 6.0,
        p::REFERENCE_SPEED => 1.0,
        p::FRICTION_FORCE => 120.0,
        p::BREAKAWAY_FORCE => 12.0,
        p::MASS => 0.3,
        _ => 0.0,
    };
    found.map_or(first, |(_, v)| *v)
}

impl Kind {
    /// A área de cada lado, em m².
    pub fn areas(&self, sizes: Sizes) -> [f64; 2] {
        let bore = size(sizes, p::BORE) / 1000.0;
        let rod = (size(sizes, p::ROD_DIAMETER) / 1000.0).min(bore);
        self.rods.map(|has| {
            let hole = if has { rod * rod } else { 0.0 };
            self.pistons * PI / 4.0 * (bore * bore - hole)
        })
    }

    pub fn weight(&self, sizes: Sizes) -> f64 {
        size(sizes, p::MASS) * 9.81 * size(sizes, p::MOUNTING_ANGLE).to_radians().sin()
    }

    pub fn bench(&self, way: &str, kpa: f64, sizes: Sizes) -> Bench {
        let end = |w: &&'static str| (*w, if *w == way { Air(kpa) } else { Empty });
        let ends: Vec<_> = self.ways.iter().map(end).collect();
        let mut b = rig(self.class, &ends);
        for (key, value) in self.picks {
            b.change(PART, Change::Param(key, value.to_string()));
        }
        for (key, value) in sizes {
            set(&mut b, PART, key, *value);
        }
        b
    }

    /// A pressão que vence as forças para sair do sítio, em kPa: não sai com 2 % e meio kPa a menos,
    /// sai com o mesmo a mais.
    #[track_caller]
    pub fn starts_at(&self, way: &str, expected: f64, sizes: Sizes) {
        for (side, moves) in [(-1.0, false), (1.0, true)] {
            let kpa = expected + side * (expected * 0.02 + 0.5);
            let mut b = self.bench(way, kpa.max(0.0), sizes);
            b.run_ms(100);
            let start = b.position(PART);
            b.tick_ms = 50;
            b.run_ms(4000);
            let what = format!(
                "{} {:?} {way} {sizes:?} com {kpa} kPa",
                self.class, self.picks
            );
            assert_eq!((b.position(PART) - start).abs() > 0.004, moves, "{what}");
        }
    }

    /// A soma das forças que se opõem ao avanço (ou ao recuo), sobre a área que as vence.
    #[track_caller]
    pub fn balance(&self, way: &str, sizes: Sizes) {
        let [front, back] = self.areas(sizes);
        let dry = size(sizes, p::BREAKAWAY_FORCE);
        let (force, area) = match way {
            "1" => (dry + self.weight(sizes), front),
            _ => (dry - self.weight(sizes), back),
        };
        self.starts_at(way, force / area / 1000.0, sizes);
    }

    /// Os segundos entre duas partes do curso, a partir do repouso no princípio dele. `extra` é o
    /// atrito a mais; o amortecimento conta se os números disserem o comprimento dele.
    pub fn expected(&self, way: &str, kpa: f64, sizes: Sizes, extra: f64, part: [f64; 2]) -> f64 {
        let areas = self.areas(sizes);
        let get = |key| size(sizes, key);
        let speed = get(p::REFERENCE_SPEED);
        let friction = get(p::FRICTION_FORCE);
        let dry = get(p::BREAKAWAY_FORCE);
        let reference = get(p::REFERENCE_PRESSURE) * 1e5 * areas[0].max(areas[1]);
        let rest = (reference - dry - friction).max(0.0);
        let ([area, back], sign) = match way {
            "1" => (areas, 1.0),
            _ => ([areas[1], areas[0]], -1.0),
        };
        let length = get(p::CUSHION_LENGTH) / 1000.0;
        let opening = get(p::CUSHION_OPENING) / 100.0;
        let slide = Slide {
            push: &|_| kpa * 1000.0 * area - dry - sign * self.weight(sizes),
            back,
            brake: [friction / speed + extra, rest / (speed * speed)],
            mass: get(p::MASS),
            stroke: get(STROKE) / 1000.0,
            needle: (length > 0.0).then_some(Needle {
                speed: opening * speed,
                length,
            }),
        };
        slide.seconds(part)
    }

    /// O tempo entre duas partes do curso, contra a conta.
    #[track_caller]
    pub fn timed(&self, way: &str, kpa: f64, sizes: Sizes, part: [f64; 2]) {
        let expected = self.expected(way, kpa, sizes, 0.0, part);
        let mut b = self.bench(way, kpa, sizes);
        near(
            &format!("{} {way} {kpa} kPa {sizes:?}", self.class),
            crosses(&mut b, way, part),
            expected,
            expected * 0.03 + 0.012,
        );
    }
}

/// Os segundos entre duas partes do curso, a contar do lado de que parte.
#[track_caller]
pub fn crosses(b: &mut Bench, way: &str, [from, to]: [f64; 2]) -> f64 {
    b.tick_ms = 10;
    b.run(1);
    let back = way == "2";
    let id = b.id_of(PART).1 as u32;
    let mut at = |goal: f64| {
        (1..3000)
            .find(|_| {
                // A exata: a que se mostra vem truncada ao milésimo.
                let x = b.pages[0].doc.sim.fluids.posicoes[&(id, 0)];
                let done = if back { 1.0 - x } else { x } >= goal;
                if !done {
                    b.run(1);
                }
                done
            })
            .unwrap_or_else(|| panic!("não chega a {goal}"))
    };
    let _ = at(from);
    f64::from(at(to) - 1) / 100.0
}

pub const MIDDLE: [f64; 2] = [0.25, 0.75];

/// O curso onde o recuo começa: avançado.
pub fn out(stroke: f64) -> [(&'static str, f64); 2] {
    [(STROKE, stroke), (PISTON_POSITION, stroke)]
}
