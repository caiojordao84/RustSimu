//! O automóvel: os ensaios D61 a D70 de `Lote-D-criterios.md`, na bancada.

use crate::comando_no_tempo::contact;
use crate::comum::bancada::near;
use crate::veios::{close, dry, shaft};
use rustsimu_core::sim::solver::control::{
    next, Feed, Flasher, Key, KeyTable, Lights, Limits, Probe, Relay, Sensed, ThermalSwitch,
    ToothedWheel, Wipe, Wiper,
};
use rustsimu_core::sim::solver::values::{
    Circuit, Curve, Element::*, Field, Machine, Rotor, Source::Dc, Thermistor,
};
use std::f64::consts::TAU;

#[test]
fn d61_comutador_de_ignicao() {
    let table = KeyTable::default();
    let expected = [
        (Key::Off, [false, false, false]),
        (Key::Accessories, [true, false, false]),
        (Key::Run, [true, true, false]),
        (Key::Start, [false, true, true]),
    ];
    for (key, outputs) in expected {
        assert_eq!(table.outputs(key), outputs, "{key:?}");
        let rest = if key == Key::Start { Key::Run } else { key };
        assert_eq!(key.released(), rest);
    }
    // Outra variante tem a tabela dela: esta mantém os acessórios no arranque.
    let mut other = table;
    other.0[Key::Start as usize] = [true; 3];
    assert_eq!(other.outputs(Key::Start), [true; 3]);
}

/// A bateria de 12,6 V com 20 mΩ, uma lâmpada nos bornes dela e o motor de arranque de 40 mΩ, que
/// passa ao motor do automóvel por uma roda livre.
struct Starter {
    c: Circuit,
    motor: Machine,
    battery: usize,
    bus: usize,
    contact: usize,
    engine: usize,
    shaft: usize,
}

impl Starter {
    fn new(lamp: Option<f64>, imposed: Option<f64>) -> Self {
        let mut c = Circuit::default();
        let source = c.node(Some(Dc(12.6)));
        let zero = c.node(Some(Dc(0.0)));
        let [bus, inside] = [c.node(None), c.node(None)];
        let battery = c.connect(source, bus, Resistor(0.02)).unwrap();
        if let Some(ohms) = lamp {
            c.connect(bus, zero, Resistor(ohms)).unwrap();
        }
        let contact = c.connect(bus, inside, contact(true)).unwrap();
        let shaft = match imposed {
            Some(speed) => c.driven_shaft(speed),
            None => {
                let shaft = c.shaft();
                c.connect(shaft, zero, Capacitor(0.002)).unwrap();
                shaft
            }
        };
        let engine = c.shaft();
        c.connect(engine, zero, Capacitor(0.1)).unwrap();
        // A roda livre: só passa binário quando o motor de arranque vai à frente.
        let clutch = Diode {
            threshold: 0.0,
            ohms: 1e-4,
        };
        c.connect(shaft, engine, clutch).unwrap();
        let rotor = Rotor {
            ohms: 0.04,
            field: Field::Magnet(0.06),
        };
        let motor = Machine::wire(&mut c, rotor, 0.0, [inside, zero], [zero; 2], [shaft, zero]);
        Self {
            c,
            motor: motor.unwrap(),
            battery,
            bus,
            contact,
            engine,
            shaft,
        }
    }

    fn run(&mut self, seconds: f64) {
        crate::veios::run(&mut self.c, seconds, (seconds / 0.001).round() as usize);
    }
}

#[test]
fn d62_bateria_e_motor_de_arranque() {
    let mut m = Starter::new(None, Some(0.0));
    m.run(0.01);
    let r = m.c.reading(m.battery).unwrap();
    close("corrente", r.amps, 210.0, 0.001);
    close("bornes", m.c.volts(m.bus), 8.4, 0.001);
    close("perdas", r.volts * r.amps, 882.0, 0.01);
    // Uma lâmpada de 55 W a 12 V nos mesmos bornes perde força enquanto se arranca.
    let ohms = 144.0 / 55.0;
    let mut m = Starter::new(Some(ohms), Some(0.0));
    m.run(0.01);
    let parallel = 1.0 / (1.0 / ohms + 1.0 / 0.04);
    let volts = 12.6 * parallel / (parallel + 0.02);
    close("com a lâmpada", m.c.volts(m.bus), volts, 0.001);
    m.c.replace(m.contact, contact(false)).unwrap();
    m.run(0.01);
    close(
        "sem arranque",
        m.c.volts(m.bus),
        12.6 * ohms / (ohms + 0.02),
        0.001,
    );
}

