//! As peças elétricas do programa, uma família por ficheiro: nome, etiqueta, bornes e desenho.
//!
//! Os bornes estão na grelha: 6 u entre vizinhos, com passos de 3 u (30 nas medidas do ficheiro).
//! O número de uma peça (`tipo`) está gravado nos projetos e nunca muda. Uma peça nova entra no fim
//! do ficheiro da família dela.

mod actuators;
mod breakers;
mod buttons;
mod coils;
mod contactors;
mod contacts;
mod control;
mod detectors;
mod electronic_relays;
mod fuses;
mod instruments;
mod lamps;
mod motors;
mod passives;
mod power_electronics;
mod proportional;
mod selectors;
mod semiconductors;
mod sensors;
mod supplies;
mod terminals;

use std::collections::HashMap;
use std::sync::LazyLock;

use crate::model::symbol::SymbolDef;
use crate::symbols::symbols_retired::retired_symbol_defs;

static CATALOG: LazyLock<Vec<SymbolDef>> = LazyLock::new(all_families);
static RETIRED: LazyLock<Vec<SymbolDef>> = LazyLock::new(retired_symbol_defs);
static CATALOG_INDEX: LazyLock<HashMap<i32, usize>> = LazyLock::new(|| {
    CATALOG
        .iter()
        .enumerate()
        .map(|(idx, s)| (s.tipo, idx))
        .collect()
});

/// As peças mais usadas, pela ordem em que a biblioteca e a procura as mostram. As outras vêm a
/// seguir, pela ordem dos ficheiros.
const FIRST_SHOWN: &[i32] = &[
    3000, 3001, 3002, 3003, 3004, 3005, 3008, 3009, 5000, 5003, 5008, 6000, 6002, 6008, 6003, 6004,
    6007, 6009, 2006, 2000, 2001, 2004, 1000, 1001, 1002, 7000, 7001, 7002, 7003, 7004, 7005, 7006,
    7007, 7008, 7009, 8000, 8001, 8002, 8003, 8004, 8005, 8006, 8007, 8008, 8009, 8010, 8011, 8012,
    8013, 8014, 8015, 8016, 8017, 8018, 8019, 8020, 8021, 8022, 9000, 9004, 9005, 9008, 9013, 9003,
    2008, 8023, 8030, 8031, 8032, 8033, 8034,
];

fn all_families() -> Vec<SymbolDef> {
    let mut all = [
        supplies::symbols(),
        fuses::symbols(),
        breakers::symbols(),
        contactors::symbols(),
        contacts::symbols(),
        buttons::symbols(),
        selectors::symbols(),
        coils::symbols(),
        terminals::symbols(),
        motors::symbols(),
        power_electronics::symbols(),
        passives::symbols(),
        instruments::symbols(),
        sensors::symbols(),
        control::symbols(),
        proportional::symbols(),
        lamps::symbols(),
        semiconductors::symbols(),
        electronic_relays::symbols(),
        detectors::symbols(),
        actuators::symbols(),
    ]
    .concat();
    all.sort_by_key(|s| {
        let shown_first = FIRST_SHOWN.iter().position(|tipo| *tipo == s.tipo);
        shown_first.unwrap_or(FIRST_SHOWN.len())
    });
    all
}

/// O catálogo completo, sem as peças retiradas.
pub fn symbol_catalog() -> &'static [SymbolDef] {
    &CATALOG
}

/// Busca a referência estática a um símbolo pelo seu código `tipo` sem clonar (O(1)).
/// Inclui as peças retiradas, que não fazem parte de [`symbol_catalog`].
pub fn find_symbol_ref(tipo: i32) -> Option<&'static SymbolDef> {
    if let Some(&idx) = CATALOG_INDEX.get(&tipo) {
        return CATALOG.get(idx);
    }
    RETIRED.iter().find(|s| s.tipo == tipo)
}
