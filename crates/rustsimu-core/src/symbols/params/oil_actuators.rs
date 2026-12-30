//! Os atuadores de óleo: cilindros, simuladores de carga, motor e rotativo.

use super::actuators::{
    displacement, external_torque, fault, friction, inertia, leakage, max_angle, mounting_angle,
    of_sheet, pick, position, start_angle, ACTION, ACTIONS, BORE, BRAKES, BREAKAWAY_FORCE, CUSHION,
    CUSHIONS, CUSHION_LENGTH, CUSHION_OPENING, DISPLACEMENT, EXCESS_FRICTION, EXTRA_FRICTION,
    FRICTION_FORCE, INTERNAL_LEAK, INTERNAL_LEAK_RATE, LEAKAGE, MASS, ROD, RODS, ROD_DIAMETER,
    SPRING_END, SPRING_START, TORQUE_KIND,
};
use super::air::{number, STROKE};
use super::flow::CRACKING_PRESSURE;
use super::{Fault, Param, PartParams};

/// O que trava com a velocidade (N·s/m).
pub const VISCOUS_FRICTION: &str = "viscous_friction";
/// O que só se opõe a avançar, e só a recuar (N).
pub const LOAD_OUT: &str = "load_extending";
pub const LOAD_IN: &str = "load_retracting";
/// O que trava mais só no recuo (N·s/m): a mola a empurrar o óleo pelas ligações.
pub const RETURN_FRICTION: &str = "return_friction";

