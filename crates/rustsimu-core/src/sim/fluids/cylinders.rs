//! Onde está cada cilindro, e os contactos que ele, o ar e os motores fecham.

use std::collections::{HashMap, HashSet};

use fluidos::contrato::CURSO_LIMIAR_PM;

use super::links::{
    deduced_switch, has_tag, normalized_tag, parse_tag, switch_side, tag_upper, Switch,
};
use crate::model::{ItemSimState, SchematicItem, SimState};
use crate::sim::solver::ExternalSimContext;
use crate::symbols::pneu::classe::fluidsim_class_of;
use crate::symbols::pneu::hidraulica;

/// Cilindro visto pela parte elétrica: posição e fins de curso que aciona.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CylinderState {
    pub tag: String,
    pub retracted_switch: String,
    pub extended_switch: String,
    /// `0` recuado, `1000` avançado.
    pub pos_permille: u64,
}

impl CylinderState {
    fn retracted(&self) -> bool {
        self.pos_permille <= u64::from(CURSO_LIMIAR_PM)
    }

    fn extended(&self) -> bool {
        self.pos_permille >= 1000 - u64::from(CURSO_LIMIAR_PM)
    }
}

pub(super) fn is_cylinder_class(classe: &str) -> bool {
    matches!(
        classe,
        "PAL1" | "PAL2" | hidraulica::CILINDRO_DUPLO | hidraulica::CILINDRO_SIMPLES
    )
}

/// Pressostato de ar (`PSW1`) ou conversor (`PEW`) com o contacto elétrico no próprio desenho.
pub fn has_drawn_pressure_contact(item: &SchematicItem) -> bool {
    fluidsim_class_of(item).is_some_and(|c| matches!(c.as_str(), "PSW1" | "PEW"))
}

pub(super) fn is_pressure_switch_class(classe: &str) -> bool {
    matches!(classe, "PSW1" | "PEW" | hidraulica::PRESSOSTATO)
}

/// Posição da haste, em milésimos do curso, se a peça for um cilindro do motor de fluidos
/// (que a guarda em `timer_elapsed_ms`).
pub fn cylinder_position(item: &SchematicItem, state: &ItemSimState) -> Option<u64> {
    fluidsim_class_of(item)
        .is_some_and(|c| is_cylinder_class(&c))
        .then_some(state.timer_elapsed_ms)
}

/// Cilindros da folha, com a posição do último passo.
pub fn cylinder_states(items: &[SchematicItem], sim: &SimState) -> Vec<CylinderState> {
    items
        .iter()
        .filter(|it| fluidsim_class_of(it).is_some_and(|c| is_cylinder_class(&c)))
        .map(|it| {
            let [retracted, extended] = it.fluid_links();
            CylinderState {
                tag: tag_upper(it),
                retracted_switch: normalized_tag(retracted),
                extended_switch: normalized_tag(extended),
                pos_permille: sim.get(it.id).timer_elapsed_ms,
            }
        })
        .collect()
}

/// TAGs dos pressostatos fechados na folha.
pub fn closed_pressure_switches(
    items: &[SchematicItem],
    sim: &SimState,
) -> impl Iterator<Item = String> {
    items
        .iter()
        .filter(|it| sim.is_active(it.id) && !it.tag.trim().is_empty())
        .filter(|it| fluidsim_class_of(it).is_some_and(|c| is_pressure_switch_class(&c)))
        .map(tag_upper)
        .collect::<Vec<_>>()
        .into_iter()
}

