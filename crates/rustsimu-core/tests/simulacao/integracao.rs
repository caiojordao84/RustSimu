//! Máquinas, comando, ar e óleo juntos: os ensaios D71 a D80 de `Lote-D-criterios.md`, na bancada.
//! O D75 está em `maquinas_cc.rs`.

use crate::acionamentos::solid_state;
use crate::comando_no_tempo::{contact, hold, reed, H24, H24_OHMS};
use crate::comum::bancada::near;
use crate::maquinas_ca::A400;
use crate::protecao_no_tempo::{seconds_to_trip, t300, Station};
use crate::veios::{close, run, shaft};
use fluidos::contrato::{Acionamento, EstadoCarretel};
use fluidos::motor::{valvula_5_2, Carretel, Dispositivo, Medidas, MotorFluidos, Porta};
use fluidos::oleo::{PassagemOleo, PecaOleo, RESISTENCIA};
use fluidos::rede::{Comando, Regra};
use rustsimu_core::sim::solver::control::{mean_square, next, Coil, Firing, Overload, Reed, Relay};
use rustsimu_core::sim::solver::values::{
    Circuit, Displacement, Element::*, Error, Field, Imposes, Load, Machine, Rotor, Source::Dc,
};
use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::{PI, TAU};
use std::path::Path;

const M24: Rotor = Rotor {
    ohms: 2.0,
    field: Field::Magnet(0.1),
};

/// O M24 com um contacto na alimentação e o T300 a medir a corrente da armadura.
struct Guarded {
    c: Circuit,
    motor: Machine,
    pole: usize,
    relay: Overload,
}

impl Guarded {
    fn new(blocked: bool) -> Self {
        let mut c = Circuit::default();
        let plus = c.node(Some(Dc(24.0)));
        let ends = match blocked {
            true => [c.driven_shaft(0.0), c.node(Some(Dc(0.0)))],
            false => shaft(&mut c, 0.01),
        };
        let inside = c.node(None);
        let pole = c.connect(plus, inside, contact(true)).unwrap();
        let motor = Machine::wire(&mut c, M24, 0.0, [inside, ends[1]], [0; 2], ends).unwrap();
        // A corrente do primeiro instante conta para o primeiro passo.
        c.step(1e-9).unwrap();
        Self {
            c,
            motor,
            pole,
            relay: t300(),
        }
    }

    fn amps(&self) -> f64 {
        self.motor.running(&self.c).amps
    }

    /// Um passo, cortado no disparo. Devolve quanto durou.
    fn step(&mut self, limit: f64) -> f64 {
        let before = self.amps();
        let dt = next(limit, &[self.relay.due(before * before)]);
        self.c.step(dt).unwrap();
        let square = mean_square(before, self.amps());
        if self.relay.follow(square, dt) {
            self.c.replace(self.pole, contact(false)).unwrap();
        }
        dt
    }
}

#[test]
fn d71_arranque_livre() {
    let mut m = Guarded::new(false);
    let mut hottest = 0.0_f64;
    for i in 1..=3000 {
        m.step(0.01);
        let now = f64::from(i) * 0.01;
        close("corrente", m.amps(), 12.0 * (-now / 2.0).exp(), 0.001);
        hottest = hottest.max(m.relay.heat());
        assert!(!m.relay.tripped());
    }
    // Conta à parte: θ' = (36 e^(−t) − θ)/300 dá θ = 36/299·(e^(−t/300) − e^(−t)), com o máximo em
    // t = 300/299·ln 300.
    let top = 300.0 / 299.0 * 300.0_f64.ln();
    let most = 36.0 / 299.0 * ((-top / 300.0).exp() - (-top).exp());
    near("calor", hottest, most, 0.005 * most);
    assert!(hottest < 0.12);
}

