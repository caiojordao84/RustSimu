//! Máquinas de alternada e arranque: os ensaios D21 a D30 de `Lote-D-criterios.md`, na bancada.
//!
//! O A400 é o motor de referência do documento: 400 V, quatro polos, 0,2 kg·m², 60 A de linha em
//! triângulo, e 30 N·m em triângulo ou 10 N·m em estrela até 120 rad/s. Só existe aqui: cada
//! enrolamento é uma impedância fixa na rede, e o binário sai da tensão que lá chega. O motor de
//! indução a sério está também em `modelica.rs`.

use crate::comum::bancada::near;
use crate::ondas::{measure, turn, within};
use crate::veios::{close, dry, run, shaft};
use rustsimu_core::sim::solver::values::{
    mains, slip, synchronous_rpm, three_phase, Cage, Centrifugal, Circuit, Curve, Element::*, Load,
    Motor, Source::Dc, Synchronism, Winding,
};
use std::f64::consts::{PI, SQRT_2, TAU};

const RPM: f64 = PI / 30.0;
const CLOSED: f64 = 1e-6;
const OPEN: f64 = 1e9;
/// Um motor de quatro polos com os valores do exemplo do Modelica.
pub const FOUR_POLES: Cage = Cage {
    magnetizing: 0.009_225_332,
    leakage: 0.000_323_964,
    ohms: 0.04,
    pairs: 2,
};
pub const STATOR: (f64, f64) = (0.03, 0.000_323_964);

#[test]
fn d21_velocidade_sincrona() {
    for (hz, poles, rpm) in [(50.0, 4, 1500.0), (60.0, 4, 1800.0), (50.0, 6, 1000.0)] {
        assert_eq!(synchronous_rpm(hz, poles), rpm);
    }
    // Sem carga nem atrito, o motor chega lá.
    for (hz, pairs) in [(50.0, 2), (60.0, 2), (50.0, 3)] {
        let mut c = Circuit::default();
        let ends = shaft(&mut c, 0.3);
        let motor = induction(
            &mut c,
            Cage {
                pairs,
                ..FOUR_POLES
            },
            hz,
            false,
            ends,
        );
        run(&mut c, 0.6, 600);
        close(
            "rpm",
            motor.speed(&c) / RPM,
            synchronous_rpm(hz, 2 * pairs),
            0.1,
        );
    }
}

/// Com pouca inércia, este motor de seis polos oscila muito antes de acertar a rotação. Os valores
/// são de uma conta à parte: os fluxos em eixos parados, por Runge-Kutta, com passos de 20 µs.
#[test]
fn com_pouca_inercia_o_motor_oscila() {
    let mut c = Circuit::default();
    let ends = shaft(&mut c, 0.05);
    let six = Cage {
        pairs: 3,
        ..FOUR_POLES
    };
    let motor = induction(&mut c, six, 50.0, false, ends);
    for rpm in [1382.8, 1274.7, 1016.0, 748.7, 614.7] {
        run(&mut c, 0.3, 1500);
        near("rpm", motor.speed(&c) / RPM, rpm, 0.2);
    }
}

/// O motor de indução em triângulo, com 100 V em cada enrolamento. Com `swapped`, L2 e L3 trocam.
fn induction(c: &mut Circuit, cage: Cage, hz: f64, swapped: bool, ends: [usize; 2]) -> Motor {
    let [a, b, d] = mains(100.0 / 3.0_f64.sqrt(), hz);
    let nodes = if swapped { [a, d, b] } else { [a, b, d] }.map(|s| c.node(Some(s)));
    let phases = three_phase(STATOR.0, STATOR.1);
    let windings = [0, 1, 2].map(|i| (phases[i], [nodes[i], nodes[(i + 1) % 3]]));
    Motor::wire(c, &windings, cage, None, ends).unwrap()
}

