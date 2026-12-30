//! O que se prova em qualquer direcional: os caminhos, as forças, os tempos, o caudal e as
//! avarias.

use super::circuito::{fluid, pilot_source, pipe, set, spool, supply, tank, By, Valve, SOURCE, V};
use crate::comum::bancada::{near, Bench};
use rustsimu_core::editing::properties::Change;
use rustsimu_core::symbols::params::valves as v;
use rustsimu_core::symbols::params::{
    self,
    air::{NOMINAL_FLOW, VOLUME},
};

const FORMATS: [&str; 3] = ["toml", "json", "qet"];
/// kPa sobre um cm², em N.
const N_PER_KPA_CM2: f64 = 0.1;

impl Valve {
    /// Tudo o que a ficha pede.
    pub fn prove(&self) {
        self.paths();
        self.without_supply();
        self.exhausts();
        self.forces();
        self.opposite_sides();
        self.times();
        self.held();
        self.voltage();
        self.flow();
        self.stuck();
        self.leak();
        self.pressurised_centre();
        self.settings_of_absent_controls();
    }

    fn has(&self, key: &str) -> bool {
        params::of_part(self.class).is_some_and(|p| p.param(key).is_some())
    }

    fn has_fault(&self, key: &str) -> bool {
        let part = params::of_part(self.class);
        part.is_some_and(|p| p.faults.iter().any(|f| f.key == key))
    }

    #[track_caller]
    fn at(&self, what: &str, b: &Bench, position: usize) {
        assert_eq!(spool(b), position, "{} {what}", self.class);
    }

    /// As saídas têm o ar que a posição lhes dá, e as outras descarregaram.
    #[track_caller]
    fn outlets_at(&self, what: &str, b: &Bench, position: usize) {
        self.at(what, b, position);
        let (fed, vented) = self.positions[position];
        for (outlets, kpa) in [(fed, 600.0), (vented, 0.0)] {
            for outlet in outlets {
                let what = format!("{} {what}, via {outlet}", self.class);
                near(&what, b.kpa_in(&tank(outlet)), kpa, 2.0);
            }
        }
    }

    /// Cada comando leva-a à sua posição; ao sair, a mola trá-la de volta ou ela fica.
    fn cycle(&self, what: &str, b: &mut Bench) {
        const MS: u64 = 1800;
        b.run_ms(MS);
        self.outlets_at(&format!("{what} em repouso"), b, self.rest());
        for side in self.sides() {
            self.drive(b, side, true);
            b.run_ms(MS);
            let there = self.target(side);
            self.outlets_at(&format!("{what} atuada pelo lado {side}"), b, there);
            if self.by[side] == Some(By::Lever) {
                self.drive(b, side, false);
                b.run_ms(MS);
                self.outlets_at(&format!("{what} de volta"), b, self.rest());
                continue;
            }
            self.drive(b, side, false);
            b.run_ms(MS);
            let stays = self.springs == [false; 2];
            let after = if stays { there } else { self.rest() };
            self.outlets_at(&format!("{what} largada do lado {side}"), b, after);
        }
    }

    fn paths(&self) {
        let b = self.rig();
        for (format, tick) in FORMATS.into_iter().zip([10, 40, 100]) {
            let mut b = b.reopened(format);
            b.tick_ms = tick;
            self.cycle(&format!("({format}, {tick} ms)"), &mut b);
        }
    }

    /// Sem ar na via 1 nada sai; uma servopilotada também não comuta.
    fn without_supply(&self) {
        let mut b = self.rig();
        supply(&mut b, SOURCE, 0.0);
        b.run_ms(500);
        let side = self.sides()[0];
        self.drive(&mut b, side, true);
        b.run_ms(1000);
        let moves = self.servo != Some("1");
        let expected = if moves {
            self.target(side)
        } else {
            self.rest()
        };
        self.at("sem alimentação", &b, expected);
        for outlet in self.outlets() {
            near("sem alimentação", b.kpa_in(&tank(outlet)), 0.0, 0.0);
        }
    }