#[test]
fn d62_o_solenoide_aguenta_a_queda_de_tensao() {
    // Atrai a 8 V e larga a 3 V: com 8,4 V nos bornes, o contacto não bate.
    let limits = Limits {
        pull: 8.0,
        pull_after: 0.01,
        drop: 3.0,
        drop_after: 0.005,
    };
    let mut m = Starter::new(None, Some(0.0));
    let (mut relay, mut changes) = (Relay::new(limits, 0.0), 0);
    m.c.replace(m.contact, contact(false)).unwrap();
    let (mut key, table) = (Key::Start, KeyTable::default());
    for i in 0..400 {
        if i == 300 {
            key = key.released();
        }
        m.c.step(0.001).unwrap();
        let fed = table.outputs(key)[2];
        let was = relay.no();
        relay.follow(if fed { m.c.volts(m.bus) } else { 0.0 }, 0.001);
        changes += usize::from(relay.no() != was);
        m.c.replace(m.contact, contact(relay.no())).unwrap();
    }
    assert_eq!(changes, 2);
    near("no fim", m.c.reading(m.battery).unwrap().amps, 0.0, 1e-3);
}

#[test]
fn d63_arranque_com_rotacao() {
    // 100 rad/s dão 6 V de fcem.
    let mut m = Starter::new(None, Some(100.0));
    m.run(0.01);
    close(
        "corrente",
        m.c.reading(m.battery).unwrap().amps,
        110.0,
        0.001,
    );
    close("bornes", m.c.volts(m.bus), 10.4, 0.001);
    m.c.replace(m.contact, contact(false)).unwrap();
    m.run(0.01);
    near("aberto", m.c.reading(m.battery).unwrap().amps, 0.0, 1e-3);
}

#[test]
fn d63_a_roda_livre_nao_deixa_arrastar_o_arranque() {
    let mut m = Starter::new(None, None);
    m.c.device(&[m.engine, m.motor_frame()], Curve::Load(dry(2.0)))
        .unwrap();
    m.run(1.5);
    // A puxar, os dois rodam juntos.
    let (starter, engine) = (m.c.volts(m.shaft), m.c.volts(m.engine));
    assert!(engine > 50.0, "o arranque não fez rodar o motor");
    near("juntos", starter, engine, 0.05);
    // Pega o motor do automóvel, e a chave larga-se.
    m.c.replace(m.contact, contact(false)).unwrap();
    m.c.spin(m.engine, 400.0).unwrap();
    m.run(0.2);
    near("sozinho", m.c.volts(m.shaft), starter, 0.05);
    assert!(m.c.volts(m.engine) > 390.0);
    near("sem corrente", m.motor.running(&m.c).amps, 0.0, 1e-3);
}

impl Starter {
    /// A massa do automóvel, que é a carcaça dos veios. É o segundo nó do circuito.
    fn motor_frame(&self) -> usize {
        1
    }
}

#[test]
fn d64_luzes() {
    let mut c = Circuit::default();
    let supply = c.node(Some(Dc(12.0)));
    let zero = c.node(Some(Dc(0.0)));
    let lamps = [None, Some(2), None].map(|count| {
        let node = c.node(None);
        let switch = c.connect(supply, node, contact(false)).unwrap();
        for _ in 0..count.unwrap_or(1) {
            let ohms = if count.is_some() {
                144.0 / 55.0
            } else {
                144.0 / 5.0
            };
            c.connect(node, zero, Resistor(ohms)).unwrap();
        }
        switch
    });
    let expected = [
        (Lights::Off, [false, false, false]),
        (Lights::Side, [true, false, false]),
        (Lights::Dipped, [true, true, false]),
        (Lights::Main, [true, false, true]),
    ];
    for (lights, outputs) in expected {
        assert_eq!(lights.outputs(), outputs, "{lights:?}");
        for (switch, on) in lamps.into_iter().zip(outputs) {
            c.replace(switch, contact(on)).unwrap();
        }
        c.step(0.001).unwrap();
        let amps = c.reading(lamps[1]).unwrap().amps;
        let dipped = if outputs[1] { 9.1667 } else { 0.0 };
        close("médios", amps, dipped, 0.001);
    }
}

