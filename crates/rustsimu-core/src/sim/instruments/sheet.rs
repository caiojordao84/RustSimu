//! Os aparelhos da folha: no fim de cada passo, cada um recebe o que a rede lhe deu.

use super::{Capacimeter, Gauge, Mode, Power, Scope, Shown, Stopwatch, Tester};
use crate::model::instruments::{Meter, Ohms, Phase, LIVE};
use crate::model::network::{BranchReading, ElectricReading, Pole, Stretch, Track};
use crate::model::{SchematicItem, SimState};
use crate::sim::instruments::settings;
use crate::sim::rules::regulated;
use crate::sim::solver::meters;
use crate::symbols::params::instruments as keys;
use crate::symbols::params::{choice, number};

/// Parte do limite de tensão acima da qual o circuito pede uma escala menor, e abaixo da qual serve
/// a maior.
const FULL: f64 = 0.999;
const SCARCE: f64 = 0.05;
/// O tempo mais comprido em que um capacímetro aceita carregar o condensador (s): acima dele, passa
/// à corrente seguinte, e na maior desiste.
const CHARGE: f64 = 1.0;
const LONGEST: f64 = 200.0;
/// Até onde ele carrega (V).
const CHARGED: f64 = 2.0;

/// Se a peça mostra o que mede.
pub fn is_instrument(tipo: i32) -> bool {
    matches!(tipo, 1084 | 1112..=1116 | 1118..=1121)
}

/// Antes da conta: a roda de um sensor Hall anda durante o passo.
pub fn turn_wheels(items: &[SchematicItem], sim: &mut SimState, seconds: f64) {
    for item in items.iter().filter(|i| i.tipo == 1118) {
        let rpm = regulated::now(item, &sim.get(item.id)).unwrap_or_default();
        let start = number(item, keys::DEGREES).unwrap_or_default();
        let meter = sim.meters.entry(item.id).or_insert_with(|| Meter {
            degrees: start,
            ..Meter::default()
        });
        meter.degrees = (meter.degrees + 6.0 * rpm * seconds).rem_euclid(360.0);
    }
}

/// Depois da conta: cada aparelho junta o passo ao que já mediu.
pub fn read(items: &[SchematicItem], sim: &mut SimState, seconds: f64) {
    if seconds <= 0.0 {
        return;
    }
    for item in items.iter().filter(|i| is_instrument(i.tipo)) {
        let mut meter = sim.meters.remove(&item.id).unwrap_or_default();
        let setup = format!("{:?}", item.params);
        if meter.setup != setup {
            // Outros ajustes: começa de novo, sem perder a posição da roda.
            meter = Meter {
                setup,
                degrees: meter.degrees,
                scope: meter.scope.take(),
                ..Meter::default()
            };
        }
        one(item, sim, &mut meter, seconds);
        let now = sim.energy.seconds;
        if let Some(value) = settings::main_value(item, &meter) {
            meter.history.add(now, value);
        }
        sim.meters.insert(item.id, meter);
    }
}

fn one(item: &SchematicItem, sim: &mut SimState, meter: &mut Meter, seconds: f64) {
    let of = |a: u8, b: u8| -> Pole { (item.id, a, b) };
    match item.tipo {
        1113 => watch(item, sim, meter),
        1114..=1116 => power(item, sim, meter, seconds),
        1118 => {
            let tooth =
                meters::wheel_at(item, sim, meter.degrees).is_some_and(|w| w.has_tooth(0.0));
            sim.get_mut(item.id).active = tooth;
        }
        1119 => {
            let volts = over_step(&sim.electric, of(0, 1));
            let track = sim.electric.tracks.get(&of(0, 1));
            gauge(meter, item, seconds, Quantity::volts(volts, track));
        }
        1120 => {
            let amps = over_step(&sim.electric, of(0, 1));
            let track = sim.electric.tracks.get(&of(0, 1));
            gauge(meter, item, seconds, Quantity::amps(amps, track));
        }
        1121 => count(item, sim, meter, seconds),
        1112 => test(item, sim, meter, seconds),
        1084 => multimeter(item, sim, meter, seconds),
        _ => {}
    }
}

/// A leitura de um polo: a do passo inteiro, se ele mudou a meio, ou a do fim.
fn over_step(electric: &ElectricReading, pole: Pole) -> Option<&BranchReading> {
    let during = electric.during.get(&pole);
    during.or_else(|| electric.poles.get(&pole))
}

/// O que se passou num polo durante o passo.
struct Quantity {
    mean: f64,
    effective: f64,
    last: f64,
}

