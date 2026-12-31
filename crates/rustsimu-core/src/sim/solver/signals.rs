//! Os sinais analógicos: a ligação de um sensor às suas duas partes, a escala, a saída elétrica e a
//! aquisição.
//!
//! Um valor anda sempre com a qualidade dele. Uma leitura que falta ou que passou do prazo não é um
//! zero: quem a recebe sabe que não a pode usar.

mod link;
mod measure;
mod output;
mod sampling;
mod span;

pub use link::{link, named, rename, Body, Half, LinkFault};
pub use measure::{Air, Kind, Pressure, Unit, GAS_CONSTANT};
pub use output::{CurrentOutput, LoopInput, Transmitter, VoltageOutput};
pub use sampling::{Adc, Channel, Clock, Lag, Last};
pub use span::Span;

/// Dois instantes a menos disto são o mesmo (s).
pub(super) const SAME: f64 = 1e-12;

/// O que se pode dizer de um valor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Quality {
    #[default]
    Good,
    /// Não há sensor com esta TAG, há mais do que um, ou mede outra coisa.
    Unlinked,
    /// A última leitura passou do prazo, ou ainda não houve nenhuma.
    Expired,
    /// A alimentação não chega para a peça trabalhar.
    NoSupply,
    /// A saída não consegue a corrente pedida: a carga pede mais tensão do que há.
    Limited,
    /// Não passa corrente no laço.
    Open,
    /// Abaixo ou acima da gama. O valor é o do limite.
    Under,
    Over,
    /// A conta não tem resultado, como uma divisão por zero.
    Undefined,
}

/// Um valor e a qualidade dele.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Sample {
    pub value: f64,
    pub quality: Quality,
}

impl Sample {
    pub fn good(value: f64) -> Self {
        Self::with(value, Quality::Good)
    }

    pub fn with(value: f64, quality: Quality) -> Self {
        Self { value, quality }
    }

    /// Se é uma medida. Fora da gama não é: é só o limite.
    pub fn is_good(self) -> bool {
        self.quality == Quality::Good
    }
}
