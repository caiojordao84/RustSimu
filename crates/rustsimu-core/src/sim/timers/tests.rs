use super::*;

#[test]
fn test_timer_preset_parsing() {
    let mut pins: [String; 9] = Default::default();
    pins[3] = "5.5".to_string();
    assert_eq!(timer_preset_ms(&pins, ""), 5500);

    pins[3] = "".to_string();
    assert_eq!(timer_preset_ms(&pins, "2.0"), 2000);

    // Fallback para 3 segundos se vazio ou inválido
    assert_eq!(timer_preset_ms(&pins, "abc"), 3000);
}

#[test]
fn test_timer_scale_multipliers() {
    let mut pins: [String; 9] = Default::default();
    pins[3] = "50".to_string();

    // Escala x10 Seg com total de 50s -> base 5.0
    pins[2] = "1".to_string();
    assert_eq!(timer_preset_ms(&pins, ""), 50000);
    assert_eq!(timer_scale_multiplier(&pins), TimerScaleMultiplier::X10);
    assert!((timer_base_value(&pins, "") - 5.0).abs() < 1e-6);

    // Escala x60 Seg com total de 300s -> base 5.0
    pins[2] = "2".to_string();
    pins[3] = "300".to_string();
    assert_eq!(timer_preset_ms(&pins, ""), 300000);
    assert_eq!(timer_scale_multiplier(&pins), TimerScaleMultiplier::X60);
    assert!((timer_base_value(&pins, "") - 5.0).abs() < 1e-6);

    // Escala x0.1 Seg com total de 0.5s -> base 5.0
    pins[2] = "3".to_string();
    pins[3] = "0.5".to_string();
    assert_eq!(timer_preset_ms(&pins, ""), 500);
    assert_eq!(timer_scale_multiplier(&pins), TimerScaleMultiplier::X0_1);
    assert!((timer_base_value(&pins, "") - 5.0).abs() < 1e-6);
}

#[test]
fn test_format_timer_seconds() {
    assert_eq!(format_timer_seconds(3.0), "3");
    assert_eq!(format_timer_seconds(8.5), "8.5");
    assert_eq!(format_timer_seconds(0.85), "0.85");
    assert_eq!(format_timer_seconds(0.5), "0.5");
    assert_eq!(format_timer_seconds(60.0), "60");
    assert_eq!(format_timer_seconds(0.05), "0.05");
}

#[test]
fn test_cyclic_timer_advance_and_phase_toggling() {
    let mut item = SchematicItem::new_symbol(1, 9004, 0, 0, "-KT1");
    item.subvariant = 2; // Cíclico
    item.pins = [
        "A1".to_string(),
        "A2".to_string(),
        "0".to_string(), // T_ON mult: x1s
        "2".to_string(), // T_ON efetivo: 2s (2000ms)
        "0".to_string(), // T_OFF mult: x1s
        "1".to_string(), // T_OFF efetivo: 1s (1000ms)
        String::new(),
        String::new(),
        String::new(),
    ];
    let doc_items = vec![item];

    let mut sim = SimState::default();
    let mut active = ActiveTimers::new();

    // Energiza o temporizador
    sim.get_mut(1).active = true;

    // No início (t=500ms): dentro do T_ON (0..2000ms) -> disparado
    advance_timers(&doc_items, &mut sim, 500, &mut active);
    assert_eq!(sim.get(1).timer_phase, 0);
    assert!(active.ton_triggered.contains("-KT1"));

    // Avança até 1500ms total -> ainda no T_ON
    advance_timers(&doc_items, &mut sim, 1000, &mut active);
    assert_eq!(sim.get(1).timer_phase, 0);
    assert!(active.ton_triggered.contains("-KT1"));

    // Avança mais 600ms (total 2100ms) -> entrou no T_OFF (2000..3000ms)
    advance_timers(&doc_items, &mut sim, 600, &mut active);
    assert_eq!(sim.get(1).timer_phase, 1);
    assert!(!active.ton_triggered.contains("-KT1"));

    // Avança mais 1000ms (total 3100ms) -> reiniciou o ciclo (3100 % 3000 = 100ms) -> volta a T_ON
    advance_timers(&doc_items, &mut sim, 1000, &mut active);
    assert_eq!(sim.get(1).timer_phase, 0);
    assert!(active.ton_triggered.contains("-KT1"));
}

#[test]
fn estado_do_temporizador_durante_a_simulacao() {
    let mut item = SchematicItem::new_symbol(1, 9004, 0, 0, "-KT1");
    item.pins[3] = "2".into();
    item.pins[5] = "1".into();
    let mut state = ItemSimState::default();
    assert_eq!(TimerStatus::of(&item, &state), Some(TimerStatus::Idle));
    state.active = true;
    state.timer_elapsed_ms = 500;
    let counting = TimerStatus::of(&item, &state).unwrap();
    assert_eq!(counting.text(AppLanguage::default()), "0.5 s / 2 s");
    state.timer_elapsed_ms = 2000;
    assert_eq!(TimerStatus::of(&item, &state), Some(TimerStatus::Done));

    // Cíclico: 2 s ligado e 1 s desligado; aos 2,5 s está a meio da pausa.
    item.subvariant = 2;
    state.timer_elapsed_ms = 2500;
    let cycle = TimerStatus::of(&item, &state).unwrap();
    assert_eq!(cycle.text(AppLanguage::default()), "T_OFF 0.5 s / 1 s");
    let (period, freq, duty) = cycle_summary(2.0, 1.0);
    assert_eq!(
        (period, (freq * 1000.0).round(), duty.round()),
        (3.0, 333.0, 67.0)
    );

    // Ao repouso: ligado mantém; desligado conta o que falta.
    item.tipo = 9005;
    item.subvariant = 0;
    assert_eq!(TimerStatus::of(&item, &state), Some(TimerStatus::Held));
    state.active = false;
    state.timer_elapsed_ms = 1500;
    let off = TimerStatus::of(&item, &state).unwrap();
    assert_eq!(
        off,
        TimerStatus::Counting {
            elapsed: 0.5,
            total: 2.0
        }
    );

    reset_timer(&mut state);
    assert_eq!(TimerStatus::of(&item, &state), Some(TimerStatus::Idle));
    item.tipo = 9000;
    assert_eq!(TimerStatus::of(&item, &state), None);
}
