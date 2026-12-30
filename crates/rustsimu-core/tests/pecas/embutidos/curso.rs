//! O que se prova nos que têm um curso: as forças, os reguladores, as fugas e os fins de curso.

use super::circuito::*;
use super::contas::{Drive, Side, PER_BAR};
use crate::atuadores::contas::{size, Kind, Sizes, MIDDLE};
use crate::comum::bancada::{near, Bench, CONTACT_NO, LAMP};
use crate::ensaio::{set, FORMATS, PART};
use crate::movimento::in_a_row;
use rustsimu_core::editing::properties::{ActuatorTag, Change};
use rustsimu_core::symbols::config::{apply_native_actuator_config, parse_native_actuator_config};
use rustsimu_core::symbols::params::actuators as p;
use rustsimu_core::symbols::params::air::{NOMINAL_FLOW, PISTON_POSITION, STROKE};
use rustsimu_core::symbols::params::native::{ADVANCE_OPENING, JAW_OPENING, RETRACT_OPENING};
use rustsimu_core::symbols::params::supply::PRESSURE;

/// Um destes cilindros.
#[derive(Clone, Copy)]
pub struct Unit {
    pub tipo: i32,
    pub valve: &'static str,
    pub kind: Kind,
    /// A câmara que tem ar com Y1, nos que têm uma só: 0 a de trás, 1 a da frente.
    pub only: Option<usize>,
    /// Os ajustes de origem que não são os dos outros cilindros.
    pub own: Sizes<'static>,
}

impl Unit {
    fn sizes(&self, sizes: Sizes) -> Vec<(&'static str, f64)> {
        let mut all = [self.own, sizes].concat();
        for (key, _) in &mut all {
            // O curso da garra é o que os mordentes andam.
            if *key == JAW_OPENING {
                *key = STROKE;
            }
        }
        all
    }

    fn setting(&self, sizes: Sizes, key: &str) -> f64 {
        let found = sizes.iter().rev().find(|(k, _)| *k == key);
        let first = match key {
            NOMINAL_FLOW => 40.0,
            ADVANCE_OPENING | RETRACT_OPENING => 50.0,
            p::SPRING_START => 0.15,
            p::SPRING_END => 0.2,
            _ => return size(sizes, key),
        };
        found.map_or(first, |(_, v)| *v)
    }

    fn bench(&self, sizes: Sizes) -> Bench {
        rig(self.tipo, self.valve, sizes)
    }

    /// Com a peça avançada, para medir o recuo.
    fn bench_out(&self, sizes: Sizes) -> Bench {
        let mut b = self.bench(sizes);
        drive(&mut b, Y1);
        b.tick_ms = 50;
        b.run_until("avançar", 2000, |b| away(self.tipo, b) >= 1.0);
        b
    }

    /// O lado de cada câmara, com o que a enche e o que a esvazia.
    fn side(&self, sizes: Sizes, chamber: usize) -> Side {
        let flow = self.setting(sizes, NOMINAL_FLOW);
        let part = |key| flow * self.setting(sizes, key) / 100.0;
        let (advance, retract) = (part(ADVANCE_OPENING), part(RETRACT_OPENING));
        let (fills, empties) = match (self.only, chamber) {
            (Some(0), _) => (advance, retract),
            // Encher a da frente é recuar.
            (Some(_), _) => (retract, advance),
            // Só se regula o que sai.
            (None, 0) => (4.0 * flow, retract),
            (None, _) => (4.0 * flow, advance),
        };
        Side {
            area: self.kind.areas(&self.sizes(sizes))[chamber],
            valve: flow,
            fills,
            empties,
        }
    }