#[test]
fn d65_intermitencia() {
    for limit in [0.003, 0.05, 100.0_f64] {
        let mut flasher = Flasher::new(1.5, 0.5).unwrap();
        let (mut now, mut lit, mut starts) = (0.0, 0.0, 0);
        let mut on = flasher.follow(true, false, false, 0.0);
        assert_eq!(on, [true, false]);
        while 10.0 - now > 1e-9 {
            let dt = next(limit.min(10.0 - now), &[flasher.due()]);
            let was = on;
            on = flasher.follow(true, false, false, dt);
            now += dt;
            lit += if was[0] { dt } else { 0.0 };
            starts += usize::from(on[0] && !was[0]);
            assert!(!on[1]);
        }
        near("aceso", lit, 5.0, 1e-3);
        // Aos 10 s começa o 16.º período: houve 15 completos.
        assert_eq!(starts, 15);
        // A emergência acende os dois lados em fase, sem recomeçar a contagem.
        for _ in 0..100 {
            let [left, right] = flasher.follow(true, false, true, 0.01);
            assert_eq!(left, right);
        }
        assert_eq!(flasher.follow(false, false, false, 0.1), [false; 2]);
        assert_eq!(flasher.follow(false, true, false, 0.1), [false, true]);
    }
}

/// A manivela ideal: 60 rpm com alimentação, e para no instante em que ela falta.
fn crank(
    wiper: &mut Wiper,
    wipe: Wipe,
    powered: bool,
    degrees: &mut f64,
    (seconds, limit): (f64, f64),
) -> Vec<(bool, f64)> {
    let (mut now, mut changes) = (0.0, Vec::new());
    let mut turning = false;
    let mut dt = 0.0;
    loop {
        now += dt;
        if turning {
            *degrees += 360.0 * dt;
        }
        let feed = wiper.follow(wipe, powered, *degrees, dt);
        let on = matches!(feed, Feed::Slow | Feed::Fast);
        if on != turning {
            changes.push((on, now));
            turning = on;
        }
        if seconds - now < 1e-9 {
            return changes;
        }
        let speed = if turning { 360.0 } else { 0.0 };
        dt = next(limit.min(seconds - now), &[wiper.due(*degrees, speed)]);
    }
}

#[track_caller]
fn at_instants(found: &[(bool, f64)], expected: &[(bool, f64)]) {
    assert_eq!(found.len(), expected.len(), "{found:?}");
    for (f, e) in found.iter().zip(expected) {
        assert_eq!(f.0, e.0, "{found:?}");
        near("instante", f.1, e.1, 1e-6);
    }
}

#[test]
fn d66_limpa_vidros_com_parque() {
    for limit in [0.0013, 0.1, 10.0] {
        let (mut wiper, mut degrees) = (Wiper::new(3.0, 0.0).unwrap(), 0.0);
        assert!(crank(&mut wiper, Wipe::Off, true, &mut degrees, (1.0, limit)).is_empty());
        crank(&mut wiper, Wipe::Slow, true, &mut degrees, (0.25, limit));
        near("a meio", degrees, 90.0, 1e-6);
        let found = crank(&mut wiper, Wipe::Off, true, &mut degrees, (2.0, limit));
        at_instants(&found, &[(true, 0.0), (false, 0.75)]);
        near("parque", degrees, 360.0, 1e-6);
        assert_eq!(wiper.follow(Wipe::Off, true, degrees, 0.0), Feed::Brake);
        // Sem bateria a meio, fica onde está; quando ela volta, acaba o percurso.
        crank(&mut wiper, Wipe::Fast, true, &mut degrees, (0.25, limit));
        assert!(crank(&mut wiper, Wipe::Off, false, &mut degrees, (5.0, limit)).is_empty());
        near("a meio", degrees, 450.0, 1e-6);
        assert_eq!(wiper.follow(Wipe::Off, false, degrees, 0.0), Feed::Open);
        let found = crank(&mut wiper, Wipe::Off, true, &mut degrees, (2.0, limit));
        at_instants(&found, &[(true, 0.0), (false, 0.75)]);
    }
}

