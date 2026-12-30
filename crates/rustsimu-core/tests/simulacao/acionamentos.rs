//! Variadores, arrancadores, motor de passo e relé de estado sólido: os ensaios D51 a D60 de
//! `Lote-D-criterios.md`, na bancada.

use crate::comando_no_tempo::contact;
use crate::comum::bancada::near;
use crate::disparo::thyristor;
use crate::maquinas_ca::{A400, FOUR_POLES, STATOR};
use crate::ondas::{measure, sine, within};
use crate::veios::{close, dry, run, shaft};
use rustsimu_core::sim::solver::control::{
    next, Firing, Inverter, PhaseMonitor, Ramp, SoftStart, StepDriver, VoltsPerHertz,
};
use rustsimu_core::sim::solver::values::{
    synchronous_rpm, three_phase, Circuit, Curve,
    Element::*,
    Field, Load, Machine, Motor, Rotor,
    Source::{Dc, Step},
    Stepper,
};
use std::f64::consts::{PI, TAU};

const RPM: f64 = PI / 30.0;

#[test]
fn d51_limitador_de_arranque() {
    let bench = |ohms: f64, speed: f64| {
        let mut c = Circuit::default();
        let [supply, zero] = [24.0, 0.0].map(|v| c.node(Some(Dc(v))));
        let inside = c.node(None);
        // Zero ohms é o contacto que tira a resistência.
        let limiter = c.connect(supply, inside, Resistor(ohms.max(1e-9))).unwrap();
        let ends = [c.driven_shaft(speed), zero];
        let rotor = Rotor {
            ohms: 2.0,
            field: Field::Magnet(0.1),
        };
        Machine::wire(&mut c, rotor, 0.0, [inside, zero], [zero; 2], ends).unwrap();
        c.step(0.001).unwrap();
        c.reading(limiter).unwrap()
    };
    for (ohms, amps) in [(4.0, 4.0), (2.0, 6.0), (0.0, 12.0)] {
        close("bloqueado", bench(ohms, 0.0).amps, amps, 0.001);
        // A 100 rad/s a fcem é de 10 V.
        close(
            "a rodar",
            bench(ohms, 100.0).amps,
            14.0 / (2.0 + ohms),
            0.001,
        );
    }
    let r = bench(4.0, 0.0);
    close("dissipado", r.volts * r.amps, 64.0, 0.01);
}

#[test]
fn d52_arrancador_suave() {
    for (share, amps, torque) in [(0.5, 30.0, 7.5), (0.75, 45.0, 16.875), (1.0, 60.0, 30.0)] {
        let mut m = A400::supplied(dry(100.0), share);
        m.switch(false, true);
        run(&mut m.c, 0.01, 20);
        close("linha", m.line_amps(), amps, 0.001);
        close("binário", m.torque(), torque, 0.001);
    }
}

#[test]
fn d53_rampa_e_contacto_de_passagem() {
    for limit in [0.001, 0.13, 10.0_f64] {
        let mut starter = SoftStart::new(0.4, 3.0).unwrap();
        let mut now = 0.0;
        let mut go = |s: &mut SoftStart, until: f64, allowed: bool, fault: bool| {
            let mut closed = None;
            s.follow(true, allowed, fault, 0.0);
            while until - now > 1e-12 {
                let dt = next(limit.min(until - now), &[s.due()]);
                now += dt;
                s.follow(true, allowed, fault, dt);
                closed = closed.or(s.bypass().then_some(now));
            }
            closed
        };
        assert_eq!(starter.share(), 0.0);
        assert_eq!(go(&mut starter, 1.5, true, false), None);
        near("a meio", starter.share(), 0.7, 1e-9);
        let closed = go(&mut starter, 4.0, true, false).unwrap();
        near("fecha", closed, 3.0, 1e-9);
        // Uma falha já em regime abre o contacto e tira a saída.
        go(&mut starter, 4.1, true, true);
        assert!(!starter.bypass() && starter.share() == 0.0);
        // Sem autorização, espera; dada, fecha.
        starter.reset();
        now_reset(&mut starter);
        assert_eq!(go(&mut starter, 8.0, false, false), None);
        near("fim da rampa", starter.share(), 1.0, 1e-9);
        assert!(go(&mut starter, 8.1, true, false).is_some());
    }
}

