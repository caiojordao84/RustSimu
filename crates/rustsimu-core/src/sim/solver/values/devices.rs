//! As peças feitas de várias curvas: díodo com resistência, MOSFET, IGBT, optoacoplador e fonte de
//! corrente com limite. Os dados são os de uma folha de características, não os do cálculo.

use super::circuit::positive;
use super::{Circuit, Curve, Element, Error, Junction, Thermistor, THERMAL};

/// Resistência com que uma fonte de corrente segura o limite de tensão (Ohm).
const CLAMP: f64 = 1e-3;
/// A parte da queda de um IGBT que fica na junção do coletor, e o máximo que uma junção gasta (V).
const IN_JUNCTION: f64 = 0.5;
const JUNCTION_VOLTS: f64 = 0.9;

/// Um MOSFET de enriquecimento, com o díodo de corpo.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mosfet {
    /// Tensão de limiar da porta (V), sem sinal também no canal P.
    pub threshold: f64,
    /// Resistência ligado, com `gate` volts na porta.
    pub ohms: f64,
    pub gate: f64,
    pub p_channel: bool,
    pub body: Junction,
}

/// Um IGBT de canal N: um canal MOS a seguir a uma junção.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Igbt {
    pub threshold: f64,
    /// Vce ligado, com `amps` no coletor e `gate` volts na porta.
    pub volts: f64,
    pub amps: f64,
    pub gate: f64,
    /// O díodo em antiparalelo, se o tiver.
    pub diode: Option<Junction>,
}

/// Um LED e um fototransístor sem ligação elétrica entre eles.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Optocoupler {
    pub led: Junction,
    pub led_ohms: f64,
    /// Corrente do coletor por corrente do LED, na zona ativa (1 = 100 %).
    pub transfer: f64,
    pub gain: f64,
    pub saturation: f64,
}

/// As curvas de um IGBT. Pela junção do coletor passa a corrente toda do canal.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IgbtCurves {
    pub collector: usize,
    pub channel: usize,
    pub diode: Option<usize>,
}

/// Os ramos de uma fonte de corrente: a corrente e os dois limites.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CurrentSource {
    source: usize,
    limits: [usize; 2],
    most: f64,
}

impl CurrentSource {
    /// Passa a pedir esta corrente, com qualquer sinal.
    pub fn drive(&self, circuit: &mut Circuit, amps: f64) -> Result<(), Error> {
        circuit.replace(self.source, Element::Current(amps))
    }

    /// O que sai pelo borne positivo (A).
    pub fn amps(&self, circuit: &Circuit) -> f64 {
        let [forward, back] = self.limits.map(|b| amps(circuit, b));
        amps(circuit, self.source) - forward + back
    }

    /// Se a tensão chegou ao limite e a corrente já não é a pedida.
    pub fn is_limited(&self, circuit: &Circuit) -> bool {
        let across = circuit.reading(self.limits[0]).unwrap_or_default().volts;
        across.abs() > self.most
    }
}

fn amps(circuit: &Circuit, branch: usize) -> f64 {
    circuit.reading(branch).unwrap_or_default().amps
}

impl Circuit {
    /// Um termístor. A temperatura dele é mais um nó, que só ele usa.
    pub fn thermistor(&mut self, (a, b): (usize, usize), part: Thermistor) -> Result<usize, Error> {
        let heat = self.node(None);
        self.device(&[a, b, heat], Curve::Thermistor(part))
    }

    /// Um díodo de curva com a resistência dele. Também serve de Schottky, Zener, TVS e LED.
    pub fn junction(
        &mut self,
        (anode, cathode): (usize, usize),
        junction: Junction,
        ohms: f64,
    ) -> Result<usize, Error> {
        if ohms == 0.0 {
            return self.device(&[anode, cathode], Curve::Junction(junction));
        }
        let inner = self.node(None);
        self.connect(anode, inner, Element::Resistor(ohms))?;
        self.device(&[inner, cathode], Curve::Junction(junction))
    }

    /// Dreno, porta e fonte. Devolve o canal e o díodo de corpo.
    pub fn mosfet(&mut self, [d, g, s]: [usize; 3], part: Mosfet) -> Result<[usize; 2], Error> {
        let over = part.gate - part.threshold;
        if !positive(over) || !positive(part.ohms) {
            return Err(Error::InvalidValue);
        }
        let channel = Curve::Fet {
            threshold: part.threshold,
            beta: 1.0 / (part.ohms * over),
            lambda: 0.0,
            p_channel: part.p_channel,
        };
        let channel = self.device(&[d, g, s], channel)?;
        let body = if part.p_channel { [d, s] } else { [s, d] };
        Ok([channel, self.device(&body, Curve::Junction(part.body))?])
    }

    /// Coletor, porta e emissor.
    pub fn igbt(&mut self, [c, g, e]: [usize; 3], part: Igbt) -> Result<IgbtCurves, Error> {
        let drop = (part.volts * IN_JUNCTION).min(JUNCTION_VOLTS);
        let channel = part.volts - drop;
        let over = part.gate - part.threshold;
        // Na folha de características, o canal tem de estar aberto por inteiro.
        if ![drop, part.amps].into_iter().all(positive) || over <= channel {
            return Err(Error::InvalidValue);
        }
        let junction = Junction {
            saturation: part.amps / (drop / THERMAL).exp_m1(),
            slope: THERMAL,
            breakdown: None,
        };
        let inner = self.node(None);
        let collector = self.device(&[c, inner], Curve::Junction(junction))?;
        let channel = Curve::Fet {
            threshold: part.threshold,
            beta: part.amps / (over * channel - channel * channel / 2.0),
            lambda: 0.0,
            p_channel: false,
        };
        let channel = self.device(&[inner, g, e], channel)?;
        let diode = (part.diode).map(|diode| self.device(&[e, c], Curve::Junction(diode)));
        Ok(IgbtCurves {
            collector,
            channel,
            diode: diode.transpose()?,
        })
    }

    /// Ânodo, cátodo, coletor e emissor. Devolve o LED com a luz dele e o transístor.
    pub fn optocoupler(
        &mut self,
        [a, k, c, e]: [usize; 4],
        part: Optocoupler,
    ) -> Result<[usize; 2], Error> {
        let [inner, base] = [self.node(None), self.node(None)];
        self.connect(a, inner, Element::Resistor(part.led_ohms))?;
        let light = Curve::Light {
            led: part.led,
            gain: part.transfer / (1.0 + part.gain),
        };
        let transistor = Curve::Bipolar {
            saturation: part.saturation,
            gain: part.gain,
            reverse_gain: 1.0,
            early: None,
            pnp: false,
        };
        Ok([
            self.device(&[inner, k, c, base], light)?,
            self.device(&[c, base, e], transistor)?,
        ])
    }

    /// Uma fonte de corrente que não passa de `limit` volts entre os bornes.
    pub fn current_source(
        &mut self,
        (plus, minus): (usize, usize),
        amps: f64,
        limit: f64,
    ) -> Result<CurrentSource, Error> {
        let clamp = Element::Diode {
            threshold: limit,
            ohms: CLAMP,
        };
        Ok(CurrentSource {
            most: limit,
            source: self.connect(minus, plus, Element::Current(amps))?,
            limits: [
                self.connect(plus, minus, clamp)?,
                self.connect(minus, plus, clamp)?,
            ],
        })
    }
}
