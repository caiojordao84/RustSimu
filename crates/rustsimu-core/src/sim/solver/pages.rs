//! Um projeto com várias folhas, em que uma bobina comanda os contactos das outras.

use std::sync::{Mutex, PoisonError};

use super::grid::Done;
use super::sensors::scope_of;
use super::{groups, shares, step_remembering, step_simulation, ExternalSimContext};
use crate::model::network::Level;
use crate::model::{Potential, ProjectPage, SchematicItem, SimState};
use crate::sim::timers::collect_initial_timers;
use crate::symbols::control::COMPARATOR;

/// A tensão de um conector em relação ao zero da contínua. A de uma bateria solta não passa.
fn level_at(page: &ProjectPage, item: &SchematicItem) -> Option<Level> {
    let sim = &page.doc.sim;
    let node = (sim.network_cache.as_ref()?).node_at(item.x1, item.y1)?;
    let (frame, level) = (*sim.electric.nodes.get(node)?)?;
    (frame == 0).then_some(level)
}

fn collect_page_sim_snapshot(page: &crate::model::ProjectPage) -> ExternalSimContext {
    let mut snap = ExternalSimContext::default();
    let timers = collect_initial_timers(&page.doc.items, &page.doc.sim);
    snap.ton_triggered.extend(timers.ton_triggered);
    snap.tof_triggered.extend(timers.tof_triggered);
    snap.ton_tof_triggered.extend(timers.ton_tof_triggered);
    snap.flasher_triggered.extend(timers.flasher_triggered);

    for item in &page.doc.items {
        let tag = item.tag.trim().to_ascii_uppercase();
        if tag.is_empty() {
            continue;
        }
        let s = page.doc.sim.get(item.id);
        match item.tipo {
            9000..=9003 | 9014 | 9016 | 9040..=9043 | 1070..=1076 | COMPARATOR if s.active => {
                snap.coils.insert(tag);
            }
            6007 if s.fault || s.manual_latched => {
                snap.thermal_faults.insert(tag);
            }
            2008 if s.manual_latched => {
                snap.tripped_contactors.insert(tag);
            }
            4013 | 4014 if s.potential != Potential::None => {
                if let Some(level) = level_at(page, item) {
                    snap.cross_sheet_volts.insert(tag.clone(), level);
                }
                snap.cross_sheet_potentials.insert(tag, s.potential);
            }
            _ => {}
        }
    }
    snap.scope = scope_of(&page.doc);
    snap.measured = crate::sim::fluids::measured(&page.doc.items, &page.doc.sim, &snap.scope);
    snap.coil_volts.clone_from(&page.doc.sim.coil_volts);
    snap.drives.clone_from(&page.doc.sim.drives);
    snap.cylinders = crate::sim::fluids::cylinder_states(&page.doc.items, &page.doc.sim);
    snap.pressure_switches =
        crate::sim::fluids::closed_pressure_switches(&page.doc.items, &page.doc.sim).collect();
    snap.running_motors =
        crate::sim::fluids::running_electric_motors(&page.doc.items, &page.doc.sim).collect();
    snap
}

/// As folhas que a simulação corre: todas, ou só a que está à vista (`all` desligado).
pub fn simulated_pages(count: usize, active: usize, all: bool) -> std::ops::Range<usize> {
    if all || count <= 1 {
        0..count
    } else {
        let active = active.min(count - 1);
        active..active + 1
    }
}

/// Avança `dt_ms` nas folhas que se simulam ([`simulated_pages`]). Só com todas as
/// folhas é que umas passam o estado às outras (bobinas e contactos entre folhas).
pub fn step_project(pages: &mut [crate::model::ProjectPage], active: usize, all: bool, dt_ms: u64) {
    let range = simulated_pages(pages.len(), active, all);
    if range.len() == pages.len() {
        step_simulation_pages(pages, dt_ms);
    } else if let Some(page) = pages.get_mut(range.start) {
        step_simulation(&mut page.doc, dt_ms);
    }
}

