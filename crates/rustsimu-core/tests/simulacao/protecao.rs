//! Fusíveis, disjuntores, diferenciais, relés de proteção e o que os faz disparar.

use crate::comum::{pin, wire_between};
use rustsimu_core::model::{Potential, SchematicDocument, SchematicItem};
use rustsimu_core::sim::{
    step_simulation, toggle_component_on_click_state, trigger_pop_overvoltage, trigger_rcd_test,
};
use rustsimu_core::symbols::dictionary::ConceptDictionary;
use rustsimu_core::symbols::find_symbol;

#[test]
fn o_disjuntor_de_tres_polos_dispara_num_curto_entre_fases_e_rearma() {
    let mut doc = SchematicDocument::default();
    doc.items.clear();
    let sym_src3 = find_symbol(3004).unwrap();
    let sym_q3p = find_symbol(6003).unwrap();

    let src = sym_src3.instantiate(1, 20, 20, 0);
    let wp_src = sym_src3.world_pins(&src);

    let mut q1 = sym_q3p.instantiate(2, 20, 40, 0);
    q1.tag = "-Q1".to_string();
    let wp_q1 = sym_q3p.world_pins(&q1);

    doc.items.push(src);
    doc.items.push(q1);

    // Fios de alimentação: L1, L2, L3 para entradas do disjuntor (pinos 0, 1, 2)
    doc.items
        .push(wire_between(3, 4000, wp_src[0].2, wp_q1[0].2));
    doc.items
        .push(wire_between(4, 4000, wp_src[1].2, wp_q1[1].2));
    doc.items
        .push(wire_between(5, 4000, wp_src[2].2, wp_q1[2].2));

    // Fio de curto-circuito franco entre saída L1 (pino 3) e saída L2 (pino 4)
    let sc_wire_id = 6;
    doc.items
        .push(wire_between(sc_wire_id, 4000, wp_q1[3].2, wp_q1[4].2));

    // Em repouso (disjuntor aberto), nada conduz a jusante e o disjuntor está sem falha
    step_simulation(&mut doc, 50);
    assert!(!doc.sim.is_latched(2));
    assert!(!doc.sim.get(2).fault);

    // Fecha o disjuntor -Q1 -> a corrente de curto entre L1 e L2 faz o disjuntor DESARMAR (trip magnético)!
    doc.sim.get_mut(2).manual_latched = true;
    step_simulation(&mut doc, 50);

    assert!(
        !doc.sim.is_latched(2),
        "O disjuntor -Q1 deve desarmar (abrir) por curto-circuito!"
    );
    assert!(
        doc.sim.get(2).fault,
        "O disjuntor -Q1 deve registrar estado de trip/falha!"
    );
    assert!(
        !doc.sim_active(2),
        "O disjuntor desarmado não deve conduzir!"
    );

    // Como o disjuntor desarmou, as saídas são desenergizadas, extinguindo o curto
    let sc_wire_pot = doc.sim_potential(sc_wire_id);
    assert_ne!(
        sc_wire_pot,
        Potential::ShortCircuit,
        "A abertura do disjuntor deve extinguir o curto a jusante"
    );

    // Tirado o curto, rearma-se e fica fechado.
    doc.items.retain(|i| i.id != sc_wire_id);
    toggle_component_on_click_state(&doc.items, &mut doc.sim, 2);
    assert!(doc.sim.is_latched(2));
    assert!(
        !doc.sim.get(2).fault,
        "O rearme do disjuntor deve limpar o flag de trip"
    );

    step_simulation(&mut doc, 50);
    assert!(
        doc.sim.is_latched(2),
        "Sem curto-circuito, o disjuntor deve permanecer fechado"
    );
    assert!(!doc.sim.get(2).fault);
}

