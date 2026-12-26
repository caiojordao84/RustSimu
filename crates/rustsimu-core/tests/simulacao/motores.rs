//! Motores e o que os comanda: arrancadores, variadores e relés eletrónicos.

use crate::comum::{pin, wire_between};
use rustsimu_core::model::{MotorMode, SchematicDocument, SchematicItem};
use rustsimu_core::sim::{
    press_component_on_sim, release_component_on_sim, set_drive_direction, set_drive_setpoint,
    step_simulation,
};

#[test]
fn dahlander_rotor_bobinado_e_duas_velocidades() {
    // 1. Dahlander 1003: Baixa Vel (1U-1V-1W) vs Alta Vel (2U-2V-2W com 1U-1V-1W em estrela)
    let mut doc_dah_low = SchematicDocument::default();
    doc_dah_low.items.extend([
        SchematicItem::new_symbol(1, 3004, 30, 0, ""),
        SchematicItem::new_symbol(2, 1003, 30, 60, "-M1"),
        wire_between(10, 4000, pin(3004, 30, 0, 0), pin(1003, 30, 60, 0)),
        wire_between(11, 4000, pin(3004, 30, 0, 1), pin(1003, 30, 60, 1)),
        wire_between(12, 4000, pin(3004, 30, 0, 2), pin(1003, 30, 60, 2)),
    ]);
    step_simulation(&mut doc_dah_low, 40);
    assert!(doc_dah_low.sim.get(2).active);
    assert_eq!(doc_dah_low.sim.get(2).motor_mode, MotorMode::LowSpeed);

    let mut doc_dah_high = SchematicDocument::default();
    doc_dah_high.items.extend([
        SchematicItem::new_symbol(1, 3004, 150, 120, ""),
        SchematicItem::new_symbol(2, 1003, 30, 60, "-M1"),
        // Ponte estrela em 1U-1V-1W
        wire_between(10, 4000, pin(1003, 30, 60, 0), pin(1003, 30, 60, 1)),
        wire_between(11, 4000, pin(1003, 30, 60, 1), pin(1003, 30, 60, 2)),
        // Alimenta 2U-2V-2W por baixo (sem cruzar 1U-1V-1W)
        wire_between(12, 4000, pin(3004, 150, 120, 0), pin(1003, 30, 60, 4)),
        wire_between(13, 4000, pin(3004, 150, 120, 1), pin(1003, 30, 60, 5)),
        wire_between(14, 4000, pin(3004, 150, 120, 2), pin(1003, 30, 60, 6)),
    ]);
    step_simulation(&mut doc_dah_high, 40);
    assert!(doc_dah_high.sim.get(2).active);
    assert_eq!(doc_dah_high.sim.get(2).motor_mode, MotorMode::HighSpeed);

    // 2. Rotor Bobinado 1004: partida via banco de resistencias 1051 -> RotorStart vs curto direto -> RotorShorted
    let mut doc_rot = SchematicDocument::default();
    doc_rot.items.extend([
        SchematicItem::new_symbol(1, 3004, 30, 0, ""),
        SchematicItem::new_symbol(2, 1004, 30, 60, "-M2"),
        SchematicItem::new_symbol(3, 1051, 30, 150, "-R1"),
        wire_between(10, 4000, pin(3004, 30, 0, 0), pin(1004, 30, 60, 0)),
        wire_between(11, 4000, pin(3004, 30, 0, 1), pin(1004, 30, 60, 1)),
        wire_between(12, 4000, pin(3004, 30, 0, 2), pin(1004, 30, 60, 2)),
        // K-L-M ao banco 1051 em estrela
        wire_between(13, 4000, pin(1004, 30, 60, 4), pin(1051, 30, 150, 0)),
        wire_between(14, 4000, pin(1004, 30, 60, 5), pin(1051, 30, 150, 1)),
        wire_between(15, 4000, pin(1004, 30, 60, 6), pin(1051, 30, 150, 2)),
        wire_between(16, 4000, pin(1051, 30, 150, 3), pin(1051, 30, 150, 4)),
        wire_between(17, 4000, pin(1051, 30, 150, 4), pin(1051, 30, 150, 5)),
    ]);
    step_simulation(&mut doc_rot, 40);
    assert!(doc_rot.sim.get(2).active);
    assert_eq!(doc_rot.sim.get(2).motor_mode, MotorMode::RotorStart);

    // Ponte direta em K-L-M -> regime nominal curto-circuitado
    doc_rot.items.push(wire_between(
        18,
        4000,
        pin(1004, 30, 60, 4),
        pin(1004, 30, 60, 5),
    ));
    doc_rot.items.push(wire_between(
        19,
        4000,
        pin(1004, 30, 60, 5),
        pin(1004, 30, 60, 6),
    ));
    step_simulation(&mut doc_rot, 40);
    assert_eq!(doc_rot.sim.get(2).motor_mode, MotorMode::RotorShorted);

    // 3. Motor 2 Velocidades Enrolamentos Separados 1005: ambos enrolamentos energizados gera falha
    let mut doc_2v = SchematicDocument::default();
    doc_2v.items.extend([
        SchematicItem::new_symbol(1, 3004, 30, 0, ""),
        SchematicItem::new_symbol(2, 1005, 30, 60, "-M3"),
        wire_between(10, 4000, pin(3004, 30, 0, 0), pin(1005, 30, 60, 0)),
        wire_between(11, 4000, pin(3004, 30, 0, 1), pin(1005, 30, 60, 1)),
        wire_between(12, 4000, pin(3004, 30, 0, 2), pin(1005, 30, 60, 2)),
    ]);
    step_simulation(&mut doc_2v, 40);
    assert_eq!(doc_2v.sim.get(2).motor_mode, MotorMode::LowSpeed);

    doc_2v.items.extend([
        wire_between(13, 4000, pin(3004, 30, 0, 0), pin(1005, 30, 60, 4)),
        wire_between(14, 4000, pin(3004, 30, 0, 1), pin(1005, 30, 60, 5)),
        wire_between(15, 4000, pin(3004, 30, 0, 2), pin(1005, 30, 60, 6)),
    ]);
    step_simulation(&mut doc_2v, 40);
    assert!(
        doc_2v.sim.get(2).fault && !doc_2v.sim.get(2).active,
        "1005 com dois enrolamentos simultaneos sinaliza falha"
    );
}