    /// Os segundos entre duas partes do curso, com o comando dado no princípio dele.
    fn expected(&self, back: bool, sizes: Sizes, extra: f64, part: [f64; 2]) -> f64 {
        let all = self.sizes(sizes);
        let get = |key| size(&all, key);
        let areas = self.kind.areas(&all);
        let (speed, friction) = (get(p::REFERENCE_SPEED), get(p::FRICTION_FORCE));
        let dry = get(p::BREAKAWAY_FORCE);
        let reference = get(p::REFERENCE_PRESSURE) * 1e5 * areas[0].max(areas[1]);
        let rest = (reference - dry - friction).max(0.0);
        let spring = [p::SPRING_START, p::SPRING_END].map(|k| self.setting(sizes, k) * 1e6);
        let weight = self.kind.weight(&all);
        // Só os de duas câmaras têm sempre ar num dos lados.
        let (fed, vented, begins) = match self.only {
            None => {
                let [on, off] = if back { [1, 0] } else { [0, 1] };
                let sides = [on, off].map(|n| Some(self.side(sizes, n)));
                (sides[0], sides[1], [1.0, 7.0])
            }
            Some(n) if back => (None, Some(self.side(sizes, n)), [1.0, 7.0]),
            Some(n) => (Some(self.side(sizes, n)), None, [1.0, 1.0]),
        };
        let push = |done: f64| match self.only {
            None => -dry - if back { -weight } else { weight },
            Some(n) => {
                let pushed = if back { 1.0 - done } else { done };
                let force = (spring[0] + (spring[1] - spring[0]) * pushed) * areas[n];
                if back {
                    force - dry
                } else {
                    -force - dry
                }
            }
        };
        let drive = Drive {
            fed,
            vented,
            begins,
            supply: 7.0,
            push: &push,
            brake: [friction / speed + extra, rest / (speed * speed)],
            mass: get(p::MASS),
            stroke: get(STROKE) / 1000.0,
        };
        drive.seconds(part)
    }

    #[track_caller]
    fn timed(&self, back: bool, sizes: Sizes, part: [f64; 2]) {
        // A válvula demora 20 ms a comutar.
        let valve = if part[0] == 0.0 { 0.02 } else { 0.0 };
        let expected = valve + self.expected(back, sizes, 0.0, part);
        let mut b = if back {
            self.bench_out(sizes)
        } else {
            self.bench(sizes)
        };
        rest(&mut b);
        drive(&mut b, if back { self.homeward() } else { Y1 });
        let measured = crosses(self.tipo, &mut b, back, part);
        let what = format!("{} recuo {back} {sizes:?}", self.tipo);
        near(&what, measured, expected, expected * 0.03 + 0.012);
    }

    /// O comando que o traz de volta.
    fn homeward(&self) -> Command {
        if self.valve == "5/2B" {
            Y2
        } else {
            NONE
        }
    }

    /// O caudal da válvula e a abertura de cada regulador.
    pub fn speeds(&self) {
        // As velocidades de origem, com o curso de origem.
        for back in [false, true] {
            self.timed(back, &[], MIDDLE);
        }
        for (flow, stroke) in [(0.1, 5.0), (5.0, 50.0), (200.0, 1000.0), (5000.0, 1000.0)] {
            let sizes = [(NOMINAL_FLOW, flow), self.travel(stroke)];
            for back in [false, true] {
                self.timed(back, &sizes, MIDDLE);
            }
        }
        for (advance, retract) in [(1.0_f64, 100.0), (100.0, 1.0), (25.0, 75.0)] {
            let small = advance.min(retract) < 2.0;
            let sizes = [
                (ADVANCE_OPENING, advance),
                (RETRACT_OPENING, retract),
                self.travel(if small { 10.0 } else { 200.0 }),
            ];
            for back in [false, true] {
                self.timed(back, &sizes, MIDDLE);
            }
        }
    }

    /// O curso, no ajuste que esta peça tem.
    fn travel(&self, mm: f64) -> (&'static str, f64) {
        match self.tipo {
            10506 => (JAW_OPENING, mm.min(500.0)),
            _ => (STROKE, mm),
        }
    }