impl Quantity {
    fn volts(reading: Option<&BranchReading>, track: Option<&Track>) -> Self {
        let last = last_point(track).map(|p| p.1);
        let reading = reading.copied().unwrap_or_default();
        Self::of(reading.volts.dc, reading.shown_volts(), last)
    }

    fn amps(reading: Option<&BranchReading>, track: Option<&Track>) -> Self {
        let last = last_point(track).map(|p| p.2);
        let reading = reading.copied().unwrap_or_default();
        Self::of(reading.amps.dc, reading.shown_amps(), last)
    }

    fn of(mean: f64, shown: f64, last: Option<f64>) -> Self {
        Self {
            mean,
            effective: shown.abs(),
            last: last.unwrap_or(mean),
        }
    }
}

fn last_point(track: Option<&Track>) -> Option<(f64, f64, f64)> {
    track?.stretches.last()?.points.last().copied()
}

fn gauge(meter: &mut Meter, item: &SchematicItem, seconds: f64, value: Quantity) {
    let mode = settings::mode(item);
    let interval = number(item, keys::INTERVAL).unwrap_or(settings::INTERVAL);
    if meter.gauges.is_empty() {
        meter.gauges.push(Gauge::new(mode, interval));
    }
    let gauge = &mut meter.gauges[0];
    match mode {
        Mode::Instant => gauge.add(seconds, value.last),
        _ => gauge.add_wave(seconds, value.mean, value.effective),
    }
}

/// O wattímetro: a potência ativa, a aparente e a reativa, e a energia.
fn power(item: &SchematicItem, sim: &SimState, meter: &mut Meter, seconds: f64) {
    let poles: &[(u8, u8)] = if item.tipo == 1116 {
        &[(0, 4), (1, 5), (2, 6)]
    } else {
        &[(0, 2)]
    };
    let of = |&(a, b): &(u8, u8)| {
        let reading = sim.electric.powers.get(&(item.id, a, b));
        reading.map(Power::of).unwrap_or_default()
    };
    let phases: Vec<Power> = poles.iter().map(of).collect();
    let all = Power::sum(&phases);
    if meter.gauges.is_empty() {
        let interval = number(item, keys::INTERVAL).unwrap_or(settings::INTERVAL);
        meter.gauges = vec![Gauge::new(Mode::Mean, interval); 3];
    }
    for (gauge, value) in meter
        .gauges
        .iter_mut()
        .zip([all.watts, all.apparent, all.reactive])
    {
        gauge.add(seconds, value);
    }
    meter.energy.add(seconds, all.watts);
}

fn count(item: &SchematicItem, sim: &mut SimState, meter: &mut Meter, seconds: f64) {
    let least = number(item, keys::LEAST_VOLTS).unwrap_or_default() * (1.0 - 1e-6);
    let has = |pin: u8| {
        let reading = sim.electric.poles.get(&(item.id, pin, 4));
        reading.is_some_and(|r| r.shown_volts() >= least)
    };
    // Sem alimentação, para e fica com o tempo que tinha.
    let watch: &mut Stopwatch = &mut meter.watch;
    if has(3) {
        watch.step(seconds, [has(0), has(1), has(2)]);
    } else {
        let kept = watch.seconds;
        *watch = Stopwatch::default();
        watch.seconds = kept;
    }
    let state = sim.get_mut(item.id);
    state.active = meter.watch.running || meter.watch.seconds > 0.0;
}

/// O osciloscópio junta os dois canais e recebe cada troço.
fn watch(item: &SchematicItem, sim: &mut SimState, meter: &mut Meter) {
    let wanted = settings::scope(item);
    let same = |scope: &Scope| scope.has_same_setup(&wanted);
    if !meter.scope.as_deref().is_some_and(same) {
        meter.scope = Some(Box::new(wanted));
    }
    let scope = meter.scope.as_mut().expect("acabou de se pôr");
    let track = |k: u8| sim.electric.tracks.get(&(item.id, k, k + 2));
    let tracks = [track(0), track(1)];
    scope.too_fast = tracks.iter().flatten().any(|t| t.missed);
    for (from, points) in both(
        tracks,
        (sim.energy.seconds - sim.energy.step, sim.energy.seconds),
    ) {
        scope.resume(from);
        for (seconds, tips) in points {
            scope.add(seconds, tips);
        }
    }
    scope.grounds_differ = settings::grounds_differ(item, sim);
    sim.get_mut(item.id).active = scope.has_signal();
}

/// Um troço dos dois canais: o princípio, e as tensões em cada instante.
type Both = (f64, Vec<(f64, [f64; 2])>);

