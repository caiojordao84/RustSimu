//! Proteção, supervisão e segurança: os ensaios D41 a D50 de `Lote-D-criterios.md`, na bancada.
//!
//! O T300 é o modelo térmico do documento: uma constante de tempo de 300 s, e dispara com o calor
//! a 1. O S2 é a lógica de segurança dele. A curva comercial está em `tests/fixtures/curvas`.

use crate::comando_no_tempo::{contact, H24, H24_OHMS};
use crate::comum::bancada::near;
use crate::veios::shaft;
use rustsimu_core::sim::solver::control::{
    mean_square, next, Fault, Fuse, Heating, Magnetic, Overload, Phase, PhaseMonitor, Relay,
    Safety, SafetyTimes, WindowRms,
};
use rustsimu_core::sim::solver::values::{
    mains, Circuit, Element::*, Field, Machine, Rotor, Source::Dc,
};
use std::path::Path;

pub fn t300() -> Overload {
    Overload::new(Heating::Constant(300.0), 2.0, 0.5).unwrap()
}

/// Quantos segundos leva a disparar com uma corrente, em vezes a regulação.
pub fn seconds_to_trip(relay: &mut Overload, times: f64, limit: f64) -> Option<f64> {
    let square = (times * relay.setting).powi(2);
    let mut now = 0.0;
    while now < 7200.0 {
        let dt = next(limit, &[relay.due(square)]);
        now += dt;
        if relay.follow(square, dt) {
            return Some(now);
        }
    }
    None
}

#[test]
fn d41_curva_termica_a_frio() {
    let points = [
        (1.2, 355.687),
        (1.5, 176.336),
        (2.0, 86.305),
        (3.0, 35.335),
        (7.2, 5.844),
    ];
    for limit in [0.05, 0.7, 1e6] {
        let mut last = f64::INFINITY;
        for (times, seconds) in points {
            let found = seconds_to_trip(&mut t300(), times, limit).unwrap();
            near("disparo", found, seconds, 0.001);
            assert!(found < last);
            last = found;
        }
        // À corrente de regulação, ou abaixo, nunca dispara.
        for times in [0.5, 1.0] {
            assert_eq!(seconds_to_trip(&mut t300(), times, limit), None);
        }
    }
}

#[test]
fn d41_corrente_que_varia() {
    // Uma corrente alternada aquece o mesmo que o valor eficaz dela, e uma pausa não apaga o calor.
    let (mut relay, mut now, mut last) = (t300(), 0.0_f64, 0.0);
    // Entre duas amostras a corrente conta como uma reta: o passo é curto para ela seguir a onda.
    let dt = 0.0001;
    while !relay.tripped() && now < 10.0 {
        now += dt;
        let amps = 7.2 * 2.0 * 2.0_f64.sqrt() * (100.0 * std::f64::consts::PI * now).sin();
        relay.follow(mean_square(last, amps), dt);
        last = amps;
    }
    near("em alternada", now, 5.844, 0.01);
    // 2 Ir durante 40 s, 60 s de pausa, e outra vez 2 Ir: conta à parte, troço a troço.
    let mut relay = t300();
    relay.follow(16.0, 40.0);
    let first = 4.0 * (1.0 - (-40.0_f64 / 300.0).exp());
    near("primeiro troço", relay.heat(), first, 1e-9);
    relay.follow(0.0, 60.0);
    let paused = first * (-60.0_f64 / 300.0).exp();
    near("pausa", relay.heat(), paused, 1e-9);
    let found = seconds_to_trip(&mut relay, 2.0, 0.3).unwrap();
    near("disparo", found, 300.0 * ((4.0 - paused) / 3.0).ln(), 1e-6);
}