    /// A pressão da rede que o faz sair do sítio.
    #[track_caller]
    fn starts_at(&self, sizes: Sizes) {
        let all = self.sizes(sizes);
        let side = self.only.unwrap_or(0);
        let spring = match self.only {
            Some(_) => self.setting(sizes, p::SPRING_START) * 1000.0,
            None => 0.0,
        };
        let weight = self.kind.weight(&all);
        let against = if side == 0 { weight } else { -weight };
        let force = size(&all, p::BREAKAWAY_FORCE) + against;
        let expected = spring + force / self.kind.areas(&all)[side] / 1000.0;
        for (sign, moves) in [(-1.0, false), (1.0, true)] {
            let kpa = expected + sign * (expected * 0.02 + 0.5);
            let mut b = self.bench(sizes);
            set(&mut b, SOURCE, PRESSURE, kpa.max(0.0) / 1000.0);
            drive(&mut b, Y1);
            b.tick_ms = 50;
            b.run_ms(8000);
            let what = format!("{} {sizes:?} com {kpa} kPa", self.tipo);
            assert_eq!(away(self.tipo, &b) > 0.001, moves, "{what}");
        }
    }

    /// Os ajustes do cilindro, do mínimo ao máximo.
    pub fn sizes_and_forces(&self) {
        self.starts_at(&[]);
        self.starts_at(&[(p::BORE, 100.0), (p::BREAKAWAY_FORCE, 1.0)]);
        self.starts_at(&[(p::BORE, 200.0), (p::BREAKAWAY_FORCE, 5000.0)]);
        // Um de 1 mm não vence nem o atrito mais pequeno.
        let mut b = self.bench(&[(p::BORE, 1.0), (p::BREAKAWAY_FORCE, 1.0)]);
        drive(&mut b, Y1);
        b.run_ms(2000);
        near("êmbolo de 1 mm", away(self.tipo, &b), 0.0, 0.0);
        if self.kind.rods[1] {
            let rods = if self.only == Some(0) { 0 } else { 2 };
            for rod in [0.0, 16.0].into_iter().take(rods) {
                let back = self.only.is_none();
                self.timed(back, &[(p::ROD_DIAMETER, rod)], MIDDLE);
            }
        }
        if self.tipo != 10506 {
            let up = if self.only == Some(1) { 270.0 } else { 90.0 };
            for (mass, angle) in [(5.0, up), (5.0, 360.0), (0.01, up)] {
                self.starts_at(&[(p::MASS, mass), (p::MOUNTING_ANGLE, angle)]);
            }
            for stroke in [1.0, 1000.0] {
                self.timed(false, &[(STROKE, stroke)], [0.0, 0.9]);
            }
            self.start_positions();
        }
        for changed in [
            (p::REFERENCE_PRESSURE, 0.1),
            (p::REFERENCE_PRESSURE, 20.0),
            (p::REFERENCE_SPEED, 0.1),
            (p::REFERENCE_SPEED, 2.0),
            (p::FRICTION_FORCE, 1.0),
            (p::FRICTION_FORCE, 5000.0),
            (p::MASS, 100.0),
        ] {
            self.timed(false, &[(NOMINAL_FLOW, 400.0), changed], MIDDLE);
        }
        self.dry();
    }

    /// Começa onde se diz, a contar do repouso, e nunca para lá do curso.
    fn start_positions(&self) {
        let still = [(p::SPRING_START, 0.0), (p::SPRING_END, 0.0)];
        for (start, at) in [(0.0, 0.0), (120.0, 0.6), (5000.0, 1.0)] {
            let mut sizes = vec![(PISTON_POSITION, start)];
            if self.only.is_some() {
                sizes.extend(still);
            }
            for format in FORMATS {
                let mut b = self.bench(&sizes);
                set(&mut b, SOURCE, PRESSURE, 0.0);
                let mut b = b.reopened(format);
                b.run_ms(1000);
                near("posição inicial", away(self.tipo, &b), at, 0.0);
            }
        }
    }

