//! As peças elétricas que se regulam durante a simulação: o cursor de um potenciómetro, a luz de um
//! LDR, a temperatura à volta de um termístor, a força num sensor e a rotação de uma roda dentada.

use crate::model::{ItemSimState, SchematicItem};
use crate::symbols::params::{number, passives::POSITION};

/// O ajuste que se muda, e entre que valores.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Regulated {
    pub key: &'static str,
    pub unit: &'static str,
    pub min: f32,
    pub max: f32,
    /// Quanto anda de cada vez, e as casas com que se escreve.
    pub step: f32,
    pub places: usize,
    /// O que se guarda no estado por cada unidade.
    pub scale: f32,
}

pub fn of(tipo: i32) -> Option<Regulated> {
    let (key, unit, min, max) = match tipo {
        1105 | 1106 => ("celsius", "°C", -40.0, 140.0),
        1108 => ("shine", "%", 0.0, 100.0),
        1110 | 1111 => (POSITION, "%", 0.0, 100.0),
        1117 => ("newtons", "N", 0.0, 10_000.0),
        1118 => ("rpm", "1/min", -8000.0, 8000.0),
        _ => return None,
    };
    let (step, places, scale) = match tipo {
        1117 => (0.01, 2, 1000.0),
        1118 => (10.0, 0, 10.0),
        _ => (1.0, 0, 10.0),
    };
    Some(Regulated {
        key,
        unit,
        min,
        max,
        step,
        places,
        scale,
    })
}

/// O valor de agora: o que se escolheu na simulação ou, sem isso, o que a peça traz.
pub fn now(item: &SchematicItem, state: &ItemSimState) -> Option<f64> {
    let part = of(item.tipo)?;
    if state.drive_setpoint_custom {
        return Some(f64::from(state.drive_setpoint_tenths) / f64::from(part.scale));
    }
    number(item, part.key)
}