#[test]
fn d42_memoria_termica() {
    let cold = seconds_to_trip(&mut t300(), 2.0, 0.1).unwrap();
    near("a frio", cold, 86.305, 0.001);
    let mut warm = t300().warm(0.75);
    // Cortar e voltar a ligar, sem tempo de arrefecer, não muda nada.
    warm.follow(0.0, 0.0);
    near("calor", warm.heat(), 0.75, 1e-12);
    let found = seconds_to_trip(&mut warm, 2.0, 0.1).unwrap();
    near("a quente", found, 24.013, 0.001);
}

#[test]
fn d43_arrefecimento_e_rearme() {
    let mut relay = t300().warm(1.0);
    assert!(relay.tripped() && !relay.reset());
    near("falta", relay.due(0.0).unwrap(), 207.944, 0.001);
    relay.follow(0.0, 200.0);
    assert!(!relay.reset(), "rearmou aos 200 s");
    relay.follow(0.0, 7.943);
    assert!(!relay.reset(), "rearmou antes do tempo");
    relay.follow(0.0, 0.002);
    assert!(relay.tripped(), "rearmou sem ordem");
    relay.follow(0.0, 5000.0);
    assert!(relay.tripped(), "rearmou sem ordem");
    assert!(relay.reset() && !relay.tripped());
    let mut relay = t300().warm(1.0);
    relay.automatic = true;
    relay.follow(0.0, 207.9);
    assert!(relay.tripped());
    relay.follow(0.0, 0.1);
    assert!(!relay.tripped(), "o rearme automático não pegou");
}

/// A curva publicada: vezes Ir, e os segundos a frio com três fases, a frio com duas e a quente.
fn class_10a() -> Vec<[f64; 4]> {
    let file = "tests/fixtures/curvas/classe_10a.csv";
    let text = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(file)).unwrap();
    let row = |line: &str| {
        let values: Vec<f64> = line.split(',').map(|x| x.parse().unwrap()).collect();
        <[f64; 4]>::try_from(values).unwrap()
    };
    text.lines().skip(1).map(row).collect()
}

/// O tempo publicado a uma corrente, a direito em escalas logarítmicas.
fn published(rows: &[[f64; 4]], column: usize, times: f64) -> f64 {
    let at = rows
        .iter()
        .position(|r| r[0] >= times)
        .unwrap_or(rows.len() - 1)
        .max(1);
    let [a, b] = [&rows[at - 1], &rows[at]];
    let slope = (b[column] / a[column]).ln() / (b[0] / a[0]).ln();
    a[column] * (times / a[0]).powf(slope)
}

#[test]
fn d44_curva_comercial() {
    let rows = class_10a();
    // O modelo não leva os pontos de 1,3, 4, 6 e 10 vezes, que servem para o conferir.
    let model = |column: usize, first: f64| {
        let mut points = vec![[first, 7200.0]];
        let taken = [1.2, 1.5, 2.0, 3.0, 5.0, 7.2, 15.0];
        points.extend(
            rows.iter()
                .filter(|r| taken.contains(&r[0]))
                .map(|r| [r[0], r[column]]),
        );
        let heating = Heating::Curve {
            points,
            cooling: 300.0,
            settled: 0.46,
        };
        Overload::new(heating, 2.5, 0.5).unwrap()
    };
    // A tolerância do limiar, 1,14 ± 0,06, passada a tempos: a banda de cada corrente.
    let share = 0.06 / 1.14;
    let inside = |found: f64, column: usize, times: f64| {
        let slow = published(&rows, column, times * (1.0 - share));
        let fast = published(&rows, column, times * (1.0 + share));
        println!("{times} Ir: {found:.1} s ({fast:.1} a {slow:.1})");
        assert!((fast..=slow).contains(&found), "{found} s a {times} Ir");
    };
    for (column, first) in [(1, 1.12), (2, 1.0)] {
        for times in [1.3, 2.0, 4.0, 6.0, 7.2, 10.0] {
            let found = seconds_to_trip(&mut model(column, first), times, 0.5).unwrap();
            inside(found, column, times);
        }
    }
    // A norma: a 7,2 Ir, a classe 10A dispara entre 2 e 10 s.
    let locked = seconds_to_trip(&mut model(1, 1.12), 7.2, 0.5).unwrap();
    assert!((2.0..=10.0).contains(&locked));
    // Abaixo de 1,08 não dispara, por muito que dure; a 1,20 já disparou em duas horas.
    for times in [0.8, 1.0, 1.05, 1.08] {
        let mut relay = model(1, 1.12);
        assert_eq!(seconds_to_trip(&mut relay, times, 60.0), None);
        assert!(relay.heat() < 0.6);
    }
    assert!(seconds_to_trip(&mut model(1, 1.12), 1.2, 60.0).is_some());
    // A quente, depois de muito tempo à corrente de regulação.
    for times in [2.0, 4.0, 6.0, 7.2, 10.0] {
        let mut relay = model(1, 1.12);
        relay.follow(2.5 * 2.5, 36_000.0);
        inside(seconds_to_trip(&mut relay, times, 0.5).unwrap(), 3, times);
    }
}

