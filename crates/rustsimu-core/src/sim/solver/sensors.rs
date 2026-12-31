//! A parte elétrica dos sensores de medida (`1124..=1134`): de quem recebe a leitura, quando está
//! alimentada e o que põe nas saídas.

mod compare;
mod feed;
mod link;
pub mod pairs;

pub(super) use compare::compare;
pub(super) use feed::{drains, feed, keep, rest};
pub(super) use link::{link, scope_of};

use crate::model::{SchematicItem, SimState};
use crate::symbols::sensors::Shown;

/// O sensor de posição, o transmissor de posição e o conversor de sinais. Os outros têm uma parte de
/// ar ou de óleo.
pub(super) const ENCODER: i32 = 1124;
pub(super) const TRANSMITTER: i32 = 1133;
pub(super) const CONVERTER: i32 = 1134;

/// Onde fica, na energia de um sensor, o que ele tinha na saída no fim do passo (V e A).
const VOLTS: u8 = 68;
pub(super) const AMPS: u8 = 69;

/// Os lugares dos bornes: a alimentação, e a entrada do conversor.
const PLUS: usize = 0;
const MINUS: usize = 1;
const INPUT: usize = 4;
/// A saída em corrente do transmissor.
pub(super) const LOOP: usize = 3;

pub(super) fn is_one(item: &SchematicItem) -> bool {
    (ENCODER..=CONVERTER).contains(&item.tipo)
}

/// Se tem uma saída que acompanha a medida, em tensão ou em corrente.
pub(super) fn is_continuous(item: &SchematicItem) -> bool {
    is_one(item) && volts_pin(item.tipo).is_some()
}

/// O borne da saída em tensão, se a peça a tem.
fn volts_pin(tipo: i32) -> Option<usize> {
    (!matches!(tipo, 1130 | CONVERTER)).then_some(2)
}

/// Os bornes das saídas de comutação.
pub(in crate::sim) fn switched_pins(tipo: i32) -> &'static [usize] {
    match tipo {
        1127 | 1132 => &[3, 4],
        1130 | CONVERTER => &[2, 3],
        1131 => &[3],
        _ => &[],
    }
}

/// Mostra na folha as marcas das saídas. Sem alimentação ficam em repouso.
pub(super) fn show(items: &[SchematicItem], sim: &mut SimState) {
    for item in items.iter().filter(|item| is_one(item)) {
        let read = sim.sensors.get(&item.id).filter(|s| s.powered);
        let shown = read.map_or(Shown::default(), |s| Shown {
            level: s.level,
            on: s.on,
            ..Shown::default()
        });
        let powered = read.is_some();
        let s = sim.get_mut(item.id);
        s.active = powered;
        s.timer_elapsed_ms = shown.pack();
    }
}
