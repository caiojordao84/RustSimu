//! Uma folha elétrica que não recebe nada de novo das outras não precisa de repetir a conta.

use std::path::Path;

use super::*;
use crate::files::io;

#[test]
fn repetir_sem_tempo_nem_novidades_da_o_mesmo() {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Projetos/Ciclo Eletropneumático.json");
    let electric = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../Projetos/Estrela triângulo com inversão de rotação automático.toml");
    // Duas folhas elétricas que se nomeiam (as mesmas TAGs) e as de um ciclo com ar.
    let mut pages = io::load_project(&electric).expect("elétrico").pages;
    pages.extend(io::load_project(&electric).expect("elétrico").pages);
    pages.extend(io::load_project(&path).expect("ciclo").pages);
    let mut seen = 0;
    for step in 0..20 {
        if step % 5 == 2 {
            for page in &mut pages {
                let momentary = (page.doc.items.iter())
                    .filter(|item| crate::sim::is_item_momentary(item))
                    .map(|item| item.id);
                for id in momentary.collect::<Vec<_>>() {
                    crate::sim::press_component_on_sim(&mut page.doc, id);
                }
            }
        }
        step_simulation_pages(&mut pages, 40);
        let snaps: Vec<_> = pages.iter().map(collect_page_sim_snapshot).collect();
        for (i, page) in pages.iter().enumerate() {
            let mut sim = page.doc.sim.clone();
            if !is_electric(&sim) {
                continue;
            }
            let ext = from_the_others(&snaps, i, true);
            let pass = |sim: &mut SimState| {
                step_remembering(&page.doc.items, sim, 0, (Some(&ext), &Done::default()));
            };
            pass(&mut sim);
            let still = page.doc.sim.items == sim.items && page.doc.sim.sensors == sim.sensors;
            if !still {
                continue;
            }
            let mut again = sim.clone();
            pass(&mut again);
            again.sim_tick_count = sim.sim_tick_count;
            assert!(again == sim, "passo {step}, folha {i}");
            seen += 1;
        }
    }
    assert!(seen >= 40, "só {seen} folhas elétricas");
}