/// Um ajuste só nosso.
const fn own(key: &'static str, name: &'static str, (unit, most): (&'static str, f64)) -> Param {
    number(key, name, "", (unit, 0.0, most, 0.0))
}

const fn bore() -> Param {
    of_sheet(BORE, "Diâmetro do êmbolo", ("mm", 1.0, 1000.0, 16.0))
}
const fn rod_diameter(min: f64) -> Param {
    of_sheet(ROD_DIAMETER, "Diâmetro da haste", ("mm", min, 1000.0, 10.0))
}
const fn stroke(max: f64) -> Param {
    of_sheet(STROKE, "Curso máximo", ("mm", 1.0, max, 200.0))
}
const fn mass(start: f64) -> Param {
    of_sheet(MASS, "Massa em movimento", ("kg", 0.01, 1000.0, start))
}
const BREAKAWAY: Param = of_sheet(
    BREAKAWAY_FORCE,
    "Força de partida",
    ("N", 0.0, 10_000.0, 65.0),
);
const COULOMB: Param = of_sheet(
    FRICTION_FORCE,
    "Força de atrito de Coulomb",
    ("N", 0.0, 10_000.0, 55.0),
);
const VISCOUS: Param = of_sheet(
    VISCOUS_FRICTION,
    "Atrito viscoso",
    ("N.s/m", 0.1, 10_000.0, 215.0),
);
const PUSHES: Param = own(LOAD_OUT, "Carga ao avançar", ("N", 10_000_000.0));
const PULLS: Param = own(LOAD_IN, "Carga ao recuar", ("N", 10_000_000.0));
const SLOW_RETURN: Param = own(
    RETURN_FRICTION,
    "Atrito viscoso a mais no recuo",
    ("N.s/m", 100_000_000.0),
);

const fn spring(key: &'static str, name: &'static str, sheet: &'static str, start: f64) -> Param {
    number(key, name, sheet, ("MPa", 0.0, 40.0, start))
}
const SPRING_FROM: Param = spring(
    SPRING_START,
    "Pressão da mola em repouso",
    "Pressão da mola em x = 0",
    0.4,
);
const SPRING_TO: Param = spring(
    SPRING_END,
    "Pressão da mola no fim do curso",
    "Pressão da mola em x máximo",
    1.0,
);
const LENGTH: Param = of_sheet(
    CUSHION_LENGTH,
    "Comprimento de amortecimento",
    ("mm", 0.0, 100.0, 10.0),
);
const OPENING: Param = number(
    CUSHION_OPENING,
    "Abertura do amortecimento",
    "",
    ("%", 0.0, 100.0, 10.0),
);

/// Os de todos os cilindros, pela ordem da ficha, com os que só alguns têm antes e depois.
macro_rules! cylinder {
    ($($first:expr)*; $($only:expr),*) => {
        &[
            $($first,)*
            bore(), rod_diameter(0.0), position(5000.0), stroke(5000.0), mounting_angle(),
            BREAKAWAY, COULOMB, VISCOUS, mass(0.3), leakage(), PUSHES, PULLS,
            $($only,)*
        ]
    };
}

const DOUBLE: &[Param] = cylinder!(;);
const CUSHIONED: &[Param] = cylinder!(; LENGTH, OPENING);
const SINGLE: &[Param] = cylinder!(; SLOW_RETURN, SPRING_FROM, SPRING_TO);
const CONFIGURABLE: &[Param] = cylinder!(
    pick(ACTION, "Ação", "", ACTIONS)
    pick(ROD, "Haste", "", RODS)
    pick(CUSHION, "Amortecimento", "", CUSHIONS);
    SPRING_FROM, SPRING_TO, LENGTH, OPENING
);

const LOAD_SIMULATOR: &[Param] = &[
    bore(),
    rod_diameter(1.0),
    position(5000.0),
    stroke(10_000.0),
    mounting_angle(),
    mass(0.6),
    BREAKAWAY,
    COULOMB,
    VISCOUS,
];
const WITH_RELIEF: &[Param] = &[
    bore(),
    rod_diameter(1.0),
    position(5000.0),
    stroke(10_000.0),
    mounting_angle(),
    mass(0.6),
    of_sheet(
        CRACKING_PRESSURE,
        "Pressão de abertura",
        ("MPa", 0.0, 40.0, 12.0),
    ),
    BREAKAWAY,
    COULOMB,
    VISCOUS,
];

const MOTOR: &[Param] = &[
    external_torque(1000.0),
    pick(
        TORQUE_KIND,
        "O torque externo é",
        "",
        &[(BRAKES, "Torque de frenagem"), ("drives", "Torque motor")],
    ),
    of_sheet(
        DISPLACEMENT,
        "Deslocamento volumétrico",
        ("l", 0.001, 5.0, 0.008),
    ),
    friction((0.001, 0.0108)),
    inertia((0.0001, 10.0, 0.0001)),
    of_sheet(LEAKAGE, "Vazamento", ("l/(min.bar)", 0.0, 10.0, 0.0126)),
];

const SEMI_ROTARY: &[Param] = &[
    start_angle(),
    max_angle(),
    displacement((0.01, 1000.0)),
    friction((0.01, 0.1)),
    inertia((1e-5, 1.0, 0.0001)),
    external_torque(1000.0),
];

const FAULTS: &[Fault] = &[
    fault(
        INTERNAL_LEAK,
        "Vazamento interno",
        "Vazamento interno",
        &[of_sheet(
            INTERNAL_LEAK_RATE,
            "Vazamento",
            ("l/(min.bar)", 0.0, 1000.0, 0.035),
        )],
    ),
    fault(
        EXCESS_FRICTION,
        "Atrito excessivo",
        "Atrito excessivo",
        &[of_sheet(
            EXTRA_FRICTION,
            "Atrito viscoso",
            ("N.s/m", 0.0, 10_000_000.0, 10_000.0),
        )],
    ),
];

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
    part("HCILC", &["FS242"], CONFIGURABLE, FAULTS),
    part("HCILD", &["FS243"], DOUBLE, FAULTS),
    part("HCILA", &["FS244"], CUSHIONED, FAULTS),
    part("HCILP", &["FS245"], CUSHIONED, FAULTS),
    part("HCILS", &["FS246"], SINGLE, FAULTS),
    part("HCARL", &["FS247"], WITH_RELIEF, &[]),
    part("HCAR", &["FS248"], LOAD_SIMULATOR, &[]),
    part("HMOTO", &["FS249"], MOTOR, &[]),
    part("HGIR", &["FS250"], SEMI_ROTARY, &[]),
];