/// Para e volta a mandar arrancar, do princípio da rampa.
fn now_reset(starter: &mut SoftStart) {
    starter.follow(false, false, false, 0.0);
    assert_eq!(starter.share(), 0.0);
}

#[test]
fn d53_falha_antes_do_fim_deixa_a_saida_sem_tensao() {
    // A saída do arrancador e o contacto vão dar à mesma carga: os dois têm de cortar.
    let mut c = Circuit::default();
    let supply = c.node(Some(Dc(100.0)));
    let zero = c.node(Some(Dc(0.0)));
    let [inside, load] = [c.node(None), c.node(None)];
    let source = c.connect(inside, zero, Voltage(Dc(0.0))).unwrap();
    let output = c.connect(inside, load, contact(false)).unwrap();
    let bypass = c.connect(supply, load, contact(false)).unwrap();
    c.connect(load, zero, Resistor(10.0)).unwrap();
    let mut starter = SoftStart::new(0.4, 3.0).unwrap();
    for i in 0..500 {
        let now = f64::from(i) * 0.01;
        starter.follow(true, true, (2.9..2.95).contains(&now), 0.01);
        assert!(!starter.bypass(), "fechou aos {now} s");
        c.replace(source, Voltage(Dc(100.0 * starter.share())))
            .unwrap();
        c.replace(output, contact(starter.share() > 0.0)).unwrap();
        c.replace(bypass, contact(starter.bypass())).unwrap();
        c.step(0.01).unwrap();
        if now < 2.89 {
            near("saída", c.volts(load), 100.0 * starter.share(), 0.01);
        }
    }
    assert!(starter.fault());
    near("saída", c.volts(load), 0.0, 1e-3);
}

fn law(volts: f64) -> VoltsPerHertz {
    VoltsPerHertz {
        volts,
        hz: 50.0,
        boost: 0.0,
        ceiling: volts,
    }
}

#[test]
fn d54_tensao_e_frequencia() {
    for (hz, volts, rpm) in [
        (25.0, 200.0, 750.0),
        (50.0, 400.0, 1500.0),
        (60.0, 400.0, 1800.0),
    ] {
        let mut drive = Inverter::new(law(400.0), 60.0, 1e6, 1e6).unwrap();
        drive.follow(hz, 0.01);
        near("tensão", drive.volts(), volts, 1e-9);
        assert_eq!(synchronous_rpm(drive.hz(), 4), rpm);
        // A onda que sai: valor eficaz entre linhas, e a ordem das fases.
        let steps = 400;
        let dt = 1.0 / hz / f64::from(steps);
        let mut squares = 0.0;
        let mut before: Option<[f64; 3]> = None;
        for _ in 0..steps {
            let v = drive.follow(hz, dt).map(|p| p[1]);
            squares += (v[0] - v[1]).powi(2) / f64::from(steps);
            near("soma", v.iter().sum(), 0.0, 1e-9);
            assert!(before.is_none_or(|b| !PhaseMonitor::is_reversed(b, v)));
            before = Some(v);
        }
        near("eficaz", squares.sqrt(), volts, 0.001 * volts);
    }
    // Numa rampa de 10 Hz/s, ao fim de t segundos passaram 5·t² voltas, com passos de 1 s.
    let mut drive = Inverter::new(law(400.0), 60.0, 10.0, 10.0).unwrap();
    for _ in 0..5 {
        let [[first, end], ..] = drive.follow(50.0, 1.0);
        near("fase no fim", end, 0.0, 1e-6);
        assert!(first.abs() > 1.0);
    }
    // Acima do máximo fica no máximo; com reforço, há mais tensão a baixa frequência.
    let mut drive = Inverter::new(law(400.0), 60.0, 1e6, 1e6).unwrap();
    drive.follow(90.0, 0.01);
    assert_eq!(drive.hz(), 60.0);
    let boosted = VoltsPerHertz {
        boost: 20.0,
        ..law(400.0)
    };
    near("reforço", boosted.at(25.0), 210.0, 1e-9);
    assert_eq!((boosted.at(0.0), boosted.at(50.0)), (0.0, 400.0));
}

