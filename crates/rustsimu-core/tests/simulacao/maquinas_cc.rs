//! Máquinas de contínua, série e universais: os ensaios D11 a D20 de `Lote-D-criterios.md`, e o
//! balanço de energia de D75, na bancada.
//!
//! O M24 é o motor de referência do documento: 24 V, 2 Ω, 0,1 N·m/A e 0,01 kg·m², sem atrito.

use crate::comum::bancada::near;
use crate::ondas::sine;
use crate::veios::{close, dry, run, shaft};
use rustsimu_core::sim::solver::values::{
    Circuit, Curve, Element::*, Error, Field, Load, Machine, Rotor, Running, Source, Source::Dc,
};

const M24: Rotor = Rotor {
    ohms: 2.0,
    field: Field::Magnet(0.1),
};
/// O perfil série de D19 e D20: T = 0,04 I². Dá-se 1 Ω a cada enrolamento.
const SERIES: Rotor = Rotor {
    ohms: 1.0,
    field: Field::Wound {
        ohms: 1.0,
        henries: 0.0,
        per_amp: 0.04,
        rated: 3.0,
    },
};
const MA: f64 = 0.001;
const NM: f64 = 0.001;
const RAD: f64 = 0.01;
const W: f64 = 0.01;

struct Bench {
    c: Circuit,
    supply: usize,
    motor: Machine,
    ends: [usize; 2],
}

impl Bench {
    /// O M24 com os 24 V ligados. Com velocidade, alguém obriga o veio a ela; sem ela, há a inércia.
    fn m24(henries: f64, inertia: f64, forced: Option<f64>) -> Self {
        let mut c = Circuit::default();
        let (plus, zero) = (c.node(None), c.node(Some(Dc(0.0))));
        let supply = c.connect(plus, zero, Voltage(Dc(24.0))).unwrap();
        let ends = match forced {
            Some(speed) => [c.driven_shaft(speed), c.node(Some(Dc(0.0)))],
            None => shaft(&mut c, inertia),
        };
        let motor = Machine::wire(&mut c, M24, henries, [plus, zero], [0; 2], ends).unwrap();
        Self {
            c,
            supply,
            motor,
            ends,
        }
    }

    fn now(&self) -> Running {
        self.motor.running(&self.c)
    }

    /// O que a fonte entrega (W).
    fn given(&self) -> f64 {
        let r = self.c.reading(self.supply).unwrap();
        -r.volts * r.amps
    }

    /// Quanto demora a chegar a uma velocidade, com passos de 1 ms.
    fn seconds_to(&mut self, speed: f64) -> f64 {
        while self.now().speed < speed {
            self.c.step(0.001).unwrap();
            assert!(self.c.seconds() < 60.0, "não chegou a {speed} rad/s");
        }
        self.c.seconds()
    }
}

#[test]
fn d11_rotor_bloqueado() {
    let mut b = Bench::m24(0.0, 0.0, Some(0.0));
    b.c.step(0.01).unwrap();
    let now = b.now();
    close("corrente", now.amps, 12.0, MA);
    close("binário", now.torque, 1.2, NM);
    close("cobre", now.copper, 288.0, W);
    close("veio", now.shaft_watts(), 0.0, W);
    close("fonte", b.given(), 288.0, W);
}

#[test]
fn d12_arranque() {
    let mut b = Bench::m24(0.0, 0.01, None);
    b.c.step(1e-6).unwrap();
    close("I(0+)", b.now().amps, 12.0, MA);
    run(&mut b.c, 2.0 - 1e-6, 200);
    close("ω aos 2 s", b.now().speed, 151.709, RAD);
    close("I aos 2 s", b.now().amps, 4.41455, MA);
    let mut b = Bench::m24(0.0, 0.01, None);
    near("90 %", b.seconds_to(0.9 * 240.0), 4.60517, 0.001);
}

#[test]
fn d12_nao_depende_do_passo() {
    let speeds = [20, 40, 80].map(|steps| {
        let mut b = Bench::m24(0.0, 0.01, None);
        run(&mut b.c, 2.0, steps);
        b.now().speed
    });
    // Com passos de 100 ms já se fica a menos de 0,01 rad/s da conta exata.
    let exact = 240.0 * (1.0 - (-1.0_f64).exp());
    for speed in speeds {
        near("ω", speed, exact, 0.01);
    }
    assert!((speeds[2] - exact).abs() < (speeds[0] - exact).abs());
}

