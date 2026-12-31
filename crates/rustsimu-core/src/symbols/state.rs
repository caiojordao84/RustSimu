//! O que o estado da simulação muda no desenho: lâminas, núcleos, losangos e triângulos cheios.

use super::symbol_of;
use crate::model::symbol::SymbolDef;
use crate::model::SchematicItem;

/// Peças com o traço fino da revisão em HTML (proposta A): motores, alimentações, fusíveis, disjuntores,
/// contactores, interruptores, contactos auxiliares, potência e acionamentos, relés eletrónicos, detetores, bobinas,
/// temporizadores, lâmpadas, sinais sonoros, botões, comandos, bornes e réguas.
pub fn fine_line(tipo: i32) -> bool {
    matches!(tipo, 1050..=1052 | 1080..=1083 | 1085 | 1112 | 1114..=1117 | 1119 | 1120 | 1091..=1097 | 1099..=1101 | 1103..=1108 | 1110 | 1111 | 2009 | 3000..=3037 | 4011 | 4012 | 4015..=4017)
        || state_in_drawing(tipo)
}

/// Peças da proposta A cujo desenho mostra o estado (a lâmina muda de lugar, o elo abre, o
/// semicondutor que conduz fica cheio, a seta do motor gira): na simulação ficam com a sua cor, sem o vermelho de peça acionada.
pub fn state_in_drawing(tipo: i32) -> bool {
    matches!(
        tipo,
        1000..=1018
            | 1053..=1063
            | 1065..=1067
            | 1070..=1076
            | 1086..=1090
            | 1098 | 1102 | 1109
            | 1084 | 1113 | 1118 | 1121..=1160
            | 2000..=2008
            | 3016 | 3023 | 3030
            | 5000..=5009
            | 6000..=6014
            | 7000..=7015
            | 8000..=8023
            | 8030..=8034
            | 9000..=9016
            | 9040..=9045
    ) || detector_in_drawing(tipo)
}

/// A peça mostra o estado no desenho: as nossas, e as de uma biblioteca com um segundo desenho.
pub fn shows_state(item: &SchematicItem) -> bool {
    match symbol_of(item).and_then(SymbolDef::drawing) {
        Some(drawing) => drawing.idle != drawing.active,
        None => state_in_drawing(item.tipo),
    }
}

/// Se uma peça de biblioteca se mostra com o desenho acionado. `active` é o estado como a folha ou
/// a exportação o entendem; o resto são as peças que se acionam de outra maneira.
pub(super) fn shown_active(
    item: &SchematicItem,
    state: &crate::model::ItemSimState,
    active: bool,
) -> bool {
    match item.tipo {
        // O sinaleiro intermitente apaga-se a cada meio período.
        9009 => active && state.timer_phase == 0,
        8020 | 8021 => crate::symbols::config::selector_position(state) != 0,
        t if crate::symbols::config::turns(t) => state.motor_dir != 0,
        t if crate::symbols::config::fused_poles(t) > 0
            && !crate::symbols::config::is_fuse_switch(t) =>
        {
            crate::symbols::config::blown_poles(t, state) != 0
        }
        t if detector_in_drawing(t) => detector_detected(item, state),
        _ => active,
    }
}

/// Peça da proposta A que acende: a luz leva a cor escolhida nas propriedades.
pub(crate) fn is_pilot_lamp(tipo: i32) -> bool {
    matches!(tipo, 9008 | 9009)
}

/// Bobina normal passada a retenção nas propriedades: leva a faixa da biestável.
pub(crate) fn latching_coil(item: &SchematicItem) -> bool {
    use crate::symbols::config::CoilPattern;
    item.tipo == 9000 && CoilPattern::from_item(item) == CoilPattern::Latching
}

/// Tipo cujo desenho a peça usa: um temporizador passado a cíclico é um intermitente.
pub(crate) fn coil_drawn_as(item: &SchematicItem) -> i32 {
    use crate::symbols::config::CoilPattern;
    if item.tipo == 9004 && CoilPattern::from_item(item) == CoilPattern::Cyclic {
        9007
    } else {
        item.tipo
    }
}

/// O detetor mostra que detetou (o emissor 7551, que emite). Sem alimentação, um detetor de três
/// fios fica em repouso, mesmo com o objeto à frente.
pub(crate) fn detector_detected(item: &SchematicItem, state: &crate::model::ItemSimState) -> bool {
    match item.tipo {
        7551 => state.active,
        _ => {
            state.sensor_triggered
                && (crate::symbols::config::is_detector_two_wire(item)
                    || state.potential.is_energized())
        }
    }
}

/// Detetores da proposta A. O pressostato/vacuostato 7576 e 7588 tem desenho próprio.
pub(crate) fn detector_in_drawing(tipo: i32) -> bool {
    matches!(
        tipo,
        7500 | 7506
            | 7512
            | 7520
            | 7526
            | 7532
            | 7550
            | 7551
            | 7553
            | 7559
            | 7570
            | 7577
            | 7582
            | 7594
            | 7600
    )
}