/// O que a folha `i` recebe das outras. As tensões dos fios entre folhas só `potentials`.
fn from_the_others(snaps: &[ExternalSimContext], i: usize, potentials: bool) -> ExternalSimContext {
    let mut ext = ExternalSimContext {
        scope: snaps[i].scope.clone(),
        ..ExternalSimContext::default()
    };
    for (j, snap) in snaps.iter().enumerate() {
        if j == i {
            continue;
        }
        ext.coils.extend(snap.coils.iter().cloned());
        ext.coil_volts
            .extend(snap.coil_volts.iter().map(|(t, v)| (t.clone(), *v)));
        ext.drives
            .extend(snap.drives.iter().map(|(t, d)| (t.clone(), *d)));
        ext.ton_triggered.extend(snap.ton_triggered.iter().cloned());
        ext.tof_triggered.extend(snap.tof_triggered.iter().cloned());
        ext.ton_tof_triggered
            .extend(snap.ton_tof_triggered.iter().cloned());
        ext.flasher_triggered
            .extend(snap.flasher_triggered.iter().cloned());
        ext.thermal_faults
            .extend(snap.thermal_faults.iter().cloned());
        ext.tripped_contactors
            .extend(snap.tripped_contactors.iter().cloned());
        ext.cylinders.extend(snap.cylinders.iter().cloned());
        ext.pressure_switches
            .extend(snap.pressure_switches.iter().cloned());
        ext.running_motors
            .extend(snap.running_motors.iter().cloned());
        ext.measured.extend(snap.measured.iter().cloned());
        if potentials {
            for (tag, &pot) in &snap.cross_sheet_potentials {
                if pot != Potential::None && !ext.cross_sheet_potentials.contains_key(tag) {
                    if let Some(&level) = snap.cross_sheet_volts.get(tag) {
                        ext.cross_sheet_volts.insert(tag.clone(), level);
                    }
                    ext.cross_sheet_potentials.entry(tag.clone()).or_insert(pot);
                }
            }
        }
    }
    ext
}

/// Faz `work` a cada um e devolve os resultados por ordem. Nenhum depende dos outros: com várias
/// threads calculam-se ao mesmo tempo, com o mesmo resultado.
fn share_out<P: Send, T: Send>(
    all: &mut [P],
    threads: usize,
    work: impl Fn(usize, &mut P) -> T + Sync,
) -> Vec<T> {
    if threads < 2 {
        let each = all.iter_mut().enumerate();
        return each.map(|(i, one)| work(i, one)).collect();
    }
    let mut done: Vec<Option<T>> = all.iter().map(|_| None).collect();
    let left = Mutex::new(all.iter_mut().zip(&mut done).enumerate());
    let share = || loop {
        let next = left.lock().ok().and_then(|mut left| left.next());
        let Some((i, (one, done))) = next else {
            return;
        };
        *done = Some(work(i, one));
    };
    std::thread::scope(|s| {
        (1..threads).for_each(|_| drop(s.spawn(share)));
        share();
    });
    done.into_iter().flatten().collect()
}

/// Quantas threads há para `count` trabalhos. Numa página do navegador não as há.
fn threads(count: usize) -> usize {
    if cfg!(target_arch = "wasm32") {
        return 1;
    }
    static CORES: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    let cores = CORES.get_or_init(|| std::thread::available_parallelism().map_or(1, |n| n.get()));
    count.min(cores / 2).min(6)
}

/// Quantas valem a pena para as folhas de um passo: um projeto pequeno acaba antes de elas começarem.
fn threads_for(pages: &[&mut ProjectPage]) -> usize {
    const SMALL: usize = 600;
    let items: usize = pages.iter().map(|page| page.doc.items.len()).sum();
    if items < SMALL {
        return 1;
    }
    threads(pages.len())
}

