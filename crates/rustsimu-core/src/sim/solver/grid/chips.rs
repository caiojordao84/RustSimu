//! Os semicondutores, a fonte de corrente e as lâmpadas que aquecem na rede da folha: que curva é cada peça e por onde a
//! corrente lhe passa. Os ajustes de cada uma leem-se em [`read`].

mod read;

use super::controls::Control;
use super::machines::Turning;
use super::Ramp;
use crate::model::network::BranchReading;
use crate::model::SchematicItem;
use crate::sim::instruments::{Probe, Tester};
use crate::sim::solver::values::{
    Amplifier, Circuit, CurrentSource, Curve, Element, Error, Filament, Igbt, Junction, Latch, Lit,
    Mosfet, Optocoupler, Rails, Thermistor, Unijunction, Varistor, THERMAL,
};
use crate::symbols::params::mains::{WHICH_OPEN, WHICH_SHORTED};
use crate::symbols::params::semiconductors as keys;
use crate::symbols::params::{choice, has_fault, is_on, number};

/// Uma junção de porta ou de substrato: 0,9 V a 1 A.
const BODY: Junction = Junction {
    saturation: 1e-12,
    slope: 0.9 / 27.631_021,
    breakdown: None,
};
/// Partes da corrente de referência a partir das quais um LED tem cada um dos quatro brilhos.
const GLOWS: [f64; 4] = [0.01, 0.25, 0.6, 0.9];
/// Um díodo mostra que conduz a partir desta parte da corrente de referência.
const CONDUCTS: f64 = 1e-3;
/// Um transístor, a partir desta corrente (A): a fuga é menor.
const PASSES: f64 = 1e-5;
/// Um fotodíodo, a partir desta (A), e um operacional, a partir desta tensão na saída (V).
const LEAST_LIGHT: f64 = 1e-7;
const LEAST_OUTPUT: f64 = 0.1;
/// Parte da potência nominal com que uma lâmpada se vê acesa.
const LIT: f64 = 0.05;

/// Uma junção com a resistência dela, e a corrente de referência (A).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Diode {
    junction: Junction,
    ohms: f64,
    amps: f64,
}

/// Os semicondutores, os termístores, o varístor, o LDR com lâmpada e a fonte de corrente, pelo número da peça.
pub(in crate::sim::solver) fn is_chip(tipo: i32) -> bool {
    matches!(tipo, 3016 | 1083 | 1085..=1107 | 1109)
}

/// Entre que bornes está cada díodo de uma ponte, do ânodo para o cátodo.
pub(super) const BRIDGE: [(usize, usize); 4] = [(0, 2), (1, 2), (3, 0), (3, 1)];

/// Qual dos díodos de uma ponte está interrompido ou em curto-circuito.
pub(super) fn bridge_fault(item: &SchematicItem) -> Option<usize> {
    let which = match (has_fault(item, keys::OPEN), has_fault(item, keys::SHORTED)) {
        (true, _) => WHICH_OPEN,
        (_, true) => WHICH_SHORTED,
        _ => return None,
    };
    Some(choice(item, which)?.parse::<usize>().ok()? - 1)
}

/// O que a peça é.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Kind {
    Diode(Diode),
    /// Dois virados um para o outro, em série: um TVS de dois sentidos.
    BothWays(Diode),
    Led(Diode),
    /// Do borne 2 para o 1, e do 1 para o 2.
    TwoLeds([Diode; 2]),
    /// Dois ânodos e um cátodo.
    CommonCathode([Diode; 2]),
    Bipolar(Curve),
    /// O canal, e a junção da porta para ele.
    Jfet(Curve, bool),
    Mosfet(Mosfet),
    Igbt(Igbt),
    Optocoupler(Optocoupler),
    /// A corrente e o limite de tensão.
    Current(f64, f64),
    /// A saída em corrente de um sensor: vai buscá-la a um borne e dá-a noutro.
    Loop(Ramp, (usize, usize)),
    /// Um tirístor, um TRIAC ou um DIAC.
    Latch(Latch),
    /// A resistência da base 2 até ao meio da barra, e o resto.
    Unijunction(f64, Unijunction),
    /// A junção e a corrente que a luz lhe dá (A).
    Photodiode(Junction, f64),
    /// A lâmpada e a junção do fotodíodo. Sem junção, é um LDR, ou está avariado.
    Lit(Filament, Option<Junction>),
    Thermistor(Thermistor),
    Varistor(Varistor),
    Amplifier(Amplifier),
    /// Uma lâmpada que aquece, e a resistência do mau contacto (Ω).
    Lamp(Filament, f64),
    /// Os dois filamentos, com o terceiro borne em comum. Falta um que esteja avariado.
    Lamps([Option<(Filament, f64)>; 2]),
    /// Uma ponte de quatro díodos iguais, e qual deles falta.
    Bridge(Diode, Option<usize>),
    /// A corrente de teste de um ohmímetro, e os bornes entre os quais passa.
    Probe(Tester, (usize, usize)),
    /// Um motor de contínua ou universal, ou a bancada. Os dois últimos pontos são o veio e o zero.
    Turning(Turning),
    /// Um bloco, um PID ou uma placa de estado. O último ponto é o zero, menos nas placas.
    Control(Control),
}