#[test]
fn d45_disparo_magnetico() {
    const RATED: f64 = 2.5;
    for limit in [0.0001, 0.0015, 1.0_f64] {
        let mut breaker = Magnetic::new(8.0 * RATED, 0.005, 0.003);
        let mut pulse = |times: f64, seconds: f64| {
            let (mut now, mut ordered, mut opened) = (0.0, None, None);
            while seconds - now > 1e-12 {
                let amps = times * RATED;
                let dt = next(limit.min(seconds - now), &[breaker.due(amps)]);
                now += dt;
                breaker.follow(amps, dt);
                ordered = ordered.or(breaker.ordered().then_some(now));
                opened = opened.or(breaker.opened().then_some(now));
            }
            (ordered, opened)
        };
        for (times, seconds) in [(7.9, 0.02), (0.0, 0.01), (8.1, 0.004), (0.0, 0.01)] {
            assert_eq!(pulse(times, seconds), (None, None), "{times} In");
        }
        let (ordered, opened) = pulse(8.1, 0.01);
        near("ordem", ordered.unwrap(), 0.005, 1e-9);
        near("abertura", opened.unwrap(), 0.008, 1e-9);
        breaker.reset();
        assert!(!breaker.opened());
        // O limiar é inclusivo.
        breaker.follow(8.0 * RATED, 0.005);
        assert!(breaker.ordered() && !breaker.opened());
    }
}

#[test]
fn d46_fusivel() {
    for limit in [0.0007, 0.03, 10.0_f64] {
        let mut fuse = Fuse::new(100.0);
        let mut now = 0.0;
        while 0.5 - now > 1e-12 {
            let dt = next(limit.min(0.5 - now), &[fuse.due(100.0)]);
            fuse.follow(100.0, dt);
            now += dt;
        }
        near("energia", fuse.energy(), 50.0, 1e-9);
        while !fuse.blown() {
            let dt = next(limit, &[fuse.due(400.0)]);
            fuse.follow(400.0, dt);
            now += dt;
        }
        near("pré-arco", now, 0.625, 1e-9);
        // Fica aberto, mesmo sem corrente, até se trocar o cartucho.
        assert!(fuse.follow(0.0, 1000.0) && fuse.due(400.0).is_none());
        fuse.replace();
        assert!(!fuse.blown());
        near("novo", fuse.energy(), 0.0, 0.0);
    }
}

