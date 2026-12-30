//! Veio, carga e transmissão: os ensaios D01 a D10 de `Lote-D-criterios.md`, na bancada.
//!
//! Os valores esperados são os do documento ou os das fórmulas escritas ao lado, com a margem dele:
//! 0,5 %, mais um piso de 0,01 rad/s, 0,001 N·m, 0,01 W ou 0,01 J.

use crate::comum::bancada::near;
use rustsimu_core::sim::solver::values::{
    efficiency, Circuit, Curve, Element::*, Error, Field, Load, Machine, Rotor, Source::Dc,
};
use std::f64::consts::PI;

pub const PART: f64 = 0.005;

/// A margem do documento: uma parte do valor, e nunca menos do que o piso.
#[track_caller]
pub fn close(what: &str, value: f64, expected: f64, floor: f64) {
    near(what, value, expected, (PART * expected.abs()).max(floor));
}

pub fn run(c: &mut Circuit, seconds: f64, steps: usize) {
    for _ in 0..steps {
        c.step(seconds / steps as f64).unwrap();
    }
}

/// Um veio com inércia, e a carcaça.
pub fn shaft(c: &mut Circuit, inertia: f64) -> [usize; 2] {
    let (shaft, frame) = (c.shaft(), c.node(Some(Dc(0.0))));
    c.connect(shaft, frame, Capacitor(inertia)).unwrap();
    [shaft, frame]
}

/// Um binário imposto ao veio (N·m).
fn push(c: &mut Circuit, [shaft, frame]: [usize; 2], torque: f64) -> usize {
    c.connect(frame, shaft, Current(torque)).unwrap()
}

pub fn dry(torque: f64) -> Load {
    Load {
        dry: torque,
        ..Load::default()
    }
}

/// O binário que uma carga dá ao veio: negativo se se opõe a uma velocidade positiva.
fn given(c: &Circuit, load: usize) -> f64 {
    -c.entering(load).unwrap()[0]
}

#[test]
fn d01_aceleracao_constante() {
    let mut c = Circuit::default();
    let ends = shaft(&mut c, 0.2);
    push(&mut c, ends, 6.0);
    c.device(&ends, Curve::Load(dry(2.0))).unwrap();
    run(&mut c, 1.0, 100);
    close("α", c.volts(ends[0]), 20.0, 0.01);
    run(&mut c, 2.0, 200);
    close("ω", c.volts(ends[0]), 60.0, 0.01);
    let angle = c.angle(ends[0]).unwrap();
    close("θ", angle, 90.0, 0.01);
    close("trabalho", (6.0 - 2.0) * angle, 360.0, 0.01);
    close("energia", c.stored(), 360.0, 0.01);
}

#[test]
fn d02_inercias_solidarias() {
    let mut c = Circuit::default();
    let a = shaft(&mut c, 0.02);
    let b = shaft(&mut c, 0.08);
    // A união rígida obriga à mesma velocidade, e diz o binário que passa por ela.
    let union = c.connect(a[0], b[0], Voltage(Dc(0.0))).unwrap();
    push(&mut c, a, 1.0);
    run(&mut c, 2.0, 200);
    close("motor", c.volts(a[0]), 20.0, 0.01);
    close("carga", c.volts(b[0]), 20.0, 0.01);
    close("energia", c.stored(), 20.0, 0.01);
    close("união", c.reading(union).unwrap().amps, 0.8, 0.001);
}

#[test]
fn d03_atrito_viscoso() {
    let mut c = Circuit::default();
    let ends = shaft(&mut c, 0.2);
    let load = Load {
        viscous: 0.1,
        ..Load::default()
    };
    c.device(&ends, Curve::Load(load)).unwrap();
    c.spin(ends[0], 100.0).unwrap();
    run(&mut c, 2.0, 200);
    close("2 s", c.volts(ends[0]), 36.788, 0.01);
    for _ in 0..400 {
        c.step(0.1).unwrap();
        assert!(c.volts(ends[0]) >= 0.0, "o veio inverteu");
    }
    close("parado", c.volts(ends[0]), 0.0, 0.01);
}

