//! O que se prova em qualquer direcional de óleo: os caminhos nos dois sentidos, a perda de pressão,
//! as forças, os tempos e as avarias.

use super::circuito::{links, matches, solved, spool, touch, By, Valve, ALL_JOINED, START};
use crate::comum::bancada::{near, Bench};
use crate::ensaio::{fluid, pipe, set, FORMATS, PART};
use rustsimu_core::editing::properties::Change;
use rustsimu_core::symbols::params::oil_supply::{PUMP_FLOW, RESISTANCE};
use rustsimu_core::symbols::params::{self, valves as v};

/// O tempo que se dá ao óleo para assentar (ms).
const SETTLE: u64 = 700;

impl Valve {
    /// Tudo o que a ficha pede.
    pub fn prove(&self) {
        self.paths();
        self.without_supply();
        self.resistance();
        self.forces();
        self.hand_on_the_coils();
        self.times();
        self.held();
        self.voltage();
        self.stuck();
        self.all_joined();
        self.settings_of_absent_controls();
    }

    #[track_caller]
    fn at(&self, what: &str, b: &Bench, position: usize) {
        assert_eq!(spool(b), position, "{} {what}", self.class);
    }

    /// Cada comando leva-a à sua posição, e ela volta. As pressões e o óleo são os da conta.
    fn cycle(&self, what: &str, b: &mut Bench, back: bool, resistance: f64) {
        let ends = self.ends(back);
        let check = |what: String, b: &Bench, position: usize| {
            let what = format!("{} {what}", self.class);
            assert_eq!(spool(b), position, "{what}");
            let expected = self.expected(&ends, position, resistance);
            matches(&what, b, &ends, &expected);
        };
        b.run_ms(SETTLE);
        check(format!("{what} em repouso"), b, self.rest());
        for side in self.sides() {
            self.drive(b, side, true);
            b.run_ms(SETTLE);
            check(format!("{what}, lado {side}"), b, self.target(side));
            self.drive(b, side, false);
            b.run_ms(SETTLE);
            check(format!("{what}, largado o {side}"), b, self.rest());
        }
    }

    fn paths(&self) {
        for back in [false, true] {
            let b = self.rig(back);
            for (format, tick) in FORMATS.into_iter().zip([10, 50, 100]) {
                let mut b = b.reopened(format);
                b.tick_ms = tick;
                let what = format!("({format}, {tick} ms, volta: {back})");
                self.cycle(&what, &mut b, back, START);
            }
        }
    }

    /// Sem óleo nada sai, mas a mão e o solenoide mudam-na na mesma.
    fn without_supply(&self) {
        let mut b = self.rig(false);
        for port in self.inlets.iter().filter(|p| !matches!(**p, "T")) {
            let pump = crate::circuito_oleo::end_of(port);
            let is_pump = |b: &mut Bench| {
                let item = b.doc(0).items.iter().find(|i| i.tag == pump);
                item.unwrap().qet_type.as_deref() == Some("HUNIS")
            };
            if is_pump(&mut b) {
                set(&mut b, &pump, PUMP_FLOW, 0.0);
            }
        }
        for side in self.sides() {
            self.drive(&mut b, side, true);
            b.run_ms(500);
            self.at("sem óleo", &b, self.target(side));
            for port in self.outlets {
                near("sem óleo", b.oil_bar(PART, port), 0.0, 0.1);
            }
            self.drive(&mut b, side, false);
            b.run_ms(500);
        }
    }

    fn resistance(&self) {
        for resistance in [1e-6, 5.0, 1000.0] {
            for back in [false, true] {
                let mut b = self.rig(back);
                b.tick_ms = 50;
                set(&mut b, PART, RESISTANCE, resistance);
                self.cycle(&format!("com {resistance}"), &mut b, back, resistance);
            }
        }
    }