#[test]
fn d55_rampas() {
    for limit in [0.01, 0.37, 100.0_f64] {
        let mut ramp = Ramp::new(10.0, 20.0, 0.0).unwrap();
        let mut now = 0.0;
        for (target, until, hz) in [
            (50.0, 2.0, 20.0),
            (50.0, 5.0, 50.0),
            (0.0, 6.25, 25.0),
            (0.0, 7.5, 0.0),
            (50.0, 8.0, 5.0),
            // A inverter: desce até zero a 20 Hz/s, em 0,25 s, e sobe do outro lado a 10.
            (-50.0, 9.25, -10.0),
        ] {
            while until - now > 1e-12 {
                let dt = next(limit.min(until - now), &[ramp.due(target)]);
                ramp.follow(target, dt);
                now += dt;
            }
            near("frequência", ramp.value(), hz, 1e-9);
        }
    }
    assert!(Ramp::new(0.0, 1.0, 0.0).is_none() && Ramp::new(1.0, f64::NAN, 0.0).is_none());
}

#[test]
fn d55_velocidade_real_e_energia_de_travagem() {
    // O motor de indução de quatro polos, em triângulo, com 100 V a 50 Hz e 0,58 kg·m².
    const INERTIA: f64 = 0.58;
    let mut c = Circuit::default();
    let ends = shaft(&mut c, INERTIA);
    let sources = [0; 3].map(|_| {
        let node = c.node(None);
        (node, c.connect(node, ends[1], Voltage(Dc(0.0))).unwrap())
    });
    let phases = three_phase(STATOR.0, STATOR.1);
    let windings = [0, 1, 2].map(|i| (phases[i], [sources[i].0, sources[(i + 1) % 3].0]));
    let motor = Motor::wire(&mut c, &windings, FOUR_POLES, None, ends).unwrap();
    let mut drive = Inverter::new(law(100.0), 50.0, 10.0, 20.0).unwrap();
    let dt = 0.001;
    // O que entra no motor, o que os enrolamentos e o rotor gastam, e o que a travagem devolve.
    let (mut given, mut lost, mut back) = (0.0, 0.0, 0.0);
    let mut top = 0.0;
    for i in 1..=7500 {
        let points = drive.follow(if i <= 5000 { 50.0 } else { 0.0 }, dt);
        for (phase, (_, branch)) in points.into_iter().zip(sources) {
            c.replace(branch, Voltage(Step(phase))).unwrap();
        }
        c.step(dt).unwrap();
        let watts: f64 = [0, 1, 2]
            .map(|k| {
                let across = c.volts(sources[k].0) - c.volts(sources[(k + 1) % 3].0);
                across * motor.amps(&c, k)
            })
            .iter()
            .sum();
        let field = TAU * drive.hz() / 2.0;
        let copper: f64 = [0, 1, 2]
            .map(|k| STATOR.0 * motor.amps(&c, k).powi(2))
            .iter()
            .sum();
        given += watts * dt;
        lost += (copper + motor.torque(&c) * (field - motor.speed(&c))) * dt;
        if i > 5000 {
            back -= watts.min(0.0) * dt;
        }
        match i {
            // Aos 2 s o campo vai a 600 rpm: o rotor vem atrás dele, porque está a acelerar.
            2000 => {
                let rpm = motor.speed(&c) / RPM;
                assert!((500.0..600.0).contains(&rpm), "{rpm} rpm aos 2 s");
            }
            5000 => top = motor.speed(&c),
            // A travar, o rotor vai à frente.
            6250 => assert!(motor.speed(&c) > field, "não está a travar"),
            _ => {}
        }
    }
    near("rpm no fim da subida", top / RPM, 1500.0, 15.0);
    let kinetic = INERTIA * top * top / 2.0;
    assert!(
        back > 0.6 * kinetic && back < kinetic,
        "devolveu {back} de {kinetic} J"
    );
    let left = INERTIA * motor.speed(&c).powi(2) / 2.0;
    near("balanço", given, lost + left, 0.02 * kinetic);
    // Em falha a saída fica sem tensão e não volta sem rearme.
    drive.trip();
    assert_eq!(drive.follow(50.0, 1.0), [[0.0; 2]; 3]);
    drive.reset();
    drive.follow(50.0, 1.0);
    near("depois do rearme", drive.hz(), 10.0, 1e-9);
}

