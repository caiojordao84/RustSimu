//! Botões, interruptores, fins de curso, seletores e contactos.

use crate::comum::{pin, wire_between};
use rustsimu_core::model::{SchematicDocument, SchematicItem};
use rustsimu_core::sim::{
    press_component_on_sim, release_component_on_sim, step_simulation,
    toggle_component_on_click_state,
};
use rustsimu_core::symbols::{detect_contact_kind, find_symbol, ContactKind};

#[test]
fn botoes_de_impulso_voltam_ao_largar() {
    let mut doc = SchematicDocument::default();
    // Instancia os 4 tipos de botões pulsadores: 8000 (NO), 8001 (NC), 8002 (NO-NC), 8003 (CON)
    // mais uma chave seletora retentiva 8004 (Switch) para comparar.
    for (idx, tipo) in [8000, 8001, 8002, 8003, 8008].into_iter().enumerate() {
        let sym = find_symbol(tipo).unwrap_or_else(|| panic!("Símbolo {tipo} deve existir"));
        let mut item = sym.instantiate((idx + 1) as i32, (idx as i32) * 30, 30, 0);
        item.tag = format!("-S{}", idx + 1);
        doc.items.push(item);
    }

    // Ao pressionar e soltar os 4 botões (8000, 8001, 8002, 8003), todos voltam para false!
    for id in 1..=4 {
        press_component_on_sim(&mut doc, id);
        step_simulation(&mut doc, 10);
        let it = doc.items.iter().find(|i| i.id == id).unwrap();
        assert!(
            doc.sim.is_latched(it.id) && doc.sim_active(it.id),
            "Botão tipo {} deve ativar enquanto pressionado",
            it.tipo
        );

        release_component_on_sim(&mut doc, id);
        step_simulation(&mut doc, 10);
        let it = doc.items.iter().find(|i| i.id == id).unwrap();
        assert!(
            !doc.sim.is_latched(it.id) && !doc.sim_active(it.id),
            "Botão tipo {} deve voltar ao estado original quando solto",
            it.tipo
        );
    }

    // Já a chave interruptor 8008 (id=5, DJ) é bi-estável: permanece ligada ao soltar o mouse,
    // e só desliga no próximo clique.
    press_component_on_sim(&mut doc, 5);
    release_component_on_sim(&mut doc, 5);
    step_simulation(&mut doc, 10);
    let sw = doc.items.iter().find(|i| i.id == 5).unwrap();
    assert!(doc.sim.is_latched(sw.id) && doc.sim_active(sw.id));

    press_component_on_sim(&mut doc, 5);
    release_component_on_sim(&mut doc, 5);
    step_simulation(&mut doc, 10);
    let sw = doc.items.iter().find(|i| i.id == 5).unwrap();
    assert!(!doc.sim.is_latched(sw.id) && !doc.sim_active(sw.id));
}

