//! Que bornes cada peça liga entre si, com os contactos no estado em que estão.

use super::grid::{is_resistive, resistive_pairs};
use crate::model::network::NetworkGraph;
use crate::model::{ItemSimState, SchematicItem, SimState};
use crate::sim::rules::{
    is_fuse, is_qet_connector_or_terminal, is_qet_splitter_or_passive, is_qet_switch_or_button,
    protective_device_poles,
};
use crate::symbols::canonical::{kind_of, CanonicalKind};
use crate::symbols::config::{
    blown_poles, fused_poles, is_detector_two_wire, is_fuse_switch, selector_position,
};
use crate::symbols::params::commands::{BROKEN, SHORTED};
use crate::symbols::params::has_fault;

/// Pares de bornes ligados.
type Pairs = &'static [(usize, usize)];

const NONE: Pairs = &[];
// Os polos de uma peça: todos os bornes de cima e, depois, todos os de baixo.
const ONE: Pairs = &[(0, 1)];
const TWO: Pairs = &[(0, 2), (1, 3)];
const THREE: Pairs = &[(0, 3), (1, 4), (2, 5)];
const FOUR: Pairs = &[(0, 4), (1, 5), (2, 6), (3, 7)];

enum Paths {
    Pairs(Pairs),
    /// Todos os bornes no mesmo ponto.
    All,
}

/// A rede de fios mais os contactos fechados: a que nós cada nó está ligado. O que tem queda de
/// tensão fica de fora (`exclude`), porque não é um fio.
pub(super) fn paths_except(
    items: &[SchematicItem],
    sim: &SimState,
    network: &NetworkGraph,
    exclude: impl Fn(&SchematicItem) -> bool,
) -> Vec<Vec<usize>> {
    let mut adj = network.base_adj.clone();
    for (idx, item) in items.iter().enumerate() {
        if exclude(item) {
            continue;
        }
        let Some(p) = network.item_pin_nodes.get(&idx) else {
            continue;
        };
        let mut connect = |a: usize, b: usize| {
            if a < p.len() && b < p.len() {
                adj[p[a]].push(p[b]);
                adj[p[b]].push(p[a]);
            }
        };
        let s = sim.get(item.id);
        // Fusíveis: abrem só as fases fundidas; o neutro não tem elo.
        if fused_poles(item.tipo) > 0 {
            if is_fuse_switch(item.tipo) && !s.manual_latched {
                continue;
            }
            let blown = open_poles(item, &s);
            for (pole, &(a, b)) in protective_device_poles(item.tipo).iter().enumerate() {
                if blown & (1 << pole) == 0 {
                    connect(a, b);
                }
            }
            continue;
        }
        if has_fault(item, BROKEN) {
            continue;
        }
        if has_fault(item, SHORTED) {
            // Os bornes ligados em repouso e os ligados com a peça atuada: todos de uma vez.
            for active in [false, true] {
                let state = ItemSimState { active, ..s };
                let pairs = native_paths(item, &state).unwrap_or(NONE);
                pairs.iter().for_each(|&(a, b)| connect(a, b));
            }
            continue;
        }
        let paths = match native_paths(item, &s) {
            Some(pairs) => Paths::Pairs(pairs),
            None => foreign_paths(item, &s, p.len()),
        };
        match paths {
            Paths::Pairs(pairs) => pairs.iter().for_each(|&(a, b)| connect(a, b)),
            Paths::All => {
                for i in 0..p.len() {
                    for j in (i + 1)..p.len() {
                        connect(i, j);
                    }
                }
            }
        }
    }
    adj
}

/// Os polos de um fusível que não conduzem: os fundidos e, com o elo partido ou o seccionador
/// aberto, todas as fases.
pub(super) fn open_poles(item: &SchematicItem, state: &ItemSimState) -> u8 {
    let lifted = is_fuse_switch(item.tipo) && !state.manual_latched;
    if lifted || has_fault(item, "open") {
        (1 << fused_poles(item.tipo)) - 1
    } else {
        blown_poles(item.tipo, state)
    }
}

