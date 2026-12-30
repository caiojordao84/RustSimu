//! A simulação de comando e potência, e a ligação ao cálculo do ar e do óleo.

pub mod actuators;
pub mod cache;
pub mod commands;
pub mod detectors;
pub mod drives;
pub mod fluids;
pub mod graph;
pub mod instruments;
pub mod measures;
mod motors;
pub mod rules;
pub mod solver;
mod start;
pub mod timers;

pub use cache::NetworkCache;
pub use graph::{build_network_graph, point_on_segment};
pub use rules::{
    detect_and_trip_protective_devices, detect_and_trip_rcd_earth_leakage, has_any_token,
    is_circuit_breaker, is_fuse, is_item_manual, is_item_momentary, is_momentary_button,
    is_qet_connector_or_terminal, is_qet_load, is_qet_source_dc_pos, is_qet_source_ground,
    is_qet_splitter_or_passive, is_qet_switch_or_button, matches_label, press_component_on_sim,
    press_component_on_sim_state, protective_device_poles, release_component_on_sim,
    release_component_on_sim_state, set_drive_direction, set_drive_direction_state,
    set_drive_setpoint, set_drive_setpoint_state, set_manual_by_tag, set_manual_by_tag_state,
    toggle_component_on_click_state, trigger_pop_overvoltage, trigger_pop_overvoltage_state,
    trigger_rcd_test, trigger_rcd_test_state,
};
pub use solver::{
    has_voltage_diff, simulated_pages, step_project, step_simulation, step_simulation_pages,
    step_simulation_state, step_simulation_state_with_context, ExternalSimContext,
};
pub use timers::{
    advance_timers, collect_initial_timers, format_timer_seconds, timer_base_value,
    timer_off_base_value, timer_off_preset_ms, timer_off_scale_multiplier, timer_preset_ms,
    timer_scale_multiplier, weekly_timer_is_on, ActiveTimers, TimerScaleMultiplier,
};
