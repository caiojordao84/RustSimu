//! O que cada exemplo tem de fazer quando se carrega nos botões, passo a passo.

use rustsimu_core::model::*;
use rustsimu_core::sim::*;

pub fn simulate_enchimento_de_tanque_fluido(mut doc: SchematicDocument, label: &str) {
    use rustsimu_core::sim::set_manual_by_tag;

    step_simulation(&mut doc, 50);
    let k1 = doc
        .items
        .iter()
        .find(|i| i.tipo == 9000 && i.tag == "K1")
        .unwrap();
    assert!(!doc.sim_active(k1.id), "{label}: K1 deve iniciar desligado");

    // Pulsa E1 -> liga K1 (selo) e solenoide S1
    set_manual_by_tag(&mut doc, "E1", true);
    step_simulation(&mut doc, 50);
    set_manual_by_tag(&mut doc, "E1", false);
    step_simulation(&mut doc, 50);

    let k1 = doc
        .items
        .iter()
        .find(|i| i.tipo == 9000 && i.tag == "K1")
        .unwrap();
    let s1 = doc
        .items
        .iter()
        .find(|i| i.tipo == 9000 && i.tag == "S1")
        .unwrap();
    assert!(
        doc.sim_active(k1.id),
        "{label}: K1 deve ficar retido após pulsar E1"
    );
    assert!(
        doc.sim_active(s1.id),
        "{label}: S1 deve estar energizada durante enchimento"
    );

    // Nível alto E2 atua (tanque cheio mantém E2 fechado) -> desliga K1/S1, liga FS e temporizador T1 (2s)
    set_manual_by_tag(&mut doc, "E2", true);
    step_simulation(&mut doc, 50);

    let k1 = doc
        .items
        .iter()
        .find(|i| i.tipo == 9000 && i.tag == "K1")
        .unwrap();
    let fs = doc
        .items
        .iter()
        .find(|i| i.tipo == 9000 && i.tag == "FS")
        .unwrap();
    let t1 = doc
        .items
        .iter()
        .find(|i| i.tipo == 9004 && i.tag == "T1")
        .unwrap();
    assert!(
        !doc.sim_active(k1.id),
        "{label}: K1 deve desligar ao atingir E2"
    );
    assert!(doc.sim_active(fs.id), "{label}: FS deve ligar após E2");
    assert!(
        doc.sim_active(t1.id),
        "{label}: T1 deve iniciar contagem de 2s"
    );

    // Avança 2.1s -> T1 dispara, liga K2, S2 e T2 (3s)
    step_simulation(&mut doc, 2100);
    let k2 = doc
        .items
        .iter()
        .find(|i| i.tipo == 9000 && i.tag == "K2")
        .unwrap();
    let s2 = doc
        .items
        .iter()
        .find(|i| i.tipo == 9000 && i.tag == "S2")
        .unwrap();
    let t2 = doc
        .items
        .iter()
        .find(|i| i.tipo == 9004 && i.tag == "T2")
        .unwrap();
    assert!(
        doc.sim_active(k2.id),
        "{label}: K2 deve ligar após 2s de T1"
    );
    assert!(
        doc.sim_active(s2.id),
        "{label}: S2 deve abrir esvaziamento após T1"
    );
    assert!(
        doc.sim_active(t2.id),
        "{label}: T2 deve iniciar contagem de 3s"
    );

    // Avança 3.1s -> T2 dispara e abre contato NF T2 desligando S2
    step_simulation(&mut doc, 3100);
    let s2 = doc
        .items
        .iter()
        .find(|i| i.tipo == 9000 && i.tag == "S2")
        .unwrap();
    assert!(
        !doc.sim_active(s2.id),
        "{label}: S2 deve desligar após 3s de T2"
    );
}

