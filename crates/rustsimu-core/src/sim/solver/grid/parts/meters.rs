//! Os aparelhos de medida e os sensores de força e Hall: o que cada um põe entre os bornes.
//!
//! Um aparelho entra na conta como qualquer peça: a resistência dele muda o circuito que mede.

use super::{Element, SHORT_OHMS};
use crate::model::instruments::Phase;
use crate::model::{SchematicItem, SimState};
use crate::sim::instruments::{ForceSensor, Tester, ToothedWheel};
use crate::sim::rules::regulated;
use crate::sim::solver::comparator;
use crate::sim::solver::grid::chips::Kind;
use crate::sim::solver::sensors::rest;
use crate::symbols::control::COMPARATOR;
use crate::symbols::params::instruments as keys;
use crate::symbols::params::proportional as magnets;
use crate::symbols::params::{choice, has_fault, number};
use crate::symbols::proportional;

/// Uma entrada desligada, ou um fusível queimado (Ω).
const OPEN_OHMS: f64 = 1e12;
/// A bobina de corrente e a de tensão de um wattímetro (Ω).
const CURRENT_COIL: f64 = 1e-3;
const VOLTAGE_COIL: f64 = 1e6;
/// As entradas e a alimentação de um cronómetro (Ω).
const WATCH_INPUT: f64 = 100e3;
const WATCH_SUPPLY: f64 = 10e3;
/// Com que o multímetro descarrega um condensador (Ω).
const DISCHARGE: f64 = 100.0;
/// A partir desta frequência (Hz), os dentes passam mais depressa do que se veem.
const FAST_TEETH: f64 = 10.0;
/// O limite de tensão da corrente de teste de um multímetro (V).
const TEST_VOLTS: f64 = 3.0;
/// Quantos ecrãs um osciloscópio precisa de ver de uma vez, com um pouco de folga.
const SCREENS: f64 = 2.2;
/// As divisões de um ecrã ao longo do tempo.
pub(in crate::sim) const DIVISIONS: f64 = 10.0;

/// O aparelho não muda a cor dos fios, nem junta duas redes: a corrente que o atravessa é a dele.
pub(in crate::sim::solver::grid) fn is_silent(item: &SchematicItem, pole: usize) -> bool {
    match item.tipo {
        1084 => pole == 2,
        1113 | 1119 | 1121 => true,
        1114 | 1115 => pole == 1,
        1116 => pole >= 3,
        _ => false,
    }
}

/// Num wattímetro, o polo da tensão que se multiplica pela corrente deste.
pub(in crate::sim::solver::grid) fn partner(item: &SchematicItem, pole: usize) -> Option<usize> {
    match item.tipo {
        1114 | 1115 if pole == 0 => Some(1),
        1116 if pole < 3 => Some(pole + 3),
        _ => None,
    }
}

/// O tempo que um osciloscópio mostra de uma vez (s).
pub(in crate::sim) fn screen(item: &SchematicItem) -> f64 {
    let division = choice(item, keys::SECONDS_DIV).and_then(|text| text.parse::<f64>().ok());
    DIVISIONS * division.unwrap_or(1e-3)
}

/// Quanto do passo se quer seguir ponto a ponto (s). Vazio se só interessa o valor medido.
pub(in crate::sim::solver::grid) fn follows(
    item: &SchematicItem,
    ends: (usize, usize),
) -> Option<f64> {
    match item.tipo {
        1113 => Some(SCREENS * screen(item)),
        1119 | 1120 => (choice(item, keys::MODE) == Some(keys::INSTANT)).then_some(0.0),
        1084 if ends == test_ends(item) => {
            (choice(item, keys::DIAL) == Some(keys::FARADS)).then_some(f64::INFINITY)
        }
        _ => None,
    }
}

/// Os aparelhos com uma corrente própria, em que se mede primeiro sem ela.
pub(in crate::sim::solver) fn is_tester(item: &SchematicItem) -> bool {
    let tests = [keys::OHMS, keys::DIODE, keys::CONTINUITY, keys::FARADS];
    item.tipo == 1112
        || item.tipo == 1084 && choice(item, keys::DIAL).is_some_and(|dial| tests.contains(&dial))
}

/// Os bornes entre os quais um aparelho desses ensaia.
pub(in crate::sim) fn test_ends(item: &SchematicItem) -> (usize, usize) {
    if item.tipo == 1084 {
        (3, 2)
    } else {
        (0, 1)
    }
}

/// O que ele faz passar pelo circuito, com a escala em que está.
pub(in crate::sim) fn tester(item: &SchematicItem, range: usize) -> Option<Tester> {
    if item.tipo == 1112 {
        return Some(Tester::Battery {
            volts: number(item, "test_volts")?,
            ohms: number(item, "series_ohms")? * 1e3,
        });
    }
    Some(Tester::Current {
        amps: *Tester::RANGES.get(range)?,
        limit: TEST_VOLTS,
    })
}

/// A corrente de teste, se já se viu que o circuito não tem tensão.
pub(in crate::sim::solver::grid) fn probe(item: &SchematicItem, sim: &SimState) -> Option<Kind> {
    if !is_tester(item) {
        return None;
    }
    let ohms = sim.meters.get(&item.id)?.ohms;
    if ohms.phase != Phase::Test {
        return None;
    }
    Some(Kind::Probe(tester(item, ohms.range)?, test_ends(item)))
}