#[test]
fn d46_o_fusivel_corta_o_circuito() {
    // 24 V em 1,2 Ω: 20 A, e 100 A²s ao fim de 0,25 s.
    let mut c = Circuit::default();
    let [supply, zero] = [24.0, 0.0].map(|v| c.node(Some(Dc(v))));
    let middle = c.node(None);
    let link = c.connect(supply, middle, contact(true)).unwrap();
    c.connect(middle, zero, Resistor(1.2)).unwrap();
    let (mut fuse, mut last) = (Fuse::new(100.0), 20.0);
    for _ in 0..500 {
        c.step(0.001).unwrap();
        let amps = c.reading(link).unwrap().amps;
        if !fuse.blown() && fuse.follow(mean_square(last, amps), 0.001) {
            near("corte", c.seconds(), 0.25, 0.00101);
            c.replace(link, contact(false)).unwrap();
        }
        last = amps;
    }
    assert!(fuse.blown());
    near("corrente", c.reading(link).unwrap().amps, 0.0, 1e-6);
}

#[test]
fn d47_rele_de_falta_de_fase() {
    const PHASE: f64 = 230.0;
    for lost in 0..3 {
        for limit in [0.001, 0.07, 1.0_f64] {
            let mut monitor = PhaseMonitor::new(0.8 * PHASE, 0.2, 0.0, false);
            let mut hold = |volts: f64, seconds: f64| {
                let mut all = [PHASE; 3];
                all[lost] = volts;
                let (mut now, mut fell) = (0.0, None);
                while seconds - now > 1e-12 {
                    let dt = next(limit.min(seconds - now), &[monitor.due(all, false)]);
                    now += dt;
                    let allowed = monitor.follow(all, false, dt);
                    fell = fell.or((!allowed).then_some(now));
                }
                (fell, monitor.cause())
            };
            assert_eq!(hold(PHASE, 0.5), (None, None));
            assert_eq!(hold(0.0, 0.15).0, None);
            assert_eq!(hold(PHASE, 0.1).0, None);
            let (fell, cause) = hold(0.0, 0.3);
            near("queda", fell.unwrap(), 0.2, 1e-9);
            assert_eq!(cause, Some(Phase::Missing(lost)));
            // O limiar: a 81 % está presente.
            assert_eq!(hold(0.81 * PHASE, 0.5), (None, None));
            near("a 79 %", hold(0.79 * PHASE, 0.3).0.unwrap(), 0.2, 1e-9);
        }
    }
}

#[test]
fn d47_mede_tensoes_e_a_ordem_das_fases() {
    // Sem carga nenhuma não há corrente, e as fases estão lá. A troca de duas só conta se vigiada.
    for (swapped, order) in [(false, false), (false, true), (true, false), (true, true)] {
        let mut c = Circuit::default();
        let mut sources = mains(230.0, 50.0);
        if swapped {
            sources.swap(1, 2);
        }
        let neutral = c.node(Some(Dc(0.0)));
        let phases = sources.map(|s| c.node(Some(s)));
        for p in phases {
            c.connect(p, neutral, contact(false)).unwrap();
        }
        let mut meters = [0; 3].map(|_| WindowRms::new(0.02));
        let mut monitor = PhaseMonitor::new(184.0, 0.2, 0.0, order);
        let mut before = [0.0; 3];
        for _ in 0..2500 {
            c.step(0.0002).unwrap();
            let now = phases.map(|p| c.volts(p));
            let rms = [0, 1, 2].map(|i| meters[i].follow(now[i], 0.0002));
            let reversed = PhaseMonitor::is_reversed(before, now);
            monitor.follow(rms, reversed, 0.0002);
            before = now;
        }
        assert_eq!(monitor.allowed(), !(swapped && order));
        let cause = (swapped && order).then_some(Phase::Reversed);
        assert_eq!(monitor.cause(), cause);
    }
}

const S2: SafetyTimes = SafetyTimes {
    off_after: 0.02,
    discrepancy: 0.1,
};

/// O S2 com dois contactores H24, e um M24 alimentado pelos contactos dos dois, em série.
pub struct Station {
    c: Circuit,
    motor: Machine,
    pub safety: Safety,
    pub relays: [Relay; 2],
    windings: [usize; 2],
    orders: [usize; 2],
    poles: [usize; 2],
    dt: f64,
    running: bool,
    pub channels: [bool; 2],
    reset: bool,
    start: bool,
}

