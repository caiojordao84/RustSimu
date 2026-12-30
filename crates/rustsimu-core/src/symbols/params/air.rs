//! As chaves que várias peças de ar têm, e a forma de declarar um número.

use super::{Kind, Param};

/// Abertura do estrangulador que enche o depósito do temporizador (%).
pub const OPENING: &str = "opening";
/// Caudal nominal do estrangulador todo aberto (l/min).
pub const NOMINAL_FLOW: &str = "nominal_flow";
/// Volume do depósito (l).
pub const VOLUME: &str = "volume";
/// Onde está o êmbolo quando a simulação começa (mm).
pub const PISTON_POSITION: &str = "piston_position";
/// O curso todo de um cilindro (mm).
pub const STROKE: &str = "stroke";

pub(super) const fn number(
    key: &'static str,
    name: &'static str,
    sheet_name: &'static str,
    (unit, min, max, start): (&'static str, f64, f64, f64),
) -> Param {
    Param {
        key,
        name,
        sheet_name,
        kind: Kind::Number {
            unit,
            min,
            max,
            start,
        },
    }
}