pub fn simulate_inversao_rotacao_motor_trifasico(mut doc: SchematicDocument, label: &str) {
    use rustsimu_core::model::MotorMode;
    use rustsimu_core::sim::set_manual_by_tag;

    step_simulation(&mut doc, 50);

    // Pulsa B1 (sentido horário via K1)
    set_manual_by_tag(&mut doc, "B1", true);
    step_simulation(&mut doc, 50);
    set_manual_by_tag(&mut doc, "B1", false);
    step_simulation(&mut doc, 50);

    let m = doc
        .items
        .iter()
        .find(|i| i.tipo == 1000 && i.tag == "-M")
        .unwrap();
    assert!(doc.sim_active(m.id), "{label}: Motor -M deve ligar com B1");
    assert_eq!(
        doc.sim.get(m.id).motor_dir,
        1,
        "{label}: Motor -M deve girar CW (1) com K1"
    );
    assert_eq!(doc.sim.get(m.id).motor_mode, MotorMode::Direct);

    // Pulsa B0 (parada)
    set_manual_by_tag(&mut doc, "B0", true);
    step_simulation(&mut doc, 50);
    set_manual_by_tag(&mut doc, "B0", false);
    step_simulation(&mut doc, 50);

    let m = doc
        .items
        .iter()
        .find(|i| i.tipo == 1000 && i.tag == "-M")
        .unwrap();
    assert!(!doc.sim_active(m.id), "{label}: Motor -M deve parar com B0");

    // Pulsa B2 (sentido anti-horário via K2)
    set_manual_by_tag(&mut doc, "B2", true);
    step_simulation(&mut doc, 50);
    set_manual_by_tag(&mut doc, "B2", false);
    step_simulation(&mut doc, 50);

    let m = doc
        .items
        .iter()
        .find(|i| i.tipo == 1000 && i.tag == "-M")
        .unwrap();
    assert!(doc.sim_active(m.id), "{label}: Motor -M deve ligar com B2");
    assert_eq!(
        doc.sim.get(m.id).motor_dir,
        -1,
        "{label}: Motor -M deve girar CCW (-1) com K2"
    );
}

pub fn simulate_estrela_triangulo_sem_inversao(mut doc: SchematicDocument, label: &str) {
    use rustsimu_core::model::MotorMode;
    use rustsimu_core::sim::set_manual_by_tag;

    step_simulation(&mut doc, 50);
    // Pulsa S1 -> Partida em Estrela (K1 + K3 + K6=5s)
    set_manual_by_tag(&mut doc, "S1", true);
    step_simulation(&mut doc, 50);
    set_manual_by_tag(&mut doc, "S1", false);
    step_simulation(&mut doc, 50);

    let m = doc.items.iter().find(|i| i.tipo == 1001).unwrap();
    assert!(
        doc.sim_active(m.id),
        "{label}: Motor deve partir ao pulsar S1"
    );
    assert_eq!(
        doc.sim.get(m.id).motor_dir,
        1,
        "{label}: Motor deve girar CW"
    );
    assert_eq!(
        doc.sim.get(m.id).motor_mode,
        MotorMode::Star,
        "{label}: Motor deve iniciar em Estrela (Y)"
    );

    // Avança 5.1s -> Comuta para Triângulo (K1 + K2)
    step_simulation(&mut doc, 5100);
    let m = doc.items.iter().find(|i| i.tipo == 1001).unwrap();
    assert!(
        doc.sim_active(m.id),
        "{label}: Motor deve continuar ligado após 5s"
    );
    assert_eq!(
        doc.sim.get(m.id).motor_dir,
        1,
        "{label}: Motor deve manter sentido CW"
    );
    assert_eq!(
        doc.sim.get(m.id).motor_mode,
        MotorMode::Delta,
        "{label}: Motor deve comutar para Triângulo (Δ) após 5s"
    );
}