    /// Com um reservatório fechado no escape, o ar da saída reparte-se pelos dois.
    fn exhausts(&self) {
        for &(outlet, exhaust) in self.exhausts {
            let mut b = self.rig();
            fluid(&mut b, "ADEP1", "0Z6", (540, 420));
            pipe(&mut b, (V, exhaust), ("0Z6", "1"), 360);
            set(&mut b, "0Z6", VOLUME, 0.1);
            let feeds = |p: usize| self.positions[p].0.contains(&outlet);
            let vents = |p: usize| self.positions[p].1.contains(&outlet);
            let away = |to: &dyn Fn(usize) -> bool| {
                let mut sides = self.sides().into_iter();
                sides.find(|&s| self.target(s) != self.rest() && to(self.target(s)))
            };
            b.run_ms(1800);
            let what = format!("{} {outlet} por {exhaust}", self.class);
            let mut already = 0.0;
            // Enche-se a saída e muda-se para onde ela descarrega.
            if feeds(self.rest()) {
                self.drive(&mut b, away(&vents).expect("descarrega"), true);
            } else {
                let side = away(&feeds).expect("enche");
                self.drive(&mut b, side, true);
                b.run_ms(1800);
                near(&what, b.kpa_in(&tank(outlet)), 600.0, 2.0);
                // Com um só escape, a outra saída já lá deixou ar.
                already = b.kpa_in("0Z6");
                self.drive(&mut b, side, false);
                if spool(&b) == self.target(side) && self.springs == [false; 2] {
                    let other = 1 - side;
                    if self.by[other].is_some() {
                        self.drive(&mut b, other, true);
                    }
                }
                if self.positions.len() == 3 {
                    self.drive(&mut b, 1 - side, true);
                }
            }
            b.run_ms(1800);
            let shared = (600.0 + already) / 2.0;
            near(&what, b.kpa_in(&tank(outlet)), shared, 3.0);
            near(&what, b.kpa_in("0Z6"), shared, 3.0);
        }
    }

    /// Onde fica depois de atuar um lado, e depois de o largar.
    fn moved(&self, b: &mut Bench, side: usize) -> (usize, usize) {
        b.tick_ms = 50;
        // Parte sempre da ponta contrária.
        let from = self.positions.len() - 1 - self.target(side);
        if self.springs == [false; 2] {
            set(b, V, v::HELD_POSITION, (from + 1) as f64);
            b.run_ms(300);
            set(b, V, v::HELD_POSITION, 0.0);
        }
        b.run_ms(300);
        self.drive(b, side, true);
        b.run_ms(300);
        let there = spool(b);
        self.drive(b, side, false);
        b.run_ms(300);
        (there, spool(b))
    }

    /// Cada força e cada área, logo abaixo e logo acima do que faz falta.
    fn forces(&self) {
        if !self.has(v::MIN_FORCE) {
            return;
        }
        // (mola, força mínima): nos valores iniciais, nos mínimos e nos máximos.
        let resistance = [
            (20.0, 15.0),
            (0.01, 0.01),
            (100.0, 15.0),
            (20.0, 100.0),
            (100.0, 100.0),
        ];
        for side in self.sides() {
            for (spring, friction) in resistance {
                self.resists(side, spring, friction);
            }
            if self.servo.is_some() {
                self.pilot_stage(side);
            }
            if self.by[side] == Some(By::Lever) {
                self.lever_back();
            }
        }
    }

    /// A alavanca também precisa de força para a trazer de volta.
    fn lever_back(&self) {
        for (force, works) in [(15.0, true), (14.9, false), (0.01, false)] {
            let mut b = self.rig();
            set(&mut b, V, v::CONTACT_FORCE[1], force);
            b.run_ms(500);
            self.drive(&mut b, 0, true);
            b.run_ms(500);
            self.drive(&mut b, 0, false);
            b.run_ms(500);
            let what = format!("{} de volta com {force} N", self.class);
            assert_eq!(spool(&b) == self.rest(), works, "{what}");
        }
    }

