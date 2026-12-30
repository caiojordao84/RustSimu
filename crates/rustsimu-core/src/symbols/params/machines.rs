//! As máquinas de contínua e universais, e a bancada em que se ensaiam: a placa de cada uma, a
//! carga do veio e a inércia.

use super::air::number;
use super::semiconductors::{choice, ours, sheet};
use super::{Kind, Param, PartParams};

/// De que dados se tira o motor de ímanes: a placa toda, ou só a rotação em vazio.
pub const MODEL: &str = "model";
pub const BY_PLATE: &str = "plate";
pub const BY_NO_LOAD: &str = "no_load";
pub const NO_LOAD_RPM: &str = "no_load_rpm";

/// Em que ligação ou com que corrente se mediu a placa.
pub const DATA: &str = "data";
pub const AC: &str = "ac";
pub const DC: &str = "dc";
pub const SHUNT: &str = "shunt";
pub const SERIES: &str = "series";

pub const KILOWATTS: &str = "plate_kw";
pub const RPM: &str = "plate_rpm";
pub const VOLTS: &str = "plate_volts";
pub const AMPS: &str = "plate_amps";
pub const HZ: &str = "plate_hz";
pub const HENRIES: &str = "henries";
pub const FIELD_VOLTS: &str = "field_volts";
pub const FIELD_AMPS: &str = "field_amps";
pub const FIELD_HENRIES: &str = "field_henries";
/// Quanto a tensão alternada é maior do que a contínua, com o mesmo binário e a mesma rotação.
pub const AC_OVER_DC: &str = "ac_over_dc";
/// Quanto a rotação em vazio é maior do que a nominal.
pub const NO_LOAD_RATIO: &str = "no_load_ratio";
pub const DIRECTION: &str = "direction";
pub const LEFT: &str = "left";
pub const EXTERNAL_TORQUE: &str = "external_torque";
pub const INERTIA: &str = "inertia";

/// O que a bancada mantém no veio.
pub const CONTROL: &str = "control";
pub const BRAKE: &str = "brake";
pub const DRIVE: &str = "drive";
pub const SPEED: &str = "speed";
pub const TORQUE: &str = "torque";
pub const BENCH_RPM: &str = "rpm";
pub const MOST_TORQUE: &str = "most_torque";

const fn pick(
    key: &'static str,
    name: &'static str,
    options: &'static [(&'static str, &'static str)],
) -> Param {
    Param {
        key,
        name,
        sheet_name: name,
        kind: Kind::Choice { options, start: 0 },
    }
}
const fn kilowatts(start: f64) -> Param {
    number(
        KILOWATTS,
        "Potência nominal",
        "Potência",
        ("kW", 0.001, 1000., start),
    )
}
const fn rpm(start: f64) -> Param {
    number(
        RPM,
        "Rotação nominal",
        "Rotação",
        ("1/min", 1., 30_000., start),
    )
}
const fn volts(start: f64) -> Param {
    number(VOLTS, "Tensão nominal", "Tensão", ("V", 1., 10_000., start))
}
const fn amps(least: f64, start: f64) -> Param {
    number(
        AMPS,
        "Corrente nominal",
        "Corrente",
        ("A", least, 100., start),
    )
}
const fn armature(least: f64, start: f64) -> Param {
    let range = ("H", least, 10., start);
    number(HENRIES, "Indutância da armadura", "Indutância", range)
}
const FIELD: [Param; 2] = [
    number(
        FIELD_VOLTS,
        "Tensão do campo",
        "Tensão",
        ("V", 1., 10_000., 220.),
    ),
    number(
        FIELD_AMPS,
        "Corrente do campo",
        "Corrente",
        ("A", 0.01, 100., 0.3),
    ),
];
const fn field_henries(start: f64) -> Param {
    let range = ("H", 1e-6, 10., start);
    number(FIELD_HENRIES, "Indutância do campo", "Indutância", range)
}
const fn no_load(start: f64) -> Param {
    sheet(
        NO_LOAD_RATIO,
        "Razão n₀ / n nominal",
        ("", 1.001, 100., start),
    )
}
const TURNS: Param = pick(
    DIRECTION,
    "Sentido de giro",
    &[("right", "Direita"), (LEFT, "Esquerda")],
);
const EXTERNAL: Param = sheet(EXTERNAL_TORQUE, "Torque externo", ("N.m", 0., 100., 0.));
/// A ficha não a tem, e sem ela o motor chegava à rotação de repente.
const ROTOR: Param = ours(INERTIA, "Momento de inércia", ("kg.m2", 1e-6, 100., 0.001));