#[test]
fn d22_escorregamento() {
    let winding = three_phase(STATOR.0, STATOR.1)[0];
    for (rpm, expected) in [(0.0, 1.0), (1440.0, 0.04), (1500.0, 0.0), (1530.0, -0.02)] {
        near("s", slip(1500.0, rpm), expected, 1e-12);
        let steady = FOUR_POLES.steady(&winding, 100.0, 50.0, rpm * RPM);
        near("s", steady.slip, expected, 1e-9);
        // A máquina no tempo, com o veio obrigado, dá em média o mesmo que o esquema equivalente.
        let mut c = Circuit::default();
        let ends = [c.driven_shaft(rpm * RPM), c.node(Some(Dc(0.0)))];
        let motor = induction(&mut c, FOUR_POLES, 50.0, false, ends);
        // Parado, o fluxo contínuo de quando se liga cai para 1/e a cada 0,54 s.
        run(&mut c, 4.0, 4000);
        // O passo curto da medição, até sair o erro de fase do mais comprido.
        run(&mut c, 1.0, 5000);
        let (mut torque, mut squares) = (0.0, 0.0);
        for _ in 0..100 {
            c.step(0.0002).unwrap();
            torque += motor.torque(&c) / 100.0;
            squares += motor.amps(&c, 0).powi(2) / 100.0;
        }
        close("binário", torque, steady.torque, 0.05);
        close("corrente", squares.sqrt(), steady.amps, 0.01);
        // Acima do sincronismo, o binário opõe-se à rotação, e a potência volta à rede.
        assert_eq!(torque < -1.0, rpm > 1500.0, "{torque} N·m a {rpm} rpm");
        assert_eq!(steady.watts < 0.0, rpm > 1500.0);
    }
    close(
        "frequência no rotor",
        50.0 * slip(1500.0, 1440.0),
        2.0,
        1e-9,
    );
}

/// O motor A400 ligado à rede e a um veio com carga.
pub struct A400 {
    pub c: Circuit,
    windings: [usize; 3],
    lines: [usize; 3],
    star: [usize; 3],
    delta: [usize; 3],
    pull: usize,
    ends: [usize; 2],
    /// O passo (s).
    pub dt: f64,
    /// Quando saiu da janela em que o binário é conhecido (s).
    left_window: Option<f64>,
}

impl A400 {
    fn new(load: Load) -> Self {
        Self::supplied(load, 1.0)
    }

    /// Com uma parte da tensão da rede.
    pub fn supplied(load: Load, share: f64) -> Self {
        let mut c = Circuit::default();
        let supply = mains(share * 400.0 / 3.0_f64.sqrt(), 50.0).map(|s| c.node(Some(s)));
        let (from, to) = ([0; 3].map(|_| c.node(None)), [0; 3].map(|_| c.node(None)));
        let middle = c.node(None);
        let mut join = |a, b, ohms| c.connect(a, b, Resistor(ohms)).unwrap();
        // 60 A de linha em triângulo são 60/√3 A em cada enrolamento a 400 V.
        let ohms = 400.0 * 3.0_f64.sqrt() / 60.0;
        let windings = [0, 1, 2].map(|i| join(from[i], to[i], ohms));
        let lines = [0, 1, 2].map(|i| join(supply[i], from[i], CLOSED));
        let star = [0, 1, 2].map(|i| join(to[i], middle, OPEN));
        let delta = [0, 1, 2].map(|i| join(to[i], from[(i + 1) % 3], OPEN));
        let ends = shaft(&mut c, 0.2);
        c.device(&ends, Curve::Load(load)).unwrap();
        let pull = c.connect(ends[1], ends[0], Current(0.0)).unwrap();
        Self {
            c,
            windings,
            lines,
            star,
            delta,
            pull,
            ends,
            dt: 0.0005,
            left_window: None,
        }
    }

    pub fn switch(&mut self, star: bool, delta: bool) {
        assert!(!(star && delta), "estrela e triângulo ao mesmo tempo");
        for (contacts, closed) in [(self.star, star), (self.delta, delta)] {
            for contact in contacts {
                let ohms = if closed { CLOSED } else { OPEN };
                self.c.replace(contact, Resistor(ohms)).unwrap();
            }
        }
    }

