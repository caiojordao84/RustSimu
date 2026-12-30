//! Os atuadores de ar: cilindros, motores, rotativos e músculos.

use super::air::{number, PISTON_POSITION, STROKE};
use super::{Fault, Kind, Param, PartParams};

/// A construção do cilindro configurável.
pub const ACTION: &str = "action";
pub const ACTIONS: &[(&str, &str)] = &[
    ("double", "Dupla ação"),
    ("spring_return", "Recuo por mola"),
    ("spring_extend", "Avanço por mola"),
];
pub const ROD: &str = "rod";
pub const RODS: &[(&str, &str)] = &[
    ("one", "Uma haste"),
    ("through", "Haste passante"),
    ("twin", "Hastes gêmeas"),
    ("twin_through", "Hastes gêmeas passantes"),
    ("magnetic", "Sem haste, magnético"),
    ("mechanical", "Sem haste, mecânico"),
];
pub const CUSHION: &str = "cushion";
pub const CUSHIONS: &[(&str, &str)] = &[
    ("adjustable", "Regulável"),
    ("fixed", "Fixo"),
    ("none", "Sem amortecimento"),
];

/// Diâmetros do êmbolo e da haste (mm).
pub const BORE: &str = "bore";
pub const ROD_DIAMETER: &str = "rod_diameter";
/// Zero na horizontal, 90 com a haste para cima.
pub const MOUNTING_ANGLE: &str = "mounting_angle";
/// A que pressão (bar) e velocidade (m/s) se mediram o atrito e a força de partida (N).
pub const REFERENCE_PRESSURE: &str = "reference_pressure";
pub const REFERENCE_SPEED: &str = "reference_speed";
pub const FRICTION_FORCE: &str = "friction_force";
pub const BREAKAWAY_FORCE: &str = "breakaway_force";
/// O que se move com a haste (kg).
pub const MASS: &str = "mass";
/// l/(min·bar), de uma câmara para a outra.
pub const LEAKAGE: &str = "leakage";
/// As pressões que vencem a mola solta e a mola apertada (MPa).
pub const SPRING_START: &str = "spring_start";
pub const SPRING_END: &str = "spring_end";
pub const CUSHION_LENGTH: &str = "cushion_length";
/// Quanto se abre a agulha do amortecimento (%).
pub const CUSHION_OPENING: &str = "cushion_opening";
/// Onde para o êmbolo de um cilindro de várias posições com ar só em 1 (mm).
pub const MIDDLE_POSITION: &str = "middle_position";
/// N, contra o avanço ou contra a contração.
pub const EXTERNAL_FORCE: &str = "external_force";

/// Motores e rotativos.
pub const EXTERNAL_TORQUE: &str = "external_torque";
pub const DISPLACEMENT: &str = "displacement";
/// N·m·s/rad.
pub const FRICTION: &str = "friction";
pub const INERTIA: &str = "inertia";
pub const NOMINAL_PRESSURE: &str = "nominal_pressure";
pub const NOMINAL_SPEED: &str = "nominal_speed";
pub const NOMINAL_TORQUE: &str = "nominal_torque";
pub const IDLE_RATIO: &str = "idle_ratio";
pub const TORQUE_KIND: &str = "torque_kind";
pub const BRAKES: &str = "brakes";
pub const PULSES: &str = "pulses";
pub const START_ANGLE: &str = "start_angle";
pub const MAX_ANGLE: &str = "max_angle";
pub const TORQUE_AT_6_BAR: &str = "torque_at_6_bar";
pub const AXIS: &str = "axis";
pub const VERTICAL: &str = "vertical";
/// Para onde aponta o braço no princípio do curso.
pub const ARM: &str = "arm";
pub const ARM_LENGTH: &str = "arm_length";

/// Músculos: o diâmetro e a ligação das pontas.
pub const MUSCLE_TYPE: &str = "muscle_type";
pub const LENGTH: &str = "length";
pub const STATIC_FRICTION: &str = "static_friction";
pub const KINETIC_FRICTION: &str = "kinetic_friction";

