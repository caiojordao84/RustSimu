//! A malha fechada quando muda o que não devia contar, e quando algo falha: os ensaios E71 e E73 a
//! E77 de `Lote-E-criterios.md`. A E72 está em `blocos.rs`.

use std::f64::consts::PI;

use crate::blocos::{placed, Bench};
use crate::comum::bancada::near;
use crate::malha::{
    events, gains, metrics, pid, run, run_in_frames, Reduced, Rig, Row, Setup, AIR, NOMINAL, OIL,
    PERIOD, SAMPLES, STEPS,
};
use crate::veios::{close, shaft};
use fluidos::rede::{Rede, Regra};
use rustsimu_core::sim::solver::blocks::{Diagram, Kind, Mode, Pid, Rules, Terms, Wire};
use rustsimu_core::sim::solver::signals::{Quality, Sample};
use rustsimu_core::sim::solver::values::{
    Circuit, Displacement, Element::*, Field, Machine, Rotor, Source::Dc,
};

// --- E71: circuito e diagrama ---------------------------------------------------------------------

/// Metros para volts, e o comando de ± 1 para ± 10 V.
fn times(gain: f64) -> Kind {
    Kind::Sum {
        weights: [gain, 0.0, 0.0],
        offset: 0.0,
    }
}

/// O mesmo PID da bancada, a contar o erro em volts: 50 V por metro.
fn in_volts() -> Kind {
    Kind::Pid(Pid::new(Rules {
        kp: NOMINAL.kp / 50.0,
        ki: NOMINAL.ki / 50.0,
        kd: NOMINAL.kd / 50.0,
        ..NOMINAL
    }))
}

/// Os quatro blocos em diagrama: o pedido e a medida em volts, o PID e o comando.
fn drawn() -> impl FnMut(f64, Sample) -> Terms {
    let from = |wire| [wire, Wire::Open, Wire::Open];
    let blocks = vec![
        placed(times(50.0), from(Wire::Outside(0))),
        placed(times(50.0), from(Wire::Outside(1))),
        placed(in_volts(), [Wire::Block(0), Wire::Block(1), Wire::Open]),
        placed(times(10.0), from(Wire::Block(2))),
    ];
    let mut diagram = Diagram::new(PERIOD, blocks).unwrap();
    let mut k = 0;
    move |request, read| {
        let outside = [Sample::good(request), read];
        assert_eq!(diagram.follow(f64::from(k) * PERIOD, &outside), 1);
        k += 1;
        Terms {
            out: diagram.output(3).sample.value / 10.0,
            cut: diagram.output(2).cut,
            ..Terms::default()
        }
    }
}

/// Os mesmos na rede elétrica, com uma carga na saída do comando se a houver.
fn wired(load: Option<f64>) -> impl FnMut(f64, Sample) -> Terms {
    let mut bench = Bench::new(PERIOD);
    let [request, read, _] = bench.inputs;
    let one = |node| [Some(node), None, None];
    let request = bench.add(times(50.0), one(request));
    let read = bench.add(times(50.0), one(read));
    let command = bench.add(in_volts(), [Some(request), Some(read), None]);
    let out = bench.add(times(10.0), one(command));
    if let Some(ohms) = load {
        bench.c.connect(out, bench.zero, Resistor(ohms)).unwrap();
    }
    move |request, read| {
        bench.drive([request, read.value, 0.0]);
        bench.c.step(1e-9 * PERIOD).unwrap();
        assert_eq!(bench.board.follow(&mut bench.c).unwrap(), 1);
        let terms = Terms {
            out: bench.c.volts(out) / 10.0,
            raw: bench.board.output(3).sample.value / 10.0,
            cut: bench.board.output(2).cut,
            ..Terms::default()
        };
        bench.c.step(PERIOD * (1.0 - 1e-9)).unwrap();
        terms
    }
}

#[test]
fn e71_circuito_contra_diagrama() {
    let alone = OIL.run(NOMINAL, 0.05, events);
    let diagram = run(&mut OIL.with(drawn(), 0.05, STEPS), SAMPLES, events);
    let circuit = run(&mut OIL.with(wired(None), 0.05, STEPS), SAMPLES, events);
    for other in [&diagram, &circuit] {
        assert_eq!(other.len(), alone.len());
        for (a, b) in alone.iter().zip(other) {
            near("posição (mm)", 1000.0 * b.place, 1000.0 * a.place, 0.01);
            near("comando", b.terms.out, a.terms.out, 0.001);
        }
    }
    // Entram e saem do limite nas mesmas amostras.
    let cuts = |rows: &[Row]| rows.iter().map(|r| r.terms.cut).collect::<Vec<_>>();
    assert_eq!(cuts(&diagram), cuts(&circuit));
    assert!(cuts(&diagram).contains(&true));
}