#[test]
fn monofasico_steinmetz_corrente_continua_e_travao() {
    // 1. Monofasico 4 fios 1008 com inversao no enrolamento auxiliar Z1-Z2 + Steinmetz 1010 + Freio 1009
    let mut doc = SchematicDocument::default();
    doc.items.extend([
        SchematicItem::new_symbol(1, 3003, 0, 0, ""),
        SchematicItem::new_symbol(2, 1008, 30, 60, "-M1"),
        SchematicItem::new_symbol(3, 1009, 150, 60, "-M1"),
        SchematicItem::new_symbol(4, 8000, 150, 30, "-SB"),
        wire_between(10, 4000, pin(3003, 0, 0, 0), pin(1008, 30, 60, 0)),
        wire_between(11, 4009, pin(3003, 0, 0, 1), pin(1008, 30, 60, 1)),
        wire_between(12, 4000, pin(3003, 0, 0, 0), pin(1008, 30, 60, 2)),
        wire_between(13, 4009, pin(3003, 0, 0, 1), pin(1008, 30, 60, 3)),
        // Circuito do freio 1009 via botao -SB
        wire_between(14, 4000, pin(3003, 0, 0, 0), pin(8000, 150, 30, 0)),
        wire_between(15, 4000, pin(8000, 150, 30, 1), pin(1009, 150, 60, 0)),
        wire_between(16, 4009, pin(3003, 0, 0, 1), pin(1009, 150, 60, 1)),
    ]);

    step_simulation(&mut doc, 40);
    assert_eq!(
        doc.sim.get(2).motor_mode,
        MotorMode::Braked,
        "Freio 1009 desenergizado trava motor -M1"
    );

    press_component_on_sim(&mut doc, 4);
    step_simulation(&mut doc, 40);
    assert!(doc.sim.get(3).brake_released && doc.sim.get(2).active);
    let dir_fwd = doc.sim.get(2).motor_dir;
    assert_eq!(dir_fwd, 1);

    // 2. Motor CC 1006 invertido + Motor CC Excitação Independente 1007 + Steinmetz 1010
    let mut doc_dc = SchematicDocument::default();
    doc_dc.items.extend([
        SchematicItem::new_symbol(1, 3010, 0, 0, ""),
        SchematicItem::new_symbol(2, 1006, 30, 60, "-M2"),
        SchematicItem::new_symbol(3, 1007, 150, 60, "-M3"),
        SchematicItem::new_symbol(4, 3003, 300, 0, ""),
        SchematicItem::new_symbol(5, 1010, 300, 60, "-M4"),
        // 1006 com polaridade invertida (- no pino +)
        wire_between(10, 4004, pin(3010, 0, 0, 1), pin(1006, 30, 60, 0)),
        wire_between(11, 4003, pin(3010, 0, 0, 0), pin(1006, 30, 60, 1)),
        // 1007 armadura direta, campo invertido -> giro -1
        wire_between(12, 4003, pin(3010, 0, 0, 0), pin(1007, 150, 60, 0)),
        wire_between(13, 4004, pin(3010, 0, 0, 1), pin(1007, 150, 60, 1)),
        wire_between(14, 4004, pin(3010, 0, 0, 1), pin(1007, 150, 60, 2)),
        wire_between(15, 4003, pin(3010, 0, 0, 0), pin(1007, 150, 60, 3)),
        // 1010 Steinmetz
        wire_between(16, 4000, pin(3003, 300, 0, 0), pin(1010, 300, 60, 0)),
        wire_between(17, 4009, pin(3003, 300, 0, 1), pin(1010, 300, 60, 1)),
        wire_between(18, 4009, pin(3003, 300, 0, 1), pin(1010, 300, 60, 2)),
    ]);
    step_simulation(&mut doc_dc, 40);
    assert!(doc_dc.sim.get(2).active && doc_dc.sim.get(2).motor_dir == -1);
    assert!(doc_dc.sim.get(3).active && doc_dc.sim.get(3).motor_dir == -1);
    assert!(doc_dc.sim.get(5).active);
}

