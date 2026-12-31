//! O que se pede a cada proporcional: o amplificador com a TAG dela, a tensão da reguladora de ar, as
//! alavancas e os pilotos.

use crate::base::tables::HashMap;

use fluidos::motor::{Dispositivo, MotorFluidos};
use fluidos::oleo::{PassagemOleo, PecaOleo};

use super::{follows, unit_kpa, SECTION};
use crate::model::{Drive, ItemSimState, SchematicItem, SimState};
use crate::sim::fluids::commands::Commands;
use crate::sim::fluids::links::{drive_of, Drives};
use crate::sim::fluids::motor::ports_of;
use crate::sim::fluids::pair_of_openings;
use crate::symbols::params::actuators::DISPLACEMENT;
use crate::symbols::params::proportional as p;
use crate::symbols::params::{self};
use crate::symbols::pneu::proporcionais as c;

/// A pressão a que um piloto de um bloco começa a mover o carretel, e a que o leva ao fim (kPa).
const PILOT_KPA: [f64; 2] = [500.0, 2500.0];
/// A tensão a meio da gama de uma válvula de ar, que a deixa ao centro (V).
const CENTRE: f64 = 5.0;
const FULL: f64 = 10.0;
/// O que o cursor de uma alavanca de um bloco soma, para guardar as duas sem sinal.
const FROM: f64 = 100.0;

/// Onde está a alavanca de uma 6/3, de −1 a 1.
pub fn lever_of(item: &SchematicItem, state: &ItemSimState) -> f64 {
    let percent = match state.drive_setpoint_custom {
        true => f64::from(state.drive_setpoint_tenths) / 10.0,
        false => params::number(item, p::LEVER).unwrap_or(0.0),
    };
    (percent / 100.0).clamp(-1.0, 1.0)
}

/// Onde estão as duas de um bloco (%). Começam ao centro.
pub fn levers_of(state: &ItemSimState) -> [f64; 2] {
    match state.drive_setpoint_custom {
        true => pair_of_openings(state.drive_setpoint_tenths).map(|kept| f64::from(kept) - FROM),
        false => [0.0; 2],
    }
}

/// Para onde vão os carretéis de um bloco, de −1 a 1: a alavanca de cada um e os dois pilotos.
pub(super) fn sections(state: &ItemSimState, pilot: impl Fn(&str) -> f64) -> [f64; 2] {
    let levers = levers_of(state);
    [0, 1].map(|k| {
        let pushed = |side: usize| {
            let [from, to] = PILOT_KPA;
            let kpa = pilot(&format!("X{}{side}", k + 1));
            ((kpa - from) / (to - from)).clamp(0.0, 1.0)
        };
        (levers[k] / 100.0 + pushed(1) - pushed(2)).clamp(-1.0, 1.0)
    })
}

/// O pedido a uma válvula com carretel, de −1 a 1. Sem ele, a mola tem-na ao centro.
fn position(class: &str, asked: Option<Drive>) -> f64 {
    match (class, asked) {
        (c::VALVULA_5_3, Some(Drive::Position { volts, reach })) => {
            ((volts - CENTRE) / (FULL - CENTRE)).clamp(-reach, reach)
        }
        (c::RAPIDA_4_3, Some(Drive::Position { volts, reach })) => {
            (volts / FULL).clamp(-reach, reach)
        }
        (c::FECHADA_4_3 | c::FLUTUANTE_4_3, Some(Drive::Pair([left, right]))) => left - right,
        (c::ESTRANGULADORA, Some(Drive::Current(part))) => part,
        _ => 0.0,
    }
}

/// A corrente numa peça de um só solenoide, em parte da máxima.
pub(in crate::sim::fluids) fn part_asked(
    item: &SchematicItem,
    from: Drives<'_>,
    class: &str,
) -> f64 {
    match drive_of(item, class, from) {
        Some(Drive::Current(part)) => part,
        _ => 0.0,
    }
}

