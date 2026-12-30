//! As válvulas direcionais de ar: o caudal, os tempos, as forças e as áreas do carretel, e o que
//! nele se avaria.

use super::air::{number, NOMINAL_FLOW};
use super::{oil_valves, Fault, Kind, Param, PartParams};
use crate::symbols::pneu::valvula::{ConfigValvula, Meio};

/// A posição em que alguém segura a válvula: 0 é nenhuma, e contam-se da esquerda para a direita.
pub const HELD_POSITION: &str = "held_position";
/// Quanto demora a sair da posição de repouso, e a voltar a ela (s).
pub const SWITCH_TIME: &str = "switch_time";
pub const RETURN_TIME: &str = "return_time";
/// A tensão com que o solenoide atua (V), e a força com que o faz de cada lado (N).
pub const MIN_VOLTAGE: &str = "min_voltage";
pub const SOLENOID_FORCE: [&str; 2] = ["solenoid_force_left", "solenoid_force_right"];
/// A força da mão, da came e do íman de cada lado (N).
pub const CONTACT_FORCE: [&str; 2] = ["contact_force_left", "contact_force_right"];
pub const SPRING_FORCE: &str = "spring_force";
/// O atrito do carretel, e a força que abre a servopilotagem (N).
pub const MIN_FORCE: &str = "min_force";
pub const MIN_PILOT_FORCE: &str = "min_pilot_force";
/// As áreas de cada lado (cm²): a do carretel, que o ar da servopilotagem empurra, a da via de
/// pilotagem e a da mola pneumática.
pub const SPOOL_AREA: [&str; 2] = ["spool_area_left", "spool_area_right"];
pub const PILOT_AREA: [&str; 2] = ["pilot_area_left", "pilot_area_right"];
pub const AIR_SPRING_AREA: [&str; 2] = ["air_spring_area_left", "air_spring_area_right"];
pub const STUCK: &str = "stuck";
/// O ar que foge da via 1 para a 3, e quanto (l/min).
pub const LEAK: &str = "leak";
pub const LEAK_FLOW: &str = "leak_flow";
pub const PRESSURISED_CENTRE: &str = "pressurised_centre";
/// Numa de óleo de quatro vias, a segunda posição a contar da esquerda liga-as todas.
pub const SECOND_OPEN: &str = "second_open";
/// O comando da 3/2 que fica onde a deixam. É nosso: a ficha só lhe conhece um desenho.
pub const CONTROL: &str = "control";
pub const MUSHROOM: &str = "mushroom";

pub(super) const fn seconds(key: &'static str, name: &'static str, start: f64) -> Param {
    number(key, name, name, ("s", 1e-4, 10.0, start))
}

pub(super) const fn newtons(
    key: &'static str,
    name: &'static str,
    sheet_name: &'static str,
    start: f64,
) -> Param {
    number(key, name, sheet_name, ("N", 0.01, 100.0, start))
}

pub(super) const fn area(
    key: &'static str,
    name: &'static str,
    sheet_name: &'static str,
    start: f64,
) -> Param {
    number(key, name, sheet_name, ("cm2", 0.01, 100.0, start))
}

const fn flow(start: f64) -> Param {
    number(
        NOMINAL_FLOW,
        "Vazão nominal",
        "Vazão nominal normalizada",
        ("l/min", 0.1, 5000.0, start),
    )
}

pub(super) const VOLTAGE: Param = number(
    MIN_VOLTAGE,
    "Tensão mínima do solenoide",
    "Tensão mínima",
    ("V", 0.1, 300.0, 20.0),
);