#[test]
fn d71_rotor_bloqueado() {
    let mut m = Guarded::new(true);
    let mut now = 0.0;
    while !m.relay.tripped() {
        close("corrente", m.amps(), 12.0, 0.001);
        now += m.step(0.01);
        assert!(now < 10.0, "não disparou");
    }
    near("disparo", now, 300.0 * (36.0_f64 / 35.0).ln(), 0.01);
    m.step(0.01);
    near("cortado", m.amps(), 0.0, 1e-3);
    // Fica cortado: o calor não desce em 60 s para o motor voltar sozinho.
    for _ in 0..600 {
        m.step(0.1);
        assert!(m.relay.tripped() && m.amps().abs() < 1e-3);
    }
}

#[test]
fn d72_queda_da_rede_de_comando() {
    let mut c = Circuit::default();
    let source = c.node(Some(Dc(24.0)));
    let zero = c.node(Some(Dc(0.0)));
    let [bus, top] = [c.node(None), c.node(None)];
    c.connect(source, bus, Resistor(1.0)).unwrap();
    let order = c.connect(bus, top, contact(true)).unwrap();
    let winding = c.connect(top, zero, Resistor(H24_OHMS)).unwrap();
    let load = c.connect(bus, zero, Current(0.0)).unwrap();
    let mut relay = Relay::new(H24, 0.0);
    // Aplica uma carga durante um tempo e devolve a tensão e os instantes em que o contacto mudou.
    let mut hold = |c: &mut Circuit, amps: f64, seconds: f64| {
        c.replace(load, Current(amps)).unwrap();
        let (mut changes, mut volts) = (vec![], 0.0);
        for i in 1..=(seconds / 0.0001_f64).round() as usize {
            c.step(0.0001).unwrap();
            volts = c.reading(winding).unwrap().volts;
            let was = relay.no();
            relay.follow(volts, 0.0001);
            if relay.no() != was {
                changes.push((relay.no(), i as f64 * 0.0001));
            }
        }
        (volts, changes)
    };
    let (volts, changes) = hold(&mut c, 0.0, 0.1);
    close("em repouso", volts, 24.0 * 240.0 / 241.0, 0.001);
    assert_eq!(changes.len(), 1);
    let (volts, changes) = hold(&mut c, 19.0, 0.05);
    close("com a carga", volts, 5.0 * 240.0 / 241.0, 0.001);
    assert_eq!(changes.len(), 1, "{changes:?}");
    near("cai", changes[0].1, 0.008, 0.00011);
    // O comando ainda existe: sem a carga, volta a atrair.
    let (_, changes) = hold(&mut c, 0.0, 0.05);
    assert_eq!(changes.len(), 1);
    assert!(changes[0].0);
    near("volta", changes[0].1, 0.015, 0.00011);
    // Sem comando, já não.
    hold(&mut c, 19.0, 0.05);
    c.replace(order, contact(false)).unwrap();
    assert!(hold(&mut c, 0.0, 0.1).1.is_empty());
}

#[test]
fn d73_o_reed_alimenta_o_rele() {
    // O reed fecha com 10 e abre com 5: um campo de 12 durante 100 ms, e depois 1.
    for limit in [0.0001, 0.003, 1.0] {
        let (mut reed, mut coil, mut now) = (reed(), Coil::new(H24), 0.0);
        let mut changes = Vec::new();
        for (field, seconds) in [(12.0, 0.1), (1.0, 0.1)] {
            let volts = if reed.follow(field) { 24.0 } else { 0.0 };
            changes.extend(hold(&mut coil, &mut now, volts, seconds, limit));
        }
        assert_eq!(changes.len(), 2);
        near("atrai", changes[0], 0.015, 1e-9);
        near("cai", changes[1], 0.108, 1e-9);
    }
}

/// Um cilindro de ar com uma 5/2 de solenoide e mola, da fonte ao escape.
fn cylinder() -> MotorFluidos {
    let mut air = MotorFluidos::novo();
    for node in [10, 20, 30, 40, 50] {
        air.garante_no(node);
    }
    let mut spool = Carretel::default();
    spool.direito.mola_n = 20.0;
    let ports = [("1", 10), ("2", 20), ("3", 30), ("4", 40), ("5", 50)];
    let sizes = Medidas {
        curso_mm: 200.0,
        ..Medidas::default()
    };
    air.dispositivos.extend([
        Dispositivo::Fonte { id: 1, no: 10 },
        Dispositivo::Escape { id: 2, no: 30 },
        Dispositivo::Escape { id: 3, no: 50 },
        Dispositivo::Direcional {
            id: 4,
            valvula: valvula_5_2(EstadoCarretel::Repouso, vec![Acionamento::Eletrico]),
            portas: ports.map(|(name, node)| Porta::nova(name, node)).to_vec(),
            carretel: Some(Box::new(spool)),
        },
        Dispositivo::cilindro(5, [Some(40), Some(20)], sizes.cilindro()),
    ]);
    air
}

