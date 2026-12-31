//! As duas bancadas do cilindro em malha fechada: a reduzida, só com o controlador do programa, e a
//! completa, em que tudo é do programa. As medidas de uma resposta são as do protocolo de
//! `Lote-E-criterios.md`.

use fluidos::rede::{
    condutancia_bocal, condutancia_orificio, Aresta, Camara, CarretelContinuo, Embolo, Perfil,
    Rede, Regra,
};
use rustsimu_core::sim::solver::blocks::{Block, Kind, Pid, Rules, Terms};
use rustsimu_core::sim::solver::signals::{
    link, Body, Channel, Clock, CurrentOutput, LoopInput, Quality, Sample, Span, Transmitter, Unit,
    VoltageOutput,
};
use rustsimu_core::sim::solver::values::{Circuit, Element::*, Source::Dc};

/// O período do controlador (s), e quantos passos a planta faz em cada um.
pub const PERIOD: f64 = 0.002;
pub const STEPS: usize = 4;
/// Os 8 s do ensaio, com os dois extremos.
pub const SAMPLES: usize = 4001;
/// O pedido muda aos 0,5 s e a carga aos 4 s.
const MOVE: usize = 250;
const LOAD: usize = 2000;
/// Meio segundo: o que se exige ver dentro da banda, e a janela do erro final.
const HALF: usize = 250;

/// Os ganhos nominais da B50.
pub const NOMINAL: Rules = Rules {
    kp: 50.0,
    ki: 60.0,
    kd: 1.0,
    filter: 0.02,
    limits: [-1.0, 1.0],
    offset: 0.0,
    reversed: false,
    holds_at_limit: true,
    neutral: 0.0,
};

/// O pedido e a carga em cada amostra: 50 mm, 100 mm aos 0,5 s, e 100 N aos 4 s.
pub fn events(k: usize) -> [f64; 2] {
    [
        if k < MOVE { 0.05 } else { 0.1 },
        if k < LOAD { 0.0 } else { 100.0 },
    ]
}

/// Uma amostra, em unidades SI, lida antes de a planta andar.
#[derive(Debug, Clone, Default)]
pub struct Row {
    pub request: f64,
    /// O pedido que o controlador usou.
    pub used: f64,
    pub read: Sample,
    pub place: f64,
    pub speed: f64,
    pub terms: Terms,
    /// A corrente do sensor (A), e a tensão do comando (V).
    pub amps: f64,
    pub volts: f64,
    pub spool: f64,
    /// Por aresta: a área (mm²) e o caudal (l/min).
    pub areas: [f64; 4],
    pub flows: [f64; 4],
    /// Das câmaras A e B, absolutas (Pa). Na reduzida, só a diferença conta.
    pub pressures: [f64; 2],
    pub load: f64,
}

// --- O andamento ----------------------------------------------------------------------------------

/// Uma bancada: o que faz numa amostra, e o que a planta anda entre duas.
pub trait Plant {
    /// Os passos da planta em cada amostra.
    fn steps(&self) -> usize;
    /// Uma amostra, com este pedido e esta carga.
    fn sample(&mut self, event: [f64; 2]) -> Row;
    /// Um passo da planta.
    fn flow(&mut self);
}

pub fn run(plant: &mut impl Plant, samples: usize, events: impl Fn(usize) -> [f64; 2]) -> Vec<Row> {
    let mut row = |k| {
        let row = plant.sample(events(k));
        (0..plant.steps()).for_each(|_| plant.flow());
        row
    };
    (0..samples).map(&mut row).collect()
}

/// O mesmo, mas ao ritmo dos quadros de um ecrã, que chegam nestes instantes. Os passos são sempre
/// do mesmo tamanho: em cada quadro fazem-se os que já são devidos.
pub fn run_in_frames(
    plant: &mut impl Plant,
    frames: impl Iterator<Item = f64>,
    events: impl Fn(usize) -> [f64; 2],
) -> Vec<Row> {
    let mut clock = Clock::new(PERIOD / plant.steps() as f64).unwrap();
    let (mut rows, mut step) = (vec![], 0);
    for now in frames {
        for _ in 0..clock.take(now) {
            if step % plant.steps() == 0 {
                rows.push(plant.sample(events(rows.len())));
            }
            plant.flow();
            step += 1;
        }
    }
    rows
}

// --- As medidas -----------------------------------------------------------------------------------

/// Em mm e s. Os tempos são `None` se a resposta não ficar na banda de ±1 mm.
#[derive(Debug, Clone, Copy)]
pub struct Metrics {
    pub over: f64,
    pub settle: Option<f64>,
    pub off: f64,
    pub recover: Option<f64>,
    pub last: f64,
}