    /// Sem lubrificação trava muito mais.
    fn dry(&self) {
        for extra in [0.0, 10_000.0] {
            let sizes = [self.travel(if extra == 0.0 { 200.0 } else { 20.0 })];
            let expected = self.expected(false, &sizes, extra, MIDDLE);
            let mut b = self.bench(&sizes);
            b.change(PART, Change::Fault(p::EXCESS_FRICTION, true));
            set(&mut b, PART, p::EXTRA_FRICTION, extra);
            rest(&mut b);
            drive(&mut b, Y1);
            let measured = crosses(self.tipo, &mut b, false, MIDDLE);
            let what = format!("{} atrito a mais {extra}", self.tipo);
            near(&what, measured, expected, expected * 0.03 + 0.012);
        }
        let mut b = self.bench(&[]);
        b.change(PART, Change::Fault(p::EXCESS_FRICTION, true));
        set(&mut b, PART, p::EXTRA_FRICTION, 1e7);
        drive(&mut b, Y1);
        b.run_ms(3000);
        near("agarrado", away(self.tipo, &b), 0.0, 0.005);
    }

    /// Parado no fim, o que entra pela via 1 é o que foge: passa pela válvula e pelo regulador, pela
    /// fuga, e no caso da interna sai pelo outro lado.
    pub fn leaks(&self) {
        let c = 40.0 * PER_BAR;
        let into = if self.only.is_some() { 0.5 } else { 4.0 };
        let inside = |rate: f64| match self.only {
            Some(_) => in_a_row(&[c, into * c, rate], 7.0, 1.0),
            None => in_a_row(&[c, into * c, rate, 0.5 * c, c], 7.0, 1.0),
        };
        let outside = |rate: f64| in_a_row(&[c, into * c, rate], 7.0, 1.0);
        let check = |b: &mut Bench, back: bool, what: &str, expected: f64| {
            b.tick_ms = 50;
            drive(b, Y1);
            b.run_ms(4000);
            if back {
                drive(b, self.homeward());
                b.run_ms(4000);
            }
            let what = format!("{} {what}", self.tipo);
            near(&what, b.lpm_at(PART, "1"), expected, expected * 0.03 + 0.05);
        };
        for rate in [0.0, 2.0, 10.0] {
            let mut b = self.bench(&[(p::LEAKAGE, rate)]);
            check(
                &mut b,
                false,
                &format!("vazamento {rate}"),
                inside(rate.max(1e-9)),
            );
        }
        let mut faults = vec![(p::INTERNAL_LEAK, p::INTERNAL_LEAK_RATE, false)];
        if self.only != Some(1) {
            faults.push((p::LEAK_1, p::LEAK_1_RATE, false));
        }
        if self.only != Some(0) {
            // A da frente tem ar no recuo, ou com Y1 no que só tem essa.
            faults.push((p::LEAK_2, p::LEAK_2_RATE, self.only.is_none()));
        }
        for (fault, key, back) in faults {
            for rate in [0.0, 1.0, 1000.0] {
                let mut b = self.bench(&[]);
                b.change(PART, Change::Fault(fault, true));
                set(&mut b, PART, key, rate);
                let lost = rate.max(1e-9);
                let expected = match fault {
                    p::INTERNAL_LEAK => inside(lost),
                    _ => outside(lost),
                };
                check(&mut b, back, &format!("{fault} {rate}"), expected);
            }
        }
    }

    /// Os contactos com a TAG de cada fim de curso, nesta folha e noutra.
    pub fn switches(&self) {
        let mut b = limit_switches(self.tipo, self.valve);
        let lamps = |b: &Bench| ["9H1", "9H2", "9H3"].map(|t| b.active(t));
        b.run_ms(100);
        let home = [true, false, false];
        let end = [false, false, true];
        let (rest, out) = if self.tipo == 10501 {
            (end, home)
        } else {
            (home, end)
        };
        assert_eq!(lamps(&b), rest, "{} em repouso", self.tipo);
        drive(&mut b, Y1);
        let mut middle = false;
        for _ in 0..300 {
            b.run(1);
            let x = position(&b);
            // No passo em que a haste lá passa.
            if (x - 0.4).abs() < 0.04 {
                middle = middle || lamps(&b) == [false, true, false];
            }
        }
        assert!(middle, "{} a meio", self.tipo);
        assert_eq!(lamps(&b), out, "{} no fim", self.tipo);
        assert!(b.active("8H1") == out[2], "{} noutra folha", self.tipo);
    }