#[test]
fn d73_o_contacto_muda_a_eletrovalvula() {
    const DT: f64 = 0.0005;
    let mut air = cylinder();
    let (mut reed, mut relay) = (reed(), Relay::new(H24, 0.0));
    let place = |air: &MotorFluidos| f64::from(air.pistao(5).unwrap().pos_pm) / 1000.0 * 200.0;
    let driven = |air: &MotorFluidos| {
        let mut parts = air.dispositivos.iter();
        parts.any(|d| {
            matches!(d, Dispositivo::Direcional { valvula, .. }
                if valvula.estado == EstadoCarretel::Acionado)
        })
    };
    // O contacto de repouso do relé corta o solenoide, e uma memória segura a ordem de recuar.
    let (mut back, mut closed, mut pulled, mut moved) = (false, None, None, None);
    let mut furthest = 0.0_f64;
    for i in 1..=8000 {
        let now = f64::from(i) * DT;
        air.comanda(4, if back { 0.0 } else { 70.0 }, 0.0);
        air.passo_dt(DT as f32);
        let at = place(&air);
        furthest = furthest.max(at);
        if back && moved.is_none() && !driven(&air) {
            moved = Some(now);
        }
        let shut = reed.follow(Reed::field(15.0, 10.0, at - 198.0));
        if shut {
            closed = closed.or(Some(now));
        }
        relay.follow(if shut { 24.0 } else { 0.0 }, DT);
        if relay.no() {
            pulled = pulled.or(Some(now));
            back = true;
        }
    }
    let [closed, pulled, moved] = [closed, pulled, moved].map(Option::unwrap);
    near("atrai", pulled - closed, 0.015, 1.1 * DT);
    assert!(
        moved > pulled && moved - pulled < 0.05,
        "a válvula mudou aos {moved} s"
    );
    assert!(furthest > 195.0, "não chegou ao sensor");
    near("recuou", place(&air), 0.0, 0.2);
}

const PUMP: Displacement = Displacement(10.0);

/// Uma bomba com a pressão presa por uma limitadora.
fn oil(kpa: f64) -> MotorFluidos {
    let mut m = MotorFluidos::novo();
    m.oleo = vec![
        PecaOleo::Reservatorio { id: 10, no: 1 },
        PecaOleo::Bomba {
            id: 11,
            succao: 1,
            pressao: 2,
            lpm: 0.0,
            maxima_kpa: 25_000.0,
            ligada: true,
            sobrepressao: false,
            regulacao: None,
        },
        relief(kpa),
    ];
    m
}

fn relief(kpa: f64) -> PecaOleo {
    PecaOleo::Passagens {
        id: 12,
        passagens: vec![PassagemOleo {
            de: 2,
            para: 1,
            resistencia: RESISTENCIA,
            regra: Regra::Livre,
            comando: Some(Comando {
                pesos: vec![(2, 1.0), (1, -1.0)],
                limiar_kpa: kpa,
                faixa_kpa: 1.0,
            }),
        }],
    }
}

/// Passa a velocidade do veio à bomba, e devolve o binário que o óleo pede.
fn pump(oil: &mut MotorFluidos, speed: f64, dt: f64) -> f64 {
    for part in &mut oil.oleo {
        if let PecaOleo::Bomba { lpm, .. } = part {
            *lpm = PUMP.litres_per_minute(speed);
        }
    }
    oil.passo_dt(dt as f32);
    PUMP.torque(oil.oleo_kpa(2) - oil.oleo_kpa(1))
}

