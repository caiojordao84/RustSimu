//! Série e paralelo: por onde a corrente passa, no comando, na potência e nos fluidos.

use rustsimu_core::model::*;
use rustsimu_core::sim::*;
use rustsimu_core::symbols::*;

#[test]
fn comando_em_serie_so_liga_com_tudo_fechado() {
    use rustsimu_core::sim::set_manual_by_tag;

    // Monta: L1 (3000) -> S1 (NA, 8000) -> S2 (NA, 8000) -> Bobina KM1 (9000) -> Neutro N (3001)
    let mut doc = SchematicDocument::default();
    let mut id_counter = 1;
    let mut next_id = || {
        let cur = id_counter;
        id_counter += 1;
        cur
    };

    // Alimentação Fase L em (72, 10)
    let sym_l = find_symbol(3000).unwrap();
    let mut it_l = sym_l.instantiate(next_id(), 72, 10, 0);
    it_l.tag = "-L1".to_string();
    doc.items.push(it_l);

    // Chave S1 (NA, 8000) em (72, 20): pin 0 em (72, 20), pin 1 em (72, 32)
    let sym_s1 = find_symbol(8000).unwrap();
    let mut it_s1 = sym_s1.instantiate(next_id(), 72, 20, 0);
    it_s1.tag = "-S1".to_string();
    doc.items.push(it_s1);

    // Chave S2 (NA, 8000) em (72, 40): pin 0 em (72, 40), pin 1 em (72, 52)
    let sym_s2 = find_symbol(8000).unwrap();
    let mut it_s2 = sym_s2.instantiate(next_id(), 72, 40, 0);
    it_s2.tag = "-S2".to_string();
    doc.items.push(it_s2);

    // Bobina KM1 (9000) em (72, 60): pin 0 (A1) em (72, 60), pin 1 (A2) em (72, 72)
    let sym_km = find_symbol(9000).unwrap();
    let mut it_km = sym_km.instantiate(next_id(), 72, 60, 0);
    it_km.tag = "-KM1".to_string();
    doc.items.push(it_km);

    // Alimentação Neutro N (3001) em (72, 80, rot 2)
    let sym_n = find_symbol(3001).unwrap();
    let mut it_n = sym_n.instantiate(next_id(), 72, 80, 2);
    it_n.tag = "-N".to_string();
    doc.items.push(it_n);

    // Cabos ligando em série:
    // Cabo 1: L -> S1 (72, 10) -> (72, 20)
    let w_l_s1 = next_id();
    doc.items
        .push(SchematicItem::new_wire(w_l_s1, 4000, 72, 10, 72, 20));
    // Cabo 2: S1 -> S2 (72, 32) -> (72, 40)
    let w_s1_s2 = next_id();
    doc.items
        .push(SchematicItem::new_wire(w_s1_s2, 4000, 72, 32, 72, 40));
    // Cabo 3: S2 -> KM1 (72, 52) -> (72, 60)
    let w_s2_km = next_id();
    doc.items
        .push(SchematicItem::new_wire(w_s2_km, 4000, 72, 52, 72, 60));
    // Cabo 4: KM1 -> N (72, 72) -> (72, 80)
    let w_km_n = next_id();
    doc.items
        .push(SchematicItem::new_wire(w_km_n, 4009, 72, 72, 72, 80));

    // Caso 1: (S1=0, S2=0) -> Ambos abertos
    step_simulation(&mut doc, 50);
    let km = doc
        .items
        .iter()
        .find(|i| i.tag == "-KM1" && i.tipo == 9000)
        .unwrap();
    assert!(
        !doc.sim_active(km.id),
        "AND (0,0): Bobina deve estar DESLIGADA"
    );
    assert_eq!(doc.sim_potential(w_s1_s2), Potential::None);
    assert_eq!(doc.sim_potential(w_s2_km), Potential::None);

    // Caso 2: (S1=1, S2=0) -> S1 fechado, S2 aberto
    // A eletricidade passa por S1 (cabo w_s1_s2 recebe L1), mas NÃO passa por S2 (w_s2_km é None)!
    set_manual_by_tag(&mut doc, "-S1", true);
    step_simulation(&mut doc, 50);
    let km = doc
        .items
        .iter()
        .find(|i| i.tag == "-KM1" && i.tipo == 9000)
        .unwrap();
    assert!(
        !doc.sim_active(km.id),
        "AND (1,0): Bobina deve estar DESLIGADA se S2 estiver aberto"
    );
    assert_eq!(doc.sim_potential(w_s1_s2), Potential::L1);
    assert_eq!(doc.sim_potential(w_s2_km), Potential::None);

    // Caso 3: (S1=0, S2=1) -> S1 aberto, S2 fechado
    // A eletricidade é barrada em S1!
    set_manual_by_tag(&mut doc, "-S1", false);
    set_manual_by_tag(&mut doc, "-S2", true);
    step_simulation(&mut doc, 50);
    let km = doc
        .items
        .iter()
        .find(|i| i.tag == "-KM1" && i.tipo == 9000)
        .unwrap();
    assert!(
        !doc.sim_active(km.id),
        "AND (0,1): Bobina deve estar DESLIGADA se S1 estiver aberto"
    );
    assert_eq!(doc.sim_potential(w_s1_s2), Potential::None);
    assert_eq!(doc.sim_potential(w_s2_km), Potential::None);

    // Caso 4: (S1=1, S2=1) -> Ambos fechados!
    // Condição AND satisfeita: eletricidade passa por S1 E por S2, energizando KM1!
    set_manual_by_tag(&mut doc, "-S1", true);
    set_manual_by_tag(&mut doc, "-S2", true);
    step_simulation(&mut doc, 50);
    let km = doc
        .items
        .iter()
        .find(|i| i.tag == "-KM1" && i.tipo == 9000)
        .unwrap();
    assert!(
        doc.sim_active(km.id),
        "AND (1,1): Bobina DEVE LIGAR quando ambos estiverem fechados"
    );
    assert_eq!(doc.sim_potential(w_s1_s2), Potential::L1);
    assert_eq!(doc.sim_potential(w_s2_km), Potential::L1);
}