#[test]
fn interruptores_ficam_e_botoes_voltam() {
    use rustsimu_core::sim::{
        is_momentary_button, press_component_on_sim, release_component_on_sim,
    };

    // 1. Verifica momentâneos (pulsadores simples, cogumelos simples 8004..=8007, fins de curso 8012..=8015)
    for &m in &[
        8000, 8001, 8002, 8003, 8004, 8005, 8006, 8007, 8012, 8013, 8014, 8015, 8023,
    ] {
        assert!(
            is_momentary_button(m),
            "Tipo {} deve ser momentâneo (diferencial/pulsador)",
            m
        );
    }
    // 2. Verifica retentivos / bi-estáveis (interruptores 8008..=8011, chaves 8020..=8022, emergências 8030..=8034)
    for &b in &[
        8008, 8009, 8010, 8011, 8020, 8021, 8022, 8030, 8031, 8032, 8033, 8034,
    ] {
        assert!(
            !is_momentary_button(b),
            "Tipo {} deve ser bi-estável / retentivo",
            b
        );
    }

    let mut doc = rustsimu_core::model::SchematicDocument::default();
    doc.items.clear();

    // 3. Insere um botão pulsador momentâneo (8000), um interruptor retentivo (8008) e uma emergência NF (8030)
    let mut btn_mom = rustsimu_core::model::SchematicItem::new_symbol(1, 8000, 50, 50, "-S1");
    btn_mom.pins[0] = "13".to_string();
    btn_mom.pins[1] = "14".to_string();
    let mut sw_ret = rustsimu_core::model::SchematicItem::new_symbol(2, 8008, 100, 50, "-DJ");
    sw_ret.pins[0] = "13".to_string();
    sw_ret.pins[1] = "14".to_string();
    let mut emg_nc = rustsimu_core::model::SchematicItem::new_symbol(3, 8030, 150, 50, "-S0");
    emg_nc.pins[0] = "11".to_string();
    emg_nc.pins[1] = "12".to_string();

    doc.items.push(btn_mom);
    doc.items.push(sw_ret);
    doc.items.push(emg_nc);

    // Pressiona o botão momentâneo -> fica ativo
    press_component_on_sim(&mut doc, 1);
    assert!(
        doc.sim.is_latched(1),
        "Botão momentâneo deve ficar ativo ao pressionar"
    );

    // Solta o botão momentâneo -> volta a repouso
    release_component_on_sim(&mut doc, 1);
    assert!(
        !doc.sim.is_latched(1),
        "Botão momentâneo deve soltar ao liberar o mouse"
    );

    // Pressiona a chave interruptor (8008) -> retém ativo
    press_component_on_sim(&mut doc, 2);
    assert!(doc.sim.is_latched(2), "Chave interruptor deve reter ativo");

    // Solta a chave interruptor -> DEVE CONTINUAR ATIVO (retentivo/bi-estável)
    release_component_on_sim(&mut doc, 2);
    assert!(
        doc.sim.is_latched(2),
        "Chave interruptor deve permanecer retida após soltar mouse"
    );

    // Segundo clique na chave interruptor -> desativa (alterna)
    press_component_on_sim(&mut doc, 2);
    assert!(
        !doc.sim.is_latched(2),
        "Segundo clique desativa chave interruptor"
    );

    // Pressiona o botão de emergência retentivo (8030)
    press_component_on_sim(&mut doc, 3);
    assert!(
        doc.sim.is_latched(3),
        "Botão de emergência deve travar ao pressionar"
    );
    release_component_on_sim(&mut doc, 3);
    assert!(
        doc.sim.is_latched(3),
        "Botão de emergência retém travado ao soltar mouse"
    );
    press_component_on_sim(&mut doc, 3);
    assert!(
        !doc.sim.is_latched(3),
        "Segundo clique destrava o botão de emergência"
    );
}