pub fn metrics(rows: &[Row]) -> Metrics {
    let error: Vec<f64> = rows.iter().map(|r| 1000.0 * r.place - 100.0).collect();
    let most = |part: &[f64]| part.iter().fold(0.0, |m: f64, e| m.max(e.abs()));
    // Da mudança até à primeira amostra depois de sair da banda pela última vez.
    let inside = |part: &[f64]| {
        let out = part.iter().rposition(|e| e.abs() > 1.0);
        let first = out.map_or(0, |k| k + 1);
        (part.len() - first >= HALF).then_some(first as f64 * PERIOD)
    };
    let (moving, loaded) = (&error[MOVE..LOAD], &error[LOAD..]);
    Metrics {
        over: moving.iter().fold(0.0, |m: f64, e| m.max(*e)),
        settle: inside(moving),
        off: most(loaded),
        recover: inside(loaded),
        last: most(&error[error.len() - HALF - 1..]),
    }
}

// --- A reduzida -----------------------------------------------------------------------------------

/// A planta da B50: o módulo efetivo (Pa) e o que a válvula perde com a pressão (m³/(s·Pa)).
#[derive(Debug, Clone, Copy)]
pub struct Reduced {
    pub stiffness: f64,
    pub droop: f64,
}

pub const OIL: Reduced = Reduced {
    stiffness: 1e8,
    droop: 2e-10,
};
pub const AIR: Reduced = Reduced {
    stiffness: 5e5,
    droop: 5e-10,
};

impl Reduced {
    /// As derivadas da posição, da velocidade, da diferença de pressão e do carretel.
    fn slope(&self, [_, v, dp, s]: [f64; 4], u: f64, load: f64) -> [f64; 4] {
        let flow = 2e-4 * s - self.droop * dp;
        [
            v,
            (1e-3 * dp - 400.0 * v - load) / 10.0,
            4.0 * self.stiffness / 4e-4 * (flow - 1e-3 * v),
            (u - s) / 0.02,
        ]
    }

    /// A planta à espera de um controlador, com `steps` passos por amostra.
    pub fn with<C: FnMut(f64, Sample) -> Terms>(
        self,
        control: C,
        start: f64,
        steps: usize,
    ) -> Model<C> {
        Model {
            plant: self,
            control,
            x: [start, 0.0, 0.0, 0.0],
            held: [0.0; 2],
            steps,
        }
    }

    /// Corre o PID do programa contra a planta.
    pub fn run(&self, rules: Rules, start: f64, events: impl Fn(usize) -> [f64; 2]) -> Vec<Row> {
        run(&mut self.with(pid(rules), start, STEPS), SAMPLES, events)
    }
}

/// O PID do programa, sem mais nada à volta.
pub fn pid(rules: Rules) -> impl FnMut(f64, Sample) -> Terms + Clone {
    let mut pid = Pid::new(rules);
    move |request, read| pid.sample(request, read, true, PERIOD)
}

/// A planta reduzida com um controlador qualquer.
#[derive(Clone)]
pub struct Model<C> {
    plant: Reduced,
    control: C,
    /// A posição, a velocidade, a diferença de pressão e o carretel.
    x: [f64; 4],
    /// O comando e a carga, parados até à amostra seguinte.
    held: [f64; 2],
    steps: usize,
}

impl<C: FnMut(f64, Sample) -> Terms> Plant for Model<C> {
    fn steps(&self) -> usize {
        self.steps
    }

    fn sample(&mut self, [request, load]: [f64; 2]) -> Row {
        let [place, speed, dp, spool] = self.x;
        let read = Sample::good(place);
        let terms = (self.control)(request, read);
        self.held = [terms.out, load];
        Row {
            request,
            used: request,
            read,
            place,
            speed,
            terms,
            spool,
            pressures: [dp, 0.0],
            load,
            ..Row::default()
        }
    }

    /// Runge–Kutta de quarta ordem.
    fn flow(&mut self) {
        let (x, h, [u, load]) = (self.x, PERIOD / self.steps as f64, self.held);
        let at = |k: [f64; 4], h: f64| {
            let moved = std::array::from_fn(|i| x[i] + h * k[i]);
            self.plant.slope(moved, u, load)
        };
        let a = at([0.0; 4], 0.0);
        let b = at(a, h / 2.0);
        let c = at(b, h / 2.0);
        let d = at(c, h);
        self.x = std::array::from_fn(|i| x[i] + h / 6.0 * (a[i] + 2.0 * b[i] + 2.0 * c[i] + d[i]));
    }
}