#[test]
fn e71_uma_carga_na_saida() {
    // 100 Ω depois de 1 Ω: chega à válvula 100/101 do que o bloco pede.
    let rows = run(
        &mut OIL.with(wired(Some(100.0)), 0.05, STEPS),
        SAMPLES,
        events,
    );
    for r in rows.iter().filter(|r| r.terms.raw.abs() > 0.01) {
        near("divisor", r.terms.out / r.terms.raw, 100.0 / 101.0, 1e-4);
    }
    // A integral compensa: a posição é a mesma, com o bloco a pedir mais.
    let end = &rows[SAMPLES - 1];
    near("posição (mm)", 1000.0 * end.place, 100.0, 0.05);
    near("na válvula", end.terms.out, 0.1, 0.002);
}

// --- E73 a E75: o tempo ---------------------------------------------------------------------------

fn setup(oil: bool) -> Setup {
    Setup {
        oil,
        rules: gains(oil),
        limited: true,
        backwards: false,
        steps: STEPS,
    }
}

/// Duas respostas iguais até ao último algarismo.
#[track_caller]
fn same(a: &[Row], b: &[Row]) {
    assert_eq!(a.len(), b.len());
    for (k, (a, b)) in a.iter().zip(b).enumerate() {
        let all = |r: &Row| (r.place, r.speed, r.terms, r.spool, r.pressures, r.read);
        assert_eq!(all(a), all(b), "na amostra {k}");
    }
}

/// Os instantes dos quadros de um ecrã, de 0 a 8 s.
fn screen(hertz: u32) -> impl Iterator<Item = f64> {
    (0..=8 * hertz).map(move |f| f64::from(f) / f64::from(hertz))
}

#[test]
fn e73_o_ecra_nao_muda_o_resultado() {
    for plant in [OIL, AIR] {
        let alone = plant.run(NOMINAL, 0.05, events);
        for hertz in [30, 60, 120] {
            let mut model = plant.with(pid(NOMINAL), 0.05, STEPS);
            let rows = run_in_frames(&mut model, screen(hertz), events);
            assert_eq!(rows.len(), 4001, "a {hertz} Hz");
            same(&rows, &alone);
        }
    }
    // No circuito completo também, com o ecrã a prender-se 0,3 s a meio do movimento.
    for oil in [true, false] {
        let alone = Rig::new(setup(oil)).run(SAMPLES, events);
        let stuck = screen(60).filter(|t| !(0.6..0.9).contains(t));
        let rows = run_in_frames(&mut Rig::new(setup(oil)), stuck, events);
        same(&rows, &alone);
    }
}

#[test]
fn e74_convergencia() {
    let with =
        |plant: Reduced, steps| run(&mut plant.with(pid(NOMINAL), 0.05, steps), SAMPLES, events);
    for plant in [OIL, AIR] {
        let [four, eight, sixteen] = [4, 8, 16].map(|n| with(plant, n));
        for other in [&four, &eight] {
            for (a, b) in other.iter().zip(&sixteen) {
                near("posição (mm)", 1000.0 * a.place, 1000.0 * b.place, 0.01);
            }
            let (a, b) = (metrics(other), metrics(&sixteen));
            let times = [(a.settle, b.settle), (a.recover, b.recover)];
            for (a, b) in times {
                near("tempo", a.unwrap(), b.unwrap(), PERIOD + 1e-9);
            }
        }
    }
}

#[test]
fn e75_pausa_e_restauracao() {
    for oil in [true, false] {
        let alone = Rig::new(setup(oil)).run(SAMPLES, events);
        // Uma pausa aos 4,1 s: os quadros continuam a chegar, com o relógio parado.
        let paused = (screen(60).take_while(|t| *t < 4.1))
            .chain([4.1; 200])
            .chain(screen(60).skip_while(|t| *t < 4.1));
        let rows = run_in_frames(&mut Rig::new(setup(oil)), paused, events);
        same(&rows, &alone);
        // Um instantâneo guarda tudo: a cópia continua como se nada fosse, e sem mexer no original.
        let mut first = Rig::new(setup(oil));
        let mut rows = first.run(2050, events);
        let mut copy = first.clone();
        first.run(100, |_| [0.02, 0.0]);
        rows.extend(copy.run(SAMPLES - 2050, |k| events(k + 2050)));
        same(&rows, &alone);
        // Começar outra vez é voltar às condições iniciais.
        same(&Rig::new(setup(oil)).run(1000, events), &alone[..1000]);
    }
}

