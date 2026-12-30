//! Os simuladores de carga, o motor e o atuador rotativo de óleo (FS247 a FS250).
//!
//! Os valores esperados saem de contas em bar, cm², l/min e newtons.

use std::f64::consts::TAU;

use crate::atuadores_oleo::contas::{packed, position, relieved, size, Sizes, DOUBLE};
use crate::circuito_oleo::{pumped, rig, root, End};
use crate::comum::bancada::{near, Bench};
use crate::ensaio::{set, FORMATS, PART};
use fluidos::oleo::PecaOleo;
use rustsimu_core::editing::properties::Change;
use rustsimu_core::symbols::params::actuators as p;
use rustsimu_core::symbols::params::air::{PISTON_POSITION, STROKE};
use rustsimu_core::symbols::params::flow::CRACKING_PRESSURE;
use rustsimu_core::symbols::params::oil_actuators as o;
use rustsimu_core::symbols::pneu::atuadores_oleo::{curso_do_estado, estado_do_simulador};
use End::{Hose, Pump, Shut, Tank};

const SIMULATED: [(&str, f64); 2] = [(STROKE, 2000.0), (PISTON_POSITION, 1000.0)];

fn placed(class: &str, ends: &[(&str, End)], sizes: Sizes) -> Bench {
    let mut b = rig(class, ends);
    for (key, value) in SIMULATED.iter().chain(sizes) {
        set(&mut b, PART, key, *value);
    }
    b
}

/// A velocidade (m/s), com o êmbolo já lançado.
fn speed(b: &mut Bench, stroke: f64) -> f64 {
    b.tick_ms = 10;
    b.run_ms(1000);
    // Um êmbolo largo leva mais tempo a comprimir o óleo que tem à frente.
    let start = position(b);
    b.run_ms(100);
    if (position(b) - start).abs() * stroke < 10.0 {
        b.run_ms(3000);
    }
    let from = position(b);
    b.run_ms(200);
    (position(b) - from) * stroke / 1000.0 / 0.2
}

/// FS248. O óleo que sai do segundo cilindro passa por uma mangueira: é ela a carga do primeiro.
#[test]
fn simulador_de_carga() {
    let ends = |load: f64| {
        [
            ("A1", Pump(6.0, 300.0)),
            ("B1", Hose(load.min(0.5))),
            ("A2", Hose(load)),
            ("B2", Tank),
        ]
    };
    for (load, sizes) in [
        (0.5, &[][..]),
        (3.0, &[]),
        (3.0, &[(p::BORE, 40.0), (p::ROD_DIAMETER, 1.0)]),
        (0.001, &[(p::BORE, 1000.0)]),
        (0.5, &[(p::BORE, 100.0), (p::FRICTION_FORCE, 10_000.0)]),
        (0.5, &[(p::FRICTION_FORCE, 0.0)]),
        (0.5, &[(o::VISCOUS_FRICTION, 0.1)]),
        (0.5, &[(o::VISCOUS_FRICTION, 10_000.0)]),
        (0.5, &[(p::MASS, 0.01)]),
        (0.5, &[(p::MASS, 40.0), (p::MOUNTING_ANGLE, 30.0)]),
    ] {
        let n = |key| match key {
            p::MASS => sizes.iter().find(|s| s.0 == key).map_or(0.6, |s| s.1),
            _ => size(sizes, key),
        };
        let [bore, ring] = DOUBLE.areas(sizes);
        let weight = n(p::MASS) * 9.81 * n(p::MOUNTING_ANGLE).to_radians().sin();
        // As pressões na entrada e nas duas saídas, com esta velocidade.
        let bars = |v: f64| {
            let push = n(p::FRICTION_FORCE) + n(o::VISCOUS_FRICTION) * v + weight;
            let first = f64::min(load, 0.5) * (6.0 * ring * v).powi(2);
            let second = load * (6.0 * bore * v).powi(2);
            [
                push / (bore * 10.0) + first * ring / bore + second,
                first,
                second,
            ]
        };
        let v = root([0.0, 1.0 / bore], |v| 1.0 / (bore * packed(bars(v)[0])) - v);
        let [needs, first, second] = bars(v);
        let mut b = placed("HCAR", &ends(load), sizes);
        let what = format!("carga {load} {sizes:?}");
        near(&what, speed(&mut b, 2000.0), v, v * 0.01 + 1e-4);
        for (port, bar) in [("A1", needs), ("B1", first), ("A2", second)] {
            near(
                &format!("{what} {port}"),
                b.oil_bar(PART, port),
                bar,
                bar * 0.015 + 0.15,
            );
        }
    }
    // Do outro lado, e dos lados das hastes, empurra ao contrário.
    for (way, area, sign) in [
        ("A2", 2.0106, -1.0),
        ("B1", 1.2252, -1.0),
        ("B2", 1.2252, 1.0),
    ] {
        let end = |port| (port, if port == way { Pump(6.0, 300.0) } else { Tank });
        let from = [(PISTON_POSITION, 1000.0 - 900.0 * sign)];
        let mut b = placed("HCAR", &["A1", "B1", "A2", "B2"].map(end), &from);
        near(way, speed(&mut b, 2000.0), sign / area, 0.01 / area);
    }
    // A força de partida: 65 N em 2,01 cm² são 3,23 bar; 10 kN em 78,5 cm², 12,7.
    for (sizes, bar) in [
        (&[][..], 3.233),
        (&[(p::BREAKAWAY_FORCE, 0.0), (p::FRICTION_FORCE, 0.0)], 0.0),
        (&[(p::BREAKAWAY_FORCE, 10_000.0), (p::BORE, 100.0)], 12.73),
        (
            &[
                (p::MASS, 1000.0),
                (p::MOUNTING_ANGLE, 90.0),
                (p::BORE, 100.0),
            ],
            12.57,
        ),
    ] {
        for (max, moves) in [(bar * 0.97 - 0.1, false), (bar * 1.03 + 0.1, true)] {
            if max <= 0.0 {
                continue;
            }
            let ends = [
                ("A1", Pump(20.0, max)),
                ("B1", Tank),
                ("A2", Tank),
                ("B2", Tank),
            ];
            let mut b = placed("HCAR", &ends, sizes);
            b.run_ms(1500);
            assert_eq!((position(&b) - 0.5).abs() > 1e-3, moves, "{sizes:?} {max}");
        }
    }
    strokes("HCAR");
    let what = |b: &mut Bench| speed(b, 2000.0);
    for (format, tick) in FORMATS.into_iter().zip([100, 50, 10]) {
        let mut b = placed("HCAR", &ends(3.0), &[]).reopened(format);
        b.tick_ms = tick;
        b.run_ms(500);
        near(format, what(&mut b), 1.0 / 2.0106, 0.005);
    }
}

