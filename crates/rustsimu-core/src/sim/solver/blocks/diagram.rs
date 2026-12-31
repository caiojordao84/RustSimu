//! Os blocos ligados em diagrama: a ordem em que se calculam e o relógio.

use super::{Block, Inputs, Output};
use crate::sim::solver::signals::{Clock, Sample};

/// De onde vem uma entrada.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Wire {
    /// Sem ligação: zero.
    #[default]
    Open,
    /// Um sinal de fora do diagrama.
    Outside(usize),
    Block(usize),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Placed {
    pub block: Block,
    pub from: [Wire; 3],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiagramFault {
    /// Estes blocos dependem uns dos outros no mesmo instante. Falta entre eles um que guarde
    /// estado; o programa não lhes põe um atraso às escondidas.
    Loop(Vec<usize>),
    /// Este bloco tem uma entrada ligada a um bloco que não existe, ou que ele não tem.
    Wiring(usize),
    /// O período do relógio não serve.
    Period,
}

/// Um diagrama a correr.
#[derive(Debug, Clone, PartialEq)]
pub struct Diagram {
    blocks: Vec<Placed>,
    order: Vec<usize>,
    clock: Clock,
    outputs: Vec<Output>,
}

impl Diagram {
    pub fn new(period: f64, blocks: Vec<Placed>) -> Result<Self, DiagramFault> {
        let clock = Clock::new(period).ok_or(DiagramFault::Period)?;
        for (i, placed) in blocks.iter().enumerate() {
            let inputs = placed.block.kind().inputs();
            let wrong = |(at, wire): (usize, &Wire)| match wire {
                Wire::Open => false,
                Wire::Outside(_) => at >= inputs,
                Wire::Block(b) => at >= inputs || *b >= blocks.len(),
            };
            if placed.from.iter().enumerate().any(wrong) {
                return Err(DiagramFault::Wiring(i));
            }
        }
        Ok(Self {
            order: order(&blocks)?,
            outputs: vec![Output::default(); blocks.len()],
            blocks,
            clock,
        })
    }

    pub fn due(&self, now: f64) -> f64 {
        self.clock.due(now)
    }

    /// Chegou-se a `now`, depois dos acontecimentos desse instante, com estes sinais de fora. Faz as
    /// amostras em falta e diz quantas foram.
    pub fn follow(&mut self, now: f64, outside: &[Sample]) -> u64 {
        let samples = self.clock.take(now);
        for _ in 0..samples {
            self.sample(outside);
        }
        samples
    }

    fn sample(&mut self, outside: &[Sample]) {
        let period = self.clock.period();
        for &i in &self.order {
            let inputs = self.inputs(i, outside);
            self.outputs[i] = self.blocks[i].block.output(&inputs, period);
        }
        // Só com todas as saídas certas é que os estados andam.
        for i in 0..self.blocks.len() {
            let inputs = self.inputs(i, outside);
            self.blocks[i].block.advance(&inputs, period, f64::INFINITY);
        }
    }

    fn inputs(&self, block: usize, outside: &[Sample]) -> Inputs {
        self.blocks[block].from.map(|wire| match wire {
            Wire::Open => Sample::default(),
            Wire::Outside(i) => outside.get(i).copied().unwrap_or_default(),
            Wire::Block(i) => self.outputs[i].sample,
        })
    }

    /// A saída de um bloco na última amostra.
    pub fn output(&self, block: usize) -> Output {
        self.outputs[block]
    }

    pub fn block(&mut self, block: usize) -> &mut Block {
        &mut self.blocks[block].block
    }

    /// Os blocos onde um defeito começou: os que o recebem de outro não entram.
    pub fn faults(&self) -> Vec<usize> {
        let blocks = 0..self.blocks.len();
        blocks.filter(|&i| self.outputs[i].fault).collect()
    }
}

/// Cada bloco depois daqueles de que precisa no mesmo instante. A ordem em que foram colocados não
/// muda o resultado.
fn order(blocks: &[Placed]) -> Result<Vec<usize>, DiagramFault> {
    let needs = |i: usize, other: usize| {
        let Placed { block, from } = &blocks[i];
        let mut wires = from.iter().enumerate();
        wires.any(|(at, w)| *w == Wire::Block(other) && block.kind().feeds(at))
    };
    let mut left: Vec<usize> = (0..blocks.len()).collect();
    let mut order = Vec::new();
    while let Some(at) = (left.iter()).position(|&i| !left.iter().any(|&other| needs(i, other))) {
        order.push(left.remove(at));
    }
    // Os que só recebem do anel não fazem parte dele.
    while let Some(at) = (left.iter()).position(|&i| !left.iter().any(|&other| needs(other, i))) {
        left.remove(at);
    }
    match left.is_empty() {
        true => Ok(order),
        false => Err(DiagramFault::Loop(left)),
    }
}
