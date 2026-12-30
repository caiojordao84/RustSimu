//! As regras de cada tipo de peça: se conduz, se protege, como se comanda e quando dispara.

pub mod fuses;
mod kinds;
mod protection;
pub mod regulated;

use crate::model::{SchematicDocument, SchematicItem, SimState};

pub use kinds::{
    has_any_token, is_circuit_breaker, is_contactor_breaker, is_fuse, is_item_manual,
    is_item_momentary, is_momentary_button, is_qet_connector_or_terminal, is_qet_load,
    is_qet_source_dc_pos, is_qet_source_ground, is_qet_splitter_or_passive,
    is_qet_switch_or_button, matches_label,
};
pub use protection::{
    detect_and_trip_protective_devices, detect_and_trip_rcd_earth_leakage, protective_device_poles,
    trigger_pop_overvoltage, trigger_pop_overvoltage_state, trigger_rcd_test,
    trigger_rcd_test_state,
};

/// Define o setpoint de frequência (`Hz * 10`) ou tensão (`V * 10`) de um drive (`1054..=1061`).
pub fn set_drive_setpoint_state(sim: &mut SimState, item_id: i32, tenths: i32) {
    let s = sim.get_mut(item_id);
    s.drive_setpoint_tenths = tenths;
    s.drive_setpoint_custom = true;
}

pub fn set_drive_setpoint(doc: &mut SchematicDocument, item_id: i32, tenths: i32) {
    set_drive_setpoint_state(&mut doc.sim, item_id, tenths);
}

/// Define o comando manual de sentido/parada (`0=Auto, 1=Avanço, 2=Reverso, 3=Parado`) no popup ao vivo do drive.
pub fn set_drive_direction_state(sim: &mut SimState, item_id: i32, mode: u8) {
    let s = sim.get_mut(item_id);
    s.switch_pos = mode.min(3);
}

pub fn set_drive_direction(doc: &mut SchematicDocument, item_id: i32, mode: u8) {
    set_drive_direction_state(&mut doc.sim, item_id, mode);
}

/// Aciona um componente ao pressionar o botão esquerdo do mouse durante a simulação:
/// - Para botões pulsadores momentâneos, define o estado como pressionado (`true`).
/// - Para chaves seletoras/interruptores bi-estáveis, disjuntores e relés térmicos, alterna o estado (`!manual_latched`).
pub fn press_component_on_sim_state(items: &[SchematicItem], sim: &mut SimState, clicked_id: i32) {
    let Some(idx) = items.iter().position(|i| i.id == clicked_id) else {
        return;
    };
    let tag = items[idx].tag.trim().to_uppercase();
    let tipo = items[idx].tipo;

    if is_item_momentary(&items[idx]) {
        sim.get_mut(clicked_id).manual_latched = true;
        if !tag.is_empty() {
            for item in items {
                let same_group = if tipo == 8023 {
                    matches!(item.tipo, 8000..=8015 | 8023 | 8030..=8034)
                } else {
                    is_item_momentary(item)
                };
                if same_group && item.tag.trim().eq_ignore_ascii_case(&tag) {
                    sim.get_mut(item.id).manual_latched = true;
                }
            }
        }
        return;
    }

    toggle_component_on_click_state(items, sim, clicked_id);
}

pub fn press_component_on_sim(doc: &mut SchematicDocument, clicked_id: i32) {
    press_component_on_sim_state(&doc.items, &mut doc.sim, clicked_id);
}

/// Solta um botão pulsador momentâneo ao liberar o botão esquerdo do mouse,
/// fazendo-o retornar imediatamente ao seu estado de repouso original (`false`).
pub fn release_component_on_sim_state(
    items: &[SchematicItem],
    sim: &mut SimState,
    released_id: i32,
) {
    let Some(idx) = items.iter().position(|i| i.id == released_id) else {
        return;
    };
    if !is_item_momentary(&items[idx]) {
        return;
    }
    let tag = items[idx].tag.trim().to_uppercase();
    let tipo = items[idx].tipo;
    sim.get_mut(released_id).manual_latched = false;
    if !tag.is_empty() {
        for item in items {
            let same_group = if tipo == 8023 {
                matches!(item.tipo, 8000..=8015 | 8023 | 8030..=8034)
            } else {
                is_item_momentary(item)
            };
            if same_group && item.tag.trim().eq_ignore_ascii_case(&tag) {
                sim.get_mut(item.id).manual_latched = false;
            }
        }
    }
}