#[test]
fn o_disjuntor_de_um_polo_dispara_num_curto_ao_neutro() {
    let mut doc = SchematicDocument::default();
    doc.items.clear();
    let sym_l1 = find_symbol(3000).unwrap();
    let sym_n = find_symbol(3001).unwrap();
    let sym_q1p = find_symbol(6000).unwrap();

    let l1 = sym_l1.instantiate(10, 10, 10, 0);
    let n = sym_n.instantiate(11, 30, 10, 0);
    let mut q2 = sym_q1p.instantiate(12, 10, 30, 0);
    q2.tag = "-Q2".to_string();

    let wp_l1 = sym_l1.world_pins(&l1);
    let wp_n = sym_n.world_pins(&n);
    let wp_q2 = sym_q1p.world_pins(&q2);

    doc.items.push(l1);
    doc.items.push(n);
    doc.items.push(q2);
    doc.sim.get_mut(12).manual_latched = true; // Fecha o disjuntor

    // Alimentação L1 -> entrada pino 0 de -Q2
    doc.items
        .push(wire_between(13, 4000, wp_l1[0].2, wp_q2[0].2));
    // Curto direto: saída pino 1 de -Q2 -> Neutro N
    doc.items
        .push(wire_between(14, 4009, wp_q2[1].2, wp_n[0].2));

    step_simulation(&mut doc, 50);
    assert!(
        !doc.sim.is_latched(12),
        "Disjuntor 1P deve desarmar por curto fase-neutro!"
    );
    assert!(doc.sim.get(12).fault);
}

#[test]
fn o_fusivel_seccionador_funde_num_curto() {
    let sym_src3 = find_symbol(3004).unwrap();
    let mut doc = SchematicDocument::default();
    doc.items.clear();
    let sym_f3p = find_symbol(5008).unwrap();
    let src3 = sym_src3.instantiate(20, 10, 10, 0);
    let wp_src3 = sym_src3.world_pins(&src3);
    let mut f1 = sym_f3p.instantiate(21, 10, 30, 0);
    f1.tag = "-F1".to_string();
    let wp_f1 = sym_f3p.world_pins(&f1);

    doc.items.push(src3);
    doc.items.push(f1);
    doc.sim.get_mut(21).manual_latched = true; // Fecha a seccionadora fusível

    // Alimenta L1 e L2 no fusível
    doc.items
        .push(wire_between(22, 4000, wp_src3[0].2, wp_f1[0].2));
    doc.items
        .push(wire_between(23, 4000, wp_src3[1].2, wp_f1[1].2));
    // Curto entre saídas L1 (pino 3) e L2 (pino 4) do fusível
    doc.items
        .push(wire_between(24, 4000, wp_f1[3].2, wp_f1[4].2));

    step_simulation(&mut doc, 50);
    assert!(doc.sim.is_latched(21), "O seccionador continua fechado");
    assert_eq!(
        doc.sim.get(21).blown_poles,
        0b011,
        "Fundem os cartuchos das duas fases em curto"
    );
    assert!(
        doc.sim.get(21).fault,
        "Fusível queimado deve registrar estado de falha"
    );
}

#[test]
fn o_fusivel_fixo_funde_num_curto() {
    let sym_src3 = find_symbol(3004).unwrap();
    let mut doc = SchematicDocument::default();
    doc.items.clear();
    let sym_f3_fixed = find_symbol(5003).unwrap();
    let src4 = sym_src3.instantiate(30, 10, 10, 0);
    let wp_src4 = sym_src3.world_pins(&src4);
    let mut f2 = sym_f3_fixed.instantiate(31, 10, 30, 0);
    f2.tag = "-F2".to_string();
    let wp_f2 = sym_f3_fixed.world_pins(&f2);

    doc.items.push(src4);
    doc.items.push(f2);
    doc.items
        .push(wire_between(32, 4000, wp_src4[0].2, wp_f2[0].2));
    doc.items
        .push(wire_between(33, 4000, wp_src4[1].2, wp_f2[1].2));
    doc.items
        .push(wire_between(34, 4000, wp_f2[3].2, wp_f2[4].2));

    step_simulation(&mut doc, 50);
    assert!(
        doc.sim.is_latched(31),
        "Fusível fixo deve queimar (sim_manual_latched: true)!"
    );
    assert!(doc.sim.get(31).fault);
    assert!(!doc.sim_active(31));
}

