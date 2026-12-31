//! Os sensores analógicos e a válvula proporcional: a parte do ar e a elétrica, juntas pela etiqueta.

use super::{seed, Conceito, Dominio};

pub(super) const SENSORES: &[Conceito] = &[
    seed(
        "PressSenseProp",
        "PressSenseProp",
        "pneu.sensor.pressure.analog",
        Dominio::Pneumatic,
        &["1"],
        "B",
        true,
        "Sensor de pressão analógico",
    ),
    seed(
        "ESenseProp",
        "ESenseProp",
        "el.sensor.pressure.analog",
        Dominio::ElectricCommand,
        &["24V", "0V", "out"],
        "-B",
        true,
        "Sensor de pressão analógico (parte elétrica)",
    ),
    seed(
        "DispEncProp",
        "DispEncProp",
        "el.sensor.displacement",
        Dominio::ElectricCommand,
        &["24V", "0V", "out"],
        "-B",
        true,
        "Encoder de deslocamento",
    ),
    seed(
        "VSolProp",
        "VSolProp",
        "el.proportional.positioned",
        Dominio::ElectricCommand,
        &["24V", "0V", "w"],
        "-Y",
        true,
        "Solenoide proporcional com regulação de posição",
    ),
    seed(
        "PropValve",
        "PropValve",
        "pneu.valve.proportional.5_3",
        Dominio::Pneumatic,
        &["4", "2", "5", "1", "3"],
        "V",
        true,
        "Válvula proporcional 5/3 vias",
    ),
];