/// Semicondutores a conduzir, quando não são os do desenho de repouso nem os do acionado: um bit por
/// triângulo, pela ordem do ficheiro.
pub(super) fn conducting_mask(tipo: i32, state: &crate::model::ItemSimState) -> Option<u16> {
    let field_only = state.drive_level_tenths == 0 && state.potential.is_energized();
    match tipo {
        // Ponte da armadura e díodo do campo, que tem tensão mesmo com o motor parado.
        1057 | 1059 if field_only => Some(0b10),
        // Ponte de avanço, ponte de recuo e díodo do campo.
        1058 | 1060 if field_only => Some(0b100),
        1058 | 1060 if state.drive_level_tenths < 0 => Some(0b110),
        // Fases A, B, C e D.
        1065 if state.active => Some(1 << (state.stepper_phase % 4)),
        // Bobina A (um triângulo por sentido) e bobina B.
        1066 | 1067 if state.active => {
            Some([0b1, 0b100, 0b10, 0b1000][state.stepper_phase as usize % 4])
        }
        // LED de avanço, LED de recuo e os seis tiristores. Com as duas ordens, a saída bloqueia.
        1073 if state.fault => Some(0b11),
        1073 if state.active && state.motor_dir < 0 => Some(0b1111_1110),
        _ => None,
    }
}

/// O desenho de um semicondutor, de um sensor, de uma lâmpada de dois filamentos ou de um multímetro: o ficheiro do tipo dele, com os triângulos que conduzem cheios ou
/// com a cor e o brilho de cada LED. `None` nas outras peças e nas que têm um só desenho.
pub(super) fn semiconductor(
    item: &SchematicItem,
    running: bool,
    state: &crate::model::ItemSimState,
) -> Option<String> {
    use crate::symbols::params::{choice, is_on, semiconductors as keys};
    use crate::symbols::svg_symbol::{CONDUCTING, LIGHTS, PROPORTIONAL, RULER, SENSING};
    let files = crate::symbols::canonical::drawings_of(item.tipo);
    let glow = if running { state.glow } else { [0; 2] };
    let lit = usize::from(glow[0] > 0) + 2 * usize::from(glow[1] > 0);
    let filled = |file: usize, mask: u16| {
        let file = files.get(file)?;
        Some(match lit {
            0 => file.clone(),
            _ => format!("{file}{CONDUCTING}{mask}"),
        })
    };
    match item.tipo {
        3016 => match choice(item, keys::DIODE_KIND)? {
            keys::SCHOTTKY => filled(2, 0b1),
            keys::TVS => filled(3, 0b1),
            // Num dos dois passa em sentido direto; no outro, em rutura.
            keys::TVS_BOTH => filled(4, 0b11),
            _ => files.get(lit).cloned(),
        },
        // O primeiro triângulo é a seta do emissor, sempre cheia.
        1085 if is_on(item, "diode") => filled(1, 0b10),
        1085 => files.first().cloned(),
        1086 | 1090 | 1098 | 1102 | 1109 | 1123 => files.get(lit).cloned(),
        // O seletor do multímetro vê-se também com a simulação parada.
        1084 => files.get(dial(item)).cloned(),
        1124..=1134 => {
            let shown = crate::symbols::sensors::Shown::unpack(state.timer_elapsed_ms);
            let look = if running { shown.look() } else { 0 };
            Some(format!("{}{SENSING}{look}", files.first()?))
        }
        tipo if crate::symbols::control::is_one(tipo) => {
            let look = if running { state.timer_elapsed_ms } else { 0 };
            Some(format!("{}{RULER}{look}", files.first()?))
        }
        tipo if crate::symbols::proportional::is_one(tipo) => {
            let look = if running { state.timer_elapsed_ms } else { 0 };
            Some(format!("{}{PROPORTIONAL}{tipo}:{look}", files.first()?))
        }
        1087..=1089 => {
            let mut key = format!("{}{LIGHTS}", files.get(lit)?);
            for (channel, glow) in glow.iter().enumerate() {
                let Some(colour) = choice(item, keys::LIGHTS[channel]) else {
                    break;
                };
                let [r, g, b] = keys::light_of(colour);
                key.push_str(&format!("{r:02x}{g:02x}{b:02x}{glow}"));
            }
            Some(key)
        }
        _ => None,
    }
}

/// O desenho de cada posição do seletor de um multímetro.
fn dial(item: &SchematicItem) -> usize {
    use crate::symbols::params::{choice, instruments as keys};
    match choice(item, keys::DIAL) {
        Some(keys::DC_VOLTS) => 1,
        Some(keys::AC_VOLTS) => 2,
        Some(keys::OHMS) => 3,
        Some(keys::DIODE | keys::CONTINUITY) => 4,
        Some(keys::FARADS) => 5,
        Some(keys::MILLIAMPS) => 6,
        Some(keys::AMPS) => 7,
        _ => 0,
    }
}

/// Índice da primeira via de ar das peças nativas que juntam bornes elétricos e vias de ar: os
/// atuadores com eletroválvula embutida e os vacuostatos. As vias têm o nome da norma.
pub fn first_fluid_port(tipo: i32) -> Option<usize> {
    match tipo {
        7576 | 7588 => Some(3),
        _ => crate::symbols::pneu::atuadores::bornes_eletricos(tipo),
    }
}