/// O que uma bomba dá com esta parte da corrente (l/min).
pub(super) fn delivery(item: &SchematicItem, part: f64) -> f64 {
    let n = |key: &'static str| params::number(item, key).unwrap_or(0.0);
    let between = |[least, most]: [&'static str; 2]| n(least) + (n(most) - n(least)) * part;
    let (turns, ratio) = match params::choice(item, p::PUMP_MODE) {
        Some(p::BY_SPEED) => (between(p::SPEED), n(p::PART[1])),
        _ => (n(p::SPEED[1]), between(p::PART)),
    };
    (n(DISPLACEMENT) / 1000.0 * turns * ratio).max(0.0)
}

/// A pressão que esta parte da corrente pede (kPa).
pub(super) fn pressure(item: &SchematicItem, class: &str, part: f64) -> f64 {
    let n = |key| params::number(item, key).unwrap_or(0.0);
    let from = params::number(item, p::LEAST_CURRENT).unwrap_or(0.0) / 100.0;
    let along = match from < 1.0 {
        true => ((part - from) / (1.0 - from)).clamp(0.0, 1.0),
        false => 0.0,
    };
    let [least, most] = p::SET.map(n);
    (least + (most - least) * along) * unit_kpa(class)
}

/// A que a tensão no sinal de uma reguladora de ar pede (kPa).
fn by_volts(item: &SchematicItem, volts: f64) -> f64 {
    let n = |key| params::number(item, key).unwrap_or(0.0);
    let [from, to] = p::SIGNAL.map(n);
    let along = match to > from {
        true => ((volts - from) / (to - from)).clamp(0.0, 1.0),
        false => f64::from(u8::from(volts >= to)),
    };
    let [least, most] = p::SET.map(n);
    (least + (most - least) * along) * unit_kpa(c::REGULADORA_DE_AR)
}

/// A tensão contínua de um nó em relação ao 0 V da folha.
fn volts_at(sim: &SimState, node: Option<&u32>) -> f64 {
    let read = node.and_then(|&node| *sim.electric.nodes.get(node as usize)?);
    read.filter(|(frame, _)| *frame == 0)
        .map_or(0.0, |(_, level)| level.dc)
}

/// Leva ao cálculo o que se pede agora.
pub(in crate::sim::fluids) fn apply_commands(
    from: &Commands<'_>,
    (idx, item): (usize, &SchematicItem),
    class: &str,
    m: &mut MotorFluidos,
) {
    if !c::e_proporcional(class) {
        return;
    }
    let id = item.id as u32;
    let state = from.sim.get(item.id);
    let sources = [Some(&from.sim.drives), from.ext.map(|other| &other.drives)];
    let asked = drive_of(item, class, sources);
    for spool in m.carreteis_continuos_mut(id) {
        spool.pedido = position(class, asked);
    }
    if class == c::REGULADORA_DE_AR {
        let ports = ports_of(from.network, idx, item);
        let kpa = by_volts(item, volts_at(from.sim, ports.get(c::SINAL)));
        for device in m.dispositivos.iter_mut().filter(|d| d.id() == id) {
            if let Dispositivo::Regulador { ajuste_kpa, .. } = device {
                *ajuste_kpa = kpa.round() as u32;
            }
        }
        return;
    }
    let part = match asked {
        Some(Drive::Current(part)) => part,
        _ => 0.0,
    };
    let openings = match class {
        c::BLOCO => {
            let ports: HashMap<String, u32> = ports_of(from.network, idx, item);
            let kpa = |name: &str| ports.get(name).map_or(0.0, |&node| m.oleo_kpa(node));
            sections(&state, kpa).to_vec()
        }
        c::DE_ALAVANCA => vec![lever_of(item, &state)],
        _ => Vec::new(),
    };
    for piece in m.oleo.iter_mut().filter(|piece| piece.id() == id) {
        match piece {
            PecaOleo::Bomba { lpm, .. } => *lpm = delivery(item, part),
            PecaOleo::Passagens { passagens, .. } => {
                let set = pressure(item, class, part);
                for (way, sign) in passagens.iter_mut().zip(follows(class)) {
                    if let Some(by) = &mut way.comando {
                        by.limiar_kpa += sign * set;
                    }
                }
                if class == c::BLOCO {
                    for (k, _) in (openings.iter().enumerate()).filter(|(_, at)| **at < 0.0) {
                        compensate_b(&mut passagens[k * SECTION..]);
                    }
                }
                let mut k = 0;
                passagens.retain_mut(|way| {
                    k += 1;
                    let open = opening(class, k - 1, &openings);
                    // A resistência de uma abertura cresce com o quadrado do que falta abrir.
                    way.resistencia /= open * open;
                    open > 0.0
                });
            }
            _ => {}
        }
    }
}

/// Passa o compensador de uma secção a medir a carga em B.
fn compensate_b(section: &mut [PassagemOleo]) {
    let to = section[4].para;
    if let Some([_, load]) = (section[0].comando.as_mut()).map(|by| by.pesos.as_mut_slice()) {
        load.0 = to;
    }
}

/// Quanto está aberta a passagem `k` de uma peça de alavanca, de 0 a 1.
fn opening(class: &str, k: usize, levers: &[f64]) -> f64 {
    match (class, levers) {
        (c::DE_ALAVANCA, [at]) => match k {
            0 => 1.0 - at.abs(),
            1 => 1.0,
            2 | 3 => at.max(0.0),
            _ => (-at).max(0.0),
        },
        (c::BLOCO, _) => {
            let at = levers[k / SECTION];
            let whole = |on: bool| f64::from(u8::from(on));
            match k % SECTION {
                // O compensador só tem para onde abrir com a secção fora do centro.
                0 => whole(at != 0.0),
                1 | 2 => at.max(0.0),
                3 => whole(at > 0.0),
                4 | 5 => (-at).max(0.0),
                _ => whole(at < 0.0),
            }
        }
        _ => 1.0,
    }
}
