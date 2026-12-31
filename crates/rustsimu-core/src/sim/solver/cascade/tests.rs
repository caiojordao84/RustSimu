//! Acabar as voltas mais cedo não muda o resultado.

use std::path::Path;

use super::super::coils_at_start;
use super::*;
use crate::files::io;
use crate::sim::cache::NetworkCache;
use crate::sim::step_project;
use crate::sim::timers::collect_initial_timers;

/// Depois de uma conta assente, outra a partir dela dá pelo menos mais uma volta inteira: tem de ficar
/// tudo na mesma, até ao último algarismo.
#[test]
fn uma_volta_a_mais_nao_muda_nada() {
    for name in [
        "Estrela triângulo com inversão de rotação automático.toml",
        "Posição pneumática com carga.toml",
        "Fonte de 24 V com Filtro.toml",
        "Ciclo Eletropneumático.json",
    ] {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../Projetos")
            .join(name);
        let mut pages = io::load_project(&path).expect(name).pages;
        for step in 0..30 {
            if step == 10 {
                for page in &mut pages {
                    let momentary = (page.doc.items.iter())
                        .filter(|item| crate::sim::is_item_momentary(item))
                        .map(|item| item.id);
                    for id in momentary.collect::<Vec<_>>() {
                        crate::sim::press_component_on_sim(&mut page.doc, id);
                    }
                }
            }
            step_project(&mut pages, 0, true, 40);
            for page in &pages {
                let (items, mut sim) = (&page.doc.items, page.doc.sim.clone());
                let network = NetworkCache::get_or_build(items, &mut sim);
                let mut coils = coils_at_start(items, &sim);
                let timers = collect_initial_timers(items, &sim);
                let mut resolve = |sim: &mut SimState| {
                    let done = (None, &Done::default());
                    resolve_cascade_inner(items, sim, &network, &mut coils, &timers, done)
                };
                let first = resolve(&mut sim);
                let after = sim.clone();
                let second = resolve(&mut sim);
                assert!(first == second, "{name}, passo {step}: os potenciais");
                assert!(after == sim, "{name}, passo {step}: o estado das peças");
            }
        }
    }
}