/// Executa a simulação elétrica de forma sincronizada entre todas as folhas de um projeto multipágina.
/// Propaga bobinas (`-KM`, `-Y`), temporizadores (`-KT`), falhas térmicas (`6007`) e referências de fio (`4013`/`4014`).
pub fn step_simulation_pages(pages: &mut [crate::model::ProjectPage], dt_ms: u64) {
    if pages.is_empty() {
        return;
    }
    if pages.len() == 1 {
        step_simulation(&mut pages[0].doc, dt_ms);
        return;
    }
    if !shares::is_loop(pages.iter().flat_map(|page| &page.doc.items)) {
        let mut all: Vec<&mut ProjectPage> = pages.iter_mut().collect();
        step_together(&mut all, false, dt_ms);
        return;
    }
    // Uma malha dá muitos passos curtos: as folhas que não se falam não esperam umas pelas outras.
    let groups = groups::of(pages);
    let mut left: Vec<Option<&mut ProjectPage>> = pages.iter_mut().map(Some).collect();
    let mut groups: Vec<Vec<&mut ProjectPage>> = (groups.iter())
        .map(|group| group.iter().filter_map(|&n| left[n].take()).collect())
        .collect();
    let threads = threads(groups.len());
    share_out(&mut groups, threads, |_, group| step_group(group, dt_ms));
}

/// O passo das folhas que se nomeiam umas às outras.
fn step_group(pages: &mut [&mut ProjectPage], dt_ms: u64) {
    if let [page] = pages {
        return step_simulation(&mut page.doc, dt_ms);
    }
    let closes_loop = shares::is_loop(pages.iter().flat_map(|page| &page.doc.items));
    for ms in shares::of(closes_loop, &pages[0].doc.sim, dt_ms) {
        step_together(pages, closes_loop, ms);
    }
}

/// Se a folha não tem ar, óleo nem válvulas proporcionais. Esses ainda se acertam um pouco em cada
/// passagem, mesmo com tudo parado.
fn is_electric(sim: &SimState) -> bool {
    sim.fluids.dispositivos.is_empty() && sim.fluids.oleo.is_empty() && sim.drives.is_empty()
}

/// Um passo de todas as folhas, com o que cada uma recebe das outras.
fn step_together(pages: &mut [&mut ProjectPage], closes_loop: bool, dt_ms: u64) {
    let threads = threads_for(pages);
    let mut prev_snaps: Vec<ExternalSimContext> = (pages.iter())
        .map(|page| collect_page_sim_snapshot(page))
        .collect();

    // As passagens sem tempo repetem quase sempre a mesma rede.
    let done: Vec<Mutex<Done>> = pages.iter().map(|_| Mutex::default()).collect();
    // O que cada folha recebeu das outras na última passagem, se ela deixou as peças como as encontrou.
    // Com o mesmo de fora, a passagem seguinte parte do mesmo e dá o mesmo.
    let given: Vec<Mutex<Option<ExternalSimContext>>> =
        pages.iter().map(|_| Mutex::default()).collect();
    for pass in 0..4 {
        let pass_dt = if pass == 0 { dt_ms } else { 0 };
        let next_snaps = share_out(pages, threads, |i, page| {
            let ext = ExternalSimContext {
                closes_loop,
                ..from_the_others(&prev_snaps, i, pass > 0)
            };
            let (items, sim) = (&page.doc.items, &mut page.doc.sim);
            let mut given = given[i].lock().unwrap_or_else(PoisonError::into_inner);
            if given.as_ref() == Some(&ext) {
                sim.sim_tick_count = sim.sim_tick_count.saturating_add(1);
                return prev_snaps[i].clone();
            }
            let done = done[i].lock().unwrap_or_else(PoisonError::into_inner);
            let before = is_electric(sim).then(|| (sim.items.clone(), sim.sensors.clone()));
            step_remembering(items, sim, pass_dt, (Some(&ext), &done));
            let still =
                before.is_some_and(|(parts, sensors)| parts == sim.items && sensors == sim.sensors);
            *given = still.then_some(ext);
            collect_page_sim_snapshot(page)
        });

        if pass > 0 && next_snaps == prev_snaps {
            break;
        }
        prev_snaps = next_snaps;
    }

    // Só no fim: um motor alimentado por outra folha recebe a tensão numa das passagens sem tempo, e
    // um aparelho mede o que ela lá pôs.
    share_out(pages, threads, |_, page| {
        let (items, sim) = (&page.doc.items, &mut page.doc.sim);
        crate::sim::motors::turn_motor_shafts(items, sim, dt_ms);
        crate::sim::instruments::sheet::read(items, sim, dt_ms as f64 / 1000.0);
    });
}

#[cfg(test)]
mod tests;
