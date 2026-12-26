//! Detetores de dois e três fios e barreiras fotoelétricas.

use crate::comum::{pin_pos, sym, wire};
use rustsimu_core::model::SchematicDocument;
use rustsimu_core::sim::rules::toggle_component_on_click_state;
use rustsimu_core::sim::step_simulation;

#[test]
fn detetores_pnp_npn_de_dois_fios_e_nf() {
    // 1. Teste PNP (7500 NA): +24V em (+), 0V em (-), Q alimenta bobina -KM1 ligada a 0V
    let mut doc = SchematicDocument::default();
    let v_pos = sym(1, 3008, 30, 18, "+24V");
    let v_neg = sym(2, 3009, 30, 90, "0V");
    let mut b1 = sym(3, 7500, 60, 36, "-B1");
    b1.value = "PNP".to_string();
    b1.extra_int1 = 0;
    let km1 = sym(4, 9000, 102, 48, "-KM1");

    let p_plus = pin_pos(&b1, 0);
    let p_minus = pin_pos(&b1, 1);
    let p_q = pin_pos(&b1, 2);
    let km_a1 = pin_pos(&km1, 0);
    let km_a2 = pin_pos(&km1, 1);

    doc.items.extend([
        v_pos.clone(),
        v_neg.clone(),
        b1,
        km1,
        wire(10, pin_pos(&v_pos, 0), p_plus),
        wire(11, pin_pos(&v_neg, 0), p_minus),
        wire(12, p_q, (km_a1.0, p_q.1)),
        wire(13, (km_a1.0, p_q.1), km_a1),
        wire(14, km_a2, (km_a2.0, 90)),
        wire(15, (km_a2.0, 90), pin_pos(&v_neg, 0)),
    ]);

    step_simulation(&mut doc, 50);
    assert!(!doc.sim.get(4).active, "PNP NA desligado sem alvo");

    toggle_component_on_click_state(&doc.items, &mut doc.sim, 3);
    step_simulation(&mut doc, 50);
    assert!(doc.sim.get(3).sensor_triggered);
    assert!(
        doc.sim.get(4).active,
        "PNP NA deve energizar -KM1 quando detecta alvo"
    );

    // 2. Teste NPN (7500 convertido em NPN): carga ligada entre +24V e Q
    let mut doc_npn = SchematicDocument::default();
    let v_pos2 = sym(1, 3008, 30, 18, "+24V");
    let v_neg2 = sym(2, 3009, 30, 90, "0V");
    let mut b2 = sym(3, 7500, 60, 36, "-B2");
    b2.value = "NPN".to_string();
    b2.extra_int1 = 1;
    let km2 = sym(4, 9000, 102, 48, "-KM2");

    let b2_p = pin_pos(&b2, 0);
    let b2_m = pin_pos(&b2, 1);
    let b2_q = pin_pos(&b2, 2);
    let km2_a1 = pin_pos(&km2, 0);
    let km2_a2 = pin_pos(&km2, 1);

    doc_npn.items.extend([
        v_pos2.clone(),
        v_neg2.clone(),
        b2,
        km2,
        wire(10, pin_pos(&v_pos2, 0), b2_p),
        wire(11, b2_p, km2_a1),
        wire(12, pin_pos(&v_neg2, 0), b2_m),
        wire(13, b2_q, (b2_q.0, km2_a2.1)),
        wire(14, (b2_q.0, km2_a2.1), km2_a2),
    ]);

    step_simulation(&mut doc_npn, 50);
    assert!(
        !doc_npn.sim.get(4).active,
        "NPN NA sem alvo nao drena carga"
    );
    toggle_component_on_click_state(&doc_npn.items, &mut doc_npn.sim, 3);
    step_simulation(&mut doc_npn, 50);
    assert!(
        doc_npn.sim.get(4).active,
        "NPN NA deve drenar para 0V e energizar -KM2"
    );

    // 3. Teste NF (7520) em PNP: conduz em repouso, abre quando alvo presente
    doc.items[2].tipo = 7520;
    doc.sim.get_mut(3).manual_latched = false;
    step_simulation(&mut doc, 50);
    assert!(doc.sim.get(4).active, "Detector NF deve conduzir sem alvo");
    toggle_component_on_click_state(&doc.items, &mut doc.sim, 3);
    step_simulation(&mut doc, 50);
    assert!(!doc.sim.get(4).active, "Detector NF deve abrir com alvo");

    // 4. Teste 2 Fios nativos (7594 NA e 7600 NF)
    let mut doc_2w = SchematicDocument::default();
    let p_hi = sym(1, 3008, 30, 12, "+24V");
    let p_lo = sym(2, 3009, 30, 96, "0V");
    let d2_na = sym(3, 7594, 60, 24, "-B3");
    let k3 = sym(4, 9000, 60, 54, "-KM3");
    let d2_nf = sym(5, 7600, 102, 24, "-B4");
    let k4 = sym(6, 9000, 102, 54, "-KM4");

    doc_2w.items.extend([
        p_hi.clone(),
        p_lo.clone(),
        d2_na.clone(),
        k3.clone(),
        d2_nf.clone(),
        k4.clone(),
        wire(10, pin_pos(&p_hi, 0), pin_pos(&d2_na, 0)),
        wire(11, pin_pos(&d2_na, 1), pin_pos(&k3, 0)),
        wire(12, pin_pos(&k3, 1), pin_pos(&p_lo, 0)),
        wire(13, pin_pos(&p_hi, 0), pin_pos(&d2_nf, 0)),
        wire(14, pin_pos(&d2_nf, 1), pin_pos(&k4, 0)),
        wire(15, pin_pos(&k4, 1), pin_pos(&p_lo, 0)),
    ]);

    step_simulation(&mut doc_2w, 50);
    assert!(!doc_2w.sim.get(4).active, "7594 2F NA aberto em repouso");
    assert!(doc_2w.sim.get(6).active, "7600 2F NF fechado em repouso");

    toggle_component_on_click_state(&doc_2w.items, &mut doc_2w.sim, 3);
    toggle_component_on_click_state(&doc_2w.items, &mut doc_2w.sim, 5);
    step_simulation(&mut doc_2w, 50);
    assert!(doc_2w.sim.get(4).active, "7594 2F NA fecha quando acionado");
    assert!(!doc_2w.sim.get(6).active, "7600 2F NF abre quando acionado");
}