pub fn release_component_on_sim(doc: &mut SchematicDocument, released_id: i32) {
    release_component_on_sim_state(&doc.items, &mut doc.sim, released_id);
}

/// Dispara ou rearma um contactor disjuntor, com os polos da mesma etiqueta.
fn set_contactor_trip(items: &[SchematicItem], sim: &mut SimState, id: i32, tripped: bool) {
    let tag = items
        .iter()
        .find(|i| i.id == id)
        .map_or("", |i| i.tag.trim());
    for item in items.iter().filter(|i| is_contactor_breaker(i)) {
        if item.id == id || (!tag.is_empty() && item.tag.trim().eq_ignore_ascii_case(tag)) {
            let s = sim.get_mut(item.id);
            s.manual_latched = tripped;
            s.fault = tripped;
            if tripped {
                s.active = false;
            }
        }
    }
}

/// Alterna o estado manual de um componente clicado durante a simulação
/// (disjuntores, chaves, botões pulsadores, comutadores 3 posições, relés térmicos) e sincroniza irmãos com a mesma tag.
pub fn toggle_component_on_click_state(
    items: &[SchematicItem],
    sim: &mut SimState,
    clicked_id: i32,
) {
    let Some(idx) = items.iter().position(|i| i.id == clicked_id) else {
        return;
    };
    let tag = items[idx].tag.trim().to_uppercase();
    let tipo = items[idx].tipo;

    if !is_item_manual(&items[idx]) {
        return;
    }

    if is_contactor_breaker(&items[idx]) {
        let tripped = !sim.get(clicked_id).manual_latched;
        set_contactor_trip(items, sim, clicked_id, tripped);
        return;
    }

    if matches!(tipo, 8020 | 8021) {
        let positions = if tipo == 8020 { 3 } else { 4 };
        let next_pos = (sim.get(clicked_id).switch_pos + 1) % positions;
        let active = next_pos != 0;
        {
            let s = sim.get_mut(clicked_id);
            s.switch_pos = next_pos;
            s.manual_latched = active;
            s.fault = false;
        }
        if !tag.is_empty() {
            for item in items {
                if item.tipo == tipo && item.tag.trim().eq_ignore_ascii_case(&tag) {
                    let s = sim.get_mut(item.id);
                    s.switch_pos = next_pos;
                    s.manual_latched = active;
                    s.fault = false;
                }
            }
        }
        return;
    }

    let new_state = !sim.get(clicked_id).manual_latched;
    {
        let s = sim.get_mut(clicked_id);
        s.manual_latched = new_state;
        s.blown_poles = 0;
        if new_state {
            s.fault = false;
        }
    }

    if !tag.is_empty() {
        for item in items {
            let is_match = if tipo == 8023 {
                matches!(item.tipo, 8000..=8015 | 8023 | 8030..=8034)
            } else {
                is_item_manual(item) && !is_contactor_breaker(item)
            };
            if item.tag.trim().eq_ignore_ascii_case(&tag) && is_match {
                let s = sim.get_mut(item.id);
                s.manual_latched = new_state;
                s.blown_poles = 0;
                if new_state {
                    s.fault = false;
                }
            }
        }
    }
}

/// Define explicitamente o estado manual (`pressed`) de todos os botões/chaves/disjuntores com a `tag` informada.
pub fn set_manual_by_tag_state(
    items: &[SchematicItem],
    sim: &mut SimState,
    tag: &str,
    pressed: bool,
) {
    let target = tag.trim();
    for item in items {
        if item.tag.trim().eq_ignore_ascii_case(target)
            && is_item_manual(item)
            && !is_contactor_breaker(item)
        {
            let s = sim.get_mut(item.id);
            s.manual_latched = pressed;
            s.blown_poles = 0;
            if pressed {
                s.fault = false;
            }
        }
    }
}

pub fn set_manual_by_tag(doc: &mut SchematicDocument, tag: &str, pressed: bool) {
    set_manual_by_tag_state(&doc.items, &mut doc.sim, tag, pressed);
}

#[cfg(test)]
mod tests;