#[test]
fn fusivel_de_um_qet_fundido_abre_o_circuito() {
    use rustsimu_core::sim::{is_fuse, is_qet_splitter_or_passive, step_simulation};

    // 1. Valida que o nome "fuse" NÃO é mais considerado splitter/passivo contínuo
    assert!(
        !is_qet_splitter_or_passive("qet:protection/fuse.elmt"),
        "Fusível QET não pode ser tratado como splitter passivo (circuito fechado incondicional)"
    );
    assert!(!is_qet_splitter_or_passive("fuse_10a.elmt"));
    assert!(!is_qet_splitter_or_passive("fusible_nh00.elmt"));

    // 2. Cria item representando fusível QET
    let mut qet_fuse = SchematicItem::new_symbol(10, 0, 100, 100, "-F1");
    qet_fuse.qet_type = Some("qet:protection/fuse.elmt".to_string());
    assert!(is_fuse(&qet_fuse), "Deve ser reconhecido como fusível");

    // 3. Em estado intacto (sim_manual_latched: false), sim_active deve ser true após step
    let mut doc = SchematicDocument::default();
    doc.items.push(qet_fuse.clone());
    step_simulation(&mut doc, 50);

    let fuse_intact = &doc.items[0];
    assert!(
        doc.sim_active(fuse_intact.id),
        "Fusível QET intacto deve estar ativo e condutivo"
    );

    // 4. Em estado queimado / desarmado (sim_manual_latched: true), sim_active deve ser false
    let mut doc_blown = SchematicDocument::default();
    doc_blown.items.push(qet_fuse);
    doc_blown.sim.get_mut(10).manual_latched = true;
    step_simulation(&mut doc_blown, 50);

    let fuse_blown = &doc_blown.items[0];
    assert!(
        !doc_blown.sim_active(fuse_blown.id),
        "Fusível QET queimado (latched) deve abrir o circuito e ter sim_active: false"
    );
}

#[test]
fn disjuntor_6002_e_guardamotor_6008() {
    let dict = ConceptDictionary::build_builtin();
    let c_mcb = dict
        .get_by_cade_tipo(6002)
        .expect("6002 deve estar mapeado");
    let c_gm = dict
        .get_by_cade_tipo(6008)
        .expect("6008 deve estar mapeado");
    assert_eq!(c_mcb.concept_id, "el.prot.mcb.2p");
    assert_eq!(c_gm.concept_id, "el.prot.motor_breaker.2p");

    for brk_tipo in [6002, 6008] {
        let mut doc = SchematicDocument::default();
        let l1 = SchematicItem::new_symbol(1, 3000, 30, 12, "");
        let brk = SchematicItem::new_symbol(2, brk_tipo, 30, 30, "-Q1");
        let lamp = SchematicItem::new_symbol(3, 9008, 30, 72, "-H1");
        let n_src = SchematicItem::new_symbol(4, 3001, 36, 108, "");

        let p_in = pin(brk_tipo, 30, 30, 0);
        let p_out = pin(brk_tipo, 30, 30, 2);
        let h_in = pin(9008, 30, 72, 0);
        let h_out = pin(9008, 30, 72, 1);

        doc.items.extend([
            l1,
            brk,
            lamp,
            n_src,
            SchematicItem::new_wire(5, 4000, 30, 12, p_in.0, p_in.1),
            SchematicItem::new_wire(6, 4000, p_out.0, p_out.1, h_in.0, h_in.1),
            SchematicItem::new_wire(7, 4009, h_out.0, h_out.1, 36, 108),
        ]);

        // Aberto inicialmente
        step_simulation(&mut doc, 40);
        assert!(!doc.sim.get(3).active);

        // Fecha disjuntor manualmente
        doc.sim.get_mut(2).manual_latched = true;
        step_simulation(&mut doc, 40);
        assert!(doc.sim.get(3).active);

        // Curto-circuito nos bornes de saída força desarme automático
        let p3 = pin(brk_tipo, 30, 30, 1);
        doc.items
            .push(SchematicItem::new_symbol(8, 3001, p3.0, p3.1, ""));
        doc.sim.get_mut(2).manual_latched = true;
        doc.items.push(SchematicItem::new_wire(
            9, 4000, p_out.0, p_out.1, p3.0, p3.1,
        ));
        doc.items.push(SchematicItem::new_wire(
            10,
            4000,
            pin(brk_tipo, 30, 30, 3).0,
            pin(brk_tipo, 30, 30, 3).1,
            p_out.0,
            p_out.1,
        ));
        step_simulation(&mut doc, 40);
        assert!(
            !doc.sim.get(2).manual_latched,
            "Disjuntor {brk_tipo} deve desarmar em curto"
        );
    }
}