#[test]
fn potencia_em_serie_so_liga_com_tudo_fechado() {
    use rustsimu_core::sim::set_manual_by_tag;

    let mut id_counter = 1;
    let mut next_id = || {
        let cur = id_counter;
        id_counter += 1;
        cur
    };
    let sym_km = find_symbol(9000).unwrap();
    // Monta: Alimentação 3F (3004) -> Disjuntor 3P -Q1 (6003) -> Contator 3P -KM2 (2001) -> Motor 3~ -M1 (1000)
    let mut doc = SchematicDocument::default();
    let sym_3f = find_symbol(3004).unwrap();
    doc.items.push(sym_3f.instantiate(next_id(), 24, 18, 0));

    let sym_q1 = find_symbol(6003).unwrap();
    let mut it_q1 = sym_q1.instantiate(next_id(), 24, 33, 0);
    it_q1.tag = "-Q1".to_string();
    doc.items.push(it_q1);

    let sym_km2 = find_symbol(2001).unwrap();
    let mut it_km2 = sym_km2.instantiate(next_id(), 24, 51, 0);
    it_km2.tag = "-KM2".to_string();
    doc.items.push(it_km2);

    // Circuito de comando para acionar a bobina KM2:
    // L -> S_KM2 (8000) -> Bobina KM2 (9000) -> N
    let sym_l_cmd = find_symbol(3000).unwrap();
    doc.items.push(sym_l_cmd.instantiate(next_id(), 72, 45, 0));

    let sym_s_km2 = find_symbol(8000).unwrap();
    let mut it_s_km2 = sym_s_km2.instantiate(next_id(), 72, 50, 0);
    it_s_km2.tag = "-SKM2".to_string();
    doc.items.push(it_s_km2);

    let mut it_km2_coil = sym_km.instantiate(next_id(), 72, 68, 0);
    it_km2_coil.tag = "-KM2".to_string();
    doc.items.push(it_km2_coil);

    let sym_n_cmd = find_symbol(3001).unwrap();
    doc.items.push(sym_n_cmd.instantiate(next_id(), 72, 85, 2));

    // Cabos de comando da bobina KM2:
    doc.items
        .push(SchematicItem::new_wire(next_id(), 4000, 72, 45, 72, 50));
    doc.items
        .push(SchematicItem::new_wire(next_id(), 4000, 72, 62, 72, 68));
    doc.items
        .push(SchematicItem::new_wire(next_id(), 4009, 72, 80, 72, 85));

    let sym_m1 = find_symbol(1000).unwrap();
    let mut it_m1 = sym_m1.instantiate(next_id(), 24, 69, 0);
    it_m1.tag = "-M1".to_string();
    doc.items.push(it_m1);

    // Cabos das 3 fases L1, L2, L3 interligando os elementos em série
    let mut wires_mid = Vec::new();
    let mut wires_bot = Vec::new();
    for dx in [0, 6, 12] {
        let x = 24 + dx;
        doc.items
            .push(SchematicItem::new_wire(next_id(), 4000, x, 18, x, 33));
        let w_m = next_id();
        doc.items
            .push(SchematicItem::new_wire(w_m, 4000, x, 45, x, 51));
        wires_mid.push(w_m);
        let w_b = next_id();
        doc.items
            .push(SchematicItem::new_wire(w_b, 4000, x, 63, x, 69));
        wires_bot.push(w_b);
    }

    // Q1 aberto, KM2 aberto -> Motor Parado
    step_simulation(&mut doc, 50);
    let m1 = doc.items.iter().find(|i| i.tipo == 1000).unwrap();
    assert!(
        !doc.sim_active(m1.id),
        "Potência: Motor desligado quando Q1 e KM2 abertos"
    );

    // Q1 fechado, KM2 aberto -> Eletricidade chega até a entrada de KM2, mas NÃO passa para o motor!
    set_manual_by_tag(&mut doc, "-Q1", true);
    step_simulation(&mut doc, 50);
    let m1 = doc.items.iter().find(|i| i.tipo == 1000).unwrap();
    assert!(
        !doc.sim_active(m1.id),
        "Potência: Motor desligado se contator KM2 estiver aberto"
    );
    for &w in &wires_mid {
        assert!(doc.sim_potential(w).is_energized());
    }
    for &w in &wires_bot {
        assert_eq!(doc.sim_potential(w), Potential::None);
    }

    // Q1 aberto, KM2 fechado -> Eletricidade NÃO passa por Q1, motor parado!
    set_manual_by_tag(&mut doc, "-Q1", false);
    set_manual_by_tag(&mut doc, "-SKM2", true);
    step_simulation(&mut doc, 50);
    let m1 = doc.items.iter().find(|i| i.tipo == 1000).unwrap();
    assert!(
        !doc.sim_active(m1.id),
        "Potência: Motor desligado se disjuntor Q1 estiver aberto"
    );

    // Q1 fechado E KM2 fechado -> Eletricidade passa por ambos e motor gira!
    set_manual_by_tag(&mut doc, "-Q1", true);
    set_manual_by_tag(&mut doc, "-SKM2", true);
    step_simulation(&mut doc, 50);
    let m1 = doc.items.iter().find(|i| i.tipo == 1000).unwrap();
    assert!(
        doc.sim_active(m1.id),
        "Potência: Motor DEVE LIGAR quando Q1 E KM2 estiverem fechados"
    );
    assert_eq!(doc.sim.get(m1.id).motor_dir, 1);
    for &w in &wires_bot {
        assert!(doc.sim_potential(w).is_energized());
    }
}