#[test]
fn motores_de_passo_e_controladores() {
    let mut doc = SchematicDocument::default();
    doc.items.extend([
        SchematicItem::new_symbol(1, 3010, 0, 0, ""),
        SchematicItem::new_symbol(2, 8000, 30, 30, "-CLK"),
        SchematicItem::new_symbol(3, 8000, 60, 30, "-DIR"),
        SchematicItem::new_symbol(4, 1065, 30, 90, "-U1"),
        SchematicItem::new_symbol(5, 1011, 30, 180, "-M1"),
        SchematicItem::new_symbol(6, 1066, 240, 90, "-U2"),
        SchematicItem::new_symbol(7, 1012, 240, 180, "-M2"),
        SchematicItem::new_symbol(8, 8000, 270, 30, "-CW"),
        SchematicItem::new_symbol(9, 8000, 300, 30, "-CCW"),
        // Unipolar 1065 -> 1011
        wire_between(10, 4003, pin(3010, 0, 0, 0), pin(1065, 30, 90, 0)),
        wire_between(11, 4004, pin(3010, 0, 0, 1), pin(1065, 30, 90, 1)),
        wire_between(12, 4003, pin(3010, 0, 0, 0), pin(8000, 30, 30, 0)),
        wire_between(13, 4003, pin(8000, 30, 30, 1), pin(1065, 30, 90, 2)),
        wire_between(14, 4003, pin(3010, 0, 0, 0), pin(8000, 60, 30, 0)),
        wire_between(15, 4003, pin(8000, 60, 30, 1), pin(1065, 30, 90, 3)),
        wire_between(16, 4003, pin(1065, 30, 90, 4), pin(1011, 30, 180, 0)),
        wire_between(17, 4003, pin(1065, 30, 90, 5), pin(1011, 30, 180, 1)),
        wire_between(18, 4003, pin(1065, 30, 90, 6), pin(1011, 30, 180, 2)),
        wire_between(19, 4003, pin(1065, 30, 90, 7), pin(1011, 30, 180, 3)),
        // Bipolar 1066 -> 1012
        wire_between(20, 4003, pin(3010, 0, 0, 0), pin(1066, 240, 90, 0)),
        wire_between(21, 4004, pin(3010, 0, 0, 1), pin(1066, 240, 90, 1)),
        wire_between(22, 4003, pin(3010, 0, 0, 0), pin(8000, 270, 30, 0)),
        wire_between(23, 4003, pin(8000, 270, 30, 1), pin(1066, 240, 90, 2)),
        wire_between(24, 4003, pin(3010, 0, 0, 0), pin(8000, 300, 30, 0)),
        wire_between(25, 4003, pin(8000, 300, 30, 1), pin(1066, 240, 90, 3)),
        wire_between(26, 4003, pin(1066, 240, 90, 4), pin(1012, 240, 180, 0)),
        wire_between(27, 4004, pin(1066, 240, 90, 5), pin(1012, 240, 180, 1)),
        wire_between(28, 4003, pin(1066, 240, 90, 6), pin(1012, 240, 180, 2)),
        wire_between(29, 4004, pin(1066, 240, 90, 7), pin(1012, 240, 180, 3)),
    ]);

    step_simulation(&mut doc, 40);
    let ang_uni_0 = doc.sim.get(5).stepper_angle_tenths;
    let ang_bip_0 = doc.sim.get(7).stepper_angle_tenths;

    // Pulso CLK (avanco) no 1065 + CW no 1066
    press_component_on_sim(&mut doc, 2);
    press_component_on_sim(&mut doc, 8);
    step_simulation(&mut doc, 40);
    assert_ne!(doc.sim.get(5).stepper_angle_tenths, ang_uni_0);
    assert_ne!(doc.sim.get(7).stepper_angle_tenths, ang_bip_0);

    // Reverso no 1065 (DIR alto) e CCW no 1066
    let ang_uni_1 = doc.sim.get(5).stepper_angle_tenths;
    let ang_bip_1 = doc.sim.get(7).stepper_angle_tenths;
    release_component_on_sim(&mut doc, 2);
    release_component_on_sim(&mut doc, 8);
    step_simulation(&mut doc, 40);
    press_component_on_sim(&mut doc, 3);
    press_component_on_sim(&mut doc, 2);
    press_component_on_sim(&mut doc, 9);
    step_simulation(&mut doc, 40);
    assert_ne!(doc.sim.get(5).stepper_angle_tenths, ang_uni_1);
    assert_ne!(doc.sim.get(7).stepper_angle_tenths, ang_bip_1);
    assert_eq!(doc.sim.get(5).motor_dir, -1);
    assert_eq!(doc.sim.get(7).motor_dir, -1);
}