#[test]
fn fusiveis_simples_e_seccionaveis() {
    let mut doc = SchematicDocument::default();
    let src = SchematicItem::new_symbol(1, 3003, 30, 30, "");
    let f_simple = SchematicItem::new_symbol(2, 5001, 30, 60, "-F1");
    let h1 = SchematicItem::new_symbol(3, 9008, 30, 150, "-H1");

    let f_secc = SchematicItem::new_symbol(4, 5005, 120, 60, "-Q1");
    let h2 = SchematicItem::new_symbol(5, 9008, 120, 150, "-H2");

    doc.items.extend([
        src,
        f_simple,
        h1,
        f_secc,
        h2,
        wire_between(10, 4000, pin(3003, 30, 30, 0), pin(5001, 30, 60, 0)),
        wire_between(11, 4000, pin(5001, 30, 60, 2), pin(9008, 30, 150, 0)),
        wire_between(12, 4009, pin(3003, 30, 30, 1), pin(9008, 30, 150, 1)),
        wire_between(13, 4000, pin(3003, 30, 30, 0), pin(5005, 120, 60, 0)),
        wire_between(14, 4000, pin(5005, 120, 60, 1), pin(9008, 120, 150, 0)),
        wire_between(15, 4009, pin(3003, 30, 30, 1), pin(9008, 120, 150, 1)),
    ]);

    step_simulation(&mut doc, 40);
    assert!(
        doc.sim.get(3).active,
        "Fusivel simples 5001 conduz fechado por padrao"
    );
    assert!(
        !doc.sim.get(5).active,
        "Fusivel seccionador 5005 inicia aberto"
    );

    toggle_component_on_click_state(&doc.items, &mut doc.sim, 4);
    step_simulation(&mut doc, 40);
    assert!(
        doc.sim.get(5).active,
        "Fusivel seccionador 5005 fecha ao clicar"
    );
}

#[test]
fn descarregador_guardamotor_e_diferencial() {
    let mut doc = SchematicDocument::default();
    let src = SchematicItem::new_symbol(1, 3003, 30, 30, "");
    let rcd = SchematicItem::new_symbol(2, 6005, 30, 60, "-Q1");
    let h1 = SchematicItem::new_symbol(3, 9008, 30, 150, "-H1");

    // DPS 6013 entre fase e PE
    let pe_src = SchematicItem::new_symbol(4, 3002, 120, 30, "");
    let dps = SchematicItem::new_symbol(5, 6013, 120, 60, "-F1");

    // Guardamotor 6012 em 3~ + motor 1000
    let src3 = SchematicItem::new_symbol(6, 3004, 210, 30, "");
    let gm = SchematicItem::new_symbol(7, 6012, 210, 60, "-Q2");
    let mot = SchematicItem::new_symbol(8, 1000, 210, 150, "-M1");

    doc.items.extend([
        src,
        rcd,
        h1,
        pe_src,
        dps,
        src3,
        gm,
        mot,
        wire_between(10, 4000, pin(3003, 30, 30, 0), pin(6005, 30, 60, 0)),
        wire_between(11, 4009, pin(3003, 30, 30, 1), pin(6005, 30, 60, 1)),
        wire_between(12, 4000, pin(6005, 30, 60, 2), pin(9008, 30, 150, 0)),
        wire_between(13, 4009, pin(6005, 30, 60, 3), pin(9008, 30, 150, 1)),
        wire_between(14, 4000, pin(3003, 30, 30, 0), pin(6013, 120, 60, 0)),
        wire_between(15, 4010, pin(3002, 120, 30, 0), pin(6013, 120, 60, 1)),
        wire_between(16, 4000, pin(3004, 210, 30, 0), pin(6012, 210, 60, 0)),
        wire_between(17, 4000, pin(3004, 210, 30, 1), pin(6012, 210, 60, 1)),
        wire_between(18, 4000, pin(3004, 210, 30, 2), pin(6012, 210, 60, 2)),
        wire_between(19, 4000, pin(6012, 210, 60, 4), pin(1000, 210, 150, 0)),
        wire_between(20, 4000, pin(6012, 210, 60, 5), pin(1000, 210, 150, 1)),
        wire_between(21, 4000, pin(6012, 210, 60, 6), pin(1000, 210, 150, 2)),
    ]);

    toggle_component_on_click_state(&doc.items, &mut doc.sim, 2); // Fecha DR
    toggle_component_on_click_state(&doc.items, &mut doc.sim, 7); // Fecha Guardamotor
    step_simulation(&mut doc, 40);
    assert!(doc.sim.get(3).active, "DR fechado energiza carga");
    assert!(
        doc.sim.get(8).active,
        "Guardamotor 6010 fechado parte motor"
    );

    // Teste botao T do DR
    assert!(trigger_rcd_test(&mut doc, 2));
    step_simulation(&mut doc, 40);
    assert!(doc.sim.get(2).fault, "Botao T deve registrar falha no DR");
    assert!(!doc.sim.get(2).manual_latched, "Botao T deve abrir o DR");
    assert!(!doc.sim.get(3).active, "Carga desligada apos teste DR");

    // Fuga a terra automatica (curto entre saida L do DR e fonte PE)
    toggle_component_on_click_state(&doc.items, &mut doc.sim, 2); // Rearma DR
    doc.items.push(wire_between(
        30,
        4010,
        pin(3002, 120, 30, 0),
        pin(6005, 30, 60, 2),
    ));
    step_simulation(&mut doc, 40);
    assert!(
        doc.sim.get(2).fault,
        "Fuga Fase-PE a jusante deve desarmar DR"
    );
    assert!(!doc.sim.get(2).manual_latched);
    assert!(!doc.sim.get(3).active);
}

