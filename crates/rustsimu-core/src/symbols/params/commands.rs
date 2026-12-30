//! Botões e interruptores de comando.

use super::{Fault, Kind, Param, PartParams};

/// O comando já está atuado quando a simulação começa.
pub const START_ON: &str = "start_on";
/// Os bornes ficam ligados, esteja o contacto como estiver.
pub const SHORTED: &str = "fault_shorted";
/// O circuito está interrompido dentro da peça: nunca conduz.
pub const BROKEN: &str = "fault_broken";

const STATE: Param = Param {
    key: START_ON,
    name: "Acionado ao iniciar a simulação",
    sheet_name: "Estado",
    kind: Kind::Switch(false),
};

const CONTACT_FAULTS: &[Fault] = &[
    Fault {
        key: SHORTED,
        name: "Curto-circuito entre os bornes",
        sheet_name: "Curto-circuito",
        excludes: &[BROKEN],
        params: &[],
    },
    Fault {
        key: BROKEN,
        name: "Circuito interrompido",
        sheet_name: "Interrupção da corrente",
        excludes: &[SHORTED],
        params: &[],
    },
];

pub(super) const PARTS: &[PartParams] = &[PartParams {
    part: "8000",
    sheets: &["FS460"],
    params: &[STATE],
    faults: CONTACT_FAULTS,
}];
