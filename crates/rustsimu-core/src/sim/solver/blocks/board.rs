//! Os mesmos blocos na rede elétrica: as entradas são tensões, a saída é uma fonte, e a alimentação
//! limita o que sai.

use super::{Block, Inputs, Output, State};
use crate::sim::solver::signals::{Clock, Quality, Sample, VoltageOutput};
use crate::sim::solver::values::{Circuit, Element, Error};

/// O que uma entrada pede ao circuito que a alimenta (Ohm).
const INPUT: f64 = 1e7;
/// A resistência de uma saída (Ohm).
const OUTPUT: f64 = 1.0;
/// O tempo que se dá à rede para uma saída chegar às entradas seguintes (s). Não conta no relógio.
const SETTLE: f64 = 1e-9;
/// Uma saída que muda menos do que isto (V) já assentou.
const STILL: f64 = 1e-6;

/// Os bornes de alimentação, `A1` e `A2`. `None` é um borne sem nada ligado.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rails {
    pub plus: Option<usize>,
    pub minus: Option<usize>,
    /// Que parte da alimentação a saída alcança.
    pub efficiency: f64,
    /// Cada lado precisa de pelo menos isto (V).
    pub least: f64,
}

/// De onde um bloco tira o que dá na saída.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Supply {
    Rails(Rails),
    /// Uma placa entre `plus` e o zero dela, com a tensão com que começa a trabalhar (V). O que sai
    /// só tem os limites do bloco.
    Card {
        plus: usize,
        zero: usize,
        least: f64,
    },
    /// Um bloco de um diagrama: trabalha sempre e não tem limites.
    Ideal,
}

impl From<Rails> for Supply {
    fn from(rails: Rails) -> Self {
        Self::Rails(rails)
    }
}

/// Mais do que um sinal pode valer (V).
const NO_LIMIT: f64 = 1e9;

impl Supply {
    fn power(&self, c: &Circuit) -> Power {
        match *self {
            Self::Rails(rails) => rails.power(c),
            Self::Card { plus, zero, least } if c.volts(plus) - c.volts(zero) < least => Power::Off,
            Self::Card { .. } | Self::Ideal => Power::Reaches(NO_LIMIT),
        }
    }
}

/// O que a alimentação deixa fazer.
enum Power {
    /// A saída vai até ± isto.
    Reaches(f64),
    /// Só um dos bornes está ligado, e a tensão dele passa para a saída.
    Passes(f64),
    Off,
}

impl Rails {
    fn power(&self, c: &Circuit) -> Power {
        match (self.plus, self.minus) {
            (Some(plus), Some(minus)) => {
                let (plus, minus) = (c.volts(plus), -c.volts(minus));
                match plus.min(minus) >= self.least {
                    true => Power::Reaches(plus.min(minus) * self.efficiency),
                    false => Power::Off,
                }
            }
            (Some(one), None) | (None, Some(one)) => Power::Passes(c.volts(one)),
            (None, None) => Power::Off,
        }
    }
}

/// Um bloco com os nós a que está ligado.
#[derive(Debug, Clone, PartialEq)]
pub struct Wired {
    block: Block,
    inputs: [Option<usize>; 3],
    supply: Supply,
    zero: usize,
    /// A resistência de cada entrada.
    loads: [Option<usize>; 3],
    out: VoltageOutput,
    /// O que a saída tira de cada borne da alimentação.
    draws: [Option<usize>; 2],
    output: Output,
}

/// Os ramos por onde passa a corrente de um bloco, para quem a quer ler.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Paths {
    pub inputs: [Option<usize>; 3],
    /// A corrente que sai.
    pub out: usize,
    /// A que entra pelo borne de cima, e a que sai pelo de baixo.
    pub draws: [Option<usize>; 2],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoardFault {
    /// As saídas dependem umas das outras no mesmo instante, e não assentam.
    Loop,
    Circuit(Error),
}

impl From<Error> for BoardFault {
    fn from(error: Error) -> Self {
        Self::Circuit(error)
    }
}

/// Os blocos de um circuito, com um relógio só.
#[derive(Debug, Clone, PartialEq)]
pub struct Board {
    clock: Clock,
    /// Quanto durou o último período (s).
    period: f64,
    /// O zero, que é interno aos blocos.
    zero: usize,
    blocks: Vec<Wired>,
}

impl Board {
    pub fn new(period: f64, zero: usize) -> Option<Self> {
        Some(Self {
            clock: Clock::new(period)?,
            period,
            zero,
            blocks: Vec::new(),
        })
    }

    /// Põe um bloco na rede e devolve o índice dele. Uma entrada sem fio fica a zero.
    pub fn add(
        &mut self,
        c: &mut Circuit,
        block: Block,
        inputs: [Option<usize>; 3],
        out: usize,
        supply: impl Into<Supply>,
    ) -> Result<usize, Error> {
        let supply = supply.into();
        let zero = match supply {
            Supply::Card { zero, .. } => zero,
            _ => self.zero,
        };
        let mut loads = [None; 3];
        for (load, node) in loads.iter_mut().zip(inputs) {
            if let Some(node) = node {
                *load = Some(c.connect(node, zero, Element::Resistor(INPUT))?);
            }
        }
        let mut draw = |from: Option<usize>, to: Option<usize>| {
            let (from, to) = (from.unwrap_or(zero), to.unwrap_or(zero));
            match from == to {
                true => Ok(None),
                false => c.connect(from, to, Element::Current(0.0)).map(Some),
            }
        };
        let draws = match supply {
            Supply::Rails(rails) => [draw(rails.plus, None)?, draw(None, rails.minus)?],
            Supply::Card { plus, .. } => [draw(Some(plus), None)?, None],
            Supply::Ideal => [None; 2],
        };
        self.blocks.push(Wired {
            block,
            inputs,
            supply,
            zero,
            loads,
            out: VoltageOutput::wire(c, [zero, out], OUTPUT)?,
            draws,
            output: Output::default(),
        });
        Ok(self.blocks.len() - 1)
    }