/// Um semicondutor da folha: os pontos dos bornes, e o que se mediu em cada caminho.
pub(super) struct Chip {
    pub item: i32,
    pub pins: Vec<usize>,
    pub kind: Kind,
    /// Os caminhos entre bornes ([`Kind::ports`]) e, a seguir, os díodos de dentro que se mostram.
    pub reading: Vec<BranchReading>,
}

/// De onde se lê uma corrente: um ramo, um borne de uma curva ou uma fonte de corrente.
#[derive(Debug, Clone, Copy)]
pub(super) enum Sense {
    Branch(usize),
    /// O contrário do que um ramo leva.
    Out(usize),
    Into(usize, usize),
    /// O que entra pelo borne positivo: o contrário do que ela dá.
    Source(CurrentSource),
    Probe(Probe),
}

impl Sense {
    pub fn amps(&self, circuit: &Circuit) -> Option<f64> {
        match *self {
            Self::Branch(i) => Some(circuit.reading(i)?.amps),
            Self::Out(i) => Some(-circuit.reading(i)?.amps),
            Self::Into(device, pin) => circuit.entering(device)?.get(pin).copied(),
            Self::Source(source) => Some(-source.amps(circuit)),
            Self::Probe(probe) => Some(-probe.reading(circuit).amps),
        }
    }
}

/// O que a peça pôs no circuito: as curvas e, em cada caminho, o que se soma.
pub(super) struct Mounted {
    pub devices: Vec<usize>,
    pub ports: Vec<Vec<Sense>>,
    /// O que guarda energia: a parte da peça, o ramo, se é uma tensão, e a do início do passo.
    pub stores: Vec<(u8, usize, bool, f64)>,
}

/// Um filamento e a resistência em série com ele. A luz que ele dá não ilumina nada.
fn filament(
    c: &mut Circuit,
    (a, b): (usize, usize),
    (lamp, series): (Filament, f64),
) -> Result<(usize, Sense), Error> {
    let mut inner = a;
    if series > 0.0 {
        inner = c.node(None);
        c.connect(a, inner, Element::Resistor(series))?;
    }
    let i = c.device(&[inner, b, b, b], Curve::Filament(lamp))?;
    Ok((i, Sense::Into(i, 0)))
}

/// Um filamento cuja luz dá num fotodíodo ou no canal da peça.
fn lit(
    c: &mut Circuit,
    n: &[usize],
    lamp: Filament,
    junction: Option<Junction>,
) -> Result<(Vec<usize>, Vec<Vec<Sense>>), Error> {
    use Sense::Into;
    let i = c.device(n, Curve::Filament(lamp))?;
    let (mut devices, mut photo) = (vec![i], vec![Into(i, 2)]);
    if let Some(junction) = junction {
        let curve = Curve::Photodiode {
            junction,
            light: 0.0,
        };
        let j = c.device(&n[2..4], curve)?;
        devices.push(j);
        photo.push(Into(j, 0));
    }
    Ok((devices, vec![photo, vec![Into(i, 0)]]))
}

/// Os dois filamentos de uma lâmpada, com o terceiro borne em comum. Falta o que está partido.
fn two_lamps(
    c: &mut Circuit,
    n: &[usize],
    both: [Option<(Filament, f64)>; 2],
) -> Result<(Vec<usize>, Vec<Vec<Sense>>), Error> {
    let (mut devices, mut ports) = (Vec::new(), Vec::new());
    for (k, lamp) in both.into_iter().enumerate() {
        let mounted = lamp.map(|lamp| filament(c, (n[k], n[2]), lamp));
        let mounted = mounted.transpose()?;
        devices.extend(mounted.map(|(i, _)| i));
        ports.push(mounted.map(|(_, amps)| amps).into_iter().collect());
    }
    Ok((devices, ports))
}