    /// A chave da força do lado `side`.
    fn force_key(&self, side: usize) -> &'static str {
        match self.by[side] {
            Some(By::Coil) => v::SOLENOID_FORCE[side],
            _ => v::CONTACT_FORCE[side],
        }
    }

    /// A força que faz falta, logo abaixo e logo acima.
    fn forces(&self) {
        // (mola, atrito): nos valores iniciais, nos mínimos e nos máximos.
        let resistance = [
            (30.0, 20.0),
            (0.01, 0.01),
            (100.0, 20.0),
            (30.0, 100.0),
            (100.0, 100.0),
        ];
        for side in self.sides() {
            for (spring, friction) in resistance {
                let against = self.springs[1 - side];
                let needs = if against {
                    f64::max(spring, friction)
                } else {
                    friction
                };
                for (force, works) in [(needs, true), (needs * 0.99, false)] {
                    if force >= 0.01 {
                        self.pushed(side, spring, friction, force, works);
                    }
                }
            }
        }
        if self.springs == [true, true] {
            self.both_sides();
        }
    }

    fn pushed(&self, side: usize, spring: f64, friction: f64, force: f64, works: bool) {
        let mut b = self.rig(false);
        b.tick_ms = 50;
        set(&mut b, PART, v::SPRING_FORCE, spring);
        set(&mut b, PART, v::MIN_FORCE, friction);
        set(&mut b, PART, self.force_key(side), force);
        b.run_ms(300);
        self.drive(&mut b, side, true);
        b.run_ms(300);
        let what = format!("lado {side}, {force} N, mola {spring}, atrito {friction}");
        let there = match (works, self.by[side], side) {
            (true, ..) => self.target(side),
            // Foi primeiro à esquerda, e de lá já não sai.
            (false, Some(By::Notch), 1) => self.target(0),
            _ => self.rest(),
        };
        self.at(&what, &b, there);
        if self.by[side] == Some(By::Notch) {
            return;
        }
        self.drive(&mut b, side, false);
        b.run_ms(300);
        // A mola também tem de vencer o atrito.
        let after = if spring >= friction {
            self.rest()
        } else {
            there
        };
        self.at(&format!("{what}, largada"), &b, after);
    }

    /// Com os dois solenoides ligados conta a diferença, contra a mola e o atrito.
    fn both_sides(&self) {
        let last = self.positions.len() - 1;
        for (newtons, position) in [
            ([70.0, 70.0], 1),
            ([100.0, 69.0], 0),
            ([69.0, 100.0], last),
            ([99.0, 70.0], 1),
        ] {
            let mut b = self.rig(false);
            for (key, n) in v::SOLENOID_FORCE.into_iter().zip(newtons) {
                set(&mut b, PART, key, n);
            }
            self.drive(&mut b, 0, true);
            self.drive(&mut b, 1, true);
            b.run_ms(500);
            self.at(&format!("com {newtons:?} N"), &b, position);
        }
    }

    /// Uma eletroválvula também se muda à mão: numa de três posições, um lado de cada vez.
    fn hand_on_the_coils(&self) {
        if self.by[0] != Some(By::Coil) || self.class.starts_with("VALV") {
            return;
        }
        for (force, works) in [(100.0, true), (30.0, true), (29.9, false)] {
            let mut b = self.rig(false);
            b.tick_ms = 50;
            for key in v::CONTACT_FORCE {
                set(&mut b, PART, key, force);
            }
            b.run_ms(300);
            for side in self.sides() {
                b.press(PART);
                b.run_ms(300);
                let to = if works {
                    self.target(side)
                } else {
                    self.rest()
                };
                self.at(&format!("à mão com {force} N, vez {side}"), &b, to);
                b.release(PART);
                b.run_ms(300);
                self.at("largada", &b, self.rest());
            }
        }
    }

    /// Quanto demora a sair do repouso e a voltar, desde que se dá a ordem.
    fn times(&self) {
        for (go, back) in [(0.02, 0.03), (1e-4, 10.0), (10.0, 1e-4)] {
            for side in self.sides() {
                let mut b = self.rig(false);
                set(&mut b, PART, v::SWITCH_TIME, go);
                set(&mut b, PART, v::RETURN_TIME, back);
                b.tick_ms = 50;
                b.run_ms(500);
                self.drive(&mut b, side, true);
                self.takes("a sair", &mut b, self.target(side), go);
                self.drive(&mut b, side, false);
                self.takes("a voltar", &mut b, self.rest(), back);
            }
        }
    }

    #[track_caller]
    fn takes(&self, what: &str, b: &mut Bench, position: usize, seconds: f64) {
        // O toque numa alavanca de entalhes já gastou um passo.
        let spent = if self.by[0] == Some(By::Notch) {
            b.tick_ms as f64 / 1000.0
        } else {
            0.0
        };
        if spool(b) != position {
            b.tick_ms = if seconds > 1.0 { 50 } else { 2 };
            let ticks = (1..1000).find(|_| {
                b.run(1);
                spool(b) == position
            });
            let measured = ticks.map_or(f64::INFINITY, |n| (n * b.tick_ms) as f64 / 1000.0);
            let margin = 0.006 + 2.0 * b.tick_ms as f64 / 1000.0 + spent;
            near(&format!("{} {what}", self.class), measured, seconds, margin);
        } else {
            assert!(seconds <= spent, "{} {what} num só passo", self.class);
        }
        b.tick_ms = 50;
        b.run_ms(200);
    }

    /// Mantida à força numa posição, fica nela contra os comandos.
    fn held(&self) {
        let ends = self.ends(false);
        for held in 0..=4usize {
            let mut b = self.rig(false);
            set(&mut b, PART, v::HELD_POSITION, held as f64);
            let inside = (1..=self.positions.len()).contains(&held);
            let position = if inside { held - 1 } else { self.rest() };
            b.run_ms(SETTLE);
            self.at(&format!("mantida em {held}"), &b, position);
            matches(
                self.class,
                &b,
                &ends,
                &self.expected(&ends, position, START),
            );
            for side in self.sides().into_iter().filter(|_| inside) {
                self.drive(&mut b, side, true);
                b.run_ms(300);
                self.at("mantida e atuada", &b, position);
                self.drive(&mut b, side, false);
            }
        }
    }

    /// A bobina tem 24 V: chega para as que pedem até isso.
    fn voltage(&self) {
        for side in self.sides() {
            if self.by[side] != Some(By::Coil) {
                continue;
            }
            for (volts, works) in [(0.1, true), (24.0, true), (24.5, false), (300.0, false)] {
                let mut b = self.rig(false).reopened("toml");
                set(&mut b, PART, v::MIN_VOLTAGE, volts);
                self.drive(&mut b, side, true);
                b.run_ms(300);
                let to = if works {
                    self.target(side)
                } else {
                    self.rest()
                };
                self.at(&format!("com {volts} V de 24"), &b, to);
            }
        }
    }

    fn stuck(&self) {
        for side in self.sides() {
            let mut b = self.rig(false);
            b.change(PART, Change::Fault(v::STUCK, true));
            b.run_ms(300);
            self.drive(&mut b, side, true);
            b.run_ms(300);
            self.at("presa em repouso", &b, self.rest());
            b.change(PART, Change::Fault(v::STUCK, false));
            b.run_ms(300);
            self.at("solta", &b, self.target(side));
            b.change(PART, Change::Fault(v::STUCK, true));
            self.drive(&mut b, side, false);
            b.run_ms(300);
            self.at("presa atuada", &b, self.target(side));
        }
    }

    /// A avaria só se nota na segunda posição: as outras ficam como eram.
    fn all_joined(&self) {
        let part = params::of_part(self.class).expect("tem ajustes");
        let four = self.outlets == ["A", "B"];
        assert_eq!(part.fault(v::SECOND_OPEN).is_some(), four, "{}", self.class);
        if !four {
            return;
        }
        for back in [false, true] {
            let ends = self.ends(back);
            let mut b = self.rig(back);
            for resistance in [START, 5.0] {
                set(&mut b, PART, RESISTANCE, resistance);
                for position in 0..self.positions.len() {
                    set(&mut b, PART, v::HELD_POSITION, (position + 1) as f64);
                    for broken in [true, false] {
                        b.change(PART, Change::Fault(v::SECOND_OPEN, broken));
                        b.run_ms(SETTLE);
                        let expected = match position {
                            1 if broken => solved(&ends, ALL_JOINED, resistance),
                            _ => self.expected(&ends, position, resistance),
                        };
                        let what = format!("{} avariada: {broken}, em {position}", self.class);
                        matches(&what, &b, &ends, &expected);
                    }
                }
            }
        }
    }

    /// A ficha é a mesma para todas: um ajuste de um comando que esta não tem não muda nada.
    fn settings_of_absent_controls(&self) {
        let part = params::of_part(self.class).expect("tem ajustes");
        let mut used = vec![
            v::HELD_POSITION,
            RESISTANCE,
            v::SWITCH_TIME,
            v::RETURN_TIME,
            v::MIN_FORCE,
        ];
        if self.springs != [false; 2] {
            used.push(v::SPRING_FORCE);
        }
        if self.coils() > 0 {
            used.push(v::MIN_VOLTAGE);
        }
        used.extend(self.sides().into_iter().map(|s| self.force_key(s)));
        for largest in [false, true] {
            let mut b = self.rig(false);
            for param in part.params.iter().filter(|p| !used.contains(&p.key)) {
                let params::Kind::Number { min, max, .. } = param.kind else {
                    continue;
                };
                set(&mut b, PART, param.key, if largest { max } else { min });
            }
            b.tick_ms = 50;
            self.cycle("com os outros ajustes nos extremos", &mut b, false, START);
        }
    }

    /// Atuada enquanto a haste de um cilindro lhe toca, em qualquer das pontas do curso.
    pub fn follows_the_rod(&self) {
        for end in [0, 1] {
            let b = self.with_cylinder(end);
            for (format, tick) in FORMATS.into_iter().zip([10, 40, 100]) {
                let mut b = b.reopened(format);
                b.tick_ms = tick;
                b.run_ms(1500);
                for out in [false, true, false] {
                    b.switch("0S4", out);
                    b.run_ms(1500);
                    assert_eq!(b.position("1A1"), f64::from(u8::from(out)));
                    let to = if out == (end == 1) { 0 } else { 1 };
                    self.at(&format!("na ponta {end}, a avançar {out}"), &b, to);
                }
            }
            let mut b = self.with_cylinder(end);
            b.tick_ms = 10;
            b.run_ms(1500);
            b.switch("0S4", true);
            b.run_until("a meio", 1000, |b| b.position("1A1") > 0.5);
            self.at("a meio do curso", &b, 1);
            // Uma came fraca não vence a mola.
            set(&mut b, PART, v::CONTACT_FORCE[0], 29.9);
            for out in [true, false] {
                b.switch("0S4", out);
                b.run_ms(1500);
                self.at("com 29,9 N", &b, 1);
            }
        }
    }

    /// A válvula com um cilindro de ar que lhe toca numa das pontas do curso.
    fn with_cylinder(&self, end: usize) -> Bench {
        let mut b = self.rig(false);
        fluid(&mut b, "PPE1", "0Z4", (1290, 480));
        fluid(&mut b, "PVWM8", "0S4", (1290, 390));
        fluid(&mut b, "PAL2", "1A1", (1290, 240));
        pipe(&mut b, ("0Z4", "1"), ("0S4", "1"), 420);
        pipe(&mut b, ("0S4", "4"), ("1A1", "1"), 330);
        pipe(&mut b, ("0S4", "2"), ("1A1", "2"), 336);
        let mut to = [""; 2];
        to[end] = PART;
        links(&mut b, "1A1", to);
        b
    }
}

/// Cada toque numa alavanca de entalhes leva-a à posição seguinte, a ir e a voltar.
#[test]
fn a_alavanca_passa_por_todas_as_posicoes() {
    let order = [0, 1, 2, 1, 0, 1, 2];
    for class in ["HM43F", "HM43LI"] {
        let mut b = Bench::new(1);
        fluid(&mut b, class, PART, (300, 300));
        b.run_ms(200);
        assert_eq!(spool(&b), 1, "começa no centro");
        for position in order {
            touch(&mut b);
            b.run_ms(100);
            assert_eq!(spool(&b), position, "{class}");
        }
    }
}