// --- E76: o transmissor sem alimentação -----------------------------------------------------------

/// Quanto uma carga empurra um cilindro com as duas câmaras fechadas (m), a partir de uma amostra
/// antes dela. É o equilíbrio de A·(pA − pB) com a carga: p·V constante no ar, e o módulo no óleo.
fn given_way(row: &Row, oil: bool) -> f64 {
    let [pa, pb] = row.pressures;
    let [va, vb] = [1e-4 + 1e-3 * row.place, 1e-4 + 1e-3 * (0.2 - row.place)];
    let holds = |d: f64| {
        let [da, db] = [1e-3 * d / va, 1e-3 * d / vb];
        let (a, b) = match oil {
            true => (pa + 1e8 * da, pb - 1e8 * db),
            false => (pa / (1.0 - da), pb / (1.0 + db)),
        };
        1e-3 * (a - b)
    };
    let (mut low, mut high) = (0.0, 0.05);
    for _ in 0..60 {
        let middle = (low + high) / 2.0;
        match holds(middle) < 100.0 {
            true => low = middle,
            false => high = middle,
        }
    }
    low
}

#[test]
fn e76_transmissor_sem_alimentacao() {
    for oil in [true, false] {
        let mut rig = Rig::new(setup(oil));
        let before = rig.run(2000, events);
        let kept = rig.pid.integral();
        // Aos 4 s falta a alimentação do transmissor, e chega a carga. A pressão fica ligada.
        rig.feed(0.0);
        let lost = rig.run(500, |_| events(2000));
        let first = &lost[0];
        assert_eq!(first.read.quality, Quality::Open);
        near("no laço", first.amps, 0.0, 1e-6);
        assert_eq!(rig.pid.mode(), Mode::Failed);
        for r in &lost {
            assert_eq!(r.terms.out, 0.0);
            near("comando neutro", r.volts, 5.0, 1e-5);
        }
        assert_eq!(rig.pid.integral(), kept, "a integral fica como estava");
        // Ninguém prende o cilindro: recua até as câmaras fechadas aguentarem a carga.
        let end = &lost[499];
        let back = before[1999].place - end.place;
        near(
            "recua (mm)",
            1000.0 * back,
            1000.0 * given_way(&before[1999], oil),
            0.01,
        );
        near("parado", end.speed, 0.0, 1e-4);
        near(
            "Δp",
            (end.pressures[0] - end.pressures[1]) / 1e5,
            1.0,
            0.005,
        );

        // A alimentação volta, mas só se retoma quando alguém confirmar.
        rig.feed(24.0);
        let waiting = rig.run(100, |_| events(2000));
        assert!(waiting.iter().all(|r| r.read.is_good()));
        assert!(waiting.iter().all(|r| r.terms.out == 0.0));
        rig.pid.confirm();
        let again = rig.run(1500, |_| events(2000));
        assert_eq!((again[0].terms.d, again[0].terms.i), (0.0, kept));
        assert_eq!(again[0].terms.quality, Quality::Good);
        near("volta (mm)", 1000.0 * again[1499].place, 100.0, 1.0);
    }
}

#[test]
fn e76_a_meio_do_movimento() {
    for oil in [true, false] {
        let mut rig = Rig::new(setup(oil));
        let cut = rig.run(301, events).pop().unwrap();
        assert!(cut.speed > 0.1);
        rig.feed(0.0);
        let rows = rig.run(1500, |_| [0.1, 0.0]);
        let end = &rows[1499];
        // Ainda anda enquanto a válvula fecha, e fica onde parar.
        assert!(end.place > cut.place + 0.001 && end.place < 0.2);
        near("parado", end.speed, 0.0, 1e-4);
        near(
            "sem carga",
            (end.pressures[0] - end.pressures[1]) / 1e5,
            0.0,
            0.005,
        );
    }
}

// --- E77: a carga do óleo chega ao motor ----------------------------------------------------------

const PUMP: Displacement = Displacement(10.0);