/// Os díodos de uma ponte, menos o que falta: as curvas, e o que se lê em cada caminho.
fn bridge(
    c: &mut Circuit,
    n: &[usize],
    d: Diode,
    missing: Option<usize>,
) -> Result<(Vec<usize>, Vec<Vec<Sense>>), Error> {
    let (mut devices, mut ports) = (Vec::new(), Vec::new());
    for (k, (a, b)) in BRIDGE.into_iter().enumerate() {
        let mut path = Vec::new();
        if missing != Some(k) {
            let i = c.junction((n[a], n[b]), d.junction, d.ohms)?;
            devices.push(i);
            path.push(Sense::Into(i, 0));
        }
        ports.push(path);
    }
    Ok((devices, ports))
}

impl Kind {
    pub fn pins(&self) -> usize {
        match self {
            Self::Diode(_)
            | Self::BothWays(_)
            | Self::Led(_)
            | Self::TwoLeds(_)
            | Self::Photodiode(..)
            | Self::Thermistor(_)
            | Self::Varistor(_)
            | Self::Latch(Latch { gate: None, .. })
            | Self::Lamp(..)
            | Self::Current(..)
            | Self::Loop(..) => 2,
            Self::Probe(_, (a, b)) => a.max(b) + 1,
            Self::Optocoupler(_) | Self::Lit(..) | Self::Bridge(..) => 4,
            Self::Amplifier(Amplifier {
                rails: Rails::Pins, ..
            }) => 5,
            Self::Turning(part) => part.pins(),
            Self::Control(part) => part.pins(),
            _ => 3,
        }
    }