/// Se há algum fusível na folha: só então a conta precisa de uma rede sem eles.
pub(super) fn has_fuses(items: &[SchematicItem]) -> bool {
    items.iter().any(|item| fused_poles(item.tipo) > 0)
}

/// A mesma rede sem os elos dos fusíveis: para a cor dos fios e para um curto-circuito são um fio,
/// para a conta são uma resistência.
pub(super) fn without_fuses(
    adj: &[Vec<usize>],
    items: &[SchematicItem],
    sim: &SimState,
    network: &NetworkGraph,
) -> Vec<Vec<usize>> {
    let mut adj = adj.to_vec();
    let mut cut = |a: usize, b: usize| {
        // Só uma ligação: pode haver um fio em paralelo.
        if let Some(at) = adj[a].iter().rposition(|&n| n == b) {
            adj[a].remove(at);
        }
    };
    for (idx, item) in items.iter().enumerate() {
        let fused = fused_poles(item.tipo);
        let Some(p) = network.item_pin_nodes.get(&idx).filter(|_| fused > 0) else {
            continue;
        };
        let open = open_poles(item, &sim.get(item.id));
        let poles = protective_device_poles(item.tipo).iter().take(fused);
        for (pole, &(a, b)) in poles.enumerate() {
            if let (0, Some(&a), Some(&b)) = (open & 1 << pole, p.get(a), p.get(b)) {
                cut(a, b);
                cut(b, a);
            }
        }
    }
    adj
}

/// Junta os polos das resistências, para quem só quer saber por onde passa corrente.
pub(super) fn with_resistors(
    mut adj: Vec<Vec<usize>>,
    items: &[SchematicItem],
    sim: &SimState,
    network: &NetworkGraph,
) -> Vec<Vec<usize>> {
    for (idx, item) in items.iter().enumerate() {
        let pins = network.item_pin_nodes.get(&idx);
        let Some(p) = pins.filter(|_| is_resistive(item)) else {
            continue;
        };
        for &(a, b) in resistive_pairs(item, &sim.get(item.id)) {
            if a < p.len() && b < p.len() {
                adj[p[a]].push(p[b]);
                adj[p[b]].push(p[a]);
            }
        }
    }
    adj
}