/// O curso e de onde parte, no mínimo e no máximo.
fn strokes(class: &str) {
    for (stroke, start, at) in [
        (1.0, 0.0, 0.0),
        (10_000.0, 5000.0, 0.5),
        (200.0, 5000.0, 1.0),
    ] {
        let sizes = [(STROKE, stroke), (PISTON_POSITION, start)];
        let mut b = placed(class, &[("A1", Shut)], &sizes);
        b.run_ms(100);
        near(class, position(&b), at, 0.0);
        let mut b = placed(
            class,
            &[
                ("A1", Pump(20.0, 390.0)),
                ("B1", Tank),
                ("A2", Tank),
                ("B2", Tank),
            ],
            &sizes,
        );
        b.run_ms(if stroke > 5000.0 { 5000 } else { 1000 });
        near(class, position(&b), 1.0, 1e-6);
    }
}

/// FS247. O óleo do lado da haste vence a limitadora e passa para o outro cilindro.
#[test]
fn simulador_de_carga_com_limitadoras() {
    let expected = |opens: f64, v: f64| relieved(opens, 6.0 * 1.2252 * v, 0.08);
    for (way, back, sign) in [("A1", "A2", 1.0), ("A2", "A1", -1.0)] {
        for (mpa, sizes) in [
            (12.0, &[][..]),
            (0.0, &[]),
            (5.0, &[]),
            (12.0, &[(o::VISCOUS_FRICTION, 1000.0)]),
            (12.0, &[(p::FRICTION_FORCE, 500.0)]),
        ] {
            let ends = [(way, Pump(6.0, 350.0)), (back, Tank)];
            let mut b = placed("HCARL", &ends, sizes);
            set(&mut b, PART, CRACKING_PRESSURE, mpa);
            let v = 1.0 / 2.0106;
            near(
                &format!("{way} {mpa}"),
                speed(&mut b, 2000.0),
                sign * v,
                v * 0.01,
            );
            let n = |key| size(sizes, key);
            let push = n(p::FRICTION_FORCE) + n(o::VISCOUS_FRICTION) * v;
            let bar = (push / 10.0 + expected(mpa * 10.0, v) * 1.2252) / 2.0106;
            near(
                &format!("{way} {mpa} {sizes:?}"),
                b.oil_bar(PART, way),
                bar,
                bar * 0.015 + 0.3,
            );
            // Abre a limitadora do lado que se despeja, e mais nenhuma.
            let at = curso_do_estado(b.stroke(PART));
            let drawn = estado_do_simulador(at, [sign > 0.0, sign < 0.0]);
            assert_eq!(b.stroke(PART), drawn, "{way} {mpa}");
        }
    }
    // 40 MPa pedem 244 bar no êmbolo: com 200 não anda.
    let mut b = placed("HCARL", &[("A1", Pump(6.0, 200.0)), ("A2", Tank)], &[]);
    set(&mut b, PART, CRACKING_PRESSURE, 40.0);
    b.run_ms(1000);
    // O óleo preso só cede: 2 % com os 324 bar a que fica.
    near("400 bar", position(&b), 0.5, 0.025);
    for (format, tick) in FORMATS.into_iter().zip([100, 50, 10]) {
        let ends = [("A1", Pump(6.0, 350.0)), ("A2", Tank)];
        let mut b = placed("HCARL", &ends, &[]).reopened(format);
        b.tick_ms = tick;
        b.run_ms(500);
        near(format, speed(&mut b, 2000.0), 1.0 / 2.0106, 0.005);
    }
    let mut b = placed("HCARL", &[("A1", Pump(6.0, 350.0)), ("A2", Tank)], &[]);
    set(&mut b, PART, STROKE, 200.0);
    b.run_ms(3000);
    near("fim do curso", position(&b), 1.0, 1e-6);
}