pub fn simulate_estrela_triangulo_com_inversao(mut doc: SchematicDocument, label: &str) {
    use rustsimu_core::model::MotorMode;
    use rustsimu_core::sim::set_manual_by_tag;

    step_simulation(&mut doc, 50);

    // 1) Sentido horário (B1): Estrela -> Triângulo
    set_manual_by_tag(&mut doc, "B1", true);
    step_simulation(&mut doc, 50);
    set_manual_by_tag(&mut doc, "B1", false);
    step_simulation(&mut doc, 50);

    let m = doc.items.iter().find(|i| i.tipo == 1001).unwrap();
    assert_eq!(
        (
            doc.sim_active(m.id),
            doc.sim.get(m.id).motor_dir,
            doc.sim.get(m.id).motor_mode
        ),
        (true, 1, MotorMode::Star)
    );

    step_simulation(&mut doc, 5100);
    let m = doc.items.iter().find(|i| i.tipo == 1001).unwrap();
    assert_eq!(
        (
            doc.sim_active(m.id),
            doc.sim.get(m.id).motor_dir,
            doc.sim.get(m.id).motor_mode
        ),
        (true, 1, MotorMode::Delta)
    );

    // 2) Parada (B0)
    set_manual_by_tag(&mut doc, "B0", true);
    step_simulation(&mut doc, 50);
    set_manual_by_tag(&mut doc, "B0", false);
    step_simulation(&mut doc, 50);
    let m = doc.items.iter().find(|i| i.tipo == 1001).unwrap();
    assert!(!doc.sim_active(m.id), "{label}: Motor deve parar com B0");

    // 3) Sentido anti-horário (B2): Estrela -> Triângulo
    set_manual_by_tag(&mut doc, "B2", true);
    step_simulation(&mut doc, 50);
    set_manual_by_tag(&mut doc, "B2", false);
    step_simulation(&mut doc, 50);

    let m = doc.items.iter().find(|i| i.tipo == 1001).unwrap();
    assert_eq!(
        (
            doc.sim_active(m.id),
            doc.sim.get(m.id).motor_dir,
            doc.sim.get(m.id).motor_mode
        ),
        (true, -1, MotorMode::Star)
    );

    step_simulation(&mut doc, 5100);
    let m = doc.items.iter().find(|i| i.tipo == 1001).unwrap();
    assert_eq!(
        (
            doc.sim_active(m.id),
            doc.sim.get(m.id).motor_dir,
            doc.sim.get(m.id).motor_mode
        ),
        (true, -1, MotorMode::Delta)
    );
}

pub fn step_secs(doc: &mut SchematicDocument, secs: f64) {
    let steps = ((secs * 10.0).round() as usize).max(1);
    for _ in 0..steps {
        step_simulation(doc, 100);
    }
}

pub fn simulate_estrela_triangulo_com_inversao_automatico(mut doc: SchematicDocument, label: &str) {
    use rustsimu_core::model::MotorMode;
    use rustsimu_core::sim::set_manual_by_tag;

    step_simulation(&mut doc, 50);

    // Pulsa B1: inicia ciclo automático
    set_manual_by_tag(&mut doc, "B1", true);
    step_simulation(&mut doc, 100);
    set_manual_by_tag(&mut doc, "B1", false);
    step_simulation(&mut doc, 100);

    // t = 0..4s: Horário em Estrela (K1 + K4)
    let m = doc.items.iter().find(|i| i.tipo == 1001).unwrap();
    assert_eq!(
        (
            doc.sim_active(m.id),
            doc.sim.get(m.id).motor_dir,
            doc.sim.get(m.id).motor_mode
        ),
        (true, 1, MotorMode::Star),
        "{label}: t=0s deve estar CW Star"
    );

    // Avança 5.5s -> Horário em Triângulo (K1 + K3)
    step_secs(&mut doc, 5.5);
    let m = doc.items.iter().find(|i| i.tipo == 1001).unwrap();
    assert_eq!(
        (
            doc.sim_active(m.id),
            doc.sim.get(m.id).motor_dir,
            doc.sim.get(m.id).motor_mode
        ),
        (true, 1, MotorMode::Delta),
        "{label}: t=5.5s deve estar CW Delta"
    );

    // Avança +5.5s (t=11s) -> Pausa de frenagem/inércia antes de inverter (K5 TOF contando 5s)
    step_secs(&mut doc, 5.5);
    let m = doc.items.iter().find(|i| i.tipo == 1001).unwrap();
    assert_eq!(
        (
            doc.sim_active(m.id),
            doc.sim.get(m.id).motor_dir,
            doc.sim.get(m.id).motor_mode
        ),
        (false, 0, MotorMode::Off),
        "{label}: t=11s deve estar em pausa antes de inverter"
    );

    // Avança +5.5s (t=16.5s) -> Inversão automática para Anti-horário em Estrela (K2 + K4)
    step_secs(&mut doc, 5.5);
    let m = doc.items.iter().find(|i| i.tipo == 1001).unwrap();
    assert_eq!(
        (
            doc.sim_active(m.id),
            doc.sim.get(m.id).motor_dir,
            doc.sim.get(m.id).motor_mode
        ),
        (true, -1, MotorMode::Star),
        "{label}: t=16.5s deve estar CCW Star"
    );

    // Avança +5.5s (t=22s) -> Anti-horário em Triângulo (K2 + K3)
    step_secs(&mut doc, 5.5);
    let m = doc.items.iter().find(|i| i.tipo == 1001).unwrap();
    assert_eq!(
        (
            doc.sim_active(m.id),
            doc.sim.get(m.id).motor_dir,
            doc.sim.get(m.id).motor_mode
        ),
        (true, -1, MotorMode::Delta),
        "{label}: t=22s deve estar CCW Delta"
    );
}