/// Um motor de 1,8°, com o controlador a impor a corrente nas duas fases.
struct Axis {
    c: Circuit,
    driver: StepDriver,
    motor: Motor,
    feeds: [usize; 2],
    ends: [usize; 2],
    load: usize,
}

impl Axis {
    fn new(micro: u32, load: Load) -> Self {
        let mut c = Circuit::default();
        let ends = shaft(&mut c, 2e-5);
        let zero = ends[1];
        let mut feeds = [0; 2];
        let phases = [0, 1].map(|i| {
            let node = c.node(None);
            feeds[i] = c.connect(zero, node, Current(0.0)).unwrap();
            [node, zero]
        });
        let part = Stepper {
            steps: 200,
            ohms: 1.0,
            henries: 2e-3,
            torque: 0.4,
            damping: 0.01,
        };
        let motor = Motor::stepper(&mut c, part, phases, ends).unwrap();
        let load = c.device(&ends, Curve::Load(load)).unwrap();
        let driver = StepDriver::new(200, micro, 1.0).unwrap();
        let mut axis = Self {
            c,
            driver,
            motor,
            feeds,
            ends,
            load,
        };
        axis.wait(false, true, 0.2);
        axis
    }

    fn wait(&mut self, step: bool, forward: bool, seconds: f64) {
        let steps = (seconds / 0.0005).ceil();
        self.driver.follow(step, forward, true);
        for (feed, amps) in self.feeds.into_iter().zip(self.driver.phases()) {
            self.c.replace(feed, Current(amps)).unwrap();
        }
        run(&mut self.c, seconds, steps as usize);
    }

    fn pulses(&mut self, count: usize, forward: bool, period: f64) {
        for _ in 0..count {
            self.wait(true, forward, period / 2.0);
            self.wait(false, forward, period / 2.0);
        }
    }

    fn degrees(&self) -> f64 {
        self.c.angle(self.ends[0]).unwrap().to_degrees()
    }
}

#[test]
fn d56_passo_inteiro_e_sentido() {
    let mut axis = Axis::new(1, dry(0.01));
    // A passo inteiro, as duas fases têm sempre a corrente toda.
    for (i, signs) in [[1.0, 1.0], [-1.0, 1.0], [-1.0, -1.0], [1.0, -1.0]]
        .iter()
        .enumerate()
    {
        let mut driver = StepDriver::new(200, 1, 1.0).unwrap();
        for _ in 0..i {
            driver.follow(false, true, true);
            driver.follow(true, true, true);
        }
        driver.follow(false, true, true);
        for (amps, sign) in driver.phases().into_iter().zip(signs) {
            near("fase", amps, *sign, 1e-9);
        }
    }
    let start = axis.degrees();
    for (count, forward, degrees) in [(200, true, 360.0), (50, false, 270.0)] {
        axis.pulses(count, forward, 0.004);
        axis.wait(false, forward, 0.1);
        near("mandado", axis.driver.degrees(), degrees, 1e-9);
        near("rotor", axis.degrees() - start, degrees, 0.1);
    }
    // Segurar STEP não dá mais passos; sem ENABLE não conta, e as fases ficam sem corrente.
    axis.wait(true, true, 0.1);
    axis.wait(true, true, 0.1);
    assert_eq!(axis.driver.count(), 151);
    axis.driver.follow(false, true, false);
    axis.driver.follow(true, true, false);
    assert_eq!((axis.driver.count(), axis.driver.phases()), (151, [0.0; 2]));
    // Um STEP que já vinha ligado ao dar ENABLE não é um impulso.
    axis.driver.follow(true, true, true);
    assert_eq!(axis.driver.count(), 151);
}