    pub fn due(&self, now: f64) -> f64 {
        self.clock.due(now)
    }

    /// A rede chegou a este instante. Faz as amostras em falta e diz quantas foram.
    pub fn follow(&mut self, c: &mut Circuit) -> Result<u64, BoardFault> {
        let samples = self.clock.take(c.seconds());
        for _ in 0..samples {
            self.settle(c)?;
            self.advance(c, self.clock.period())?;
        }
        Ok(samples)
    }

    /// Uma saída alimenta a entrada seguinte pela rede, por isso cada volta leva os valores um bloco
    /// mais à frente. Sem anéis, bastam tantas voltas como blocos.
    /// Num anel, tudo fica como estava.
    pub fn settle(&mut self, c: &mut Circuit) -> Result<(), BoardFault> {
        let before: Vec<Output> = self.blocks.iter().map(|b| b.output).collect();
        for _ in 0..=self.blocks.len() {
            let mut moved = false;
            for i in 0..self.blocks.len() {
                let new = self.output_of(i, c);
                let wired = &mut self.blocks[i];
                moved |= (new.sample.value - wired.output.sample.value).abs() > STILL;
                wired.output = new;
                wired.out.drive(c, new.sample.value);
            }
            if !moved {
                return Ok(());
            }
            Self::pass(c)?;
        }
        for (wired, output) in self.blocks.iter_mut().zip(before) {
            wired.output = output;
            wired.out.drive(c, output.sample.value);
        }
        Self::pass(c)?;
        Err(BoardFault::Loop)
    }

    /// Leva as saídas às entradas seguintes, sem passar tempo.
    fn pass(c: &mut Circuit) -> Result<(), Error> {
        let now = c.seconds();
        c.step(SETTLE)?;
        c.rewind(now);
        Ok(())
    }

    /// Recomeça de um estado guardado, com a saída que cada bloco tinha.
    pub fn resume(&mut self, c: &mut Circuit, kept: &[(State, f64)]) -> Result<(), Error> {
        for (wired, &(state, volts)) in self.blocks.iter_mut().zip(kept) {
            wired.block.restore(state);
            wired.output.sample.value = volts;
            wired.out.drive(c, volts);
        }
        Self::pass(c)
    }

    pub fn state(&self, block: usize) -> State {
        self.blocks[block].block.state()
    }

    /// Até onde a saída pode ir agora. Vazio se a alimentação não chega; com um só borne ligado, a
    /// tensão dele.
    pub fn reach(&self, block: usize, c: &Circuit) -> Option<f64> {
        match self.blocks[block].supply.power(c) {
            Power::Reaches(volts) => Some(volts),
            Power::Passes(volts) => Some(volts.abs()),
            Power::Off => None,
        }
    }

    pub fn paths(&self, block: usize) -> Paths {
        let wired = &self.blocks[block];
        Paths {
            inputs: wired.loads,
            out: wired.out.branch(),
            draws: wired.draws,
        }
    }

    fn output_of(&self, i: usize, c: &Circuit) -> Output {
        let wired = &self.blocks[i];
        let asked = (wired.block).output(&wired.read(c), self.period);
        match wired.supply.power(c) {
            Power::Reaches(most) => {
                let value = asked.sample.value;
                Output {
                    sample: Sample::with(value.clamp(-most, most), asked.sample.quality),
                    cut: asked.cut || value.abs() > most,
                    fault: asked.fault,
                }
            }
            Power::Passes(volts) => Output {
                sample: Sample::with(volts, Quality::NoSupply),
                cut: false,
                fault: true,
            },
            Power::Off => Output {
                sample: Sample::with(0.0, Quality::NoSupply),
                cut: false,
                fault: true,
            },
        }
    }

    /// Passa `period` segundos com as entradas paradas no que são agora.
    pub fn advance(&mut self, c: &mut Circuit, period: f64) -> Result<(), Error> {
        let times = period / self.period;
        self.period = period;
        for wired in &mut self.blocks {
            let inputs = wired.read(c);
            if let Power::Reaches(most) = wired.supply.power(c) {
                if times != 1.0 {
                    wired.block.stretch(&inputs, times);
                }
                wired.block.advance(&inputs, period, most);
            }
        }
        self.draw(c)
    }

    /// O que cada saída dá à carga vem da alimentação.
    pub fn draw(&self, c: &mut Circuit) -> Result<(), Error> {
        for wired in &self.blocks {
            let amps = match wired.supply.power(c) {
                Power::Reaches(_) => wired.out.amps(c),
                _ => 0.0,
            };
            let from = match wired.supply {
                Supply::Card { .. } => [amps.abs(), 0.0],
                _ => [amps.max(0.0), (-amps).max(0.0)],
            };
            for (draw, amps) in wired.draws.iter().zip(from) {
                if let Some(draw) = draw {
                    c.replace(*draw, Element::Current(amps))?;
                }
            }
        }
        Ok(())
    }

    /// A saída de um bloco na última amostra.
    pub fn output(&self, block: usize) -> Output {
        self.blocks[block].output
    }

    pub fn block(&mut self, block: usize) -> &mut Block {
        &mut self.blocks[block].block
    }
}

impl Wired {
    fn read(&self, c: &Circuit) -> Inputs {
        (self.inputs)
            .map(|node| Sample::good(node.map_or(0.0, |n| c.volts(n) - c.volts(self.zero))))
    }
}