#[test]
fn em_paralelo_basta_um_ramo_fechado() {
    use rustsimu_core::sim::set_manual_by_tag;

    // ==================== 1. CIRCUITO DE COMANDO EM PARALELO (OR / ||) ====================
    // Monta: L1 -> Nó J1
    //               |--> Ramo A: S1 (8000) -->|
    //               |--> Ramo B: S2 (8000) -->|--> Nó J2 -> Bobina KM1 -> Neutro N
    let mut doc = SchematicDocument::default();
    let mut id_counter = 1;
    let mut next_id = || {
        let cur = id_counter;
        id_counter += 1;
        cur
    };

    // Alimentação Fase L em (72, 10)
    let sym_l = find_symbol(3000).unwrap();
    let mut it_l = sym_l.instantiate(next_id(), 72, 10, 0);
    it_l.tag = "-L1".to_string();
    doc.items.push(it_l);

    // Chave S1 (NA) no ramo A em (72, 25): pin 0 em (72, 25), pin 1 em (72, 37)
    let sym_s1 = find_symbol(8000).unwrap();
    let mut it_s1 = sym_s1.instantiate(next_id(), 72, 25, 0);
    it_s1.tag = "-S1".to_string();
    doc.items.push(it_s1);

    // Chave S2 (NA) no ramo B em (84, 25): pin 0 em (84, 25), pin 1 em (84, 37)
    let sym_s2 = find_symbol(8000).unwrap();
    let mut it_s2 = sym_s2.instantiate(next_id(), 84, 25, 0);
    it_s2.tag = "-S2".to_string();
    doc.items.push(it_s2);

    // Bobina KM1 em (72, 50): pin 0 em (72, 50), pin 1 em (72, 62)
    let sym_km = find_symbol(9000).unwrap();
    let mut it_km = sym_km.instantiate(next_id(), 72, 50, 0);
    it_km.tag = "-KM1".to_string();
    doc.items.push(it_km);

    // Alimentação Neutro N em (72, 70, rot 2)
    let sym_n = find_symbol(3001).unwrap();
    let mut it_n = sym_n.instantiate(next_id(), 72, 70, 2);
    it_n.tag = "-N".to_string();
    doc.items.push(it_n);

    // Cabo Fase até o Nó J1 (72, 20)
    doc.items
        .push(SchematicItem::new_wire(next_id(), 4000, 72, 10, 72, 20));
    doc.items
        .push(SchematicItem::new_junction(next_id(), 72, 20));

    // Ramo A: (72, 20) -> (72, 25)
    doc.items
        .push(SchematicItem::new_wire(next_id(), 4000, 72, 20, 72, 25));
    // Saída Ramo A: (72, 37) -> (72, 45)
    doc.items
        .push(SchematicItem::new_wire(next_id(), 4000, 72, 37, 72, 45));

    // Ramo B: (72, 20) -> (84, 20) -> (84, 25)
    doc.items
        .push(SchematicItem::new_wire(next_id(), 4000, 72, 20, 84, 20));
    doc.items
        .push(SchematicItem::new_wire(next_id(), 4000, 84, 20, 84, 25));
    // Saída Ramo B: (84, 37) -> (84, 45) -> (72, 45)
    doc.items
        .push(SchematicItem::new_wire(next_id(), 4000, 84, 37, 84, 45));
    doc.items
        .push(SchematicItem::new_wire(next_id(), 4000, 84, 45, 72, 45));
    doc.items
        .push(SchematicItem::new_junction(next_id(), 72, 45));

    // Cabo de J2 (72, 45) até Bobina A1 (72, 50)
    let w_out = next_id();
    doc.items
        .push(SchematicItem::new_wire(w_out, 4000, 72, 45, 72, 50));
    // Cabo Bobina A2 (72, 62) até Neutro (72, 70)
    doc.items
        .push(SchematicItem::new_wire(next_id(), 4009, 72, 62, 72, 70));

    // Caso 1: (S1=0, S2=0) -> Ambos abertos
    step_simulation(&mut doc, 50);
    let km = doc
        .items
        .iter()
        .find(|i| i.tag == "-KM1" && i.tipo == 9000)
        .unwrap();
    assert!(
        !doc.sim_active(km.id),
        "OR (0,0): Bobina deve estar DESLIGADA"
    );
    assert_eq!(doc.sim_potential(w_out), Potential::None);

    // Caso 2: (S1=1, S2=0) -> S1 fechado, S2 aberto
    // A corrente flui pelo ramo A, alcança o nó J2 e liga a bobina!
    set_manual_by_tag(&mut doc, "-S1", true);
    step_simulation(&mut doc, 50);
    let km = doc
        .items
        .iter()
        .find(|i| i.tag == "-KM1" && i.tipo == 9000)
        .unwrap();
    assert!(
        doc.sim_active(km.id),
        "OR (1,0): Bobina DEVE LIGAR pelo ramo A fechado"
    );
    assert_eq!(doc.sim_potential(w_out), Potential::L1);

    // Caso 3: (S1=0, S2=1) -> S1 aberto, S2 fechado
    // A corrente flui pelo ramo B, alcança o nó J2 e liga a bobina!
    set_manual_by_tag(&mut doc, "-S1", false);
    set_manual_by_tag(&mut doc, "-S2", true);
    step_simulation(&mut doc, 50);
    let km = doc
        .items
        .iter()
        .find(|i| i.tag == "-KM1" && i.tipo == 9000)
        .unwrap();
    assert!(
        doc.sim_active(km.id),
        "OR (0,1): Bobina DEVE LIGAR pelo ramo B fechado"
    );
    assert_eq!(doc.sim_potential(w_out), Potential::L1);

    // Caso 4: (S1=1, S2=1) -> Ambos fechados
    set_manual_by_tag(&mut doc, "-S1", true);
    set_manual_by_tag(&mut doc, "-S2", true);
    step_simulation(&mut doc, 50);
    let km = doc
        .items
        .iter()
        .find(|i| i.tag == "-KM1" && i.tipo == 9000)
        .unwrap();
    assert!(doc.sim_active(km.id), "OR (1,1): Bobina DEVE LIGAR");
    assert_eq!(doc.sim_potential(w_out), Potential::L1);
}

