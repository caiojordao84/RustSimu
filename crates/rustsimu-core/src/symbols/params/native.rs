//! Os atuadores com a eletroválvula embutida (10500 a 10509): a válvula, os reguladores de
//! velocidade e o que cada um move.
//!
//! As fichas são nossas, em `Docs/Component-Library-RustSimu/Fichas-Proprias.md`.

use super::actuators as a;
use super::actuators::{fault, of_sheet, rate};
use super::air::NOMINAL_FLOW;
use super::vacuum as v;
use super::valves::{seconds, JAMMED, RETURN_TIME, SWITCH_TIME, VOLTAGE};
use super::{Fault, Param, PartParams};
use crate::model::SchematicItem;
use crate::symbols::config::{
    apply_native_actuator_config, parse_native_actuator_config, NativeValveType as Valve,
};

/// A eletroválvula, pelo código dela (`5/2B`).
pub const VALVE: &str = "valve";
/// Quanto se abrem os reguladores de velocidade (%).
pub const ADVANCE_OPENING: &str = "advance_opening";
pub const RETRACT_OPENING: &str = "retract_opening";
/// O espaço entre os mordentes de uma garra aberta, e a largura da peça que lá está (mm).
pub const JAW_OPENING: &str = "jaw_opening";
pub const HELD_WIDTH: &str = "held_width";
/// Um solenoide que recebe tensão e não faz força.
pub const DEAD_COIL: [&str; 2] = ["dead_coil_1", "dead_coil_2"];

macro_rules! valves {
    ($($valve:expr),*) => {
        &[$(($valve.as_code(), $valve.label())),*]
    };
}

/// Com uma só câmara, a via 2 de uma válvula de cinco vias está tapada.
const ONE_CHAMBER: &[(&str, &str)] = valves!(
    Valve::Valve32,
    Valve::Valve52Bi,
    Valve::Valve53Closed,
    Valve::Valve53Exhaust
);
/// Um ejetor não tem centro: ou recebe ar ou não.
const EJECTOR: &[(&str, &str)] = valves!(Valve::Valve32, Valve::Valve52Bi);
const TWO_CHAMBERS: &[(&str, &str)] = valves!(
    Valve::Valve42,
    Valve::Valve52Mono,
    Valve::Valve52Bi,
    Valve::Valve53Closed,
    Valve::Valve53Exhaust
);

const fn valve(options: &'static [(&'static str, &'static str)], start: usize) -> Param {
    Param {
        key: VALVE,
        name: "Eletroválvula",
        sheet_name: "Eletroválvula",
        kind: super::Kind::Choice { options, start },
    }
}

const FLOW: Param = of_sheet(
    NOMINAL_FLOW,
    "Vazão nominal da eletroválvula",
    ("l/min", 0.1, 5000.0, 40.0),
);
const GOES: Param = seconds(SWITCH_TIME, "Tempo de posicionamento", 0.02);
const RETURNS: Param = seconds(RETURN_TIME, "Tempo de retorno", 0.03);
const ADVANCE: Param = of_sheet(
    ADVANCE_OPENING,
    "Regulador de velocidade no avanço",
    ("%", 1.0, 100.0, 50.0),
);
const RETRACT: Param = of_sheet(
    RETRACT_OPENING,
    "Regulador de velocidade no recuo",
    ("%", 1.0, 100.0, 50.0),
);

/// Mais forte do que a de um cilindro só: tem de trazer o êmbolo de volta contra o regulador.
const SPRING_AT_REST: Param = of_sheet(
    a::SPRING_START,
    "Pressão da mola em repouso",
    ("MPa", 0.0, 10.0, 0.15),
);
const SPRING_AT_END: Param = of_sheet(
    a::SPRING_END,
    "Pressão da mola no fim do curso",
    ("MPa", 0.0, 10.0, 0.2),
);

const JAW: Param = of_sheet(
    JAW_OPENING,
    "Abertura entre os mordentes",
    ("mm", 1.0, 500.0, 60.0),
);
const HELD: Param = of_sheet(
    HELD_WIDTH,
    "Largura da peça a agarrar",
    ("mm", 0.0, 500.0, 0.0),
);

/// Os de um cilindro, depois dos da válvula e dos reguladores.
macro_rules! native_cylinder {
    ($valve:expr; $($rod:expr)?; $($spring:expr),*) => {
        a::cylinder!($valve FLOW GOES RETURNS VOLTAGE ADVANCE RETRACT; $($rod)?; $($spring),*)
    };
}

const SPRUNG: &[Param] = native_cylinder!(
    valve(ONE_CHAMBER, 0); a::rod_diameter(0.0); SPRING_AT_REST, SPRING_AT_END
);
const DOUBLE: &[Param] = native_cylinder!(valve(TWO_CHAMBERS, 2); a::rod_diameter(0.0););
const RODLESS: &[Param] = native_cylinder!(valve(TWO_CHAMBERS, 2);;);

const GRIPPER: &[Param] = &[
    valve(TWO_CHAMBERS, 1),
    FLOW,
    GOES,
    RETURNS,
    VOLTAGE,
    ADVANCE,
    RETRACT,
    of_sheet(a::BORE, "Diâmetro do êmbolo", ("mm", 1.0, 1000.0, 32.0)),
    a::rod_diameter(0.0),
    JAW,
    HELD,
    a::reference_pressure(),
    a::reference_speed(),
    a::friction_force(),
    a::breakaway_force(),
    a::mass(),
    a::leakage(),
];