#[test]
fn resistencias_autotransformador_e_arrancador_suave() {
    let mut doc = SchematicDocument::default();
    doc.items.extend([
        // Autotransformador 1052 + motor 1000
        SchematicItem::new_symbol(1, 3004, 30, 0, ""),
        SchematicItem::new_symbol(2, 1052, 30, 60, "-T1"),
        SchematicItem::new_symbol(3, 1000, 120, 150, "-M1"),
        wire_between(10, 4000, pin(3004, 30, 0, 0), pin(1052, 30, 60, 0)),
        wire_between(11, 4000, pin(3004, 30, 0, 1), pin(1052, 30, 60, 1)),
        wire_between(12, 4000, pin(3004, 30, 0, 2), pin(1052, 30, 60, 2)),
        wire_between(13, 4000, pin(1052, 30, 60, 6), pin(1052, 30, 60, 7)),
        wire_between(14, 4000, pin(1052, 30, 60, 7), pin(1052, 30, 60, 8)),
        wire_between(15, 4000, pin(1052, 30, 60, 3), pin(1000, 120, 150, 0)),
        wire_between(16, 4000, pin(1052, 30, 60, 4), pin(1000, 120, 150, 1)),
        wire_between(17, 4000, pin(1052, 30, 60, 5), pin(1000, 120, 150, 2)),
        // Soft-Starter 1053 + motor 1000
        SchematicItem::new_symbol(20, 1053, 300, 60, "-U1"),
        SchematicItem::new_symbol(21, 1000, 300, 180, "-M2"),
        wire_between(22, 4000, pin(3004, 30, 0, 0), pin(1053, 300, 60, 0)),
        wire_between(23, 4000, pin(3004, 30, 0, 1), pin(1053, 300, 60, 1)),
        wire_between(24, 4000, pin(3004, 30, 0, 2), pin(1053, 300, 60, 2)),
        wire_between(25, 4000, pin(1053, 300, 60, 3), pin(1000, 300, 180, 0)),
        wire_between(26, 4000, pin(1053, 300, 60, 4), pin(1000, 300, 180, 1)),
        wire_between(27, 4000, pin(1053, 300, 60, 5), pin(1000, 300, 180, 2)),
    ]);

    step_simulation(&mut doc, 40);
    assert!(
        doc.sim.get(3).active,
        "Autotrafo 1052 em estrela parte motor"
    );
    assert_eq!(
        doc.sim.get(21).motor_mode,
        MotorMode::SoftStarting,
        "Soft-Starter em rampa marca MotorMode::SoftStarting"
    );

    // Avanca 2.5s ate atingir 100% (regime nominal)
    step_simulation(&mut doc, 2500);
    assert_eq!(doc.sim.get(20).drive_level_tenths, 1000);
    assert_eq!(doc.sim.get(21).motor_mode, MotorMode::Direct);
}

