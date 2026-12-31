//! A parte elétrica de um sensor: a saída em tensão, a saída em corrente e quem a recebe.

use super::{Quality, Sample, Span};
use crate::sim::solver::values::{Circuit, Element, Error, Source::Dc};

/// Um díodo ideal: só diz para que lado a corrente passa.
const ONE_WAY: Element = Element::Diode {
    threshold: 0.0,
    ohms: 1e-3,
};
/// Abaixo desta parte do menor sinal, um laço com zero vivo está aberto: 3,6 mA em 4–20 mA.
const DEAD: f64 = 0.9;
/// O que um sinal que passou por um circuito pode trazer a mais ou a menos no fim da escala, em
/// parte da gama: 1,6 µA em 4–20 mA. Sem isto, um cilindro encostado parecia ter o sensor avariado.
const SLACK: f64 = 1e-4;
/// Menos do que isto num laço são restos da conta (A).
const NO_AMPS: f64 = 1e-6;

/// O que a parte elétrica faz com a leitura que recebe pela TAG.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Transmitter {
    pub span: Span,
    /// A alimentação com que começa a trabalhar (V).
    pub least_supply: f64,
    /// O sinal que dá se não tiver leitura.
    pub on_failure: f64,
}

impl Transmitter {
    /// O sinal a pôr na saída, com `supply` volts na alimentação. Sem alimentação não há sinal; sem
    /// leitura, há o que se escolheu para a falha, e nunca o de uma medida zero.
    pub fn signal(&self, read: Sample, supply: f64) -> Sample {
        if supply < self.least_supply {
            return Sample::with(0.0, Quality::NoSupply);
        }
        match read.quality {
            Quality::Good => self.span.signal(read.value),
            fault => Sample::with(self.on_failure, fault),
        }
    }
}

/// Uma saída em tensão: uma fonte com a resistência de saída.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VoltageOutput {
    source: usize,
    series: usize,
}

impl VoltageOutput {
    pub fn wire(c: &mut Circuit, [zero, out]: [usize; 2], ohms: f64) -> Result<Self, Error> {
        let inside = c.node(None);
        let source = c.connect(inside, zero, Element::Voltage(Dc(0.0)))?;
        let series = c.connect(inside, out, Element::Resistor(ohms))?;
        Ok(Self { source, series })
    }

    pub fn drive(&self, c: &mut Circuit, volts: f64) {
        c.drive(self.source, Dc(volts));
    }

    /// O ramo por onde a corrente sai para a carga.
    pub fn branch(&self) -> usize {
        self.series
    }

    /// O que sai para a carga (A).
    pub fn amps(&self, c: &Circuit) -> f64 {
        c.reading(self.series).unwrap_or_default().amps
    }
}

/// Uma saída em corrente. Vai buscar à alimentação o que manda para o laço, e precisa de ficar com
/// `least` volts para ela: quando a carga lhe pede mais tensão do que sobra, dá menos corrente.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CurrentOutput {
    source: usize,
    exit: usize,
    asked: f64,
}

impl CurrentOutput {
    pub fn wire(c: &mut Circuit, [plus, out]: [usize; 2], least: f64) -> Result<Self, Error> {
        let [inside, ceiling] = [c.node(None), c.node(None)];
        let source = c.connect(plus, inside, Element::Current(0.0))?;
        // A saída não passa de `least` volts abaixo da alimentação: a corrente que sobra volta para
        // trás por aqui.
        c.connect(plus, ceiling, Element::Voltage(Dc(least)))?;
        c.connect(inside, ceiling, ONE_WAY)?;
        // Sem alimentação, o laço não fica com corrente ao contrário.
        let exit = c.connect(inside, out, ONE_WAY)?;
        Ok(Self {
            source,
            exit,
            asked: 0.0,
        })
    }

    /// O ramo por onde a corrente sai para o laço.
    pub fn exit(&self) -> usize {
        self.exit
    }

    pub fn drive(&mut self, c: &mut Circuit, amps: f64) -> Result<(), Error> {
        self.asked = amps;
        c.replace(self.source, Element::Current(amps))
    }

    /// O que passa no laço (A), e se é o que se pediu.
    pub fn sent(&self, c: &Circuit) -> Sample {
        let amps = c.reading(self.exit).unwrap_or_default().amps;
        let quality = match self.asked - amps > NO_AMPS {
            true if amps < NO_AMPS => Quality::Open,
            true => Quality::Limited,
            false => Quality::Good,
        };
        Sample::with(amps, quality)
    }
}

/// A entrada que recebe um sinal e o volta a pôr na unidade da medida.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LoopInput {
    pub span: Span,
}

impl LoopInput {
    /// O valor que o sinal diz. Numa escala que não começa em zero, um sinal morto é um laço aberto,
    /// e não o princípio da escala.
    pub fn value(&self, signal: f64) -> Sample {
        let (least, read) = (self.span.least(), self.span.value_near(signal, SLACK));
        match least > 0.0 && signal < DEAD * least {
            true => Sample::with(read.value, Quality::Open),
            false => read,
        }
    }
}
