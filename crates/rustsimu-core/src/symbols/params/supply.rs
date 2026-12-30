//! A alimentação e o tratamento do ar: fontes, compressores, reservatórios, filtros e unidades.

use super::air::{number, NOMINAL_FLOW, VOLUME};
use super::{Fault, Param, PartParams};

/// A pressão que uma fonte dá ou que uma reguladora deixa passar (MPa). Guarda-se nas casas da
/// pressão da peça, com a unidade em que foi escrita ([`super::Stored`]).
pub const PRESSURE: &str = "pressure";
/// O caudal máximo de uma fonte (l/min), guardado da mesma maneira.
pub const MAX_FLOW: &str = "max_flow";
/// O caudal nominal da reguladora, da válvula e do filtro de uma peça que tem mais do que um.
pub const REGULATOR_FLOW: &str = "regulator_flow";
pub const VALVE_FLOW: &str = "valve_flow";
pub const FILTER_FLOW: &str = "filter_flow";
/// A pressão com que um reservatório começa (MPa).
pub const PRECHARGE: &str = "precharge";
/// O filtro entupido, e o que ainda deixa passar (l/min).
pub const CLOGGED: &str = "clogged";
pub const CLOGGED_FLOW: &str = "clogged_flow";

const FLOW_IN_SHEET: &str = "Vazão nominal normalizada";

const fn nominal(key: &'static str, name: &'static str, start: f64) -> Param {
    number(key, name, FLOW_IN_SHEET, ("l/min", 0.1, 5000.0, start))
}

const fn working_pressure(min: f64) -> Param {
    number(
        PRESSURE,
        "Pressão de trabalho",
        "Pressão de trabalho",
        ("MPa", min, 2.0, 0.6),
    )
}

const fn set_pressure() -> Param {
    number(
        PRESSURE,
        "Pressão de saída",
        "Pressão nominal",
        ("MPa", 0.0, 2.0, 0.4),
    )
}

const fn maximum_flow() -> Param {
    number(
        MAX_FLOW,
        "Vazão máxima",
        "Vazão máxima",
        ("l/min", 0.0, 5000.0, 1000.0),
    )
}

const fn volume(start: f64) -> Param {
    number(VOLUME, "Volume", "Volume", ("l", 0.001, 1000.0, start))
}

const FILTER: Param = nominal(FILTER_FLOW, "Vazão nominal do filtro", 1000.0);

const CLOGGED_FILTER: &[Fault] = &[Fault {
    key: CLOGGED,
    name: "Filtro entupido",
    sheet_name: "Obstrução com vazão residual",
    excludes: &[],
    params: &[number(
        CLOGGED_FLOW,
        "Vazão que ainda passa",
        FLOW_IN_SHEET,
        ("l/min", 0.0, 5000.0, 10.0),
    )],
}];

const COMPRESSOR: &[Param] = &[working_pressure(0.0), maximum_flow(), volume(0.1)];

const SERVICE_UNIT: &[Param] = &[
    set_pressure(),
    nominal(REGULATOR_FLOW, "Vazão nominal da reguladora", 750.0),
    FILTER,
];

const ONE_FLOW: &[Param] = &[nominal(NOMINAL_FLOW, "Vazão nominal", 1000.0)];

const fn part(
    part: &'static str,
    sheets: &'static [&'static str],
    params: &'static [Param],
    faults: &'static [Fault],
) -> PartParams {
    PartParams {
        part,
        sheets,
        params,
        faults,
    }
}

pub(super) const PARTS: &[PartParams] = &[
    part(
        "PPE1",
        &["FS001"],
        &[working_pressure(-0.1), maximum_flow(), volume(0.1)],
        &[],
    ),
    part("ACOMP", &["FS002"], COMPRESSOR, &[]),
    part("ACOMV", &["FS003"], COMPRESSOR, &[]),
    part("PPE2", &["FS004"], SERVICE_UNIT, CLOGGED_FILTER),
    part("PRV", &["FS005"], SERVICE_UNIT, CLOGGED_FILTER),
    part(
        "AARPR",
        &["FS006"],
        &[
            set_pressure(),
            nominal(REGULATOR_FLOW, "Vazão nominal da reguladora", 110.0),
            nominal(VALVE_FLOW, "Vazão nominal da válvula", 500.0),
            FILTER,
        ],
        CLOGGED_FILTER,
    ),
    part(
        "ADEP1",
        &["FS008"],
        &[
            volume(0.4),
            number(
                PRECHARGE,
                "Pressão ao iniciar a simulação",
                "Pressão de pré-carga",
                ("MPa", 0.0, 2.0, 0.0),
            ),
        ],
        &[],
    ),
    part("ADEP2", &["FS009"], &[volume(0.4)], &[]),
    part("AFILT", &["FS010"], ONE_FLOW, CLOGGED_FILTER),
    part("AFILM", &["FS011"], ONE_FLOW, CLOGGED_FILTER),
    part("AFILA", &["FS012"], ONE_FLOW, CLOGGED_FILTER),
    part("APURM", &["FS013"], ONE_FLOW, &[]),
    part("APURA", &["FS014"], ONE_FLOW, &[]),
    part("ALUBR", &["FS015"], ONE_FLOW, &[]),
    part("AARRF", &["FS016"], ONE_FLOW, &[]),
    part("ASECA", &["FS017"], ONE_FLOW, &[]),
];