#[test]
fn contactos_e_valvulas_dao_a_mesma_logica() {
    use rustsimu_core::sim::set_manual_by_tag;

    // Monta a lógica clássica: Saída Y = (A || B) && !C
    // Representa:
    // - Ladder: Rung com dois contatos NA em paralelo (A || B) em série com um contato NF (!C) acionando bobina Y
    // - Eletropneumática: Válvula alternadora (OR) alimentando válvula direcional normalmente aberta/fechada e atuando solenoide Y
    // - Eletrohidráulica: Bloqueio de emergência (C) com duplo comando de partida (A ou B)
    let mut doc = SchematicDocument::default();
    let mut id_counter = 1;
    let mut next_id = || {
        let cur = id_counter;
        id_counter += 1;
        cur
    };

    let sym_l = find_symbol(3000).unwrap();
    doc.items.push(sym_l.instantiate(next_id(), 72, 10, 0));

    // Botão de Parada de Emergência C (NF, 8001) em (72, 15): pin 0 em (72, 15), pin 1 em (72, 27)
    let sym_c = find_symbol(8001).unwrap();
    let mut it_c = sym_c.instantiate(next_id(), 72, 15, 0);
    it_c.tag = "-C".to_string();
    doc.items.push(it_c);

    // Bloco paralelo (A || B) abaixo de C:
    // Botão A (NA, 8000) em (72, 35): pin 0 em (72, 35), pin 1 em (72, 47)
    let sym_a = find_symbol(8000).unwrap();
    let mut it_a = sym_a.instantiate(next_id(), 72, 35, 0);
    it_a.tag = "-A".to_string();
    doc.items.push(it_a);

    // Botão B (NA, 8000) em (84, 35): pin 0 em (84, 35), pin 1 em (84, 47)
    let sym_b = find_symbol(8000).unwrap();
    let mut it_b = sym_b.instantiate(next_id(), 84, 35, 0);
    it_b.tag = "-B".to_string();
    doc.items.push(it_b);

    // Bobina Solenoide / Saída Y (9000) em (72, 60): pin 0 em (72, 60), pin 1 em (72, 72)
    let sym_y = find_symbol(9000).unwrap();
    let mut it_y = sym_y.instantiate(next_id(), 72, 60, 0);
    it_y.tag = "-Y".to_string();
    doc.items.push(it_y);

    let sym_n = find_symbol(3001).unwrap();
    doc.items.push(sym_n.instantiate(next_id(), 72, 80, 2));

    // Fiação:
    // L -> C (72, 10) -> (72, 15)
    doc.items
        .push(SchematicItem::new_wire(next_id(), 4000, 72, 10, 72, 15));
    // C saída (72, 27) -> Nó J1 (72, 30)
    doc.items
        .push(SchematicItem::new_wire(next_id(), 4000, 72, 27, 72, 30));
    doc.items
        .push(SchematicItem::new_junction(next_id(), 72, 30));

    // Ramo A: (72, 30) -> (72, 35) e saída (72, 47) -> (72, 55)
    doc.items
        .push(SchematicItem::new_wire(next_id(), 4000, 72, 30, 72, 35));
    doc.items
        .push(SchematicItem::new_wire(next_id(), 4000, 72, 47, 72, 55));

    // Ramo B: (72, 30) -> (84, 30) -> (84, 35) e saída (84, 47) -> (84, 55) -> (72, 55)
    doc.items
        .push(SchematicItem::new_wire(next_id(), 4000, 72, 30, 84, 30));
    doc.items
        .push(SchematicItem::new_wire(next_id(), 4000, 84, 30, 84, 35));
    doc.items
        .push(SchematicItem::new_wire(next_id(), 4000, 84, 47, 84, 55));
    doc.items
        .push(SchematicItem::new_wire(next_id(), 4000, 84, 55, 72, 55));
    doc.items
        .push(SchematicItem::new_junction(next_id(), 72, 55));

    // J2 (72, 55) -> Y (72, 60) e Y (72, 72) -> N (72, 80)
    doc.items
        .push(SchematicItem::new_wire(next_id(), 4000, 72, 55, 72, 60));
    doc.items
        .push(SchematicItem::new_wire(next_id(), 4009, 72, 72, 72, 80));

    // Valida todas as 8 combinações da tabela verdade: Y = (A || B) && !C_pressed
    for (a_val, b_val, c_pressed) in [
        (false, false, false), // 0, 0, !0 -> Y=0
        (false, true, false),  // 0, 1, !0 -> Y=1
        (true, false, false),  // 1, 0, !0 -> Y=1
        (true, true, false),   // 1, 1, !0 -> Y=1
        (false, false, true),  // 0, 0, !1 -> Y=0
        (false, true, true),   // 0, 1, !1 -> Y=0 (Emergência bloqueia mesmo com B ligado!)
        (true, false, true),   // 1, 0, !1 -> Y=0 (Emergência bloqueia mesmo com A ligado!)
        (true, true, true),    // 1, 1, !1 -> Y=0 (Emergência bloqueia mesmo com A e B ligados!)
    ] {
        set_manual_by_tag(&mut doc, "-A", a_val);
        set_manual_by_tag(&mut doc, "-B", b_val);
        set_manual_by_tag(&mut doc, "-C", c_pressed);
        step_simulation(&mut doc, 50);

        let expected = (a_val || b_val) && !c_pressed;
        let y_id = doc
            .items
            .iter()
            .find(|i| i.tag == "-Y" && i.tipo == 9000)
            .unwrap()
            .id;
        let y_active = doc.sim_active(y_id);
        assert_eq!(
            y_active, expected,
            "Falha na tabela verdade para A={}, B={}, C_pressed={}: esperado {}, obtido {}",
            a_val, b_val, c_pressed, expected, y_active
        );
    }
}