#[test]
fn inversora_e_fins_de_curso_conduzem_pelo_par_certo() {
    use rustsimu_core::model::Potential;
    use rustsimu_core::sim::step_simulation;

    let mut doc = rustsimu_core::model::SchematicDocument::default();
    doc.items.clear();

    let sym_l1 = find_symbol(3000).unwrap();
    let sym_n = find_symbol(3001).unwrap();
    let sym_cross = find_symbol(8022).unwrap();

    let src_l1 = sym_l1.instantiate(1, 50, 40, 0);
    let src_n = sym_n.instantiate(2, 56, 40, 0);
    let cross = sym_cross.instantiate(3, 50, 50, 0);

    let wp_l1 = sym_l1.world_pins(&src_l1);
    let wp_n = sym_n.world_pins(&src_n);
    let wp_cross = sym_cross.world_pins(&cross);

    let pt_l1 = wp_l1[0].2;
    let pt_n = wp_n[0].2;
    let pt_c0 = wp_cross[0].2; // pino 0 ("1")
    let pt_c1 = wp_cross[1].2; // pino 1 ("3")
    let pt_c2 = wp_cross[2].2; // pino 2 ("2")
    let pt_c3 = wp_cross[3].2; // pino 3 ("4")

    doc.items.push(src_l1);
    doc.items.push(src_n);
    doc.items.push(cross);

    // Fios conectando L1 ao pino 0 e N ao pino 1
    doc.items
        .push(rustsimu_core::model::SchematicItem::new_wire(
            4, 4000, pt_l1.0, pt_l1.1, pt_c0.0, pt_c0.1,
        ));
    doc.items
        .push(rustsimu_core::model::SchematicItem::new_wire(
            5, 4002, pt_n.0, pt_n.1, pt_c1.0, pt_c1.1,
        ));

    // Cabos de saída a partir dos pinos 2 e 3
    doc.items
        .push(rustsimu_core::model::SchematicItem::new_wire(
            6,
            4000,
            pt_c2.0,
            pt_c2.1,
            pt_c2.0,
            pt_c2.1 + 20,
        ));
    doc.items
        .push(rustsimu_core::model::SchematicItem::new_wire(
            7,
            4002,
            pt_c3.0,
            pt_c3.1,
            pt_c3.0,
            pt_c3.1 + 20,
        ));

    // Executa simulação em repouso (cross.sim_manual_latched = false)
    // No repouso: conexão direta -> pino 0 (L1) liga ao pino 2 (fio 6), pino 1 (N) liga ao pino 3 (fio 7)
    step_simulation(&mut doc, 50);

    let pot_out_left = doc.sim_potential(6);
    let pot_out_right = doc.sim_potential(7);
    assert_eq!(
        pot_out_left,
        Potential::L1,
        "Em repouso, saída esquerda deve ser L1"
    );
    assert_eq!(
        pot_out_right,
        Potential::N,
        "Em repouso, saída direita deve ser N"
    );

    // Ativa a chave inversora (cross.sim_manual_latched = true)
    // No ativo: conexão cruzada -> pino 0 (L1) liga ao pino 3 (fio 7), pino 1 (N) liga ao pino 2 (fio 6)
    doc.sim.get_mut(3).manual_latched = true;
    step_simulation(&mut doc, 50);

    let pot_out_left_inv = doc.sim_potential(6);
    let pot_out_right_inv = doc.sim_potential(7);
    assert_eq!(
        pot_out_left_inv,
        Potential::N,
        "Ao inverter, saída esquerda deve trocar para N"
    );
    assert_eq!(
        pot_out_right_inv,
        Potential::L1,
        "Ao inverter, saída direita deve trocar para L1"
    );
}