pub fn simulate_ligacao_tres_motores(mut doc: SchematicDocument, label: &str) {
    use rustsimu_core::model::MotorMode;
    use rustsimu_core::sim::set_manual_by_tag;

    step_simulation(&mut doc, 50);
    // Pulsa S1: cascata sequencial de 3 motores estrela-triângulo (3s por estágio)
    set_manual_by_tag(&mut doc, "S1", true);
    step_simulation(&mut doc, 50);
    set_manual_by_tag(&mut doc, "S1", false);
    step_simulation(&mut doc, 50);

    let motor_modes = |d: &SchematicDocument| -> Vec<(String, MotorMode)> {
        d.items
            .iter()
            .filter(|i| i.tipo == 1001)
            .map(|i| (i.tag.clone(), d.sim.get(i.id).motor_mode))
            .collect()
    };

    // t = 0s: M1 em Estrela, M2 Off, M3 Off
    assert_eq!(
        motor_modes(&doc),
        vec![
            ("M1".to_string(), MotorMode::Star),
            ("M2".to_string(), MotorMode::Off),
            ("M3".to_string(), MotorMode::Off),
        ],
        "{label}: estágio 1 (t=0s)"
    );

    // t = 3.1s: M1 em Triângulo, M2 Off, M3 Off
    step_simulation(&mut doc, 3100);
    assert_eq!(
        motor_modes(&doc),
        vec![
            ("M1".to_string(), MotorMode::Delta),
            ("M2".to_string(), MotorMode::Off),
            ("M3".to_string(), MotorMode::Off),
        ],
        "{label}: estágio 2 (t=3.1s)"
    );

    // t = 6.2s: M1 em Triângulo, M2 em Estrela, M3 Off
    step_simulation(&mut doc, 3100);
    assert_eq!(
        motor_modes(&doc),
        vec![
            ("M1".to_string(), MotorMode::Delta),
            ("M2".to_string(), MotorMode::Star),
            ("M3".to_string(), MotorMode::Off),
        ],
        "{label}: estágio 3 (t=6.2s)"
    );

    // t = 9.3s: M1 em Triângulo, M2 em Triângulo, M3 Off
    step_simulation(&mut doc, 3100);
    assert_eq!(
        motor_modes(&doc),
        vec![
            ("M1".to_string(), MotorMode::Delta),
            ("M2".to_string(), MotorMode::Delta),
            ("M3".to_string(), MotorMode::Off),
        ],
        "{label}: estágio 4 (t=9.3s)"
    );

    // t = 12.4s: M1 em Triângulo, M2 em Triângulo, M3 em Estrela
    step_simulation(&mut doc, 3100);
    assert_eq!(
        motor_modes(&doc),
        vec![
            ("M1".to_string(), MotorMode::Delta),
            ("M2".to_string(), MotorMode::Delta),
            ("M3".to_string(), MotorMode::Star),
        ],
        "{label}: estágio 5 (t=12.4s)"
    );

    // t = 15.5s: Todos os 3 motores M1, M2, M3 em Triângulo!
    step_simulation(&mut doc, 3100);
    assert_eq!(
        motor_modes(&doc),
        vec![
            ("M1".to_string(), MotorMode::Delta),
            ("M2".to_string(), MotorMode::Delta),
            ("M3".to_string(), MotorMode::Delta),
        ],
        "{label}: estágio 6 final (t=15.5s)"
    );
}