#[test]
fn emissor_7551_aciona_o_recetor_7553() {
    let mut doc = SchematicDocument::default();
    let v_pos = sym(1, 3008, 24, 12, "+24V");
    let v_neg = sym(2, 3009, 24, 90, "0V");
    let s_tx = sym(3, 8000, 48, 18, "-STX"); // alimenta ou corta o emissor TX
    let tx = sym(4, 7551, 48, 42, "-B1E");
    let rx = sym(5, 7553, 90, 42, "-B1R");
    let km = sym(6, 9000, 120, 54, "-KM1");

    let rx_q = pin_pos(&rx, 2);
    doc.items.extend([
        v_pos.clone(),
        v_neg.clone(),
        s_tx.clone(),
        tx.clone(),
        rx.clone(),
        km.clone(),
        // Alimentação do emissor via -STX
        wire(10, pin_pos(&v_pos, 0), pin_pos(&s_tx, 0)),
        wire(11, pin_pos(&s_tx, 1), pin_pos(&tx, 0)),
        wire(12, pin_pos(&tx, 1), pin_pos(&v_neg, 0)),
        // Alimentação contínua do receptor RX
        wire(13, pin_pos(&v_pos, 0), pin_pos(&rx, 0)),
        wire(14, pin_pos(&rx, 1), pin_pos(&v_neg, 0)),
        // Saída Q de RX para bobina -KM1
        wire(15, rx_q, (pin_pos(&km, 0).0, rx_q.1)),
        wire(16, (pin_pos(&km, 0).0, rx_q.1), pin_pos(&km, 0)),
        wire(17, pin_pos(&km, 1), pin_pos(&v_neg, 0)),
    ]);

    // Emissor desligado -> Receptor não recebe feixe
    step_simulation(&mut doc, 50);
    assert!(!doc.sim.get(4).active, "Emissor TX desligado");
    assert!(!doc.sim.get(6).active, "Receptor RX sem feixe nao conduz");

    // Liga emissor TX (-STX fechado) -> Receptor RX recebe feixe e energiza -KM1
    doc.sim.get_mut(3).manual_latched = true;
    step_simulation(&mut doc, 50);
    assert!(doc.sim.get(4).active, "Emissor TX emitindo feixe");
    assert!(
        doc.sim.get(5).sensor_triggered,
        "Receptor RX recebeu feixe de 7551"
    );
    assert!(
        doc.sim.get(6).active,
        "Receptor RX energiza -KM1 ao receber feixe"
    );

    // Obstruir feixe clicando no emissor 7551 -> interrompe feixe
    toggle_component_on_click_state(&doc.items, &mut doc.sim, 4);
    step_simulation(&mut doc, 50);
    assert!(!doc.sim.get(4).active, "Emissor obstruido");
    assert!(
        !doc.sim.get(6).active,
        "Receptor RX desliga com feixe obstruido"
    );
}