#[test]
fn contactos_de_fim_de_curso_e_do_rele_termico() {
    use rustsimu_core::model::Potential;
    use rustsimu_core::sim::step_simulation;

    let mut doc = rustsimu_core::model::SchematicDocument::default();
    doc.items.clear();

    // 1. Fonte L1 em (50, 40)
    let sym_l1 = find_symbol(3000).unwrap();
    let src_l1 = sym_l1.instantiate(1, 50, 40, 0);
    let pt_l1 = sym_l1.world_pins(&src_l1)[0].2;
    doc.items.push(src_l1);

    // 2. Fim de curso NA (8012) e NF (8013)
    let sym_no = find_symbol(8012).unwrap();
    let sym_nc = find_symbol(8013).unwrap();
    let lim_no = sym_no.instantiate(2, 50, 50, 0);
    let lim_nc = sym_nc.instantiate(3, 80, 50, 0);

    let wp_no = sym_no.world_pins(&lim_no);
    let wp_nc = sym_nc.world_pins(&lim_nc);

    doc.items.push(lim_no);
    doc.items.push(lim_nc);

    // Fios de entrada: L1 -> pino 0 de lim_no e lim_nc
    doc.items
        .push(rustsimu_core::model::SchematicItem::new_wire(
            4,
            4000,
            pt_l1.0,
            pt_l1.1,
            wp_no[0].2 .0,
            wp_no[0].2 .1,
        ));
    doc.items
        .push(rustsimu_core::model::SchematicItem::new_wire(
            5,
            4000,
            pt_l1.0,
            pt_l1.1,
            wp_nc[0].2 .0,
            wp_nc[0].2 .1,
        ));

    // Fios de saída: pino 1 -> carga
    doc.items
        .push(rustsimu_core::model::SchematicItem::new_wire(
            6,
            4000,
            wp_no[1].2 .0,
            wp_no[1].2 .1,
            wp_no[1].2 .0,
            wp_no[1].2 .1 + 20,
        ));
    doc.items
        .push(rustsimu_core::model::SchematicItem::new_wire(
            7,
            4000,
            wp_nc[1].2 .0,
            wp_nc[1].2 .1,
            wp_nc[1].2 .0,
            wp_nc[1].2 .1 + 20,
        ));

    // Em repouso: NO aberto (saída None), NC fechado (saída L1)
    step_simulation(&mut doc, 50);
    assert_eq!(doc.sim_potential(6), Potential::None);
    assert_eq!(doc.sim_potential(7), Potential::L1);

    // Ativa ambos os fins de curso: NO fecha (saída L1), NC abre (saída None)
    doc.sim.get_mut(2).manual_latched = true;
    doc.sim.get_mut(3).manual_latched = true;
    step_simulation(&mut doc, 50);
    assert_eq!(doc.sim_potential(6), Potential::L1);
    assert_eq!(doc.sim_potential(7), Potential::None);

    // 3. Testa atuação do relé térmico pai (6007) sobre contato auxiliar térmico duplo (8018)
    let sym_f = find_symbol(6007).unwrap();
    let sym_f_aux = find_symbol(8018).unwrap();
    let mut r_term = sym_f.instantiate(10, 120, 50, 0);
    r_term.tag = "-F1".to_string();
    let mut aux_term = sym_f_aux.instantiate(11, 150, 50, 0);
    aux_term.tag = "-F1".to_string();

    let wp_aux = sym_f_aux.world_pins(&aux_term);
    // pino 0 ("95") e pino 2 ("96") formam o contato NF
    // pino 1 ("97") e pino 3 ("98") formam o contato NA
    doc.items.push(r_term);
    doc.items.push(aux_term);

    // Alimenta 95 (NF) e 97 (NA) com L1
    doc.items
        .push(rustsimu_core::model::SchematicItem::new_wire(
            12,
            4000,
            pt_l1.0,
            pt_l1.1,
            wp_aux[0].2 .0,
            wp_aux[0].2 .1,
        ));
    doc.items
        .push(rustsimu_core::model::SchematicItem::new_wire(
            13,
            4000,
            pt_l1.0,
            pt_l1.1,
            wp_aux[1].2 .0,
            wp_aux[1].2 .1,
        ));
    // Saídas de 96 (NF) e 98 (NA)
    doc.items
        .push(rustsimu_core::model::SchematicItem::new_wire(
            14,
            4000,
            wp_aux[2].2 .0,
            wp_aux[2].2 .1,
            wp_aux[2].2 .0,
            wp_aux[2].2 .1 + 20,
        ));
    doc.items
        .push(rustsimu_core::model::SchematicItem::new_wire(
            15,
            4000,
            wp_aux[3].2 .0,
            wp_aux[3].2 .1,
            wp_aux[3].2 .0,
            wp_aux[3].2 .1 + 20,
        ));

    // Em repouso do relé térmico: 95-96 conduz (fio 14 = L1), 97-98 aberto (fio 15 = None)
    step_simulation(&mut doc, 50);
    assert_eq!(doc.sim_potential(14), Potential::L1);
    assert_eq!(doc.sim_potential(15), Potential::None);

    // Dispara o relé térmico principal -F1 -> o contato auxiliar 8018 comuta automaticamente via tag!
    doc.sim.get_mut(10).manual_latched = true;
    step_simulation(&mut doc, 50);
    assert_eq!(
        doc.sim_potential(14),
        Potential::None,
        "95-96 abre quando -F1 desarma"
    );
    assert_eq!(
        doc.sim_potential(15),
        Potential::L1,
        "97-98 fecha quando -F1 desarma"
    );
}

