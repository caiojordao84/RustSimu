//! O que os cilindros já deixam atuado antes de a simulação começar, para a folha parada o mostrar.

use crate::base::tables::HashSet;

use super::cylinders::{cylinder_states, touches, CylinderState};
use crate::model::{ProjectPage, SimState};
use crate::symbols::held::can_show;
use crate::symbols::pneu::cilindro;

/// Marca em cada folha as peças que começam atuadas. Diz se alguma coisa mudou.
pub fn mark_held(pages: &mut [ProjectPage]) -> bool {
    let start = SimState::default();
    let by_page: Vec<Vec<CylinderState>> = (pages.iter())
        .map(|page| {
            let items = &page.doc.items;
            let mut found = cylinder_states(items, &start);
            // Os outros são os atuadores com eletroválvula, que começam sempre recolhidos.
            let begins = items.iter().filter_map(|i| {
                let ours = super::is_cylinder_class(i.symbol_id_or_slug()?);
                ours.then(|| u64::from(cilindro::inicio_pm(i)))
                    .or_else(|| super::native::cylinder_state(i, &start).map(|_| 0))
            });
            for (cylinder, at) in found.iter_mut().zip(begins) {
                (cylinder.pos_permille, cylinder.before) = (at, at);
            }
            found
        })
        .collect();
    let mut changed = false;
    for (n, page) in pages.iter_mut().enumerate() {
        // Primeiro os da folha, como a simulação os vê.
        let others = (by_page.iter().enumerate()).filter(|(k, _)| *k != n);
        let cylinders: Vec<CylinderState> = (by_page[n].iter())
            .chain(others.flat_map(|(_, c)| c))
            .cloned()
            .collect();
        let items = &page.doc.items;
        let held: HashSet<i32> = touches(items, &cylinders, &HashSet::default())
            .into_iter()
            .filter(|t| cylinders[t.cylinder].holds(t.spot, &items[t.item]))
            .map(|t| &items[t.item])
            .filter(|i| can_show(i))
            .map(|i| i.id)
            .collect();
        if page.doc.sim.held != held {
            page.doc.sim.held = held;
            changed = true;
        }
    }
    changed
}