#[test]
fn sem_fios_nenhuma_carga_fica_ligada() {
    use rustsimu_core::model::MotorMode;
    use rustsimu_core::sim::step_simulation;

    let mut doc = SchematicDocument::default();
    doc.items.clear();

    // Motor 1000 ativo
    let motor = SchematicItem::new_symbol(1, 1000, 100, 100, "-M1");
    doc.items.push(motor);
    let s_motor = doc.sim.get_mut(1);
    s_motor.active = true;
    s_motor.motor_dir = 1;
    s_motor.motor_mode = MotorMode::Direct;

    // Bobina 9000 ativa
    let coil = SchematicItem::new_symbol(2, 9000, 200, 200, "-KM1");
    doc.items.push(coil);
    doc.sim.get_mut(2).active = true;

    // Lâmpada sinaleira 9008 ativa
    let lamp = SchematicItem::new_symbol(3, 9008, 300, 300, "-H1");
    doc.items.push(lamp);
    doc.sim.get_mut(3).active = true;

    // Sem nenhum fio (sem fontes/diferença de potencial)
    step_simulation(&mut doc, 50);

    // Motor, bobina e lâmpada devem ser zerados
    assert!(!doc.sim_active(1), "Motor deve ser desligado sem fios");
    assert_eq!(doc.sim.get(1).motor_dir, 0);
    assert_eq!(doc.sim.get(1).motor_mode, MotorMode::Off);

    assert!(!doc.sim_active(2), "Bobina deve ser desenergizada sem fios");
    assert!(!doc.sim_active(3), "Lâmpada deve ser desligada sem fios");

    // Também valida o ramo num_nodes == 0 estrito (itens sem pinos catalogados)
    let mut doc_empty_nodes = SchematicDocument::default();
    let custom_load = SchematicItem::new_symbol(1, 0, 100, 100, "-H2");
    doc_empty_nodes.items.push(custom_load);
    doc_empty_nodes.sim.get_mut(1).active = true;
    step_simulation(&mut doc_empty_nodes, 50);
    assert!(
        !doc_empty_nodes.sim_active(1),
        "Item sem nós deve ser desativado no ramo num_nodes == 0"
    );
}