    /// O valor eficaz de três grandezas equilibradas, num só instante.
    fn rms(&self, branches: [usize; 3], amps: bool) -> f64 {
        let [a, b, d] = branches.map(|x| {
            let r = self.c.reading(x).unwrap();
            if amps {
                r.amps
            } else {
                r.volts
            }
        });
        ((2.0 * a - b - d) / 3.0).hypot((b - d) / 3.0_f64.sqrt()) / SQRT_2
    }

    fn winding_volts(&self) -> f64 {
        self.rms(self.windings, false)
    }

    pub fn line_amps(&self) -> f64 {
        self.rms(self.lines, true)
    }

    pub fn torque(&self) -> f64 {
        30.0 * (self.winding_volts() / 400.0).powi(2)
    }

    pub fn speed(&self) -> f64 {
        self.c.volts(self.ends[0])
    }

    pub fn run(&mut self, seconds: f64) {
        for _ in 0..(seconds / self.dt).round() as usize {
            // Passada a janela, o perfil não diz o binário: o ensaio acaba aí.
            if self.speed() >= 120.0 && self.left_window.is_none() {
                self.left_window = Some(self.c.seconds());
            }
            let torque = if self.left_window.is_some() {
                0.0
            } else {
                self.torque()
            };
            self.c.replace(self.pull, Current(torque)).unwrap();
            self.c.step(self.dt).unwrap();
        }
    }
}

#[test]
fn d23_arranque_direto() {
    let mut m = A400::new(dry(10.0));
    m.switch(false, true);
    m.run(2.0 * m.dt);
    close("linha", m.line_amps(), 60.0, 0.001);
    let (speed, start) = (m.speed(), m.c.seconds());
    m.run(0.5);
    close(
        "α",
        (m.speed() - speed) / (m.c.seconds() - start),
        100.0,
        0.01,
    );
    m.run(1.0);
    // Um passo de atraso a ligar, e outro a dar por isso.
    near("120 rad/s", m.left_window.unwrap(), 1.2, 2.0 * m.dt);
}

#[test]
fn d24_estrela_contra_triangulo() {
    for (delta, volts, amps, torque) in [(false, 230.94, 20.0, 10.0), (true, 400.0, 60.0, 30.0)] {
        let mut m = A400::new(dry(100.0));
        m.switch(!delta, delta);
        m.run(0.01);
        close("enrolamento", m.winding_volts(), volts, 0.001);
        close("linha", m.line_amps(), amps, 0.001);
        close("binário", m.torque(), torque, 0.001);
        near("parado", m.speed(), 0.0, 1e-6);
    }
}

#[test]
fn d25_falha_de_arranque_em_estrela() {
    let load = Load {
        stuck: 12.0,
        dry: 5.0,
        ..Load::default()
    };
    let mut m = A400::new(load);
    m.switch(true, false);
    m.run(3.0);
    near("em estrela", m.speed(), 0.0, 1e-6);
    near("ângulo", m.c.angle(m.ends[0]).unwrap(), 0.0, 1e-5);
    m.switch(false, true);
    m.run(0.5);
    close("em triângulo", m.speed(), 0.5 * (30.0 - 5.0) / 0.2, 0.01);
}

#[test]
fn d26_transicao_aberta() {
    let mut m = A400::new(Load::default());
    m.switch(true, false);
    m.run(1.0);
    close("fim da estrela", m.speed(), 50.0, 0.01);
    m.switch(false, false);
    m.run(0.05);
    near("sem corrente", m.line_amps(), 0.0, 1e-3);
    close("fim do intervalo", m.speed(), 50.0, 0.01);
    m.switch(false, true);
    m.run(0.2);
    close("aos 1,25 s", m.speed(), 80.0, 0.01);
}