/// Os ajustes de uma direcional, pela ordem da ficha.
pub(super) const VALVE: [Param; 18] = [
    number(
        HELD_POSITION,
        "Posição mantida à força (0 = nenhuma)",
        "Posição desejada",
        ("", 0.0, 4.0, 0.0),
    ),
    flow(60.0),
    seconds(SWITCH_TIME, "Tempo de posicionamento", 0.02),
    seconds(RETURN_TIME, "Tempo de retorno", 0.03),
    VOLTAGE,
    newtons(
        SOLENOID_FORCE[0],
        "Força do solenoide esquerdo",
        "Comando elétrico esquerdo em U_min",
        70.0,
    ),
    newtons(
        SOLENOID_FORCE[1],
        "Força do solenoide direito",
        "Comando elétrico direito em U_min",
        70.0,
    ),
    newtons(
        CONTACT_FORCE[0],
        "Força manual ou mecânica à esquerda",
        "Acionamento mecânico à esquerda",
        100.0,
    ),
    newtons(
        CONTACT_FORCE[1],
        "Força manual ou mecânica à direita",
        "Acionamento mecânico à direita",
        100.0,
    ),
    newtons(SPRING_FORCE, "Força da mola", "Força física da mola", 20.0),
    newtons(
        MIN_FORCE,
        "Força mínima para mover o carretel",
        "Força mínima",
        15.0,
    ),
    newtons(
        MIN_PILOT_FORCE,
        "Força mínima de pilotagem",
        "Força mínima de pilotagem",
        15.0,
    ),
    area(
        SPOOL_AREA[0],
        "Área do carretel à esquerda",
        "Esquerda",
        1.0,
    ),
    area(SPOOL_AREA[1], "Área do carretel à direita", "Direita", 1.0),
    area(
        PILOT_AREA[0],
        "Área de pilotagem à esquerda",
        "Pilotagem à esquerda",
        1.3,
    ),
    area(
        PILOT_AREA[1],
        "Área de pilotagem à direita",
        "Pilotagem à direita",
        1.3,
    ),
    area(
        AIR_SPRING_AREA[0],
        "Área da mola pneumática à esquerda",
        "Mola pneumática à esquerda",
        0.5,
    ),
    area(
        AIR_SPRING_AREA[1],
        "Área da mola pneumática à direita",
        "Mola pneumática à direita",
        0.5,
    ),
];

const LEVER_OR_MUSHROOM: Param = Param {
    key: CONTROL,
    name: "Comando manual",
    sheet_name: "",
    kind: Kind::Choice {
        options: &[("lever", "Alavanca"), (MUSHROOM, "Cogumelo")],
        start: 0,
    },
};

/// Os da seletora, com a escolha do comando no fim.
const SELECTOR: [Param; 19] = {
    let mut all = [LEVER_OR_MUSHROOM; 19];
    let mut i = 0;
    while i < VALVE.len() {
        all[i] = VALVE[i];
        i += 1;
    }
    all
};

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

pub(super) const JAMMED: Fault =
    fault(STUCK, "Carretel travado", "Êmbolo ou carretel travado", &[]);

pub(super) const ONLY_JAMMED: &[Fault] = &[JAMMED];

const THREE_WAYS: &[Fault] = &[
    JAMMED,
    fault(
        LEAK,
        "Fuga entre as vias 1 e 3",
        "Fuga entre as vias 1 e 3",
        &[number(
            LEAK_FLOW,
            "Vazão da fuga",
            "Vazão nominal normalizada",
            ("l/min", 0.0, 5000.0, 1000.0),
        )],
    ),
];

const FIVE_WAYS: &[Fault] = &[
    JAMMED,
    fault(
        PRESSURISED_CENTRE,
        "Pressão indevida nas duas saídas",
        "Centro pressurizado indevidamente",
        &[],
    ),
];

const fn valve(
    part: &'static str,
    sheets: &'static [&'static str],
    faults: &'static [Fault],
) -> PartParams {
    PartParams {
        part,
        sheets,
        params: &VALVE,
        faults,
    }
}