#[test]
fn conector_de_dois_bornes_conduz_e_o_de_varios_isola() {
    use rustsimu_core::sim::{
        is_qet_connector_or_terminal, is_qet_splitter_or_passive, step_simulation,
    };
    use rustsimu_core::symbols::svg_symbol::{
        register_parsed_svg, ParsedSvgSymbol, SvgFill, SvgShape,
    };

    // 1. Testa heurísticas de classificação
    assert!(is_qet_connector_or_terminal("terminal/terminal_001.elmt"));
    assert!(is_qet_connector_or_terminal("bornier/bornier_1.elmt"));
    assert!(is_qet_connector_or_terminal(
        "connectors/connector_001.elmt"
    ));
    assert!(is_qet_connector_or_terminal(
        "connectors/kfz_klemme_2pol_001.elmt"
    ));
    assert!(is_qet_splitter_or_passive("connections/combine.elmt"));
    assert!(is_qet_splitter_or_passive("connections/lphd.elmt"));

    // Registra símbolos SVG no cache com 2 terminais e 4 terminais
    let term_circle = |cx: f32, cy: f32| SvgShape::Circle {
        cx,
        cy,
        r: 2.0,
        is_terminal: true,
        fill: SvgFill::None,
    };

    let sym_2pin = ParsedSvgSymbol {
        view_box: (0.0, 0.0, 100.0, 100.0),
        shapes: vec![term_circle(0.0, 0.0), term_circle(20.0, 0.0)],
        pens: Vec::new(),
        term_top_y: 0.0,
        term_bottom_y: 0.0,
        min_term_x: 0.0,
        max_term_x: 20.0,
        is_cade_svg: false,
        is_qet_native: true,
        normalized_scale: 0.30,
        pre_grid_terminals: Vec::new(),
    };
    register_parsed_svg("terminal/test_2pol.elmt", sym_2pin);

    let sym_4pin = ParsedSvgSymbol {
        view_box: (0.0, 0.0, 100.0, 100.0),
        shapes: vec![
            term_circle(0.0, 0.0),
            term_circle(20.0, 0.0),
            term_circle(40.0, 0.0),
            term_circle(60.0, 0.0),
        ],
        pens: Vec::new(),
        term_top_y: 0.0,
        term_bottom_y: 0.0,
        min_term_x: 0.0,
        max_term_x: 60.0,
        is_cade_svg: false,
        is_qet_native: true,
        normalized_scale: 0.30,
        pre_grid_terminals: Vec::new(),
    };
    register_parsed_svg("connectors/test_4pol.elmt", sym_4pin);

    // 2. Conector/borne de 2 pinos conduz entre os pinos 0 e 1
    let mut doc = SchematicDocument::default();
    // Fonte DC+ (3000 = fonte L1/DC+) na posição (100, 100)
    let p_dc = SchematicItem::new_symbol(1, 3000, 100, 100, "+24V");
    // Borne/Conector de 2 pinos: pino 0 em (100, 100), pino 1 em (120, 100)
    let mut terminal = SchematicItem::new_symbol(2, 20000, 100, 100, "-X1");
    terminal.qet_type = Some("terminal/test_2pol.elmt".to_string());
    // Fio de saída conectado ao pino 1 em (120, 100) até (150, 100)
    let wire_out = SchematicItem::new_wire(3, 4000, 120, 100, 150, 100);

    doc.items = vec![p_dc, terminal, wire_out];
    step_simulation(&mut doc, 0);

    // O borne de 2 pinos conduziu de (100, 100) para (120, 100), energizando o fio de saída
    assert!(
        doc.sim_active(3),
        "Conector/borne de 2 pinos deve conduzir a corrente e energizar o circuito a jusante!"
    );
    assert_ne!(doc.sim_potential(3), Potential::None);

    // 3. Conector multipinos (4 pinos) NÃO curto-circuita pinos independentes
    let mut doc_multi = SchematicDocument::default();
    let p_dc2 = SchematicItem::new_symbol(1, 3000, 100, 100, "+24V");
    // Conector de 4 pinos em (100, 100): pino 0 em (100, 100), pino 1 em (120, 100), etc.
    let mut multi_conn = SchematicItem::new_symbol(2, 20000, 100, 100, "-X2");
    multi_conn.qet_type = Some("connectors/test_4pol.elmt".to_string());
    // Fio conectado ao pino 1 em (120, 100)
    let wire_out2 = SchematicItem::new_wire(3, 4000, 120, 100, 150, 100);

    doc_multi.items = vec![p_dc2, multi_conn, wire_out2];
    step_simulation(&mut doc_multi, 0);

    // Como tem 4 pinos (> 2), não conduz cegamente entre pinos distintos
    assert!(
        !doc_multi.sim_active(3),
        "Conector multipinos (> 2) não deve curto-circuitar todos os circuitos!"
    );
    assert_eq!(doc_multi.sim_potential(3), Potential::None);
}