#[test]
fn reles_de_falta_e_de_sequencia_de_fases_e_iga_pop() {
    let mut doc = SchematicDocument::default();
    doc.items.extend([
        SchematicItem::new_symbol(1, 3006, 0, 0, ""), // L1, L2, L3, N
        SchematicItem::new_symbol(2, 9040, 30, 60, "-KF1"),
        SchematicItem::new_symbol(3, 9043, 180, 60, "-KS1"), // Sequencia invertida propositalmente
        SchematicItem::new_symbol(4, 9044, 300, 60, "-Q1"),  // IGA+POP 2P
        SchematicItem::new_symbol(5, 9008, 300, 150, "-H1"),
        // 9040 com L1, L2, L3, N completos
        wire_between(10, 4000, pin(3006, 0, 0, 0), pin(9040, 30, 60, 0)),
        wire_between(11, 4000, pin(3006, 0, 0, 1), pin(9040, 30, 60, 1)),
        wire_between(12, 4000, pin(3006, 0, 0, 2), pin(9040, 30, 60, 2)),
        wire_between(13, 4009, pin(3006, 0, 0, 3), pin(9040, 30, 60, 3)),
        // 9043 com L1-L3-L2 (sequencia negativa -> deve acusar falha)
        wire_between(14, 4000, pin(3006, 0, 0, 0), pin(9043, 180, 60, 0)),
        wire_between(15, 4000, pin(3006, 0, 0, 2), pin(9043, 180, 60, 1)),
        wire_between(16, 4000, pin(3006, 0, 0, 1), pin(9043, 180, 60, 2)),
        // 9044 IGA+POP alimentando piloto H1
        wire_between(17, 4000, pin(3006, 0, 0, 0), pin(9044, 300, 60, 0)),
        wire_between(18, 4009, pin(3006, 0, 0, 3), pin(9044, 300, 60, 1)),
        wire_between(19, 4000, pin(9044, 300, 60, 2), pin(9008, 300, 150, 0)),
        wire_between(20, 4009, pin(9044, 300, 60, 3), pin(9008, 300, 150, 1)),
    ]);

    toggle_component_on_click_state(&doc.items, &mut doc.sim, 4); // Fecha IGA+POP
    step_simulation(&mut doc, 40);
    assert!(
        doc.sim.get(2).active,
        "9040 com 3F+N valido ativa saida 11-14"
    );
    assert!(
        !doc.sim.get(3).active && doc.sim.get(3).fault,
        "9043 detecta sequencia invertida L1-L3-L2"
    );
    assert!(doc.sim.get(5).active, "9044 fechado alimenta H1");

    // Disparo POP por sobretensao
    assert!(trigger_pop_overvoltage(&mut doc, 4));
    step_simulation(&mut doc, 40);
    assert!(doc.sim.get(4).fault && !doc.sim.get(4).manual_latched);
    assert!(!doc.sim.get(5).active, "Carga desligada apos trip POP");
}