const MAGNET: &[Param] = &[
    choice(
        MODEL,
        "Cálculo",
        &[
            (BY_PLATE, "Pela placa toda"),
            (BY_NO_LOAD, "Pela rotação em vazio (24 V)"),
        ],
        0,
    ),
    kilowatts(0.3),
    rpm(2000.),
    volts(220.),
    amps(0.01, 1.8),
    armature(0., 0.01),
    no_load(1.1),
    TURNS,
    EXTERNAL,
    sheet(
        NO_LOAD_RPM,
        "Rotação em vazio",
        ("1/min", 10., 20_000., 75.),
    ),
    ROTOR,
];

const SEPARATE: &[Param] = &[
    pick(
        DATA,
        "Dados característicos",
        &[(SHUNT, "Máquina em derivação"), (SERIES, "Máquina série")],
    ),
    kilowatts(0.3),
    rpm(2000.),
    volts(220.),
    amps(0.1, 1.8),
    armature(1e-6, 0.01),
    FIELD[0],
    FIELD[1],
    field_henries(0.01),
    no_load(1.1),
    EXTERNAL,
    ROTOR,
];

const IN_SERIES: &[Param] = &[
    kilowatts(0.3),
    rpm(2000.),
    volts(220.),
    amps(0.01, 1.9),
    no_load(1.7),
    TURNS,
    EXTERNAL,
    armature(1e-6, 0.001),
    field_henries(0.001),
    ROTOR,
];

const IN_SHUNT: &[Param] = &[
    kilowatts(0.3),
    rpm(2000.),
    volts(220.),
    amps(0.1, 1.8),
    armature(1e-6, 0.01),
    FIELD[0],
    FIELD[1],
    field_henries(0.01),
    no_load(1.1),
    TURNS,
    EXTERNAL,
    ROTOR,
];

const UNIVERSAL_DATA: Param = pick(DATA, "Dados característicos", &[(AC, "CA"), (DC, "CC")]);
const UNIVERSAL_AMPS: Param = number(
    AMPS,
    "Corrente nominal",
    "Corrente eficaz",
    ("A", 0.01, 100., 3.),
);
const UNIVERSAL_HZ: Param = number(
    HZ,
    "Frequência nominal",
    "Frequência",
    ("Hz", 30., 100., 50.),
);
const UNIVERSAL_RATIO: Param = sheet(AC_OVER_DC, "Razão U nominal CA / CC", ("", 1., 10., 1.643));

const UNIVERSAL: &[Param] = &[
    UNIVERSAL_DATA,
    kilowatts(0.2),
    rpm(3000.),
    volts(230.),
    UNIVERSAL_AMPS,
    UNIVERSAL_HZ,
    UNIVERSAL_RATIO,
    no_load(1.5),
    TURNS,
    EXTERNAL,
    ROTOR,
];

const UNIVERSAL_SEPARATE: &[Param] = &[
    UNIVERSAL_DATA,
    kilowatts(0.2),
    rpm(3000.),
    volts(230.),
    UNIVERSAL_AMPS,
    UNIVERSAL_HZ,
    UNIVERSAL_RATIO,
    no_load(1.5),
    EXTERNAL,
    ROTOR,
];

const BENCH: &[Param] = &[
    pick(
        CONTROL,
        "Variável controlada",
        &[
            (BRAKE, "Torque de frenagem"),
            (DRIVE, "Torque motor"),
            (SPEED, "Rotação"),
        ],
    ),
    sheet(TORQUE, "Torque", ("N.m", -100., 100., 0.)),
    sheet(BENCH_RPM, "Rotação", ("1/min", -30_000., 30_000., 0.)),
    sheet(MOST_TORQUE, "Torque máximo", ("N.m", 0.1, 100., 100.)),
    sheet(INERTIA, "Momento de inércia", ("kg.m2", 1e-6, 10., 1e-4)),
];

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
    part("1006", &["FS346", "FS417"], MAGNET),
    part("1007", &["FS347"], SEPARATE),
    part("1013", &["FS344"], UNIVERSAL),
    part("1014", &["FS345"], UNIVERSAL_SEPARATE),
    part("1015", &["FS348"], IN_SERIES),
    part("1016", &["FS349"], IN_SHUNT),
    part("1017", &["FS350"], BENCH),
];