pub fn simulate_partida_direta(mut doc: SchematicDocument, label: &str) {
    use rustsimu_core::sim::set_manual_by_tag;

    step_simulation(&mut doc, 50);
    set_manual_by_tag(&mut doc, "DJ1", true);
    set_manual_by_tag(&mut doc, "DJ2", true);
    step_simulation(&mut doc, 50);

    let mo = doc
        .items
        .iter()
        .find(|i| i.tipo == 1000 && i.tag == "MO")
        .unwrap();
    assert!(
        !doc.sim_active(mo.id),
        "{label}: Motor MO deve iniciar desligado"
    );

    // Pulsa B1 -> liga -KM1 (selo) e gira motor MO
    set_manual_by_tag(&mut doc, "B1", true);
    step_simulation(&mut doc, 50);
    set_manual_by_tag(&mut doc, "B1", false);
    step_simulation(&mut doc, 50);

    let mo = doc
        .items
        .iter()
        .find(|i| i.tipo == 1000 && i.tag == "MO")
        .unwrap();
    assert!(
        doc.sim_active(mo.id),
        "{label}: Motor MO deve girar após pulsar B1"
    );
    assert_eq!(doc.sim.get(mo.id).motor_dir, 1);

    // Pulsa B0 -> desliga -KM1 e para motor MO
    set_manual_by_tag(&mut doc, "B0", true);
    step_simulation(&mut doc, 50);
    set_manual_by_tag(&mut doc, "B0", false);
    step_simulation(&mut doc, 50);

    let mo = doc
        .items
        .iter()
        .find(|i| i.tipo == 1000 && i.tag == "MO")
        .unwrap();
    assert!(
        !doc.sim_active(mo.id),
        "{label}: Motor MO deve parar após pulsar B0"
    );

    // O relé térmico desarma com o motor a rodar -> o contacto dele corta o comando
    set_manual_by_tag(&mut doc, "B1", true);
    step_simulation(&mut doc, 50);
    set_manual_by_tag(&mut doc, "B1", false);
    step_simulation(&mut doc, 50);
    let (coil, relay, motor) = (35, 8, 9);
    assert!(doc.sim_active(coil) && doc.sim_active(motor), "{label}");
    press_component_on_sim(&mut doc, relay);
    release_component_on_sim(&mut doc, relay);
    step_simulation(&mut doc, 50);
    assert!(
        !doc.sim_active(coil) && !doc.sim_active(motor),
        "{label}: com o térmico desarmado, a bobina -KM1 e o motor MO param"
    );
}