    /// Os caminhos da corrente, o principal primeiro. Dois caminhos sem um borne em comum estão
    /// isolados um do outro.
    pub fn ports(&self) -> &'static [(usize, usize)] {
        match self {
            Self::Diode(_)
            | Self::BothWays(_)
            | Self::Led(_)
            | Self::TwoLeds(_)
            | Self::Photodiode(..)
            | Self::Thermistor(_)
            | Self::Varistor(_)
            | Self::Latch(Latch { gate: None, .. })
            | Self::Lamp(..)
            | Self::Probe(_, (0, 1))
            | Self::Loop(..)
            | Self::Current(..) => &[(0, 1)],
            Self::Probe(..) => &[(3, 2)],
            Self::Optocoupler(_) | Self::Lit(..) => &[(2, 3), (0, 1)],
            Self::Bridge(..) => &BRIDGE,
            Self::Turning(part) => part.ports(),
            Self::Control(part) => part.ports(),
            Self::Latch(_) => &[(0, 1), (2, 1)],
            Self::Amplifier(part) => match part.rails {
                // O quarto ponto é o zero da folha, que a peça não mostra.
                Rails::Inside(..) => &[(2, 3), (1, 0)],
                Rails::Pins => &[(2, 4), (3, 4), (1, 0)],
            },
            _ => &[(0, 2), (1, 2)],
        }
    }

    /// Os lugares na peça dos bornes que entram na conta.
    pub fn taken(&self) -> Vec<usize> {
        match *self {
            Self::Loop(_, (from, to)) => vec![from, to],
            _ => (0..self.pins()).collect(),
        }
    }

    /// Os caminhos da corrente, pelos lugares dos bornes na peça.
    pub fn poles(&self) -> Vec<(usize, usize)> {
        let taken = self.taken();
        let place = |pin: usize| taken.get(pin).copied().unwrap_or(pin);
        (self.ports().iter())
            .map(|&(a, b)| (place(a), place(b)))
            .collect()
    }

    /// Se dá energia à rede.
    pub fn feeds(&self) -> bool {
        match self {
            Self::Current(..) | Self::Loop(..) | Self::Probe(..) => true,
            Self::Amplifier(_) | Self::Control(_) => self.is_grounded(),
            Self::Photodiode(_, light) => *light > 0.0,
            Self::Turning(part) => part.feeds(),
            _ => false,
        }
    }

    /// Se tira a saída de uma alimentação que não se vê, contada a partir do zero da folha.
    pub fn is_grounded(&self) -> bool {
        match self {
            Self::Amplifier(part) => part.rails != Rails::Pins,
            Self::Turning(_) => true,
            Self::Control(part) => part.is_grounded(),
            _ => false,
        }
    }

    /// Põe a peça no circuito, com os nós pela ordem dos bornes.
    pub fn mount(&self, c: &mut Circuit, n: &[usize]) -> Result<Mounted, Error> {
        use Sense::Into;
        if let Self::Turning(part) = self {
            return part.mount(c, n);
        }
        let (devices, ports) = match *self {
            Self::Diode(d) | Self::Led(d) => {
                let i = c.junction((n[0], n[1]), d.junction, d.ohms)?;
                (vec![i], vec![vec![Into(i, 0)]])
            }
            Self::BothWays(d) => {
                let middle = c.node(None);
                let i = c.junction((n[0], middle), d.junction, d.ohms)?;
                let j = c.junction((n[1], middle), d.junction, d.ohms)?;
                (vec![i, j], vec![vec![Into(i, 0)]])
            }
            Self::TwoLeds([back, forward]) => {
                let i = c.junction((n[1], n[0]), back.junction, back.ohms)?;
                let j = c.junction((n[0], n[1]), forward.junction, forward.ohms)?;
                let ports = vec![
                    vec![Into(i, 1), Into(j, 0)],
                    vec![Into(i, 0)],
                    vec![Into(j, 0)],
                ];
                (vec![i, j], ports)
            }
            Self::CommonCathode([first, second]) => {
                let i = c.junction((n[0], n[2]), first.junction, first.ohms)?;
                let j = c.junction((n[1], n[2]), second.junction, second.ohms)?;
                (vec![i, j], vec![vec![Into(i, 0)], vec![Into(j, 0)]])
            }
            Self::Bipolar(curve) => {
                let i = c.device(n, curve)?;
                (vec![i], vec![vec![Into(i, 0)], vec![Into(i, 1)]])
            }
            Self::Jfet(channel, p_channel) => {
                let i = c.device(n, channel)?;
                let [d, g, s] = [n[0], n[1], n[2]];
                let mut gate = |end| match p_channel {
                    false => c.junction((g, end), BODY, 0.0),
                    true => c.junction((end, g), BODY, 0.0),
                };
                let (j, k) = (gate(d)?, gate(s)?);
                let (by_gate, by_end) = if p_channel { (1, 0) } else { (0, 1) };
                let ports = vec![
                    vec![Into(i, 0), Into(j, by_end)],
                    vec![Into(i, 1), Into(j, by_gate), Into(k, by_gate)],
                ];
                (vec![i, j, k], ports)
            }
            Self::Mosfet(part) => {
                let [i, body] = c.mosfet([n[0], n[1], n[2]], part)?;
                let drain = Into(body, usize::from(!part.p_channel));
                (
                    vec![i, body],
                    vec![vec![Into(i, 0), drain], vec![Into(i, 1)]],
                )
            }
            Self::Igbt(part) => {
                let mounted = c.igbt([n[0], n[1], n[2]], part)?;
                let mut devices = vec![mounted.collector, mounted.channel];
                let mut ports = vec![
                    vec![Into(mounted.collector, 0)],
                    vec![Into(mounted.channel, 1)],
                ];
                if let Some(diode) = mounted.diode {
                    devices.push(diode);
                    ports[0].push(Into(diode, 1));
                    ports.push(vec![Into(diode, 0)]);
                }
                (devices, ports)
            }
            Self::Optocoupler(part) => {
                let [led, output] = c.optocoupler([n[0], n[1], n[2], n[3]], part)?;
                let collector = vec![Into(led, 2), Into(output, 0)];
                (vec![led, output], vec![collector, vec![Into(led, 0)]])
            }
            Self::Turning(_) => unreachable!("já saiu acima"),
            Self::Control(_) => unreachable!("quem a põe no circuito é o `Desk`"),
            Self::Current(amps, limit) => {
                let source = c.current_source((n[0], n[1]), amps, limit)?;
                (Vec::new(), vec![vec![Sense::Source(source)]])
            }
            Self::Loop(..) => unreachable!("quem a põe no circuito é o `Rig`"),
            Self::Latch(part) => {
                let i = c.device(n, Curve::Latch(part))?;
                let gate = part.gate.map(|_| vec![Into(i, 2)]);
                let main = vec![Into(i, 0)];
                (vec![i], std::iter::once(main).chain(gate).collect())
            }
            Self::Unijunction(ohms, part) => {
                let inner = c.node(None);
                let bar = c.connect(n[0], inner, Element::Resistor(ohms))?;
                let i = c.device(&[n[1], inner, n[2]], Curve::Unijunction(part))?;
                (vec![i], vec![vec![Sense::Branch(bar)], vec![Into(i, 0)]])
            }
            Self::Photodiode(junction, light) => {
                let i = c.device(n, Curve::Photodiode { junction, light })?;
                (vec![i], vec![vec![Into(i, 0)]])
            }
            Self::Thermistor(part) => {
                let i = c.thermistor((n[0], n[1]), part)?;
                (vec![i], vec![vec![Into(i, 0)]])
            }
            Self::Varistor(part) => {
                let i = c.device(n, Curve::Varistor(part))?;
                (vec![i], vec![vec![Into(i, 0)]])
            }
            Self::Lit(lamp, junction) => lit(c, n, lamp, junction)?,
            Self::Lamp(lamp, series) => {
                let (i, amps) = filament(c, (n[0], n[1]), (lamp, series))?;
                (vec![i], vec![vec![amps]])
            }
            Self::Lamps(both) => two_lamps(c, n, both)?,
            Self::Bridge(d, missing) => bridge(c, n, d, missing)?,
            Self::Probe(tester, (a, b)) => {
                let probe = tester.connect(c, (n[a], n[b]))?;
                (Vec::new(), vec![vec![Sense::Probe(probe)]])
            }
            Self::Amplifier(part) => {
                let i = c.device(n, Curve::Amplifier(part))?;
                let ports = match part.rails {
                    Rails::Inside(..) => vec![vec![Into(i, 2)], vec![Into(i, 1)]],
                    // O que entra pela saída e pelo positivo sai todo pelo negativo.
                    Rails::Pins => vec![vec![Into(i, 2)], vec![Into(i, 3)], vec![Into(i, 1)]],
                };
                (vec![i], ports)
            }
        };
        Ok(Mounted {
            devices,
            ports,
            stores: Vec::new(),
        })
    }

    /// Quanto brilha cada LED, ou se cada díodo do desenho conduz: de 0 a 4. E se a peça conduz.
    fn shown(&self, reading: &[BranchReading]) -> (bool, [u8; 2]) {
        let amps = |port: usize| reading.get(port).map_or(0.0, BranchReading::shown_amps);
        let glow = |port: usize, d: &Diode| {
            let part = amps(port) / d.amps;
            GLOWS.iter().filter(|least| part >= **least).count() as u8
        };
        let on = |lit: bool| if lit { 4 } else { 0 };
        let glows = match self {
            Self::Diode(d) | Self::BothWays(d) => [on(amps(0).abs() > CONDUCTS * d.amps), 0],
            Self::Led(d) => [glow(0, d), 0],
            Self::TwoLeds([back, forward]) => [glow(1, back), glow(2, forward)],
            Self::CommonCathode([first, second]) => [glow(0, first), glow(1, second)],
            Self::Igbt(part) if part.diode.is_some() => {
                let back = on(amps(2) > PASSES);
                return (amps(0).abs() > PASSES, [back, 0]);
            }
            Self::Optocoupler(_) => [on(amps(1) > PASSES), 0],
            Self::Latch(_) => [on(amps(0).abs() > PASSES), 0],
            Self::Lit(lamp, _) => {
                let watts = reading.get(1).map_or(0.0, BranchReading::watts);
                [on(watts > LIT * lamp.watts), 0]
            }
            Self::Photodiode(..) => return (amps(0).abs() > LEAST_LIGHT, [0; 2]),
            Self::Amplifier(_) => {
                let volts = reading.first().map_or(0.0, BranchReading::shown_volts);
                return (volts.abs() > LEAST_OUTPUT, [0; 2]);
            }
            _ => return (amps(0).abs() > PASSES, [0; 2]),
        };
        (glows != [0; 2], glows)
    }
}