#[test]
fn d13_degrau_de_carga() {
    let mut b = Bench::m24(0.0, 0.01, None);
    b.c.spin(b.ends[0], 240.0).unwrap();
    let load = b.c.device(&b.ends, Curve::Load(dry(0.0))).unwrap();
    run(&mut b.c, 0.5, 50);
    close("em vazio", b.now().speed, 240.0, RAD);
    b.c.load(load, dry(0.4)).unwrap();
    b.c.step(1e-6).unwrap();
    close("sem salto", b.now().speed, 240.0, RAD);
    run(&mut b.c, 2.0 - 1e-6, 200);
    close("aos 2 s", b.now().speed, 189.430, RAD);
    run(&mut b.c, 30.0, 300);
    close("regime", b.now().speed, 160.0, RAD);
    close("corrente", b.now().amps, 4.0, MA);
    close("útil", b.now().shaft_watts(), 64.0, W);
}

#[test]
fn d14_inercia_duplicada() {
    let mut b = Bench::m24(0.0, 0.02, None);
    b.c.step(1e-6).unwrap();
    close("I(0+)", b.now().amps, 12.0, MA);
    let mut b = Bench::m24(0.0, 0.02, None);
    near("90 %", b.seconds_to(0.9 * 240.0), 9.21034, 0.001);
}

#[test]
fn d15_indutancia_da_armadura() {
    let mut b = Bench::m24(0.02, 0.0, Some(0.0));
    b.c.step(1e-9).unwrap();
    close("I(0+)", b.now().amps, 0.0, MA);
    run(&mut b.c, 0.01 - 1e-9, 100);
    close("I aos 10 ms", b.now().amps, 7.58545, MA);
    run(&mut b.c, 0.2, 200);
    close("regime", b.now().amps, 12.0, MA);
}

#[test]
fn d16_regeneracao() {
    let mut b = Bench::m24(0.0, 0.0, Some(300.0));
    b.c.step(0.01).unwrap();
    let now = b.now();
    close("fcem", now.emf, 30.0, 0.001);
    close("corrente", now.amps, -3.0, MA);
    close("binário", now.torque, -0.3, NM);
    close("veio", now.shaft_watts(), -90.0, W);
    close("volta à fonte", b.given(), -72.0, W);
    close("cobre", now.copper, 18.0, W);
}

#[test]
fn d17_travagem_dinamica() {
    let mut b = Bench::m24(0.0, 0.01, None);
    b.c.spin(b.ends[0], 200.0).unwrap();
    // A fonte sai, e no lugar dela ficam os 2 Ω.
    b.c.replace(b.supply, Resistor(2.0)).unwrap();
    b.c.step(1e-6).unwrap();
    close("I(0+)", b.now().amps, -5.0, MA);
    close("T(0+)", b.now().torque, -0.5, NM);
    close("energia", b.c.stored(), 200.0, 0.01);
    let dt = 0.01;
    let (mut outside, mut inside) = (0.0, 0.0);
    let watts = |b: &Bench| (b.given().abs(), b.now().copper);
    let mut before = watts(&b);
    for step in 1..=6000 {
        b.c.step(dt).unwrap();
        let after = watts(&b);
        outside += dt * (before.0 + after.0) / 2.0;
        inside += dt * (before.1 + after.1) / 2.0;
        before = after;
        if step == 400 {
            close("ω a 1 τ", b.now().speed, 200.0 * (-1.0_f64).exp(), RAD);
        }
    }
    close("fora", outside, 100.0, 0.01);
    close("armadura", inside, 100.0, 0.01);
    close("parado", b.now().speed, 0.0, RAD);
}

