//! Temporizadores, contadores, telerruptores e o passo da simulação.

use crate::comum::{pin, wire_between};
use rustsimu_core::model::{DocumentSettings, SchematicDocument, SchematicItem};
use rustsimu_core::sim::{
    press_component_on_sim, release_component_on_sim, step_simulation, weekly_timer_is_on,
};

#[test]
fn passo_da_simulacao_segundo_a_velocidade() {
    let mut s = DocumentSettings::default();
    assert_eq!(s.sim_tick_period_ms(), 40);
    assert_eq!(s.raw_cade_timer_ms(), 982);
    s.sim_speed = 50;
    assert_eq!(s.raw_cade_timer_ms(), 100);
    assert_eq!(s.sim_tick_period_ms(), 100);
    s.sim_speed = 60;
    assert_eq!(s.raw_cade_timer_ms(), 10);
}

#[test]
fn contactos_temporizados_7010_a_7015() {
    let mut doc = SchematicDocument::default();
    let src = SchematicItem::new_symbol(1, 3003, 30, 30, "");
    let s1 = SchematicItem::new_symbol(2, 8000, 30, 60, "-S1");
    let mut kt_tof = SchematicItem::new_symbol(3, 9005, 30, 120, "-KT1");
    kt_tof.value = "0.2".to_string(); // 200ms TOF

    let c_tof_no = SchematicItem::new_symbol(4, 7010, 120, 60, "-KT1");
    let h_tof = SchematicItem::new_symbol(5, 9008, 120, 150, "-H1");

    let mut kt_both = SchematicItem::new_symbol(6, 9006, 210, 120, "-KT2");
    kt_both.value = "0.1".to_string(); // 100ms TON
    kt_both.pins[5] = "0.2".to_string(); // 200ms TOF (lido em pins[5])
    let c_both_no = SchematicItem::new_symbol(7, 7012, 300, 60, "-KT2");
    let h_both = SchematicItem::new_symbol(8, 9008, 300, 150, "-H2");

    doc.items.extend([
        src,
        s1,
        kt_tof,
        c_tof_no,
        h_tof,
        kt_both,
        c_both_no,
        h_both,
        wire_between(10, 4000, pin(3003, 30, 30, 0), pin(8000, 30, 60, 0)),
        wire_between(11, 4000, pin(8000, 30, 60, 1), pin(9005, 30, 120, 0)),
        wire_between(12, 4009, pin(3003, 30, 30, 1), pin(9005, 30, 120, 1)),
        wire_between(13, 4000, pin(3003, 30, 30, 0), pin(7010, 120, 60, 1)),
        wire_between(14, 4000, pin(7010, 120, 60, 3), pin(9008, 120, 150, 0)),
        wire_between(15, 4009, pin(3003, 30, 30, 1), pin(9008, 120, 150, 1)),
        wire_between(16, 4000, pin(8000, 30, 60, 1), pin(9006, 210, 120, 0)),
        wire_between(17, 4009, pin(3003, 30, 30, 1), pin(9006, 210, 120, 1)),
        wire_between(18, 4000, pin(3003, 30, 30, 0), pin(7012, 300, 60, 0)),
        wire_between(19, 4000, pin(7012, 300, 60, 1), pin(9008, 300, 150, 0)),
        wire_between(20, 4009, pin(3003, 30, 30, 1), pin(9008, 300, 150, 1)),
    ]);

    press_component_on_sim(&mut doc, 2);
    step_simulation(&mut doc, 40);
    assert!(
        doc.sim.get(5).active,
        "TOF 7010 fecha imediatamente ao energizar"
    );
    assert!(!doc.sim.get(8).active, "TON+TOF 7013 aguarda atraso ON");

    step_simulation(&mut doc, 100);
    assert!(doc.sim.get(8).active, "TON+TOF 7013 fecha apos T_ON");

    // Solta S1 -> ambos entram em atraso na desenergizacao (200ms)
    release_component_on_sim(&mut doc, 2);
    step_simulation(&mut doc, 50);
    assert!(
        doc.sim.get(5).active,
        "TOF mantem saida ligada antes de vencer T_OFF"
    );
    assert!(
        doc.sim.get(8).active,
        "TON+TOF mantem saida ligada durante T_OFF"
    );

    step_simulation(&mut doc, 200);
    assert!(!doc.sim.get(5).active, "TOF desliga apos T_OFF");
    assert!(!doc.sim.get(8).active, "TON+TOF desliga apos T_OFF");
}