#[test]
fn contactos_comutadores_7003_e_7007() {
    assert_eq!(
        detect_contact_kind(7003, &[]),
        Some(ContactKind::Changeover)
    );
    assert_eq!(
        detect_contact_kind(7007, &[]),
        Some(ContactKind::TimedChangeover)
    );

    let mut doc = SchematicDocument::default();
    let src_l = SchematicItem::new_symbol(1, 3000, 30, 12, "");
    let src_n = SchematicItem::new_symbol(2, 3001, 90, 120, "");
    let btn = SchematicItem::new_symbol(3, 8000, 30, 24, "-S1");
    let coil = SchematicItem::new_symbol(4, 9000, 30, 60, "-KM1");
    let mut ton = SchematicItem::new_symbol(5, 9004, 60, 60, "-KT1");
    ton.value = "1".to_string();
    let con_inst = SchematicItem::new_symbol(6, 7003, 90, 24, "-KM1");
    let con_ton = SchematicItem::new_symbol(7, 7007, 132, 24, "-KT1");
    let h_nc = SchematicItem::new_symbol(8, 9008, 90, 66, "-H1");
    let h_no = SchematicItem::new_symbol(9, 9008, 108, 66, "-H2");
    let h_ton_no = SchematicItem::new_symbol(10, 9008, 150, 66, "-H3");

    let c7003_com = pin(7003, 90, 24, 0);
    let c7003_nc = pin(7003, 90, 24, 1);
    let c7003_no = pin(7003, 90, 24, 2);
    let c7007_com = pin(7007, 132, 24, 0);
    let c7007_no = pin(7007, 132, 24, 2);

    doc.items.extend([
        src_l,
        src_n,
        btn,
        coil,
        ton,
        con_inst,
        con_ton,
        h_nc,
        h_no,
        h_ton_no,
        // Barramento L1 no topo
        wire_between(11, 4000, (30, 12), (c7007_com.0, 12)),
        wire_between(12, 4000, (30, 12), pin(8000, 30, 24, 0)),
        wire_between(13, 4000, pin(8000, 30, 24, 1), pin(9000, 30, 60, 0)),
        wire_between(14, 4000, pin(9000, 30, 60, 0), pin(9004, 60, 60, 0)),
        wire_between(15, 4000, (c7003_com.0, 12), c7003_com),
        wire_between(16, 4000, (c7007_com.0, 12), c7007_com),
        wire_between(17, 4000, c7003_nc, pin(9008, 90, 66, 0)),
        wire_between(18, 4000, c7003_no, pin(9008, 108, 66, 0)),
        wire_between(19, 4000, c7007_no, pin(9008, 150, 66, 0)),
        // Barramento Neutro em baixo
        wire_between(20, 4009, (30, 120), (150, 120)),
        wire_between(21, 4009, pin(9000, 30, 60, 1), (30, 120)),
        wire_between(22, 4009, pin(9004, 60, 60, 1), (60, 120)),
        wire_between(23, 4009, pin(9008, 90, 66, 1), (90, 120)),
        wire_between(24, 4009, pin(9008, 108, 66, 1), (108, 120)),
        wire_between(25, 4009, pin(9008, 150, 66, 1), (150, 120)),
    ]);

    // Em repouso: 7003 conduz pelo pino NF (-H1 ligado, -H2 desligado)
    step_simulation(&mut doc, 40);
    assert!(doc.sim.get(8).active, "7003 NC deve conduzir em repouso");
    assert!(!doc.sim.get(9).active);
    assert!(!doc.sim.get(10).active);

    // Pressiona -S1: -KM1 aciona imediatamente (7003 comuta para -H2), -KT1 inicia contagem
    doc.sim.get_mut(3).manual_latched = true;
    step_simulation(&mut doc, 50);
    assert!(!doc.sim.get(8).active);
    assert!(doc.sim.get(9).active, "7003 NA deve conduzir quando ativo");
    assert!(!doc.sim.get(10).active, "7007 ainda nao atingiu 1s");

    // Após completar 1s, 7007 comuta para 15-18 e acende -H3
    step_simulation(&mut doc, 1000);
    assert!(
        doc.sim.get(10).active,
        "7007 deve fechar 15-18 apos tempo On-Delay"
    );
}

