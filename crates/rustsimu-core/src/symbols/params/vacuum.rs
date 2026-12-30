//! O vácuo: a curva dos geradores, o que a ventosa segura e as molas da economizadora.

use super::air::{number, VOLUME};
use super::{Kind, Param, PartParams};

/// A depressão a que um gerador chega com a sucção fechada (bar, negativa).
pub const MAX_VACUUM: &str = "max_vacuum";
/// A pressão de alimentação com que lá chega (bar).
pub const WORKING_PRESSURE: &str = "working_pressure";
/// O ar que gasta com 600 kPa, e o que aspira com a sucção aberta (l/min).
pub const AIR_CONSUMPTION: &str = "air_consumption";
pub const SUCTION_RATE: &str = "suction_rate";
/// Se a ventosa começa longe da peça.
pub const AWAY: &str = "away";
/// O diâmetro da ventosa (mm), a carga (kg), a folga que se lhe dá e a fuga (l/min).
pub const DIAMETER: &str = "diameter";
pub const LOAD: &str = "load";
pub const SAFETY_FACTOR: &str = "safety_factor";
pub const LEAKAGE: &str = "leakage";
/// As diferenças de pressão com que a economizadora começa e acaba de fechar (bar), e o que passa
/// com ela fechada e aberta (l/min).
pub const SPRING_MIN: &str = "spring_min";
pub const SPRING_MAX: &str = "spring_max";
pub const FLOW_MIN: &str = "flow_min";
pub const FLOW_MAX: &str = "flow_max";

pub(super) const fn max_vacuum(start: f64) -> Param {
    number(
        MAX_VACUUM,
        "Vácuo máximo",
        "Vácuo máximo",
        ("bar", -0.999, 0.0, start),
    )
}

pub(super) const fn working_pressure(start: f64) -> Param {
    number(
        WORKING_PRESSURE,
        "Pressão de trabalho no vácuo máximo",
        "Pressão de trabalho no vácuo máximo",
        ("bar", 0.1, 20.0, start),
    )
}

pub(super) const fn consumption(start: f64) -> Param {
    number(
        AIR_CONSUMPTION,
        "Consumo de ar a 600 kPa",
        "Consumo de ar a 600 kPa",
        ("l/min", 1.0, 1000.0, start),
    )
}

pub(super) const fn suction(start: f64) -> Param {
    number(
        SUCTION_RATE,
        "Vazão máxima de sucção",
        "Vazão máxima de sucção",
        ("l/min", 0.1, 1000.0, start),
    )
}

/// Os de uma ventosa.
pub(super) const AWAY_AT_START: Param = Param {
    key: AWAY,
    name: "Afastada da peça ao iniciar a simulação",
    sheet_name: "Posição",
    kind: Kind::Switch(false),
};
pub(super) const CUP_DIAMETER: Param =
    number(DIAMETER, "Diâmetro", "Diâmetro", ("mm", 1.0, 1000.0, 20.0));
pub(super) const CUP_LOAD: Param = number(
    LOAD,
    "Carga a elevar",
    "Carga a elevar",
    ("kg", 0.001, 1000.0, 0.1),
);
pub(super) const CUP_SAFETY: Param = number(
    SAFETY_FACTOR,
    "Fator de segurança",
    "Fator de segurança",
    ("", 0.1, 100.0, 1.0),
);
pub(super) const CUP_LEAKAGE: Param = number(
    LEAKAGE,
    "Vazamento",
    "Vazamento",
    ("l/min", 0.0, 1000.0, 0.0),
);

const fn part(
    part: &'static str,
    sheets: &'static [&'static str],
    params: &'static [Param],
) -> PartParams {
    PartParams {
        part,
        sheets,
        params,
        faults: &[],
    }
}

pub(super) const PARTS: &[PartParams] = &[
    part(
        "PAV1",
        &["FS079"],
        &[
            max_vacuum(-0.85),
            working_pressure(5.0),
            consumption(11.6),
            suction(6.0),
        ],
    ),
    part(
        "PAVL",
        &["FS080"],
        &[
            max_vacuum(-0.6),
            working_pressure(6.0),
            consumption(12.0),
            suction(15.0),
        ],
    ),
    part(
        "PAVS",
        &["FS081"],
        &[
            max_vacuum(-0.85),
            working_pressure(4.25),
            consumption(11.6),
            suction(6.0),
            number(
                VOLUME,
                "Volume do reservatório",
                "Volume",
                ("l", 0.001, 10.0, 0.05),
            ),
        ],
    ),
    part(
        "PAV1S",
        &["FS082"],
        &[
            AWAY_AT_START,
            CUP_DIAMETER,
            CUP_LOAD,
            CUP_SAFETY,
            CUP_LEAKAGE,
        ],
    ),
    part(
        "PVEF",
        &["FS083"],
        &[
            number(
                SPRING_MIN,
                "Pressão mínima da mola",
                "Pressão mínima da mola",
                ("bar", 0.0, 1.0, 0.1),
            ),
            number(
                SPRING_MAX,
                "Pressão máxima da mola",
                "Pressão máxima da mola",
                ("bar", 0.01, 1.0, 0.2),
            ),
            number(
                FLOW_MIN,
                "Vazão mínima com Δp de 50 kPa",
                "Vazão mínima com Δp de 50 kPa",
                ("l/min", 0.001, 1000.0, 1.9),
            ),
            number(
                FLOW_MAX,
                "Vazão máxima com Δp de 50 kPa",
                "Vazão máxima com Δp de 50 kPa",
                ("l/min", 0.1, 1000.0, 4.0),
            ),
        ],
    ),
];