#[test]
fn d57_micropassos() {
    let mut axis = Axis::new(16, dry(0.01));
    let start = axis.degrees();
    let (mut early, before) = (0.0, axis.driver.count());
    for i in 0..3200 {
        axis.pulses(1, true, 1.0 / 1600.0);
        if i == 1599 {
            early = axis.degrees();
        }
    }
    assert_eq!(axis.driver.count() - before, 3200);
    near("mandado", axis.driver.degrees(), 360.0, 1e-9);
    // O rotor segue o que se manda a menos de um décimo de passo inteiro.
    let gap = start + 360.0 - axis.degrees();
    assert!(gap.abs() < 0.18, "vem {gap}° atrás");
    near("rpm", (axis.degrees() - early) / 360.0 * 60.0, 30.0, 0.15);
    // A corrente das duas fases é a mesma em todos os micropassos.
    let [a, b] = axis.driver.phases();
    near("corrente", a.hypot(b), 1.0, 1e-9);
}

#[test]
fn d58_perda_de_passos() {
    // O eixo preso por mais do que o motor dá.
    let jam = Load {
        stuck: 5.0,
        dry: 5.0,
        ..Load::default()
    };
    let mut axis = Axis::new(1, jam);
    let start = axis.degrees();
    axis.pulses(100, true, 0.004);
    near("mandado", axis.driver.degrees(), 180.0, 1e-9);
    near("rotor", axis.degrees() - start, 0.0, 0.001);
    // Solto, vai para o equilíbrio mais perto, e os passos perdidos não voltam.
    axis.c.load(axis.load, dry(0.01)).unwrap();
    axis.wait(false, true, 0.2);
    let error = axis.driver.degrees() - axis.degrees();
    assert!(error > 170.0, "o erro desapareceu: {error}°");
    assert!(axis.motor.speed(&axis.c).abs() < 0.01);
    // Depressa demais, também se perdem passos sem ninguém prender o eixo.
    let mut axis = Axis::new(1, dry(0.01));
    let start = axis.degrees();
    axis.pulses(400, true, 0.0002);
    axis.wait(false, true, 0.2);
    let moved = axis.degrees() - start;
    assert!(axis.driver.degrees() - moved > 7.0, "acompanhou: {moved}°");
}

/// Um relé de estado sólido em alternada: devolve em que instantes conduz, com o comando dos 3 ms
/// a `until`, e a corrente em cada instante.
pub fn solid_state(
    firing: Firing,
    henries: Option<f64>,
    until: f64,
    dt: f64,
) -> Vec<(f64, bool, f64)> {
    let mut c = Circuit::default();
    let supply = c.node(Some(sine(230.0, 50.0, 0.0)));
    let zero = c.node(Some(Dc(0.0)));
    let [out, gate] = [c.node(None), c.node(None)];
    let pulse = c.connect(out, gate, Current(0.0)).unwrap();
    let part = Curve::Latch(thyristor(true));
    let device = c.device(&[supply, out, gate], part).unwrap();
    let after = match henries {
        Some(l) => {
            let node = c.node(None);
            c.connect(out, node, Inductor(l)).unwrap();
            node
        }
        None => out,
    };
    let load = c.connect(after, zero, Resistor(23.0)).unwrap();
    let (mut found, mut before) = (Vec::new(), 0.0);
    for i in 0..(0.04 / dt).round() as usize {
        let now = i as f64 * dt;
        let command = (0.003 - 1e-9..until - 1e-9).contains(&now);
        let fire = firing.fires(command, [before, c.volts(supply) - c.volts(out)]);
        before = c.volts(supply) - c.volts(out);
        c.replace(pulse, Current(if fire { 10e-3 } else { 0.0 }))
            .unwrap();
        c.step(dt).unwrap();
        let amps = c.reading(load).unwrap().amps;
        let on = c.is_fired(device) && amps.abs() > 0.02;
        found.push((c.seconds(), on, amps));
    }
    found
}