#[test]
fn d04_atrito_estatico() {
    for steps in [7, 30, 100, 700] {
        let mut c = Circuit::default();
        let ends = shaft(&mut c, 0.5);
        let load = Load {
            stuck: 3.0,
            dry: 2.0,
            ..Load::default()
        };
        let load = c.device(&ends, Curve::Load(load)).unwrap();
        let motor = push(&mut c, ends, 2.9);
        run(&mut c, 1.0, steps);
        near("preso", c.volts(ends[0]), 0.0, 1e-6);
        near("ângulo", c.angle(ends[0]).unwrap(), 0.0, 1e-6);
        // Parado, o atrito dá só o que é preciso.
        close("reação", given(&c, load), -2.9, 0.001);
        c.replace(motor, Current(4.0)).unwrap();
        run(&mut c, 1.0, steps);
        close("a rodar", c.volts(ends[0]), 4.0, 0.01);
        // Sem comando, o atrito de 2 N·m para-o em 1 s, ao fim de mais 2 rad.
        let angle = c.angle(ends[0]).unwrap();
        c.replace(motor, Current(0.0)).unwrap();
        run(&mut c, 0.5, steps);
        close("a parar", c.volts(ends[0]), 2.0, 0.01);
        for _ in 0..steps {
            c.step(1.0 / steps as f64).unwrap();
            let speed = c.volts(ends[0]);
            assert!(
                speed > -1e-6,
                "com {steps} passos, o veio foi para trás: {speed}"
            );
        }
        near("parado", c.volts(ends[0]), 0.0, 1e-6);
        near("reação", given(&c, load), 0.0, 1e-3);
        close("caminho", c.angle(ends[0]).unwrap() - angle, 2.0, 0.01);
        // E arranca também para o outro lado.
        c.replace(motor, Current(-4.0)).unwrap();
        run(&mut c, 1.0, steps);
        close("para trás", c.volts(ends[0]), -4.0, 0.01);
    }
}

#[test]
fn d05_carga_quadratica() {
    for (speed, torque, watts) in [(50.0, -5.0, 250.0), (-100.0, 20.0, 2000.0)] {
        let mut c = Circuit::default();
        let (shaft, frame) = (c.driven_shaft(speed), c.node(Some(Dc(0.0))));
        let fan = Load {
            square: 0.002,
            ..Load::default()
        };
        let fan = c.device(&[shaft, frame], Curve::Load(fan)).unwrap();
        c.step(0.01).unwrap();
        close("binário", given(&c, fan), torque, 0.001);
        close("potência", -given(&c, fan) * speed, watts, 0.01);
    }
}

#[test]
fn d06_potencia_constante() {
    let load = Load {
        power: Some((500.0, 10.0)),
        ..Load::default()
    };
    for (speed, torque) in [(100.0, 5.0), (25.0, 10.0), (-100.0, -5.0), (0.0, 0.0)] {
        let mut c = Circuit::default();
        let (shaft, frame) = (c.driven_shaft(speed), c.node(Some(Dc(0.0))));
        let load = c.device(&[shaft, frame], Curve::Load(load)).unwrap();
        c.step(0.01).unwrap();
        close("binário", -given(&c, load), torque, 0.001);
        close("potência", -given(&c, load) * speed, torque * speed, 0.01);
    }
    // A regra no repouso: segura até ao binário máximo, e só depois arranca.
    for (torque, moves) in [(9.9, false), (10.1, true)] {
        let mut c = Circuit::default();
        let ends = shaft(&mut c, 0.1);
        c.device(&ends, Curve::Load(load)).unwrap();
        push(&mut c, ends, torque);
        run(&mut c, 1.0, 100);
        assert_eq!(c.volts(ends[0]) > 0.5, moves, "com {torque} N·m");
        assert!(moves || c.volts(ends[0]).abs() < 1e-6);
    }
}

#[test]
fn d07_redutor_ideal() {
    // Um sentido e o outro: a relação negativa troca o da saída.
    for ratio in [4.0, -4.0] {
        let mut c = Circuit::default();
        let input = c.driven_shaft(1200.0 * PI / 30.0);
        let (output, frame) = (c.shaft(), c.node(Some(Dc(0.0))));
        let gear = c.gear([input, output, frame], ratio, 1.0).unwrap();
        c.device(&[output, frame], Curve::Load(dry(8.0))).unwrap();
        c.connect(output, frame, Capacitor(0.01)).unwrap();
        c.spin(output, 1200.0 * PI / 30.0 / ratio).unwrap();
        run(&mut c, 0.1, 10);
        let [a, b] = c.windings(gear).unwrap();
        close("saída", b.volts * 30.0 / PI, 1200.0 / ratio, 0.01);
        close("binário à entrada", a.amps, 2.0, 0.001);
        close("binário à saída", b.amps.abs(), 8.0, 0.001);
        close("entra", a.volts * a.amps, 251.327, 0.01);
        close("sai", -b.volts * b.amps, 251.327, 0.01);
    }
}

