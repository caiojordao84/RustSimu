use super::*;

#[test]
fn test_protective_device_poles_mapping() {
    assert_eq!(protective_device_poles(5000), &[(0, 1)]);
    assert_eq!(protective_device_poles(6002), &[(0, 2), (1, 3)]);
    assert_eq!(protective_device_poles(6008), &[(0, 2), (1, 3)]);
    assert_eq!(protective_device_poles(5003), &[(0, 3), (1, 4), (2, 5)]);
    assert_eq!(
        protective_device_poles(6004),
        &[(0, 4), (1, 5), (2, 6), (3, 7)]
    );
    assert_eq!(protective_device_poles(9999), &[]);
}

#[test]
fn test_qet_classification_rules() {
    assert!(is_qet_switch_or_button("main_switch"));
    assert!(is_qet_switch_or_button("push_button_no"));
    assert!(!is_qet_switch_or_button("power_supply_dc"));

    assert!(is_qet_splitter_or_passive("distributor_block"));
    assert!(is_qet_connector_or_terminal("terminal_block_2p"));
    assert!(is_qet_load("ac_motor_3phase"));
    assert!(is_qet_source_dc_pos("battery_12v"));
    assert!(is_qet_source_ground("earth_ground"));
}

#[test]
fn test_pneumatic_valves_momentary_vs_latching() {
    use crate::model::SchematicItem;

    let mut btn_item = SchematicItem::new_symbol(10, 20000, 0, 0, "-V1");
    btn_item.symbol_id = Some("PVWM1".to_string()); // Botão pulsador 3/2

    let mut sel_item = SchematicItem::new_symbol(20, 20000, 0, 0, "-V2");
    sel_item.symbol_id = Some("PVWM8".to_string()); // Seletor bi-estável 5/2

    assert!(is_item_momentary(&btn_item));
    assert!(!is_item_momentary(&sel_item));
    assert!(is_item_manual(&btn_item));
    assert!(is_item_manual(&sel_item));

    let items = vec![btn_item.clone(), sel_item.clone()];
    let mut sim = SimState::default();

    // Pressiona o botão
    press_component_on_sim_state(&items, &mut sim, 10);
    assert!(sim.get(10).manual_latched);

    // Solta o botão -> retorna para repouso
    release_component_on_sim_state(&items, &mut sim, 10);
    assert!(!sim.get(10).manual_latched);

    // Clica no seletor -> comuta e retém
    press_component_on_sim_state(&items, &mut sim, 20);
    assert!(sim.get(20).manual_latched);
    release_component_on_sim_state(&items, &mut sim, 20);
    assert!(sim.get(20).manual_latched); // Permanece acionado!

    // Clica novamente no seletor -> retorna para repouso
    press_component_on_sim_state(&items, &mut sim, 20);
    assert!(!sim.get(20).manual_latched);
}