#[test]
fn d74_motor_e_bomba() {
    let speed = 1500.0 * PI / 30.0;
    near("caudal", PUMP.litres_per_minute(speed), 15.0, 1e-9);
    for (bar, torque, watts) in [(60.0, 9.5493, 1500.0), (30.0, 4.774_65, 750.0)] {
        close("binário", PUMP.torque(bar * 100.0), torque, 0.0);
        close("potência", PUMP.torque(bar * 100.0) * speed, watts, 0.01);
    }
}

#[test]
fn d74_a_carga_volta_ao_eixo() {
    // Um motor de 1 N·m/A e 0,5 Ω, com a tensão que o põe a 1500 rpm contra 60 bar.
    let rated = 1500.0 * PI / 30.0;
    let volts = rated + 0.5 * PUMP.torque(6000.0);
    let mut c = Circuit::default();
    let plus = c.node(Some(Dc(volts)));
    let ends = shaft(&mut c, 0.01);
    let rotor = Rotor {
        ohms: 0.5,
        field: Field::Magnet(1.0),
    };
    let motor = Machine::wire(&mut c, rotor, 0.0, [plus, ends[1]], [0; 2], ends).unwrap();
    let load = c.connect(ends[0], ends[1], Current(0.0)).unwrap();
    let mut oil = oil(6000.0);
    let settle = |c: &mut Circuit, oil: &mut MotorFluidos| {
        for _ in 0..1000 {
            let torque = pump(oil, c.volts(ends[0]), 0.001);
            c.replace(load, Current(torque)).unwrap();
            c.step(0.001).unwrap();
        }
        let kpa = oil.oleo_kpa(2) - oil.oleo_kpa(1);
        (kpa, motor.running(c))
    };
    for bar in [60.0, 30.0] {
        for part in &mut oil.oleo {
            if part.id() == 12 {
                *part = relief(bar * 100.0);
            }
        }
        let (kpa, now) = settle(&mut c, &mut oil);
        near("pressão", kpa, bar * 100.0, 0.02 * bar * 100.0);
        // O motor dá o binário do óleo, e a velocidade é a que a rede elétrica consente com ele.
        let torque = kpa * 1000.0 * 10e-6 / TAU;
        close("binário", now.torque, torque, 0.001);
        close("corrente", now.amps, torque, 0.001);
        close("velocidade", now.speed, volts - 0.5 * torque, 0.01);
        let given = PUMP.litres_per_minute(now.speed) / 60_000.0 * kpa * 1000.0;
        close("potência no óleo", now.shaft_watts(), given, 0.1);
    }
}

/// O M24 a arrancar, com as peças a entrar no circuito por uma ordem ou pela contrária.
fn start(reversed: bool, dt: f64) -> f64 {
    let mut c = Circuit::default();
    let mut nodes = [0; 4];
    let order = if reversed { [3, 2, 1, 0] } else { [0, 1, 2, 3] };
    for i in order {
        nodes[i] = match i {
            0 => c.node(Some(Dc(0.0))),
            1 => c.node(Some(Dc(24.0))),
            2 => c.shaft(),
            _ => c.node(None),
        };
    }
    let [zero, plus, shaft, inside] = nodes;
    for i in order {
        match i {
            0 => drop(c.connect(plus, inside, contact(true)).unwrap()),
            1 => drop(c.connect(shaft, zero, Capacitor(0.006)).unwrap()),
            2 => drop(c.connect(shaft, zero, Capacitor(0.004)).unwrap()),
            _ => {
                let ends = [shaft, zero];
                Machine::wire(&mut c, M24, 0.0, [inside, zero], [zero; 2], ends).unwrap();
            }
        }
    }
    run(&mut c, 2.0, (2.0 / dt).round() as usize);
    c.volts(shaft)
}

/// Os instantes em que o relé de estado sólido começa e acaba de conduzir.
fn conduction(dt: f64) -> Vec<(bool, f64)> {
    let (mut was, mut found) = (false, vec![]);
    for (now, on, _) in solid_state(Firing::ZeroCross(1.0), None, 0.013, dt) {
        if on != was {
            found.push((on, now));
            was = on;
        }
    }
    found
}