/// Uma bomba ideal que tira do reservatório para uma linha com uma passagem de volta.
struct Station {
    oil: Rede,
    line: usize,
}

impl Station {
    fn new() -> Self {
        let mut oil = Rede::de_oleo();
        let (tank, line) = (oil.atmosfera(), oil.volume(100.0, 0.1));
        oil.liga(tank, line, 0.0, Regra::Folga);
        oil.liga(line, tank, 0.0, Regra::Livre);
        Self { oil, line }
    }

    /// Aperta a passagem até 15 l/min fazerem esta queda (bar).
    fn load(&mut self, bar: f64) {
        self.oil.ramos[1].condutancia = 15.0 / (100.0 * bar).sqrt();
    }

    fn kpa(&self) -> f64 {
        self.oil.volumes[self.line].kpa - 100.0
    }

    /// O veio andou a esta velocidade durante `dt`. Devolve o binário que o óleo lhe pede.
    fn turn(&mut self, speed: f64, dt: f64) -> f64 {
        self.oil.ramos[0].regra = Regra::Deslocamento {
            lpm: PUMP.litres_per_minute(speed),
            maxima_kpa: 25_000.0,
        };
        self.oil.passo(dt);
        PUMP.torque(self.kpa())
    }
}

/// Um motor, ou uma velocidade imposta, com a bomba no veio.
fn settle(c: &mut Circuit, shaft: usize, load: usize, oil: &mut Station) {
    for _ in 0..1000 {
        let torque = oil.turn(c.volts(shaft), 0.001);
        c.replace(load, Current(torque)).unwrap();
        c.step(0.001).unwrap();
    }
}

#[test]
fn e77_velocidade_imposta() {
    let speed = 1500.0 * PI / 30.0;
    let mut c = Circuit::default();
    let [axis, frame] = shaft(&mut c, 0.01);
    let drive = c.connect(axis, frame, Voltage(Dc(speed))).unwrap();
    let load = c.connect(axis, frame, Current(0.0)).unwrap();
    let mut oil = Station::new();
    c.step(0.001).unwrap();
    for (bar, kilowatts, torque) in [(50.0, 1.25, 7.958), (100.0, 2.5, 15.915)] {
        oil.load(bar);
        settle(&mut c, axis, load, &mut oil);
        close("pressão", oil.kpa() / 100.0, bar, 0.0);
        close("caudal", oil.oil.caudal(1), 15.0, 0.0);
        let reaction = c.reading(drive).unwrap().amps.abs();
        close("reação no eixo", reaction, torque, 0.0);
        close(
            "potência",
            reaction * c.volts(axis) / 1000.0,
            kilowatts,
            0.0,
        );
    }
}

#[test]
fn e77_o_motor_abranda() {
    // 1,2 N·m/A e 2 Ω, com a tensão que dá 1500 rpm contra 50 bar.
    let mut c = Circuit::default();
    let plus = c.node(Some(Dc(201.758_471)));
    let ends = shaft(&mut c, 0.01);
    let rotor = Rotor {
        ohms: 2.0,
        field: Field::Magnet(1.2),
    };
    let motor = Machine::wire(&mut c, rotor, 0.0, [plus, ends[1]], [0; 2], ends).unwrap();
    let load = c.connect(ends[0], ends[1], Current(0.0)).unwrap();
    let mut oil = Station::new();
    // Com a passagem apertada para o dobro da pressão, o motor perde velocidade, passa menos óleo e
    // a pressão fica nos 89,3 bar. As quatro contas resolvidas à parte.
    for (bar, rpm, litres, kpa, torque) in [
        (50.0, 1500.0, 15.0, 5000.0, 7.957_75),
        (100.0, 1417.135, 14.171_35, 8925.65, 14.205_6),
    ] {
        oil.load(bar);
        settle(&mut c, ends[0], load, &mut oil);
        let now = motor.running(&c);
        close("rotação", now.speed * 30.0 / PI, rpm, 0.0);
        close("caudal", oil.oil.caudal(1), litres, 0.0);
        close("pressão", oil.kpa(), kpa, 0.0);
        close("binário", now.torque, torque, 0.0);
        close("corrente", now.amps, torque / 1.2, 0.0);
        let given = litres / 60_000.0 * kpa * 1000.0;
        close("o veio dá o que o óleo leva", now.shaft_watts(), given, 0.0);
        close(
            "a rede dá o resto",
            now.electric_watts(),
            given + now.copper,
            0.0,
        );
    }
}