#[test]
fn d66_limpa_vidros_com_um_motor_verdadeiro() {
    // Duas escovas para as duas velocidades, no mesmo veio, e um redutor de 50 para 1.
    let mut c = Circuit::default();
    let supply = c.node(Some(Dc(12.0)));
    let ends = shaft(&mut c, 2e-5);
    let zero = ends[1];
    let arm = c.shaft();
    c.connect(arm, zero, Capacitor(0.01)).unwrap();
    c.gear([ends[0], arm, zero], 50.0, 0.7).unwrap();
    c.device(&[arm, zero], Curve::Load(dry(0.5))).unwrap();
    let mut feeds = [[0; 2]; 2];
    for (i, k) in [0.035, 0.022].into_iter().enumerate() {
        let brush = c.node(None);
        feeds[i] = [supply, zero].map(|n| c.connect(brush, n, contact(false)).unwrap());
        let rotor = Rotor {
            ohms: 1.0,
            field: Field::Magnet(k),
        };
        Machine::wire(&mut c, rotor, 0.0, [brush, zero], [zero; 2], ends).unwrap();
    }
    let mut wiper = Wiper::new(3.0, 15.0).unwrap();
    let mut go = |c: &mut Circuit, wipe: Wipe, seconds: f64| {
        for _ in 0..(seconds / 0.001_f64).round() as usize {
            let degrees = c.angle(arm).unwrap().to_degrees();
            let feed = wiper.follow(wipe, true, degrees, 0.001);
            let on = [
                [feed == Feed::Slow, feed == Feed::Brake],
                [feed == Feed::Fast, false],
            ];
            for (branch, on) in feeds.as_flattened().iter().zip(on.as_flattened()) {
                c.replace(*branch, contact(*on)).unwrap();
            }
            c.step(0.001).unwrap();
        }
        (c.angle(arm).unwrap().to_degrees(), c.volts(arm))
    };
    let slow = go(&mut c, Wipe::Slow, 1.0).1;
    let fast = go(&mut c, Wipe::Fast, 1.0).1;
    assert!(slow > 3.0 && fast > 1.3 * slow, "{slow} e {fast} rad/s");
    // Com a armadura em curto, para logo a seguir ao parque, e fica lá.
    let (degrees, speed) = go(&mut c, Wipe::Off, 3.0);
    let past = degrees.rem_euclid(360.0);
    assert!(past < 15.0, "parou a {past}° do parque");
    near("parado", speed, 0.0, 1e-3);
}

#[test]
fn d67_limpa_vidros_intermitente() {
    let expected = [
        (true, 0.0),
        (false, 1.0),
        (true, 4.0),
        (false, 5.0),
        (true, 8.0),
        (false, 9.0),
    ];
    for limit in [0.0013, 0.1, 10.0] {
        let (mut wiper, mut degrees) = (Wiper::new(3.0, 0.0).unwrap(), 0.0);
        let time = (9.5, limit);
        let found = crank(&mut wiper, Wipe::Intermittent, true, &mut degrees, time);
        at_instants(&found, &expected);
        near("voltas", degrees, 3.0 * 360.0, 1e-6);
    }
}

#[test]
fn d68_interruptor_termico() {
    let mut switch = ThermalSwitch {
        on: 95.0,
        off: 88.0,
        closed: false,
    };
    let steps = [
        (80.0, false),
        (92.0, false),
        (96.0, true),
        (92.0, true),
        (87.0, false),
        (95.0, true),
        (88.0, false),
    ];
    for (celsius, closed) in steps {
        assert_eq!(switch.follow(celsius), closed, "a {celsius} °C");
    }
}