#[test]
fn biestavel_telerruptor_horario_e_contador() {
    let mut doc = SchematicDocument::default();
    let src = SchematicItem::new_symbol(1, 3003, 0, 0, "");
    let s_set = SchematicItem::new_symbol(2, 8000, 30, 60, "-SS");
    let s_rst = SchematicItem::new_symbol(3, 8000, 90, 60, "-SR");
    let bist = SchematicItem::new_symbol(4, 9001, 30, 120, "-KB1");

    let s_tel = SchematicItem::new_symbol(5, 8000, 150, 60, "-ST");
    let tel = SchematicItem::new_symbol(6, 9002, 150, 120, "-KTEL");

    let s_cnt = SchematicItem::new_symbol(7, 8000, 210, 60, "-SC");
    let s_crst = SchematicItem::new_symbol(8, 8000, 240, 60, "-SCR");
    let mut cnt = SchematicItem::new_symbol(9, 9016, 210, 120, "-KC1");
    cnt.value = "2".to_string();

    // Horario semanal 08:00-18:00 (todos os dias)
    let mut wk = SchematicItem::new_symbol(10, 9014, 300, 120, "-KW1");
    wk.pins[2] = "1111111".to_string();
    wk.pins[3] = "08:00".to_string();
    wk.pins[4] = "18:00".to_string();
    let c_wk = SchematicItem::new_symbol(11, 7000, 300, 180, "-KW1");

    // Piloto pisca-pisca 9009
    let blink = SchematicItem::new_symbol(12, 9009, 360, 120, "-HB");

    doc.items.extend([
        src,
        s_set,
        s_rst,
        bist,
        s_tel,
        tel,
        s_cnt,
        s_crst,
        cnt,
        wk,
        c_wk,
        blink,
        // 9001 Set/Reset (roteando A2/A4 pelo fundo em y=132 para nao cruzar A3 em y=120)
        wire_between(20, 4000, pin(3003, 0, 0, 0), pin(8000, 30, 60, 0)),
        wire_between(21, 4000, pin(8000, 30, 60, 1), pin(9001, 30, 120, 0)),
        wire_between(22, 4009, pin(3003, 0, 0, 1), pin(9001, 30, 120, 1)),
        wire_between(23, 4000, pin(3003, 0, 0, 0), pin(8000, 90, 60, 0)),
        wire_between(24, 4000, pin(8000, 90, 60, 1), pin(9001, 30, 120, 2)),
        wire_between(25, 4009, pin(9001, 30, 120, 1), pin(9001, 30, 120, 3)),
        // 9002 Telerruptor
        wire_between(26, 4000, pin(3003, 0, 0, 0), pin(8000, 150, 60, 0)),
        wire_between(27, 4000, pin(8000, 150, 60, 1), pin(9002, 150, 120, 0)),
        wire_between(28, 4009, pin(3003, 0, 0, 1), pin(9002, 150, 120, 1)),
        // 9016 Contador (roteando R2 pelo fundo de A2->R2 sem cruzar R1)
        wire_between(29, 4000, pin(3003, 0, 0, 0), pin(8000, 210, 60, 0)),
        wire_between(30, 4000, pin(8000, 210, 60, 1), pin(9016, 210, 120, 0)),
        wire_between(31, 4009, pin(3003, 0, 0, 1), pin(9016, 210, 120, 1)),
        wire_between(32, 4000, pin(3003, 0, 0, 0), pin(8000, 240, 60, 0)),
        wire_between(33, 4000, pin(8000, 240, 60, 1), pin(9016, 210, 120, 2)),
        wire_between(34, 4009, pin(9016, 210, 120, 1), pin(9016, 210, 120, 3)),
        // 9009 Pisca
        wire_between(35, 4000, pin(3003, 0, 0, 0), pin(9009, 360, 120, 0)),
        wire_between(36, 4009, pin(3003, 0, 0, 1), pin(9009, 360, 120, 1)),
    ]);

    // 1. Biestavel 9001: pulso Set mantem ligado mesmo apos soltar
    press_component_on_sim(&mut doc, 2);
    step_simulation(&mut doc, 40);
    assert!(doc.sim.get(4).latched_coil && doc.sim.get(4).active);
    release_component_on_sim(&mut doc, 2);
    step_simulation(&mut doc, 40);
    assert!(doc.sim.get(4).active, "Biestavel mantem apos soltar Set");
    press_component_on_sim(&mut doc, 3);
    step_simulation(&mut doc, 40);
    assert!(!doc.sim.get(4).active, "Biestavel desliga ao acionar Reset");

    // 2. Telerruptor 9002: alterna a cada borda de subida
    press_component_on_sim(&mut doc, 5);
    step_simulation(&mut doc, 40);
    assert!(doc.sim.get(6).active, "1o pulso liga telerruptor");
    release_component_on_sim(&mut doc, 5);
    step_simulation(&mut doc, 40);
    assert!(doc.sim.get(6).active, "Permanece ligado ao soltar");
    press_component_on_sim(&mut doc, 5);
    step_simulation(&mut doc, 40);
    assert!(!doc.sim.get(6).active, "2o pulso desliga telerruptor");

    // 3. Contador 9016 (preset=2): 2 pulsos -> ativo; reset -> 0
    press_component_on_sim(&mut doc, 7);
    step_simulation(&mut doc, 40);
    assert_eq!(doc.sim.get(9).counter_value, 1);
    assert!(!doc.sim.get(9).active);
    release_component_on_sim(&mut doc, 7);
    step_simulation(&mut doc, 40);
    press_component_on_sim(&mut doc, 7);
    step_simulation(&mut doc, 40);
    assert_eq!(doc.sim.get(9).counter_value, 2);
    assert!(doc.sim.get(9).active, "Contador ativa ao atingir preset 2");
    release_component_on_sim(&mut doc, 7);
    press_component_on_sim(&mut doc, 8);
    step_simulation(&mut doc, 40);
    assert_eq!(doc.sim.get(9).counter_value, 0);
    assert!(!doc.sim.get(9).active);

    // 4. Horario semanal 9014 + Pisca-pisca 9009
    doc.sim.sim_clock_minutes = 9 * 60; // 09:00 ON
    step_simulation(&mut doc, 40);
    assert!(weekly_timer_is_on(&doc.items[9], doc.sim.sim_clock_minutes));
    assert!(doc.sim.get(10).active && doc.sim.get(11).active);
    doc.sim.sim_clock_minutes = 20 * 60; // 20:00 OFF
    step_simulation(&mut doc, 40);
    assert!(!doc.sim.get(10).active && !doc.sim.get(11).active);

    // Pisca 9009 alterna timer_phase a cada 500ms
    doc.sim.get_mut(12).timer_elapsed_ms = 0;
    doc.sim.get_mut(12).timer_phase = 0;
    let p_before = doc.sim.get(12).timer_phase;
    step_simulation(&mut doc, 520);
    assert_ne!(doc.sim.get(12).timer_phase, p_before);
}