/// Junta os dois canais, cada um com os seus instantes. Um canal sem sinal está a zero.
fn both(tracks: [Option<&Track>; 2], (start, end): (f64, f64)) -> Vec<Both> {
    let flat = [Stretch {
        from: start,
        points: vec![(end, 0.0, 0.0)],
    }];
    let [a, b] = tracks.map(|t| t.map_or(&flat[..], |t| &t.stretches));
    let mut all = Vec::new();
    for one in a {
        for other in b {
            let last = |s: &Stretch| s.points.last().map_or(s.from, |p| p.0);
            let (from, to) = (one.from.max(other.from), last(one).min(last(other)));
            if to <= from {
                continue;
            }
            all.push((from, merged([one, other], (from, to))));
        }
    }
    all
}

fn merged(both: [&Stretch; 2], (from, to): (f64, f64)) -> Vec<(f64, [f64; 2])> {
    let inside = |p: &&(f64, f64, f64)| p.0 > from && p.0 <= to;
    let mut times: Vec<f64> = (both.iter())
        .flat_map(|s| s.points.iter().filter(inside).map(|p| p.0))
        .collect();
    times.sort_by(f64::total_cmp);
    let least = 1e-9 * (to - from);
    times.dedup_by(|a, b| *a - *b <= least);
    let mut at = [0, 0];
    let read = |t: f64| {
        let tips = std::array::from_fn(|k| {
            let points = &both[k].points;
            while at[k] + 1 < points.len() && points[at[k]].0 < t - least {
                at[k] += 1;
            }
            let next = points[at[k]];
            let Some(before) = at[k].checked_sub(1).map(|i| points[i]) else {
                return next.1;
            };
            let part = ((t - before.0) / (next.0 - before.0)).clamp(0.0, 1.0);
            before.1 + part * (next.1 - before.1)
        });
        (t, tips)
    };
    times.into_iter().map(read).collect()
}

fn multimeter(item: &SchematicItem, sim: &mut SimState, meter: &mut Meter, seconds: f64) {
    blow_fuses(item, sim);
    let read = |sim: &SimState, a: u8| {
        let pole = (item.id, a, 2);
        (
            over_step(&sim.electric, pole).copied(),
            sim.electric.tracks.get(&pole).cloned(),
        )
    };
    match choice(item, keys::DIAL) {
        Some(keys::DC_VOLTS | keys::AC_VOLTS) => {
            let (reading, track) = read(sim, 3);
            gauge(
                meter,
                item,
                seconds,
                Quantity::volts(reading.as_ref(), track.as_ref()),
            );
        }
        Some(keys::MILLIAMPS) => {
            let (reading, _) = read(sim, 1);
            gauge(meter, item, seconds, Quantity::amps(reading.as_ref(), None));
        }
        Some(keys::AMPS) => {
            let (reading, _) = read(sim, 0);
            gauge(meter, item, seconds, Quantity::amps(reading.as_ref(), None));
        }
        Some(keys::OHMS | keys::DIODE | keys::CONTINUITY) => test(item, sim, meter, seconds),
        Some(keys::FARADS) => {
            let (_, track) = read(sim, 3);
            capacitance(item, sim, &mut meter.ohms, (seconds, track.as_ref()));
        }
        _ => {}
    }
}

/// Um fusível funde com a corrente dele, na posição do seletor em que estiver.
fn blow_fuses(item: &SchematicItem, sim: &mut SimState) {
    for (fuse, pin, unit) in [(0, 1, 1e-3), (1, 0, 1.0)] {
        let amps = sim.electric.poles.get(&(item.id, pin, 2));
        let most = number(item, keys::FUSES[fuse]).unwrap_or(f64::INFINITY) * unit;
        if amps.is_some_and(|r| r.shown_amps().abs() > most * (1.0 + 1e-6)) {
            sim.get_mut(item.id).blown_poles |= 1 << fuse;
        }
    }
}

/// A tensão que já há entre as pontas (V): com a energia guardada, e a que o circuito daria sem a
/// corrente de ensaio.
fn volts_before(item: &SchematicItem, sim: &SimState, phase: Phase) -> f64 {
    let own = sim
        .electric
        .untested
        .get(&item.id)
        .copied()
        .unwrap_or_default();
    match phase {
        Phase::Test => own,
        _ => {
            let now = settings::between_tips(item, sim).unwrap_or_default();
            if now.abs() > own.abs() {
                now
            } else {
                own
            }
        }
    }
}