    /// O mesmo depois de guardar e reabrir em cada formato, e com passos de 10, 50 e 100 ms.
    pub fn everywhere(&self) {
        let sizes = [
            (NOMINAL_FLOW, 30.0),
            (ADVANCE_OPENING, 35.0),
            (p::BORE, 32.0),
            (p::BREAKAWAY_FORCE, 20.0),
            (p::MASS, 5.0),
            (p::LEAKAGE, 1.5),
            self.travel(300.0),
        ];
        let mut read = Vec::new();
        for format in FORMATS {
            for tick in [10, 50, 100] {
                let mut b = self.bench(&sizes);
                b.change(PART, Change::Fault(p::EXCESS_FRICTION, true));
                set(&mut b, PART, p::EXTRA_FRICTION, 300.0);
                let mut b = b.reopened(format);
                rest(&mut b);
                b.tick_ms = tick;
                drive(&mut b, Y1);
                // Com duas câmaras, a que tem ar demora a esvaziar-se.
                b.run_ms(if self.only.is_some() { 1000 } else { 5000 });
                read.push(away(self.tipo, &b));
            }
        }
        let first = read[0];
        assert!((0.05..0.99).contains(&first), "{}: {first}", self.tipo);
        for x in &read {
            near(&format!("{} reaberto", self.tipo), *x, first, 0.003);
        }
    }
}

/// O circuito com um contacto e uma lâmpada em cada fim de curso, e um a 40 % do curso.
pub fn limit_switches(tipo: i32, valve: &str) -> Bench {
    let mut b = rig(tipo, valve, &[]);
    let mut pages = std::mem::take(&mut b.pages);
    pages.extend(Bench::new(1).pages);
    let mut b = Bench::of(pages);
    b.tick_ms = 10;
    for (sheet, x, tag, lamp) in [
        (0, 900, "1S1", "9H1"),
        (0, 960, "1S3", "9H2"),
        (0, 1020, "1S2", "9H3"),
        (1, 900, "1S2", "8H1"),
    ] {
        b.branch_on(sheet, x, (CONTACT_NO, tag), (LAMP, lamp));
    }
    b.change(
        PART,
        Change::ActuatorTag(ActuatorTag::LimitRetracted, "1S1".into()),
    );
    b.change(
        PART,
        Change::ActuatorTag(ActuatorTag::LimitExtended, "1S2".into()),
    );
    let id = b.id_of(PART).1;
    let item = b.doc(0).items.iter_mut().find(|i| i.id == id).unwrap();
    let mut config = parse_native_actuator_config(item);
    config.fc_mid_tag = "1S3".into();
    config.mid_pos_pct = 40;
    apply_native_actuator_config(item, &config);
    b
}

/// Os segundos entre duas partes do curso, a contar do lado de que parte.
#[track_caller]
pub fn crosses(tipo: i32, b: &mut Bench, back: bool, [from, to]: [f64; 2]) -> f64 {
    let id = b.id_of(PART).1 as u32;
    let mut at = |goal: f64| {
        (1..3000)
            .find(|_| {
                // A exata: a que se mostra vem arredondada ao milésimo.
                let x = b.pages[0].doc.sim.fluids.posicoes[&(id, 0)];
                let x = if tipo == 10501 { 1.0 - x } else { x };
                let done = if back { 1.0 - x } else { x } >= goal;
                if !done {
                    b.run(1);
                }
                done
            })
            .unwrap_or_else(|| panic!("{tipo} não chega a {goal}"))
    };
    let _ = at(from);
    f64::from(at(to) - 1) / 100.0
}