#[test]
fn d26_o_pico_so_se_ve_no_modelo_dinamico() {
    // O motor de indução, com 50 ms aberto: o veio não salta, e a corrente da ligação em triângulo
    // passa muito da que o regime pede à mesma velocidade.
    let mut c = Circuit::default();
    let ends = shaft(&mut c, 0.58);
    let supply = mains(100.0 / 3.0_f64.sqrt(), 50.0).map(|s| c.node(Some(s)));
    let to = [0; 3].map(|_| c.node(None));
    let middle = c.node(None);
    let star = to.map(|n| c.connect(n, middle, Resistor(1e-5)).unwrap());
    let delta = [0, 1, 2].map(|i| {
        let across = supply[(i + 1) % 3];
        c.connect(to[i], across, Resistor(1e5)).unwrap()
    });
    let phases = three_phase(STATOR.0, STATOR.1);
    let windings = [0, 1, 2].map(|i| (phases[i], [supply[i], to[i]]));
    let motor = Motor::wire(&mut c, &windings, FOUR_POLES, None, ends).unwrap();
    run(&mut c, 1.0, 2000);
    let before = motor.speed(&c);
    for s in star {
        c.replace(s, Resistor(1e5)).unwrap();
    }
    let mut last = before;
    for _ in 0..100 {
        c.step(0.0005).unwrap();
        assert!((motor.speed(&c) - last).abs() < 0.5, "o veio saltou");
        last = motor.speed(&c);
    }
    near("sem alimentação", last, before, 0.01 * before);
    for d in delta {
        c.replace(d, Resistor(1e-5)).unwrap();
    }
    let mut peak = 0.0_f64;
    for _ in 0..200 {
        c.step(0.0001).unwrap();
        peak = peak.max(motor.amps(&c, 0).abs());
    }
    let steady = FOUR_POLES.steady(&phases[0], 100.0, 50.0, last);
    assert!(peak > 1.2 * SQRT_2 * steady.amps, "{peak} A de pico");
}

/// Um motor monofásico de 110 V e 60 Hz, quatro polos, com o enrolamento de arranque a 90°.
/// A corrente dele vai à frente, e o campo roda dele para o principal: no sentido positivo.
struct Single {
    c: Circuit,
    motor: Motor,
    capacitor: usize,
    ends: [usize; 2],
    supply: usize,
}

impl Single {
    fn new(speed: Option<f64>, microfarads: f64) -> Self {
        let omega = TAU * 60.0;
        let main = Winding {
            degrees: 0.0,
            turns: 1.0,
            ohms: 2.02,
            leakage: 2.79 / omega,
        };
        let auxiliary = Winding {
            degrees: -90.0,
            turns: 1.18,
            ohms: 7.14,
            leakage: 3.22 / omega,
        };
        let cage = Cage {
            magnetizing: 66.8 / omega,
            leakage: 2.12 / omega,
            ohms: 4.12,
            pairs: 2,
        };
        let mut c = Circuit::default();
        let zero = c.node(Some(Dc(0.0)));
        let supply = c.node(Some(crate::ondas::sine(110.0, 60.0, 0.0)));
        let after = c.node(None);
        // O condensador e o interruptor são um ramo só: aberto, é uma corrente nula.
        let capacitor = c.connect(supply, after, Capacitor(microfarads * 1e-6));
        let ends = match speed {
            Some(speed) => [c.driven_shaft(speed), zero],
            None => shaft(&mut c, 0.0146),
        };
        let windings = [(main, [supply, zero]), (auxiliary, [after, zero])];
        let motor = Motor::wire(&mut c, &windings, cage, None, ends).unwrap();
        Self {
            c,
            motor,
            capacitor: capacitor.unwrap(),
            ends,
            supply,
        }
    }

    fn connect(&mut self, closed: bool, microfarads: f64) {
        let branch = if closed {
            Capacitor(microfarads * 1e-6)
        } else {
            Current(0.0)
        };
        self.c.replace(self.capacitor, branch).unwrap();
    }

    /// O binário médio e o valor eficaz da corrente de arranque, num período.
    fn cycle(&mut self) -> (f64, f64) {
        let (mut torque, mut squares) = (0.0, 0.0);
        for _ in 0..50 {
            self.c.step(1.0 / 60.0 / 50.0).unwrap();
            torque += self.motor.torque(&self.c) / 50.0;
            squares += self.motor.amps(&self.c, 1).powi(2) / 50.0;
        }
        (torque, squares.sqrt())
    }
}

fn centrifugal() -> Centrifugal {
    Centrifugal {
        opens: 1125.0 * RPM,
        closes: 900.0 * RPM,
        closed: true,
    }
}