    fn resists(&self, side: usize, spring: f64, friction: f64) {
        let by = self.by[side].unwrap();
        let needs = if self.against_spring(side) {
            friction.max(spring)
        } else {
            friction
        };
        // A mola também tem de vencer o atrito para a trazer de volta.
        let returns = self.springs != [false; 2] && spring >= friction;
        // O ajuste, o valor dele, a pressão da fonte e se chega para a mover.
        let mut cases: Vec<(&str, f64, Option<f64>, bool)> = Vec::new();
        let area = match by {
            _ if self.servo.is_some() => Some(v::SPOOL_AREA[side]),
            By::Pilot(_) => Some(v::PILOT_AREA[side]),
            _ => None,
        };
        match area {
            None => {
                let key = match by {
                    By::Coil => v::SOLENOID_FORCE[side],
                    _ => v::CONTACT_FORCE[side],
                };
                cases.push((key, needs, None, true));
                if needs > 0.02 {
                    cases.push((key, needs * 0.99, None, false));
                }
            }
            Some(key) => {
                let start = if self.servo.is_some() { 1.0 } else { 1.3 };
                for cm2 in [0.01, start, 100.0] {
                    let kpa = needs / (cm2 * N_PER_KPA_CM2);
                    // O que cabe nos 20 bar da fonte e se lê sem os arredondamentos.
                    for (kpa, works) in [(kpa * 1.05, true), (kpa * 0.95, false)] {
                        if (2.0..=2000.0).contains(&kpa) {
                            cases.push((key, cm2, Some(kpa), works));
                        }
                    }
                }
            }
        }
        for (key, value, kpa, works) in cases {
            let mut b = self.rig();
            set(&mut b, V, v::SPRING_FORCE, spring);
            set(&mut b, V, v::MIN_FORCE, friction);
            set(&mut b, V, key, value);
            if let Some(kpa) = kpa {
                let source = match self.servo {
                    Some("1") => SOURCE,
                    Some(_) => "0Z9",
                    None => pilot_source(side),
                };
                supply(&mut b, source, kpa);
            }
            let (there, after) = self.moved(&mut b, side);
            let what = format!(
                "{key} {value} a {kpa:?} kPa, mola {spring}, atrito {friction}, lado {side}"
            );
            let start = match self.springs {
                [false, false] => self.positions.len() - 1 - self.target(side),
                _ => self.rest(),
            };
            let target = if works { self.target(side) } else { start };
            assert_eq!(there, target, "{} {what}", self.class);
            let after_wanted = if returns { self.rest() } else { target };
            if by != By::Lever {
                assert_eq!(after, after_wanted, "{} {what}, largada", self.class);
            }
        }
    }

    /// A força do solenoide (ou do piloto) só tem de abrir a servopilotagem.
    fn pilot_stage(&self, side: usize) {
        if self.by[side] != Some(By::Coil) {
            return;
        }
        for needs in [0.01, 15.0, 70.0, 100.0] {
            for (force, works) in [(needs, true), (needs * 0.99, false)] {
                if force < 0.01 {
                    continue;
                }
                let mut b = self.rig();
                set(&mut b, V, v::MIN_PILOT_FORCE, needs);
                set(&mut b, V, v::SOLENOID_FORCE[side], force);
                let (there, _) = self.moved(&mut b, side);
                let what = format!("{} solenoide com {force} N de {needs}", self.class);
                assert_eq!(there == self.target(side), works, "{what}");
            }
        }
        // A mão abre a mesma servopilotagem.
        for (force, works) in [(100.0, true), (15.0, true), (14.9, false), (0.01, false)] {
            let mut b = self.rig();
            for key in v::CONTACT_FORCE {
                set(&mut b, V, key, force);
            }
            b.run_ms(500);
            b.press(V);
            b.run_ms(500);
            let moved = spool(&b) != self.rest();
            assert_eq!(moved, works, "{} à mão com {force} N", self.class);
        }
    }