pub const INTERNAL_LEAK: &str = "internal_leak";
pub const LEAK_1: &str = "leak_1";
pub const LEAK_2: &str = "leak_2";
pub const EXCESS_FRICTION: &str = "excess_friction";
/// Quanto passa em cada fuga, l/(min·bar), e o atrito a mais (N·s/m).
pub const INTERNAL_LEAK_RATE: &str = "internal_leak_rate";
pub const LEAK_1_RATE: &str = "leak_1_rate";
pub const LEAK_2_RATE: &str = "leak_2_rate";
pub const EXTRA_FRICTION: &str = "extra_friction";

/// Um ajuste com o mesmo nome da ficha.
pub(super) const fn of_sheet(
    key: &'static str,
    name: &'static str,
    range: (&'static str, f64, f64, f64),
) -> Param {
    number(key, name, name, range)
}

pub(super) const fn pick(
    key: &'static str,
    name: &'static str,
    sheet_name: &'static str,
    options: &'static [(&'static str, &'static str)],
) -> Param {
    let start = 0;
    Param {
        key,
        name,
        sheet_name,
        kind: Kind::Choice { options, start },
    }
}

pub(super) const fn bore() -> Param {
    of_sheet(BORE, "Diâmetro do êmbolo", ("mm", 1.0, 1000.0, 20.0))
}
pub(super) const fn rod_diameter(min: f64) -> Param {
    of_sheet(ROD_DIAMETER, "Diâmetro da haste", ("mm", min, 1000.0, 8.0))
}
pub(super) const fn position(max: f64) -> Param {
    number(
        PISTON_POSITION,
        "Posição do êmbolo ao iniciar a simulação",
        "Posição do êmbolo",
        ("mm", 0.0, max, 0.0),
    )
}
pub(super) const fn stroke() -> Param {
    of_sheet(STROKE, "Curso máximo", ("mm", 1.0, 5000.0, 200.0))
}
pub(super) const fn mounting_angle() -> Param {
    of_sheet(
        MOUNTING_ANGLE,
        "Ângulo de montagem",
        ("deg", 0.0, 360.0, 0.0),
    )
}
pub(super) const fn reference_pressure() -> Param {
    of_sheet(
        REFERENCE_PRESSURE,
        "Pressão de referência",
        ("bar", 0.1, 20.0, 6.0),
    )
}
pub(super) const fn reference_speed() -> Param {
    of_sheet(
        REFERENCE_SPEED,
        "Velocidade de referência",
        ("m/s", 0.1, 2.0, 1.0),
    )
}
pub(super) const fn friction_force() -> Param {
    number(
        FRICTION_FORCE,
        "Atrito à pressão de referência",
        "Atrito em Δp de referência",
        ("N", 1.0, 5000.0, 120.0),
    )
}
pub(super) const fn breakaway_force() -> Param {
    number(
        BREAKAWAY_FORCE,
        "Força de partida à pressão de referência",
        "Força de partida em Δp de referência",
        ("N", 1.0, 5000.0, 12.0),
    )
}
pub(super) const fn mass() -> Param {
    of_sheet(MASS, "Massa em movimento", ("kg", 0.01, 1000.0, 0.3))
}
pub(super) const fn leakage() -> Param {
    of_sheet(LEAKAGE, "Vazamento", ("l/(min.bar)", 0.0, 10.0, 0.0))
}
pub(super) const fn spring_start() -> Param {
    number(
        SPRING_START,
        "Pressão da mola em repouso",
        "Pressão da mola em x = 0",
        ("MPa", 0.0, 10.0, 0.05),
    )
}
pub(super) const fn spring_end() -> Param {
    number(
        SPRING_END,
        "Pressão da mola no fim do curso",
        "Pressão da mola em x máximo",
        ("MPa", 0.0, 10.0, 0.1),
    )
}
const fn cushion_length() -> Param {
    of_sheet(
        CUSHION_LENGTH,
        "Comprimento de amortecimento",
        ("mm", 1.0, 100.0, 10.0),
    )
}
/// A agulha roda-se na própria peça; a ficha só tem o comprimento.
const fn cushion_opening() -> Param {
    number(
        CUSHION_OPENING,
        "Abertura do amortecimento",
        "",
        ("%", 0.0, 100.0, 10.0),
    )
}

/// Os de um cilindro com mola e amortecimento, pela ordem da ficha.
macro_rules! cylinder {
    ($($first:expr)*; $($rod:expr)?; $($only:expr),* $(,)?) => {
        &[
            $($first,)*
            $crate::symbols::params::actuators::bore(),
            $($rod,)?
            $crate::symbols::params::actuators::position(5000.0),
            $crate::symbols::params::actuators::stroke(),
            $crate::symbols::params::actuators::mounting_angle(),
            $crate::symbols::params::actuators::reference_pressure(),
            $crate::symbols::params::actuators::reference_speed(),
            $crate::symbols::params::actuators::friction_force(),
            $crate::symbols::params::actuators::breakaway_force(),
            $crate::symbols::params::actuators::mass(),
            $crate::symbols::params::actuators::leakage(),
            $($only,)*
        ]
    };
}
pub(super) use cylinder;

const DOUBLE: &[Param] = cylinder!(; rod_diameter(0.0););
const CUSHIONED: &[Param] = cylinder!(; rod_diameter(0.0); cushion_length(), cushion_opening());
/// Um carro não tem haste.
const RODLESS: &[Param] = cylinder!(;;);
const CUSHIONED_RODLESS: &[Param] = cylinder!(;; cushion_length(), cushion_opening());
const SPRING_RETURN: &[Param] = cylinder!(; rod_diameter(0.0); spring_start(), spring_end());
const SPRING_EXTEND: &[Param] = cylinder!(
    ; rod_diameter(0.0);
    spring_start(), spring_end(), cushion_length(), cushion_opening(),
);
const CONFIGURABLE: &[Param] = cylinder!(
    pick(ACTION, "Ação", "", ACTIONS)
    pick(ROD, "Haste", "", RODS)
    pick(CUSHION, "Amortecimento", "", CUSHIONS);
    rod_diameter(0.0);
    spring_start(), spring_end(), cushion_length(), cushion_opening(),
);

pub(super) const fn fault(
    key: &'static str,
    name: &'static str,
    sheet_name: &'static str,
    params: &'static [Param],
) -> Fault {
    Fault {
        key,
        name,
        sheet_name,
        excludes: &[],
        params,
    }
}

/// O que se perde numa fuga. A ficha tem um só número para as três.
pub(super) const fn rate(key: &'static str, sheet_name: &'static str) -> Param {
    number(
        key,
        "Vazamento",
        sheet_name,
        ("l/(min.bar)", 0.0, 1000.0, 1.0),
    )
}

pub(super) const INSIDE: Fault = fault(
    INTERNAL_LEAK,
    "Vazamento interno",
    "Vazamento interno",
    &[rate(INTERNAL_LEAK_RATE, "Vazamento")],
);
const AT_1: Fault = fault(
    LEAK_1,
    "Fuga na via 1",
    "Fuga em A",
    &[rate(LEAK_1_RATE, "")],
);
const AT_2: Fault = fault(
    LEAK_2,
    "Fuga na via 2",
    "Fuga em B",
    &[rate(LEAK_2_RATE, "")],
);
pub(super) const DRY: Fault = fault(
    EXCESS_FRICTION,
    "Atrito excessivo",
    "Atrito excessivo",
    &[number(
        EXTRA_FRICTION,
        "Atrito",
        "Atrito",
        ("N.s/m", 0.0, 10_000_000.0, 10_000.0),
    )],
);
const FAULTS: &[Fault] = &[INSIDE, AT_1, AT_2, DRY];

pub(super) const fn external_torque(most: f64) -> Param {
    of_sheet(EXTERNAL_TORQUE, "Torque externo", ("N.m", -most, most, 0.0))
}
pub(super) const fn displacement((min, max): (f64, f64)) -> Param {
    of_sheet(
        DISPLACEMENT,
        "Deslocamento volumétrico",
        ("l", min, max, 0.1),
    )
}
pub(super) const fn friction((min, start): (f64, f64)) -> Param {
    of_sheet(FRICTION, "Atrito", ("N.m.s/rad", min, 100.0, start))
}
pub(super) const fn inertia((min, max, start): (f64, f64, f64)) -> Param {
    of_sheet(INERTIA, "Momento de inércia", ("kg.m2", min, max, start))
}
pub(super) const fn start_angle() -> Param {
    of_sheet(START_ANGLE, "Posição inicial", ("deg", 0.0, 360.0, 0.0))
}
pub(super) const fn max_angle() -> Param {
    of_sheet(
        MAX_ANGLE,
        "Ângulo máximo de rotação",
        ("deg", 1.0, 360.0, 180.0),
    )
}

const MOTOR: &[Param] = &[
    external_torque(1000.0),
    displacement((0.001, 5.0)),
    friction((0.001, 3.0)),
    inertia((0.0001, 10.0, 0.0001)),
];

const MOTOR_WITH_MID_EXHAUST: &[Param] = &[
    number(
        NOMINAL_PRESSURE,
        "Pressão nominal",
        "Pressão",
        ("MPa", 0.1, 2.0, 0.3),
    ),
    number(
        NOMINAL_SPEED,
        "Rotação nominal",
        "Rotação",
        ("1/min", 1.0, 10_000.0, 975.0),
    ),
    number(
        NOMINAL_TORQUE,
        "Torque nominal",
        "Torque",
        ("N.m", 0.01, 100.0, 0.62),
    ),
    number(
        IDLE_RATIO,
        "Rotação em vazio / rotação nominal",
        "Razão n₀ / n nominal",
        ("", 1.001, 10.0, 2.0),
    ),
    external_torque(100.0),
    pick(
        TORQUE_KIND,
        "O torque externo é",
        "Torque externo",
        &[(BRAKES, "Torque de frenagem"), ("drives", "Torque motor")],
    ),
    inertia((1e-6, 10.0, 0.002)),
    of_sheet(PULSES, "Pulsos por volta", ("", 0.0, 20.0, 1.0)),
];

const SEMI_ROTARY: &[Param] = &[
    start_angle(),
    max_angle(),
    displacement((0.01, 1000.0)),
    friction((0.01, 0.1)),
    inertia((1e-5, 1.0, 0.0001)),
    external_torque(1000.0),
];

const SEMI_ROTARY_WITH_LOAD: &[Param] = &[
    start_angle(),
    max_angle(),
    of_sheet(
        TORQUE_AT_6_BAR,
        "Torque a 6 bar",
        ("N.m", 0.01, 1000.0, 2.0),
    ),
    inertia((1e-5, 1.0, 0.0001)),
    friction((0.01, 0.1)),
    external_torque(1000.0),
    pick(
        AXIS,
        "Eixo de rotação",
        "Eixo de rotação",
        &[("horizontal", "Horizontal"), (VERTICAL, "Vertical")],
    ),
    pick(
        ARM,
        "Posição do braço ao iniciar o curso",
        "Posição",
        &[
            ("left", "Esquerda"),
            ("right", "Direita"),
            ("top", "Superior"),
            ("bottom", "Inferior"),
        ],
    ),
    of_sheet(MASS, "Massa em movimento", ("kg", 0.0, 10_000.0, 0.0)),
    of_sheet(
        ARM_LENGTH,
        "Distância ao eixo de rotação",
        ("mm", 1.0, 10_000.0, 10.0),
    ),
];

const MULTI_POSITION: &[Param] = &[
    bore(),
    rod_diameter(1.0),
    number(
        STROKE,
        "Curso total",
        "Curso total",
        ("mm", 1.0, 2000.0, 200.0),
    ),
    position(2000.0),
    // A ficha começa em 0, onde o ar em 1 não faria nada.
    of_sheet(
        MIDDLE_POSITION,
        "Posição intermediária",
        ("mm", 0.0, 1000.0, 100.0),
    ),
    of_sheet(
        EXTERNAL_FORCE,
        "Força externa",
        ("N", -10_000.0, 10_000.0, 0.0),
    ),
];

/// Os músculos, na ficha com o nome comercial de cada um.
pub const MUSCLES: &[(&str, &str)] = &[
    ("press_10", "Ø 10 mm, pontas prensadas"),
    ("press_20", "Ø 20 mm, pontas prensadas"),
    ("press_40", "Ø 40 mm, pontas prensadas"),
    ("screw_10", "Ø 10 mm, pontas roscadas"),
    ("screw_20", "Ø 20 mm, pontas roscadas"),
    ("screw_40", "Ø 40 mm, pontas roscadas"),
];

macro_rules! muscle {
    ($($cylinder:expr),* $(,)?) => {
        &[
            pick(MUSCLE_TYPE, "Tipo", "Tipo", MUSCLES),
            of_sheet(LENGTH, "Comprimento", ("mm", 40.0, 9000.0, 250.0)),
            $($cylinder,)*
            of_sheet(
                EXTERNAL_FORCE,
                "Força externa",
                ("N", -1_000_000.0, 1_000_000.0, 0.0),
            ),
            of_sheet(MASS, "Massa em movimento", ("kg", 0.0, 10_000.0, 0.0)),
            of_sheet(
                STATIC_FRICTION,
                "Coeficiente de atrito estático",
                ("", 0.0, 2.0, 0.0),
            ),
            of_sheet(
                KINETIC_FRICTION,
                "Coeficiente de atrito dinâmico",
                ("", 0.0, 2.0, 0.0),
            ),
            mounting_angle(),
        ]
    };
}

const MUSCLE: &[Param] = muscle!();
const MUSCLE_WITH_CYLINDERS: &[Param] = muscle!(
    bore(),
    rod_diameter(0.0),
    stroke(),
    position(5000.0),
    cushion_length(),
    cushion_opening(),
);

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
    part("PALC", &["FS096"], CONFIGURABLE, FAULTS),
    part("PAL1", &["FS097"], SPRING_RETURN, &[INSIDE, AT_1, DRY]),
    part("PALM", &["FS098"], SPRING_EXTEND, &[INSIDE, AT_2, DRY]),
    part("PAL2", &["FS099"], CUSHIONED, FAULTS),
    part("PAL2P", &["FS100"], CUSHIONED, FAULTS),
    part("PALG", &["FS101"], DOUBLE, FAULTS),
    part("PALGP", &["FS102"], DOUBLE, FAULTS),
    part("PALMP", &["FS103"], MULTI_POSITION, &[]),
    part("PALSM", &["FS104"], RODLESS, FAULTS),
    part("PALS", &["FS105"], RODLESS, FAULTS),
    part("PALSA", &["FS106"], CUSHIONED_RODLESS, FAULTS),
    part("PAR2", &["FS107"], MOTOR, &[]),
    part("PAR3", &["FS108"], MOTOR_WITH_MID_EXHAUST, &[]),
    part("PARO", &["FS109"], SEMI_ROTARY, &[]),
    part("PAROC", &["FS110"], SEMI_ROTARY_WITH_LOAD, &[]),
    part("PMUS1", &["FS111"], MUSCLE, &[]),
    part("PMUS2", &["FS112"], MUSCLE_WITH_CYLINDERS, &[]),
    part("PMUS3", &["FS113"], MUSCLE_WITH_CYLINDERS, &[]),
];