#[test]
fn reles_de_estado_solido_e_eletronicos() {
    let mut doc = SchematicDocument::default();
    doc.items.extend([
        SchematicItem::new_symbol(1, 3010, 0, 0, ""),
        SchematicItem::new_symbol(2, 3004, 240, 0, ""),
        // 1070 SSR CC (polaridade direta -> conduz; invertida bloqueia)
        SchematicItem::new_symbol(3, 1070, 30, 60, "-K1"),
        SchematicItem::new_symbol(4, 9008, 90, 60, "-H1"),
        // 1076 Modulo Rele 1CH (VCC/GND/IN -> COM/NO/NC)
        SchematicItem::new_symbol(5, 1076, 30, 150, "-K2"),
        SchematicItem::new_symbol(6, 9008, 90, 150, "-H2"),
        // 1073 Contator Inversor SSR 3~ + Motor 1000
        SchematicItem::new_symbol(7, 8000, 180, 30, "-SF"),
        SchematicItem::new_symbol(8, 8000, 210, 30, "-SR"),
        SchematicItem::new_symbol(9, 1073, 240, 90, "-K3"),
        SchematicItem::new_symbol(10, 1000, 240, 180, "-M1"),
        // 1070 ligacao
        wire_between(20, 4003, pin(3010, 0, 0, 0), pin(1070, 30, 60, 0)),
        wire_between(21, 4004, pin(3010, 0, 0, 1), pin(1070, 30, 60, 1)),
        wire_between(22, 4003, pin(3010, 0, 0, 0), pin(1070, 30, 60, 2)),
        wire_between(23, 4003, pin(1070, 30, 60, 3), pin(9008, 90, 60, 0)),
        wire_between(24, 4004, pin(3010, 0, 0, 1), pin(9008, 90, 60, 1)),
        // 1076 ligacao
        wire_between(25, 4003, pin(3010, 0, 0, 0), pin(1076, 30, 150, 0)),
        wire_between(26, 4004, pin(3010, 0, 0, 1), pin(1076, 30, 150, 1)),
        wire_between(27, 4003, pin(3010, 0, 0, 0), pin(1076, 30, 150, 2)),
        wire_between(28, 4003, pin(3010, 0, 0, 0), pin(1076, 30, 150, 3)),
        wire_between(29, 4003, pin(1076, 30, 150, 4), pin(9008, 90, 150, 0)),
        wire_between(30, 4004, pin(3010, 0, 0, 1), pin(9008, 90, 150, 1)),
        // 1073 ligacao
        wire_between(31, 4003, pin(3010, 0, 0, 0), pin(8000, 180, 30, 0)),
        wire_between(32, 4003, pin(8000, 180, 30, 1), pin(1073, 240, 90, 0)),
        wire_between(33, 4003, pin(3010, 0, 0, 0), pin(8000, 210, 30, 0)),
        wire_between(34, 4003, pin(8000, 210, 30, 1), pin(1073, 240, 90, 1)),
        wire_between(35, 4004, pin(3010, 0, 0, 1), pin(1073, 240, 90, 2)),
        wire_between(36, 4000, pin(3004, 240, 0, 0), pin(1073, 240, 90, 3)),
        wire_between(37, 4000, pin(3004, 240, 0, 1), pin(1073, 240, 90, 4)),
        wire_between(38, 4000, pin(3004, 240, 0, 2), pin(1073, 240, 90, 5)),
        wire_between(39, 4000, pin(1073, 240, 90, 6), pin(1000, 240, 180, 0)),
        wire_between(40, 4000, pin(1073, 240, 90, 7), pin(1000, 240, 180, 1)),
        wire_between(41, 4000, pin(1073, 240, 90, 8), pin(1000, 240, 180, 2)),
    ]);

    press_component_on_sim(&mut doc, 7); // FWD
    step_simulation(&mut doc, 40);
    assert!(doc.sim.get(4).active, "1070 SSR CC direto liga H1");
    assert!(
        doc.sim.get(6).active,
        "1076 Modulo 1CH com IN=DC+ liga NO->H2"
    );
    assert_eq!(doc.sim.get(10).motor_dir, 1);

    // Pressiona FWD + REV juntos no 1073 -> anti-curto abre saidas e sinaliza fault
    press_component_on_sim(&mut doc, 8);
    step_simulation(&mut doc, 40);
    assert!(doc.sim.get(9).fault && !doc.sim.get(10).active);

    // Solta FWD, fica soh REV -> motor inverte para -1 sem curto
    release_component_on_sim(&mut doc, 7);
    step_simulation(&mut doc, 40);
    assert!(!doc.sim.get(9).fault && doc.sim.get(10).motor_dir == -1);
}