/// TAGs dos contactos desta folha acionados por cilindros e pressostatos, seus ou de outra folha.
///
/// Os vínculos explícitos do cilindro valem para qualquer contacto com essa TAG. Os deduzidos só
/// para fins de curso: com dois ou mais no mesmo cilindro, o de número mais baixo é o recuado e o
/// mais alto o avançado; sozinho, é o avançado, salvo se a TAG acabar em `0` ou `R`.
pub fn collect_triggers(
    items: &[SchematicItem],
    sim: &SimState,
    ext: Option<&ExternalSimContext>,
) -> HashSet<String> {
    let mut cylinders = cylinder_states(items, sim);
    let mut pressure: HashSet<String> = closed_pressure_switches(items, sim)
        .map(|t| normalized_tag(&t))
        .collect();
    if let Some(ext) = ext {
        cylinders.extend(ext.cylinders.iter().cloned());
        pressure.extend(ext.pressure_switches.iter().map(|t| normalized_tag(t)));
    }
    if cylinders.is_empty() && pressure.is_empty() {
        return HashSet::new();
    }

    let named: Vec<(i32, String)> = cylinders
        .iter()
        .enumerate()
        .filter(|(_, c)| c.retracted_switch.is_empty() && c.extended_switch.is_empty())
        .map(|(i, c)| (i as i32, c.tag.clone()))
        .collect();
    let mut triggers = HashSet::new();
    let mut deduced: HashMap<u32, Vec<Switch>> = HashMap::new();

    for item in items {
        let tag = tag_upper(item);
        let plain = normalized_tag(&tag);
        if plain.is_empty() || item.is_wire() || item.is_graphic() {
            continue;
        }
        let explicit: Vec<&CylinderState> = cylinders
            .iter()
            .filter(|c| c.retracted_switch == plain || c.extended_switch == plain)
            .collect();
        if !explicit.is_empty() {
            if explicit.iter().any(|c| {
                (c.retracted_switch == plain && c.retracted())
                    || (c.extended_switch == plain && c.extended())
            }) {
                triggers.insert(tag);
            }
            continue;
        }
        if pressure.contains(&plain) {
            triggers.insert(tag);
            continue;
        }
        if named.is_empty() {
            continue;
        }
        if let Some((c, switch)) = deduced_switch(item, &named) {
            deduced.entry(c).or_default().push(switch);
        }
    }

    for (c, switches) in deduced {
        let cylinder = &cylinders[c as usize];
        for switch in &switches {
            let on = match switch_side(switch, &switches) {
                Some(0) => cylinder.retracted(),
                Some(_) => cylinder.extended(),
                None => false,
            };
            if on {
                triggers.insert(switch.1.clone());
            }
        }
    }
    triggers
}

pub(super) fn match_cylinder(cilindros: &[(i32, String)], sensor_tag: &str) -> Option<u32> {
    let st_clean = sensor_tag.trim().trim_start_matches('-').to_uppercase();
    let st = parse_tag(&st_clean)?;

    // 1. Vínculo por grupo numérico (ex: 1S1 ↔ 1A1, 2S1 ↔ 2A1)
    if !st.prefix.is_empty() {
        for (id, ctag) in cilindros {
            let ct_clean = ctag.trim().trim_start_matches('-').to_uppercase();
            if let Some(ct) = parse_tag(&ct_clean) {
                if ct.prefix == st.prefix {
                    return Some(*id as u32);
                }
            }
        }
    }

    // 2. Vínculo por letra do atuador (ex: cilindro A, sensor A0 ou A1)
    for (id, ctag) in cilindros {
        let ct_clean = ctag.trim().trim_start_matches('-').to_uppercase();
        if let Some(ct) = parse_tag(&ct_clean) {
            if ct.letter == st.letter {
                return Some(*id as u32);
            }
        }
    }

    // 3. Vínculo por índice quando prefixos forem vazios (ex: -A1 ↔ -S1, A1 ↔ S1)
    if st.prefix.is_empty() && !st.index.is_empty() {
        for (id, ctag) in cilindros {
            let ct_clean = ctag.trim().trim_start_matches('-').to_uppercase();
            if let Some(ct) = parse_tag(&ct_clean) {
                if ct.prefix.is_empty() && (ct.index == st.index || ct.index.starts_with(st.index))
                {
                    return Some(*id as u32);
                }
            }
        }
    }

    // 4. Se só existe um cilindro na folha, associa diretamente
    if cilindros.len() == 1 {
        return Some(cilindros[0].0 as u32);
    }

    None
}

/// Há um motor elétrico a rodar com esta TAG, nesta folha ou noutra.
pub(super) fn electric_motor_running(
    tag: &str,
    items: &[SchematicItem],
    sim: &SimState,
    ext: Option<&ExternalSimContext>,
) -> bool {
    let wanted = normalized_tag(tag);
    running_electric_motors(items, sim).any(|t| normalized_tag(&t) == wanted)
        || ext.is_some_and(|e| has_tag(e.running_motors.iter(), tag))
}

/// TAGs dos motores elétricos a rodar na folha.
pub fn running_electric_motors<'a>(
    items: &'a [SchematicItem],
    sim: &'a SimState,
) -> impl Iterator<Item = String> + 'a {
    items
        .iter()
        .filter(|it| (1000..=1012).contains(&it.tipo) && sim.is_active(it.id))
        .map(tag_upper)
        .filter(|t| !t.is_empty())
}