impl Station {
    fn new(dt: f64) -> Self {
        let mut c = Circuit::default();
        let supply = c.node(Some(Dc(24.0)));
        let ends = shaft(&mut c, 0.01);
        let zero = ends[1];
        let mut orders = [0; 2];
        let windings = [0, 1].map(|i| {
            let top = c.node(None);
            orders[i] = c.connect(supply, top, contact(false)).unwrap();
            c.connect(top, zero, Resistor(H24_OHMS)).unwrap()
        });
        let [a, b] = [c.node(None), c.node(None)];
        let poles = [(supply, a), (a, b)].map(|(a, b)| c.connect(a, b, contact(false)).unwrap());
        let rotor = Rotor {
            ohms: 2.0,
            field: Field::Magnet(0.1),
        };
        let motor = Machine::wire(&mut c, rotor, 0.0, [b, zero], [zero, zero], ends).unwrap();
        Self {
            c,
            motor,
            safety: Safety::new(S2),
            relays: [Relay::new(H24, 0.002); 2],
            windings,
            orders,
            poles,
            dt,
            running: false,
            channels: [true; 2],
            reset: false,
            start: false,
        }
    }

    fn feedback(&self) -> bool {
        self.relays.iter().all(Relay::nc)
    }

    /// Passa um tempo e devolve quando caiu a permissão e quando se deu a discrepância.
    pub fn run(&mut self, seconds: f64) -> [Option<f64>; 2] {
        let (mut fell, mut fault, had) = (None, None, self.safety.fault());
        let steps = (seconds / self.dt).round() as usize;
        for i in 1..=steps {
            let (feedback, was) = (self.feedback(), self.safety.allowed());
            let allowed = self
                .safety
                .follow(self.channels, feedback, self.reset, self.dt);
            let now = i as f64 * self.dt;
            if was && !allowed {
                fell = Some(now);
            }
            if self.safety.fault() && !had {
                fault = fault.or(Some(now));
            }
            self.running = allowed && (self.start || self.running);
            for order in self.orders {
                self.c.replace(order, contact(self.running)).unwrap();
            }
            self.c.step(self.dt).unwrap();
            for k in [0, 1] {
                let volts = self.c.reading(self.windings[k]).unwrap().volts;
                self.relays[k].follow(volts, self.dt);
                let pole = contact(self.relays[k].no());
                self.c.replace(self.poles[k], pole).unwrap();
            }
        }
        [fell, fault]
    }

    fn press_reset(&mut self) -> bool {
        self.reset = true;
        self.run(0.1);
        self.reset = false;
        self.run(0.1);
        self.safety.allowed()
    }

    fn press_start(&mut self) -> bool {
        self.start = true;
        self.run(0.1);
        self.start = false;
        self.run(0.1);
        self.relays.iter().all(Relay::no)
    }

    fn speed(&self) -> f64 {
        self.motor.running(&self.c).speed
    }

    pub fn started(dt: f64) -> Self {
        let mut m = Self::new(dt);
        m.run(0.1);
        assert!(!m.press_start(), "arrancou sem permissão");
        assert!(m.press_reset());
        assert!(!m.running, "o rearme arrancou a máquina");
        assert!(m.press_start());
        m
    }
}