impl Chip {
    /// As pontas de cada caminho, em pontos da rede.
    pub fn ends(&self) -> impl Iterator<Item = (usize, usize)> + '_ {
        (self.kind.ports().iter()).map(|&(a, b)| (self.pins[a], self.pins[b]))
    }

    /// O ponto da saída de um operacional ou de um bloco de controlo.
    pub fn output(&self) -> Option<usize> {
        match &self.kind {
            Kind::Amplifier(_) => Some(self.pins[2]),
            Kind::Control(part) => Some(self.pins[part.output()]),
            _ => None,
        }
    }

    /// Os pontos por onde pode receber energia: o zero de um veio não a dá.
    pub fn inlets(&self) -> &[usize] {
        match self.kind {
            Kind::Turning(_) => &self.pins[..self.pins.len() - 1],
            _ => &self.pins,
        }
    }

    /// Vazio numa lâmpada, num aparelho e numa máquina, que mostram outra coisa.
    pub fn shown(&self) -> Option<(bool, [u8; 2])> {
        let other = matches!(
            self.kind,
            Kind::Lamp(..)
                | Kind::Lamps(_)
                | Kind::Probe(..)
                | Kind::Bridge(..)
                | Kind::Turning(_)
                | Kind::Loop(..)
                | Kind::Control(_)
        );
        (!other).then(|| self.kind.shown(&self.reading))
    }
}