#[test]
fn d76_passo_e_ordem_nao_mudam_o_resultado() {
    let speed = 240.0 * (1.0 - (-1.0_f64).exp());
    for part in [1.0, 0.5, 0.25] {
        for reversed in [false, true] {
            close("D12", start(reversed, 0.02 * part), speed, 0.01);
        }
        let mut m = A400::supplied(Load::default(), 1.0);
        m.dt = 0.001 * part;
        for (star, delta, seconds, speed) in [
            (true, false, 1.0, 50.0),
            (false, false, 0.05, 50.0),
            (false, true, 0.2, 80.0),
        ] {
            m.switch(star, delta);
            m.run(seconds);
            close("D26", m.speed(), speed, 0.01);
        }
        let trip = seconds_to_trip(&mut t300(), 2.0, part).unwrap();
        near("D41", trip, 86.305, 0.001);
        let mut s = Station::started(0.001 * part);
        s.channels[0] = false;
        let [fell, fault] = s.run(0.2).map(Option::unwrap);
        near("D48, permissão", fell, 0.02, 1e-9);
        near("D48, discrepância", fault, 0.1, 1e-9);
        assert!(s.relays.iter().all(|r| !r.no()) && !s.safety.allowed());
        // Os passos de 0,13 ms nunca caem no zero: conta o que ficou entre dois deles.
        for dt in [0.0001 * part, 0.000_13 * part] {
            let found = conduction(dt);
            assert_eq!(found.len(), 2, "D59: {found:?}");
            assert!(found[0].0 && !found[1].0);
            near("D59, liga", found[0].1, 0.01, 3.0 * dt);
            near("D59, corta", found[1].1, 0.02, 3.0 * dt);
        }
    }
}

#[test]
fn d77_pausa_e_retoma() {
    // A interface toca 60 vezes por segundo real, e cada toque vale 1/60 s vezes o ritmo.
    for pace in [0.5, 1.0, 2.0] {
        let (mut relay, square) = (t300(), 16.0);
        let (mut simulated, mut real, mut paused) = (0.0_f64, 0.0, 0.0_f64);
        let frame = 1.0 / 60.0;
        while !relay.tripped() {
            real += frame;
            // Aos 20 s simulados para-se durante 10 s reais. O calor não anda.
            if simulated >= 20.0 && paused < 10.0 {
                let heat = relay.heat();
                paused += frame;
                relay.follow(square, 0.0);
                assert_eq!(relay.heat(), heat);
                continue;
            }
            let mut left = frame * pace;
            while left > 1e-12 && !relay.tripped() {
                let dt = next(left, &[relay.due(square)]);
                relay.follow(square, dt);
                (simulated, left) = (simulated + dt, left - dt);
            }
        }
        near("simulado", simulated, 86.305, 0.001);
        near("real", real, 86.305 / pace + 10.0, 2.0 * frame);
    }
}

#[test]
fn d78_duas_velocidades_no_mesmo_eixo() {
    let mut c = Circuit::default();
    let ends = shaft(&mut c, 0.01);
    let first = c.connect(ends[0], ends[1], Voltage(Dc(100.0))).unwrap();
    // Outro motor, que não tem nada com o conflito.
    let plus = c.node(Some(Dc(24.0)));
    let other = c.shaft();
    c.connect(other, ends[1], Capacitor(0.01)).unwrap();
    let pins = [other, ends[1]];
    Machine::wire(&mut c, M24, 0.0, [plus, ends[1]], [0; 2], pins).unwrap();
    run(&mut c, 1.0, 100);
    close("sozinha", c.volts(ends[0]), 100.0, 0.01);
    assert!(c.conflicts().is_empty());

    let second = c.connect(ends[0], ends[1], Voltage(Dc(120.0))).unwrap();
    assert_eq!(c.step(0.01), Err(Error::Conflict));
    assert_eq!(c.step(0.01), Err(Error::Conflict), "não passa à segunda");
    let guilty = vec![vec![Imposes::Branch(first), Imposes::Branch(second)]];
    assert_eq!(c.conflicts(), guilty);
    near("tempo parado", c.seconds(), 1.0, 1e-9);
    assert!(c.volts(ends[0]).is_finite() && c.volts(other).is_finite());

    // Suspende-se só o conjunto: o eixo segue pela inércia, e o outro motor pela conta dele.
    for branch in [first, second] {
        c.replace(branch, Current(0.0)).unwrap();
    }
    run(&mut c, 1.0, 100);
    close("pela inércia", c.volts(ends[0]), 100.0, 0.01);
    close(
        "o outro",
        c.volts(other),
        240.0 * (1.0 - (-1.0_f64).exp()),
        0.01,
    );
    // Tirada a segunda, a primeira volta a mandar.
    c.spin(ends[0], 30.0).unwrap();
    c.replace(first, Voltage(Dc(100.0))).unwrap();
    run(&mut c, 0.1, 10);
    close("recuperou", c.volts(ends[0]), 100.0, 0.01);
}