pub(super) const PARTS: &[PartParams] = &[
    valve(
        "VALV:M=AR;V=2;C=1-2/X;I=1;E=EL:SOL;D=MOLA;Q=360",
        &["FS021"],
        ONLY_JAMMED,
    ),
    valve(
        "VALV:M=AR;V=3;C=1-2/2-3;I=1;E=EL:SOL;D=MOLA;Q=360",
        &["FS022"],
        THREE_WAYS,
    ),
    valve(
        "VALV:M=AR;V=4;C=1-4.2-3/1-2.4-3;I=1;E=EL:SOL;D=MOLA;Q=360",
        &["FS023"],
        ONLY_JAMMED,
    ),
    valve(
        "VALV:M=AR;V=5;C=1-4.2-3/1-2.4-5;I=1;E=EL:SOL;D=MOLA;Q=360",
        &["FS024"],
        FIVE_WAYS,
    ),
    // A mesma ficha, com três posições.
    valve(
        "VALV:M=AR;V=5;C=1-4.2-3/X/1-2.4-5;I=1;E=MOLA+EL:SOL;D=MOLA+EL:SOL;Q=360",
        &["FS024"],
        FIVE_WAYS,
    ),
    valve(
        "VALV:M=AR;V=6;C=1-2.3-4.5-6/1-4.3-2.5-6;I=1;E=EL:SOL;D=MOLA;Q=360",
        &["FS025"],
        ONLY_JAMMED,
    ),
    valve(
        "VALV:M=AR;V=8;C=1-2.3-4.5-6.7-8/1-4.3-2.5-8.7-6;I=1;E=EL:SOL;D=MOLA;Q=360",
        &["FS026"],
        ONLY_JAMMED,
    ),
    valve("PVWM3", &["FS027"], THREE_WAYS),
    valve("PSG1", &["FS027"], THREE_WAYS),
    valve("PVWM4", &["FS028"], THREE_WAYS),
    valve("PVWM5", &["FS029"], THREE_WAYS),
    valve("PVWM7", &["FS030"], THREE_WAYS),
    valve("PSGM", &["FS031"], THREE_WAYS),
    valve("PVWM1", &["FS032"], THREE_WAYS),
    valve("PVWM2", &["FS033"], THREE_WAYS),
    PartParams {
        part: "PVWM9",
        sheets: &["FS034"],
        params: &SELECTOR,
        faults: THREE_WAYS,
    },
    valve("PVWM8", &["FS035"], FIVE_WAYS),
    valve("PVWE1", &["FS036"], THREE_WAYS),
    valve("PVWE2", &["FS037"], THREE_WAYS),
    valve("PVWE4", &["FS038"], FIVE_WAYS),
    valve("PVWE3", &["FS039"], FIVE_WAYS),
    valve("PVWE5", &["FS040"], FIVE_WAYS),
    // A mesma ficha, com outros centros.
    valve("PVWE5E", &["FS040"], FIVE_WAYS),
    valve("PVWE5P", &["FS040"], FIVE_WAYS),
    PartParams {
        part: "PVWEI",
        sheets: &["FS041"],
        params: &[
            flow(550.0),
            VOLTAGE,
            seconds(SWITCH_TIME, "Tempo de posicionamento", 0.012),
            seconds(RETURN_TIME, "Tempo de retorno", 0.038),
        ],
        faults: &[],
    },
    valve("PVWP1", &["FS042"], THREE_WAYS),
    valve("PVWP2", &["FS043"], THREE_WAYS),
    valve("PVWP3", &["FS044"], FIVE_WAYS),
    valve("PVWP4", &["FS045"], FIVE_WAYS),
    valve("PVWP5", &["FS046"], FIVE_WAYS),
    PartParams {
        part: "AAMP",
        sheets: &["FS047"],
        params: &[flow(60.0)],
        faults: &[],
    },
];

/// A peça da biblioteca que tem os ajustes desta válvula configurável: a que tem as mesmas vias.
/// `None` se não for uma válvula destas.
pub(super) fn library_part(class: &str) -> Option<&'static PartParams> {
    let cfg = ConfigValvula::de_codigo(class)?;
    let (medium, parts) = match cfg.meio {
        Meio::Ar => ("AR", PARTS),
        Meio::Oleo => ("OL", oil_valves::PARTS),
    };
    let ways = format!("VALV:M={medium};V={};", cfg.vias);
    parts.iter().find(|p| p.part.starts_with(&ways))
}