fn rpm(b: &Bench) -> f64 {
    let id = b.id_of(PART).1 as u32;
    let parts = &b.pages[0].doc.sim.fluids;
    let turns = parts.pecas_oleo(id).find_map(|part| match part {
        PecaOleo::Rotativa { velocidade, .. } => Some(*velocidade),
        _ => None,
    });
    turns.unwrap() * 60.0 / TAU
}

struct Turning {
    litres: f64,
    friction: f64,
    leak: f64,
    torque: f64,
    brakes: bool,
}

const SHEET: Turning = Turning {
    litres: 0.008,
    friction: 0.0108,
    leak: 0.0126,
    torque: 0.0,
    brakes: true,
};

impl Turning {
    /// A rotação (rpm) com 10 l/min até 300 bar: o binário é a pressão vezes o que enche por
    /// radiano (1 bar·l são 100 N·m), menos o que se lhe opõe. Um travão nunca o faz andar.
    fn rpm(&self) -> f64 {
        let per_radian = 100.0 * self.litres / TAU;
        let turns =
            |bar: f64| (pumped(10.0, bar, 300.0) - self.leak * bar) / self.litres / packed(bar);
        let bar = root([-300.0, 300.0], |bar| {
            self.torque + self.friction * turns(bar) * TAU / 60.0 - bar * per_radian
        });
        match self.brakes {
            true => turns(bar).max(0.0),
            false => turns(bar),
        }
    }

    fn bench(&self, way: &str) -> Bench {
        let end = |port| (port, if port == way { Pump(10.0, 300.0) } else { Tank });
        let mut b = rig("HMOTO", &["A", "B"].map(end));
        for (key, value) in [
            (p::DISPLACEMENT, self.litres),
            (p::FRICTION, self.friction),
            (p::LEAKAGE, self.leak),
            (p::EXTERNAL_TORQUE, self.torque),
        ] {
            set(&mut b, PART, key, value);
        }
        let kind = if self.brakes { p::BRAKES } else { "drives" };
        b.change(PART, Change::Param(p::TORQUE_KIND, kind.into()));
        b
    }
}

/// FS249.
#[test]
fn motor_de_oleo() {
    for case in [
        SHEET,
        Turning {
            litres: 0.001,
            torque: 0.2,
            ..SHEET
        },
        Turning {
            litres: 5.0,
            ..SHEET
        },
        Turning {
            friction: 0.001,
            ..SHEET
        },
        Turning {
            friction: 100.0,
            ..SHEET
        },
        Turning { leak: 0.0, ..SHEET },
        Turning {
            leak: 10.0,
            torque: 1.0,
            ..SHEET
        },
        Turning {
            torque: 20.0,
            ..SHEET
        },
        Turning {
            torque: 20.0,
            brakes: false,
            ..SHEET
        },
        Turning {
            torque: 1000.0,
            ..SHEET
        },
    ] {
        let expected = case.rpm();
        let what = format!(
            "{} {} {} {}",
            case.litres, case.friction, case.leak, case.torque
        );
        for (way, sign) in [("A", 1.0), ("B", -1.0)] {
            // Um binário motor tem sempre o mesmo sentido: só um travão se opõe aos dois.
            if !case.brakes && sign < 0.0 {
                continue;
            }
            for (format, tick) in FORMATS.into_iter().zip([100, 50, 10]) {
                let mut b = case.bench(way).reopened(format);
                b.tick_ms = tick;
                b.run_ms(3000);
                let margin = expected.abs() * 0.01 + 0.1;
                near(
                    &format!("{what} {way} {format}"),
                    rpm(&b),
                    sign * expected,
                    margin,
                );
                let (sheet, id) = b.id_of(PART);
                let s = b.pages[sheet].doc.sim.get(id);
                let turns = if expected.abs() < 0.5 { 0 } else { sign as i8 };
                assert_eq!((s.motor_dir, s.active), (turns, turns != 0), "{what}");
            }
        }
    }
    // Um binário motor de 1000 N·m contra os 38 da bomba leva-o ao contrário: puxa pelo óleo.
    let mut b = Turning {
        torque: 1000.0,
        brakes: false,
        ..SHEET
    }
    .bench("A");
    b.run_ms(3000);
    assert!(rpm(&b) < -1000.0, "{}", rpm(&b));
    // 300 bar em 8 cm³ são 38,2 N·m: com 10 kg·m², ao fim de 2 s vai a 7,6 rad/s, ou 72,6 rpm.
    let mut b = SHEET.bench("A");
    set(&mut b, PART, p::INERTIA, 10.0);
    b.run_ms(2000);
    near("inércia", rpm(&b), 72.6, 1.5);
}