#[test]
fn d78_conflitos_por_um_redutor_e_velocidades_iguais() {
    // 100 rad/s à entrada de um redutor de 3 dão 33,3 à saída: impor 40 não pode ser.
    for (ratio, speed) in [(3.0, 40.0), (0.7, 40.0), (3.0, 100.0 / 3.0)] {
        let mut c = Circuit::default();
        let ends = shaft(&mut c, 0.01);
        let out = c.shaft();
        let input = c.connect(ends[0], ends[1], Voltage(Dc(100.0))).unwrap();
        c.gear([ends[0], out, ends[1]], ratio, 1.0).unwrap();
        run(&mut c, 0.1, 10);
        close("saída", c.volts(out), 100.0 / ratio, 0.01);
        let output = c.connect(out, ends[1], Voltage(Dc(speed))).unwrap();
        assert_eq!(c.step(0.01), Err(Error::Conflict));
        let guilty = [
            Imposes::Branch(input),
            Imposes::Branch(output),
            Imposes::Transformer(0),
        ];
        assert_eq!(c.conflicts(), [guilty]);
    }
    // Um veio preso e uma fonte de velocidade nele: o nó também é um culpado.
    let mut c = Circuit::default();
    let zero = c.node(Some(Dc(0.0)));
    let held = c.driven_shaft(0.0);
    let source = c.connect(held, zero, Voltage(Dc(10.0))).unwrap();
    let guilty = vec![
        Imposes::Node(zero),
        Imposes::Node(held),
        Imposes::Branch(source),
    ];
    assert_eq!(c.step(0.01), Err(Error::Conflict));
    assert_eq!(c.conflicts(), [guilty]);
}

/// Uma tabela das nossas, separada por ponto e vírgula, com os nomes das colunas na primeira linha.
fn table(name: &str) -> Vec<BTreeMap<String, String>> {
    let folder =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Docs/Component-Library-RustSimu");
    let text = std::fs::read_to_string(folder.join(name)).unwrap();
    let mut lines = text.trim_start_matches('\u{feff}').lines();
    let titles: Vec<&str> = lines.next().unwrap().split(';').collect();
    let row = |line: &str| {
        let cells = titles.iter().zip(line.split(';'));
        cells.map(|(t, c)| (t.to_string(), c.to_string())).collect()
    };
    lines.map(row).collect()
}