    /// Com os dois lados atuados conta a diferença; iguais, nenhum vence.
    fn opposite_sides(&self) {
        let ([Some(a), Some(_)], true) = (self.by, self.has(v::MIN_FORCE)) else {
            return;
        };
        // Sem servopilotagem são os solenoides que empurram: 40 N por cada «cm²» da tabela.
        let (keys, scale) = match a {
            By::Coil if self.servo.is_none() => (v::SOLENOID_FORCE, 40.0),
            By::Coil => (v::SPOOL_AREA, 1.0),
            By::Pilot(_) => (v::PILOT_AREA, 1.0),
            _ => return,
        };
        let last = self.positions.len() - 1;
        let rest = self.rest();
        for (areas, position) in [
            ([1.0, 1.0], rest),
            ([2.0, 1.0], 0),
            ([1.0, 2.0], last),
            // Uma diferença de 6 N não vence o atrito.
            ([1.1, 1.0], rest),
        ] {
            let mut b = self.rig();
            for (key, area) in keys.into_iter().zip(areas) {
                set(&mut b, V, key, area * scale);
            }
            b.tick_ms = 10;
            b.run_ms(500);
            self.drive(&mut b, 0, true);
            self.drive(&mut b, 1, true);
            b.run_ms(1000);
            self.at(&format!("com {areas:?} cm²"), &b, position);
        }
    }

    /// Quanto demora a sair do repouso e a voltar, desde que se dá a ordem.
    fn times(&self) {
        let start = if self.has(v::MIN_FORCE) {
            [0.02, 0.03]
        } else {
            [0.012, 0.038]
        };
        for (go, back) in [(start[0], start[1]), (1e-4, 10.0), (10.0, 1e-4)] {
            let mut b = self.rig();
            if [go, back] != start {
                set(&mut b, V, v::SWITCH_TIME, go);
                set(&mut b, V, v::RETURN_TIME, back);
            }
            b.run_ms(1000);
            let side = self.sides()[0];
            self.drive(&mut b, side, true);
            self.takes("a sair", &mut b, self.target(side), go);
            match self.by[1 - side] {
                Some(_) if self.springs == [false; 2] => {
                    self.drive(&mut b, side, false);
                    b.run_ms(200);
                    self.drive(&mut b, 1 - side, true);
                }
                _ => self.drive(&mut b, side, false),
            }
            self.takes("a voltar", &mut b, self.rest(), back);
        }
    }

    #[track_caller]
    fn takes(&self, what: &str, b: &mut Bench, position: usize, seconds: f64) {
        b.tick_ms = if seconds > 1.0 { 50 } else { 2 };
        let ticks = (1..1000).find(|_| {
            b.run(1);
            spool(b) == position
        });
        let measured = ticks.map_or(f64::INFINITY, |n| (n * b.tick_ms) as f64 / 1000.0);
        // Um passo para a ordem chegar e outro para a ler; um piloto tem de encher o tubo.
        let margin = 0.006 + 2.0 * b.tick_ms as f64 / 1000.0;
        near(&format!("{} {what}", self.class), measured, seconds, margin);
        b.tick_ms = 50;
        b.run_ms(200);
    }