#[test]
fn d08_inercia_refletida() {
    let mut c = Circuit::default();
    let motor = shaft(&mut c, 0.01);
    let load = c.shaft();
    c.connect(load, motor[1], Capacitor(0.32)).unwrap();
    c.gear([motor[0], load, motor[1]], 4.0, 1.0).unwrap();
    push(&mut c, motor, 3.0);
    run(&mut c, 1.0, 100);
    close("α do motor", c.volts(motor[0]), 100.0, 0.01);
    close("α da carga", c.volts(load), 25.0, 0.01);
    close(
        "J no motor",
        2.0 * c.stored() / 100.0_f64.powi(2),
        0.03,
        1e-5,
    );
}

#[test]
fn d09_transmissao_com_perdas() {
    let mut c = Circuit::default();
    let input = c.driven_shaft(100.0);
    let (output, frame) = (c.shaft(), c.node(Some(Dc(0.0))));
    c.connect(output, frame, Capacitor(0.01)).unwrap();
    let gear = c.gear([input, output, frame], 4.0, 0.9).unwrap();
    let load = c.connect(output, frame, Current(36.0)).unwrap();
    run(&mut c, 0.1, 10);
    let [a, b] = c.windings(gear).unwrap();
    close("saída", b.volts, 25.0, 0.01);
    close("entrada", a.amps, 10.0, 0.001);
    close("binário à saída", -b.amps, 36.0, 0.001);
    close("perdas", a.volts * a.amps + b.volts * b.amps, 100.0, 0.01);
    // A carga passa a puxar: dos 900 W dela, chegam 810 W ao outro lado.
    c.replace(load, Current(-36.0)).unwrap();
    run(&mut c, 0.1, 10);
    let [a, b] = c.windings(gear).unwrap();
    close("devolve", a.volts * a.amps, -810.0, 0.01);
    close("recebe", b.volts * b.amps, 900.0, 0.01);
    assert_eq!(
        c.gear([input, output, frame], 4.0, 1.1),
        Err(Error::InvalidValue)
    );
    assert_eq!(
        c.gear([input, output, frame], 0.0, 1.0),
        Err(Error::InvalidValue)
    );
}

#[test]
fn d10_bancada_dinamometrica() {
    // A bancada segura 1500 rpm. O motor é de 10 A a 200 V, com 1 N·m/A: 2 kW a entrar.
    let speed = 1500.0 * PI / 30.0;
    for (speed, useful, share) in [(speed, 1570.80, 1570.80 / 2000.0), (0.0, 0.0, 0.0)] {
        let mut c = Circuit::default();
        let (plus, zero) = (c.node(None), c.node(Some(Dc(0.0))));
        let supply = c.connect(plus, zero, Voltage(Dc(200.0))).unwrap();
        let frame = c.node(Some(Dc(0.0)));
        let shaft = c.driven_shaft(speed);
        let rotor = Rotor {
            ohms: (200.0 - 1500.0 * PI / 30.0) / 10.0,
            field: Field::Magnet(1.0),
        };
        let motor = Machine::wire(&mut c, rotor, 0.0, [plus, zero], [0; 2], [shaft, frame]);
        let motor = motor.unwrap();
        c.step(0.01).unwrap();
        let (now, supply) = (motor.running(&c), c.reading(supply).unwrap());
        let absorbed = -supply.volts * supply.amps;
        assert!(now.torque.is_finite() && now.torque > 0.0);
        close("útil", now.shaft_watts(), useful, 0.01);
        close(
            "rendimento",
            efficiency(now.shaft_watts(), absorbed).unwrap(),
            share,
            1e-4,
        );
        if speed > 0.0 {
            close("binário", now.torque, 10.0, 0.001);
            close("absorvida", absorbed, 2000.0, 0.01);
        }
    }
    assert_eq!(efficiency(0.0, 0.0), None);
}