#[test]
fn interruptores_de_potencia_e_encravamento_mecanico_2009() {
    let mut doc = SchematicDocument::default();
    let src = SchematicItem::new_symbol(1, 3003, 30, 0, "");
    let km1_coil = SchematicItem::new_symbol(2, 9000, 30, 60, "-KM1");
    let km2 = SchematicItem::new_symbol(3, 9000, 120, 60, "-KM2");
    let k1 = SchematicItem::new_symbol(4, 2002, 30, 150, "-KM1");
    let k2 = SchematicItem::new_symbol(5, 2002, 120, 150, "-KM2");
    let interlock = SchematicItem::new_symbol(6, 2009, 90, 150, "-KM1/-KM2");
    let s2 = SchematicItem::new_symbol(7, 8000, 120, 30, "-S2");

    doc.items.extend([
        src,
        km1_coil,
        km2,
        k1,
        k2,
        interlock,
        s2,
        wire_between(10, 4000, pin(3003, 30, 0, 0), pin(9000, 30, 60, 0)),
        wire_between(11, 4009, pin(3003, 30, 0, 1), pin(9000, 30, 60, 1)),
        wire_between(12, 4000, pin(3003, 30, 0, 0), pin(8000, 120, 30, 0)),
        wire_between(13, 4000, pin(8000, 120, 30, 1), pin(9000, 120, 60, 0)),
        wire_between(14, 4009, pin(3003, 30, 0, 1), pin(9000, 120, 60, 1)),
    ]);

    // -KM1 energiza primeiro; -S2 pressionado tenta energizar -KM2, mas 2009 bloqueia K2
    step_simulation(&mut doc, 40);
    assert!(doc.sim.get(4).active, "Contator K1 fecha normalmente");

    press_component_on_sim(&mut doc, 7);
    step_simulation(&mut doc, 40);
    assert!(
        !doc.sim.get(5).active,
        "Intertravamento mecanico 2009 deve impedir K2 enquanto K1 estiver fechado"
    );

    // Interruptor manual tetrapolar 2005 e unipolar 2007
    doc.items
        .push(SchematicItem::new_symbol(30, 2007, 240, 60, "-Q3"));
    doc.items
        .push(SchematicItem::new_symbol(31, 9008, 240, 150, "-H3"));
    doc.items.extend([
        wire_between(32, 4000, pin(3003, 30, 0, 0), pin(2007, 240, 60, 0)),
        wire_between(33, 4000, pin(2007, 240, 60, 1), pin(9008, 240, 150, 0)),
        wire_between(34, 4009, pin(3003, 30, 0, 1), pin(9008, 240, 150, 1)),
    ]);
    toggle_component_on_click_state(&doc.items, &mut doc.sim, 30);
    step_simulation(&mut doc, 40);
    assert!(doc.sim.get(31).active, "Interruptor 1P 2007 conduz fechado");
}