// --- A completa -----------------------------------------------------------------------------------

/// O que se pode mudar no circuito completo.
#[derive(Debug, Clone, Copy)]
pub struct Setup {
    pub oil: bool,
    pub rules: Rules,
    /// O pedido passa por um limitador com o curso do cilindro.
    pub limited: bool,
    /// O transmissor dá 20 mA a 0 mm.
    pub backwards: bool,
    /// Os passos que a rede de ar ou de óleo faz por amostra.
    pub steps: usize,
}

/// Os ganhos do circuito completo, fixados por uma conta à parte antes de o ensaio correr aqui.
pub fn gains(oil: bool) -> Rules {
    match oil {
        true => NOMINAL,
        false => Rules {
            kp: 25.0,
            ki: 10.0,
            kd: 2.0,
            ..NOMINAL
        },
    }
}

/// O cilindro, a válvula, o sensor `LT01`, o controlador e os fios entre eles.
#[derive(Clone)]
pub struct Rig {
    net: Rede,
    spool: CarretelContinuo,
    first: usize,
    chambers: [usize; 2],
    c: Circuit,
    /// A alimentação do transmissor: o ramo da fonte e o nó.
    feed: [usize; 2],
    transmitter: Transmitter,
    sensor: CurrentOutput,
    burden: usize,
    input: LoopInput,
    channel: Channel,
    limit: Option<Block>,
    pub pid: Pid,
    command: VoltageOutput,
    valve_input: usize,
    valve: Span,
    /// O que entrou em cada câmara desde o princípio (l).
    pub entered: [f64; 2],
    k: usize,
    steps: usize,
}

const STROKE: f64 = 0.2;

impl Rig {
    pub fn new(setup: Setup) -> Self {
        let (mut net, supply, start) = match setup.oil {
            true => (Rede::de_oleo(), 5100.0, 2600.0),
            false => (Rede::default(), 700.0, 400.0),
        };
        net.modulo_kpa = 100_000.0;
        let [p, t] = [0; 2].map(|_| net.atmosfera());
        net.volumes[p].kpa = supply;
        // 100 cm³ mortos e 10 cm² por lado: 150 e 250 cm³ a 50 mm.
        let [a, b] = [0; 2].map(|_| net.volume(start, 0.1));
        net.embolos.push(Embolo {
            camaras: vec![Camara::avanco(a, 10.0), Camara::retorno(b, 10.0, 20.0)],
            curso: 20.0,
            posicao: 0.25,
            massa: 10.0,
            atrito: [4.0, 0.0],
            ..Embolo::default()
        });
        let edge = Aresta {
            de: 0,
            para: 0,
            positiva: true,
            perfil: Perfil::default(),
            cheia: match setup.oil {
                true => condutancia_orificio(4.0, 0.65, 850.0),
                false => condutancia_bocal(4.0, 0.65, 293.15),
            },
            fuga: 0.0,
            regra: if setup.oil {
                Regra::Livre
            } else {
                Regra::Bocal
            },
        };
        // O lado positivo avança: P→A e B→T, ou 1→4 e 2→3.
        let (spool, ports) = match setup.oil {
            true => (CarretelContinuo::quatro_tres(0.02, edge), vec![p, t, a, b]),
            false => (
                CarretelContinuo::cinco_tres(0.02, edge),
                vec![p, b, t, a, t],
            ),
        };
        let first = spool.liga(&mut net, &ports);

        let mut c = Circuit::default();
        let (plus, zero) = (c.node(None), c.node(Some(Dc(0.0))));
        let supply = c.connect(plus, zero, Voltage(Dc(24.0))).unwrap();
        let [signal, order] = [0; 2].map(|_| c.node(None));
        let sensor = CurrentOutput::wire(&mut c, [plus, signal], 10.0).unwrap();
        let burden = c.connect(signal, zero, Resistor(250.0)).unwrap();
        let command = VoltageOutput::wire(&mut c, [zero, order], 1.0).unwrap();
        let valve_input = c.connect(order, zero, Resistor(1e7)).unwrap();
        let ends = match setup.backwards {
            true => [STROKE, 0.0],
            false => [0.0, STROKE],
        };
        Self {
            net,
            spool,
            first,
            chambers: [a, b],
            c,
            feed: [supply, plus],
            transmitter: Transmitter {
                span: Span::new(ends, [0.004, 0.02]).unwrap(),
                least_supply: 12.0,
                on_failure: 0.0,
            },
            sensor,
            burden,
            input: LoopInput {
                span: Span::new([0.0, STROKE], [1.0, 5.0]).unwrap(),
            },
            channel: Channel::new(PERIOD, 5.0 * PERIOD).unwrap(),
            limit: setup.limited.then(|| {
                Block::new(Kind::Limit {
                    low: 0.0,
                    high: STROKE,
                })
                .unwrap()
            }),
            pid: Pid::new(setup.rules),
            command,
            valve_input,
            valve: Span::new([-1.0, 1.0], [0.0, 10.0]).unwrap(),
            entered: [0.0; 2],
            k: 0,
            steps: setup.steps,
        }
    }