#[test]
fn variadores_de_alternada_e_continua() {
    let mut doc = SchematicDocument::default();
    doc.items.extend([
        // VFD Monofasico 1054 -> Motor 3~ 1000
        SchematicItem::new_symbol(1, 3003, 0, 0, ""),
        SchematicItem::new_symbol(2, 1054, 30, 60, "-U1"),
        SchematicItem::new_symbol(3, 1000, 30, 180, "-M1"),
        // Variador CC 4Q 1058 -> Motor CC 1006
        SchematicItem::new_symbol(4, 1058, 180, 60, "-U2"),
        SchematicItem::new_symbol(5, 1006, 180, 180, "-M2"),
        wire_between(10, 4000, pin(3003, 0, 0, 0), pin(1054, 30, 60, 0)),
        wire_between(11, 4009, pin(3003, 0, 0, 1), pin(1054, 30, 60, 1)),
        wire_between(12, 4000, pin(1054, 30, 60, 3), pin(1000, 30, 180, 0)),
        wire_between(13, 4000, pin(1054, 30, 60, 4), pin(1000, 30, 180, 1)),
        wire_between(14, 4000, pin(1054, 30, 60, 5), pin(1000, 30, 180, 2)),
        wire_between(15, 4000, pin(3003, 0, 0, 0), pin(1058, 180, 60, 0)),
        wire_between(16, 4009, pin(3003, 0, 0, 1), pin(1058, 180, 60, 1)),
        wire_between(17, 4003, pin(1058, 180, 60, 2), pin(1006, 180, 180, 0)),
        wire_between(18, 4004, pin(1058, 180, 60, 3), pin(1006, 180, 180, 1)),
    ]);

    step_simulation(&mut doc, 600);
    assert!(doc.sim.get(3).active);
    assert_eq!(doc.sim.get(3).motor_mode, MotorMode::VfdDrive);
    assert_eq!(doc.sim.get(3).motor_dir, 1);
    assert!(doc.sim.get(5).active && doc.sim.get(5).motor_dir == 1);

    // Controla VFD (id=2) pelo painel ao vivo: Reverso + 60.0 Hz
    set_drive_direction(&mut doc, 2, 2);
    set_drive_setpoint(&mut doc, 2, 600);
    step_simulation(&mut doc, 600);
    assert_eq!(doc.sim.get(2).drive_level_tenths, 600);
    assert_eq!(doc.sim.get(3).motor_dir, -1);

    // Reverte Variador CC 4Q (id=4) -> motor CC inverte para CCW
    set_drive_direction(&mut doc, 4, 2);
    set_drive_setpoint(&mut doc, 4, 1800);
    step_simulation(&mut doc, 1500);
    assert_eq!(doc.sim.get(4).drive_level_tenths, -1800);
    assert_eq!(doc.sim.get(5).motor_dir, -1);
}