/// O primeiro e o último instante em que conduz.
fn conducts(found: &[(f64, bool, f64)]) -> [f64; 2] {
    let on: Vec<f64> = found.iter().filter(|f| f.1).map(|f| f.0).collect();
    [on[0], on[on.len() - 1]]
}

#[test]
fn d59_disparo_na_passagem_por_zero() {
    let dt = 0.00005;
    let [from, to] = conducts(&solid_state(Firing::ZeroCross(10.0), None, 0.013, dt));
    near("começa", from, 0.01, 0.0002);
    near("acaba", to, 0.02, 0.0002);
    // O outro tipo liga logo com o comando, e também espera pelo zero para cortar.
    let [from, to] = conducts(&solid_state(Firing::Random, None, 0.013, dt));
    near("começa", from, 0.003, 0.0002);
    near("acaba", to, 0.02, 0.0002);
}

#[test]
fn d59_carga_indutiva_espera_pelo_zero_da_corrente() {
    let (dt, henries) = (0.00005, 0.05);
    let found = solid_state(Firing::ZeroCross(10.0), Some(henries), 0.013, dt);
    let [from, to] = conducts(&found);
    near("começa", from, 0.01, 0.0002);
    // Conta à parte: a corrente ligada no zero, i(t) = Î [sen(ωt − φ) + sen φ·e^(−Rt/L)].
    let omega = 100.0 * PI;
    let angle = (omega * henries / 23.0).atan();
    let amps = |t: f64| (omega * t - angle).sin() + angle.sin() * (-23.0 * t / henries).exp();
    let (mut low, mut high) = (0.009, 0.0199);
    for _ in 0..60 {
        let middle = (low + high) / 2.0;
        if amps(middle) > 0.0 {
            low = middle;
        } else {
            high = middle;
        }
    }
    assert!(low > 0.011, "a corrente não passa do zero da tensão");
    near("acaba", to, 0.01 + low, 0.0002);
    let last = found.last().unwrap();
    near("cortado", last.2, 0.0, 1e-3);
    // Com o comando sempre ligado, a corrente passa pelos zeros e segue a conta até ao fim.
    let peak = 230.0 * 2.0_f64.sqrt() / 23.0_f64.hypot(omega * henries);
    for (now, _, found) in solid_state(Firing::ZeroCross(10.0), Some(henries), 1.0, dt) {
        if now > 0.0101 {
            near(
                "sempre ligado",
                found,
                -peak * amps(now - 0.01),
                0.02 * peak,
            );
        }
    }
}

#[test]
fn d60_fuga_no_rele_desligado() {
    for (leak, amps, volts) in [(Some(1e6), 100e-6, 10.0), (None, 0.0, 0.0)] {
        let mut c = Circuit::default();
        let supply = c.node(Some(sine(110.0, 50.0, 0.0)));
        let zero = c.node(Some(Dc(0.0)));
        let out = c.node(None);
        if let Some(ohms) = leak {
            c.connect(supply, out, Resistor(ohms)).unwrap();
        }
        let load = c.connect(out, zero, Resistor(100e3)).unwrap();
        let [m] = measure(&mut c, 50.0, (1, 2, 200), |c| [c.reading(load).unwrap()]);
        within("tensão", m.volts.rms, volts, 0.005);
        near("corrente", m.amps.rms, amps, 0.5e-6);
    }
}