#[test]
fn d69_sensor_de_cambota() {
    let wheel = ToothedWheel::new(60, 2).unwrap();
    let speed = 1200.0 / 60.0 * TAU;
    near("uma volta", TAU / speed, 0.05, 1e-12);
    // Contagem por passos grandes e pequenos, e os intervalos de flanco a flanco.
    for steps in [7, 1000, 99_991] {
        let mut count = 0;
        for i in 0..steps {
            let at = |i: i32| speed * f64::from(i) / f64::from(steps);
            count += wheel.edges(at(i), at(i + 1));
        }
        assert_eq!(count, 1160, "{steps} passos");
    }
    assert_eq!(wheel.edges(0.0, TAU), 58);
    assert_eq!(wheel.edges(TAU, 0.0), 58);
    let (mut angle, mut long) = (0.0, 0);
    for _ in 0..116 {
        let wait = wheel.due(angle, speed).unwrap();
        assert_eq!(wheel.edges(angle, angle + speed * wait), 1);
        angle += speed * wait;
        assert!(wheel.hall(angle + 1e-6) && !wheel.hall(angle - 1e-6));
        if wait > 0.001 {
            near("lacuna", wait, 0.0025, 1e-9);
            long += 1;
        } else {
            near("intervalo", wait, 0.05 / 60.0, 1e-9);
        }
    }
    assert_eq!(long, 2);
    near("duas voltas", angle, 2.0 * TAU, 1e-6);
}

#[test]
fn d69_o_sensor_indutivo_precisa_de_movimento() {
    let wheel = ToothedWheel::new(60, 2).unwrap();
    let peak = |speed: f64| {
        let volts = (0..60_000).map(|i| wheel.inductive(f64::from(i) * TAU / 6e4, speed, 0.02));
        volts.fold(0.0_f64, |a, v| a.max(v.abs()))
    };
    near(
        "a 1200 rpm",
        peak(1200.0 / 60.0 * TAU),
        0.02 * 40.0 * TAU / 2.0,
        1e-6,
    );
    near(
        "a metade",
        peak(600.0 / 60.0 * TAU),
        0.02 * 10.0 * TAU,
        1e-6,
    );
    assert_eq!(peak(0.0), 0.0);
    assert!(wheel.hall(0.01), "o de Hall vê um dente parado");
    assert!(wheel.due(0.0, 0.0).is_none());
    // Na lacuna não há sinal em nenhum dos dois.
    let gap = TAU * 58.5 / 60.0;
    assert!(!wheel.hall(gap) && wheel.inductive(gap, 100.0, 0.02) == 0.0);
}

#[test]
fn d70_temperatura_do_motor() {
    let points = [
        (-40.0, 45_000.0),
        (25.0, 2500.0),
        (90.0, 250.0),
        (130.0, 90.0),
    ];
    let probe = Probe {
        supply: 5.0,
        pull_up: 2500.0,
        sensor: Thermistor::new(&points, 25.0, 1.0, 1.0).unwrap(),
        range: [-40.0, 130.0],
    };
    let bench = |sensor| {
        let mut c = Circuit::default();
        let [supply, zero] = [5.0, 0.0].map(|v| c.node(Some(Dc(v))));
        let signal = c.node(None);
        c.connect(supply, signal, Resistor(2500.0)).unwrap();
        c.connect(signal, zero, sensor).unwrap();
        c.step(0.001).unwrap();
        c.volts(signal)
    };
    for (celsius, volts) in [(25.0, 2.5), (90.0, 0.454_55)] {
        let found = bench(Resistor(probe.sensor.ohms(celsius)));
        near("tensão", found, volts, 0.001);
        match probe.read(found) {
            Sensed::Celsius(read) => near("temperatura", read, celsius, 0.05),
            other => panic!("{other:?} a {celsius} °C"),
        }
    }
    near("aberto", bench(contact(false)), 5.0, 0.001);
    near("curto", bench(contact(true)), 0.0, 0.001);
    assert_eq!(probe.read(bench(contact(false))), Sensed::Open);
    assert_eq!(probe.read(bench(contact(true))), Sensed::Short);
    // Os extremos da tabela ainda são medidas.
    for celsius in [-40.0, 60.0, 130.0] {
        let volts = probe.volts(probe.sensor.ohms(celsius));
        assert!(matches!(probe.read(volts), Sensed::Celsius(c) if (c - celsius).abs() < 0.05));
    }
}