#[test]
fn d27_interruptor_centrifugo() {
    for way in [1.0, -1.0] {
        let mut switch = centrifugal();
        for (rpm, closed) in [(0.0, true), (1200.0, false), (950.0, false), (850.0, true)] {
            assert_eq!(switch.follow(way * rpm * RPM), closed, "a {rpm} rpm");
            // E a corrente do ramo segue-o. O condensador de marcha fica sempre ligado.
            for permanent in [false, true] {
                let mut m = Single::new(Some(way * rpm * RPM), 150.0);
                m.connect(closed || permanent, 150.0);
                run(&mut m.c, 0.1, 300);
                let amps = m.cycle().1;
                assert_eq!(amps > 0.5, closed || permanent, "{amps} A a {rpm} rpm");
            }
        }
    }
}

#[test]
fn d27_arranque_monofasico() {
    let mut m = Single::new(None, 180.0);
    m.c.device(&m.ends, Curve::Load(dry(0.5))).unwrap();
    let mut switch = centrifugal();
    let mut opened = None;
    for _ in 0..3000 {
        m.c.step(1.0 / 60.0 / 50.0).unwrap();
        let was = switch.closed;
        if switch.follow(m.motor.speed(&m.c)) != was {
            m.connect(switch.closed, 180.0);
            assert!(opened.replace(m.c.seconds()).is_none(), "abriu e fechou");
        }
    }
    assert!(opened.is_some(), "não chegou às 1125 rpm");
    let rpm = m.motor.speed(&m.c) / RPM;
    assert!((1700.0..1800.0).contains(&rpm), "{rpm} rpm sem o arranque");
}

#[test]
fn d28_condensador_de_marcha() {
    let mut c = Circuit::default();
    let (a, z) = (
        c.node(Some(crate::ondas::sine(100.0, 50.0, 0.0))),
        c.node(Some(Dc(0.0))),
    );
    let branch = c.connect(a, z, Capacitor(20e-6)).unwrap();
    let [m] = measure(&mut c, 50.0, (5, 2, 400), |c| [c.reading(branch).unwrap()]);
    within("corrente", m.amps.rms, 0.62832, 0.005);
    near("avanço", turn(m.amps.degrees, m.volts.degrees), 90.0, 1.0);
    c.replace(branch, Current(0.0)).unwrap();
    c.step(0.001).unwrap();
    assert_eq!(c.reading(branch).unwrap().amps, 0.0);
    // Só com o enrolamento principal, um motor parado não arranca, para nenhum dos lados.
    let mut m = Single::new(Some(0.0), 40.0);
    let (with, _) = {
        run(&mut m.c, 0.3, 900);
        m.cycle()
    };
    assert!(with > 0.1, "{with} N·m com o condensador");
    m.connect(false, 40.0);
    run(&mut m.c, 0.5, 1500);
    let (torque, amps) = m.cycle();
    near("binário", torque, 0.0, 0.001);
    near("ramo aberto", amps, 0.0, 1e-9);
    let main = m.motor.amps(&m.c, 0).abs();
    assert!(m.c.volts(m.supply).is_finite() && main < 100.0);
}

/// Um motor síncrono de quatro polos a 400 V, com 20 N·m de binário máximo e gaiola de arranque.
struct Synchronous {
    c: Circuit,
    motor: Motor,
    load: usize,
}

const VOLTS: f64 = 230.940_107_7;
const EMF: f64 = 230.0;
/// Quanto a tensão de L1 vai à frente do ângulo do rotor, com o ângulo de carga a zero.
const AHEAD: f64 = PI;

impl Synchronous {
    /// A reatância que dá T = 20 sen δ.
    fn reactance() -> f64 {
        3.0 * VOLTS * EMF / (20.0 * 1500.0 * RPM)
    }

    fn cage() -> Cage {
        Cage {
            magnetizing: 0.9 * Self::reactance() / (TAU * 50.0),
            leakage: 0.0,
            ohms: 3.0,
            pairs: 2,
        }
    }