#[test]
fn d18_excitacao_em_derivacao() {
    let mut c = Circuit::default();
    let (plus, zero) = (c.node(None), c.node(Some(Dc(0.0))));
    let supply = c.connect(plus, zero, Voltage(Dc(24.0))).unwrap();
    // O interruptor do campo é uma ligação que se abre.
    let field = c.node(None);
    let switch = c.connect(plus, field, Voltage(Dc(0.0))).unwrap();
    // 0,5 N·m/A² com 0,2 A de campo são 0,1 V·s: a 200 rad/s, 20 V.
    let rotor = Rotor {
        ohms: 2.0,
        field: Field::Wound {
            ohms: 120.0,
            henries: 0.0,
            per_amp: 0.5,
            rated: 0.2,
        },
    };
    let ends = [c.driven_shaft(200.0), c.node(Some(Dc(0.0)))];
    let motor = Machine::wire(&mut c, rotor, 0.0, [plus, zero], [field, zero], ends).unwrap();
    c.step(0.01).unwrap();
    let now = motor.running(&c);
    close("fcem", now.emf, 20.0, 0.001);
    close("campo", now.field_amps, 0.2, MA);
    close("armadura", now.amps, 2.0, MA);
    close("fonte", -c.reading(supply).unwrap().amps, 2.2, MA);
    assert!(!now.lost_field);
    // Sem campo não há fluxo: a corrente passa a 24 V / 2 Ω, e o binário desaparece.
    c.replace(switch, Current(0.0)).unwrap();
    c.step(0.01).unwrap();
    let now = motor.running(&c);
    assert!(now.lost_field);
    close("campo aberto", now.field_amps, 0.0, MA);
    close("sem fcem", now.emf, 0.0, 0.001);
    close("armadura sem campo", now.amps, 12.0, MA);
    close("sem binário", now.torque, 0.0, NM);
}

/// O motor série preso, com o campo e a armadura ligados num sentido ou no outro.
fn series(source: Source, [turn_armature, turn_field]: [bool; 2]) -> (Circuit, Machine) {
    let mut c = Circuit::default();
    let (plus, middle, zero) = (c.node(Some(source)), c.node(None), c.node(Some(Dc(0.0))));
    let ends = [c.driven_shaft(0.0), c.node(Some(Dc(0.0)))];
    let pair = |a, b, turned: bool| if turned { [b, a] } else { [a, b] };
    let motor = Machine::wire(
        &mut c,
        SERIES,
        0.0,
        pair(plus, middle, turn_armature),
        pair(middle, zero, turn_field),
        ends,
    );
    (c, motor.unwrap())
}

#[test]
fn d19_motor_serie() {
    // Preso, a corrente é a tensão a dividir pelos 2 Ω dos dois enrolamentos.
    for (amps, torque) in [(2.0, 0.16), (4.0, 0.64)] {
        for (turned, sign) in [
            ([false, false], 1.0),
            ([false, true], -1.0),
            ([true, false], -1.0),
            ([true, true], 1.0),
        ] {
            let (mut c, motor) = series(Dc(2.0 * amps), turned);
            c.step(0.01).unwrap();
            close("corrente", motor.running(&c).amps.abs(), amps, MA);
            close("binário", motor.running(&c).torque, sign * torque, NM);
        }
        // Trocar os fios da alimentação também não muda o sentido.
        let (mut c, motor) = series(Dc(-2.0 * amps), [false; 2]);
        c.step(0.01).unwrap();
        close("ao contrário", motor.running(&c).torque, torque, NM);
    }
}

#[test]
fn d20_universal_em_alternada() {
    let (mut c, motor) = series(sine(6.0, 50.0, 0.0), [false; 2]);
    let steps = 400;
    let mut torque = Vec::new();
    for _ in 0..steps {
        c.step(0.02 / steps as f64).unwrap();
        torque.push(motor.running(&c).torque);
    }
    let mean = torque.iter().sum::<f64>() / steps as f64;
    close("médio", mean, 0.36, NM);
    close("pico", torque.iter().copied().fold(0.0, f64::max), 0.72, NM);
    // A onda repete-se ao fim de meio período, e não antes: são 100 Hz.
    let half = steps / 2;
    for i in 0..half {
        near("100 Hz", torque[i], torque[i + half], 1e-9);
    }
    near("a meio", torque[half - 1], 0.0, 1e-6);
    near("a um quarto", torque[half / 2 - 1], 0.72, 1e-4);
    let (mut c, motor) = series(Dc(6.0), [false; 2]);
    c.step(0.01).unwrap();
    close("em contínua", motor.running(&c).torque, mean, NM);
}

