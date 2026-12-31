//! O amplificador: um pedido em tensão que passa a uma corrente na bobina.

use crate::sim::solver::signals::{CurrentOutput, Quality, Sample};
use crate::sim::solver::values::{Circuit, Element, Error};

/// O díodo que deixa a corrente da bobina continuar quando o amplificador a corta.
const FREEWHEEL: Element = Element::Diode {
    threshold: 0.0,
    ohms: 1e-3,
};

/// Os ajustes, iguais nos dois canais.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Amplifier {
    /// Corrente por volt de pedido (A/V).
    pub gain: f64,
    /// A corrente máxima (A).
    pub most: f64,
    /// A parte da máxima com que começa, para saltar por cima da sobreposição do carretel.
    pub jump: f64,
    /// A alimentação de que precisa (V).
    pub least_supply: f64,
}

/// A corrente pedida à bobina.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Command {
    pub amps: Sample,
    /// Se o pedido passava da corrente máxima.
    pub cut: bool,
}

impl Amplifier {
    /// A corrente para este pedido, com o sinal dele. Sem alimentação não é um pedido de zero: a
    /// qualidade di-lo.
    pub fn command(&self, request: Sample, supply: f64) -> Command {
        let none = |quality| Command {
            amps: Sample::with(0.0, quality),
            cut: false,
        };
        if supply < self.least_supply {
            return none(Quality::NoSupply);
        }
        if !request.is_good() {
            return none(request.quality);
        }
        if request.value == 0.0 {
            return Command::default();
        }
        let asked = self.jump * self.most + (1.0 - self.jump) * self.gain * request.value.abs();
        Command {
            amps: Sample::good(asked.min(self.most) * request.value.signum()),
            cut: asked > self.most,
        }
    }

    /// Num amplificador de dois canais, o que vai para a bobina de cada lado (A).
    pub fn channels(&self, request: Sample, supply: f64) -> [f64; 2] {
        let amps = self.command(request, supply).amps.value;
        [amps.max(0.0), (-amps).max(0.0)]
    }
}

/// A saída de um canal para uma bobina, com o que ela guarda.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CoilOutput(CurrentOutput);

impl CoilOutput {
    /// Entre a alimentação, o zero e a bobina. O amplificador fica com `drop` volts para ele.
    pub fn wire(c: &mut Circuit, [plus, zero, coil]: [usize; 3], drop: f64) -> Result<Self, Error> {
        c.connect(zero, coil, FREEWHEEL)?;
        Ok(Self(CurrentOutput::wire(c, [plus, coil], drop)?))
    }

    pub fn drive(&mut self, c: &mut Circuit, amps: f64) -> Result<(), Error> {
        self.0.drive(c, amps)
    }

    /// O que sai do amplificador, e se a alimentação chega para o que se pediu.
    pub fn sent(&self, c: &Circuit) -> Sample {
        self.0.sent(c)
    }
}