    /// Mantida à força numa posição, fica nela mesmo sem ar e contra os comandos.
    fn held(&self) {
        if !self.has(v::HELD_POSITION) {
            return;
        }
        for held in 0..=4 {
            let mut b = self.rig();
            set(&mut b, V, v::HELD_POSITION, f64::from(held));
            let position = match held as usize {
                n if n > 0 && n <= self.positions.len() => n - 1,
                _ => self.rest(),
            };
            b.run_ms(1800);
            self.outlets_at(&format!("mantida em {held}"), &b, position);
            if held == 0 || held as usize > self.positions.len() {
                continue;
            }
            for side in self.sides() {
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
            for (volts, works) in [
                (0.1, true),
                (20.0, true),
                (24.0, true),
                (24.5, false),
                (300.0, false),
            ] {
                let mut b = self.rig().reopened("toml");
                set(&mut b, V, v::MIN_VOLTAGE, volts);
                b.run_ms(500);
                self.drive(&mut b, side, true);
                b.run_ms(500);
                let moved = spool(&b) == self.target(side) && self.target(side) != self.rest();
                if self.target(side) != self.rest() {
                    assert_eq!(moved, works, "{} com {volts} V de 24", self.class);
                }
            }
        }
    }

    /// O tempo que uma saída demora a encher e a esvaziar, desde que a válvula muda.
    fn flow(&self) {
        // (caudal, litros, enche até, tempo, esvazia até, tempo)
        let table = [
            (0.1, 0.001, 50.0, 1.996, None),
            (60.0, 0.1, 500.0, 0.3737, Some((100.0, 0.5870))),
            (5000.0, 20.0, 500.0, 1.2492, Some((100.0, 1.7042))),
            (550.0, 1.0, 500.0, 0.3757, Some((100.0, 0.5904))),
        ];
        let start = if self.has(v::MIN_FORCE) { 60.0 } else { 550.0 };
        // A saída que ganha ar quando a válvula sai do repouso, ou a que o perde.
        let side = self.sides()[0];
        let (rest, there) = (
            self.positions[self.rest()],
            self.positions[self.target(side)],
        );
        let opens = there.0.iter().find(|o| !rest.0.contains(o));
        let outlet = opens.or(there.1.first()).expect("uma saída que muda");
        let tank = tank(outlet);
        for (flow, litres, up, fills, down) in table {
            let mut b = self.rig();
            if flow != start {
                set(&mut b, V, NOMINAL_FLOW, flow);
            }
            set(&mut b, &tank, VOLUME, litres);
            // A servopilotagem não pode falhar enquanto a via 1 está quase vazia.
            if self.servo == Some("1") {
                for key in v::SPOOL_AREA {
                    set(&mut b, V, key, 100.0);
                }
            }
            b.tick_ms = 10;
            let filling = format!("{flow} l/min a encher");
            let emptying = format!("{flow} l/min a esvaziar");
            if opens.is_none() {
                let Some((down, empties)) = down else {
                    self.reaches(&filling, &mut b, &tank, up, fills);
                    continue;
                };
                b.run_ms(4000);
                self.drive(&mut b, side, true);
                self.reaches(&emptying, &mut b, &tank, down, empties);
                b.run_ms(3000);
                self.drive(&mut b, side, false);
                self.reaches(&filling, &mut b, &tank, up, fills);
                continue;
            }
            b.run_ms(1000);
            self.drive(&mut b, side, true);
            self.reaches(&filling, &mut b, &tank, up, fills);
            let vents = self.positions.iter().any(|p| p.1.contains(outlet));
            let Some((down, empties)) = down.filter(|_| vents) else {
                continue;
            };
            b.run_ms(4000);
            self.drive(&mut b, side, false);
            if self.by[1 - side].is_some() {
                self.drive(&mut b, 1 - side, true);
            }
            self.reaches(&emptying, &mut b, &tank, down, empties);
        }
    }

    #[track_caller]
    fn reaches(&self, what: &str, b: &mut Bench, tank: &str, kpa: f64, seconds: f64) {
        let above = |b: &Bench| b.kpa_in(tank) >= kpa;
        let before = above(b);
        let ticks = (1..2000).find(|_| {
            b.run(1);
            above(b) != before
        });
        let measured = ticks.map_or(f64::INFINITY, |n| (n * b.tick_ms) as f64 / 1000.0);
        // O carretel demora 12 a 38 ms a mudar.
        let what = format!("{} {what}", self.class);
        near(&what, measured, seconds + 0.025, seconds * 0.02 + 0.025);
    }

    fn stuck(&self) {
        if !self.has_fault(v::STUCK) {
            return;
        }
        let side = self.sides()[0];
        let mut b = self.rig();
        b.change(V, Change::Fault(v::STUCK, true));
        b.run_ms(500);
        self.drive(&mut b, side, true);
        b.run_ms(500);
        self.at("presa em repouso", &b, self.rest());
        b.change(V, Change::Fault(v::STUCK, false));
        b.run_ms(500);
        self.at("solta", &b, self.target(side));
        b.change(V, Change::Fault(v::STUCK, true));
        self.drive(&mut b, side, false);
        b.run_ms(500);
        self.at("presa atuada", &b, self.target(side));
    }

    /// O ar que foge da 1 para a 3 com a saída livre: o caudal é sónico, e só depende da pressão
    /// à entrada.
    fn leak(&self) {
        if !self.has_fault(v::LEAK) {
            return;
        }
        // 0,2360 l/min por cada kPa absoluto e por cada 100 l/min nominais (ISO 6358, b = 0,3).
        for flow in [0.0, 1000.0, 5000.0] {
            let mut b = self.rig();
            b.change(V, Change::Fault(v::LEAK, true));
            if flow != 1000.0 {
                set(&mut b, V, v::LEAK_FLOW, flow);
            }
            b.run_ms(3000);
            let inlet = b.gauge_at(V, "1") + 100.0;
            let expected = flow * 0.0023597 * inlet;
            let what = format!("{} fuga de {flow}", self.class);
            near(&what, b.lpm_at(V, "1"), expected, expected * 0.01 + 0.5);
            b.change(V, Change::Fault(v::LEAK, false));
            b.run_ms(3000);
            near("sem fuga", b.lpm_at(V, "1"), 0.0, 0.5);
        }
    }

    fn pressurised_centre(&self) {
        if !self.has_fault(v::PRESSURISED_CENTRE) {
            return;
        }
        let mut b = self.rig();
        b.change(V, Change::Fault(v::PRESSURISED_CENTRE, true));
        b.run_ms(1800);
        for outlet in ["2", "4"] {
            let what = format!("{} centro com pressão, via {outlet}", self.class);
            near(&what, b.kpa_in(&tank(outlet)), 600.0, 2.0);
        }
        b.change(V, Change::Fault(v::PRESSURISED_CENTRE, false));
        b.run_ms(1800);
        self.at("sem a avaria", &b, self.rest());
        let (fed, vented) = self.positions[self.rest()];
        for (outlets, kpa) in [(fed, 600.0), (vented, 0.0)] {
            for outlet in outlets {
                near(self.class, b.kpa_in(&tank(outlet)), kpa, 2.0);
            }
        }
    }

    /// A ficha é a mesma para todas: um ajuste de um comando que esta não tem não muda nada.
    fn settings_of_absent_controls(&self) {
        let Some(part) = params::of_part(self.class) else {
            return;
        };
        let used = |key: &str| {
            let side = |keys: [&str; 2], has: &dyn Fn(usize) -> bool| {
                (0..2).any(|s| keys[s] == key && has(s))
            };
            let by = |f: &dyn Fn(By) -> bool, s: usize| self.by[s].is_some_and(f);
            [
                v::HELD_POSITION,
                NOMINAL_FLOW,
                v::SWITCH_TIME,
                v::RETURN_TIME,
                v::MIN_FORCE,
                v::CONTROL,
            ]
            .contains(&key)
                || (key == v::SPRING_FORCE && self.springs != [false; 2])
                || (key == v::MIN_VOLTAGE && self.by.contains(&Some(By::Coil)))
                || (key == v::MIN_PILOT_FORCE && self.servo.is_some())
                || side(v::SOLENOID_FORCE, &|s| by(&|b| b == By::Coil, s))
                || side(v::CONTACT_FORCE, &|s| {
                    by(&|b| !matches!(b, By::Pilot(_)), s)
                })
                || (v::CONTACT_FORCE.contains(&key) && self.by.contains(&Some(By::Lever)))
                || side(v::SPOOL_AREA, &|s| {
                    self.servo.is_some() && self.by[s].is_some()
                })
                || side(v::PILOT_AREA, &|s| by(&|b| matches!(b, By::Pilot(_)), s))
        };
        for largest in [false, true] {
            let mut b = self.rig();
            for param in part.params.iter().filter(|p| !used(p.key)) {
                let params::Kind::Number { min, max, .. } = param.kind else {
                    continue;
                };
                set(&mut b, V, param.key, if largest { max } else { min });
            }
            b.tick_ms = 50;
            self.cycle("com os outros ajustes nos extremos", &mut b);
        }
    }
}
