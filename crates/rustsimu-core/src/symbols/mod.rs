//! As peças: o catálogo, o desenho de cada uma em cada estado, o papel que têm no esquema e as
//! TAGs.

pub mod bands;
pub mod canonical;
mod catalog;
pub mod config;
mod contacts;
pub mod control;
pub mod dictionary;
mod drawing;
pub mod fluidsim_kb;
pub mod grid_fit;
pub mod grid_norm;
pub mod held;
pub mod identity;
pub mod params;
mod pins;
pub mod pneu;
mod primitives;
pub mod proportional;
mod role;
pub mod sensors;
mod shafts;
mod state;
pub mod svg_symbol;
mod svg_text;
pub mod symbols_retired;
mod tags;

use crate::model::symbol::{SymbolCategory, SymbolDef};
use crate::model::SchematicItem;

pub use catalog::{find_symbol_ref, symbol_catalog};
pub use contacts::{
    detect_contact_kind, detect_current_sequence, find_occupied_sequences_for_tag, ContactKind,
};
pub use drawing::LibraryDrawing;
pub(crate) use pins::{nume_pin, supply_pin};
pub(crate) use primitives::SVG_COMMAND;
pub use primitives::{parse_vector_cmd, ArcGeometry, VectorPrimitive};
pub use role::{
    classify_apparatus_role, classify_item_role, is_coil_or_timer_apparatus, is_power_apparatus,
    is_terminal_item, ApparatusRole,
};
pub use shafts::{shaft_ports, SHAFT_LINK, TEST_BENCH};
pub(crate) use state::{
    coil_drawn_as, detector_detected, detector_in_drawing, is_pilot_lamp, latching_coil,
};
pub use state::{fine_line, first_fluid_port, shows_state, state_in_drawing};
pub use svg_text::{adapt_svg_colors, generate_svg_from_cmds, get_themed_symbol_svg_string};
pub use tags::{extract_tag_prefix, next_sequential_tag_for_prefix, next_sequential_tag_for_role};

impl SymbolCategory {
    /// Categorias mostradas na paleta.
    pub const ALL: [SymbolCategory; 16] = [
        SymbolCategory::PowerSupply,
        SymbolCategory::Fuses,
        SymbolCategory::BreakersRelays,
        SymbolCategory::ContactorsSwitches,
        SymbolCategory::Motors,
        SymbolCategory::PowerElectronics,
        SymbolCategory::Semiconductors,
        SymbolCategory::Instruments,
        SymbolCategory::Controllers,
        SymbolCategory::ElectronicRelays,
        SymbolCategory::AuxiliaryContacts,
        SymbolCategory::PushbuttonsActuators,
        SymbolCategory::Detectors,
        SymbolCategory::CoilsTimersLamps,
        SymbolCategory::PneumaticActuators,
        SymbolCategory::WiresConnections,
    ];

    pub fn title(self) -> &'static str {
        match self {
            SymbolCategory::PowerSupply => "Alimentações",
            SymbolCategory::Fuses => "Fusíveis",
            SymbolCategory::BreakersRelays => "Disjuntores/Térmicos",
            SymbolCategory::ContactorsSwitches => "Contatores/Chaves",
            SymbolCategory::Motors => "Motores",
            SymbolCategory::PowerElectronics => "Potência / Drives",
            SymbolCategory::Semiconductors => "Semicondutores",
            SymbolCategory::Instruments => "Medição",
            SymbolCategory::Controllers => "Controle",
            SymbolCategory::ElectronicRelays => "Relés Eletrônicos",
            SymbolCategory::AuxiliaryContacts => "Contatos NA/NC/Temp",
            SymbolCategory::PushbuttonsActuators => "Botões/Acionamentos",
            SymbolCategory::Detectors => "Detectores / Sensores",
            SymbolCategory::CoilsTimersLamps => "Bobinas/Sinalização",
            SymbolCategory::PneumaticActuators => "Atuadores Pneumáticos / Linear",
            SymbolCategory::WiresConnections => "Cabos/Conexões",
            SymbolCategory::Retired => "Peças retiradas",
        }
    }
}

/// O símbolo com que uma peça da folha se desenha e se liga: o da biblioteca do utilizador, se
/// tiver um, ou o nosso.
pub fn symbol_of(item: &SchematicItem) -> Option<&'static SymbolDef> {
    (item.library.as_ref().and_then(|l| l.symbol())).or_else(|| find_symbol_ref(item.tipo))
}

/// Busca um símbolo pelo seu código `tipo`.
pub fn find_symbol(tipo: i32) -> Option<SymbolDef> {
    find_symbol_ref(tipo).cloned()
}

#[cfg(test)]
mod tests;