    /// Parado, sem campo, com uma carga ligada ao veio.
    fn new(torque: f64) -> Self {
        let mut c = Circuit::default();
        let ends = shaft(&mut c, 0.02);
        let load = c.device(&ends, Curve::Load(dry(torque))).unwrap();
        let supply = mains(VOLTS, 50.0).map(|s| c.node(Some(s)));
        let middle = c.node(None);
        let leakage = 0.1 * Self::reactance() / (TAU * 50.0);
        let phases = three_phase(0.05, leakage);
        let windings = [0, 1, 2].map(|i| (phases[i], [supply[i], middle]));
        let motor = Motor::wire(&mut c, &windings, Self::cage(), Some(0.0), ends).unwrap();
        Self { c, motor, load }
    }

    /// Arranca pela gaiola e, já perto da velocidade, liga o campo.
    fn synchronized() -> Self {
        let mut m = Self::new(2.0);
        run(&mut m.c, 2.0, 2000);
        let slow = m.motor.speed(&m.c) / RPM;
        assert!((1300.0..1499.0).contains(&slow), "{slow} rpm sem campo");
        let field = Self::cage().field_for(EMF, 50.0);
        m.motor.excite(&mut m.c, field).unwrap();
        run(&mut m.c, 4.0, 4000);
        m
    }

    /// Quanto o rotor vai atrás da tensão, em ângulo elétrico (rad), a contar todas as voltas.
    fn angle(&self) -> f64 {
        TAU * 50.0 * self.c.seconds() - AHEAD - self.motor.turned(&self.c)
    }
}

#[test]
fn d29_sincrono_em_carga() {
    let mut m = Synchronous::synchronized();
    // Os dois ângulos com solução estável; o de 150° não o é, e o rotor não fica lá.
    for (torque, degrees) in [(2.0, 5.739), (10.0, 30.0)] {
        m.c.load(m.load, dry(torque)).unwrap();
        let mut sync = Synchronism::default();
        for _ in 0..4000 {
            m.c.step(0.001).unwrap();
            assert!(!sync.follow(m.angle(), 0.0), "perdeu-o com {torque} N·m");
        }
        let (mut angle, mut speed, mut given, mut squares) = (0.0, 0.0, 0.0, 0.0);
        for _ in 0..200 {
            m.c.step(0.001).unwrap();
            angle += m.angle() / 200.0;
            speed += m.motor.speed(&m.c) / 200.0;
            given += m.motor.torque(&m.c) / 200.0;
            squares += m.motor.amps(&m.c, 0).powi(2) / 200.0;
        }
        near("δ", angle.to_degrees().rem_euclid(360.0), degrees, 0.3);
        close("rotação", speed / RPM, 1500.0, 0.1);
        close("binário", given, torque, 0.01);
        // A corrente sai do triângulo das tensões: |V − E∠−δ| / X.
        let (sin, cos) = degrees.to_radians().sin_cos();
        let amps = (VOLTS - EMF * cos).hypot(EMF * sin) / Synchronous::reactance();
        near("corrente", squares.sqrt(), amps, 0.01 * amps);
    }
    // 22 N·m passam dos 20: já não há ângulo que chegue.
    m.c.load(m.load, dry(22.0)).unwrap();
    let mut sync = Synchronism::default();
    let lost = (0..3000).any(|_| {
        m.c.step(0.001).unwrap();
        sync.follow(m.angle(), 0.0)
    });
    assert!(lost, "não deu pela perda de sincronismo");
}

#[test]
fn um_excesso_curto_nao_perde_o_sincronismo() {
    // 22 N·m durante 20 ms, e depois outra vez 10: o rotor atrasa-se, mas volta.
    let mut m = Synchronous::synchronized();
    let mut sync = Synchronism::default();
    for (torque, steps) in [(10.0, 2000), (22.0, 20), (10.0, 2000)] {
        m.c.load(m.load, dry(torque)).unwrap();
        for _ in 0..steps {
            m.c.step(0.001).unwrap();
            assert!(!sync.follow(m.angle(), 0.0));
        }
    }
    near("δ", m.angle().to_degrees().rem_euclid(360.0), 30.0, 0.5);
}

