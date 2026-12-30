//! Um projeto com várias folhas, em que uma bobina comanda os contactos das outras.

use super::{step_simulation, step_simulation_state_with_context, ExternalSimContext};
use crate::model::network::Level;
use crate::model::{Potential, ProjectPage, SchematicItem};
use crate::sim::timers::collect_initial_timers;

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
            9000..=9003 | 9014 | 9016 | 9040..=9043 | 1070..=1076 if s.active => {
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
    snap.coil_volts.clone_from(&page.doc.sim.coil_volts);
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
    let mut ext = ExternalSimContext::default();
    for (j, snap) in snaps.iter().enumerate() {
        if j == i {
            continue;
        }
        ext.coils.extend(snap.coils.iter().cloned());
        ext.coil_volts
            .extend(snap.coil_volts.iter().map(|(t, v)| (t.clone(), *v)));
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

/// Faz `work` a cada folha e devolve os resultados por ordem. Nenhuma depende das outras: num
/// projeto grande calculam-se várias ao mesmo tempo, com o mesmo resultado.
fn each_page<T: Send>(
    pages: &mut [ProjectPage],
    work: impl Fn(usize, &mut ProjectPage) -> T + Sync,
) -> Vec<T> {
    let threads = threads_for(pages);
    if threads < 2 {
        return (pages.iter_mut().enumerate())
            .map(|(i, page)| work(i, page))
            .collect();
    }
    let mut done: Vec<Option<T>> = pages.iter().map(|_| None).collect();
    let left = std::sync::Mutex::new(pages.iter_mut().zip(&mut done).enumerate());
    let share = || loop {
        let next = left.lock().ok().and_then(|mut left| left.next());
        let Some((i, (page, done))) = next else {
            return;
        };
        *done = Some(work(i, page));
    };
    std::thread::scope(|s| {
        (1..threads).for_each(|_| drop(s.spawn(share)));
        share();
    });
    done.into_iter().flatten().collect()
}

/// Quantas threads valem a pena: numa página do navegador não as há, e um projeto pequeno acaba antes
/// de elas começarem.
fn threads_for(pages: &[ProjectPage]) -> usize {
    const SMALL: usize = 600;
    let items: usize = pages.iter().map(|page| page.doc.items.len()).sum();
    if cfg!(target_arch = "wasm32") || items < SMALL {
        return 1;
    }
    static CORES: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    let cores = CORES.get_or_init(|| std::thread::available_parallelism().map_or(1, |n| n.get()));
    pages.len().min(cores / 2).min(6)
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

    let mut prev_snaps: Vec<ExternalSimContext> =
        pages.iter().map(collect_page_sim_snapshot).collect();

    for pass in 0..4 {
        let pass_dt = if pass == 0 { dt_ms } else { 0 };
        let next_snaps = each_page(pages, |i, page| {
            let ext = from_the_others(&prev_snaps, i, pass > 0);
            let (items, sim) = (&page.doc.items, &mut page.doc.sim);
            step_simulation_state_with_context(items, sim, pass_dt, Some(&ext));
            collect_page_sim_snapshot(page)
        });

        if pass > 0 && next_snaps == prev_snaps {
            break;
        }
        prev_snaps = next_snaps;
    }

    // Só no fim: um motor alimentado por outra folha recebe a tensão numa das passagens sem tempo, e
    // um aparelho mede o que ela lá pôs.
    each_page(pages, |_, page| {
        let (items, sim) = (&page.doc.items, &mut page.doc.sim);
        crate::sim::motors::turn_motor_shafts(items, sim, dt_ms);
        crate::sim::instruments::sheet::read(items, sim, dt_ms as f64 / 1000.0);
    });
}