const SUCTION_CUP: &[Param] = &[
    valve(EJECTOR, 0),
    FLOW,
    GOES,
    RETURNS,
    VOLTAGE,
    v::max_vacuum(-0.85),
    v::working_pressure(5.0),
    v::consumption(11.6),
    v::suction(6.0),
    v::AWAY_AT_START,
    v::CUP_DIAMETER,
    v::CUP_LOAD,
    v::CUP_SAFETY,
    v::CUP_LEAKAGE,
];

const ROTARY: &[Param] = &[
    valve(TWO_CHAMBERS, 2),
    FLOW,
    GOES,
    RETURNS,
    VOLTAGE,
    ADVANCE,
    RETRACT,
    a::start_angle(),
    a::max_angle(),
    a::displacement((0.01, 1000.0)),
    a::friction((0.01, 0.1)),
    a::inertia((1e-5, 1.0, 0.0001)),
    a::external_torque(1000.0),
];

const MOTOR: &[Param] = &[
    valve(TWO_CHAMBERS, 3),
    FLOW,
    GOES,
    RETURNS,
    VOLTAGE,
    ADVANCE,
    RETRACT,
    a::external_torque(1000.0),
    a::displacement((0.001, 5.0)),
    a::friction((0.001, 0.5)),
    a::inertia((0.0001, 10.0, 0.001)),
];

const COIL_1: Fault = fault(
    DEAD_COIL[0],
    "Solenoide Y1 interrompido",
    "Solenoide Y1 interrompido",
    &[],
);
const COIL_2: Fault = fault(
    DEAD_COIL[1],
    "Solenoide Y2 interrompido",
    "Solenoide Y2 interrompido",
    &[],
);
const INSIDE: Fault = a::INSIDE;
const REAR: Fault = fault(
    a::LEAK_1,
    "Fuga na câmara traseira",
    "Fuga na câmara traseira",
    &[rate(a::LEAK_1_RATE, "Fuga traseira")],
);
const FRONT: Fault = fault(
    a::LEAK_2,
    "Fuga na câmara dianteira",
    "Fuga na câmara dianteira",
    &[rate(a::LEAK_2_RATE, "Fuga dianteira")],
);
const DRY: Fault = a::DRY;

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

const TWO_COILS: &[Fault] = &[JAMMED, COIL_1, COIL_2, INSIDE, REAR, FRONT, DRY];

pub(super) const PARTS: &[PartParams] = &[
    part(
        "10500",
        &["RS10500"],
        SPRUNG,
        &[JAMMED, COIL_1, INSIDE, REAR, DRY],
    ),
    part(
        "10501",
        &["RS10501"],
        SPRUNG,
        &[JAMMED, COIL_1, INSIDE, FRONT, DRY],
    ),
    part("10502", &["RS10502"], DOUBLE, TWO_COILS),
    part("10503", &["RS10503"], RODLESS, TWO_COILS),
    part("10504", &["RS10504"], DOUBLE, TWO_COILS),
    part("10505", &["RS10505"], DOUBLE, TWO_COILS),
    part(
        "10506",
        &["RS10506"],
        GRIPPER,
        &[JAMMED, COIL_1, INSIDE, REAR, FRONT, DRY],
    ),
    part("10507", &["RS10507"], SUCTION_CUP, &[JAMMED, COIL_1]),
    part(
        "10508",
        &["RS10508"],
        ROTARY,
        &[JAMMED, COIL_1, COIL_2, INSIDE],
    ),
    part("10509", &["RS10509"], MOTOR, &[JAMMED, COIL_1, COIL_2]),
];

/// Os ajustes que estes atuadores já tinham, e que ficam nas casas do `.cad` onde sempre
/// estiveram ([`crate::symbols::config`]).
#[derive(Clone, Copy)]
pub(super) enum InCad {
    Valve,
    Advance,
    Retract,
}

impl InCad {
    pub(super) fn of(item: &SchematicItem, key: &str) -> Option<Self> {
        let which = match key {
            VALVE => Self::Valve,
            ADVANCE_OPENING => Self::Advance,
            RETRACT_OPENING => Self::Retract,
            _ => return None,
        };
        matches!(item.tipo, 10500..=10509).then_some(which)
    }

    pub(super) fn read(self, item: &SchematicItem) -> String {
        let config = parse_native_actuator_config(item);
        match self {
            Self::Valve => config.fitted_valve(item.tipo).as_code().to_string(),
            Self::Advance => config.advance_speed_pct.to_string(),
            Self::Retract => config.retract_speed_pct.to_string(),
        }
    }

    pub(super) fn write(self, item: &mut SchematicItem, value: &str) {
        let mut config = parse_native_actuator_config(item);
        // São percentagens inteiras.
        let percent = || value.parse().map_or(50.0, f64::round) as u8;
        match self {
            Self::Valve => {
                let Some(valve) = Valve::from_code(value) else {
                    return;
                };
                config.valve_type = valve;
                item.value = value.to_string();
            }
            Self::Advance => config.advance_speed_pct = percent(),
            Self::Retract => config.retract_speed_pct = percent(),
        }
        apply_native_actuator_config(item, &config);
    }
}