    /// O que cada câmara tem (l de óleo ou de ar livre).
    pub fn held(&self, oil: bool) -> [f64; 2] {
        let all = if oil {
            self.net.oleo()
        } else {
            self.net.ar_livre()
        };
        self.chambers.map(|n| all[n])
    }

    /// A posição, pela TAG do sensor.
    fn sense(&self) -> Sample {
        let bodies = [Body {
            id: 0,
            scope: "=E70",
            tag: "-LT01",
            unit: Unit::Metre,
        }];
        match link(&bodies, "=E70", "LT01", Unit::Metre) {
            Ok(id) => Sample::good(self.net.embolos[id].posicao * STROKE),
            Err(_) => Sample::with(0.0, Quality::Unlinked),
        }
    }

    /// Muda a alimentação do transmissor (V). A do resto fica como está.
    pub fn feed(&mut self, volts: f64) {
        let [source, _] = self.feed;
        self.c.replace(source, Voltage(Dc(volts))).unwrap();
        self.c.step(1e-9).unwrap();
    }

    pub fn run(&mut self, samples: usize, events: impl Fn(usize) -> [f64; 2]) -> Vec<Row> {
        run(self, samples, events)
    }
}

impl Plant for Rig {
    fn steps(&self) -> usize {
        self.steps
    }

    fn sample(&mut self, [request, load]: [f64; 2]) -> Row {
        let now = self.k as f64 * PERIOD;
        self.k += 1;
        let place = self.sense();
        // Antes da primeira conta ainda não há tensões na rede.
        if self.k == 1 {
            self.c.step(1e-9).unwrap();
        }
        let signal = (self.transmitter).signal(place, self.c.volts(self.feed[1]));
        self.sensor.drive(&mut self.c, signal.value).unwrap();
        self.c.step(PERIOD / 2.0).unwrap();
        let volts = self.c.reading(self.burden).unwrap().volts;
        self.channel.offer(now, Some(volts));
        let got = self.channel.read(now);
        let read = match got.is_good() {
            true => self.input.value(got.value),
            false => got,
        };
        let asked = [Sample::good(request), Sample::default(), Sample::default()];
        let used = (self.limit.as_ref()).map_or(request, |l| l.output(&asked, PERIOD).sample.value);
        let terms = self.pid.sample(used, read, true, PERIOD);
        self.command.drive(&mut self.c, 5.0 + 5.0 * terms.out);
        self.c.step(PERIOD / 2.0).unwrap();
        let volts = self.c.reading(self.valve_input).unwrap().volts;
        self.spool.pedido = self.valve.value(volts).value;
        let row = Row {
            request,
            used,
            read,
            place: place.value,
            speed: self.net.embolos[0].velocidade / 100.0,
            terms,
            amps: self.sensor.sent(&self.c).value,
            volts,
            spool: self.spool.posicao(),
            areas: std::array::from_fn(|n| 4.0 * self.spool.aberta(n)),
            flows: std::array::from_fn(|n| self.net.caudal(self.first + n)),
            pressures: self.chambers.map(|n| 1000.0 * self.net.volumes[n].kpa),
            load,
        };
        self.net.embolos[0].carga = load;
        row
    }

    fn flow(&mut self) {
        let h = PERIOD / self.steps as f64;
        self.spool.anda(h);
        self.spool.aplica(&mut self.net, self.first);
        self.net.passo(h);
        for n in self.first..self.first + 4 {
            let (de, para) = (self.net.ramos[n].de, self.net.ramos[n].para);
            let litres = self.net.caudal(n) * h / 60.0;
            for (chamber, entered) in self.chambers.iter().zip(&mut self.entered) {
                *entered += match *chamber {
                    n if n == para => litres,
                    n if n == de => -litres,
                    _ => 0.0,
                };
            }
        }
    }
}