/// FS250.
#[test]
fn atuador_rotativo() {
    let bench = |way: &str, lpm: f64, bar: f64, sizes: Sizes| {
        let end = |port| (port, if port == way { Pump(lpm, bar) } else { Tank });
        let mut b = rig("HGIR", &["A", "B"].map(end));
        for (key, value) in sizes {
            set(&mut b, PART, key, *value);
        }
        b
    };
    let degrees = |b: &Bench, most: f64| position(b) * most;
    // 0,1 l por volta: 3 l/min são meia volta por segundo.
    for (format, tick) in FORMATS.into_iter().zip([100, 50, 10]) {
        for (way, start, at) in [("A", 0.0, 90.0), ("B", 180.0, 90.0)] {
            let sizes = [(p::START_ANGLE, start)];
            let mut b = bench(way, 3.0, 100.0, &sizes).reopened(format);
            b.tick_ms = tick;
            b.run_ms(500);
            near(&format!("{way} {format}"), degrees(&b, 180.0), at, 2.0);
            b.run_ms(1000);
            near(way, degrees(&b, 180.0), 180.0 - start, 1e-6);
        }
    }
    for (sizes, most, at) in [
        (&[(p::MAX_ANGLE, 1.0)][..], 1.0, 1.0),
        (&[(p::MAX_ANGLE, 360.0)], 360.0, 180.0),
        (
            &[(p::DISPLACEMENT, 0.01), (p::MAX_ANGLE, 360.0)],
            360.0,
            360.0,
        ),
        (
            &[(p::DISPLACEMENT, 1000.0), (p::INERTIA, 1.0)],
            180.0,
            0.018,
        ),
        (&[(p::MAX_ANGLE, 360.0), (p::FRICTION, 0.01)], 360.0, 180.0),
        (&[(p::MAX_ANGLE, 360.0), (p::FRICTION, 20.0)], 360.0, 180.0),
        (
            &[(p::MAX_ANGLE, 360.0), (p::INERTIA, 0.00001)],
            360.0,
            180.0,
        ),
    ] {
        let mut b = bench("A", 3.0, 300.0, sizes);
        b.run_ms(1000);
        near(&format!("{sizes:?}"), degrees(&b, most), at, at * 0.02);
    }
    // Parte de onde se diz, e nunca para lá do ângulo todo.
    for (start, at) in [(0.0, 0.0), (90.0, 90.0), (360.0, 180.0)] {
        let mut b = bench("A", 0.0, 100.0, &[(p::START_ANGLE, start)]);
        b.run_ms(100);
        near("parte", degrees(&b, 180.0), at, 0.2);
    }
    // 50 bar em 0,1 l por volta são 79,6 N·m: vence 77, e não 82. Com 100 N·m·s/rad e sem mais
    // nada, roda a 0,796 rad/s, ou 45,6 graus por segundo.
    for (torque, moves) in [(77.0, true), (82.0, false), (1000.0, false)] {
        let mut b = bench("A", 3.0, 50.0, &[(p::EXTERNAL_TORQUE, torque)]);
        b.run_ms(2000);
        assert_eq!(position(&b) > 0.01, moves, "{torque} N·m");
    }
    let mut b = bench("A", 30.0, 50.0, &[(p::FRICTION, 100.0)]);
    b.run_ms(1000);
    near("atrito", degrees(&b, 180.0), 45.6, 1.0);
    let mut b = bench("A", 3.0, 50.0, &[(p::EXTERNAL_TORQUE, -1000.0)]);
    b.run_ms(1000);
    near("levado de fora", position(&b), 1.0, 1e-6);
}