/// Os bornes que uma peça nossa liga. `None` se o programa não a conhece pelo número.
fn native_paths(item: &SchematicItem, s: &ItemSimState) -> Option<Pairs> {
    // Fechado quando atuado, e fechado em repouso.
    let no = |pairs: Pairs| if s.active { pairs } else { NONE };
    let nc = |pairs: Pairs| if s.active { NONE } else { pairs };
    let either = |rest: Pairs, active: Pairs| if s.active { active } else { rest };
    Some(match item.tipo {
        // Ligam sempre: bornes e réguas, tomada e relé térmico.
        4011 | 4012 => ONE,
        4015 => TWO,
        3020 | 4016 | 6007 => THREE,
        3023 => ONE,
        3026 | 4017 => FOUR,
        3030 if has_fault(item, "open") => NONE,
        3030 => no(THREE),
        1050
        | 1051
        | 1084
        | 1105..=1160
        | 3021..=3022
        | 3024..=3025
        | 3027..=3029
        | 3031..=3037 => NONE,
        6000 | 6010 | 2006 | 2007 | 7000 | 7004 | 7008 | 7012 | 8000 | 8004 | 8008 | 8012
        | 8016 | 8031 | 7594 => no(ONE),
        7001 | 7005 | 7009 | 7013 | 8001 | 8005 | 8009 | 8013 | 8017 | 8030 | 8033 | 8034
        | 7600 => nc(ONE),
        // Contacto duplo, NF 11-12 e NA 13-14.
        7002 | 7006 | 7010 | 7014 | 8002 | 8006 | 8010 | 8014 | 8018 | 8032 => {
            either(&[(0, 2)], &[(1, 3)])
        }
        // Comutador: comum, NF e NA.
        7003 | 7007 | 7011 | 7015 | 8003 | 8007 | 8011 | 8015 | 8019 => either(ONE, &[(0, 2)]),
        // Seletora I-0-II.
        8020 => match selector_position(s) {
            1 => &[(0, 2)],
            2 => &[(1, 3)],
            _ => NONE,
        },
        // Seletora I-II-III.
        8021 => match selector_position(s) {
            1 => &[(0, 3)],
            2 => &[(1, 4)],
            3 => &[(2, 5)],
            _ => NONE,
        },
        // Inversora: direta em repouso, cruzada quando atuada.
        8022 => either(TWO, &[(0, 3), (1, 2)]),
        2000 | 2003 | 6001 | 6002 | 6005 | 6008 | 6011 | 9044 => no(TWO),
        6003 | 6009 | 2001 | 2004 | 2008 => no(THREE),
        2002 | 2005 | 6004 | 6006 | 6012 | 9045 => no(FOUR),
        // Limitadores de sobretensão: descarregam a fase para a terra.
        6013 if s.manual_latched => &[(0, 2)],
        6014 if s.manual_latched => &[(0, 4)],
        6013 | 6014 => NONE,
        // O termóstato de um motor, fechado enquanto ele não aquece.
        1014 if s.fault => NONE,
        1014 => &[(5, 6)],
        // Relés de estado sólido e eletrónicos.
        1070 | 1071 | 1074 => no(&[(2, 3)]),
        1072 => no(&[(2, 5), (3, 6), (4, 7)]),
        1073 => match (s.fault, s.motor_dir) {
            (false, 1) => &[(3, 6), (4, 7), (5, 8)],
            (false, -1) => &[(3, 8), (4, 7), (5, 6)],
            _ => NONE,
        },
        1075 => either(&[(2, 3)], &[(2, 4)]),
        1076 => either(&[(3, 5)], &[(3, 4)]),
        // Relés de vigilância de fases.
        9040 | 9042 => either(&[(4, 5)], &[(4, 6)]),
        9041 | 9043 => either(&[(3, 4)], &[(3, 5)]),
        // Detetores de três fios montados como de dois.
        7500..=7590 if item.tipo != 7551 && is_detector_two_wire(item) => {
            if crate::sim::detectors::is_detector_nc(item.tipo) {
                nc(ONE)
            } else {
                no(ONE)
            }
        }
        // Pressostato de ar e conversor PEW: o contacto desenhado (13–14, A1–A2) fecha com a
        // pressão, além de comutar os contactos da mesma TAG.
        20000 if crate::sim::fluids::has_drawn_pressure_contact(item) => no(&[(1, 2)]),
        _ => return None,
    })
}

/// Os bornes que uma peça de fora liga, pelo que o nome dela diz que é.
fn foreign_paths(item: &SchematicItem, s: &ItemSimState, pins: usize) -> Paths {
    let all = |closed: bool| {
        if closed {
            Paths::All
        } else {
            Paths::Pairs(NONE)
        }
    };
    let Some(slug) = item.symbol_id_or_slug() else {
        return all(false);
    };
    match kind_of(slug) {
        Some(CanonicalKind::LimitSwitch) => all(s.manual_latched || s.active),
        Some(
            CanonicalKind::MomentaryButton
            | CanonicalKind::LatchingSwitch
            | CanonicalKind::SelectorSwitch
            | CanonicalKind::EmergencyStop
            | CanonicalKind::CircuitBreaker
            | CanonicalKind::Disconnector,
        ) => all(s.manual_latched),
        Some(CanonicalKind::Fuse) => all(!s.manual_latched),
        Some(CanonicalKind::Passive) => all(true),
        // O borne de ar fica isolado; o contacto está nos outros dois.
        Some(CanonicalKind::PressureSwitch) if s.active => Paths::Pairs(&[(1, 2)]),
        Some(CanonicalKind::Connector | CanonicalKind::Terminal) => all(pins == 2),
        Some(_) => all(false),
        None if is_qet_switch_or_button(slug) => all(s.manual_latched),
        None if is_fuse(item) => all(!s.manual_latched),
        None if is_qet_splitter_or_passive(slug) => all(true),
        None => all(is_qet_connector_or_terminal(slug) && pins == 2),
    }
}