pub fn simulate_exemplo_desconexao(mut doc: SchematicDocument, label: &str) {
    use rustsimu_core::sim::set_manual_by_tag;

    step_simulation(&mut doc, 50);
    set_manual_by_tag(&mut doc, "DJ1", true);
    set_manual_by_tag(&mut doc, "DJ2", true);
    step_simulation(&mut doc, 50);

    // Pulsa B1 -> liga K1 (motor 1 id=6)
    set_manual_by_tag(&mut doc, "B1", true);
    step_simulation(&mut doc, 50);
    set_manual_by_tag(&mut doc, "B1", false);
    step_simulation(&mut doc, 50);

    let m1 = doc.items.iter().find(|i| i.id == 6).unwrap();
    let m2 = doc.items.iter().find(|i| i.id == 7).unwrap();
    assert!(
        doc.sim_active(m1.id),
        "{label}: Motor 1 (K1) deve ligar com B1"
    );
    assert!(
        !doc.sim_active(m2.id),
        "{label}: Motor 2 (K2) ainda desligado"
    );

    // Pulsa B0 -> desliga K1 (motor 1) e dispara temporizador Off-Delay TP (30s) ligando K2 (motor 2)
    set_manual_by_tag(&mut doc, "B0", true);
    step_simulation(&mut doc, 100);
    set_manual_by_tag(&mut doc, "B0", false);
    step_simulation(&mut doc, 100);

    let m1 = doc.items.iter().find(|i| i.id == 6).unwrap();
    let m2 = doc.items.iter().find(|i| i.id == 7).unwrap();
    assert!(
        !doc.sim_active(m1.id),
        "{label}: Motor 1 deve desligar ao pulsar B0"
    );
    assert!(
        doc.sim_active(m2.id),
        "{label}: Motor 2 (K2) deve ficar ligado durante os 30s do Off-Delay TP"
    );

    // Avança 30.5s -> TP expira e desliga K2 (motor 2)
    step_secs(&mut doc, 30.5);
    let m2 = doc.items.iter().find(|i| i.id == 7).unwrap();
    assert!(
        !doc.sim_active(m2.id),
        "{label}: Motor 2 (K2) deve desligar após os 30s do Off-Delay TP"
    );
}

pub fn simulate_partida_motores_escalonada(mut doc: SchematicDocument, label: &str) {
    use rustsimu_core::sim::set_manual_by_tag;

    step_simulation(&mut doc, 50);
    set_manual_by_tag(&mut doc, "DJ", true);
    step_simulation(&mut doc, 50);

    // Pulsa B1 -> Liga K1/M1 imediatamente e inicia T1 (7s)
    set_manual_by_tag(&mut doc, "B1", true);
    step_simulation(&mut doc, 100);
    set_manual_by_tag(&mut doc, "B1", false);
    step_simulation(&mut doc, 100);

    let m_states = |d: &SchematicDocument| -> (bool, bool, bool, bool) {
        let m1 = d.sim_active(
            d.items
                .iter()
                .find(|i| i.tipo == 1000 && i.tag == "M1")
                .unwrap()
                .id,
        );
        let m2 = d.sim_active(
            d.items
                .iter()
                .find(|i| i.tipo == 1000 && i.tag == "M2")
                .unwrap()
                .id,
        );
        let m3 = d.sim_active(
            d.items
                .iter()
                .find(|i| i.tipo == 1000 && i.tag == "M3")
                .unwrap()
                .id,
        );
        let ok = d.sim_active(
            d.items
                .iter()
                .find(|i| i.tipo == 9008 && i.tag == "OK")
                .unwrap()
                .id,
        );
        (m1, m2, m3, ok)
    };

    assert_eq!(
        m_states(&doc),
        (true, false, false, false),
        "{label}: t=0s (M1 ligado)"
    );

    // Avança 7.2s -> T1 (7s) dispara e liga K2/M2 + inicia T2 (7s)
    step_secs(&mut doc, 7.2);
    assert_eq!(
        m_states(&doc),
        (true, true, false, false),
        "{label}: t=7.2s (M1 e M2 ligados)"
    );

    // Avança +7.2s (t=14.4s) -> T2 (7s) dispara e liga K3/M3 + inicia T3 (3s)
    step_secs(&mut doc, 7.2);
    assert_eq!(
        m_states(&doc),
        (true, true, true, false),
        "{label}: t=14.4s (M1, M2, M3 ligados)"
    );

    // Avança +3.2s (t=17.6s) -> T3 (3s) dispara e acende sinaleiro OK
    step_secs(&mut doc, 3.2);
    assert_eq!(
        m_states(&doc),
        (true, true, true, true),
        "{label}: t=17.6s (M1, M2, M3 e sinaleiro OK ligados)"
    );
}