#[test]
fn d79_cada_peca_tem_a_sua_linha() {
    let sheets = table("Matriz.csv").into_iter().filter(|r| r["Lote"] == "D");
    let own = table("Paleta.csv").into_iter();
    let own = own.filter(|r| r["Lote"] == "D" && !r["Relações FS"].contains("FS"));
    let mut expected: BTreeSet<String> = sheets.map(|r| r["Ficha"].clone()).collect();
    assert_eq!(expected.len(), 102);
    expected.extend(own.map(|r| r["Tipo ou configuração"].clone()));
    assert_eq!(expected.len(), 179);
    let rows = table("Provas-Lote-D.csv");
    assert_eq!(rows.len(), 179, "há linhas repetidas ou em falta");
    let found: BTreeSet<String> = rows.iter().map(|r| r["Código"].clone()).collect();
    assert_eq!(found, expected);

    // Cada ensaio citado tem de existir, e uma linha sem ensaio tem de dizer o que falta.
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/simulacao");
    let files = std::fs::read_dir(folder).unwrap();
    let files = files.map(|f| f.unwrap().path());
    let code: String = (files.filter(|p| p.extension().is_some_and(|e| e == "rs")))
        .map(|p| std::fs::read_to_string(p).unwrap())
        .collect();
    for row in rows {
        let (id, proofs) = (&row["Código"], &row["Ensaios de base"]);
        for proof in proofs.split_whitespace().filter(|p| *p != "—") {
            let name = format!("\nfn {}_", proof.to_lowercase());
            assert!(code.contains(&name), "{id}: não há ensaio {proof}");
        }
        assert!(!row["Família"].is_empty(), "{id} sem família");
        assert!(
            proofs != "—" || row["Falta na base"] != "—",
            "{id} sem ensaio nem falta"
        );
    }
}

/// O cálculo da bancada de D80: 10 M24, cada um com o seu H24 e o seu T300, e quatro leituras
/// guardadas em cada passo. Mede só a conta: a folha e as imagens medem-se com `fluidez.py`.
#[test]
#[ignore = "mede tempo: correr em release, com --nocapture"]
fn d80_custo_do_calculo() {
    const PASSO: f64 = 0.01;
    let mut c = Circuit::default();
    let source = c.node(Some(Dc(24.0)));
    let zero = c.node(Some(Dc(0.0)));
    let plus = c.node(None);
    c.connect(source, plus, Resistor(0.01)).unwrap();
    let mut benches: Vec<_> = (0..10)
        .map(|_| {
            let [top, inside] = [c.node(None), c.node(None)];
            let order = c.connect(plus, top, contact(false)).unwrap();
            let winding = c.connect(top, zero, Resistor(H24_OHMS)).unwrap();
            let pole = c.connect(plus, inside, contact(false)).unwrap();
            let shaft = c.shaft();
            c.connect(shaft, zero, Capacitor(0.01)).unwrap();
            let ends = [shaft, zero];
            let motor = Machine::wire(&mut c, M24, 0.0, [inside, zero], [zero; 2], ends).unwrap();
            (order, winding, pole, motor, Relay::new(H24, 0.002), t300())
        })
        .collect();
    let (mut spent, mut traces, mut changes) = (vec![], [const { Vec::new() }; 4], 0);
    for i in 0..18_000_usize {
        let start = std::time::Instant::now();
        for (k, (order, winding, pole, motor, relay, thermal)) in benches.iter_mut().enumerate() {
            // Cada relé é comandado 1 s em cada 2, desencontrado dos outros.
            let on = (i + 20 * k) % 200 < 100;
            if i % 100 == (100 - 20 * k % 100) % 100 {
                c.replace(*order, contact(on)).unwrap();
            }
            let was = relay.no();
            relay.follow(c.reading(*winding).unwrap().volts, PASSO);
            let amps = motor.running(&c).amps;
            thermal.follow(amps * amps, PASSO);
            if relay.no() != was {
                c.replace(*pole, contact(relay.no())).unwrap();
                changes += 1;
            }
        }
        c.step(PASSO).unwrap();
        for (trace, bench) in traces.iter_mut().zip(&benches) {
            trace.push(bench.3.running(&c).amps);
        }
        spent.push(start.elapsed().as_secs_f64() * 1000.0);
    }
    let total: f64 = spent.iter().sum();
    spent.sort_by(f64::total_cmp);
    let at = |part: f64| spent[(spent.len() as f64 * part) as usize];
    println!(
        "passo de 10 ms: metade até {:.3} ms, p95 {:.3} ms, p99 {:.3} ms; 180 s em {:.2} s",
        at(0.5),
        at(0.95),
        at(0.99),
        total / 1000.0
    );
    // 180 s com uma manobra por segundo em cada relé: nenhuma se perde.
    assert!((1780..=1800).contains(&changes), "{changes} manobras");
    assert!(at(0.99) < 10.0, "a conta não acompanha o tempo real");
}