#[test]
fn d30_inversao_de_fases() {
    // Em repouso, trocar L2 e L3 dá o mesmo binário ao contrário, instante a instante.
    let start = |swapped| {
        let mut c = Circuit::default();
        let ends = shaft(&mut c, 0.58);
        let motor = induction(&mut c, FOUR_POLES, 50.0, swapped, ends);
        let mut torque = Vec::new();
        for _ in 0..100 {
            c.step(0.0002).unwrap();
            torque.push(motor.torque(&c));
        }
        (torque, motor.speed(&c))
    };
    let ((forward, speed), (backward, other)) = (start(false), start(true));
    for (a, b) in forward.iter().zip(&backward) {
        near("binário", *a, -b, 1e-6 * 600.0);
    }
    assert!(speed > 1.0 && (speed + other).abs() < 1e-6 * speed);

    // Em andamento, o veio trava, passa por zero e arranca para o outro lado.
    let mut c = Circuit::default();
    let ends = shaft(&mut c, 0.1);
    let [l1, l2, l3] = mains(100.0 / 3.0_f64.sqrt(), 50.0).map(|s| c.node(Some(s)));
    let from = [l1, c.node(None), c.node(None)];
    let contacts = [(l2, 1, 1e-5), (l3, 2, 1e-5), (l3, 1, 1e5), (l2, 2, 1e5)]
        .map(|(a, b, ohms)| c.connect(a, from[b], Resistor(ohms)).unwrap());
    let phases = three_phase(STATOR.0, STATOR.1);
    let windings = [0, 1, 2].map(|i| (phases[i], [from[i], from[(i + 1) % 3]]));
    let motor = Motor::wire(&mut c, &windings, FOUR_POLES, None, ends).unwrap();
    run(&mut c, 0.6, 1200);
    close("para a frente", motor.speed(&c) / RPM, 1500.0, 0.1);
    for (contact, ohms) in contacts.into_iter().zip([1e5, 1e5, 1e-5, 1e-5]) {
        c.replace(contact, Resistor(ohms)).unwrap();
    }
    let (mut last, mut slow) = (motor.speed(&c), 0);
    for _ in 0..3000 {
        c.step(0.0005).unwrap();
        let now = motor.speed(&c);
        // Nenhum passo muda mais do que o binário e a inércia deixam.
        let most = 2000.0 / 0.1 * 0.0005;
        assert!((now - last).abs() < most, "saltou de {last} para {now}");
        slow += usize::from(now.abs() < 20.0);
        last = now;
    }
    assert!(slow > 3, "não se viu passar por zero");
    close("para trás", last / RPM, -1500.0, 0.1);
}

#[test]
fn o_sincronismo_perde_se_num_polo_e_nao_volta() {
    let follow = |degrees: &[f64]| {
        let mut sync = Synchronism::default();
        let turns = degrees.iter().map(|d| sync.follow(d.to_radians(), 0.0));
        turns.collect::<Vec<_>>()
    };
    assert_eq!(follow(&[30.0, 209.0, 30.0]), [false, false, false]);
    assert_eq!(follow(&[30.0, 211.0, 30.0]), [false, true, true]);
    assert_eq!(follow(&[30.0, -151.0]), [false, true]);
}

#[test]
fn valores_que_nao_servem_sao_recusados() {
    let wire = |ohms: f64, cage: Cage, field: Option<f64>| {
        let mut c = Circuit::default();
        let ends = shaft(&mut c, 0.1);
        let windings = three_phase(ohms, 0.001).map(|w| (w, ends));
        Motor::wire(&mut c, &windings, cage, field, ends).is_ok()
    };
    assert!(wire(1.0, FOUR_POLES, None) && wire(1.0, FOUR_POLES, Some(1.0)));
    for ohms in [0.0, -1.0, f64::NAN] {
        assert!(!wire(ohms, FOUR_POLES, None));
        assert!(!wire(1.0, Cage { ohms, ..FOUR_POLES }, None));
        let magnetizing = ohms;
        assert!(!wire(
            1.0,
            Cage {
                magnetizing,
                ..FOUR_POLES
            },
            None
        ));
    }
    assert!(!wire(
        1.0,
        Cage {
            pairs: 0,
            ..FOUR_POLES
        },
        None
    ));
    assert!(!wire(1.0, FOUR_POLES, Some(f64::INFINITY)));
}