#[test]
fn seletores_inversora_e_botao_de_painel() {
    let mut doc = SchematicDocument::default();
    let src = SchematicItem::new_symbol(1, 3003, 30, 30, "");
    let sel3 = SchematicItem::new_symbol(2, 8020, 30, 60, "-S1");
    let h_a = SchematicItem::new_symbol(3, 9008, 30, 150, "-HA");
    let h_b = SchematicItem::new_symbol(4, 9008, 60, 150, "-HB");

    // 2D pushbutton (8023) em tag "-S2" controlando NA 8000 com tag "-S2"
    let mut btn2d = SchematicItem::new_symbol(5, 8023, 180, 30, "-S2");
    btn2d.subvariant = 1; // Com trava
    let linked_no = SchematicItem::new_symbol(6, 8000, 180, 60, "-S2");
    let h_2d = SchematicItem::new_symbol(7, 9008, 180, 150, "-H2D");

    doc.items.extend([
        src,
        sel3,
        h_a,
        h_b,
        btn2d,
        linked_no,
        h_2d,
        wire_between(10, 4000, pin(3003, 30, 30, 0), pin(8020, 30, 60, 0)),
        wire_between(11, 4000, pin(3003, 30, 30, 0), pin(8020, 30, 60, 1)),
        wire_between(12, 4000, pin(8020, 30, 60, 2), pin(9008, 30, 150, 0)),
        wire_between(13, 4009, pin(3003, 30, 30, 1), pin(9008, 30, 150, 1)),
        wire_between(14, 4000, pin(8020, 30, 60, 3), pin(9008, 60, 150, 0)),
        wire_between(15, 4009, pin(3003, 30, 30, 1), pin(9008, 60, 150, 1)),
        wire_between(16, 4000, pin(3003, 30, 30, 0), pin(8000, 180, 60, 0)),
        wire_between(17, 4000, pin(8000, 180, 60, 1), pin(9008, 180, 150, 0)),
        wire_between(18, 4009, pin(3003, 30, 30, 1), pin(9008, 180, 150, 1)),
    ]);

    step_simulation(&mut doc, 40);
    assert!(
        !doc.sim.get(3).active && !doc.sim.get(4).active,
        "Posicao 0"
    );

    toggle_component_on_click_state(&doc.items, &mut doc.sim, 2); // pos I
    step_simulation(&mut doc, 40);
    assert!(doc.sim.get(3).active && !doc.sim.get(4).active, "Posicao I");

    toggle_component_on_click_state(&doc.items, &mut doc.sim, 2); // pos II
    step_simulation(&mut doc, 40);
    assert!(
        !doc.sim.get(3).active && doc.sim.get(4).active,
        "Posicao II"
    );

    toggle_component_on_click_state(&doc.items, &mut doc.sim, 2); // volta para 0
    assert_eq!(doc.sim.get(2).switch_pos, 0);

    // Seletor 4 posicoes (8021) + Crossover (8022)
    doc.items
        .push(SchematicItem::new_symbol(30, 8021, 300, 60, "-S3"));
    doc.items
        .push(SchematicItem::new_symbol(31, 8022, 420, 60, "-S4"));
    toggle_component_on_click_state(&doc.items, &mut doc.sim, 30);
    assert_eq!(doc.sim.get(30).switch_pos, 1);
    toggle_component_on_click_state(&doc.items, &mut doc.sim, 30);
    toggle_component_on_click_state(&doc.items, &mut doc.sim, 30);
    assert_eq!(doc.sim.get(30).switch_pos, 3);
    toggle_component_on_click_state(&doc.items, &mut doc.sim, 30);
    assert_eq!(doc.sim.get(30).switch_pos, 0);
    toggle_component_on_click_state(&doc.items, &mut doc.sim, 31);
    assert!(doc.sim.get(31).manual_latched);

    // 8023 com trava aciona grupo "-S2"
    toggle_component_on_click_state(&doc.items, &mut doc.sim, 5);
    step_simulation(&mut doc, 40);
    assert!(
        doc.sim.get(7).active,
        "Botao 2D 8023 aciona contatos de mesma tag"
    );
}