#[test]
fn d48_emergencia_de_dois_canais() {
    for dt in [0.001, 0.0005, 0.00025] {
        for open in [0, 1] {
            let mut m = Station::started(dt);
            let before = m.speed();
            assert!(before > 1.0);
            m.channels[open] = false;
            let [fell, fault] = m.run(0.2);
            near("permissão", fell.unwrap(), 0.02, 1e-9);
            near("discrepância", fault.unwrap(), 0.1, 1e-9);
            assert!(m.relays.iter().all(|r| !r.no()));
            // Sem alimentação, o eixo continua: a segurança tirou a ordem, não o movimento.
            let coasting = m.speed();
            assert!(coasting >= before);
            m.channels = [true; 2];
            m.run(1.0);
            assert!(!m.safety.allowed() && m.safety.fault() && !m.running);
            near("eixo", m.speed(), coasting, 0.01);
        }
    }
    // Os dois canais juntos, ou com menos de 100 ms de diferença: cai na mesma, e sem discrepância.
    let mut m = Station::started(0.001);
    m.channels = [false, true];
    m.run(0.05);
    m.channels = [false, false];
    m.run(1.0);
    assert!(!m.safety.allowed() && !m.safety.fault());
    // Uma abertura mais curta do que os 20 ms também faz cair a permissão.
    let mut m = Station::started(0.001);
    m.channels = [false, false];
    m.run(0.005);
    m.channels = [true; 2];
    m.run(0.1);
    assert!(!m.safety.allowed() && !m.running);
}

#[test]
fn d49_rearme_monitorizado() {
    let mut m = Station::started(0.001);
    m.channels[0] = false;
    m.run(0.15);
    // O rearme já premido antes de os canais voltarem não vale, por muito que se segure.
    m.reset = true;
    m.run(0.1);
    m.channels = [true; 2];
    m.run(1.0);
    assert!(!m.safety.allowed() && m.safety.fault());
    m.reset = false;
    m.run(0.1);
    assert!(!m.safety.allowed());
    assert!(m.press_reset() && !m.safety.fault());
    assert!(!m.running, "o rearme arrancou a máquina");
    assert!(m.press_start());
    // Premido ao ligar a alimentação, também não.
    let mut m = Station::new(0.001);
    m.reset = true;
    m.run(0.5);
    assert!(!m.safety.allowed());
}

#[test]
fn d50_contactor_colado() {
    for welded in [0, 1] {
        let mut m = Station::started(0.001);
        m.relays[welded].fault = Some(Fault::Welded);
        m.channels = [false; 2];
        m.run(0.2);
        let [stuck, other] = [m.relays[welded], m.relays[1 - welded]];
        // A bobina largou, e o contacto não.
        assert!(!stuck.coil.attracted() && stuck.no() && !stuck.nc());
        assert!(!other.no() && other.nc());
        let amps = m.c.reading(m.poles[0]).unwrap().amps;
        near("o outro cortou", amps, 0.0, 1e-6);
        m.channels = [true; 2];
        m.run(0.1);
        assert!(!m.feedback());
        assert!(!m.press_reset(), "rearmou com um contactor colado");
        assert!(!m.press_start());
        m.relays[welded].fault = None;
        m.run(0.1);
        assert!(m.feedback() && !m.safety.allowed());
        assert!(m.press_reset() && m.press_start());
    }
}

#[test]
fn curvas_que_nao_servem_sao_recusadas() {
    let curve = |points: &[[f64; 2]], settled: f64| {
        let heating = Heating::Curve {
            points: points.to_vec(),
            cooling: 300.0,
            settled,
        };
        Overload::new(heating, 1.0, 0.5).is_some()
    };
    assert!(curve(&[[1.1, 7200.0], [7.2, 6.0]], 0.5));
    // Um só ponto, correntes fora de ordem, um tempo que cresce, e calor que dispararia sozinho.
    assert!(!curve(&[[1.1, 7200.0]], 0.5));
    assert!(!curve(&[[7.2, 7200.0], [1.1, 6.0]], 0.5));
    assert!(!curve(&[[1.1, 6.0], [7.2, 7200.0]], 0.5));
    assert!(!curve(&[[1.1, 7200.0], [7.2, 6.0]], 0.9));
    for (tau, setting, reset) in [(0.0, 1.0, 0.5), (300.0, 0.0, 0.5), (300.0, 1.0, 1.0)] {
        assert!(Overload::new(Heating::Constant(tau), setting, reset).is_none());
    }
}