/// O que a peça que se ensaia recebe: a tensão, e a corrente que o aparelho dá.
fn tested(item: &SchematicItem, electric: &ElectricReading) -> Option<(f64, f64)> {
    let (a, b) = meters::test_ends(item);
    let reading = electric.poles.get(&(item.id, a as u8, b as u8))?;
    Some((reading.volts.dc, -reading.amps.dc))
}

/// Resistência, continuidade e díodo.
fn test(item: &SchematicItem, sim: &SimState, meter: &mut Meter, _seconds: f64) {
    let ohms: &mut Ohms = &mut meter.ohms;
    let before = volts_before(item, sim, ohms.phase);
    let dial = choice(item, keys::DIAL);
    if !Tester::is_safe(before) {
        ohms.phase = Phase::Check;
        ohms.shown = Some(Shown::Live);
        ohms.continuity.hear(Shown::Live);
        return;
    }
    if ohms.phase != Phase::Test {
        ohms.phase = Phase::Test;
        return;
    }
    let (Some(tester), Some((volts, amps))) = (
        meters::tester(item, ohms.range),
        tested(item, &sim.electric),
    ) else {
        return;
    };
    let reading = crate::sim::solver::values::Reading { volts, amps };
    let shown = match dial {
        Some(keys::DIODE) => tester.drop(before, reading),
        _ => tester.ohms(before, reading),
    };
    if let (Some(keys::OHMS), Tester::Current { limit, .. }) = (dial, tester) {
        if volts >= FULL * limit && ohms.range + 1 < Tester::RANGES.len() {
            ohms.range += 1;
            return;
        }
        if volts < SCARCE * limit && ohms.range > 0 {
            ohms.range -= 1;
            return;
        }
    }
    ohms.shown = Some(shown);
    if dial == Some(keys::CONTINUITY) {
        ohms.continuity.hear(shown);
    }
}

/// O capacímetro: carrega com corrente certa, cronometra a subida e descarrega.
fn capacitance(
    item: &SchematicItem,
    sim: &SimState,
    ohms: &mut Ohms,
    (seconds, track): (f64, Option<&Track>),
) {
    let before = volts_before(item, sim, ohms.phase);
    // A escala mais baixa fica de fora: o que se perde no limitador da fonte já lá pesava 3 %.
    let slowest = Tester::RANGES.len() - 2;
    match ohms.phase {
        // A carga que resta depois de um ensaio não é tensão do circuito.
        Phase::Discharge if before.abs() > LIVE => {}
        Phase::Discharge => ohms.phase = Phase::Check,
        _ if !Tester::is_safe(before) => {
            ohms.phase = Phase::Check;
            ohms.shown = Some(Shown::Live);
        }
        Phase::Check => {
            ohms.phase = Phase::Test;
            ohms.range = slowest;
            ohms.capacimeter = Capacimeter::default();
        }
        Phase::Test => {
            let Some(Tester::Current { amps, limit }) = meters::tester(item, ohms.range) else {
                return;
            };
            let points = track.iter().flat_map(|t| &t.stretches).flat_map(|s| {
                let start = s.points.first().map(|_| (s.from, None));
                let all = s.points.iter().map(|p| (p.0, Some(p.1)));
                start.into_iter().chain(all)
            });
            let mut rise: Option<(f64, f64)> = None;
            let mut last = 0.0;
            for (at, volts) in points {
                let Some(volts) = volts else { continue };
                ohms.capacimeter.add(at, volts);
                rise.get_or_insert((at, volts));
                last = volts;
            }
            if let Some(farads) = ohms.capacimeter.farads(amps) {
                ohms.other_path = ohms.capacimeter.has_other_path();
                ohms.shown = Some(Shown::Value(farads));
                ohms.phase = Phase::Discharge;
                return;
            }
            if last >= FULL * limit {
                // Subiu depressa de mais para se cronometrar: não há lá condensador que se veja.
                ohms.shown = Some(Shown::Over);
                ohms.phase = Phase::Discharge;
                return;
            }
            let climbed = rise.map_or(0.0, |(_, first)| last - first);
            let whole = if climbed > 0.0 {
                CHARGED * seconds / climbed
            } else {
                f64::INFINITY
            };
            if whole > CHARGE && ohms.range > 0 {
                ohms.range -= 1;
                ohms.capacimeter = Capacimeter::default();
            } else if whole > LONGEST {
                // Há outro caminho para a corrente, e a tensão nunca lá chega.
                ohms.shown = Some(Shown::Over);
                ohms.other_path = true;
                ohms.phase = Phase::Discharge;
            }
        }
    }
}