/// A resistência de um sensor de força com a força de agora (Ω).
fn force_ohms(item: &SchematicItem, sim: &SimState) -> Option<f64> {
    let read = |key| number(item, key);
    let end = |k: usize| Some((read(keys::FORCES[k])?, read(keys::FORCE_OHMS[k])? * 1e3));
    let sensor = ForceSensor {
        least: end(0)?,
        most: end(1)?,
    };
    Some(sensor.ohms(regulated::now(item, &sim.get(item.id))?))
}

/// A roda de um sensor Hall, com o tempo contado a partir do fim do passo.
pub(in crate::sim) fn wheel_at(
    item: &SchematicItem,
    sim: &SimState,
    degrees: f64,
) -> Option<ToothedWheel> {
    let rpm = regulated::now(item, &sim.get(item.id))?;
    Some(ToothedWheel { rpm, degrees })
}

fn wheel(item: &SchematicItem, sim: &SimState) -> Option<ToothedWheel> {
    let turned = sim.meters.get(&item.id).map(|meter| meter.degrees);
    wheel_at(item, sim, turned.or_else(|| number(item, keys::DEGREES))?)
}

/// Os ramos de um aparelho. Vazio se a peça não é um deles.
pub(super) fn elements(
    item: &SchematicItem,
    sim: &SimState,
) -> Option<Vec<((usize, usize), Element)>> {
    let read = |key| number(item, key).unwrap_or(OPEN_OHMS);
    let ohms = Element::Resistor;
    Some(match item.tipo {
        1084 => multimeter(item, sim),
        1112 => Vec::new(),
        1113 => {
            let input = ohms(read(keys::INPUT) * 1e6);
            vec![((0, 2), input), ((1, 3), input)]
        }
        1114 | 1115 => vec![((0, 2), ohms(CURRENT_COIL)), ((1, 3), ohms(VOLTAGE_COIL))],
        // Sem o neutro ligado, as três bobinas de tensão fazem elas um ponto estrela.
        1116 => {
            let currents = [(0, 4), (1, 5), (2, 6)].map(|ends| (ends, ohms(CURRENT_COIL)));
            let volts = [(0, 3), (1, 3), (2, 3)].map(|ends| (ends, ohms(VOLTAGE_COIL)));
            currents.into_iter().chain(volts).collect()
        }
        1117 => vec![((0, 1), ohms(force_ohms(item, sim)?))],
        1118 => {
            let mut all = vec![(
                (0, 1),
                ohms(read("rated_volts").powi(2) / read("rated_watts")),
            )];
            let wheel = wheel(item, sim)?;
            if wheel.hz() >= FAST_TEETH {
                all.push(((0, 2), Element::Toothed(wheel)));
            } else if wheel.has_tooth(0.0) {
                all.push(((0, 2), ohms(SHORT_OHMS)));
            }
            all
        }
        1119 => vec![((0, 1), ohms(read(keys::INPUT) * 1e6))],
        1120 => vec![((0, 1), ohms(read(keys::SHUNT)))],
        1121 => {
            let inputs = [0, 1, 2].map(|pin| ((pin, 4), ohms(WATCH_INPUT)));
            let supply = ((3, 4), ohms(WATCH_SUPPLY));
            inputs.into_iter().chain([supply]).collect()
        }
        COMPARATOR => (comparator::rest(item).into_iter())
            .map(|(ends, value)| (ends, ohms(value)))
            .collect(),
        t if proportional::is_one(t) => proportional_branches(item),
        1124..=1134 => (rest(item, sim).into_iter())
            .map(|(ends, value)| (ends, ohms(value)))
            .collect(),
        _ => return None,
    })
}

/// O cartão, o solenoide que mostra o curso e os amplificadores.
fn proportional_branches(item: &SchematicItem) -> Vec<((usize, usize), Element)> {
    if item.tipo == proportional::VIEWER {
        let read = |key| number(item, key).unwrap_or(1.0);
        let ohms = read(magnets::RATED_VOLTS) / read(magnets::RATED_AMPS);
        let coil = Element::Coil {
            henries: ohms * read(magnets::COIL_TIME) / 1e3,
            ohms,
            start: 0.0,
        };
        return vec![((0, 1), coil)];
    }
    (crate::sim::solver::proportional::rest(item).into_iter())
        .map(|(ends, value)| (ends, Element::Resistor(value)))
        .collect()
}

/// As duas entradas de corrente estão sempre ligadas ao comum, seja qual for a posição do seletor.
fn multimeter(item: &SchematicItem, sim: &SimState) -> Vec<((usize, usize), Element)> {
    let blown = sim.get(item.id).blown_poles;
    let shunt = |fuse: usize, key| {
        let open = has_fault(item, keys::BLOWN[fuse]) || blown & 1 << fuse != 0;
        let ohms = number(item, key).filter(|_| !open);
        Element::Resistor(ohms.unwrap_or(OPEN_OHMS))
    };
    let phase = sim.meters.get(&item.id).map(|meter| meter.ohms.phase);
    let volts = match choice(item, keys::DIAL) {
        Some(keys::DC_VOLTS | keys::AC_VOLTS) => number(item, keys::INPUT).map(|m| m * 1e6),
        Some(keys::FARADS) if phase == Some(Phase::Discharge) => Some(DISCHARGE),
        _ => None,
    };
    vec![
        ((0, 2), shunt(1, "a_ohms")),
        ((1, 2), shunt(0, "ma_ohms")),
        ((3, 2), Element::Resistor(volts.unwrap_or(OPEN_OHMS))),
    ]
}