#[test]
fn d75_balanco_de_energia() {
    let mut b = Bench::m24(0.0, 0.01, None);
    b.c.step(1e-9).unwrap();
    let dt = 0.005;
    let watts = |b: &Bench| (b.given(), b.now().copper);
    let (mut source, mut copper, mut before) = (0.0, 0.0, watts(&b));
    for _ in 0..400 {
        b.c.step(dt).unwrap();
        let after = watts(&b);
        source += dt * (before.0 + after.0) / 2.0;
        copper += dt * (before.1 + after.1) / 2.0;
        before = after;
    }
    let left = (-1.0_f64).exp();
    close("fonte", source, 576.0 * (1.0 - left), 0.01);
    close("cobre", copper, 288.0 * (1.0 - left * left), 0.01);
    close("veio", b.c.stored(), 288.0 * (1.0 - left).powi(2), 0.01);
    near(
        "resíduo",
        source - copper - b.c.stored(),
        0.0,
        0.01 * source,
    );
}

#[test]
fn uma_maquina_com_valores_impossiveis_nao_entra() {
    let mut c = Circuit::default();
    let (a, z) = (c.node(Some(Dc(24.0))), c.node(Some(Dc(0.0))));
    let ends = shaft(&mut c, 0.01);
    let bad = Rotor { ohms: 0.0, ..M24 };
    for (rotor, henries) in [(bad, 0.0), (M24, -1.0), (M24, f64::NAN)] {
        let motor = Machine::wire(&mut c, rotor, henries, [a, z], [0; 2], ends);
        assert_eq!(motor, Err(Error::InvalidValue));
    }
    assert_eq!(
        c.device(&ends, Curve::Load(dry(-1.0))),
        Err(Error::InvalidValue)
    );
}

#[test]
fn motor_serie_com_redutor_e_ventilador() {
    // 24 V, 2 Ω e 0,04 N·m/A², redutor 4:1 com 90 %, ventilador de 0,002 ω² à saída.
    // Em regime, 0,9 × 4 × 0,04 I² = 0,002 (ω/4)², com I = 24 / (2 + 0,04 ω).
    let missing = |speed: f64| {
        let amps = 24.0 / (2.0 + 0.04 * speed);
        0.9 * 4.0 * 0.04 * amps * amps - 0.002 * (speed / 4.0).powi(2)
    };
    let (mut low, mut high) = (0.0, 1000.0);
    for _ in 0..60 {
        let middle = (low + high) / 2.0;
        *(if missing(middle) > 0.0 {
            &mut low
        } else {
            &mut high
        }) = middle;
    }
    for dt in [0.001, 0.1] {
        let mut c = Circuit::default();
        let (plus, middle) = (c.node(Some(Dc(24.0))), c.node(None));
        let ends = shaft(&mut c, 0.01);
        let zero = ends[1];
        let motor = Machine::wire(&mut c, SERIES, 0.0, [plus, middle], [middle, zero], ends);
        let motor = motor.unwrap();
        let output = c.shaft();
        c.connect(output, zero, Capacitor(0.05)).unwrap();
        let gear = c.gear([ends[0], output, zero], 4.0, 0.9).unwrap();
        let fan = Load {
            stuck: 0.5,
            square: 0.002,
            ..Load::default()
        };
        c.device(&[output, zero], Curve::Load(fan)).unwrap();
        for _ in 0..(60.0 / dt) as usize {
            c.step(dt).unwrap();
        }
        let now = motor.running(&c);
        close("ω", now.speed, low, RAD);
        close("I", now.amps, 24.0 / (2.0 + 0.04 * low), MA);
        let [a, b] = c.windings(gear).unwrap();
        close(
            "perdas",
            a.volts * a.amps + b.volts * b.amps,
            0.1 * now.shaft_watts(),
            W,
        );
        // Tudo o que a fonte dá sai no cobre e no veio.
        close("potência", 24.0 * now.amps, now.electric_watts(), W);
    }
}
